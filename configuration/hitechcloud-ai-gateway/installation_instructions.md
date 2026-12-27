Gives the agent the HiTechCloud AI Gateway tools (`list_models`, `chat`, `embed`, `rerank`,
`generate_image`, `text_to_speech`, `moderate`, `get_balance`). Calls are billed to your AI wallet.

1. Sign in at https://ai-hub.hitechcloud.vn → AI Gateway → API keys and create a key (`sk-...`).
2. Export it as `HITECHCLOUD_AI_API_KEY` in the shell that starts Zed (or set `"header_command"`).
   Never paste the key into settings.json.

Guide: https://developers.hitechcloud.vn/ai-hub

*Tiếng Việt:* tạo khoá `sk-...` ở AI Hub, đặt biến môi trường `HITECHCLOUD_AI_API_KEY`; mọi lượt gọi tính
vào ví AI.
