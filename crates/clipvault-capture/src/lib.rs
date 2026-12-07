//! Clipboard capture and paste-back backends.
//!
//! At start-up [`detect`] inspects the current session (README §5) and returns
//! the matching [`ClipboardBackend`]: Windows (`win32`), GNOME Wayland (`gnome`),
//! Wayland data-control (`data_control`, for KDE, Sway and Hyprland), or X11 (`x11`).

#[cfg(target_os = "linux")]
mod data_control;
#[cfg(target_os = "linux")]
mod gnome;
#[cfg(windows)]
mod win32;
#[cfg(target_os = "linux")]
mod x11;

use std::sync::mpsc::Sender;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;

/// MIME type used for UTF-8 text on every platform.
pub const TEXT_MIME: &str = "text/plain;charset=utf-8";
/// MIME type used for images on every platform.
pub const PNG_MIME: &str = "image/png";
pub const HTML_MIME: &str = "text/html";
pub const RTF_MIME: &str = "text/rtf";
pub const URI_LIST_MIME: &str = "text/uri-list";

/// Copies larger than this per format are skipped (README §7).
pub(crate) const MAX_FORMAT_BYTES: usize = 20 * 1024 * 1024;
/// Formats ClipVault knows how to write back onto the clipboard.
/// MIME types accepted by [`ClipboardBackend::write`].
pub const WRITABLE_MIMES: &[&str] = &[TEXT_MIME, HTML_MIME, RTF_MIME, URI_LIST_MIME, PNG_MIME];
/// Terminal emulators that paste `CLIPBOARD` on `Ctrl+Shift+V` on Linux (since
/// `Shift+Insert` pastes `PRIMARY` in many of them).
const LINUX_TERMINALS: &[&str] = &[
    "alacritty",
    "com.gexperts.tilix",
    "com.mitchellh.ghostty",
    "contour",
    "dev.warp.warp",
    "foot",
    "footclient",
    "ghostty",
    "gnome-terminal",
    "gnome-terminal-server",
    "guake",
    "hyper",
    "kgx",
    "kitty",
    "konsole",
    "lxterminal",
    "mate-terminal",
    "org.gnome.console",
    "org.gnome.ptyxis",
    "org.gnome.terminal",
    "org.kde.konsole",
    "org.wezfurlong.wezterm",
    "ptyxis",
    "qterminal",
    "rio",
    "rxvt",
    "sakura",
    "st",
    "tabby",
    "terminator",
    "terminology",
    "tilix",
    "urxvt",
    "uxterm",
    "warp",
    "wezterm",
    "xfce4-terminal",
    "xterm",
    "yakuake",
];
/// KDE convention, also set by KeePassXC and other password managers.
#[cfg(target_os = "linux")]
pub(crate) const SENSITIVE_HINT: &str = "x-kde-passwordManagerHint";
/// Text formats, best first; the first one offered is read as [`TEXT_MIME`].
#[cfg(target_os = "linux")]
pub(crate) const TEXT_SOURCES: &[&str] =
    &[TEXT_MIME, "UTF8_STRING", "text/plain", "STRING", "TEXT"];
/// Non-text, non-image formats forwarded under their own MIME name.
#[cfg(target_os = "linux")]
pub(crate) const OTHER_FORWARDED: &[&str] = &[
    "text/html",
    "text/rtf",
    "application/rtf",
    "text/uri-list",
    "x-special/gnome-copied-files",
];
/// Image formats, PNG preferred; others are converted to PNG by the capture pipeline.
#[cfg(target_os = "linux")]
pub(crate) const IMAGE_SOURCES: &[&str] = &[
    PNG_MIME,
    "image/jpeg",
    "image/bmp",
    "image/gif",
    "image/webp",
    "image/tiff",
];
/// MIME names offered when placing [`TEXT_MIME`] on a Wayland or X11 clipboard.
#[cfg(target_os = "linux")]
pub(crate) const TEXT_OFFERED: &[&str] =
    &[TEXT_MIME, "text/plain", "UTF8_STRING", "STRING", "TEXT"];

