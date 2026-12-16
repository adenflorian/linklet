# Changelog

## 0.1.1 — 2026-12-15

### ✨ New

- **Release zip:** The installer uses a prebuilt `linklet.exe` when one sits next to it, so people can install from a release without Rust.

### 🔧 Changed

- **New name:** Link Router is now linklet. Running the new installer moves your rules over and removes the old Link Router registration, then you pick linklet in Default apps.
- **Starter rules:** New installs use the standard Chrome and Firefox paths, with notes on finding your Chrome profile names and using Chrome as the fallback.

### 📖 Docs

- **Usage and contributing:** The README explains everyday use, and says issues are welcome but pull requests aren't accepted.

## 0.1.0 — 2026-12-14

### ✨ New

- **Link routing:** Opens each clicked link in the browser or Chrome profile its rules pick, and falls back to Firefox.
- **Plain-text rules:** Sections like `[Work -> chrome: Default]` list sites by host, `*` wildcard or host/path prefix, and the most specific match wins.
- **Tray icon:** Shows the last link and where it opened, and **Send `<site>` to ▸** saves a rule and reopens the link there.
- **Dry run:** `linklet --test <url>` prints which browser a link would open in, without opening it.
- **Per-user install:** `scripts/install.ps1` registers linklet as a browser choice and starts the tray at sign-in, with no admin rights needed.

### 🔒 Privacy

- **No networking:** Built with only the Rust standard library, with no crates, no network code and no networking DLL imports.
