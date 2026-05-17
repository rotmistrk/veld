# veld-edit — Editor Engine Design

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│  EditorView (veld-widgets, LeafContent)                     │
│  Renders: buffer + cursor + gutter + decorations + wrap     │
├─────────────────────────────────────────────────────────────┤
│  Decoration Sources (pluggable, multiple)                   │
│  ├── Highlighter (syntax: syntect, tree-sitter)             │
│  ├── LSP diagnostics (squiggly underlines)                  │
│  ├── Search matches (background highlight)                  │
│  ├── Bracket matching / rainbow brackets                    │
│  ├── Debug (current line, breakpoints)                      │
│  ├── Git diff (gutter markers)                              │
│  └── User/MCP (arbitrary decorations)                       │
├─────────────────────────────────────────────────────────────┤
│  Editor Core (veld-edit)                                    │
│  ├── SharedBuffer (ref-counted, multi-view)                 │
│  ├── Viewport (scroll, wrap layout, per-view)               │
│  ├── Cursor + Selection + Marks                             │
│  ├── UndoLog (grouped operations)                           │
│  ├── Decoration model (ranges + styles)                     │
│  ├── Fold model (collapsible ranges)                        │
│  ├── DiffModel (hunks, context, accept/reject)              │
│  └── Document (pluggable storage)                           │
├─────────────────────────────────────────────────────────────┤
│  Keymap (pluggable)                                         │
│  ├── VimKeymap (normal/insert/visual/ex)                    │
│  ├── StandardKeymap (IDE shortcuts)                         │
│  └── ReadOnlyKeymap (less-like)                             │
└─────────────────────────────────────────────────────────────┘
```

## Core Features

### TextBuffer

Line-based storage (current: `Vec<String>`, future: rope/piece-table).
API is encapsulated — internals can be swapped without changing consumers.

Performance note: `Vec<String>` is known to be slow for search on moderate
files. Will swap to rope (`ropey`) or piece table before kairn port.

### WrapLayout

Maps logical (buffer) coordinates to physical (screen) coordinates.
This is the #1 source of cursor bugs — must be rigorous.

```rust
pub trait WrapLayout: Send {
    fn physical_rows(&self, line: usize) -> usize;
    fn logical_to_physical(&self, line: usize, col: usize) -> (usize, usize);
    fn physical_to_logical(&self, row: usize, col: usize) -> (usize, usize);
    fn total_physical_rows(&self) -> usize;
    fn first_row_of_line(&self, line: usize) -> usize;
    fn invalidate_from(&mut self, line: usize);
}

pub enum WrapStrategy {
    NoWrap,
    CharWrap(u16),
    WordWrap(u16),
}

pub enum WrapAlign {
    Flush,
    Indent(u16),
    MatchIndent,
    Hanging(u16),
}
```

Key invariant: ALL cursor positioning, scrolling, and rendering goes through
WrapLayout. No code ever assumes 1 logical line = 1 physical row.

### SharedBuffer

Reference-counted buffer for split views:
```rust
pub struct SharedBuffer {
    inner: Arc<Mutex<TextBuffer>>,
    version: AtomicU64,
}
```

Multiple EditorViews can reference the same SharedBuffer. Each has its own
Cursor, Selection, Viewport, UndoLog.

### Viewport

Per-view scroll state:
```rust
pub struct Viewport {
    scroll_line: usize,      // first visible logical line
    scroll_col: usize,       // horizontal scroll (no-wrap mode)
    height: u16,             // visible rows
    width: u16,              // visible cols (for wrap calculation)
    wrap_layout: Box<dyn WrapLayout>,
}
```

### Decoration Model

All visual annotations are decorations. Multiple sources contribute.
EditorView collects and renders them during draw.

```rust
pub struct Decoration {
    id: DecorationId,
    range: TextRange,
    kind: DecorationKind,
    style: Option<StyleId>,
    priority: i16,
    source: &'static str,
}

pub enum DecorationKind {
    Background,
    Underline(UnderlineStyle),
    GutterIcon(GlyphId),
    InlineText(String),
    LineBackground,
    BracketMatch,
}

pub enum UnderlineStyle { Solid, Squiggly, Dotted, Dashed }
```

Bracket matching and rainbow brackets are just decorations:
- Bracket match: `DecorationKind::BracketMatch` on the matching pair
- Rainbow brackets: `DecorationKind::Background` with depth-based StyleId

No API changes needed — any Highlighter or decoration source can emit these.

### Fold Model

Collapsible ranges (code folding, diff context):
```rust
pub struct FoldRegion {
    start_line: usize,
    end_line: usize,
    collapsed: bool,
    placeholder: String,  // "... 42 lines ..."
}
```

Folds interact with WrapLayout — collapsed regions have 0 physical rows
(or 1 for the placeholder line).

### DiffModel

Hunk-based diff with configurable context:
```rust
pub struct DiffModel {
    hunks: Vec<Hunk>,
    context_lines: usize,
    mode: DiffMode,
}

pub enum DiffMode { Unified, SideBySide }

pub struct Hunk {
    old_start: usize, old_count: usize,
    new_start: usize, new_count: usize,
    lines: Vec<DiffLine>,
}

pub enum DiffLine {
    Context(String),
    Added(String),
    Removed(String),
}
```

Operations:
- Navigate: next_hunk(), prev_hunk()
- Accept/reject: accept_hunk(idx), reject_hunk(idx), accept_all(), reject_all()
- Toggle: unified ↔ side-by-side
- Context: set_context(n)
- Position sync: diff position → buffer position (and back)

### Change Notifications

```rust
pub struct ChangeEvent {
    range: TextRange,
    new_text: String,
    version: u64,
}

