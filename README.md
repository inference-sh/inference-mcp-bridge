# inference-mcp-bridge

A lightweight bridge that connects any stdio-based MCP client to [inference.sh](https://inference.sh). One binary, no runtime dependencies.

Agents and editors that speak MCP over stdio can use this bridge to run AI apps on inference.sh — image generation, video, audio, LLMs, code, search, and more.

## How it works

```
┌────────────┐   stdio    ┌──────────────────────┐   HTTPS    ┌──────────────┐
│ MCP client │ ─────────► │ inference-mcp-bridge  │ ────────► │ inference.sh │
│ (any)      │ ◄───────── │                       │ ◄──────── │ MCP server   │
└────────────┘  JSON-RPC  └──────────────────────┘  JSON-RPC  └──────────────┘
```

The bridge reads JSON-RPC from stdin, forwards it to inference.sh's Streamable HTTP MCP endpoint, and writes the response to stdout. Handles both single JSON responses and SSE streams.

## Install

Download the latest binary for your platform from [releases](https://github.com/inference-sh/inference-mcp-bridge/releases/latest), or build from source:

```bash
cargo build --release --manifest-path bridge/Cargo.toml
```

## Usage

```bash
export INFERENCE_API_KEY="your-api-key"
inference-mcp-bridge
```

Get an API key at [inference.sh/settings/keys](https://app.inference.sh/settings/keys).

| Variable | Default | Description |
|----------|---------|-------------|
| `INFERENCE_API_KEY` | (required) | Your inference.sh API key |
| `INFERENCE_API_URL` | `https://api.inference.sh` | API base URL |

## Client setup

### Buzz

Wire the bridge as an MCP server for [Buzz](https://github.com/block/buzz) agents:

```bash
export BUZZ_PRIVATE_KEY="nsec1..."
export BUZZ_ACP_MCP_COMMAND="inference-mcp-bridge"
export INFERENCE_API_KEY="your-api-key"

buzz-acp
```

### Claude Code

Add to your `.claude/settings.json`:

```json
{
  "mcpServers": {
    "inference-sh": {
      "command": "inference-mcp-bridge",
      "env": {
        "INFERENCE_API_KEY": "your-api-key"
      }
    }
  }
}
```

### Zed

Install the **inference.sh** extension from Zed's extension marketplace (Cmd+Shift+X). It downloads the bridge binary automatically and handles configuration through the UI.

Or configure manually in Zed `settings.json` (Cmd+,):

```json
{
  "context_servers": {
    "inference-sh": {
      "settings": {
        "api_key": "your-api-key"
      }
    }
  }
}
```

### Any stdio MCP client

Point your client at the `inference-mcp-bridge` binary with `INFERENCE_API_KEY` in the environment. Standard MCP JSON-RPC over stdio — no client-specific integration needed.

## Available tools

The bridge exposes all tools from the inference.sh MCP server:

| Tool | Description |
|------|-------------|
| `app_list` | Search and filter available apps |
| `app_get` | Get app details and input schema |
| `app_run` | Run an app and stream progress until completion |
| `task_get` | Check task status and output |
| `task_list` | List tasks with status filter |
| `task_cancel` | Cancel a running task |
| `knowledge_*` | Manage knowledge entries |
| `skill_*` | Use and manage skills |
| `mcp_*` | Connect to and call tools on other MCP servers |

## Development

### Building the bridge

```bash
cargo build --release --manifest-path bridge/Cargo.toml
```

### Building the Zed extension

```bash
rustup target add wasm32-wasip1
cargo build --target wasm32-wasip1
```

### Project structure

```
├── bridge/                 # Stdio-to-HTTP bridge binary (Rust, native)
│   ├── Cargo.toml
│   └── src/main.rs
├── src/lib.rs              # Zed extension (Rust, compiled to WASM)
├── extension.toml          # Zed extension manifest
├── configuration/          # Zed extension setup UI
└── .github/workflows/      # CI: builds bridge for all platforms on tag
```

### Releasing

Tag a version to build the bridge for all platforms and create a GitHub release:

```bash
git tag v0.2.0
git push origin v0.2.0
```

## License

MIT
