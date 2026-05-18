# Integrating veld-mcp into your application

## Overview

veld-mcp provides the MCP server stack. Your application provides:
- The state (editor buffers, cursor, diagnostics)
- The event loop integration (drain queue, execute, reply)
- The CLI flag (`--mcp-connect`) for bridge mode

## Wiring Steps

### 1. Create the Waker and Command Queue

```rust
use veld_platform::pipe_waker::create_pipe;
use veld_mcp::session::McpCommandQueue;

let (wake_read, waker) = create_pipe();
let waker_arc: Arc<dyn veld_core::waker::Waker> = Arc::new(waker.clone());
let cmd_queue = McpCommandQueue::new(waker_arc);
```

### 2. Start the MCP Listener

```rust
use veld_mcp::listener::start_listener;
use veld_mcp::socket_path;
use veld_mcp::agent_file;

let project_root = std::env::current_dir().unwrap();
let sock_path = socket_path::socket_path(&project_root);

// Your app's tools (implement veld_mcp::tool::Tool)
let tools = my_editor_tools();

start_listener(&sock_path, tools, cmd_queue.clone(), "myapp", "0.1").unwrap();
socket_path::set_socket_env(&sock_path);
agent_file::ensure_agent_file(&project_root);
```

### 3. Event Loop: Drain Queue on Wake

```rust
loop {
    let event = backend.poll_event(timeout);

    // Always drain MCP queue (poll_event returns None on wake)
    for req in cmd_queue.drain() {
        let result = handle_mcp_action(&mut app_state, &req.action);
        let _ = req.reply.send(result);
    }

    // Handle terminal events
    if let Some(ev) = event {
        app.handle_event(ev);
    }
}
```

### 4. Handle MCP Actions

```rust
fn handle_mcp_action(
    state: &mut AppState,
    action: &McpAction,
) -> Result<serde_json::Value, String> {
    match action {
        McpAction::GetText { start_line, end_line } => {
            let text = state.buffer.lines(*start_line..*end_line).join("\n");
            Ok(serde_json::json!(text))
        }
        McpAction::SetText { start_line, start_col, end_line, end_col, text } => {
            state.buffer.replace_range(/* ... */);
            Ok(serde_json::json!("ok"))
        }
        // ... other actions
    }
}
```

### 5. Bridge Mode (CLI)

```rust
fn main() {
    if args.contains("--mcp-connect") {
        veld_mcp::bridge::run_bridge().unwrap();
        return;
    }
    // ... normal TUI startup
}
```

### 6. Cleanup on Exit

```rust
socket_path::cleanup(&sock_path);
```

## Architecture Diagram

```
kiro (AI agent)
  │ stdio
  ▼
veld --mcp-connect (bridge process)
  │ Unix socket
  ▼
Listener thread → Handler thread
  │                    │
  │  read tools:       │  write tools:
  │  snapshot.lock()   │  cmd_queue.send(action)
  │                    │       │
  │                    │       ▼ waker.wake()
  │                    │
  ▼                    ▼
Main thread event loop
  poll_event() returns None on wake
  drain cmd_queue → execute → reply
```
