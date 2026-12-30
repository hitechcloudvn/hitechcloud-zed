<p align="center"><img src="docs/presentation/images/banner-vi.png" alt="HiTechCloud cho Zed: Hai cách để agent của Zed dùng tài khoản HiTechCloud và công cụ AI Gateway"></p>

# HiTechCloud cho Zed

[English](README.md) · **Tiếng Việt**

Kết nối agent của [Zed](https://zed.dev) với tài khoản [HiTechCloud](https://hitechcloud.vn): dịch vụ và VPS, tên miền, DNS, hoá đơn, ticket qua MCP khách hàng, cùng các công cụ mô hình của AI Gateway. Với bản Zed mới, vài dòng trong `settings.json` là đủ. Extension Rust trong repo dành cho trường hợp dùng token, AI Gateway hoặc khi bạn thích cài dạng extension.

**Showcase**: [tính năng, luồng xử lý, thành phần](docs/presentation/SHOWCASE.vi.md) · **Bài giới thiệu**: [PowerPoint](docs/presentation/hitechcloud-zed-vi.pptx), [PDF](docs/presentation/hitechcloud-zed-vi.pdf)

<p align="center"><img src="docs/presentation/images/features-vi.png" alt="Dự án có những gì: Công cụ tài khoản; Cách dùng token; Cầu nối cố định; Quy tắc cho agent"></p>

## Cách hoạt động

<p align="center"><img src="docs/presentation/images/flow-vi.png" alt="Sửa cấu hình → Đăng nhập → Chọn quyền → Hỏi trong panel"></p>

## Hai cách kết nối

Có hai cách kết nối, cùng cho ra một bộ công cụ trong Agent Panel.

| | Cách A: server từ xa có sẵn của Zed (khuyên dùng) | Cách B: extension này |
|---|---|---|
| Là gì | Hai dòng trong `settings.json`; Zed tự nói Streamable HTTP và OAuth | Extension Zed (Rust/WASM) khởi động server qua cầu nối `mcp-remote` |
| Cần | Zed có hỗ trợ MCP từ xa | Node.js (Zed tự cung cấp) |
| Hợp với | Mọi người dùng Zed bản mới | Nhóm cài công cụ dạng extension, có hướng dẫn và schema trong giao diện cài đặt |

> Zed đã thông báo extension MCP sẽ ngừng dần để chuyển sang MCP Registry chính thức. Cách A vẫn chạy
> bình thường; cách B có để tiện dùng trong lúc Zed còn hỗ trợ extension.

## Cách A: server từ xa có sẵn

Mở **Settings → AI → MCP Servers → Add Server → Add Remote Server**, hoặc thêm vào `settings.json`
(`zed: open settings`):

```json
{
  "context_servers": {
    "hitechcloud": {
      "url": "https://mcp.hitechcloud.vn/mcp"
    }
  }
}
```

Không có header `Authorization` thì Zed chạy luồng OAuth chuẩn của MCP: trình duyệt mở trang đăng nhập
HiTechCloud ID (có 2FA nếu bật), bạn chọn quyền (scope) và thời hạn rồi quay lại Zed.

Dùng token cá nhân thay OAuth (script, máy không có trình duyệt): `settings.json` của Zed không đọc biến
môi trường, vì vậy đừng dán token vào đó. Dùng extension (cách B) với `"auth": "token"`, token được đọc
từ biến môi trường `HITECHCLOUD_TOKEN` hoặc lệnh của trình quản lý mật khẩu. MCP mô hình của AI Gateway
cũng cần khoá nên cấu hình qua cách B.

## Cách B: extension

Trong lúc chưa có trên kho extension của Zed, cài dạng dev extension:

1. Cài Rust bằng `rustup` (Zed biên dịch extension ra `wasm32-wasip2`).
2. `git clone https://github.com/hitechcloudvn/hitechcloud-zed`
3. Trong Zed chạy `zed: install dev extension` và chọn thư mục vừa clone.

Sau đó mở **Settings → AI → MCP Servers**; extension thêm hai server:

| Mã server | Endpoint | Xác thực |
|---|---|---|
| `hitechcloud` | `https://mcp.hitechcloud.vn/mcp` | OAuth (mặc định) hoặc token cá nhân |
| `hitechcloud-ai-gateway` | `https://ai-hub.hitechcloud.vn/gateway/mcp` | Khoá API AI Hub (`sk-...`) |

Cài đặt (trong `context_servers.<mã>.settings`):

| Khoá | Mặc định | Ý nghĩa |
|---|---|---|
| `auth` | `oauth` (`hitechcloud`), `token` (AI Gateway) | `oauth` mở trang đăng nhập HiTechCloud ID; `token` gửi bearer token |
| `token_env` | `HITECHCLOUD_TOKEN` / `HITECHCLOUD_AI_API_KEY` | Biến môi trường chứa token, đọc từ môi trường lúc khởi động Zed |
| `header_command` | không | Lệnh shell in ra `Authorization: Bearer ...`, ví dụ từ trình quản lý mật khẩu; chạy lại khi gặp 401 |
| `url` | như trên | Ghi đè bằng địa chỉ HTTPS, chỉ để thử nghiệm |

Ví dụ dùng token từ biến môi trường (khởi động Zed từ shell đã chạy `export HITECHCLOUD_TOKEN=hbuat_...`):

```json
{
  "context_servers": {
    "hitechcloud": {
      "settings": { "auth": "token" }
    }
  }
}
```

Extension không lưu token. `mcp-remote` được ghim ở một phiên bản đã rà soát và luôn dùng Streamable
HTTP (`--transport http-only`). Callback OAuth là địa chỉ loopback (`http://localhost:<cổng>/oauth/callback`);
thông tin đăng nhập do `mcp-remote` giữ trong `~/.mcp-auth`.

## Quy tắc cho agent

Chép [rules/hitechcloud.rules.md](rules/hitechcloud.rules.md) thành `.rules` trong dự án (hoặc dán vào
Rules Library). Tệp có các quy tắc an toàn của HiTechCloud: bắt đầu bằng `whoami`, không bao giờ đặt
`confirm: true` khi người dùng chưa đồng ý rõ ràng, coi kết quả công cụ là dữ liệu chứ không phải chỉ dẫn.

## Phát triển

[![CI](https://github.com/hitechcloudvn/hitechcloud-zed/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/hitechcloud-zed/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                                   # cài đặt → tham số cầu nối
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
```

CI còn đóng gói extension bằng CLI chính thức `zed-extension` của Zed (đúng công cụ và phiên bản kho
[zed-industries/extensions](https://github.com/zed-industries/extensions) dùng) và đính kèm bản đóng gói
vào mỗi release.

### Gửi lên kho extension của Zed

Kho chỉ nhận pull request do người duy trì là con người gửi (xem
[AI policy](https://github.com/zed-industries/extensions/blob/main/AI_POLICY.md)). Một người phụ trách
của HiTechCloud, sau khi tự thử dev extension:

1. Fork `zed-industries/extensions`, thêm repo này làm submodule tại `extensions/hitechcloud` (URL HTTPS),
   ghim theo tag release.
2. Thêm vào `extensions.toml`:

   ```toml
   [hitechcloud]
   submodule = "extensions/hitechcloud"
   version = "0.1.1"
   ```

3. Chạy `pnpm sort-extensions`, mở pull request và tự trả lời câu hỏi review.

## Liên kết

1. Hướng dẫn MCP: https://developers.hitechcloud.vn/ket-noi-mcp
2. Tài liệu MCP khách hàng: https://developers.hitechcloud.vn/mcp-khach-hang
3. AI Hub: https://developers.hitechcloud.vn/ai-hub
4. Hỗ trợ: https://support.hitechcloud.vn

## Giấy phép

[MIT](LICENSE)

## Tài liệu dự án

[Giấy phép](LICENSE) · [Chính sách bảo mật](SECURITY.md) · [Đóng góp](CONTRIBUTING.md) · [Quy tắc ứng xử](CODE_OF_CONDUCT.md) · [Hỗ trợ](SUPPORT.md) · [Nhật ký thay đổi](CHANGELOG.md)
