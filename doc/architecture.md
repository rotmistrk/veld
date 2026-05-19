# Veld — Architecture Design

A Turbo Vision-inspired TUI framework in Rust. Retained-mode view tree with
generic composition, three-phase event dispatch, dirty tracking, and diff-flush
rendering.

## Design Principles

1. **High cohesion, low coupling** — components know nothing about each other.
   Groups know their children only through the `View` trait.
2. **Composition over inheritance** — no trait inheritance hierarchies.
   Behavior is composed via generics (`Leaf<C>`, `GroupCore<C>`).
3. **DRY** — the fixed parts (buffer management, dispatch, dirty tracking,
   compositing) are written once in generic impls. Only the varying parts
   (chrome drawing, layout, content rendering) are per-widget.
4. **Minimum knowledge** — each component knows the absolute minimum.
   A child knows its size but not its position. A group knows children
   through `View` trait only.
5. **No struct-to-struct dependencies** — only trait-to-trait or struct-to-trait.
   All struct fields are private; access through methods only.

---

## Identity

Every view has a unique identity:

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ViewId(u64);
```

Generated atomically. Used for child lookup, targeted events, removal.

---

## Geometry (Value Types)

```rust
struct Size { w: u16, h: u16 }       // accessors: w(), h()
struct Point { x: u16, y: u16 }      // accessors: x(), y()
struct Rect { x: u16, y: u16, w: u16, h: u16 }  // accessors: x(), y(), w(), h()
```

All fields private, accessed via methods. Constructed via `Size::new(w, h)`,
`Point::new(x, y)`, `Rect::new(x, y, w, h)`.

A child only knows its `Size`. Position is associated data owned by the parent
group in `ChildSlot`.

---

## View Trait

```rust
pub trait View: Send {
    fn id(&self) -> ViewId;
    fn draw(&mut self);
    fn render(&mut self);
    fn contents(&self) -> &dyn Compositable;
    fn dirty(&self) -> bool;
    fn size(&self) -> Size;
    fn size_hint(&self) -> SizeHint;
    fn resize(&mut self, size: Size);
    fn handle_event(&mut self, event: &Event) -> HandleResult;
    fn options(&self) -> ViewOptions;
    fn select(&mut self);
    fn unselect(&mut self);
    fn attach(&mut self, parent: Arc<dyn ParentHandle>);
    fn detach(&mut self);
}
```

Key decisions:
- No `bounds()` — child doesn't know its position.
- `contents()` returns `&dyn Compositable` — parent reads for compositing.
- `handle_event` has NO queue parameter — child emits via stored `ParentHandle`.
- `attach`/`detach` — lifecycle for parent handle injection.

---

## render() vs draw()

| | Leaf | Group |
|---|---|---|
| `draw()` | Fill own buffer with content | Draw own chrome (borders, tab bar) |
| `render()` | Calls `draw()` if dirty | Calls `draw()` if self_dirty, renders dirty children, composites |

**NEVER call draw() on anything that is not dirty.**

---

## Dirty Propagation

Two flags per view:
- `self_dirty` — own content needs redraw
- `tree_dirty` — some descendant needs redraw (AtomicBool, propagated up)

```
Child marks dirty
  → self.dirty = true
  → parent.mark_dirty()  (via stored ParentHandle)
    → parent.tree_dirty = true
    → grandparent.mark_dirty()
      → ... stops at first already-dirty ancestor
