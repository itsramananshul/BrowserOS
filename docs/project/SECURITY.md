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

## Known isolation limitation (V1)
BrowserOS MCP isolates agents by **session and tab-group ownership**, but explicitly
allows one agent to read another agent's page ("You are allowed to use it; leave it
as you found it"). The automated isolation test therefore proves separate sessions,
separate ownership labels and separate tab groups, and that cross-agent access is
flagged as another agent's page — it does **not** prove refusal. Strict refusal
requires a new owner guard in `claw-server` (dispatch-level), which is pending.
