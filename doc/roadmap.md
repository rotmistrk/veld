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
│  ├── veld-mcp     — MCP protocol (JSON-RPC, tools)          │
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

### veld-mcp (MCP protocol)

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

### Phase 1a: Editor Core (current)
1. ✅ veld-edit scaffold (traits, TextBuffer, UndoLog)
2. ✅ Editor + EditorOps implementation
3. ✅ VimKeymap (normal/insert/visual)
4. ✅ StandardKeymap (IDE shortcuts)
5. ✅ ReadOnlyKeymap (less-like)
6. ✅ Highlighter trait (viewport-based, caching contract)
7. ✅ Scaffold: WrapLayout, Viewport, Decoration, Fold, Mark, DiffModel, EditorApi
8. Implement WrapLayout (CharWrap, WordWrap) — critical for cursor correctness
9. Implement Viewport (scroll, ensure_visible with wrap awareness)
10. Implement Decoration store on Editor (add/remove/query by range)
11. Implement ChangeEvent emission + document version
12. Implement Marks (shift on edit)
13. Implement word_at_cursor, range edit API

### Phase 1b: EditorView (rendering widget)
14. EditorView (LeafContent) — buffer + cursor + selection rendering
15. Gutter (line numbers, configurable columns)
16. Wrap-aware rendering (physical rows from WrapLayout)
17. Decoration rendering (highlights, underlines, bracket match)
18. Indent guides, ruler, invisible chars, current line highlight
19. Scroll indicators in scrollbar

### Phase 1c: Diff + Split
20. DiffModel implementation (compute hunks, accept/reject)
21. DiffView (unified + side-by-side rendering)
22. FoldRegion integration (collapsed unchanged in diff)
23. SplitContainer (h/v split GroupChrome)
24. SharedBuffer (multi-view into same buffer)
25. Position sync (diff ↔ normal view)

### Phase 1d: Diagnostics + MCP API
26. MessageList widget
27. DiagnosticBar widget
28. EditorApi implementation (programmatic access)
29. Breakpoint model + gutter rendering
30. Debug current line decoration

### Phase 2: Terminal + Navigation
31. veld-vfs: LocalVfs implementation
32. veld-term: VTE parser + cell grid
33. veld-term: PTY spawn/management
34. FuzzySelect widget
35. FileTree widget (veld-vfs backed)
36. veld-mcp: extract from kairn/duir

### Phase 3: Advanced Widgets + Port
37. StructuralEditor (JSON/YAML/TOML tree editor)
38. CsvView (tabular CSV view+edit)
39. Port duir-tui to veld
40. Port kairn to veld
41. rusticle-tk port to veld

## App-Specific Components (NOT in veld)

| Component | App | Reason |
|-----------|-----|--------|
| LSP client | kairn | IDE-specific protocol |
| Git integration | kairn | IDE-specific |
| Build system detection | kairn | IDE-specific |
| S3 storage backend | duir | Uses veld-vfs trait, impl lives in duir |
| Encryption layer | duir | duir-core owns this |
| Export (docx/pdf/md) | duir | duir-core owns this |