```

`render()` skips entirely if neither flag is set. Siblings are never re-rendered.

---

## ParentHandle (Event Communication)

```rust
pub trait ParentHandle: Send + Sync {
    fn put_event(&self, event: Event);
    fn mark_dirty(&self);
}
```

- Injected via `attach()` when child joins a group
- Child stores `Arc<dyn ParentHandle>`
- No queue parameter on `handle_event` — child uses stored handle
- Child can emit events from anywhere (handle, draw, tick)

---

## Style & Theme

### Theme (Trait)

```rust
pub trait Theme: Send + Sync {
    fn resolve_style(&self, id: StyleId) -> ResolvedStyle;
    fn resolve_glyph(&self, id: GlyphId) -> Glyph;
}
```

Theme is a **trait**, not a struct. Buffer and views depend only on `dyn Theme`.
`BasicTheme` is the concrete implementation (Palette + GlyphSet).

### StyleId (Opaque Index)

```rust
pub struct StyleId(u16);
```

- Views reference styles by `StyleId` — never by literal colors
- Veld reserves IDs 0–15 for framework chrome
- Application allocates IDs 16+
- Cells carry StyleId; resolution deferred to backend flush

### Well-Known StyleIds (Reserved 0–15)

| ID | Name | Usage |
|----|------|-------|
| 0 | DEFAULT | Normal text, background |
| 1 | BORDER | Default border color |
| 2 | BORDER_FOCUSED | Focused view border color |
| 3 | SELECTION | Selected/highlighted |
| 4 | SCROLLBAR | Scrollbar track |
| 5 | SCROLLBAR_THUMB | Scrollbar thumb |
| 6–15 | (reserved) | Future framework use |

### GlyphId (Opaque Index) + Glyph Enum

```rust
pub struct GlyphId(u16);

