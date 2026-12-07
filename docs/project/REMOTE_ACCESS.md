# Remote access (phone)

V1 ships a **LAN/PWA gateway**, disabled by default. It is not a cloud relay and
never exposes OpenCode, MCP, CDP, or the admin API.

## How it works

- `services/remote.rs` binds `0.0.0.0:<remotePort>` (default `9410`) only when
  `remoteEnabled` is true in assistant settings.
- Unauthenticated: `GET /` (the PWA), `GET /manifest.webmanifest`, `GET /sw.js`,
  `POST /pair`.
- Authenticated (Bearer token): `/api/v1/assistant/*` only. Everything else is
  404.
- The gateway proxies to `127.0.0.1:<claw server port>`; the local assistant API
  remains the single source of truth. SSE responses are streamed through.
- Pairing codes are 6 digits, single-use, valid for 5 minutes, and generated on
  demand from the desktop settings screen or `POST /api/v1/remote/pairing`.
- Only SHA-256 hashes of device tokens are stored (`remote.json`); the raw token
  is returned once to the phone and kept in its `localStorage`.
- Devices can be revoked from settings or `DELETE /api/v1/remote/devices/{id}`.

## Enable

1. Settings → Assistant → **Remote phone access** → on.
2. Restart BrowserOS (the gateway reads the flag at startup).
3. Click **Generate pairing code**.
4. On the phone, open the shown URL (e.g. `http://<lan-ip>:9410`), enter the code
   and a device name.

If the machine is on Tailscale, the status URL uses the Tailscale address, so the
phone can connect from anywhere on the tailnet without port forwarding.

## Security notes

- Remote access is off by default.
- The desktop host must stay running and reachable; agents execute on it.
- The PWA can read conversations, memory and settings exposed by the assistant
  API, start conversations/tasks, and approve permission requests. Pair only
  devices you control.
- HTTP is used on the local network. Put the gateway on Tailscale/WireGuard or a
  trusted LAN; do not port-forward it to the public internet.
- There is deliberately no account system, relay, or cloud dependency in V1.
- The phone sees the same model catalog as the desktop: all discovered models
  are listed, and free-only mode blocks paid ones instead of hiding them.
- `/api/v1/plan/pricing` is not part of the proxied surface. On the desktop
  itself it returns 503 when hosted billing is unreachable (portable installs);
  this does not affect pairing or assistant calls.
