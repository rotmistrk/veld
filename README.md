# Veld

A Turbo Vision-inspired TUI framework in Rust.

Retained-mode view tree with generic composition, three-phase event dispatch,
dirty tracking, and diff-flush rendering.

## Documentation

- [Architecture](doc/architecture.md) — core design, traits, composition model
- [Roadmap](doc/roadmap.md) — ecosystem plan and implementation phases

## Crates

| Crate | Purpose |
|-------|---------|
| `veld-core` | Traits, generics, Buffer, Cell, geometry, events, theme |
| `veld-edit` | Text editing engine (keymap-agnostic, pluggable) |
| `veld-platform` | Platform-specific code (pipe waker, poll) |
| `veld-render` | Terminal backend (crossterm, diff flush) |
| `veld-term` | Terminal detection and capabilities |
| `veld-vfs` | Virtual filesystem trait + visitor pattern |
| `veld-widgets` | Reusable UI components (LeafContent/GroupChrome impls) |
| `veld-lsp` | LSP client |
| `veld-mcp` | MCP server (exposes editor tools to AI agents) |
| `veld-test-util` | Test infrastructure (snapshot, inject, assert) |

## Status

Framework frozen. Ready for application migration (kairn).

## License

MIT
