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
   No public fields on components (value types exempt).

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
struct Size { pub w: u16, pub h: u16 }
struct Point { pub x: u16, pub y: u16 }
struct Rect { pub origin: Point, pub size: Size }
```

A child only knows its `Size`. Position (`Point`) is associated data owned
by the parent group in `ChildSlot`.

---

## View Trait

```rust
pub trait View: Send {
    fn id(&self) -> ViewId;
    fn draw(&mut self);                    // self-only: fill own buffer
    fn render(&mut self);                  // orchestrate: draw + children
    fn contents(&self) -> &dyn Compositable; // immutable rendered output
    fn dirty(&self) -> bool;
    fn size(&self) -> Size;
    fn size_hint(&self) -> SizeHint;       // layout constraints for parent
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

## Style & Palette

### Theme (Palette + GlyphSet)

```rust
pub struct Theme {
    pub palette: Palette,
    pub glyphs: GlyphSet,
}
```

Theme combines color/attribute styling with glyph selection. User can switch
either independently (change colors without changing border style, or vice versa).
Components never reference concrete colors or concrete box-drawing characters —
they reference semantic IDs that the theme resolves.

### StyleId (Opaque Index)

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StyleId(pub u16);
```

- Views reference styles by `StyleId` — never by literal colors
- Veld reserves IDs 0–15 for framework chrome
- Application allocates IDs 16+ for its own semantics
- If the app needs a literal color, it adds it to the palette as an entry

### Well-Known StyleIds (Reserved)

| ID | Name | Usage |
|----|------|-------|
| 0 | DEFAULT | Normal text, background |
| 1 | BORDER | Default border color |
| 2 | BORDER_FOCUSED | Focused view border color |
| 3 | SELECTION | Selected/highlighted |
| 4 | SCROLLBAR | Scrollbar track |
| 5 | SCROLLBAR_THUMB | Scrollbar thumb |
| 6–15 | (reserved) | Future framework use |

### Resolved Style

```rust
pub struct Style {
    pub fg: Color,
    pub bg: Color,
    pub attrs: Attrs,
}
```

### Palette

```rust
pub struct Palette {
    styles: Vec<Style>,  // indexed by StyleId.0
}

impl Palette {
    pub fn resolve(&self, id: StyleId) -> Style;
    pub fn register(&mut self, style: Style) -> StyleId;
}
```

### GlyphId (Opaque Index)

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GlyphId(pub u16);
```

- Components reference border/decoration roles by `GlyphId`
- Veld reserves IDs 0–15 for framework roles
- Application allocates IDs 16+ for custom decoration roles
- Components never choose concrete box-drawing characters

### Well-Known GlyphIds (Reserved)

| ID | Name | Usage |
|----|------|-------|
| 0 | BORDER_WINDOW | Window/panel borders |
| 1 | BORDER_DIALOG | Dialog/popup borders |
| 2 | BORDER_SPLIT | Split pane dividers |
| 3 | BORDER_FOCUSED | Focused view border (may differ from unfocused) |
| 4 | SCROLLBAR | Scrollbar track + thumb chars |
| 5–15 | (reserved) | Future framework use |

### GlyphSet

```rust
pub struct GlyphSet {
    entries: Vec<LineChars>,  // indexed by GlyphId.0
}

pub struct LineChars {
    pub h: char,       // horizontal ─
    pub v: char,       // vertical │
    pub tl: char,      // top-left corner ┌
    pub tr: char,      // top-right corner ┐
    pub bl: char,      // bottom-left corner └
    pub br: char,      // bottom-right corner ┘
    pub t_down: char,  // T-down ┬
    pub t_up: char,    // T-up ┴
    pub t_right: char, // T-right ├
    pub t_left: char,  // T-left ┤
    pub cross: char,   // cross ┼
}
```

Theme resolves GlyphId to LineChars. Buffer uses LineChars for smart connector
resolution at intersections.

---

## Drawable Trait & Buffer

### Drawable (Drawing API)

```rust
pub trait Drawable: Send {
    fn set_style(&mut self, id: StyleId);
    fn print(&mut self, pos: Point, text: &str);
    fn put_char(&mut self, pos: Point, ch: char);
    fn fill(&mut self, rect: Rect, ch: char);
    fn draw_glyph(&mut self, pos: Point, glyph: Glyph);
}
```

Drawable handles all clipping and wide-char logic:
- Negative or out-of-bounds coordinates → clipped silently
- Wide (2-cell) char at right edge → replaced with space
- Wide char half-overwritten (by adjacent content or boundary) → both cells become space
- Caller never computes visibility — Drawable does it

### Buffer (Implements Drawable)

Buffer is the concrete cell grid. Private fields, accessed only through Drawable trait
or `pub(crate)` accessors for compositing.

```rust
pub struct Buffer {
    // all private
    cells: Vec<Cell>,
    width: u16,
    height: u16,
    current_style: StyleId,
    palette: Arc<Palette>,
}
```

Buffer responsibilities:
- Stores cell grid
- Resolves StyleId → Style via palette on `set_style`
- Manages wide-char bookkeeping (primary cell + continuation marker)
- Invalidates orphaned wide-char halves (replaces with space)
- Provides `cells()` / `width()` / `height()` for compositing reads

### Compositable (Read Access for Compositing)

```rust
pub trait Compositable: Send {
    fn cells(&self) -> &[Cell];
    fn width(&self) -> u16;
    fn height(&self) -> u16;
    fn graphics(&self) -> &[GraphicLayer];
    fn visible(&self) -> &Region;
}
```

- **cells**: text layer (cell grid) — read by parent for compositing
- **graphics**: non-text visuals (bitmap, SVG, sixel, cached refs)
- **visible**: set of non-overlapping rects (occlusion-aware)

Graphics bubble up through the tree as metadata. Only the backend renders them.
A terminal that doesn't support graphics ignores `graphics()`.

### Graphic Types

```rust
pub enum Graphic {
    Rgba { width: u32, height: u32, data: Arc<Vec<u8>> },
    Svg(Arc<String>),
    Sixel(Arc<Vec<u8>>),
    Cached(u64),
    File(PathBuf),
}
```

### Region (Visible Area)

Not a single rect — a set of rects after occlusion subtraction:

```rust
pub struct Region { rects: Vec<Rect> }
```

If view A (z=2) is partially occluded by view B (z=3), A's visible region
is `A \ B` — potentially multiple rects.

---

## Layout (First-Class Geometry)

Layout is a primary citizen of veld — not a method on chrome, but an independent
object owned by the group. Layouts compute child positions, declare reserved space
(for borders/separators), and report line segments to draw.

**Separation of concerns:**
- Drawable → provides drawing primitives (lines, chars, smart connectors)
- Layout → provides geometry (where children go, where lines go)
- Group → reads layout results, calls drawable to render lines, composites children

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
pub struct LayoutResult {
    pub slots: Vec<SlotGeometry>,
    pub lines: Vec<LineSegment>,
}

pub struct SlotGeometry {
    pub origin: Point,
    pub size: Size,
}

pub struct LineSegment {
    pub orientation: Orientation,  // Horizontal or Vertical
    pub pos: i16,                  // x for V, y for H
    pub start: i16,
    pub end: i16,
    pub glyph_id: GlyphId,        // semantic role (theme resolves to LineChars)
    pub style_id: StyleId,         // semantic color (theme resolves to Style)
}
```

### Size Hints (View Trait)

Every view provides size hints for layout negotiation:

```rust
pub struct SizeHint {
    pub min: Size,
    pub preferred: Size,
    pub max: Option<Size>,   // None = unbounded
    pub stretch: Stretch,    // weight for distributing extra space
}
```

Groups compute their own `size_hint` from layout + children's hints + chrome overhead.

### Layout Types

| Layout | Behavior |
|--------|----------|
| Free | Desktop-style. Children positioned freely. Only constraint: ≥1 cell visible. |
| HSplit | Horizontal bands. Separator between children. Resizable. |
| VSplit | Vertical bands. Separator between children. Resizable. |
| Stack | One child visible at a time (tabs). |

### Layout Properties (Padding/Borders)

```rust
pub struct Padding {
    pub top: u16,
    pub bottom: u16,
    pub left: u16,
    pub right: u16,
}
```

A layout with padding reserves edge cells and emits line segments for them.
The component never decides "I want double borders" — it declares its semantic
role (BORDER_WINDOW), and the theme decides the concrete glyphs.

### Render Flow

```
1. Group receives resize(size)
2. Group collects size_hint() from each child
3. Group calls layout.compute(size, hints) → LayoutResult
4. Group applies SlotGeometry to each ChildSlot (origin + resize)
5. On render: Group draws line segments from LayoutResult using Drawable
6. Group composites children on top
```

### Resizable Separators

For split layouts, the group handles mouse drag on separator positions:
- Group hit-tests against `layout.separator_at(i)`
- On drag: `layout.move_separator(i, new_pos)`
- Recompute → resize affected children

---

## Leaf<C: LeafContent>

```rust
pub trait LeafContent: Send {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, focused: bool);
    fn handle_event(&mut self, event: &Event) -> HandleResult;
    fn options(&self) -> ViewOptions { ViewOptions::focusable() }
}

