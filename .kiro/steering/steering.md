# Veld Project Steering

## Architecture Rules (NON-NEGOTIABLE)

### 1. No Struct-to-Struct Dependencies
- Components interact ONLY through traits
- `struct A` may depend on `trait B`, never on `struct B` directly
- Value types (Size, Point, Rect, Cell, Style, ViewOptions, KeyMod) are exempt

### 2. No Public Fields on Components
- All component structs have private fields only
- Access is through trait methods or `pub(crate)` for internal use
- Value types (Copy structs with no behavior) are exempt

### 3. Composition via Generics
- `Leaf<C: LeafContent>` — generic leaf, implements View once
- `GroupCore<C: GroupChrome>` — generic group, implements View once
- NO delegation macros. The generic impl IS the delegation.

### 4. render() vs draw() Discipline
- `draw()` = fill own buffer with content. Self-only. NEVER touches children.
- `render()` = orchestrate. Calls draw() if self_dirty, renders dirty children, composites.
- NEVER call draw() on anything that is not dirty.

### 5. Dirty Propagation
- Two flags: `self_dirty` (own content changed) and `tree_dirty` (descendant changed)
- Child marks dirty → propagates `tree_dirty` up via `ParentHandle`
- `render()` skips entirely if neither flag is set
- `draw()` only called when `self_dirty` is true

### 6. Position is Parent's Business
- A child knows its `Size` but NOT its position
- Position (origin) is computed by the Layout and stored in `ChildSlot`
- Layout sets origins; child never reads or sets its own position
- Every view provides `size_hint()` for layout negotiation

### 7. Mouse Coordinate Translation
- Groups translate mouse coordinates to child-relative before dispatch
- `MouseEvent` carries both relative (x, y) and absolute (abs_x, abs_y)
- Each group level subtracts child's origin from relative coords

### 8. Event Communication via Stored ParentHandle
- `handle_event(&mut self, event: &Event)` — no queue parameter
- Child emits events through stored `Arc<dyn ParentHandle>`
- ParentHandle is injected via `attach()` when child joins a group

### 9. Compositable as Composite Output
- `contents()` returns `&dyn Compositable`
- Compositable provides: cells (text), graphics (non-text), visible region set
- Graphics bubble up through tree as metadata; only backend renders them
- Visible region is a `Region` (set of rects), not a single rect

### 10. No Unsafe Code
- Zero `unsafe` blocks in veld-core and veld-widgets
- veld-render may use unsafe only for FFI/platform interop if unavoidable

### 11. StyleId-Based Theming
- Views reference styles by `StyleId` (opaque u16 index), never by literal colors
- Veld reserves IDs 0–15 for framework chrome
- Application allocates IDs 16+ for its own semantics
- Palette resolves StyleId → Style (fg, bg, attrs) — single point of truth
- Hardcoded colors in view draw code are forbidden

### 12. Wide Character Handling
- Buffer owns all wide-char complexity
- 2-cell char occupies primary cell + continuation cell
- If either half is overwritten or clipped (boundary, overlap), both cells become space
- Callers never compute wide-char layout — Drawable handles it

### 13. Layout is First-Class
- Layout is a separate trait/object, NOT a method on GroupChrome
- Group owns a Layout (Box<dyn Layout>)
- Layout computes geometry + declares line segments
- Group draws lines using Drawable; components never choose concrete glyphs
- Separation: Drawable=primitives, Layout=geometry, Group=orchestration

### 14. Theme = Palette + GlyphSet
- Components reference StyleId (colors) and GlyphId (border roles) — never concrete values
- Theme resolves both: StyleId→Style, GlyphId→LineChars
- User can switch palette or glyph set independently
- Veld reserves IDs 0–15; app extends from 16+

## Code Standards

- Max 240 code lines per file
- Max 40 lines per function (clippy enforced)
- Max 120 chars line width
- All errors handled explicitly — no unwrap/expect in non-test code
- All tests must pass, none ignored