/// One clipboard change: every format the source application offered, plus the
/// application name or path when the platform exposes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawClip {
    pub formats: Vec<(String, Vec<u8>)>,
    pub source_app: Option<String>,
}

/// Something a backend reports while watching.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The clipboard changed.
    Clip(RawClip),
    /// The user pressed the paste-back shortcut. Only a key press the desktop itself saw
    /// produces this, never a message another program can send.
    PasteRequested,
}

/// Which paste keystroke to inject into the target window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PasteMode {
    /// Standard `Ctrl+V`.
    #[default]
    Standard,
    /// Linux terminal emulator (`Ctrl+Shift+V` on Linux, `Ctrl+V` on Windows).
    Terminal,
}

/// Whether `app` (window class, desktop ID, or executable path) is a known Linux terminal
/// emulator that expects `Ctrl+Shift+V` to paste `CLIPBOARD`.
pub fn is_terminal_app(app: &str) -> bool {
    let base = app.rsplit(['/', '\\']).next().unwrap_or(app);
    let lower = base.trim().to_ascii_lowercase();
    let key = lower
        .strip_suffix(".desktop")
        .or_else(|| lower.strip_suffix(".exe"))
        .unwrap_or(&lower);
    LINUX_TERMINALS.contains(&key)
}

/// Implemented once per platform, so the rest of the app never knows which OS it is on.
pub trait ClipboardBackend: Send {
    /// Starts watching in the background and sends every [`Event`] on `tx`.
    /// Copies flagged as sensitive by password managers and ClipVault's own writes are never sent.
    fn watch(&mut self, tx: Sender<Event>) -> Result<()>;
    /// Puts all `(mime, data)` formats on the system clipboard simultaneously.
    fn write(&mut self, formats: &[(String, Vec<u8>)]) -> Result<()>;
    /// Injects the paste shortcut (`Ctrl+V`, or `Ctrl+Shift+V` for [`PasteMode::Terminal`] on Linux).
    fn paste(&mut self, mode: PasteMode) -> Result<()>;
}

/// Picks the backend for the current session (README §5).
pub fn detect() -> Result<Box<dyn ClipboardBackend>> {
    #[cfg(windows)]
    {
        Ok(Box::new(win32::Win32::new()))
    }
    #[cfg(target_os = "linux")]
    {
        detect_linux(|key| std::env::var_os(key))
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Err("unsupported operating system".into())
    }
}

/// Chooses which offered formats to read: `(offered_name, stored_mime)`.
/// Returns `None` when the copy carries [`SENSITIVE_HINT`].
#[cfg(target_os = "linux")]
pub(crate) fn select_formats(offered: &[impl AsRef<str>]) -> Option<Vec<(&str, &'static str)>> {
    let has = |target: &str| {
        offered
            .iter()
            .find_map(|m| (m.as_ref() == target).then_some(m.as_ref()))
    };
    if has(SENSITIVE_HINT).is_some() {
        return None;
    }
    let mut picked = Vec::new();
    if let Some(source) = TEXT_SOURCES.iter().find_map(|m| has(m)) {
        picked.push((source, TEXT_MIME));
    }
    for &mime in OTHER_FORWARDED {
        if let Some(source) = has(mime) {
            picked.push((source, mime));
        }
    }
    if let Some((source, mime)) = IMAGE_SOURCES
        .iter()
        .find_map(|&m| has(m).map(|source| (source, m)))
    {
        picked.push((source, mime));
    }
    Some(picked)
}

#[cfg(target_os = "linux")]
#[derive(Debug, PartialEq, Eq)]
enum LinuxSession {
    GnomeBridge(std::path::PathBuf),
    GnomeWithoutBridge,
    Wayland { x11_fallback: bool },
    X11,
    None,
}

