//! Pure logic that turns the user's settings into an `mcp-remote` command line.
//!
//! Kept free of Zed APIs so it can be unit-tested on the host (`cargo test`).

use schemars::JsonSchema;
use serde::Deserialize;

/// Pinned `mcp-remote` release used as the stdio-to-Streamable-HTTP bridge.
pub const MCP_REMOTE_VERSION: &str = "0.20.0";
pub const MCP_REMOTE_PACKAGE: &str = "mcp-remote";
pub const MCP_REMOTE_ENTRY: &str = "node_modules/mcp-remote/dist/proxy.js";

/// The context servers this extension provides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Server {
    /// Customer MCP: services, domains, DNS, invoices, tickets. OAuth or personal access token.
    Account,
    /// AI Gateway model MCP: list models, chat, embeddings, balance. API key only.
    AiGateway,
}

impl Server {
    pub fn from_id(id: &str) -> Result<Self, String> {
        match id {
            "hitechcloud" => Ok(Self::Account),
            "hitechcloud-ai-gateway" => Ok(Self::AiGateway),
            other => Err(format!("unknown context server `{other}`")),
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Account => "hitechcloud",
            Self::AiGateway => "hitechcloud-ai-gateway",
        }
    }

    pub fn default_url(self) -> &'static str {
        match self {
            Self::Account => "https://mcp.hitechcloud.vn/mcp",
            Self::AiGateway => "https://ai-hub.hitechcloud.vn/gateway/mcp",
        }
    }

    pub fn default_token_env(self) -> &'static str {
        match self {
            Self::Account => "HITECHCLOUD_TOKEN",
            Self::AiGateway => "HITECHCLOUD_AI_API_KEY",
        }
    }

    fn default_auth(self) -> Auth {
        match self {
            Self::Account => Auth::Oauth,
            Self::AiGateway => Auth::Token,
        }
    }
}

/// How the bridge authenticates to the server.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Auth {
    /// Sign in with HiTechCloud ID in the browser (OAuth 2.1 + PKCE). Not available for the AI Gateway.
    #[default]
    Oauth,
    /// Send `Authorization: Bearer <value of token_env>`, read from Zed's environment at start-up.
    Token,
}

/// Settings under `context_servers.<id>.settings` in Zed's settings.json.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// `oauth` (default for `hitechcloud`) or `token` (required for `hitechcloud-ai-gateway`).
    #[serde(default)]
    pub auth: Option<Auth>,
    /// Environment variable that holds the token. Defaults: HITECHCLOUD_TOKEN (hbuat_...) for
    /// `hitechcloud`, HITECHCLOUD_AI_API_KEY (sk-...) for `hitechcloud-ai-gateway`.
    #[serde(default)]
    pub token_env: Option<String>,
    /// Shell command that prints `Authorization: Bearer ...` (for example from a password manager).
    /// Takes precedence over `token_env` when `auth` is `token`.
    #[serde(default)]
    pub header_command: Option<String>,
    /// Override the MCP endpoint (HTTPS only). Leave unset in normal use.
    #[serde(default)]
    pub url: Option<String>,
}

fn valid_env_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c == '_' || c.is_ascii_alphabetic())
        && chars.all(|c| c == '_' || c.is_ascii_alphanumeric())
}

fn valid_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty() && !host.contains('@') && !url.chars().any(char::is_whitespace)
}