pub enum Glyph {
    Char(char),
    Pair(char, char),
    Line(LineChars),
    Segment(char, char, char),
    Seq(Vec<char>),           // animated sequences (spinner)
}
```

- Components reference decoration roles by `GlyphId`
- Veld reserves IDs 0–31; app extends from 32+
- GlyphSet resolves GlyphId → Glyph

### Well-Known GlyphIds (Reserved 0–31)

| ID | Name | Usage |
|----|------|-------|
| 0 | BORDER_WINDOW | Window border |
| 1 | BORDER_DIALOG | Dialog border (rounded) |
| 2 | BORDER_SPLIT | Split pane border |
| 3 | BORDER_FOCUSED | Focused border (double) |
| 4 | SCROLLBAR_TRACK | Scrollbar track |
| 5 | SCROLLBAR_THUMB | Scrollbar thumb |
| 6 | CHECKBOX_OFF | Unchecked checkbox |
| 7 | CHECKBOX_ON | Checked checkbox |
| 8 | TAB_ACTIVE | Active tab caps |
| 9 | TAB_INACTIVE | Inactive tab caps |
| 10 | TREE_BRANCH | Tree branch connector |
| 11 | TREE_LAST | Tree last-child connector |
| 12 | TREE_VERT | Tree vertical line |
| 13 | ARROW_RIGHT | Right arrow |
| 14 | PROGRESS | Progress bar segments |
| 15 | ELLIPSIS | Truncation indicator |
| 16 | DIVIDER_VERT | Vertical divider |
| 17 | DIVIDER_HORIZ | Horizontal divider |
| 18 | TAB_SEPARATOR | Tab separator |
| 19 | GUTTER_SEPARATOR | Editor gutter separator |
| 20 | WRAP_INDICATOR | Line wrap indicator |
| 21 | DROPDOWN_ARROW | Dropdown arrow |
| 22 | SPINNER | Animated spinner |
| 23 | DIAG_ERROR | Diagnostic error |
| 24 | DIAG_WARNING | Diagnostic warning |
| 25 | DIAG_INFO | Diagnostic info |
| 26 | DIAG_HINT | Diagnostic hint |
| 27 | GIT_ADDED | Git added marker |
| 28 | GIT_MODIFIED | Git modified marker |
| 29 | GIT_DELETED | Git deleted marker |
| 30 | CORNER_TL | Top-left corner |
| 31 | CORNER_BR | Bottom-right corner |

### Presets

```rust
pub enum GlyphPreset { Ascii, Unicode, Nerd }
pub enum ColorMode { Dark, Light }
```

- `GlyphPreset::build_glyph_set()` → fills all reserved GlyphIds
- `ColorMode::build_palette()` → fills all reserved StyleIds
- `BasicTheme::default()` = Unicode + Dark

### Token Map (LSP Bridge)

```rust
pub enum TokenClass { Keyword, Type, Function, Variable, ... }
pub struct TokenMap { entries: [Option<StyleId>; 16] }
```

App registers LSP token styles into the palette, gets StyleIds back,
populates the TokenMap. Views look up `TokenClass → StyleId` at draw time.

---

## Drawable Trait & Buffer

### Drawable (Drawing API)

```rust
pub trait Drawable: Send {
    fn set_style(&mut self, id: StyleId);
    fn print(&mut self, pos: Point, text: &str);
    fn put_char(&mut self, pos: Point, ch: char);
    fn put_glyph(&mut self, pos: Point, glyph_id: GlyphId);
    fn fill_rect(&mut self, x: i16, y: i16, w: u16, h: u16, ch: char);
    fn hline(&mut self, y: i16, x_start: i16, x_end: i16, glyph_id: GlyphId);
    fn vline(&mut self, x: i16, y_start: i16, y_end: i16, glyph_id: GlyphId);
    fn add_graphic(&mut self, x: u16, y: u16, w: u16, h: u16, fit: Fit, graphic: Graphic);
}
```

Drawable handles all clipping and wide-char logic:
- Negative or out-of-bounds coordinates → clipped silently
- Wide (2-cell) char at right edge → replaced with space
- Wide char half-overwritten → both cells become space
- Caller never computes visibility — Drawable does it

### Cell (Semantic, Not Resolved)

```rust
pub struct Cell {
    ch: char,          // accessors: ch()
    style: StyleId,    // accessors: style()
    width: u8,         // accessors: width()
}
```

All fields private. Cells carry **semantic style references**, not concrete colors.
Resolution deferred to backend flush time via Theme.

### Buffer (Implements Drawable + Compositable)

Buffer is the concrete cell grid. All fields private.

Responsibilities:
- Stores cell grid with semantic StyleIds
- Manages wide-char bookkeeping (primary + continuation)
- Resolves GlyphId → LineChars for line drawing (via Theme)
- Provides `cells()` / `width()` / `height()` for compositing reads
- Does NOT resolve StyleId → colors (that's the backend's job)

### Compositable (Read Access for Compositing)

```rust
pub trait Compositable: Send {
    fn cells(&self) -> &[Cell];
    fn width(&self) -> u16;
    fn height(&self) -> u16;
    fn graphics(&self) -> &[Box<dyn GraphicLayer>];
    fn visible(&self) -> &Region;
}
```

### GraphicLayer (Trait — Read-Only for Backends)

```rust
pub trait GraphicLayer: Send {
    fn rect(&self) -> Rect;
    fn clip(&self) -> Rect;
    fn graphic(&self) -> &Graphic;
    fn z_order(&self) -> i16;
    fn opacity(&self) -> u8;
    fn fit(&self) -> Fit;
}
```

Apps add graphics via `Drawable::add_graphic(x, y, w, h, fit, graphic)`.
The framework constructs the concrete `GraphicLayerData` internally.
Backends read graphics through the `GraphicLayer` trait — never the concrete type.

### Graphic Types

```rust
pub enum Graphic {
    Rgba { width: u32, height: u32, data: Arc<Vec<u8>> },
    Svg(Arc<String>),
    Sixel(Arc<Vec<u8>>),
    Cached(u64),
    File(PathBuf),
}

