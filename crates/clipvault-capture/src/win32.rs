//! Windows backend: `AddClipboardFormatListener` (via clipboard-win's `Monitor`),
//! multi-format clipboard read/write (text, HTML, RTF, file lists, PNG/bitmap),
//! source-application lookup (`GetClipboardOwner` / `QueryFullProcessImageNameW`),
//! self-capture suppression via clipboard sequence numbers, and `SendInput` for paste.

use std::io::Cursor;
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread;

use clipboard_win::{Clipboard, Getter, Monitor, formats, options, raw};
use image::ImageFormat;
use windows_sys::Win32::Foundation::{CloseHandle, HWND};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY,
    VK_CONTROL, VK_V,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use crate::{
    ClipboardBackend, Event, HTML_MIME, MAX_FORMAT_BYTES, PNG_MIME, PasteMode, RTF_MIME, RawClip,
    Result, TEXT_MIME, URI_LIST_MIME, paths_to_uri_list, uri_list_to_windows_paths,
    validate_write_formats,
};

const OPEN_ATTEMPTS: usize = 10;
const HTML_FORMAT: &str = "HTML Format";
const RTF_FORMAT: &str = "Rich Text Format";
/// Formats password managers add so clipboard tools skip the copy.
const SENSITIVE_FORMATS: [&str; 2] = [
    "ExcludeClipboardContentFromMonitorProcessing",
    "Clipboard Viewer Ignore",
];

pub struct Win32 {
    /// Clipboard sequence number produced by ClipVault's own `write`, skipped by `watch`.
    last_written_seq: Arc<AtomicU32>,
}

impl Win32 {
    pub fn new() -> Self {
        Self {
            last_written_seq: Arc::new(AtomicU32::new(0)),
        }
    }
}

impl ClipboardBackend for Win32 {
    fn watch(&mut self, tx: Sender<Event>) -> Result<()> {
        let last_written_seq = Arc::clone(&self.last_written_seq);
        let (ready_tx, ready_rx) = mpsc::channel();
        thread::spawn(move || {
            // The monitor's hidden window must live on the thread that pumps its messages.
            let mut monitor = match Monitor::new() {
                Ok(m) => m,
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                    return;
                }
            };
            let _ = ready_tx.send(Ok(()));
            loop {
                match monitor.recv() {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(e) => {
                        eprintln!("clipvault: clipboard listener failed: {e}");
                        break;
                    }
                }
                let seq = raw::seq_num().map_or(0, std::num::NonZeroU32::get);
                if seq != 0 && last_written_seq.load(Ordering::Acquire) == seq {
                    continue;
                }
                match read_clip() {
                    Ok(Some(clip)) => {
                        if tx.send(Event::Clip(clip)).is_err() {
                            break;
                        }
                    }
                    Ok(None) => {}
                    Err(e) => eprintln!("clipvault: could not read the clipboard: {e}"),
                }
            }
        });
        ready_rx.recv()??;
        Ok(())
    }

    fn write(&mut self, formats: &[(String, Vec<u8>)]) -> Result<()> {
        validate_write_formats(formats)?;
        {
            let _clipboard = Clipboard::new_attempts(OPEN_ATTEMPTS)?;
            raw::empty()?;
            for (mime, data) in formats {
                match mime.as_str() {
                    TEXT_MIME => {
                        raw::set_string_with(std::str::from_utf8(data)?, options::NoClear)?
                    }
                    HTML_MIME => {
                        let html_format = raw::register_format(HTML_FORMAT)
                            .ok_or("cannot register the HTML clipboard format")?;
                        raw::set_html_with(
                            html_format.get(),
                            std::str::from_utf8(data)?,
                            options::NoClear,
                        )?;
                    }
                    RTF_MIME => {
                        let rtf_format = raw::register_format(RTF_FORMAT)
                            .ok_or("cannot register the RTF clipboard format")?;
                        raw::set_without_clear(rtf_format.get(), data)?;
                    }
                    URI_LIST_MIME => {
                        let paths = uri_list_to_windows_paths(data);
                        if !paths.is_empty() {
                            raw::set_file_list_with(&paths, options::NoClear)?;
                        }
                    }
                    PNG_MIME => {
                        // PNG keeps transparency for apps that read it; the bitmap is for everything else.
                        let png_format = raw::register_format("PNG")
                            .ok_or("cannot register the PNG clipboard format")?;
                        raw::set_without_clear(png_format.get(), data)?;
                        raw::set_bitmap_with(&png_to_bmp(data)?, options::NoClear)?;
                    }
                    other => return Err(format!("unsupported clipboard format {other}").into()),
                }
            }
        }
        if let Some(seq) = raw::seq_num() {
            self.last_written_seq.store(seq.get(), Ordering::Release);
        }
        Ok(())
    }

    fn paste(&mut self, _mode: PasteMode) -> Result<()> {
        // Windows Terminal and modern PowerShell accept Ctrl+V directly.
        let inputs = [
            key(VK_CONTROL, 0),
            key(VK_V, 0),
            key(VK_V, KEYEVENTF_KEYUP),
            key(VK_CONTROL, KEYEVENTF_KEYUP),
        ];
        // SAFETY: `inputs` is a live array of fully initialised INPUT structs for the whole call.
        let sent = unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                size_of::<INPUT>() as i32,
            )
        };
        if sent as usize != inputs.len() {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(())
    }
}

