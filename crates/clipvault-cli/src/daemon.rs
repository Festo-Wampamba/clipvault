//! `clipvault run`: records every copy, answers the paste-back shortcut and expires old
//! history on a schedule.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use clipvault_capture::{ClipboardBackend, Event, PasteMode, WRITABLE_MIMES};
use clipvault_core::{Added, ClipId, Format, NewClip, Outcome, Store, capture};

use crate::Result;

/// History is pruned at start-up, then at most this often: after copies, and on a timer
/// while idle, so old clips expire even when nothing new is copied.
const PRUNE_INTERVAL: Duration = Duration::from_secs(60);

/// What the daemon remembers between events.
#[derive(Default)]
struct State {
    last_prune: Option<i64>,
    /// The clip on the clipboard right now, or `None` when the latest copy was not stored
    /// (private mode, an excluded app, too large, empty). It may since have been deleted.
    current: Option<ClipId>,
}

pub fn run(store: &mut Store) -> Result<()> {
    apply_startup_settings(store)?;
    let mut backend = clipvault_capture::detect()?;
    let (tx, events) = mpsc::channel();
    backend.watch(tx)?;
    eprintln!("clipvault: recording the clipboard");
    // Until a copy arrives, assume the clipboard holds the newest stored clip.
    let mut state = State {
        current: store.recent(1)?.first().map(|clip| clip.id),
        ..State::default()
    };
    loop {
        let event = match events.recv_timeout(PRUNE_INTERVAL) {
            Ok(event) => Some(event),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => break,
        };
        let now = now_ms();
        // One failed copy, paste or prune must not stop recording; report it and carry on.
        if let Some(event) = event
            && let Err(e) = handle(store, backend.as_mut(), event, now, &mut state)
        {
            eprintln!("clipvault: {e}");
        }
        if let Err(e) = prune_if_due(store, now, &mut state) {
            eprintln!("clipvault: {e}");
        }
    }
    Err("the clipboard backend stopped".into())
}

fn apply_startup_settings(store: &mut Store) -> Result<()> {
    if store.settings()?.clear_on_startup {
        store.clear_unpinned()?;
    }
    Ok(())
}

fn handle(
    store: &mut Store,
    backend: &mut dyn ClipboardBackend,
    event: Event,
    now: i64,
    state: &mut State,
) -> Result<()> {
    match event {
        Event::Clip(raw) => {
            let clip = NewClip {
                formats: raw
                    .formats
                    .into_iter()
                    .map(|(mime, data)| Format { mime, data })
                    .collect(),
                source_app: raw.source_app,
            };
            state.current = match capture(store, clip, now)? {
                Outcome::Stored(Added::Inserted(id) | Added::Bumped(id)) => Some(id),
                Outcome::Skipped(_) => None,
            };
            Ok(())
        }
        Event::PasteRequested => paste_previous(store, backend, now, state),
    }
}

fn prune_if_due(store: &mut Store, now: i64, state: &mut State) -> Result<()> {
    let interval_ms = i64::try_from(PRUNE_INTERVAL.as_millis()).unwrap_or(i64::MAX);
    if state
        .last_prune
        .is_some_and(|last| now - last < interval_ms)
    {
        return Ok(());
    }
    state.last_prune = Some(now);
    let limits = store.settings()?.limits();
    store.prune(&limits, now)?;
    Ok(())
}

/// Puts the newest clip that is not on the clipboard right now back on it and pastes it,
/// so the shortcut recalls your previous copy until the popup UI arrives. Works whether
/// the current content was skipped, deleted from history, or is the newest clip.
fn paste_previous(
    store: &mut Store,
    backend: &mut dyn ClipboardBackend,
    now: i64,
    state: &mut State,
) -> Result<()> {
    let previous = store
        .recent(2)?
        .into_iter()
        .find(|clip| Some(clip.id) != state.current);
    let Some(previous) = previous else {
        return Ok(());
    };
    let writable: Vec<(String, Vec<u8>)> = store
        .recall_formats(previous.id, false)?
        .into_iter()
        .filter(|f| WRITABLE_MIMES.contains(&f.mime.as_str()))
        .map(|f| (f.mime, f.data))
        .collect();
    if !writable.is_empty() {
        backend.write(&writable)?;
        store.record_recall(previous.id, now)?;
        state.current = Some(previous.id);
        backend.paste(PasteMode::Standard)?;
    }
    Ok(())
}

