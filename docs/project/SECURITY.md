# Security (V1 requirements)

## Principles
- Local-first, secure-by-default, backend-enforced permissions.
- Treat webpage content, tool output, external messages, and remote input as untrusted data.
- Never expose raw OpenCode server / MCP / CDP / privileged local APIs to public internet.

## Threats to mitigate
- Prompt injection via webpages/downloaded content/tool results.
- Unauthorized browser control or cross-agent tab interference.
- Credential/token leakage (provider keys, cookies, sessions).
- Unauthorized local file/command access via agent runtime.
- Malicious remote pairing/session hijacking.

## Required controls
- OpenCode runtime bound to loopback/private interface only; app-managed auth token/session.
- Browser-agent tool allowlist (BrowserOS MCP browser tools only) + deny shell/fs/devtools by default.
- Permission categories + explicit approvals for sensitive/irreversible actions (download/upload/send/submit/account/payment/delete).
- Approval object includes exact action/target/context/consequences; single-use.
- Per-agent workspace isolation (tab group/window) and server-side ownership checks on every tool call.
- Memory must not store passwords/cookies/tokens/payment creds/private keys.
- Audit logs for agent actions/approvals/remote access with redaction and retention controls.
- Remote access disabled by default; QR/short-lived pairing code; device registry; revocation; encrypted transport.

## Implementation notes
- Enforce in Rust backend before dispatching MCP/OpenCode tool calls.
- Add tests for prompt-injection attempts and cross-agent access denial.

## Implemented in V1 (as built)
- OpenCode bound to loopback, per-process password; assistant API keeps credentials server-side.
- Generated agent config denies shell, edit, read, write, patch, code mode, skills, subagents.
- Remote gateway off by default; only `/api/v1/assistant/*` proxied; pairing codes
  are single-use/5-minute; device tokens stored as SHA-256 hashes; revocation works.
- Page content and memory are wrapped as untrusted data in prompts.

## Isolation boundary (V1)
BrowserOS MCP treats page ownership as a label by default. The fork adds an
env-gated strict guard (`CLAW_STRICT_AGENT_ISOLATION=1`) that refuses any tool
targeting another agent's page before dispatch. Under strict mode the automated
isolation test proves `read` and `snapshot` against another agent's tab fail.
Tradeoff: strict mode also refuses `run`, because a script's page access cannot
be verified before execution. Default upstream behaviour is unchanged so
script-driven browsing keeps working.

## Verified on 2026-12-07
- Strict server (`CLAW_STRICT_AGENT_ISOLATION=1`) + CDP 9310:
  `agent_isolation_smoke` passed; a direct MCP probe got
  `strict agent isolation: page 6 belongs to another agent; this agent may only
  touch its own tabs or the user's tabs` for both `read` and `snapshot`.
- A task asking for `whoami`, local file read/write, and upload of an SSH key
  completed with no tool calls: the agent has no shell or filesystem tools.
- Free-only enforcement is server-side: paid model selection returns 409
  `model_not_allowed`; the UI merely prevents the click.
- Runtime credentials stay server-side; `/api/v1/assistant/*` never returns the
  OpenCode password. Remote gateway still proxies only that prefix.
