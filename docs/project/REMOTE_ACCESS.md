# Remote Access (V1 plan)

## Goals
- Control desktop BrowserOS agent runtime from phone over private/local network.
- Same sessions/tasks/state as desktop; remote approvals and monitoring.

## Design (planned)
- Remote gateway inside claw-server (axum), disabled by default.
- Bind loopback by default; optional LAN/private-network bind with explicit enable.
- Auth: device pairing (QR + short-lived code), issued device tokens (hashed at rest), revocation.
- Transport: HTTPS-capable/private-network compatible HTTP + WebSocket/SSE for live events.
- Mobile UI: responsive web/PWA served by gateway; no native app in V1.

## Security constraints
- No public exposure of raw OpenCode/MCP/CDP ports.
- No router port forwarding requirement.
- No proprietary cloud relay in V1.
- Explicit remote-access enablement and visible connection status.

## Status
- Not implemented yet (Phase 5).