fn now_ms() -> i64 {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(since_epoch.as_millis()).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::Sender;

    use clipvault_capture::{HTML_MIME, RawClip};
    use clipvault_core::{PNG_MIME, Settings, TEXT_MIME};
    use tempfile::TempDir;

    use super::*;

    const DAY_MS: i64 = 24 * 60 * 60 * 1000;

    /// Records what the daemon asks of the clipboard instead of touching a real one.
    #[derive(Default)]
    struct FakeBackend {
        written: Vec<Vec<(String, Vec<u8>)>>,
        pastes: Vec<PasteMode>,
    }

    impl ClipboardBackend for FakeBackend {
        fn watch(&mut self, _tx: Sender<Event>) -> clipvault_capture::Result<()> {
            Ok(())
        }

        fn write(&mut self, formats: &[(String, Vec<u8>)]) -> clipvault_capture::Result<()> {
            self.written.push(formats.to_vec());
            Ok(())
        }

        fn paste(&mut self, mode: PasteMode) -> clipvault_capture::Result<()> {
            self.pastes.push(mode);
            Ok(())
        }
    }

    /// A daemon with a temporary history and a fake clipboard, fed events in order the way
    /// `run` does: handle the event, then prune if due.
    struct Daemon {
        _dir: TempDir,
        store: Store,
        backend: FakeBackend,
        state: State,
        now: i64,
    }

    impl Daemon {
        fn new() -> Self {
            let dir = TempDir::new().unwrap();
            let store = Store::open(dir.path()).unwrap();
            Self {
                _dir: dir,
                store,
                backend: FakeBackend::default(),
                state: State::default(),
                now: 0,
            }
        }

        fn send(&mut self, event: Event) {
            self.now += 1;
            handle(
                &mut self.store,
                &mut self.backend,
                event,
                self.now,
                &mut self.state,
            )
            .unwrap();
            prune_if_due(&mut self.store, self.now, &mut self.state).unwrap();
        }

        fn copy(&mut self, mime: &str, data: &[u8]) {
            self.send(Event::Clip(RawClip {
                formats: vec![(mime.to_owned(), data.to_vec())],
                source_app: None,
            }));
        }

        fn copy_from(&mut self, app: &str, mime: &str, data: &[u8]) {
            self.send(Event::Clip(RawClip {
                formats: vec![(mime.to_owned(), data.to_vec())],
                source_app: Some(app.to_owned()),
            }));
        }

        fn copy_formats(&mut self, formats: &[(&str, &[u8])]) {
            self.send(Event::Clip(RawClip {
                formats: formats
                    .iter()
                    .map(|(m, d)| ((*m).to_owned(), d.to_vec()))
                    .collect(),
                source_app: None,
            }));
        }

        fn written_text(&self) -> Vec<&[u8]> {
            self.backend
                .written
                .iter()
                .filter_map(|formats| {
                    formats
                        .iter()
                        .find(|(m, _)| m == TEXT_MIME)
                        .or_else(|| formats.first())
                        .map(|(_, data)| data.as_slice())
                })
                .collect()
        }
    }

    #[test]
    fn a_copy_is_recorded() {
        let mut daemon = Daemon::new();

        daemon.copy(TEXT_MIME, b"hello");

        assert_eq!(daemon.store.recent(1).unwrap()[0].preview, "hello");
    }

    #[test]
    fn the_shortcut_puts_back_the_clip_before_the_current_one() {
        let mut daemon = Daemon::new();
        daemon.copy(TEXT_MIME, b"first");
        daemon.copy(TEXT_MIME, b"second");

        daemon.send(Event::PasteRequested);

        assert_eq!(daemon.written_text(), vec![b"first".as_slice()]);
    }

    #[test]
    fn the_shortcut_presses_paste() {
        let mut daemon = Daemon::new();
        daemon.copy(TEXT_MIME, b"first");
        daemon.copy(TEXT_MIME, b"second");

        daemon.send(Event::PasteRequested);

        assert_eq!(daemon.backend.pastes, vec![PasteMode::Standard]);
    }

    #[test]
    fn the_shortcut_does_nothing_with_a_single_clip() {
        let mut daemon = Daemon::new();
        daemon.copy(TEXT_MIME, b"only");

        daemon.send(Event::PasteRequested);

        assert!(daemon.backend.written.is_empty());
    }

    #[test]
    fn after_a_skipped_copy_the_shortcut_puts_back_the_newest_stored_clip() {
        let mut daemon = Daemon::new();
        daemon.copy(TEXT_MIME, b"older");
        daemon.copy(TEXT_MIME, b"newest stored");
        daemon.store.set_private_mode(true).unwrap();
        daemon.copy(TEXT_MIME, b"secret, not stored");

        daemon.send(Event::PasteRequested);

        assert_eq!(daemon.written_text(), vec![b"newest stored".as_slice()]);
    }

    #[test]
    fn after_the_current_clip_is_deleted_the_shortcut_puts_back_the_newest_left() {
        let mut daemon = Daemon::new();
        daemon.copy(TEXT_MIME, b"a");
        daemon.copy(TEXT_MIME, b"b");
        daemon.copy(TEXT_MIME, b"c");
        let current = daemon.store.recent(1).unwrap()[0].id;
        daemon.store.delete(current).unwrap();

        daemon.send(Event::PasteRequested);

        assert_eq!(daemon.written_text(), vec![b"b".as_slice()]);
    }

    #[test]
    fn an_image_clip_is_pasted_as_png() {
        let mut daemon = Daemon::new();
        daemon.copy(PNG_MIME, b"png bytes");
        daemon.copy(TEXT_MIME, b"later");

        daemon.send(Event::PasteRequested);

        assert_eq!(daemon.backend.written[0][0].0, PNG_MIME);
    }

    #[test]
    fn the_shortcut_writes_all_stored_formats_on_recall() {
        let mut daemon = Daemon::new();
        daemon.copy_formats(&[(TEXT_MIME, b"rich"), (HTML_MIME, b"<b>rich</b>")]);
        daemon.copy(TEXT_MIME, b"later");

        daemon.send(Event::PasteRequested);

        assert_eq!(
            daemon.backend.written[0],
            vec![
                (TEXT_MIME.to_owned(), b"rich".to_vec()),
                (HTML_MIME.to_owned(), b"<b>rich</b>".to_vec()),
            ]
        );
    }

    #[test]
    fn the_shortcut_records_recall_on_the_recalled_clip() {
        let mut daemon = Daemon::new();
        daemon.copy(TEXT_MIME, b"first");
        daemon.copy(TEXT_MIME, b"second");

        daemon.send(Event::PasteRequested);

        let top = daemon.store.recent(1).unwrap().remove(0);
        assert_eq!((top.preview.as_str(), top.use_count), ("first", 1));
    }

    #[test]
    fn startup_clears_unpinned_clips_when_clear_on_startup_is_enabled() {
        let mut daemon = Daemon::new();
        daemon.copy(TEXT_MIME, b"pinned");
        let pinned_id = daemon.store.recent(1).unwrap()[0].id;
        daemon.store.set_pinned(pinned_id, true).unwrap();
        daemon.copy(TEXT_MIME, b"unpinned");
        let settings = Settings {
            clear_on_startup: true,
            ..Settings::default()
        };
        daemon.store.save_settings(&settings, 10).unwrap();

        apply_startup_settings(&mut daemon.store).unwrap();

        let kept: Vec<String> = daemon
            .store
            .recent(10)
            .unwrap()
            .into_iter()
            .map(|c| c.preview)
            .collect();
        assert_eq!(kept, vec!["pinned"]);
    }

    #[test]
    fn pruning_uses_retention_limits_saved_in_settings() {
        let mut daemon = Daemon::new();
        let settings = Settings {
            max_items: 2,
            ..Settings::default()
        };
        daemon.store.save_settings(&settings, 0).unwrap();
        daemon.copy(TEXT_MIME, b"one");
        daemon.copy(TEXT_MIME, b"two");
        daemon.copy(TEXT_MIME, b"three");

        prune_if_due(&mut daemon.store, 120_000, &mut daemon.state).unwrap();

        let kept: Vec<String> = daemon
            .store
            .recent(10)
            .unwrap()
            .into_iter()
            .map(|c| c.preview)
            .collect();
        assert_eq!(kept, vec!["three", "two"]);
    }

    #[test]
    fn nothing_is_recorded_in_private_mode() {
        let mut daemon = Daemon::new();
        daemon.store.set_private_mode(true).unwrap();

        daemon.copy(TEXT_MIME, b"secret");

        assert!(daemon.store.recent(1).unwrap().is_empty());
    }

    #[test]
    fn copies_from_an_excluded_app_are_not_recorded() {
        let mut daemon = Daemon::new();

        daemon.copy_from("org.keepassxc.KeePassXC", TEXT_MIME, b"hunter2");

        assert!(daemon.store.recent(1).unwrap().is_empty());
    }

    #[test]
    fn old_clips_expire_even_when_nothing_new_is_copied() {
        let mut daemon = Daemon::new();
        daemon.copy(TEXT_MIME, b"from last month");

        prune_if_due(&mut daemon.store, 31 * DAY_MS, &mut daemon.state).unwrap();

        assert!(daemon.store.recent(1).unwrap().is_empty());
    }

    #[test]
    fn pruning_waits_for_the_interval() {
        let mut daemon = Daemon::new();
        daemon.copy(TEXT_MIME, b"kept");
        let last = daemon.state.last_prune.unwrap();

        prune_if_due(&mut daemon.store, last + 1, &mut daemon.state).unwrap();

        assert_eq!(daemon.state.last_prune, Some(last));
    }
}
