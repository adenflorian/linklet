# linklet: agent notes

- **No dependencies, no networking:** Keep `[dependencies]` empty and never use `std::net` or any HTTP or socket API. The app's whole value is being auditable and provably offline. If a feature seems to need either, ask the repo owner first.
- **After building,** confirm the release exe still imports no networking DLLs (`ws2_32`, `winhttp`, `wininet`, `urlmon`).
- **Win32 calls** are declared by hand in `src/win32.rs`. Add new ones there rather than pulling in a crate.
- **Tests:** run `cargo test` and `cargo clippy --release --all-targets` with no warnings before committing.
- **Rules** are tested with `LINKLET_RULES=config/rules.txt target/release/linklet.exe --test <url>`.
- **`reference/bt`** is a git-ignored copy of Browser Tamer, kept for reference only.
- Keep `CHANGELOG.md` updated with categorized entries, each with a short bold title and a description.
