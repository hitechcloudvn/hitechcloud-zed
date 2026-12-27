//! HiTechCloud extension for Zed.
//!
//! Provides two context servers for the Zed agent:
//!
//! 1. `hitechcloud`: the HiTechCloud customer MCP server (`https://mcp.hitechcloud.vn/mcp`).
//! 2. `hitechcloud-ai-gateway`: the AI Gateway model MCP (`https://ai-hub.hitechcloud.vn/gateway/mcp`).
//!
//! Zed extensions can only start local processes, so the remote Streamable HTTP servers are reached
//! through the `mcp-remote` bridge, installed by Zed from npm and run with Zed's own Node.js.

mod args;

use std::env;

use args::{Server, Settings, MCP_REMOTE_ENTRY, MCP_REMOTE_PACKAGE, MCP_REMOTE_VERSION};
use zed::settings::ContextServerSettings;
use zed_extension_api::{
    self as zed, serde_json, Command, ContextServerConfiguration, ContextServerId, Project, Result,
};

struct HiTechCloudExtension;

fn read_settings(server: Server, project: &Project) -> Result<Settings> {
    let settings = ContextServerSettings::for_project(server.id(), project)?;
    match settings.settings {
        Some(value) => serde_json::from_value(value).map_err(|e| format!("{}: {e}", server.id())),
        None => Ok(Settings::default()),
    }
}

fn ensure_bridge() -> Result<()> {
    let installed = zed::npm_package_installed_version(MCP_REMOTE_PACKAGE)?;
    if installed.as_deref() != Some(MCP_REMOTE_VERSION) {
        zed::npm_install_package(MCP_REMOTE_PACKAGE, MCP_REMOTE_VERSION)?;
    }
    Ok(())
}

impl zed::Extension for HiTechCloudExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        context_server_id: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        let server = Server::from_id(context_server_id.as_ref())?;
        let settings = read_settings(server, project)?;
        ensure_bridge()?;
        let entry = env::current_dir()
            .map_err(|e| e.to_string())?
            .join(MCP_REMOTE_ENTRY)
            .to_string_lossy()
            .into_owned();
        Ok(Command {
            command: zed::node_binary_path()?,
            args: args::bridge_args(server, &settings, &entry)?,
            env: Default::default(),
        })
    }

    fn context_server_configuration(
        &mut self,
        context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Option<ContextServerConfiguration>> {
        let server = Server::from_id(context_server_id.as_ref())?;
        let (installation_instructions, default_settings) = match server {
            Server::Account => (
                include_str!("../configuration/hitechcloud/installation_instructions.md"),
                include_str!("../configuration/hitechcloud/default_settings.jsonc"),
            ),
            Server::AiGateway => (
                include_str!(
                    "../configuration/hitechcloud-ai-gateway/installation_instructions.md"
                ),
                include_str!("../configuration/hitechcloud-ai-gateway/default_settings.jsonc"),
            ),
        };
        let settings_schema =
            serde_json::to_string(&schemars::schema_for!(Settings)).map_err(|e| e.to_string())?;
        Ok(Some(ContextServerConfiguration {
            installation_instructions: installation_instructions.to_string(),
            default_settings: default_settings.to_string(),
            settings_schema,
        }))
    }
}

zed::register_extension!(HiTechCloudExtension);
