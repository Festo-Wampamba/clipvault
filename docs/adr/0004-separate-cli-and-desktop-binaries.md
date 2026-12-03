# Separate console CLI and desktop app binaries sharing `clipvault-core`

Status: accepted

ClipVault ships two binaries sharing `clipvault-core`: the Tauri 2 desktop application (`apps/desktop`, which handles capture, tray, popup, and `--toggle` wakeup via `tauri-plugin-single-instance`) and the thin console binary (`clipvault-cli`, which provides `list`, `search`, `pin`, `unpin`, `delete`, `clear`, `private`, headless `run`, and `toggle`). Folding terminal commands into the GUI executable would break stdout/stderr attachment on Windows (where GUI-subsystem binaries do not attach cleanly to the caller's PowerShell or Command Prompt) and would force headless Linux users to pull in WebKitGTK.

## Consequences

- `clipvault toggle` works on Sway and Hyprland by invoking the desktop binary with `--toggle`, reusing `tauri-plugin-single-instance` rather than introducing a custom local IPC protocol.
- Both binaries operate directly on the same **Vault** (`clipvault.db`), with `clipvault.lock` preventing two recorders from running simultaneously.
