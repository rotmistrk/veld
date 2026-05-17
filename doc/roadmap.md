# Veld Ecosystem Roadmap

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│  Applications                                               │
│  ├── kairn (TUI IDE)                                        │
│  └── duir (todo tree manager)                               │
├─────────────────────────────────────────────────────────────┤
│  App-Specific Bridges                                       │
│  ├── rusticle integration (commands, keybindings, config)   │
│  ├── LSP client (kairn only)                                │
│  ├── git integration (kairn only)                           │
│  └── build system (kairn only)                              │
├─────────────────────────────────────────────────────────────┤
│  Shared Libraries                                           │
│  ├── veld-edit    — editor engine (keymap-agnostic)         │
│  ├── veld-term    — VTE terminal buffer + PTY               │
│  ├── veld-vfs     — virtual filesystem trait                │
│  ├── mcp-core     — MCP protocol (JSON-RPC, tools)          │
│  ├── duir-core    — todo tree model (already exists)        │
│  └── rusticle     — Tcl interpreter (already exists)        │
├─────────────────────────────────────────────────────────────┤
│  Veld Framework                                             │
│  ├── veld-core    — traits, buffer, layout, events, theme   │
│  ├── veld-render  — crossterm backend                       │
│  └── veld-widgets — reusable UI components                  │
└─────────────────────────────────────────────────────────────┘
```

## Reusable Libraries

### veld-edit (editor engine)

Keymap-agnostic text editor with pluggable everything:
- **Document trait**: file, buffer, read-only, remote
- **Keymap trait**: vim, emacs, standard, readonly
- **CommandRegistry trait**: apps register commands (via rusticle or hardcoded)
- **KeymapConfig trait**: apps modify bindings at runtime
- **Highlighter trait**: syntect, tree-sitter, or custom

Status: Scaffolded (traits + TextBuffer + UndoLog + tests)

### veld-term (terminal)

VTE terminal buffer + PTY management:
- VTE parser (CSI, OSC, SGR sequences)
- Cell grid with scrollback
- PTY spawn/read/write
- Bracketed paste, mouse protocol

Status: Not started

### veld-vfs (virtual filesystem)

Pluggable filesystem abstraction:
- **Vfs trait**: list, read, write, exists, is_dir, watch
- **LocalVfs**: real filesystem
- **S3Vfs**: AWS S3 (duir storage)
- **MemoryVfs**: in-memory (tests, scratch)
- **GitVfs**: git tree objects (kairn)

Status: Not started

### mcp-core (MCP protocol)

Model Context Protocol implementation:
- JSON-RPC 2.0 dispatch
- Tool registration and invocation
- Pluggable transport (stdio, unix socket, TCP)
- Schema validation

Status: Not started (implemented twice in kairn + duir, needs extraction)

## Power Widgets (veld-widgets)

### Existing (Milestone 2 complete)
- InputLine + Selectable + Navigable + Completable
- ListView + InlineEditable + Filterable
- TreeView + Expandable
- TableView + Columnar
- TreeTableView
- TabBar
- ScrollView
- CommandPalette
- StatusBarChrome, WindowChrome

### Planned

| Widget | What | Priority |
|--------|------|----------|
| **MessageList** | Accumulated messages (errors, warnings, info) with severity, timestamps, source. Integrates with DiagnosticBar. | Phase 1 |
| **DiagnosticBar** | Status bar widget showing latest message + counts. Opens MessageList on activation. | Phase 1 |
| **FuzzySelect** | Fuzzy-matching selection list (file find, command palette, node search) | Phase 2 |
| **FileTree** | VFS-backed tree view (local, S3, git). Extends TreeView with veld-vfs. | Phase 2 |
| **StructuralEditor** | JSON/YAML/TOML tree editor. Replaces text editor in-place. Add/remove nodes, disabled-key editing for values only. Pluggable source (Document trait). | Phase 3 |
| **CsvView** | Tabular CSV view+edit. Extends TableView with file/memory source, column types, sorting, filtering. | Phase 3 |

### MessageList + DiagnosticBar Pattern

```
┌─────────────────────────────────────────────────┐
│ [editor/content area]                           │
├─────────────────────────────────────────────────┤
│ ✗1 ⚠3 │ "unused variable x" (line 42)         │  ← DiagnosticBar
└─────────────────────────────────────────────────┘
         │ Enter / click
         ▼
┌─ Messages ──────────────────────────────────────┐
│ ✗ error: unused variable `x` (line 42)         │  ← MessageList
│ ⚠ warn: dead code (line 15)                    │
│ ⚠ warn: unused import (line 3)                 │
└─────────────────────────────────────────────────┘
```

Both apps need this: kairn for LSP/build diagnostics, duir for validation/sync errors.

## Implementation Phases

### Phase 1: Editor + Diagnostics (current)
1. ✅ veld-edit scaffold (traits, TextBuffer, UndoLog)
2. veld-edit: implement Editor (EditorOps impl)
3. veld-edit: VimKeymap (normal/insert/visual/ex)
4. veld-edit: StandardKeymap (shift-select, Ctrl shortcuts)
5. veld-edit: ReadOnlyKeymap (less-like navigation)
6. veld-vfs: trait + LocalVfs
7. MessageList widget
8. DiagnosticBar widget

### Phase 2: Terminal + Navigation
9. veld-term: VTE parser + cell grid
10. veld-term: PTY spawn/management
11. FuzzySelect widget
12. FileTree widget (veld-vfs backed)
13. mcp-core: extract from kairn/duir

### Phase 3: Advanced Widgets + Port
14. StructuralEditor
15. CsvView
16. Port duir-tui to veld
17. Port kairn to veld
18. rusticle-tk port to veld

## App-Specific Components (NOT in veld)

| Component | App | Reason |
|-----------|-----|--------|
| LSP client | kairn | IDE-specific protocol |
| Git integration | kairn | IDE-specific |
| Build system detection | kairn | IDE-specific |
| S3 storage backend | duir | Uses veld-vfs trait, impl lives in duir |
| Encryption layer | duir | duir-core owns this |
| Export (docx/pdf/md) | duir | duir-core owns this |
