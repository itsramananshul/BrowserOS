# Progress

## Current phase
Phase 1 (OpenCode runtime integration) — backend control plane functional on
`feature/phase-1-opencode-runtime`. Phase 2 (native assistant UI) is next.

## Completed

### Phase 0 — repository audit
- Cloned/inspected BrowserOS repo at `C:\Users\akans\Downloads\BrowserOS`.
- Read root/agent README, CONTRIBUTING, AGENTS, architecture docs.
- Mapped the actual product split: `claw-app` (neo extension UI) talks to
  `claw-server` (Rust, axum, MCP + cockpit API); `apps/app` + `apps/server` are
  the legacy Assistant extension and agent server.
- Verified toolchain: opencode v2.4.5, rustc/cargo 1.95.0, bun 1.3.14.
- Git remotes: `origin=https://github.com/itsramananshul/BrowserOS.git`,
  `upstream=https://github.com/browseros-ai/BrowserOS.git`.
- Branches: `main`, `develop`, `feature/phase-0-audit-docs`,
  `feature/phase-1-opencode-runtime`.
- Phase 0 docs committed (`9285d7e80`).

### OpenCode v2 contract verification (live, v2.4.5)
Probed a real `opencode serve` and read `/openapi.json`. Confirmed:
- HTTP Basic auth (`opencode:<password>`), no `/api/v1` prefix.
- `GET /api/session` supports `search`, `limit`, `order`, `parentID`.
- `PATCH /api/session/{id}` renames/archives; `DELETE` removes.
- `GET /api/session/{id}/message?order=asc&limit<=200` returns normalized
  user/assistant turns with `content[]` parts (`text`, `reasoning`, `tool`).
- `POST /api/session/{id}/prompt` queues and returns immediately.
- `GET /api/event?types=...` is the SSE stream; subscribe before prompting.
  Verified payloads for `session.text.started|delta|ended`,
  `session.step.started`, `session.execution.*`, `permission.asked`.
- `POST /api/session/{id}/permission/{requestID}/reply` with
  `decision: once|always|reject`.
- `GET /api/model?types=chat` returns capability/cost/limit metadata; the model
  catalog can be empty for a short window right after startup (UI must retry).
- `GET /api/agent`, `/api/provider`, `/api/permission/request`.

### Phase 1 — managed runtime
- `services/opencode.rs`: resolves the OpenCode binary (prefers the real `.exe`
  over the npm shim on Windows), spawns a dedicated `opencode serve` on a
  loopback port with a per-process password, health-checks `/api/info`, exposes
  status/start/stop/models/providers, streams process logs, and kills the child
  on shutdown (`kill_on_drop` + explicit stop).
- `config.rs`: `CLAW_OPENCODE_ENABLED` (desktop default on, hosted off) and
  `CLAW_OPENCODE_BINARY`, also settable from the sidecar (`opencode.enabled`,
  `opencode.binary`).
- `runtime.rs`: best-effort background startup; graceful stop during shutdown.
- `api/http/opencode.rs`: `/api/v1/opencode/status|start|stop|models|providers`.
  Passwords are never exposed.

### Phase 1 — assistant gateway (product-facing)
- `services/opencode_assistant.rs`: typed client + normalization for sessions,
  messages, tools, reasoning, token/cost usage, model capabilities, pending
  permissions, and SSE events. Includes unit tests for mode mapping, event
  mapping, model capability/cost parsing, and message flattening.
- `api/http/assistant.rs`: native assistant API:
  - `GET/POST /api/v1/assistant/sessions` (list/search, create)
  - `GET/PATCH/DELETE /api/v1/assistant/sessions/{id}` (read, rename, delete)
  - `GET/POST /api/v1/assistant/sessions/{id}/messages`
  - `POST .../interrupt`, `.../model`, `.../agent`
  - `GET .../events` (SSE: text/reasoning/tool/permission/terminal events)
  - `GET /api/v1/assistant/permissions`,
    `POST .../sessions/{id}/permissions/{requestId}/reply`
  - `GET /api/v1/assistant/models` (dynamic discovery with capabilities/free flag)

## Tests performed (evidence)
- `cargo check -p claw-server --all-targets` — PASS.
- `cargo test -p claw-server --lib config::tests` — PASS (34).
- `cargo test -p claw-server --lib services::opencode_assistant` — PASS.
- `cargo test -p claw-server --test dependency_boundaries` — PASS (11).
- `cargo test -p claw-server --test canonical_routes` — PASS (53).
- `cargo test -p claw-server --test opencode_runtime_smoke -- --ignored` — PASS (2):
  real managed runtime healthy; 63 chat models discovered (first:
  `subq-savant-1.4-free`, tools+vision, 0 cost); session create/list/rename/
  history/delete round-trip verified.

## Known gaps / next
- No UI yet: claw-app has no native assistant sidebar. Phase 2.
- Model catalog warm-up needs retry in the UI (server returns empty briefly).
- Permissions: backend surfaces requests, but the BrowserOS MCP tool bridge
  must also enforce Ask vs Agent tool sets (Phase 2/3).
- OpenCode currently shares the user's existing OpenCode config/state for
  provider discovery (no XDG isolation). Isolation must add the BrowserOS MCP
  server + restrictive permissions via a generated `OPENCODE_CONFIG`, not by
  hiding the user's auth. Tracked in SECURITY.md.
- Multi-agent orchestration, memory, remote PWA: not started.
- OpenAPI contract entries + generated TS DTOs for the new routes: pending.

## Next steps
1. Add assistant DTOs to `contracts/claw-api/openapi.yaml` and regenerate
   `@browseros/claw-api` / client.
2. Build the assistant screen in `claw-app` (sidebar + full workspace):
   streaming, model picker, Ask/Agent, history, permissions, tab context.
3. Enforce mode-specific tool access and permission policy in the backend.
4. Phase 3: orchestrator + parallel agents with tab-group workspaces.
5. Phase 4: memory + recovery. Phase 5: remote gateway + PWA.