pub enum Fit { Fill, Contain, Cover, None }
```

### Region (Visible Area)

Not a single rect — a set of rects after occlusion subtraction:

```rust
pub struct Region { rects: Vec<Rect> }
```

---

## Layout (First-Class Geometry)

Layout is a primary citizen — not a method on chrome, but an independent
object owned by the group.

### Layout Trait

```rust
pub trait Layout: Send {
    fn compute(&mut self, size: Size, hints: &[SizeHint]) -> LayoutResult;
    fn separator_at(&self, index: usize) -> Option<i16>;
    fn move_separator(&mut self, index: usize, pos: i16);
}
```

### LayoutResult

```rust
pub struct LayoutResult { /* private fields */ }
// Accessors: slots() -> &[SlotGeometry], lines() -> &[LineSegment]

pub struct SlotGeometry { /* private fields */ }
// Accessors: origin() -> Point, size() -> Size

pub struct LineSegment { /* private fields */ }
// Accessors: orientation(), pos(), start(), end(), glyph_id(), style_id()
```

All fields private with accessor methods.

### Size Hints

```rust
pub struct SizeHint { /* private fields */ }
// Fields: min, preferred, max, stretch, gravity
// Constructed via SizeHint::new(min, preferred, max, stretch)
```

### Layout Types

| Layout | Behavior |
|--------|----------|
| StackLayout | Horizontal or vertical stacking with separators |
| PackLayout | Pack children with gravity |

### Render Flow

```
1. Group receives resize(size)
2. Group collects size_hint() from each child
3. Group calls layout.compute(size, hints) → LayoutResult
4. Group applies SlotGeometry to each ChildSlot (origin + resize)
5. On render: Group draws line segments from LayoutResult
6. Group composites children on top
```

---

## Leaf<C: LeafContent>

```rust
pub trait LeafContent: Send {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, focused: bool);
    fn handle_event(&mut self, event: &Event) -> HandleResult;
    fn size_hint(&self) -> SizeHint { SizeHint::default() }
    fn options(&self) -> ViewOptions { ViewOptions::default() }
}

pub struct Leaf<C: LeafContent> { /* all private fields */ }
```

`Leaf<C>` implements `View` once for all `C`. Apps implement `LeafContent`
and wrap in `Leaf::new(content, theme)`.

---

## GroupCore<C: GroupChrome>

```rust
pub trait GroupChrome: Send {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, slots: &[ChildSlot], focused_idx: usize);
    fn handle_event(&mut self, event: &Event) -> HandleResult { HandleResult::Ignored }
}

pub struct GroupCore<C: GroupChrome> { /* all private fields */ }
```

GroupCore owns: chrome (C), layout (Box<dyn Layout>), children, buffer.
Implements `View` once for all `C`.

### ChildSlot (Associated Data)

```rust
pub struct ChildSlot { /* all private fields */ }
// Read-only accessors for chrome: origin(), z_order(), child_size(), child_options()
```

Position is the GROUP's business. Layout sets origins. Child never knows.

---

## Three-Phase Event Dispatch

Built into `GroupCore`:
1. **Preprocess**: children with `options().preprocess` see event first
2. **Focused/modal**: modal child (if any) or focused child handles
3. **Postprocess**: children with `options().postprocess` see event last

---

## Focus Strategy

Focus navigation is configurable per group via `Box<dyn FocusStrategy>`.

| Strategy | Navigation | Use case |
|----------|-----------|----------|
| `LinearFocus` | Tab/Shift+Tab cycles | Default for most groups |
| `SpatialFocus` | Arrow keys to nearest neighbor | Dialogs, toolbars |
| `ContainerFocus` | Tab enters/exits group | Panels, split panes |

```rust
pub trait FocusStrategy: Send {
    fn navigate(&self, key: &KeyEvent, current: usize, slots: &[ChildSlot]) -> Option<usize>;
    fn consumes_key(&self, key: &KeyEvent) -> bool;
}
```

---

## Mouse Coordinate Translation

Groups translate mouse coordinates before dispatching to children:
- `x`, `y` — relative to receiving view (translated at each group level)
- `abs_x`, `abs_y` — absolute screen coords (never modified)
- Hit-testing respects z-order (topmost child gets event)

---

## Completer Trait (Visitor Pattern)

Completions use the visitor pattern — apps never construct framework types.

```rust
pub trait CompletionVisitor {
    fn visit(&mut self, text: &str, display: &str, detail: Option<&str>, replace_start: usize, replace_end: usize);
}

