# Browser Tamer source audit (2026-12-14)

**Emoji:** 🔍
**Summary:** Why linklet is a from-scratch app instead of a Browser Tamer fork.
**Status:** done

Audited `codeberg.org/aloneguid/bt` at `a4080dd` (2026-12-04, v6.4.0). Apache 2.0. A local copy lives in `reference/bt` (git-ignored).

## Blocker: it can't be built from public source

- All UI and OS helpers come from the author's `grey` library, which `CMakeLists.txt` fetches from `ssh://git@git.mc:2222/alg/grey.git`, a private host.
- Older tags fetched it from `github.com/aloneguid/grey` and `codeberg.org/aloneguid/grey`, but both are gone, and the author's GitHub account no longer exists.
- Software Heritage has no archive of `grey`, and GitHub code search found no copies.
- So its HTTP client (`common/http.h`) and event tracker (`common/event_tracker.h`) can't be inspected.

## Network-relevant code in bt itself

- **Unshortener** (`app/pipeline/unshortener.cpp`): sends an HTTP request to bit.ly, t.co, tinyurl and other shorteners to follow redirects. It's optional.
- **`DBG_TRACK`** (`bt.cpp`): records an event with the source process name on every link opened. Where it goes is defined in `grey`, so it couldn't be verified.
- **Lua scripting** (`app/script_site.cpp`): `luaL_openlibs` loads the full standard library, so rule scripts can run commands and touch files.
- **ClearURLs rules**: release builds download `rules2.clearurls.xyz/data.minify.json` at build time, not at runtime.
- **Help, donate and test-page links** only open when you click them in the settings UI.

## Decision

Replacing `grey` would mean rewriting about 2,700 lines of UI code.
A purpose-built router with no dependencies is smaller, fully auditable, and covers the actual need.
