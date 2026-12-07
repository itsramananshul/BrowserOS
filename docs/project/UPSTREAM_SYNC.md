# Upstream Sync

## Remotes
- origin: https://github.com/itsramananshul/BrowserOS.git (fork, push target)
- upstream: https://github.com/browseros-ai/BrowserOS.git (source)

## Branches
- main: stable mirror/base
- develop: integration branch
- eature/*: scoped work branches

## Sync practice
- Keep changes modular (prefer packages/browseros-agent over Chromium patches).
- Avoid rewriting upstream history; no force-push.
- Periodically git fetch upstream and rebase/merge into develop after V1-critical features stabilize.
- Record conflicts/resolutions and any fork-only patches here.

## Status
- 2026-12-07: remotes configured; develop created from main (86d302c2e).
