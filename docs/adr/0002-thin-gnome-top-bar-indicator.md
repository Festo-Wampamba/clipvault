# Thin GNOME top-bar indicator delegating history UI to the Tauri popup

Status: accepted

On GNOME Wayland, the companion GNOME Shell extension will provide only a thin top-bar status indicator (active vs. **Private Mode**) with quick actions (*Open ClipVault*, *Toggle Private Mode*, *Clear Unpinned*) that open the shared Tauri popup for searching, filtering, and **Recalling** **Clips**. Duplicating search, thumbnails, keyboard navigation, and filters inside GJS would require streaming **Vault** contents back across the bridge socket into GNOME Shell's JavaScript heap and maintaining two separate UIs.

## Consequences

- One React/TypeScript popup UI serves Windows, GNOME, KDE, Sway, Hyprland, and X11.
- The GNOME Shell extension stays small, auditable, and free of clipboard history state, simplifying `extensions.gnome.org` review.
