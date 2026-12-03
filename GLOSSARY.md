# ClipVault

ClipVault is a local-first, cross-platform clipboard manager that records copied content, makes it searchable, and restores it on demand while keeping sensitive data private.

## Language

**Vault**:
The user's local storage directory holding all captured **Clips**, their binary **Formats**, and user settings.
_Avoid_: Store, history DB, database

**Clip**:
A single captured clipboard snapshot, uniquely identified across all of its **Formats** so re-copying identical content updates the existing **Clip** rather than creating a duplicate.
_Avoid_: Entry, item, history item

**Format**:
One typed encoding belonging to a **Clip**, such as plain text, HTML, rich text, a PNG image, or a list of copied file paths.
_Avoid_: Representation, payload, MIME

**Kind**:
The primary classification of a **Clip** derived from its **Formats**: text, image, HTML, RTF, or files.
_Avoid_: Type, category

**Filter**:
A view tab in the popup (`All`, `Text`, `Images`, `Links`, `Files`, `Pinned`) that selects a subset of **Clips**; `Text` groups text, HTML, and RTF **Kinds**, and `Links` matches single-URL text **Clips**.
_Avoid_: Tab category, bucket

**Pin**:
A mark on a **Clip** that exempts it from **Retention** limits and from clearing unpinned history.
_Avoid_: Sticky, favourite, star

**Recall**:
Restoring a stored **Clip** (either all of its **Formats** or plain text only) onto the system clipboard and, when supported, pasting it into the previously focused window without creating a duplicate **Clip**.
_Avoid_: Paste-back, re-paste

**Private Mode**:
A state in which ClipVault stops capturing new **Clips** while still allowing existing **Clips** in the **Vault** to be searched and **Recalled**.
_Avoid_: Paused, incognito

**Sensitive Copy**:
A clipboard change marked confidential by the source operating system or application; dropped at capture before reaching the **Vault**.
_Avoid_: Secret clip, password copy

**Excluded App**:
An application—either a built-in password manager or one added by the user—whose copies are dropped before reaching the **Vault**.
_Avoid_: Ignored app, blocklist

**Retention**:
The user-configured limits (maximum count, maximum age, and maximum total size) that govern automatic removal of unpinned **Clips** from the **Vault**.
_Avoid_: Expiry, cleanup, pruning
