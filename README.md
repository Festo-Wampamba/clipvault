<p align="center">
  <img src="docs/images/banner.svg" alt="ClipVault — a clipboard manager you fully own" width="100%">
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: GPL-3.0" src="https://img.shields.io/badge/license-GPL--3.0-5e6ad2"></a>
  <a href="https://github.com/Festo-Wampamba/clipvault/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Festo-Wampamba/clipvault/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Platforms" src="https://img.shields.io/badge/platforms-Windows%20%7C%20Wayland%20%7C%20X11-8a8f98">
  <img alt="Status" src="https://img.shields.io/badge/status-Phase%201%20complete%20%2F%20pre--alpha-5e6ad2">
  <a href="CONTRIBUTING.md"><img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-27a644"></a>
</p>

**ClipVault** is a free, open-source clipboard manager for **Windows 10/11** and **Linux (Wayland and X11)**.
It combines the power-user depth of [Ditto](https://github.com/sabrogden/Ditto) (Windows) with the
clean, keyboard-first panel experience of
[GNOME Clipboard Indicator](https://github.com/Tudmotu/gnome-shell-extension-clipboard-indicator) (Linux),
in one cross-platform app that is **local-first, private by default, and fully under your control**.

> [!NOTE]
> **Project status: Phase 1 complete (headless CLI + all capture backends working); Phase 2 (Tauri desktop UI) is next.**
> Core storage, full-text/regex search, the capture pipeline, the `clipvault` CLI/daemon, the GNOME Shell
> extension, and the Windows, Wayland `data-control`, and X11 backends are implemented and tested on `main`.
> See [§17 Roadmap](#17-roadmap) for what is done and what remains. Contributors are very welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).

---

## Table of contents

1. [Vision](#1-vision)
2. [Feature set — Ditto + GNOME Clipboard Indicator, combined](#2-feature-set)
3. [Supported platforms](#3-supported-platforms)
4. [Architecture overview](#4-architecture-overview)
5. [Clipboard capture backends](#5-clipboard-capture-backends)
6. [Runtime flows](#6-runtime-flows)
7. [Capture pipeline](#7-capture-pipeline)
8. [Data model and storage](#8-data-model-and-storage)
9. [User interface](#9-user-interface)
10. [Security and privacy](#10-security-and-privacy)
11. [Device sync (Phase 4)](#11-device-sync-phase-4)
12. [Technology stack](#12-technology-stack)
13. [Repository layout](#13-repository-layout)
14. [Development setup](#14-development-setup)
15. [CI/CD pipeline](#15-cicd-pipeline)
16. [Packaging and distribution](#16-packaging-and-distribution)
17. [Roadmap](#17-roadmap)
18. [Risks](#18-risks)
19. [Contributing](#19-contributing)
20. [License](#20-license)

---

## 1. Vision

Every time you copy something — a sentence, a screenshot, a link, an emoji, a file — ClipVault keeps it.
Press one hotkey, type a few letters, hit <kbd>Enter</kbd>, and it is pasted back where you were working.

| Principle | What it means in practice |
|---|---|
| **Local-first** | History lives in a SQLite database on your machine. No account, no cloud, no telemetry. |
| **Everything is captured** | Text, Unicode symbols and emoji, images, HTML, RTF, and file lists — every format of a copy is kept. |
| **Keyboard-first** | Hotkey → search → <kbd>Enter</kbd>. Quick-paste slots <kbd>Ctrl</kbd>+<kbd>1</kbd>…<kbd>9</kbd>. Mouse optional. |
| **Private by default** | Password-manager copies are skipped, apps can be excluded, private mode pauses capture. |
| **One app, every desktop** | Same features on Windows, GNOME, KDE Plasma, Sway, Hyprland, and legacy X11. |
| **You own it** | GPL-3.0. Self-hostable sync relay. Your data, your server, your rules. |

---

## 2. Feature set

ClipVault takes the best of both reference apps:

| Feature | Ditto | GNOME Clipboard Indicator | **ClipVault** | Target | Status |
|---|:---:|:---:|:---:|:---:|:---:|
| Text history | ✅ | ✅ | ✅ | MVP | ✅ Built |
| Images | ✅ | ✅ | ✅ with thumbnails | MVP | ✅ Built |
| HTML / RTF / custom formats | ✅ | — | ✅ | MVP | ✅ Built |
| Copied files (file lists) | ✅ | — | ✅ | MVP | ✅ Built |
| Deduplicate (re-copy moves item to top) | ✅ | ✅ | ✅ | MVP | ✅ Built |
| Global hotkey popup | ✅ | ✅ | ✅ | MVP | ⏳ Phase 2 |
| Tray / top-bar indicator | ✅ | ✅ | ✅ | MVP | ⏳ Phase 2 |
| Full-text search | ✅ | ✅ | ✅ (SQLite FTS5) | MVP | ✅ Built |
| Regex search | — | ✅ | ✅ | MVP | ✅ Built |
| Paste into previous window | ✅ | ✅ | ✅ | MVP | ✅ Built (backend + GNOME shortcut; popup in Phase 2) |
| Paste as plain text | ✅ | — | ✅ | MVP | ⏳ Phase 2 |
| Quick-paste by position (1–9) | ✅ | — | ✅ | MVP | ⏳ Phase 2 |
| Pin / favourite items | ✅ (sticky) | ✅ | ✅ | MVP | ✅ Built |
| Private mode (pause capture) | — | ✅ | ✅ | MVP | ✅ Built |
| Exclude apps (e.g. password managers) | ✅ | ✅ | ✅ | MVP | ✅ Built |
| Respect "sensitive content" hints | partial | — | ✅ | MVP | ✅ Built |
| History limits (count / age / size) + auto-clear | ✅ | ✅ | ✅ | MVP | ✅ Built (limits; UI + boot-clear in Phase 2) |
| Terminal-aware paste | — | ✅ | ✅ | MVP | ⏳ Phase 2 |
| Groups / folders | ✅ | — | ✅ | v0.2 | 📋 Planned |
| Tags | — | ✅ | ✅ | v0.2 | 📋 Planned |
| Edit entries | ✅ | ✅ | ✅ | v0.2 | 📋 Planned |
| Multi-select paste | ✅ | — | ✅ | v0.2 | 📋 Planned |
| Text transforms (trim, case, strip formatting) | ✅ (scripts) | — | ✅ | v0.2 | 📋 Planned |
| Encrypted history at rest | — | — | ✅ (OS keyring) | v0.2 | 📋 Planned |
| Export / import | ✅ | — | ✅ | v0.2 | 📋 Planned |
| LAN sync between your devices | ✅ (send to friends) | — | ✅ end-to-end encrypted | v0.3 | 📋 Planned |
| Self-hosted relay sync | — | — | ✅ end-to-end encrypted | v0.3 | 📋 Planned |
| Portable mode (Windows) | ✅ | — | ✅ | v1.0 | 📋 Planned |
| Windows **and** Linux | — | — | ✅ | MVP | ✅ Built (Windows runtime manual test pending) |

```mermaid
mindmap
  root((ClipVault))
    Capture
      Text and Unicode
      Images
      HTML and RTF
      File lists
      Source app
    Find
      Hotkey popup
      Full-text search
      Regex search
      Filters by type
    Paste
      Previous window
      Plain text
      Quick slots 1-9
      Multi-paste
    Organise
      Pins
      Groups
      Tags
      Edit
    Privacy
      Private mode
      Excluded apps
      Sensitive hints
      Encryption at rest
    Sync
      LAN peer to peer
      Self-hosted relay
      End-to-end encrypted
```

---

## 3. Supported platforms

| Platform | Session | Capture mechanism | Paste-back mechanism | Global hotkey | Status |
|---|---|---|---|---|---|
| **Windows 11 / 10** | Win32 | `AddClipboardFormatListener` → `WM_CLIPBOARDUPDATE` | `SendInput` (<kbd>Ctrl</kbd>+<kbd>V</kbd>) | `RegisterHotKey` | MVP |
| **GNOME** (Ubuntu, Fedora…) | Wayland | ClipVault **GNOME Shell extension** → D-Bus | Extension virtual keyboard | Extension keybinding | MVP |
| **KDE Plasma 6** | Wayland | `ext-data-control-v1` | XDG RemoteDesktop portal (libei) | XDG GlobalShortcuts portal | MVP |
| **Sway / river / other wlroots** | Wayland | `ext-data-control-v1` or `zwlr-data-control-v1` | `virtual-keyboard-unstable-v1` | Compositor bind → `clipvault toggle` | MVP |
| **Hyprland** | Wayland | `ext-data-control-v1` or `zwlr-data-control-v1` | `virtual-keyboard-unstable-v1` | GlobalShortcuts portal or `bind` → `clipvault toggle` | MVP |
| **Any desktop on Xorg** (legacy) | X11 | XFixes `SelectionNotify` | XTest | `XGrabKey` | MVP |
| **macOS** | — | `NSPasteboard.changeCount` polling | `CGEvent` | Carbon hotkey | Later |

> [!IMPORTANT]
> **Why GNOME needs an extension.** GNOME's compositor (Mutter) does not implement the Wayland
> *data-control* protocols, so no ordinary app can observe the clipboard in the background on GNOME
> Wayland. This is a deliberate security design, and it is the reason GNOME Clipboard Indicator itself
> runs *inside* GNOME Shell. ClipVault ships a small, auditable GNOME Shell extension that forwards
> clipboard events to the ClipVault app over D-Bus. On every other Wayland compositor the app talks to
> the compositor directly.

**About Xorg:** GNOME and Ubuntu have dropped the Xorg session from their defaults, and KDE is moving the
same way, so Wayland is the primary Linux target. The X11 backend is kept for users on older releases and
for distributions that still ship Xorg — it is small and cheap to maintain.

---

## 4. Architecture overview

<p align="center">
  <img src="docs/images/architecture.svg" alt="ClipVault layered architecture" width="100%">
</p>

ClipVault is **one Rust process** (a Tauri 2 tray app) plus, on GNOME only, **one GJS shell extension**.
There is no background server: the tray app *is* the daemon, and the popup window is a hidden webview
that is shown on the hotkey.

```mermaid
flowchart TB
    subgraph OS["Operating system clipboards"]
        WIN["Windows clipboard<br/>(Win32)"]
        WLD["Wayland compositor<br/>(KDE, Sway, Hyprland)"]
        X11["X server<br/>(Xorg / XWayland)"]
        GS["GNOME Shell<br/>(Mutter)"]
    end

    EXT["ClipVault GNOME Shell extension<br/>(GJS)"]
    GS -- "Meta.Selection owner-changed" --> EXT

    subgraph APP["ClipVault app — single Rust process (Tauri 2)"]
        direction TB
        subgraph CAP["clipvault-capture"]
            B1["win32 backend"]
            B2["data-control backend"]
            B3["x11 backend"]
            B4["gnome-bridge backend<br/>(p2p D-Bus socket)"]
        end
        PIPE["Capture pipeline<br/>filter → normalise → hash → dedupe"]
        CORE["clipvault-core<br/>clip store, search, retention"]
        CMD["Tauri commands + events"]
        UI["Popup UI and settings<br/>(React + TypeScript webview)"]
        TRAY["Tray icon / indicator"]
        HK["Global hotkey"]
    end

    DB[("SQLite + FTS5<br/>clipvault.db")]
    BLOB[["Blob store<br/>images, large payloads"]]

    WIN --> B1
    WLD --> B2
    X11 --> B3
    EXT -- "p2p D-Bus: org.clipvault.Bridge1" --> B4

    B1 & B2 & B3 & B4 --> PIPE --> CORE
    CORE <--> DB
    CORE <--> BLOB
    CORE <--> CMD <--> UI
    HK --> UI
    TRAY --> UI
    UI -- "recall clip #n" --> CAP
    CAP --> WIN & WLD & X11
    CAP -- "p2p D-Bus: SetClipboard + Paste()" --> EXT
```

### Components

| Component | Language | Responsibility | Status |
|---|---|---|---|
| `clipvault-core` | Rust | Clip model, SQLite schema and migrations, capture pipeline (filter, normalise, thumbnail), full-text and regex search, dedupe, retention, settings. No OS code. | ✅ Built |
| `clipvault-capture` | Rust | One `ClipboardBackend` implementation per platform (`win32`, `data_control`, `x11`, `gnome`), chosen at runtime. Emits `RawClip` events and handles write-back + paste injection (no separate `clipvault-paste` crate). | ✅ Built |
| `clipvault-cli` | Rust | Headless `clipvault` binary: background recorder (`clipvault run`) and terminal history management (`list`, `search`, `pin`, `unpin`, `delete`, `clear`, `private`). | ✅ Built |
| `extensions/gnome-shell` | JavaScript (GJS) | GNOME 46 only: spawns `clipvault run` over a one-time private p2p D-Bus socket, watches the selection, forwards formats and source app, performs paste-back, auto-restarts on crash, stays active across screen lock. | ✅ Built (top-bar UI in Phase 2) |
| `apps/desktop` | Rust + TypeScript | Tauri 2 shell: tray, hotkey, window management, commands bridge, React UI. | ⏳ Phase 2 |
| `apps/relay` | Rust | Optional self-hosted sync relay that stores only end-to-end-encrypted blobs. | 📋 v0.3 |

---

## 5. Clipboard capture backends

At start-up the app inspects the session and picks exactly one backend:

```mermaid
flowchart TD
    S([App start]) --> W{Windows?}
    W -- yes --> WIN[win32 backend]
    W -- no --> WL{"WAYLAND_DISPLAY set?"}
    WL -- no --> XD{"DISPLAY set?"}
    XD -- yes --> X11[x11 backend<br/>XFixes]
    XD -- no --> ERR[["No graphical session —<br/>exit with clear error"]]
    WL -- yes --> GN{"XDG_CURRENT_DESKTOP<br/>contains GNOME?"}
    GN -- yes --> EXTQ{"GNOME extension<br/>on D-Bus?"}
    EXTQ -- yes --> GB[gnome-bridge backend]
    EXTQ -- no --> HELP[["Show one-click guide:<br/>install / enable extension"]]
    GN -- no --> EXTDC{"Compositor advertises<br/>ext-data-control-v1?"}
    EXTDC -- yes --> DC[data-control backend<br/>ext protocol]
    EXTDC -- no --> WLR{"zwlr-data-control-v1?"}
    WLR -- yes --> DC2[data-control backend<br/>wlr protocol]
    WLR -- no --> XW[["Fallback: x11 backend via XWayland<br/>(captures X11 apps only) + warning"]]
```

All backends implement one small trait, so the rest of the app never knows which OS it is on:

```rust
/// Implemented once per platform. Lives in crates/clipvault-capture.
pub trait ClipboardBackend: Send {
    /// Start watching; every clipboard change or paste trigger is sent as an Event.
    /// Copies flagged as sensitive by password managers are filtered before emitting.
    fn watch(&mut self, tx: Sender<Event>) -> Result<()>;
    /// Put a clip format on the system clipboard.
    fn write(&mut self, mime: &str, data: &[u8]) -> Result<()>;
    /// Inject Ctrl+V into the focused window.
    fn paste(&mut self) -> Result<()>;
}

pub struct RawClip {
    pub formats: Vec<(String, Vec<u8>)>, // e.g. text/plain;charset=utf-8, text/html, image/png
    pub source_app: Option<String>,      // process path / WM_CLASS / app-id when exposed
}
```

### Format mapping

| ClipVault MIME | Windows clipboard format | Wayland / X11 MIME |
|---|---|---|
| `text/plain;charset=utf-8` | `CF_UNICODETEXT` | `text/plain;charset=utf-8`, `UTF8_STRING` |
| `text/html` | `HTML Format` (CF_HTML header stripped) | `text/html` |
| `text/rtf` | `Rich Text Format` | `text/rtf`, `application/rtf` |
| `image/png` | `PNG`, else `CF_DIBV5` / `CF_DIB` → encoded to PNG | `image/png` (others converted) |
| `text/uri-list` | `CF_HDROP` | `text/uri-list`, `x-special/gnome-copied-files` |
| *sensitive hint* | `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory = 0` | `x-kde-passwordManagerHint = secret` |

Symbols and emoji are plain UTF-8 text and need no special handling — the store is UTF-8 end to end.

---

## 6. Runtime flows

### 6.1 Capturing a copy

```mermaid
sequenceDiagram
    autonumber
    actor U as User
    participant App as Any application
    participant OS as OS clipboard
    participant BE as Capture backend
    participant P as Capture pipeline
    participant C as clipvault-core
    participant DB as SQLite + blobs
    participant UI as Popup UI

    U->>App: Ctrl+C
    App->>OS: offer formats (text, html, png…)
    OS-->>BE: change notification
    BE->>OS: read every offered format
    BE->>P: RawClip { formats, source_app, sensitive }
    P->>P: drop if private mode / excluded app / sensitive
    P->>P: normalise (DIB→PNG, strip CF_HTML header)
    P->>P: BLAKE3 hash of canonical payload
    P->>C: upsert(clip)
    alt hash already stored
        C->>DB: bump last_used_at (moves to top)
    else new clip
        C->>DB: insert clip + formats, write image blob, make thumbnail
        C->>DB: enforce retention limits
    end
    C-->>UI: event "history-changed"
```

### 6.2 Recalling and pasting

```mermaid
sequenceDiagram
    autonumber
    actor U as User
    participant HK as Global hotkey
    participant UI as Popup UI
    participant C as clipvault-core
    participant BE as clipvault-capture
    participant OS as OS clipboard / input
    participant T as Previous window

    U->>HK: Ctrl+` (default)
    HK->>UI: remember focused window, show popup
    U->>UI: type "invoice"
    UI->>C: search("invoice")
    C-->>UI: ranked clips (FTS5 + recency)
    U->>UI: Enter (or Shift+Enter = plain text)
    UI->>BE: recall(clip_id, plain = false)
    BE->>OS: write formats to clipboard (suppressing self-capture)
    BE->>UI: hide popup, restore focus to previous window
    BE->>OS: inject Ctrl+V (Ctrl+Shift+V for Linux terminals)
    OS->>T: paste
    Note over BE,OS: GNOME: write + inject are done by the shell extension over p2p D-Bus
```

---

## 7. Capture pipeline

Every clip passes through the same pipeline, regardless of platform:

```mermaid
stateDiagram-v2
    [*] --> Received
    Received --> Dropped: private mode on
    Received --> Dropped: source app excluded
    Received --> Dropped: sensitive hint
    Received --> Dropped: larger than max clip size
    Received --> Normalised
    Normalised --> Hashed
    Hashed --> Bumped: hash exists
    Hashed --> Stored: new hash
    Stored --> Pruned: over count, age or size limit
    Bumped --> [*]
    Stored --> [*]
    Pruned --> [*]
    Dropped --> [*]
```

| Setting | Default | Notes |
|---|---|---|
| Max history items | 500 | Pinned items never count toward the limit. |
| Max age | 30 days | `0` = keep forever. |
| Max single clip size | 20 MB | Larger copies are skipped with a tray notice. |
| Max total storage | 1 GB | Oldest unpinned blobs are pruned first. |
| Clear on start-up | off | Clipboard Indicator's "clear at boot". |
| Private mode | off | Toggle from tray, popup, or `clipvault private on`. |

---

## 8. Data model and storage

```mermaid
erDiagram
    CLIP ||--|{ CLIP_FORMAT : "has formats"
    CLIP }o--o| CLIP_GROUP : "belongs to"
    CLIP ||--o{ CLIP_TAG : "tagged"
    TAG ||--o{ CLIP_TAG : "applied"

    CLIP {
        integer id PK
        text content_hash UK "BLAKE3 of canonical payload"
        text kind "text | image | html | rtf | files"
        text preview "first 500 chars, or image size"
        text source_app
        integer byte_size
        integer pinned "0 or 1"
        integer use_count
        integer group_id FK
        integer created_at "unix ms"
        integer last_used_at "unix ms"
    }
    CLIP_FORMAT {
        integer id PK
        integer clip_id FK
        text mime
        blob inline_data "payloads up to 64 KB"
        text blob_path "larger payloads, by hash"
        integer byte_size
    }
    CLIP_GROUP {
        integer id PK
        text name
        integer parent_id FK
        integer sort_order
    }
    TAG {
        integer id PK
        text name UK
    }
    CLIP_TAG {
        integer clip_id FK
        integer tag_id FK
    }
```

Plus a `clip_fts` FTS5 virtual table over `preview` and full text, a `setting` key/value table, and an
`excluded_app` table. Schema changes ship as numbered SQL migrations.

### On-disk layout

| OS | Location |
|---|---|
| Linux | `$XDG_DATA_HOME/clipvault/` (default `~/.local/share/clipvault/`) |
| Windows | `%APPDATA%\ClipVault\` (or next to the `.exe` in portable mode) |

```text
clipvault/
├── clipvault.db            # SQLite (WAL mode, FTS5, inline payloads <= 64 KiB, 256 px PNG thumbnails)
├── clipvault.lock          # exclusive lock ensuring one `clipvault run` recorder at a time
└── blobs/ab/abcdef…        # payloads > 64 KiB, content-addressed by BLAKE3 hash
```

---

## 9. User interface

### 9.1 Hotkey popup

<p align="center">
  <img src="docs/images/ui-popup-sketch.svg" alt="Sketch of the ClipVault popup window" width="100%">
</p>

### 9.2 GNOME top-bar indicator

<p align="center">
  <img src="docs/images/ui-gnome-panel-sketch.svg" alt="Sketch of the ClipVault GNOME top-bar menu" width="70%">
</p>

The UI follows a dark-canvas design system (near-black canvas, light-grey text, a single lavender-blue
accent `#5e6ad2`) with a light theme that follows the OS setting.

### 9.3 Keyboard shortcuts

| Action | Default shortcut |
|---|---|
| Open / close popup | <kbd>Ctrl</kbd>+<kbd>`</kbd> (configurable) |
| Navigate | <kbd>↑</kbd> <kbd>↓</kbd>, <kbd>PgUp</kbd> <kbd>PgDn</kbd>, <kbd>Home</kbd> <kbd>End</kbd> |
| Paste selected | <kbd>Enter</kbd> or double-click |
| Paste as plain text | <kbd>Shift</kbd>+<kbd>Enter</kbd> |
| Quick-paste item 1–9 | <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>Ctrl</kbd>+<kbd>9</kbd> |
| Pin / unpin | <kbd>Ctrl</kbd>+<kbd>P</kbd> |
| Edit | <kbd>Ctrl</kbd>+<kbd>E</kbd> |
| Tag | <kbd>Ctrl</kbd>+<kbd>T</kbd> |
| Delete | <kbd>Del</kbd> |
| Filter by type | <kbd>Tab</kbd> cycles All → Text → Images → Links → Files → Pinned |
| Regex search | Wrap the query in slashes: `/inv-\d+/` |
| Toggle private mode | <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> |

### 9.4 Command line

`clipvault` (`crates/clipvault-cli`) is already usable from the terminal today, sharing the same SQLite database directly (no extra socket):

```bash
clipvault run              # record clipboard history in the background (started by the GNOME extension on GNOME)
clipvault list [N]         # show the N most recent clips (default 20), newest first
clipvault search QUERY     # word-prefix search, or /pattern/ for regex
clipvault pin ID           # keep a clip forever
clipvault unpin ID         # let a clip expire again
clipvault delete ID        # remove a clip and wipe it from disk
clipvault clear            # clear all unpinned history
clipvault private [on|off] # pause/resume recording, or print current state
```

`clipvault toggle` (to show/hide the popup from Sway/Hyprland keybindings) will be added with the Phase 2 desktop UI.

---

## 10. Security and privacy

A clipboard manager sees passwords, tokens, and personal data. ClipVault treats that seriously.

| Threat | Mitigation |
|---|---|
| Password-manager copies stored in history | Honour the Windows exclusion formats (`ExcludeClipboardContentFromMonitorProcessing`, `Clipboard Viewer Ignore`, `CanIncludeInClipboardHistory = 0`) and the `x-kde-passwordManagerHint` MIME type; ship a built-in excluded-apps list (KeePassXC, KeePass, Bitwarden, 1Password) plus user-configurable app exclusions matched against the reported source app. |
| Deleted secrets left on disk | History folders are created `0700` on Unix; SQLite runs with `secure_delete = ON` and FTS5 `secure-delete = 1`; deletes unlink unreferenced blobs after commit and truncate the WAL (`PRAGMA wal_checkpoint(TRUNCATE)`). Optional full-database encryption at rest (SQLCipher + OS keyring) arrives in v0.2. |
| Clipboard data leaving the machine | No network code in the MVP. Sync (v0.3) is opt-in and end-to-end encrypted — the relay only stores ciphertext. |
| Malicious D-Bus caller on Linux | Trust comes from the process tree, not the shared session bus. On GNOME, the shell extension spawns `clipvault run` with a clean environment, opens a one-time peer-to-peer D-Bus Unix socket in a private `0700` runtime folder, accepts only the spawned child's kernel-reported PID (`SO_PEERCRED`), and immediately deletes the socket. `clipvault` marks itself non-dumpable, verifies its parent is `/usr/bin/gnome-shell` with no debugger attached, and requires Yama `ptrace_scope >= 1`. See [extensions/gnome-shell/README.md](extensions/gnome-shell/README.md). |
| Shell freeze or memory exhaustion on crafted/huge images | Each format is capped at 20 MB in the extension and capture backends before transfer; GNOME Shell never decodes images; `clipvault-core` caps image decoding at 16 384 px per side and 128 MiB allocation. Wayland/X11 selection reads use non-blocking pipes/events with a 2 s timeout so a stalled app cannot freeze capture. |
| Supply-chain risk | `cargo deny` ([deny.toml](deny.toml)) and Dependabot updates in CI, pinned release action SHAs, signed release artifacts. |
| Telemetry | None. Not now, not later. |

Report vulnerabilities privately — see [SECURITY.md](SECURITY.md).

---

## 11. Device sync (Phase 4)

Sync is **optional** and arrives after the MVP. ClipVault never needs a server to work.

```mermaid
flowchart LR
    subgraph LAN["Same network — peer to peer"]
        A["Laptop<br/>ClipVault"] <-- "mDNS discovery<br/>QUIC + Noise, E2E encrypted" --> B["Desktop<br/>ClipVault"]
    end

    subgraph NET["Anywhere — via your own server"]
        C["Phone / work PC<br/>ClipVault"]
        R[("ClipVault relay<br/>Rust + axum<br/>stores ciphertext only")]
    end

    A -- "HTTPS / WebSocket<br/>encrypted envelopes" --> R
    C -- "HTTPS / WebSocket<br/>encrypted envelopes" --> R
```

```mermaid
sequenceDiagram
    autonumber
    participant D1 as Device A
    participant R as Relay (your server)
    participant D2 as Device B
    Note over D1,D2: Pairing: Device A shows a QR code / 6-word code.<br/>Both derive a shared sync key (X25519) — the relay never sees it.
    D1->>D1: new clip → encrypt with XChaCha20-Poly1305
    D1->>R: PUT envelope {device, seq, ciphertext}
    R-->>D2: push over WebSocket
    D2->>D2: decrypt, dedupe by hash, insert
```

**Relay deployment (your server):** a single static Rust binary, or Docker Compose, behind Caddy for
automatic HTTPS, on Ubuntu 24.04. Storage is SQLite (or PostgreSQL for many users). Envelopes expire
after a configurable time.

---

## 12. Technology stack

### Languages

| Language | Where | Why |
|---|---|---|
| **Rust** (stable, edition 2024) | Core, capture, paste, Tauri back end, relay | Memory-safe, fast, tiny always-on footprint, first-class Win32 / Wayland / X11 / D-Bus crates. |
| **TypeScript** | Popup and settings UI | Fast iteration on a rich, searchable UI. |
| **JavaScript (GJS)** | GNOME Shell extension | The only language GNOME Shell extensions can be written in. |
| **SQL** | Schema and migrations | SQLite with FTS5. |

### Frameworks, libraries, and tools

| Area | Choice |
|---|---|
| App shell | [Tauri 2](https://tauri.app) — tray, windows, installers, updater |
| Tauri plugins | `global-shortcut`, `single-instance`, `autostart`, `updater`, `notification` |
| UI | React 19 + TypeScript + Vite, built with **pnpm** |
| Windows APIs | [`windows`](https://crates.io/crates/windows) crate (clipboard listener, `SendInput`, `RegisterHotKey`) |
| Wayland | `wayland-client` + `wayland-protocols` (ext / wlr data-control, virtual keyboard), [`wl-clipboard-rs`](https://crates.io/crates/wl-clipboard-rs) |
| X11 | [`x11rb`](https://crates.io/crates/x11rb) (XFixes, XTest) |
| D-Bus / portals | [`zbus`](https://crates.io/crates/zbus), [`ashpd`](https://crates.io/crates/ashpd) (GlobalShortcuts, RemoteDesktop portals) |
| Storage | [`rusqlite`](https://crates.io/crates/rusqlite) (bundled SQLite, FTS5; SQLCipher for encryption at rest) |
| Hashing | [`blake3`](https://crates.io/crates/blake3) |
| Images | [`image`](https://crates.io/crates/image) (DIB → PNG, thumbnails) |
| Async / logging | `tokio`, `tracing` |
| Secrets | [`keyring`](https://crates.io/crates/keyring) |
| Sync (v0.3) | `quinn` (QUIC), `snow` (Noise), `chacha20poly1305`, `mdns-sd`, `axum` (relay) |
| Testing | `cargo test`, `insta` snapshots, Vitest (UI), headless Sway and Xvfb in CI for backend integration tests |
| Quality | `rustfmt`, `clippy -D warnings`, `cargo deny`, ESLint, Prettier, markdownlint |
| CI/CD | GitHub Actions (unlimited free minutes for public repositories), `tauri-action` for releases |

### Why Rust + Tauri — and what was rejected

| Option | Verdict |
|---|---|
| **Rust + Tauri 2** | ✅ **Chosen.** ~10 MB installer, low idle memory, native OS APIs in Rust, modern web UI, built-in installer and updater tooling. |
| C++ + Qt (the CopyQ approach) | Mature and native, but slower to develop, harder for new contributors, heavier licensing and build setup. |
| C++ + MFC (the Ditto approach) | Windows-only. |
| Electron | ~150 MB and hundreds of MB of RAM for an app that runs all day. Too heavy. |
| Python + Qt | Packaging pain and slow image handling. |
| Flutter | Weak tray, global-hotkey, and Wayland clipboard support on desktop. |

---

## 13. Repository layout

Current and planned structure:

```text
clipvault/
├── Cargo.toml                    # Rust workspace (edition 2024, MSRV 1.89)
├── crates/
│   ├── clipvault-core/           # ✅ model, SQLite + FTS5 + blobs, capture pipeline, retention
│   ├── clipvault-capture/        # ✅ ClipboardBackend + win32 / data_control / x11 / gnome
│   └── clipvault-cli/            # ✅ headless `clipvault` CLI & background recorder daemon
├── extensions/
│   └── gnome-shell/              # ✅ clipvault@festo-wampamba.github.io (GJS, GNOME 46)
├── apps/
│   ├── desktop/                  # ⏳ Phase 2: Tauri 2 app (src-tauri + React/TypeScript UI)
│   └── relay/                    # 📋 v0.3: self-hosted sync relay
├── GLOSSARY.md                   # ✅ canonical domain vocabulary
├── docs/
│   ├── adr/                      # ✅ Architecture Decision Records
│   └── images/                   # ✅ diagrams and UI sketches
└── .github/                      # ✅ CI/CD workflows, issue and PR templates
```

---

## 14. Development setup

### Prerequisites

| Tool | Version | Install |
|---|---|---|
| Rust | stable | `curl https://sh.rustup.rs -sSf \| sh` |
| Node.js | 20 or newer | [nodejs.org](https://nodejs.org) or `nvm` |
| pnpm | 9 or newer | `corepack enable` |
| Tauri CLI | 2.x | `cargo install tauri-cli --version "^2"` |

**Ubuntu 24.04 / Debian:**

```bash
sudo apt install build-essential pkg-config libssl-dev libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev librsvg2-dev libxdo-dev libxcb-xfixes0-dev
```

**Fedora:**

```bash
sudo dnf install webkit2gtk4.1-devel openssl-devel libappindicator-gtk3-devel librsvg2-devel libxdo-devel
```

**Windows 10/11:** install the
[Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the
*Desktop development with C++* workload. WebView2 is built into Windows 11 (installer bootstraps it on 10).

**GNOME extension development:** GNOME 46 or newer (Ubuntu 24.04 ships 46). Nested shell for testing:
`dbus-run-session -- gnome-shell --nested --wayland` (GNOME 46–48) or `gnome-shell --devkit` (GNOME 49+).

### Build and run

```bash
git clone https://github.com/Festo-Wampamba/clipvault.git
cd clipvault
cargo test --workspace            # run all Rust tests (124 tests)
cargo build -p clipvault-cli      # build the headless `clipvault` binary
./target/debug/clipvault run      # start recording (KDE/Sway/Hyprland/X11/Windows)
./target/debug/clipvault list     # inspect recorded history
```

On **GNOME Wayland**, GNOME Shell launches `clipvault run` through the companion extension — see
[extensions/gnome-shell/README.md](extensions/gnome-shell/README.md) for setup instructions.
Once `apps/desktop` lands in Phase 2, `pnpm install && cargo tauri dev` will launch the desktop UI.

---

## 15. CI/CD pipeline

GitHub Actions is free and unlimited for public repositories, on Linux, Windows, and macOS runners.

```mermaid
flowchart LR
    PR["Pull request / push to main"] --> DOCS["docs<br/>markdownlint"]
    PR --> RUST["rust — Ubuntu 24.04 + Windows<br/>fmt · clippy · test"]
    PR --> UIJ["ui<br/>pnpm lint · test · build"]
    PR --> DENY["supply chain<br/>cargo deny"]
    DOCS & RUST & UIJ & DENY --> OK{All green?}
    OK -- yes --> MERGE["Merge to main"]
    TAG["Tag v*.*.*"] --> REL["release — tauri-action<br/>Windows: MSI + NSIS<br/>Linux: deb · rpm · AppImage"]
    REL --> SIGN["Sign artifacts<br/>(SignPath for Windows, minisign for updater)"]
    SIGN --> GHR["Draft GitHub Release<br/>+ updater manifest"]
    GHR --> STORES["Publish: winget · Microsoft Store ·<br/>Flathub · extensions.gnome.org"]
```

| Workflow | Trigger | Jobs |
|---|---|---|
| [`ci.yml`](.github/workflows/ci.yml) | Push to `main`, every PR | Markdown lint; Rust fmt / clippy / test on Ubuntu 24.04 and Windows; UI lint / test / build. Code jobs switch on automatically once `Cargo.toml` / `package.json` exist. |
| [`release.yml`](.github/workflows/release.yml) | Tag `v*.*.*` | Build installers on Ubuntu and Windows with `tauri-action`, attach to a draft GitHub Release. |
| [`dependabot.yml`](.github/dependabot.yml) | Weekly | Keeps GitHub Actions and Cargo dependencies current (npm/pnpm added when `apps/desktop` lands). |

---

## 16. Packaging and distribution

| Channel | Format | Notes |
|---|---|---|
| GitHub Releases | `.msi`, `.exe` (NSIS), `.deb`, `.rpm`, `.AppImage` | Primary channel; auto-updater reads the signed manifest. |
| winget | Manifest PR to `microsoft/winget-pkgs` | `winget install ClipVault.ClipVault` |
| Microsoft Store | MSIX | Optional. |
| Flathub | Flatpak | Clipboard access inside the sandbox needs care; ship after `.deb` / AppImage. |
| extensions.gnome.org | Zip | Required for GNOME users; reviewed by GNOME. |
| AUR | `PKGBUILD` | Community-maintained. |

**Code signing:** Windows builds are signed for free through [SignPath Foundation](https://signpath.org)
(open-source program, the same route Ditto uses); updater bundles are signed with Tauri's minisign key.

---

## 17. Roadmap

```mermaid
gantt
    title ClipVault roadmap (solo-developer estimate)
    dateFormat YYYY-MM-DD
    axisFormat %b %d
    section Phase 0 — De-risk
    Spike — Windows + GNOME capture and paste :p0, 2026-11-09, 7d
    section Phase 1 — Core (MVP)
    Workspace, core, SQLite, pipeline         :p1, after p0, 14d
    Backends — win32, data-control, x11, GNOME :p1b, after p0, 21d
    section Phase 2 — UI (MVP)
    Tray, hotkey, popup, search, paste        :p2, after p1b, 21d
    MVP release v0.1                          :milestone, m1, after p2, 0d
    section Phase 3 — Power features
    Groups, tags, edit, multi-paste, crypto   :p3, after p2, 14d
    section Phase 4 — Sync
    LAN sync + self-hosted relay              :p4, after p3, 21d
    section Phase 5 — Publish
    Signing, stores, extension review, v1.0   :p5, after p4, 14d
```

### Milestones

- [x] **Phase 0 — De-risk (#6):** proved text + image capture and paste-back on GNOME 46 Wayland via the hardened p2p shell extension and on Windows.
- [x] **Phase 1 — Core & Backends (#7–#13):** `clipvault-core` SQLite + FTS5 + blob store (#7), capture pipeline + thumbnails + safe decoding (#8), headless `clipvault` CLI & daemon (#9, #10), Wayland `ext-data-control-v1` / `zwlr-data-control-v1` + virtual-keyboard / KDE `RemoteDesktop` portal + X11 XFixes / `INCR` / XTest backends (#11), GNOME/Windows/X11 platform hardening (#12), and docs, glossary, ADRs, `deny.toml` supply-chain checks & Cargo Dependabot (#13). *(Windows 11 manual smoke test pending access to a Windows PC.)*
- [ ] **Phase 2 — Desktop UI (`v0.1` MVP):** `apps/desktop` Tauri 2 + React 19 popup, system tray & GNOME top-bar indicator, global hotkey, type filter tabs, quick-paste slots 1–9, paste as plain text, terminal-aware paste, and settings UI.
- [ ] **Phase 3 — Power features (`v0.2`):** groups, tags, editing, multi-paste, text transforms, encryption at rest (SQLCipher + OS keyring), export / import.
- [ ] **Phase 4 — Sync (`v0.3`):** end-to-end encrypted LAN peer-to-peer sync and optional self-hosted relay (`apps/relay`).
- [ ] **Phase 5 — Publish (`v1.0`):** signed installers in every channel, GNOME extension published to `extensions.gnome.org`, Windows portable mode, docs site.

---

## 18. Risks

| Risk | Level | Mitigation |
|---|---|---|
| GNOME Wayland blocks background clipboard access | **High** | Companion shell extension; proven first in Phase 0. |
| Sensitive data stored in history | **High** | Sensitive hints, excluded apps, private mode, optional encryption. |
| Keystroke injection limited on Wayland | Medium | Per-compositor injection (virtual keyboard, RemoteDesktop portal, GNOME extension); fallback = copy + notify "press Ctrl+V". |
| Antivirus false positives (clipboard + keystroke app) | Medium | Code signing, standard APIs only, reproducible builds. |
| Large images cause lag | Medium | Size cap, off-thread encoding, thumbnails, FD passing on GNOME. |
| Flatpak sandbox clipboard limits | Medium | `.deb` / `.rpm` / AppImage first. |
| GNOME extension review delays | Low | Keep the extension small, readable, and dependency-free. |
| GPL code reuse confusion | Low | Ditto and Clipboard Indicator are studied for features only; ClipVault is written from scratch. |

---

## 19. Contributing

ClipVault is built in the open and welcomes contributors of every level — Rust, TypeScript, GJS, design,
docs, packaging, and testing on your desktop. Start with [CONTRIBUTING.md](CONTRIBUTING.md) and the
issues labelled **good first issue**. Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## 20. License

ClipVault is free software, licensed under the [GNU General Public License v3.0](LICENSE).
You may use, study, share, and modify it; distributed modified versions must remain under the GPL-3.0.

*Inspired by, but not derived from, [Ditto](https://github.com/sabrogden/Ditto) and
[GNOME Clipboard Indicator](https://github.com/Tudmotu/gnome-shell-extension-clipboard-indicator).*
