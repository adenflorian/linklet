<img src="assets/icon.svg" width="64" height="64" alt="">

# linklet

Opens each clicked link in the right browser: work sites in the right Chrome profile, everything else in Firefox.
Set it as the Windows default browser once and stop switching defaults every week.

- **Tiny and auditable:** about 2,000 lines of Rust (tests included), using only the standard library, with no crates and no networking code.
- **Rules file:** a plain text file you can read at a glance (`%APPDATA%\linklet\rules.txt`).
- **Tray icon:** if a link opens in the wrong place, click the tray icon, choose **Send `<site>` to ▸**, then pick the browser. It saves the rule and reopens the link there.

It started as a planned fork of [Browser Tamer](https://codeberg.org/aloneguid/bt), but that project can't be built from public source, so this is a from-scratch replacement. See [docs/source-audit.md](docs/source-audit.md).

## Install

Works with Chrome (any profile) and Firefox. Edge isn't supported yet.

### From a release (no Rust needed)

1. Download `linklet-<version>.zip` from the latest [release](../../releases) and extract it.
2. In PowerShell, in the extracted folder, run:

```powershell
Get-ChildItem -Recurse | Unblock-File
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1
```

- `Unblock-File` clears the "downloaded from the internet" mark, so Windows will run the script and the exe.
- The exe isn't code-signed, so if SmartScreen still warns, choose **More info ▸ Run anyway**.

### From source

Needs [Rust](https://rustup.rs).

```powershell
.\scripts\install.ps1
```

### Then

1. Choose **linklet** for HTTP and HTTPS in the Default apps page the installer opens.
2. Edit `%APPDATA%\linklet\rules.txt` so the Chrome profiles match yours (see [Rules](#rules)).

Everything installs per user. No admin rights are needed.

To remove it, run `.\scripts\uninstall.ps1`. Add `-RemoveRules` to delete your rules too.

## Rules

```text
fallback = firefox

[Work -> chrome: Default]
dev.azure.com/contoso             # that site, only under that path
*contoso*                         # any site with "contoso" in its name
*.fabrikam.com                    # the site and all its subdomains

[Client -> chrome: Profile 3]
dev.azure.com/fabrikamstudio
```

- The **most specific** matching pattern wins, so a narrow rule always beats a broad one.
- Chrome profile folder names (`Default`, `Profile 3`, ...) are listed in `chrome://version` under *Profile Path*.
- Try a link without opening anything:

```powershell
$env:LINKLET_RULES = '.\config\rules.txt'   # optional: test a rules file before installing it
.\target\release\linklet.exe --test https://dev.azure.com/contoso
```

## Use

- **Click links as usual:** in Teams, Outlook, Slack or anywhere else, and each one opens where your rules say.
- **Fix a wrong guess:** click the tray icon, choose **Send `<site>` to ▸**, and pick the browser. It saves the rule and reopens the link there.
- **Edit rules by hand:** open `%APPDATA%\linklet\rules.txt` in any editor. Changes apply to the next link, with no restart.
- **See why a link went somewhere:** choose **Debug window…** in the tray menu, or run `linklet --debug`. Each link you click shows up with the browser it went to, the rule that won, and any rules it beat.
- **Get links back after a browser takes over:** if Firefox or Chrome makes itself the default, links stop reaching linklet. The tray menu then shows **Make linklet the default browser (now Firefox)…**, which opens the Default apps page.
- **Uninstall:** run `.\scripts\uninstall.ps1`, then pick a new default browser.

## Privacy

- The app has no networking code and imports no networking DLLs, which you can check with `dumpbin /imports`.
- It saves only the most recent link, locally in `%LOCALAPPDATA%\linklet\last-link.txt`, so the tray menu can offer it.
- For a belt-and-braces check, block `linklet.exe` with an outbound Windows Firewall rule. Routing keeps working.

## Contributing

- **Issues are welcome:** report bugs or suggest features in [Issues](../../issues).
- **Pull requests aren't accepted:** please open an issue instead, even if you have a fix in mind.