pub type AsyncReply = Box<dyn FnOnce(&mut dyn CompletionVisitor) + Send>;

pub trait Completer: Send + Sync {
    fn complete(&self, input: &str, cursor: usize, visitor: &mut dyn CompletionVisitor);
    fn complete_async(&self, _input: &str, _cursor: usize, _reply: AsyncReply) {}
    fn is_async(&self) -> bool { false }
}
```

The framework provides `CompletionCollector` (implements `CompletionVisitor`)
which builds `Vec<Completion>` internally. Apps implement `Completer` and call
`visitor.visit(...)` for each candidate — never constructing `Completion` directly.

---

## Waker (Background Thread → Event Loop)

```rust
pub trait Waker: Send + Sync {
    fn wake(&self);
}
```

Backend creates a pipe. Read-end is polled alongside terminal input.
Write-end is wrapped in a concrete `PipeWaker` (in `veld-platform`) and
handed out via `backend.waker()`.

Background threads call `waker.wake()` after posting results to shared state.
This interrupts `poll_event()` immediately — no tick latency.

---

## Backend Trait

```rust
pub trait Backend: Send {
    fn enter(&mut self);
    fn leave(&mut self);
    fn display_info(&self) -> DisplayInfo;
    fn flush(&mut self, output: &dyn Compositable, theme: &dyn Theme);
    fn poll_event(&mut self, timeout: Duration) -> Option<Event>;
    fn invalidate(&mut self);
    fn supports_graphics(&self) -> bool;
    fn color_mode(&self) -> Option<ColorMode>;
    fn clipboard(&self) -> Option<&dyn Clipboard>;
    fn waker(&self) -> Option<Arc<dyn Waker>>;
}
```

Backend consumes `Compositable` + `Theme`:
- Resolves `StyleId → ResolvedStyle` via Theme at flush time
- Diff-flushes cells (compares semantic `(ch, StyleId, width)` tuples)
- On theme change: `invalidate()` forces full re-flush (no view redraw)
- Renders graphics if supported (Kitty, sixel)

---

## Directed Events (No Downcasting)

```rust
Event::Directed {
    target: ViewId,
    payload: Box<dyn Any + Send>,
}
```

GroupCore routes by scanning children for matching `ViewId`.
Target view uses `payload.downcast_ref::<T>()` — always handles `None`.

Why NOT `as_any_mut()`:
- Requires caller to know concrete type → tight coupling
- Panics if downcast fails
- Breaks "components interact only through traits" rule

---

## Crate Structure

| Crate | Purpose |
|-------|---------|
| `veld-core` | Traits, generics, Buffer, Cell, geometry, events. Zero I/O. |
| `veld-edit` | Text editing primitives (rope, selections, undo). |
| `veld-platform` | Platform-specific code (pipe waker, poll). Only crate with unsafe. |
| `veld-render` | Terminal backend (crossterm). Diff flush. |
| `veld-term` | Terminal detection and capabilities. |
| `veld-vfs` | Virtual filesystem trait + visitor pattern. |
| `veld-widgets` | Concrete widgets as LeafContent/GroupChrome impls. |
| `veld-lsp` | LSP client (spawns language servers). |
| `veld-mcp` | MCP server (exposes editor tools to AI agents). |
| `veld-test-util` | Test infrastructure (snapshot, inject, assert). |

---

## No Macros

The generic impls (`impl View for Leaf<C>`, `impl View for GroupCore<C>`)
eliminate all delegation macros. Zero boilerplate for widget authors —
implement `LeafContent` or `GroupChrome` and you're done.