pub struct Leaf<C: LeafContent> {
    // all private fields
    // implements View once for all C
}
```

---

## GroupCore<C: GroupChrome>

```rust
pub trait GroupChrome: Send {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, slots: &[ChildSlot], focused_idx: usize);
    fn handle_event(&mut self, event: &Event) -> HandleResult { HandleResult::Ignored }
}

pub struct GroupCore<C: GroupChrome> {
    // all private fields
    // owns: chrome (C), layout (Box<dyn Layout>), children, buffer
    // implements View once for all C
}
```

### ChildSlot (Associated Data)

```rust
pub struct ChildSlot {
    origin: Point,       // position in parent — set by layout
    z_order: i16,        // compositing order
    child: Box<dyn View>,
}
```

Position is the GROUP's business. Layout sets origins. Child never knows.

---

## Three-Phase Event Dispatch

Built into `GroupCore`:
1. **Preprocess**: children with `options().preprocess` see event first
2. **Focused/modal**: modal child (if any) or focused child handles
3. **Postprocess**: children with `options().postprocess` see event last

---

## Mouse Coordinate Translation

Groups translate mouse coordinates before dispatching to children:
- `x`, `y` — relative to receiving view (translated at each group level)
- `abs_x`, `abs_y` — absolute screen coords (never modified)
- Hit-testing respects z-order (topmost child gets event)

---

## Backend Trait

```rust
pub trait Backend: Send {
    fn enter(&mut self);
    fn leave(&mut self);
    fn size(&self) -> (u16, u16);
    fn flush(&mut self, output: &dyn Compositable);
    fn poll_event(&mut self, timeout: Duration) -> Option<Event>;
    fn invalidate(&mut self);
    fn supports_graphics(&self) -> bool;
}
```

Backend consumes `Compositable`:
- Renders cells (diff flush for efficiency)
- Renders graphics if supported (Kitty, sixel, X11)
- Clips to visible region

---

## Crate Structure

| Crate | Purpose |
|-------|---------|
| `veld-core` | Traits, generics, Buffer, Cell, geometry, events. Zero I/O. |
| `veld-render` | Terminal backend (crossterm). TermBuf, VTE, diff flush. |
| `veld-widgets` | Concrete widgets as `LeafContent` / `GroupChrome` impls. |

---

## Type Aliases

```rust
pub type TabGroup = GroupCore<TabChrome>;
pub type SplitPane = GroupCore<SplitChrome>;
pub type Program = GroupCore<ProgramChrome>;
```

---

## No Macros

The generic impls (`impl View for Leaf<C>`, `impl View for GroupCore<C>`)
eliminate all delegation macros. Zero boilerplate for widget authors —
implement `LeafContent` or `GroupChrome` and you're done.
