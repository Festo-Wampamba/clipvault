# Single-process desktop app owning capture, tray, and popup

Status: accepted

The Phase 2 desktop application (`apps/desktop`, Tauri 2) will embed clipboard capture, storage, tray management, and the popup webview in a single Rust process rather than running a separate background recorder daemon alongside a separate UI process. On GNOME Wayland, the shell extension trusts only the direct child process it spawns on a one-time peer-to-peer D-Bus socket, and that same socket is required both to watch the clipboard and to write/paste during a **Recall**; keeping capture and UI in one process preserves that trust boundary without introducing a second local IPC channel to secure. `clipvault-cli` remains a thin command-line interface operating on the same **Vault** (and signaling the running desktop app for `clipvault toggle`).

## Considered Options

- **Single-process Tauri app (chosen):** No second IPC attack surface, in-process live updates to the popup, and one binary for GNOME Shell to launch. Trade-off: idle memory includes the desktop shell (mitigable later by creating/destroying the popup webview on demand).
- **Separate headless daemon + Tauri UI:** Lower idle RAM when the popup is closed, but requires designing, authenticating, and securing a new local IPC protocol so the UI can trigger privileged clipboard writes and pastes through the daemon.
