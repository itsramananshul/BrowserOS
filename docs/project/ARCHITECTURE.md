# Architecture (Baseline + Target)

## Baseline (inspected)

### Repo / runtime
- Monorepo: packages/browseros (Chromium fork/build patches) + packages/browseros-agent (neo agent platform).
- packages/browseros-agent/apps/claw-server (Rust, axum, rmcp): MCP server at /mcp, HTTP API /api/v1/*, sessions/audit/recordings/replay/skills/harness connections/plan/capture. Uses BrowserOS CDP via rowseros-cdp/rowseros-mcp.
- packages/browseros-agent/apps/claw-app (WXT React extension): new-tab cockpit UI (tasks/sessions/MCP/skills/settings/audit/pro). Background/content scripts for recorder/takeover/diagnostics.
- packages/browseros-agent/apps/server (Bun/TS, Hono): AI chat/agent loop, provider factory, MCP clients, session store; used by pps/app.
- packages/browseros-agent/apps/app (WXT React): sidepanel "Assistant" chat UI with provider selection/modes/MCP settings.
- crates/harness-integrations: detects/links MCP configs for Claude/Codex/Cursor/OpenCode/Antigravity/VS Code/Zed and manages managed skill install.

### Existing relevant primitives
- Browser automation: rowseros-mcp tools + claw-server MCP dispatch/effects/observers/guards; tab grouping/workspace ownership in sessions/tab cleanup.
- OpenCode presence today: harness integration catalog + MCP link paths (opencode.json/opencode.jsonc); no managed OpenCode runtime/process for in-browser chat.
- Persistence: SQLite DB (claw-server/src/db), JSON stores, recordings/screenshots/audit logs.
- Security-ish primitives: request hygiene for /mcp, session/transport identity, takeover/help flow, audit redaction in recorder.

## Target V1 architecture (to implement)

### Control plane (new, Rust in claw-server)
- services/opencode_runtime: detect/install guidance, spawn/manage opencode serve (or SDK-compatible server), health checks, port lifecycle, crash recovery, graceful shutdown, version pin/config.
- services/opencode_client: HTTP/SSE/WebSocket client to OpenCode server API (sessions/messages/models/providers/permissions/events/cancel).
- services/assistant: Ask/Agent conversation orchestration, context assembly (active tab/selected tabs/attachments/memory), streaming to UI, tool permission gate.
- services/agent_orchestrator: primary assistant -> child agent sessions/tasks, bounded concurrency/budgets/retries, workspace assignment, result synthesis metadata.
- services/memory: structured local memory + FTS (SQLite), extraction/retrieval policies, CRUD/export/import, no secrets.
- services/remote_gateway: authenticated remote API (HTTP+WS/SSE), pairing/device registry, approvals, event stream/state sync; disabled by default; binds localhost/private interfaces only.

### Data model additions (SQLite migrations)
- conversations/messages/model selections
- agent tasks/runs (parent/child), status/events, assigned workspace/tab group, model, budgets
- permissions/approval requests/audit decisions
- memory items (kind, content, source, confidence, timestamps, deleted)
- paired devices/sessions/tokens (hashed), remote settings

### UI surfaces (claw-app / neo extension)
- Toolbar-openable assistant sidebar/panel (new entrypoint) + full assistant workspace route sharing state.
- Ask/Agent composer with model selector, tab context attachment, streaming, stop/regenerate/edit-resend.
- Agent dashboard (active/queued/completed/failed, progress, workspace preview, takeover/cancel).
- Memory/settings pages: models/providers, agents, memory, remote access, privacy/security, runtime diagnostics.

### Security boundaries
- Browser agents run via BrowserOS MCP tools only; no arbitrary shell/fs/devtools by default.
- Backend enforces permission categories and approvals before tool execution.
- Agent workspace isolation: per-agent tab group/window + server-side ownership checks; clear distinction shared-auth vs isolated profile.
- Remote gateway never exposes raw OpenCode/MCP/CDP ports; auth + device revocation + short-lived pairing.
- Treat page/tool/external content as untrusted; prompt-injection defenses and redaction.

## Key decisions (initial)
- Use OpenCode as primary agent engine via managed local server API/SDK contract (version pinned after verification).
- Reuse existing claw-server session/audit/tab-group infrastructure for agent workspaces and history.
- Prefer Rust control-plane integration inside claw-server for one runtime/process model with neo backend.
- Keep Chromium patches untouched unless required; implement in agent platform/extension.
