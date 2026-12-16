# linklet

**Emoji:** 🔀
**Summary:** Default-browser stand-in that routes work links to Chrome profiles and everything else to Firefox Developer Edition.
**Status:** in progress

## Goal

Stop switching the Windows default browser between weekdays and weekends.
Work ADO orgs and work sites go to the right Chrome profile, and everything else goes to Firefox Developer Edition.

## Decisions

- **From scratch, not a fork:** Browser Tamer can't be built from public source ([audit](../source-audit.md)).
- **Rust, std only:** no crates and no networking code, so the whole app can be read in one sitting.
- **Most specific rule wins:** tray-added rules always override broad patterns like `*contoso*`.
- **Tray "Send to":** saves a rule for the last link and reopens it there.
- **Profiles:** Work is Chrome `Default`, and Client is Chrome `Profile 3`.

## Remaining

- [x] **Router, rules file, tray, install scripts**
- [ ] **Install and set as default:** run `scripts/install.ps1`, then pick linklet in Default apps.
- [ ] **Real-world check:** click an ADO link from each org in Teams or Outlook, plus a personal link.
- [ ] **Firewall rule (optional):** block `linklet.exe` outbound as a second guarantee.
- [ ] **Rename the project and repo:** it's no longer a Browser Tamer fork.

## Verify

- Run `cargo test`, which should report all tests passing.
- `linklet.exe --test <url>` shows the right profile for each site in `config/rules.txt`.
- After installing, clicking a link in another app opens it in the expected browser, and the tray menu shows it as the last link.