fn read_clip() -> Result<Option<RawClip>> {
    let _clipboard = Clipboard::new_attempts(OPEN_ATTEMPTS)?;
    if is_sensitive() {
        return Ok(None);
    }
    let source_app = source_app();
    let mut found = Vec::new();
    if within_limit(formats::CF_UNICODETEXT) {
        let mut text = String::new();
        formats::Unicode.read_clipboard(&mut text)?;
        found.push((TEXT_MIME.to_owned(), text.into_bytes()));
    }
    if let Some(html) = read_named_format(HTML_FORMAT)? {
        found.push((HTML_FORMAT.to_owned(), html));
    }
    if let Some(rtf) = read_named_format(RTF_FORMAT)? {
        found.push((RTF_MIME.to_owned(), rtf));
    }
    if within_limit(formats::CF_HDROP) {
        let mut files: Vec<String> = Vec::new();
        formats::FileList.read_clipboard(&mut files)?;
        let uris = paths_to_uri_list(&files);
        if !uris.is_empty() {
            found.push((URI_LIST_MIME.to_owned(), uris));
        }
    }
    if let Some(png) = read_png()? {
        found.push((PNG_MIME.to_owned(), png));
    }
    Ok((!found.is_empty()).then_some(RawClip {
        formats: found,
        source_app,
    }))
}

fn is_sensitive() -> bool {
    let has_marker = SENSITIVE_FORMATS
        .iter()
        .any(|name| raw::register_format(name).is_some_and(|id| raw::is_format_avail(id.get())));
    // Windows clipboard-history convention: a DWORD 0 here means "do not keep this copy".
    let history_opt_out = raw::register_format("CanIncludeInClipboardHistory").is_some_and(|id| {
        let mut value = Vec::new();
        raw::is_format_avail(id.get())
            && formats::RawData(id.get())
                .read_clipboard(&mut value)
                .is_ok()
            && value.get(..4) == Some(&[0, 0, 0, 0])
    });
    has_marker || history_opt_out
}

fn within_limit(format: u32) -> bool {
    raw::is_format_avail(format)
        && raw::size(format).is_some_and(|bytes| bytes.get() <= MAX_FORMAT_BYTES)
}

fn read_named_format(name: &str) -> Result<Option<Vec<u8>>> {
    let Some(id) = raw::register_format(name).map(|id| id.get()) else {
        return Ok(None);
    };
    if !within_limit(id) {
        return Ok(None);
    }
    let mut data = Vec::new();
    formats::RawData(id).read_clipboard(&mut data)?;
    // Registered text formats on Windows often carry a trailing NUL terminator.
    if data.last() == Some(&0) {
        data.pop();
    }
    Ok((!data.is_empty()).then_some(data))
}

fn read_png() -> Result<Option<Vec<u8>>> {
    // Browsers and Office offer a "PNG" format that keeps transparency; prefer it.
    if let Some(png) = read_named_format("PNG")? {
        return Ok(Some(png));
    }
    if !raw::is_format_avail(formats::CF_BITMAP) {
        return Ok(None);
    }
    if raw::size(formats::CF_DIB).is_some_and(|bytes| bytes.get() > MAX_FORMAT_BYTES) {
        return Ok(None);
    }
    let mut bmp = Vec::new();
    formats::Bitmap.read_clipboard(&mut bmp)?;
    if bmp.len() > MAX_FORMAT_BYTES {
        return Ok(None);
    }
    let mut png = Vec::new();
    image::load_from_memory_with_format(&bmp, ImageFormat::Bmp)?
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)?;
    Ok(Some(png))
}

/// Executable path of the application that owns the clipboard (or the foreground window
/// when an app passed `NULL` to `OpenClipboard`). Returns `None` for ClipVault's own writes.
fn source_app() -> Option<String> {
    let owner: HWND = raw::get_owner()
        .map(|p| p.as_ptr())
        // SAFETY: `GetForegroundWindow` takes no parameters and returns a window handle or null.
        .unwrap_or_else(|| unsafe { GetForegroundWindow() });
    if owner.is_null() {
        return None;
    }
    let mut pid: u32 = 0;
    // SAFETY: `owner` is a window handle and `&mut pid` is a valid out-pointer.
    unsafe {
        GetWindowThreadProcessId(owner, &mut pid);
    }
    if pid == 0 || pid == std::process::id() {
        return None;
    }
    process_image_name(pid)
}

fn process_image_name(pid: u32) -> Option<String> {
    // SAFETY: `OpenProcess` with `PROCESS_QUERY_LIMITED_INFORMATION` opens a query-only handle.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return None;
    }
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: `handle` is open, `buf` holds `len` UTF-16 code units, and `CloseHandle` always runs.
    let ok = unsafe {
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        ok != 0
    };
    let _ = ptr::null::<u8>();
    ok.then(|| String::from_utf16_lossy(&buf[..len as usize]))
}

/// clipboard-win copies only a plain BITMAPINFOHEADER, so encode 24-bit RGB:
/// a 32-bit encode would need the extra colour-mask header that gets dropped.
fn png_to_bmp(png: &[u8]) -> Result<Vec<u8>> {
    let rgb = image::load_from_memory_with_format(png, ImageFormat::Png)?.into_rgb8();
    let mut bmp = Vec::new();
    rgb.write_to(&mut Cursor::new(&mut bmp), ImageFormat::Bmp)?;
    Ok(bmp)
}

fn key(vk: VIRTUAL_KEY, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}
