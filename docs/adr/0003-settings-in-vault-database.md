# Store all user settings in the Vault database

Status: accepted

All user settings—**Retention** limits, **Private Mode**, **Excluded Apps**, global hotkey, theme, and clear-on-startup—will live in `clipvault.db` inside the **Vault** directory rather than splitting UI preferences into a separate JSON or TOML file under `$XDG_CONFIG_HOME`. Because both the desktop app and `clipvault-cli` already share `clipvault.db` via SQLite WAL transactions, keeping every setting there guarantees a single atomic source of truth and makes Windows portable mode (keeping the entire **Vault** next to the executable) work without extra config discovery rules.

## Considered Options

- **All settings in `clipvault.db` (chosen):** One atomic source of truth shared by CLI and UI, zero drift, trivial portable mode, no second config parser or file watcher. Trade-off: settings are not directly hand-editable as a text file (mitigated by CLI subcommands and the Settings UI).
- **Split SQLite state + `$XDG_CONFIG_HOME` TOML/JSON:** Hand-editable UI preferences, but requires syncing two stores across CLI and UI and handling separate paths in portable mode.
