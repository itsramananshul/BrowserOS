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

## Final V1 run (2026-12-07)
- `cargo test -p claw-server` targeted suites: config (34), opencode services
  (13), assistant settings (3), dependency boundaries (11), canonical routes
  (53), remote (3), opencode_assistant (10) — all pass.
- `cargo test -p claw-server --test opencode_runtime_smoke -- --ignored` — pass
  (managed runtime healthy, 63 models, session round-trip).
- Strict isolation:
  `BROWSEROS_MCP_URL=http://127.0.0.1:9215/mcp cargo test -p claw-server
  --test agent_isolation_smoke -- --ignored` — 1 passed, including cross-agent
  `read`/`snapshot` refusal.
- `bun run typecheck`, `bun run build`, `bun run codegen:claw-api:check` — pass.
- Runtime kill: killed `opencode serve` mid-turn; stream ended with `error`,
  runtime restarted (new pid), follow-up message `completed`.
- Parallel agents: 3 agents ran concurrently on the portable fork; user tabs
  kept the same id/URL and answered CDP title probes in 2-5 ms throughout.
- Security probe: shell/file/upload request completed with `TOOL_EVENTS []`.
- Portable fork limitation: `/api/v1/plan/pricing` → 503 (hosted billing
  unreachable); expected, UI degrades to no Pro banner.

