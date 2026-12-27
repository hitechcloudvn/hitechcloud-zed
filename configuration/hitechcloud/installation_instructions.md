Connects the agent to **your own** HiTechCloud account: services and VPS, domains, DNS, invoices,
support tickets. Requires Node.js (Zed provides it) and network access to `mcp.hitechcloud.vn`.

1. **OAuth (default):** keep `"auth": "oauth"`. When the server starts, your browser opens the
   HiTechCloud ID sign-in; choose the permissions (scopes) and lifetime, then return to Zed.
2. **Personal access token:** create a token at my.hitechcloud.vn → API & MCP (or AI Hub → MCP
   HiTechCloud của tôi), export it as `HITECHCLOUD_TOKEN` in the shell that starts Zed, and set
   `"auth": "token"`. Never paste the token into settings.json. Or use `"header_command"` to read it
   from a password manager, e.g. `"pass show hitechcloud | sed 's/^/Authorization: Bearer /'"`.

Paid, destructive and secret-revealing actions need explicit confirmation: the agent must describe the
action and wait for your yes. Guide: https://developers.hitechcloud.vn/ket-noi-mcp

*Tiếng Việt:* để trống là đăng nhập HiTechCloud ID (OAuth). Dùng token cá nhân: đặt biến môi trường
`HITECHCLOUD_TOKEN` rồi `"auth": "token"`, không dán token vào settings.json.
