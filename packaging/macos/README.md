# Roo for macOS

`build-macos.sh` builds an arm64 macOS app from the official BrowserOS neo
**0.52.1.1** build (Chromium 155.0.8318.26) — the same build the Windows
package in `packaging/windows` ships. It is the macOS equivalent of that
package: the same Roo extension, the same native agent server, and a launcher
that keeps the server alive while the browser is open.

Run it on the Mac. It cannot be built from Windows.

## Requirements

- Apple Silicon Mac (M1 or later). The BrowserOS build is arm64 only.
- macOS 13 (Ventura) or later — the app's own minimum in 0.52.1.1.
- About 2 GB of free disk space.
- Internet access for the first build (a 168 MB DMG is downloaded from
  BrowserOS's CDN).

No Xcode or developer tools are needed. The script uses `hdiutil`, `codesign`,
`osacompile`, `plutil`, `ditto`, `xattr` and `shasum`, which ship with macOS.
If Xcode's `actool` happens to be installed, the script also rebuilds
`Assets.car` with the Roo icon; otherwise it falls back to `app.icns`.

## Build

```sh
cd packaging/macos
./build-macos.sh
```

If the BrowserOS DMG is already downloaded, pass its path and skip the
download:

```sh
./build-macos.sh ~/Downloads/BrowserOS_neo_v0.52.1.1_arm64.dmg
```

The result is `dist/Roo-0.0.169-arm64.dmg`.

## Install

Open the DMG and drag **Roo** to Applications. Double-click Roo. On the first
launch macOS may say the app is from an unidentified developer: right-click Roo,
choose Open, then confirm. That warning appears because the app is signed
locally (ad hoc) rather than with an Apple Developer certificate. It does not
appear again.

The first run opens the assistant's setup page, where you pick a model provider
or a CLI agent (Claude Code, Codex, Gemini, OpenCode).

## Where Roo keeps its data

```
~/Library/Application Support/Roo/
  profile/    browser profile (history, logins, tabs)
  data/       server database (conversations, providers, memory)
  logs/       launcher.log, server.log
  server.config.json
```

Deleting that folder resets Roo to a first run. To uninstall, quit Roo, delete
`/Applications/Roo.app`, and delete that folder.

## What the script changes

The DMG is an official BrowserOS neo build. The script:

1. Verifies the DMG's SHA-256, copies `BrowserOS neo.app` out of it.
2. Replaces the BrowserClaw extension id
   (`pjimfkbpehlcllblajnpfamdfjhhlgkc`) with Roo's id
   (`ljjkjdepjbhlhpenddldhcilghgpbjhl`) in the framework binary. The browser
   uses this catalog to decide which bundled extension to install, and the
   replacement is byte-for-byte the same length.
3. Replaces the bundled CRX with `assets/roo.crx` and rewrites
   `bundled_extensions.json` to list only Roo.
4. Installs four prebuilt, already-rebranded resource paks from
   `assets/paks/` after checking the untouched files against the hashes in
   `assets/paks/manifest.json`:
   - `resources.pak` — About row `Roo browser - <version>`, About link to the
     Roo repository (resource 21257 only),
   - `chrome_100_percent.pak` / `chrome_200_percent.pak` — the 1x/2x logos
     (resource 14307),
   - `en.lproj/locale.pak` — `BrowserOS neo` → `Roo browser` everywhere it
     appears (492 resources).
   Any other build fails the hash check instead of shipping half-branded.
5. Sets the app name to Roo, maps `BrowserOS neo` → `Roo browser` in the
   localized `InfoPlist.strings`, disables the Sparkle update keys, installs
   `Roo.icns`, and removes the unused `BrowserClawServer` directory.
6. Adds `server/resources` (the native agent server and its database
   migrations) and `launch.sh`.
7. Ad-hoc signs the server, the browser app and the outer app.
8. Wraps everything in `Roo.app`, an AppleScript applet that runs `launch.sh`
   and stays out of the Dock, and builds the DMG.

At runtime the launcher starts the browser with the same flags as the Windows
package: CDP on 9311, server on 9216, `--disable-browseros-server`,
`--disable-updates`, `--disable-browseros-server-updater`, and
`--browseros-extensions-url=about:blank` so no BrowserOS catalog is fetched.
The server binary is the darwin-arm64 build of `apps/server`, bundled in
`assets/` and pinned by `SERVER_ZIP_SHA256` in `build-macos.sh`. Rebuild it with
`bun scripts/build/server.ts --target=darwin-arm64 --ci` from a tree whose
extension (`roo.crx`) came from the same commit — mixing an older server with a
newer extension is what once made the Model dropdown say "Couldn't load models",
because the panel calls `GET /agents/:agentId/models` and the older server had no
such route.

`claude` and `codex` are built-in agent types: the server does not spawn those
CLIs, it runs the `@agentclientprotocol` adapters through `npx`. They therefore
live in `~/.npm/_npx`, and the launcher warms both in the background once per
package version (`~/Library/Application Support/Roo/acp-warm/<name>` marks it), so
a cleared npm cache re-fetches at the next launch instead of failing the first
message. Warm them by hand with
`npx -y @agentclientprotocol/claude-agent-acp@^0.75.1 --version` if needed.

## Updating

The BrowserOS version is pinned at the top of `build-macos.sh`
(`BROWSER_VERSION`) together with the DMG's SHA-256. Moving to a newer BrowserOS
build is not just a version bump: the resource numbers and the About string can
change, so the four paks in `assets/paks/` must be rebuilt from that DMG (and
`manifest.json` updated) before the script will accept it:

```bash
# extract the four untouched paks from the new DMG into /tmp/paks-src:
#   resources.pak  chrome_100_percent.pak  chrome_200_percent.pak  locale.pak
python3 tools/make-paks.py --source-dir /tmp/paks-src \
  --logo-1x assets/paks/logos/1x-14307.png \
  --logo-2x assets/paks/logos/2x-14307.png \
  --out assets/paks
```

`make-paks.py` first re-serialises each source pak and aborts unless every byte
matches, so it cannot silently write a broken pack. The trap it guards against:
the resource table has `resource_count + 1` entries, the last of which is
`{id 0, total file length}`. Preserve those six bytes verbatim and a rebuilt pak
still round-trips byte-identically while being wrong, because the length goes
stale — Chromium then refuses it at launch with "Data pack file corruption".
Paste the hashes it prints into `build-macos.sh` and `manifest.json`.

The Roo extension in `assets/roo.crx` is the same build the Windows package
ships. Replacing it means rebuilding the extension with the same manifest key
and updating `EXTENSION_VERSION` in the script.

## Troubleshooting

- **"Roo is damaged" or Gatekeeper refuses to open it.** Remove the quarantine
  flag: `xattr -dr com.apple.quarantine /Applications/Roo.app`, or right-click
  the app and choose Open.
- **The browser opens but the panel cannot reach the server.** Check
  `~/Library/Application Support/Roo/logs/server.log`. The launcher picks the
  next free port if 9216 is taken, so a conflict should not be the cause.
- **The build fails on `codesign`.** Run `codesign --verify --deep
  build/stage/Roo.app` to see which nested bundle failed; a partial copy
  usually means the DMG was still mounted or the disk was full.
- **The old icon or name is still showing.** Finder and Dock cache icons;
  `killall Finder` and `killall Dock`.
