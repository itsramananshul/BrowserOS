# Testing (V1)

## Baseline / smoke (run before/after major changes)
- cargo test -p claw-server (or targeted modules) for Rust backend.
- un run typecheck / package tests in packages/browseros-agent as affected.
- un run dev:claw:watch:new manual smoke (Windows notes as needed).

## Phase 1 (OpenCode runtime)
- Unit: config/path resolution, command args, port selection, health parsing, lifecycle state transitions.
- Integration: start managed opencode serve on loopback, query health/models, create session/message, cancel, shutdown.
- Failure: missing binary, port conflict, crash restart, stale process cleanup.

## Phase 2 (Assistant UI)
- UI/manual: sidebar opens, Ask/Agent toggle, model select, streaming, stop/regenerate/edit-resend, tab context attach.

## Phase 3 (Multi-agent)
- Integration: spawn 4 child agents with isolated workspaces; verify parallel progress and isolated tab groups.
- Failure: agent error/cancel/budget exceeded doesn't break others.

## Phase 4 (Memory/persistence)
- Integration: remember preference -> restart -> retrieve -> delete -> not retrieved.
- Verify no secrets stored.

## Phase 5 (Remote)
- Pair device via QR/code, run task from phone, observe stream/progress, approve/deny permission, revoke device.

## V1 acceptance mapping
- Test 1-13 from master spec tracked in PROGRESS with evidence (logs/screenshots/tests).