#[cfg(target_os = "linux")]
fn choose_linux_session(var: impl Fn(&str) -> Option<std::ffi::OsString>) -> LinuxSession {
    let non_empty = |key: &str| var(key).filter(|v| !v.is_empty());
    if let Some(socket) = non_empty(gnome::SOCKET_ENV) {
        return LinuxSession::GnomeBridge(socket.into());
    }
    if non_empty("WAYLAND_DISPLAY").is_some() {
        let is_gnome = non_empty("XDG_CURRENT_DESKTOP").is_some_and(|desktop| {
            desktop
                .to_string_lossy()
                .to_ascii_lowercase()
                .contains("gnome")
        });
        if is_gnome {
            return LinuxSession::GnomeWithoutBridge;
        }
        return LinuxSession::Wayland {
            x11_fallback: non_empty("DISPLAY").is_some(),
        };
    }
    if non_empty("DISPLAY").is_some() {
        return LinuxSession::X11;
    }
    LinuxSession::None
}

#[cfg(target_os = "linux")]
fn detect_linux(
    var: impl Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<Box<dyn ClipboardBackend>> {
    match choose_linux_session(var) {
        LinuxSession::GnomeBridge(socket) => Ok(Box::new(gnome::GnomeBridge::connect(&socket)?)),
        LinuxSession::GnomeWithoutBridge => Err(
            "on GNOME Wayland, the ClipVault Bridge shell extension starts ClipVault itself \
             (see extensions/gnome-shell/README.md)"
                .into(),
        ),
        LinuxSession::Wayland { x11_fallback } => match data_control::DataControl::connect() {
            Ok(backend) => Ok(Box::new(backend)),
            Err(data_control::ConnectError::UnsupportedCompositor) if x11_fallback => {
                eprintln!(
                    "clipvault: Wayland compositor does not offer data-control; \
                     falling back to X11 (captures X11 apps only)"
                );
                Ok(Box::new(x11::X11::connect()?))
            }
            Err(e) => Err(e.into()),
        },
        LinuxSession::X11 => Ok(Box::new(x11::X11::connect()?)),
        LinuxSession::None => {
            Err("no graphical session found: neither WAYLAND_DISPLAY nor DISPLAY is set".into())
        }
    }
}

/// Formats file paths (such as Windows `CF_HDROP` entries) as a `text/uri-list`.
#[cfg(any(windows, test))]
pub(crate) fn paths_to_uri_list(paths: &[impl AsRef<str>]) -> Vec<u8> {
    let mut out = String::new();
    for raw in paths {
        let path = raw.as_ref().trim();
        if path.is_empty() {
            continue;
        }
        let normalised = path.replace('\\', "/");
        if let Some(unc) = normalised.strip_prefix("//") {
            out.push_str("file://");
            out.push_str(unc);
        } else if let Some(abs) = normalised.strip_prefix('/') {
            out.push_str("file:///");
            out.push_str(abs);
        } else {
            out.push_str("file:///");
            out.push_str(&normalised);
        }
        out.push_str("\r\n");
    }
    out.into_bytes()
}

/// Converts a `text/uri-list` back into Windows paths for `CF_HDROP`.
#[cfg(any(windows, test))]
pub(crate) fn uri_list_to_windows_paths(data: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(data);
    let mut paths = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some(rest) = line.strip_prefix("file://") else {
            continue;
        };
        let path = if let Some(local) = rest.strip_prefix('/') {
            local.replace('/', "\\")
        } else {
            format!(r"\\{}", rest.replace('/', "\\"))
        };
        if !path.is_empty() {
            paths.push(path);
        }
    }
    paths
}

