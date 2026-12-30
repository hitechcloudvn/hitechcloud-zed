<p align="center"><img src="images/banner-vi.png" alt="HiTechCloud cho Zed"></p>

# Showcase: HiTechCloud cho Zed

[English](SHOWCASE.md) · **Tiếng Việt** · [Về README](../../README.vi.md)

Hai cách để agent của Zed dùng tài khoản HiTechCloud và công cụ AI Gateway.

Tải về: [PowerPoint](hitechcloud-zed-vi.pptx) · [PDF](hitechcloud-zed-vi.pdf)

## Cách nào hợp với bạn

| Trước đây | Với dự án này |
| --- | --- |
| Bạn dùng Zed bản mới và có trình duyệt | Cách A: máy chủ từ xa có sẵn, Zed tự lo OAuth |
| Bạn cần token thay cho trình duyệt | Cách B đọc token từ biến môi trường hoặc một lệnh |
| Bạn cần công cụ mô hình của AI Gateway | Cách B thêm máy chủ thứ hai cho việc này |

## Dự án có những gì

<img src="images/features-vi.png" alt="Công cụ tài khoản; Cách dùng token; Cầu nối cố định; Quy tắc cho agent">

## Cách A theo từng bước

<img src="images/flow-vi.png" alt="Sửa cấu hình → Đăng nhập → Chọn quyền → Hỏi trong panel">

## Trong repo có gì

| Thành phần | Nhiệm vụ |
| --- | --- |
| extension.toml | Manifest của extension với hai context server |
| src/ | Mã Rust đổi thiết lập thành lệnh chạy cầu nối |
| rules/hitechcloud.rules.md | Quy tắc để chép vào .rules hoặc Rules Library |

## Bắt đầu với cách A

1. Thêm context server vào settings.json
2. Đăng nhập khi trình duyệt mở
3. Chép tệp quy tắc vào dự án
4. Chỉ cài dev extension khi cần cách B

```json
{
  "context_servers": {
    "hitechcloud": {
      "url": "https://mcp.hitechcloud.vn/mcp"
    }
  }
}
```

## Điều cần biết

- **Extension MCP sẽ ngừng dần.** Zed đã thông báo; cách A không phụ thuộc extension
- **Chưa có trong kho Zed.** Cài dạng dev extension, cần Rust qua rustup
- **Đừng để token trong settings.json.** Zed không thay biến môi trường ở tệp này

## Xem trước bài giới thiệu

[<img src="images/deck-vi.png" alt="Xem trước bài giới thiệu">](hitechcloud-zed-vi.pdf)
