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
