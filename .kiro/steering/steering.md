# Veld Project Steering

## Architecture Rules (NON-NEGOTIABLE)

### 1. No Struct-to-Struct Dependencies
- Components interact ONLY through traits
- `struct A` may depend on `trait B`, never on `struct B` directly
- Value types (Size, Point, Rect, Cell, Style, ViewOptions, KeyMod) are exempt
- Concrete types (Buffer) appear only in constructors; fields store `Box<dyn Trait>`
- Leaf/GroupCore store `Box<dyn ViewBuffer>`, not `Buffer`

### 2. No Public Fields on Components
- ALL structs have private fields — no exceptions, no exemptions
- Access is through accessor methods
- `pub(crate)` permitted for tightly-coupled internal modules within same crate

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
- ChildSlot exposes read-only accessors for chrome (origin, z_order, child size/title)
- ChildSlot NEVER exposes `&mut dyn View` to chrome — chrome draws, it doesn't mutate children

### 7. Mouse Coordinate Translation
- Groups translate mouse coordinates to child-relative before dispatch
- `MouseEvent` carries both relative (x, y) and absolute (abs_x, abs_y)
- Each group level subtracts child's origin from relative coords

### 8. Event Communication via Stored ParentHandle
- `handle_event(&mut self, event: &Event)` — no queue parameter
- Child emits events through stored `Arc<dyn ParentHandle>`
- ParentHandle is injected via `attach()` when child joins a group
- Directed event payloads use `downcast_ref()` — ALWAYS handle `None` (never unwrap)
- Pattern: `if let Some(data) = payload.downcast_ref::<T>() { ... }`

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
- Theme resolves both: StyleId→Style, GlyphId→Glyph
- User can switch palette or glyph set independently
- StyleId: Veld reserves 0–15; app extends from 16+
- GlyphId: Veld reserves 0–31; app extends from 32+

### 15. Wide-Char Validation (Milestone 1 Gate)
- Wide char at right edge of buffer → replaced with space
- Wide char straddling blit boundary (primary visible, continuation clipped) → both become space
- Overlapping blit overwrites only continuation cell → primary also cleared (no orphan)
- Overlapping blit overwrites only primary cell → continuation also cleared (no ghost)
- Wide char at col 0 of child blitted at odd parent offset → no trace left
- All edge cases must have dedicated tests; demo-buffers must visually confirm no artifacts

## Missing Framework Features (from TXV audit)

These must be added before Phase 3 (widget port):

| Feature | Where | Notes |
|---------|-------|-------|
| `Paste(String)` event variant | event.rs | Bracketed paste support |
| `BackTab` key code | event.rs | Shift+Tab for reverse focus |
| `Completer` trait (async) | veld-core | `Send+Sync`, sync + async paths, see architecture.md |
| `title()` / `subtitle()` on View | view.rs | Tab labels; chrome reads these |
| `can_close() -> CloseResult` | view.rs | Lifecycle hook for unsaved-changes guard |
| `Waker` on Backend | backend.rs | Pipe-fd wake for background threads → event loop |
| Modal dispatch (modal flag) | group dispatch | TXV nested loop replaced by modal flag in dispatch |
| Extended GlyphIds (0–31) | style.rs, theme_presets.rs | Spinner, diagnostics, git, dropdown corners, tab separator |
| `Glyph::Seq` variant | style.rs | Animated glyph sequences (spinner) |

### Rejected: `as_any_mut()` on View

TXV uses downcasting for app→widget communication. Veld uses **Directed events**
instead (see architecture.md). This keeps the tree generic and avoids panic risk.
Fallback (Option B: ViewQuery trait) documented but should not be needed.

## Code Standards

- One non-private type per file (like Java: one pub struct/trait per module file)
  - RATIONALE: Rust's privacy is module-scoped, not struct-scoped. Any code in the
    same file can access private fields of any struct defined in that file. Splitting
    types into separate files makes the compiler enforce encapsulation — no type can
    reach into another's internals. We do not trust agents to maintain this discipline
    manually when the language allows violations silently.

## GRITS: Feature Implementation Cycle

Every feature/fix follows this cycle:

1. **G**reen — start from passing build + all tests green
2. **R**egression — confirm existing tests still pass (cargo test --workspace)
3. **I**mplementation with tests — code AND tests written together
4. **T**ests **S**ucceed — ALL tests (old + new) pass before commit

No code goes to master unless all regression, unit, and integration tests pass.
The pre-commit hook enforces this. Never use `--no-verify`.

## MR.GRITS: Merge-from-Master Cycle

For feature branches that diverge from master (e.g., veld-migration):

1. **M**erge — pull latest master into feature branch
2. **R**esolve — fix all merge conflicts
3. **G**reen — build passes, clippy clean
4. **R**egression — all existing tests pass
5. **I**mplementation with tests — continue feature work
6. **T**ests **S**ucceed — all tests (old + new) pass before commit

Frequency: at least once per milestone, or weekly during active development.
Goal: never accumulate a massive divergence that makes merging painful.

## File and Function Limits

- Max 240 code lines per file
- Max 40 lines per function (clippy enforced)
- Max 120 chars line width
- All errors handled explicitly — no unwrap/expect in non-test code
- All tests must pass, none ignored

## Integration Testing Standards

### Principle: Test Behavior, Not Pixels

Integration tests exercise complete scenarios through the view tree. They NEVER
depend on time, terminal size, ambient content, or string-searching rendered output.

### Test Infrastructure (veld-test-util)

- `snapshot(buf, x, y, w, h) -> Vec<String>` — extract cell grid as text lines
- `snapshot_full(buf) -> Vec<String>` — full buffer as text
- `assert_row(buf, row, expected)` — assert exact row content
- `inject_key(tree, key)` — send key event through dispatch
- `inject_mouse(tree, x, y, action)` — send mouse event
- `render_and_snapshot(tree) -> Vec<String>` — render + extract

### Test Structure (Mandatory for All Integration Tests)

1. **Construct** — build a complete view tree (not a fragment)
2. **Act** — inject events (key sequences, mouse clicks, resize)
3. **Render** — call render() on root
4. **Assert** — snapshot specific regions, assert exact cell content

### Anti-Patterns (FORBIDDEN)

| Anti-pattern | Why it fails | Correct approach |
|---|---|---|
| String-search rendered output | Matches unrelated content | Assert at exact coordinates |
| Depend on current time | Fails at certain hours | Mock time or don't display it |
| Assert only first line | Misses bugs on other lines | Assert all affected rows |
| Hardcode terminal size | Breaks on different machines | Tests specify their own buffer size |
| Check absence by searching | False negative if text appears elsewhere | Assert exact cell content at position |
| Single-line test buffer | Misses multi-line interactions | Use realistic buffer sizes (≥5 lines) |

### Scenario Test Pattern

```rust
#[test]
fn command_palette_opens_on_colon() {
    let mut app = test_app(80, 24);  // fixed size, deterministic
    inject_key(&mut app, ':');
    app.render();
    let snap = snapshot_region(&app, 0, 23, 80, 1); // status bar row
    assert_eq!(snap[0], ":");  // cursor in command input
}
```

### Coverage Requirements for New Features

- Every new feature MUST have at least one integration test exercising the full
  tree path (event → dispatch → state change → render → visible output)
- Unit tests cover algorithm correctness (layout math, wide-char logic)
- Integration tests cover behavior correctness (user does X, sees Y)
