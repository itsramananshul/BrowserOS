# Roo for macOS — build and install instructions

This file is written for an AI agent working on an Apple Silicon Mac. Follow it
in order. It builds a `Roo` app (Chromium browser + Roo Assistant extension +
local agent server) from BrowserOS Neo **0.52.1.1** (Chromium 155.0.8318.26,
the same build the owner has on Windows), then installs it.

Do not use `sudo`. Nothing here needs administrator rights.

## 0. What you must have on the Mac

The whole `packaging/macos/` folder, not just this file:

| Path | Size (bytes) | SHA-256 |
| --- | --- | --- |
| `build-macos.sh` | — | — |
| `assets/roo.crx` | 1,914,837 | `9339fc23b40ffe9c0c6e4193f3d1f0cd47e582109ed4f08183c47160e0e7fd04` |
| `assets/roo.ico` | 38,349 | `f217467b3d8e692eb36c9a6fbcf6e0137d72a566c0fc7f08a7483526f2eace0e` |
| `assets/Roo.icns` | 1,325,306 | `199f1db49b35e96d86db6e21489c5ab814a8fdc94b8d565694dc391590546543` |
| `assets/AppIcon.xcassets/` | folder | (app icon catalog for Xcode's actool) |
| `assets/browseros-server-resources-darwin-arm64.zip` | 26,137,865 | `f1db0654f7c5bac83ed1344e80e1dbfecf53fd176e28cb2604f100c327704ddd` |
| `assets/paks/resources.pak` | 21,183,745 | `d671adcccfb5d103bc1683aaa70ebb9f3555e1eaf06eabacc6320c2a1f66f7c1` |
| `assets/paks/chrome_100_percent.pak` | 533,653 | `d23afe1d3fce9fe0273f1ccef9eb36c67ba6803247d1a45ad045af110b407a5d` |
| `assets/paks/chrome_200_percent.pak` | 1,030,778 | `db159f6acde3b3829476275046ba0fd3868af87d8e3864a76f3424748dd68c4f` |
| `assets/paks/en.lproj-locale.pak` | 592,732 | `a183cdc4aa0d785605dbe1f6946aa4f96fdc6fb02d27f034507f24433b5c7829` |
| `assets/paks/manifest.json` | — | `a34c8b9760ee642cf6f5fc3b3b4c3096f431d5dffe5a2fe0a245c3e357df3ef0` |
| `assets/paks/logos/1x-14307.png`, `2x-14307.png` | — | source logos for `tools/make-paks.py` |
| `tools/make-paks.py` | — | rebuilds `assets/paks/` from a DMG (see below) |

Verify every asset before starting:

```bash
cd packaging/macos
shasum -a 256 assets/roo.crx assets/roo.ico assets/Roo.icns \
  assets/browseros-server-resources-darwin-arm64.zip \
  assets/paks/*.pak assets/paks/manifest.json
```

If a hash does not match, the copy is corrupt. Stop and ask for the files again
rather than continuing.

Requirements: **Apple Silicon** (`uname -m` must print `arm64`), **macOS 13
(Ventura) or later** (the 0.52.1.1 build's minimum), about 2 GB of free disk,
and internet access (the build downloads a 168 MB DMG from BrowserOS's CDN).

### What is installed already?

The owner was not sure what the Mac currently has. Find out before building:

```bash
for app in /Applications/Roo.app "/Applications/BrowserOS neo.app" \
           "$HOME/Applications/Roo.app" "$HOME/Applications/BrowserOS neo.app"; do
  if [ -d "$app" ]; then
    printf '%s\t' "$app"
    /usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist" 2>/dev/null
  fi
done
ls -ld /Applications/*.app 2>/dev/null | grep -i -e roo -e browser
```

Note what it prints (app path and version) for the report back. If a Roo or
BrowserOS app is running, quit it before installing the new build. The build
does not need the old app removed to run; the install step replaces it.

## 1. Build

```bash
cd packaging/macos
chmod +x build-macos.sh
./build-macos.sh
```

If the DMG was already downloaded somewhere, pass its path:
`./build-macos.sh ~/Downloads/BrowserOS_neo_v0.52.1.1_arm64.dmg`

What the script does, in order. It stops with a message if any step fails:

1. Downloads `BrowserOS_neo_v0.52.1.1_arm64.dmg` from
   `https://cdn.browseros.com/releases/browserclaw/0.52.1.1/macos/` and checks
   its SHA-256 (`f7c00eac…e4375`). A different hash means an incomplete
   download or a rebuilt release; the script refuses to continue.
2. Mounts the DMG read-only and copies `BrowserOS neo/BrowserOS neo.app` into a
   new `Roo.app` wrapper (an AppleScript applet) as
   `Contents/Resources/Browser.app`.
3. Replaces the BrowserClaw extension id `pjimfkbpehlcllblajnpfamdfjhhlgkc`
   inside the 277 MB framework binary with Roo's id
   `ljjkjdepjbhlhpenddldhcilghgpbjhl`. There must be exactly one occurrence;
   the script verifies old = 0 and new = 1 afterwards.
4. Replaces the bundled CRX with `roo.crx` and writes
   `Resources/browseros_extensions/bundled_extensions.json` listing only Roo
   (version 0.0.162). The upstream feedback extension is not installed.
5. Installs the four prebuilt paks after checking each original against the
   hash in `assets/paks/manifest.json`, then checking the copy landed intact.
   These carry the rebranding:
   - `resources.pak` – About row `Roo browser - <version>` and the About link
     pointing at `https://github.com/itsramananshul/Roo` (only resource 21257
     is touched),
   - `chrome_100_percent.pak` / `chrome_200_percent.pak` – the 1x and 2x
     toolbar/new-tab logos (resource 14307),
   - `en.lproj/locale.pak` – `BrowserOS neo` → `Roo browser` in all 492
     English resources that contain it.
6. Renames the app to Roo, disables the Sparkle update keys
   (`SUEnableAutomaticChecks`, `SUAutomaticallyUpdate`,
   `SUAllowsAutomaticUpdates` → false), replaces `BrowserOS neo` with
   `Roo browser` in all 55 localized `InfoPlist.strings` files (same mapping as
   the paks, so permission prompts, Finder info and Get Info agree), installs
   `Roo.icns` as `app.icns`/`applet.icns`, rebuilds `Assets.car` with Xcode's
   `actool` when it exists (otherwise removes `CFBundleIconName` so `app.icns`
   is used), and removes `Contents/Resources/BrowserClawServer`.
7. Unzips the darwin-arm64 server to `Roo.app/Contents/Resources/server` and
   `chmod +x` on `resources/bin/browseros_server` (the zip stores it
   non-executable).
8. Writes `Roo.app/Contents/Resources/launch.sh`, the launcher that starts the
   browser, waits for its debugging port, writes `server.config.json`, starts
   the server, opens the assistant setup page on first run, and kills the
   server when the browser closes.
9. Ad-hoc signs the server binary, the browser app and the outer app, then
   verifies the signature.
10. Builds `dist/Roo-0.0.169-arm64.dmg` containing `Roo.app`, an `Applications`
    symlink, and `Read Me.txt`.

Expected end of output:

```
Built /…/packaging/macos/dist/Roo-0.0.169-arm64.dmg
```

The DMG is typically 200–300 MB (the source app alone unpacks to ~700 MB).

## 2. Check the build before installing

Mount the result and inspect it:

```bash
hdiutil attach dist/Roo-0.0.169-arm64.dmg -nobrowse -mountpoint /tmp/roodmg
ls /tmp/roodmg
```

You should see `Roo.app`, `Applications`, `Read Me.txt`.

```bash
APP=/tmp/roodmg/Roo.app
RES="$APP/Contents/Resources/Browser.app/Contents/Frameworks/BrowserOS neo Framework.framework/Versions/Current/Resources"
FW="$APP/Contents/Resources/Browser.app/Contents/Frameworks/BrowserOS neo Framework.framework/Versions/Current/BrowserOS neo Framework"

# Version, name and updater state:
/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$APP/Contents/Resources/Browser.app/Contents/Info.plist"  # 0.52.1.1
/usr/libexec/PlistBuddy -c 'Print :CFBundleName' "$APP/Contents/Resources/Browser.app/Contents/Info.plist"               # Roo
/usr/libexec/PlistBuddy -c 'Print :SUEnableAutomaticChecks' "$APP/Contents/Resources/Browser.app/Contents/Info.plist"    # false

# Roo's id present, BrowserClaw's id gone:
grep -a -o ljjkjdepjbhlhpenddldhcilghgpbjhl "$FW" | wc -l    # expect 1
grep -a -o pjimfkbpehlcllblajnpfamdfjhhlgkc "$FW" | wc -l    # expect 0

# The four rebranded paks are the prebuilt ones:
shasum -a 256 "$RES/resources.pak" "$RES/chrome_100_percent.pak" \
  "$RES/chrome_200_percent.pak" "$RES/en.lproj/locale.pak"
# expect d671adcc…, d23afe1d…, db159f6a…, a183cdc4…

# Extension and manifest:
cat "$RES/browseros_extensions/bundled_extensions.json"

# Server present and executable:
test -x "$APP/Contents/Resources/server/resources/bin/browseros_server" && echo server-ok

# Signature:
codesign --verify --deep --strict "$APP" && echo sig-ok
```

Expected manifest:

```json
{
  "ljjkjdepjbhlhpenddldhcilghgpbjhl": {
    "external_crx": "roo.crx",
    "external_version": "0.0.162"
  }
}
```

Unmount when done: `hdiutil detach /tmp/roodmg`

## 3. Install

If an older Roo is running, quit it first (`osascript -e 'quit app "Roo"'`, or
ask the owner). Then:

```bash
hdiutil attach dist/Roo-0.0.169-arm64.dmg
cp -R "/Volumes/Roo/Roo.app" /Applications/
hdiutil detach /Volumes/Roo
xattr -dr com.apple.quarantine /Applications/Roo.app 2>/dev/null || true
```

`cp -R` onto an existing `/Applications/Roo.app` replaces it. Do not delete
`~/Library/Application Support/Roo` unless the owner asks: it holds the
profile, conversations and settings.

The app is ad-hoc signed, not notarized. If macOS still refuses to open it
("cannot be opened because the developer cannot be verified" or "is damaged"),
the quarantine flag did not clear. Either clear it again, or have the owner
right-click `Roo.app` → **Open** → **Open**. Do not disable Gatekeeper
system-wide.

## 4. First run and verification

Open `/Applications/Roo.app` (double-click, or `open /Applications/Roo.app`).

1. A browser window opens. `Roo.app` is a launcher: its Dock icon only flashes
   while it starts `launch.sh`, then it exits, and the browser window is what
   stays visible. It has `CFBundleIdentifier=com.roo.app` and
   `LSUIElement=false`, so it is a normal app in Spotlight/Lookup and can be
   launched with `open -b com.roo.app`.
2. The local server starts in the background. Check it:

   ```bash
   curl -s http://127.0.0.1:9216/health
   ```

   Expect a healthy JSON response. If the ports were taken, the launcher moved
   forward to the next free one; the actual ports are in
   `~/Library/Application Support/Roo/server.config.json` and in
   `~/Library/Application Support/Roo/logs/launcher.log`.
3. The branding checks, visible without opening menus:
   - the About screen shows `Roo browser - 0.52.1.1`, not `BrowserOS - …`
     (open `chrome://settings/help` or the app menu → About),
   - the app and Dock icon is the Roo panda, not the BrowserOS logo,
   - no update prompt appears (Sparkle is off).
4. On a fresh profile the assistant setup page opens
   (`chrome-extension://ljjkjdepjbhlhpenddldhcilghgpbjhl/app.html#/onboarding/ai`).
5. Open the side panel with **Alt+A** or the toolbar button. The agent picker
   should list any CLI agents installed on the Mac (Claude Code, Codex, Gemini,
   OpenCode). Nothing has to be configured for the panel to open.

Data lives in `~/Library/Application Support/Roo` (profile, database, logs).
Logs: `logs/launcher.log`, `logs/server.log`.

## 5. If something fails

- **Download fails** — check internet access and that the URL is reachable:
  `curl -I -L https://cdn.browseros.com/releases/browserclaw/0.52.1.1/macos/BrowserOS_neo_v0.52.1.1_arm64.dmg`
- **"Unexpected DMG contents"** — the download is incomplete or BrowserOS
  republished the build. Delete `build/cache/*.dmg` and rerun once. If it still
  differs, stop and report; do not bypass the check.
- **"Expected one extension id … found N"** or **"Unexpected <pak> in the
  DMG"** — the DMG is not the 0.52.1.1 build the assets were made from. Stop and
  report the DMG version.
- **`hdiutil attach` fails** — an old mount may be stuck:
  `hdiutil detach /…/packaging/macos/build/mnt -force`.
- **Browser aborts at launch with "Data pack file corruption"** — a prebuilt pak
  was written with a stale length. The resource table in a pak v5 file has
  `resource_count + 1` entries; the last one holds `id 0` and the **total file
  length**, and if it is left at the old size while payloads grew or shrank,
  Chromium reports "Entry #N before Entry #N-1" or "Entry #N past end". Rebuild
  the paks with `tools/make-paks.py` from the DMG's untouched paks. The tool
  re-serialises each source pak and aborts unless every byte matches, checks the
  terminator it writes against the real file size, and prints the new
  `*_OUT_SHA256` values to paste into `build-macos.sh` and
  `assets/paks/manifest.json`.
- **Model dropdown says "Couldn't load models"** — the panel asks
  `GET /agents/:agentId/models`; a server artifact older than `roo.crx` has no
  such route and answers 404 in milliseconds, which the panel renders as that
  message. Everything else looks healthy, so check the route, not the UI:
  `curl -s -H "Origin: chrome-extension://ljjkjdepjbhlhpenddldhcilghgpbjhl"
  http://127.0.0.1:9216/agents/<id>/models`. Fix by rebuilding the server with
  `bun scripts/build/server.ts --target=darwin-arm64 --ci`, replacing
  `assets/browseros-server-resources-darwin-arm64.zip`, and updating
  `SERVER_ZIP_SHA256`; the build refuses a mismatched artifact.
- **Claude or Codex fails on its first message, other agents fine** — those two
  run `@agentclientprotocol` adapters through `npx`, so they need
  `~/.npm/_npx`. The launcher warms both in the background at startup and leaves
  a marker in `~/Library/Application Support/Roo/acp-warm/`; if a cold start has
  no network, warm them by hand:
  `npx -y @agentclientprotocol/claude-agent-acp@^0.75.1 --version`.
- **`codesign` fails** — run `codesign --force --deep --sign - <app>` again on
  the failing bundle; the script already reports which one. Do not try to
  notarize.
- **App opens then quits** — read `~/Library/Application Support/Roo/logs/`.
  The launcher writes the reason there and shows a dialog for the common ones.
- **Server never becomes healthy** — read `logs/server.log`; the binary may be
  quarantined. `xattr -cr` the `.app` again and relaunch.
- **The icon still shows the old logo after reinstalling** — Finder caches
  icons. `killall Finder` and `killall Dock`, then look again.

## 6. Report back

Send the owner:

- what step 0's "What is installed already?" printed (path + version),
- the last ~40 lines of the build output,
- `ls -lh dist/`,
- the output of the step 2 checks,
- the step 4 observations: About text, icon, update prompt, setup page,
- if it failed: the stage that failed and its exact message.

Uninstall (for reference): quit Roo, delete `/Applications/Roo.app` and
`~/Library/Application Support/Roo`.
