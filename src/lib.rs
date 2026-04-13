use zed_extension_api as zed;

#[derive(Default)]
struct InferenceExtension;

impl zed::Extension for InferenceExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &zed::ContextServerId,
        _project: &zed::Project,
    ) -> zed::Result<zed::Command> {
        Ok(zed::Command {
            command: "npx".to_string(),
            args: vec![
                "-y".to_string(),
                "mcp-remote".to_string(),
                "https://api.inference.sh/mcp".to_string(),
            ],
            env: vec![],
        })
    }
}

zed::register_extension!(InferenceExtension);
