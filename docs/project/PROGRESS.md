# Progress

## Current phase
Phase 2 (native assistant interface) — working in the neo extension. Phase 3
(multi-agent) is next.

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

### Phase 2 — native assistant interface (neo extension)
- Full assistant workspace at `#/assistant` and `#/assistant/:sessionId` in
  `claw-app`, with a conversation rail (search, rename, delete, relative time,
  per-session agent/model summary).
- Native side panel entrypoint (`sidepanel.html`) using the same chat
  components, opened by the toolbar action (`sidePanel.setPanelBehavior`).
- `AssistantChat`: Ask/Agent toggle, dynamic model picker (search, free/local
  badges, context window), streaming markdown via Streamdown, reasoning panel,
  tool-call activity rows, permission approval cards, stop button, empty state,
  keyboard submit, free-only indicator.
- Conversation engine (`useAssistantConversation`) streams SSE deltas, merges
  history on completion, supports stop/interrupt, and reconciles with server
  history after every turn.
- Assistant conversations are filtered to the app-owned working directory so
  the user's ordinary OpenCode coding sessions never appear in the browser UI.
- Verified via headless Chrome screenshots of both the workspace and the
  420px side panel.

## Tests performed (evidence)
- `cargo check -p claw-server --all-targets` — PASS.
- `cargo test -p claw-server --lib config::tests` — PASS (34).
- `cargo test -p claw-server --lib services::opencode` — PASS (13).
- `cargo test -p claw-server --lib services::assistant_settings` — PASS (3).
- `cargo test -p claw-server --test dependency_boundaries` — PASS (11).
- `cargo test -p claw-server --test canonical_routes` — PASS (53).
- `cargo test -p claw-server --test opencode_runtime_smoke -- --ignored` — PASS
  (2): managed runtime healthy, 63 models, session round-trip.
- `bun run typecheck` (claw-app) — PASS.
- `bun run build` (claw-app) — PASS; manifest includes
  `side_panel.default_path = sidepanel.html`.
- Live E2E against `claw-server` + managed OpenCode (port 9210):
  - free-only mode auto-selected `subq-savant-1.4-free` and pinned it as the
    OpenCode default (`pinned free default model` log).
  - `POST /api/v1/assistant/sessions` created a `browser-ask` session.
  - `POST .../messages` + `GET .../events` streamed `text_started`,
    `text_delta: "hello"`, `text_ended`, `completed`.
  - history returned the user turn and the assistant turn with token usage.
  - a paid model (`glm-5.4`, $1.4/M) was rejected with HTTP 409
    (`model_not_allowed`).
  - OpenCode connected to the BrowserOS MCP server
    (`mcp session initialized ... agent=opencode-quick-rabbit`).
  - `GET /api/v1/assistant/sessions` returned only the app-owned conversation
    (1 row), not the user's coding sessions.

## Known gaps / next
- Agent mode is wired end-to-end at the API level but not yet validated against
  a live browser in this environment (no Chromium with CDP on port 9005 here).
- Tab context attach (current tab / selection) is not wired into the composer.
- Message edit/resend and regenerate are not exposed yet.
- Permissions: backend surfaces OpenCode permission requests and the UI can
  approve/reject them; the BrowserOS MCP tool bridge must also enforce
  sensitive-action policy (Phase 3).
- OpenCode runs with the user's data directory so provider credentials work.
  Sessions are directory-filtered, but a separate profile/config review is
  still required (SECURITY.md).
- OpenAPI contract entries + generated TS DTOs for the new routes: pending.
- Multi-agent orchestration, memory, remote PWA: not started.

## Next steps
1. Attach the active tab + selection as composer context; verify Ask summarises
   a real page.
2. Add message edit/resend + regenerate.
3. Add assistant settings UI (free-only, default model, agent limits).
4. Add OpenAPI contract entries + regenerate `@browseros/claw-api`.
5. Phase 3: orchestrator + parallel agents with tab-group workspaces.
6. Phase 4: memory + recovery. Phase 5: remote gateway + PWA.