pub(crate) fn validate_write_formats(formats: &[(String, Vec<u8>)]) -> Result<()> {
    if formats.is_empty() {
        return Err("cannot write an empty clip to the clipboard".into());
    }
    for (mime, data) in formats {
        if !WRITABLE_MIMES.contains(&mime.as_str()) {
            return Err(format!("unsupported clipboard format {mime}").into());
        }
        if data.len() > MAX_FORMAT_BYTES {
            return Err(format!("clip larger than {MAX_FORMAT_BYTES} bytes").into());
        }
    }
    Ok(())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::ffi::OsString;
    use std::path::PathBuf;

    use super::*;

    fn env_of(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> + use<> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |key| {
            pairs
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| OsString::from(v))
        }
    }

    #[test]
    fn picks_gnome_bridge_when_its_socket_is_set() {
        let session = choose_linux_session(env_of(&[(
            "CLIPVAULT_BRIDGE_SOCKET",
            "/run/user/1000/clipvault/bridge.sock",
        )]));

        assert_eq!(
            session,
            LinuxSession::GnomeBridge(PathBuf::from("/run/user/1000/clipvault/bridge.sock"))
        );
    }

    #[test]
    fn refuses_gnome_wayland_when_the_extension_did_not_start_clipvault() {
        let session = choose_linux_session(env_of(&[
            ("WAYLAND_DISPLAY", "wayland-0"),
            ("XDG_CURRENT_DESKTOP", "ubuntu:GNOME"),
        ]));

        assert_eq!(session, LinuxSession::GnomeWithoutBridge);
    }

    #[test]
    fn picks_wayland_data_control_on_non_gnome_wayland() {
        let session = choose_linux_session(env_of(&[
            ("WAYLAND_DISPLAY", "wayland-1"),
            ("XDG_CURRENT_DESKTOP", "sway"),
            ("DISPLAY", ":0"),
        ]));

        assert_eq!(session, LinuxSession::Wayland { x11_fallback: true });
    }

    #[test]
    fn picks_x11_when_only_display_is_set() {
        let session = choose_linux_session(env_of(&[
            ("DISPLAY", ":99"),
            ("XDG_CURRENT_DESKTOP", "ubuntu:GNOME"),
        ]));

        assert_eq!(session, LinuxSession::X11);
    }

    #[test]
    fn reports_no_session_when_neither_display_is_set() {
        let session = choose_linux_session(env_of(&[]));

        assert_eq!(session, LinuxSession::None);
    }

    #[test]
    fn skips_copies_marked_sensitive_by_password_managers() {
        let offered = [TEXT_MIME, SENSITIVE_HINT];

        assert_eq!(select_formats(&offered), None);
    }

    #[test]
    fn prefers_utf8_text_and_png_over_fallbacks() {
        let offered = ["STRING", "UTF8_STRING", "image/jpeg", PNG_MIME, "text/html"];

        assert_eq!(
            select_formats(&offered),
            Some(vec![
                ("UTF8_STRING", TEXT_MIME),
                ("text/html", "text/html"),
                (PNG_MIME, PNG_MIME),
            ])
        );
    }

    #[test]
    fn converts_windows_drive_and_unc_paths_to_a_uri_list() {
        let paths = [r"C:\Users\u\report.pdf", r"\\nas\share\photo.png"];

        assert_eq!(
            paths_to_uri_list(&paths),
            b"file:///C:/Users/u/report.pdf\r\nfile://nas/share/photo.png\r\n"
        );
    }

    #[test]
    fn converts_uri_list_back_to_windows_drive_and_unc_paths() {
        let uris = b"# comment\r\nfile:///C:/Users/u/report.pdf\r\nfile://nas/share/photo.png\r\n";

        assert_eq!(
            uri_list_to_windows_paths(uris),
            vec![
                r"C:\Users\u\report.pdf".to_owned(),
                r"\\nas\share\photo.png".to_owned(),
            ]
        );
    }

    #[test]
    fn recognizes_linux_terminal_apps_by_class_or_desktop_id() {
        assert!(is_terminal_app("org.gnome.Ptyxis.desktop") && !is_terminal_app("firefox"));
    }
}
