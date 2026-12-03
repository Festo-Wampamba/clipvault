# Render untrusted clipboard content as escaped plain text in the webview

Status: accepted

The Phase 2 Tauri popup and preview pane will never render copied HTML or RTF as live markup (`dangerouslySetInnerHTML` or an unsandboxed `<iframe>`); instead, text-like **Clips** render strictly as escaped plain text, `Files` **Clips** render file names and paths, and `Image` **Clips** render PNG bytes under a locked-down CSP (`default-src 'self'; img-src 'self' data: blob:; script-src 'self'`). Because clipboard content comes from untrusted web pages and applications while the Tauri webview can invoke privileged commands (**Recall**, **Vault** deletion, settings), live HTML rendering would turn a crafted copy into an XSS-to-command-execution vector for minimal preview benefit.