/// Build the arguments passed to `node` (the first one is the bridge entry script).
pub fn bridge_args(
    server: Server,
    settings: &Settings,
    entry: &str,
) -> Result<Vec<String>, String> {
    let url = settings.url.as_deref().unwrap_or(server.default_url());
    if !valid_url(url) {
        return Err(format!("`url` must be an https:// address, got `{url}`"));
    }
    let auth = settings.auth.unwrap_or(server.default_auth());
    if server == Server::AiGateway && auth == Auth::Oauth {
        return Err(
            "the AI Gateway MCP needs `\"auth\": \"token\"` with an AI Hub API key (sk-...)".into(),
        );
    }

    let mut args = vec![
        entry.to_string(),
        url.to_string(),
        "--transport".into(),
        "http-only".into(),
    ];
    if auth == Auth::Token {
        match settings.header_command.as_deref().map(str::trim) {
            Some(cmd) if !cmd.is_empty() => {
                args.extend(["--header-command".into(), cmd.to_string()]);
            }
            _ => {
                let env = settings
                    .token_env
                    .as_deref()
                    .unwrap_or(server.default_token_env());
                if !valid_env_name(env) {
                    return Err(format!("`token_env` is not a valid variable name: `{env}`"));
                }
                args.extend([
                    "--header".into(),
                    format!("Authorization: Bearer ${{{env}}}"),
                ]);
            }
        }
        args.push("--no-oauth".into());
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTRY: &str = "/ext/node_modules/mcp-remote/dist/proxy.js";

    #[test]
    fn account_defaults_to_oauth() {
        let args = bridge_args(Server::Account, &Settings::default(), ENTRY).unwrap();
        assert_eq!(
            args,
            [
                ENTRY,
                "https://mcp.hitechcloud.vn/mcp",
                "--transport",
                "http-only"
            ]
        );
    }

    #[test]
    fn account_token_reads_env_var() {
        let s = Settings {
            auth: Some(Auth::Token),
            ..Default::default()
        };
        let args = bridge_args(Server::Account, &s, ENTRY).unwrap();
        assert!(args.contains(&"Authorization: Bearer ${HITECHCLOUD_TOKEN}".to_string()));
        assert_eq!(args.last().unwrap(), "--no-oauth");
    }

    #[test]
    fn header_command_wins_over_env() {
        let s = Settings {
            auth: Some(Auth::Token),
            token_env: Some("OTHER".into()),
            header_command: Some(
                "pass show hitechcloud | sed 's/^/Authorization: Bearer /'".into(),
            ),
            url: None,
        };
        let args = bridge_args(Server::Account, &s, ENTRY).unwrap();
        assert!(args.contains(&"--header-command".to_string()));
        assert!(!args.iter().any(|a| a.contains("OTHER")));
    }

    #[test]
    fn ai_gateway_requires_token() {
        let s = Settings {
            auth: Some(Auth::Oauth),
            ..Default::default()
        };
        assert!(bridge_args(Server::AiGateway, &s, ENTRY).is_err());
        let args = bridge_args(Server::AiGateway, &Settings::default(), ENTRY).unwrap();
        assert!(args.contains(&"https://ai-hub.hitechcloud.vn/gateway/mcp".to_string()));
        assert!(args.contains(&"Authorization: Bearer ${HITECHCLOUD_AI_API_KEY}".to_string()));
    }

    #[test]
    fn rejects_bad_input() {
        let http = Settings {
            url: Some("http://mcp.hitechcloud.vn/mcp".into()),
            ..Default::default()
        };
        assert!(bridge_args(Server::Account, &http, ENTRY).is_err());
        let userinfo = Settings {
            url: Some("https://a@b.example/mcp".into()),
            ..Default::default()
        };
        assert!(bridge_args(Server::Account, &userinfo, ENTRY).is_err());
        let env = Settings {
            auth: Some(Auth::Token),
            token_env: Some("1BAD; rm".into()),
            ..Default::default()
        };
        assert!(bridge_args(Server::Account, &env, ENTRY).is_err());
    }

    #[test]
    fn server_ids_round_trip() {
        for s in [Server::Account, Server::AiGateway] {
            assert_eq!(Server::from_id(s.id()).unwrap(), s);
        }
        assert!(Server::from_id("nope").is_err());
    }

    #[test]
    fn unknown_settings_are_rejected() {
        let v = r#"{"auth":"token","tokn_env":"X"}"#;
        assert!(serde_json_from_str(v).is_err());
    }

    fn serde_json_from_str(v: &str) -> Result<Settings, String> {
        zed_extension_api::serde_json::from_str(v).map_err(|e| e.to_string())
    }
}
