# SOP: Visibility & Public API Rules

## Visibility Defaults

| Item | Visibility | Rationale |
|------|-----------|-----------|
| Value types (Cell, Style, StyleId, Size, Point, Rect, Region, Attrs, Color, ViewOptions) | `pub` | Freely shared, no invariants to protect |
| Trait definitions (View, Drawable, LeafContent, GroupChrome, ParentHandle, Backend) | `pub` | Library API surface |
| Trait method signatures | `pub` (implicit) | Part of the trait contract |
| Struct fields on components (Leaf, GroupCore, Buffer, Palette) | **private** | Always. No exceptions. |
| Constructors (`new`, `with_*`) | `pub` | Entry points for app code |
| Internal cross-module helpers | `pub(crate)` | Needed within veld-core but not by consumers |
| Tightly-coupled sibling access | `pub(super)` | Rare. Document why. |

## Rules

### R1: Before making anything `pub`, answer:
1. Is this needed by the **application** (library consumer)?
   - Yes → `pub`
2. Is this needed only by other modules within the same veld crate?
   - Yes → `pub(crate)`
3. Is this needed only by a sibling submodule?
   - Yes → `pub(super)`
4. None of the above?
   - Keep private.

### R2: No `pub use *` (glob re-exports)
- All re-exports in `lib.rs` / `mod.rs` are explicit
- This makes the public API auditable at a glance

### R3: No `pub` fields on component structs
- Enforced by grep in pre-commit: `pub struct` with `pub` fields (excluding value types)
- Value types are listed explicitly in steering.md — anything not listed is a component

### R4: Accessor methods over field exposure
- If external code needs to read a value, provide a `&self` method
- If external code needs to mutate, provide a `&mut self` method with validation
- Never expose `&mut field` directly

### R5: Crate boundaries are hard walls
- `pub(crate)` in veld-core is invisible to veld-widgets and veld-render
- Cross-crate access must go through `pub` trait methods or `pub` functions
- This is enforced by the compiler — no SOP needed, but document the intent

## New Public API Checklist

Before adding any `pub` item, verify:

- [ ] It does not expose Buffer/Cell-grid internals
- [ ] It does not create a struct-to-struct dependency
- [ ] It does not leak implementation details that would break on refactor
- [ ] It has a doc comment explaining its purpose and contract
- [ ] If it's a trait method: document preconditions and guarantees
- [ ] If it returns a reference: lifetime is clear and minimal

## New Module Checklist

- [ ] One-line doc comment at top of file explaining the module's role
- [ ] Explicit exports (no glob)
- [ ] If it touches Buffer internals → lives in veld-core
- [ ] If it's a widget → lives in veld-widgets
- [ ] File stays under 240 lines (split if larger)

## Trait Implementation Checklist

- [ ] Trait methods that views override are documented with contract
- [ ] Default impls provided where sensible (reduce boilerplate)
- [ ] No trait method requires implementor to know about Buffer layout
- [ ] Doc-test shows correct usage pattern
