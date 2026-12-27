# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.1] - 2026-12-27

### Changed

1. `scripts/scan_public.py` uses generic rules (no IPv4 literals, no internal or staff-only hosts)
   instead of listing specific addresses. Release v0.1.0 was withdrawn.

## [0.1.0] - 2026-12-27

### Added

1. Zed extension `hitechcloud` (Rust, `zed_extension_api` 0.7.0, `wasm32-wasip2`) with two context
   servers: `hitechcloud` (customer MCP `https://mcp.hitechcloud.vn/mcp`, OAuth or personal access
   token) and `hitechcloud-ai-gateway` (model MCP `https://ai-hub.hitechcloud.vn/gateway/mcp`,
   AI Hub API key), started through a pinned `mcp-remote` 0.20.0 bridge.
2. Settings schema, default settings and installation instructions shown in Zed's MCP settings.
3. Native remote-server instructions for `settings.json`, agent rules template, README in English and
   Vietnamese.
4. CI: rustfmt, clippy, unit tests, `wasm32-wasip2` build, packaging with Zed's official
   `zed-extension` CLI, secret and public-content scans. Release attaches the packaged extension.

[Unreleased]: https://github.com/hitechcloudvn/hitechcloud-zed/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/hitechcloudvn/hitechcloud-zed/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/hitechcloudvn/hitechcloud-zed/releases/tag/v0.1.0