pub trait ChangeListener: Send {
    fn on_change(&mut self, event: &ChangeEvent);
}
```

Editor holds `Vec<Box<dyn ChangeListener>>`. LSP client subscribes.

### Marks

Named positions that survive edits (shift when text is inserted/deleted before them):
```rust
pub struct Mark {
    id: MarkId,
    line: usize,
    col: usize,
    gravity: Gravity,  // Left (stays before insert) or Right (moves after)
}
```

Used for: bookmarks, LSP locations, last-edit position, visual anchor.

## EditorView (veld-widgets)

The rendering widget. Draws:

```
┌─gutter─┬─────────────────────────────────────────┐
│  1  ●  │ fn main() {                             │ ← line numbers + breakpoint
│  2     │     let x = 42;                         │
│  3  ⚠  │     println!("{}", x);                  │ ← diagnostic marker
│  4     │ }                                       │
│  ~     │                                         │ ← beyond EOF
├────────┼─────────────────────────────────────────┤
│        │ ┊   ┊   ← indent guides                │
│        │         ← ruler at col 80               │
│        │ ███     ← search highlight              │
│        │ ~~~     ← diagnostic underline          │
└────────┴─────────────────────────────────────────┘
```

### Gutter Columns (configurable, ordered)

| Column | Width | Content |
|--------|-------|---------|
| Line numbers | 4-6 | Absolute or relative |
| Fold indicators | 1 | ▶/▼ for foldable regions |
| Breakpoints | 1 | ● for breakpoints |
| Diagnostics | 1 | ✗/⚠/ℹ for errors/warnings/info |
| Git diff | 1 | ┃ colored (green=added, yellow=modified, red=deleted) |
| Blame | 8+ | Author + date (optional, toggle) |

### Rendering Features

- **Invisible chars**: space→·, tab→→, newline→¶ (toggle)
- **Indent guides**: vertical ┊ at each indent level
- **Ruler**: vertical line at configured column(s)
- **Current line highlight**: subtle background on cursor line
- **Search highlight**: all matches highlighted, current match distinct
- **Bracket matching**: highlight matching bracket pair
- **Rainbow brackets**: depth-based coloring of ()[]{}
- **Diagnostic underlines**: squiggly under error ranges
- **Debug line**: distinct background on current execution line
- **Scroll indicators**: markers in scrollbar for search/diagnostic positions

All of these are driven by the Decoration model — no special-case rendering code.

### Split/VSplit

SplitContainer (GroupChrome) manages split panes:
- Horizontal split: panes stacked vertically
- Vertical split: panes side by side
- Resizable divider (drag or command)
- Navigate between splits (Ctrl+W h/j/k/l in vim, or configurable)
- Each pane is an EditorView with its own Viewport into a SharedBuffer

### Diff View

DiffView is an EditorView variant (or mode) that renders diff output:
- **Unified**: single pane, +/- lines colored, collapsed unchanged
- **Side-by-side**: SplitContainer with synced scroll, left=old, right=new
- **Collapsed regions**: FoldRegion with "... N unchanged lines ..." placeholder
- **Hunk navigation**: ]c/[c (vim) or Ctrl+↓/↑ (standard)
- **Hunk operations**: accept (apply change), reject (revert)
- **Position sync**: cursor position maps between diff view and normal view
- **Toggle**: command to switch unified ↔ side-by-side, diff ↔ normal

## Programmatic API (MCP)

All editor state is accessible programmatically:

```rust
pub trait EditorApi {
    fn get_text(&self, range: TextRange) -> String;
    fn set_text(&mut self, range: TextRange, text: &str);
    fn get_cursor(&self) -> (usize, usize);
    fn set_cursor(&mut self, line: usize, col: usize);
    fn get_selection(&self) -> Option<TextRange>;
    fn set_selection(&mut self, range: TextRange);
    fn get_visible_range(&self) -> TextRange;
    fn get_document_version(&self) -> u64;
    fn get_word_at(&self, line: usize, col: usize) -> Option<String>;
    fn add_decoration(&mut self, dec: Decoration) -> DecorationId;
    fn remove_decoration(&mut self, id: DecorationId);
    fn set_breakpoint(&mut self, line: usize);
    fn clear_breakpoint(&mut self, line: usize);
    fn fold(&mut self, start: usize, end: usize);
    fn unfold(&mut self, line: usize);
    fn get_diagnostics(&self) -> Vec<&Decoration>;
}
```

## Implementation Status

| # | Feature | Status |
|---|---------|--------|
| 1 | TextBuffer | ✅ |
| 2 | Cursor, Selection, Motion | ✅ |
| 3 | UndoLog | ✅ |
| 4 | Editor + EditorOps | ✅ |
| 5 | Document trait | ✅ |
| 6 | VimKeymap | ✅ |
| 7 | StandardKeymap | ✅ |
| 8 | ReadOnlyKeymap | ✅ |
| 9 | CommandRegistry + KeymapConfig | ✅ |
| 10 | Highlighter trait | ✅ (trait only) |
| 11 | WrapLayout | ❌ |
| 12 | Change notifications | ❌ |
| 13 | Range edit API | ❌ |
| 14 | Document version | ❌ |
| 15 | Word at cursor | ❌ |
| 16 | Marks | ❌ |
| 17 | Fold model | ❌ |
| 18 | Decoration model | ❌ |
| 19 | SharedBuffer | ❌ |
| 20 | Viewport | ❌ |
| 21 | DiffModel | ❌ |
| 22 | EditorView | ❌ |
| 23 | Gutter | ❌ |
| 24 | Split/VSplit | ❌ |
| 25 | Diff rendering | ❌ |
| 26 | EditorApi (MCP) | ❌ |
