<p align="center"><img src="images/banner-en.png" alt="HiTechCloud for Zed"></p>

# HiTechCloud for Zed: showcase

**English** · [Tiếng Việt](SHOWCASE.vi.md) · [Back to README](../../README.md)

Two ways to give the Zed agent your HiTechCloud account and the AI Gateway tools.

Download: [PowerPoint](hitechcloud-zed-en.pptx) · [PDF](hitechcloud-zed-en.pdf)

## Which way fits you

| Before | With this project |
| --- | --- |
| You have a current Zed and a browser | Option A: native remote server, OAuth handled by Zed |
| You need a token instead of a browser | Option B reads it from the environment or a command |
| You want the AI Gateway model tools | Option B adds a second server for them |

## What the project provides

<img src="images/features-en.png" alt="Account tools; Token handling; Pinned bridge; Agent rules">

## Option A step by step

<img src="images/flow-en.png" alt="Edit settings → Sign in → Choose scopes → Ask in the panel">

## What is in the repository

| Part | What it does |
| --- | --- |
| extension.toml | Extension manifest with two context servers |
| src/ | Rust code that turns settings into the bridge command |
| rules/hitechcloud.rules.md | Rules to copy into .rules or the Rules Library |

## Start with option A

1. Add the context server to settings.json
2. Sign in when the browser opens
3. Copy the rules file into your project
4. Install the dev extension only if you need option B

```json
{
  "context_servers": {
    "hitechcloud": {
      "url": "https://mcp.hitechcloud.vn/mcp"
    }
  }
}
```

## Good to know

- **MCP extensions are being phased out.** Zed announced it; option A does not depend on extensions
- **Not in the Zed registry.** Install it as a dev extension, which needs Rust through rustup
- **No token in settings.json.** Zed does not expand environment variables there

## Deck preview

[<img src="images/deck-en.png" alt="Deck preview">](hitechcloud-zed-en.pdf)
