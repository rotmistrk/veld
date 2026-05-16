# SOP: Code Quality Gates

## Pre-Commit Checks (Automated)

These run on every commit via the pre-commit hook:

1. `cargo fmt --check` — formatting
2. `cargo clippy -- -D warnings` — lint (warnings are errors)
3. `cargo test` — all tests pass
4. `grep` checks:
   - No `unsafe` in veld-core or veld-widgets
   - No `pub` fields on non-value-type structs
   - No `unwrap()` or `expect()` outside test code
   - No `pub use *` (glob re-exports)

## Manual Review Gates (For Agents)

Before submitting any change, verify:

### Structural
- [ ] No struct-to-struct dependencies introduced
- [ ] No public fields added to component structs
- [ ] Visibility is minimal (private > pub(super) > pub(crate) > pub)
- [ ] File stays under 240 lines
- [ ] Functions stay under 40 lines
- [ ] Lines stay under 120 chars

### Semantic
- [ ] draw() never touches children
- [ ] render() never called on non-dirty views
- [ ] Position is never read/set by a child
- [ ] Events emitted through ParentHandle, not return values
- [ ] StyleId used for styling (no hardcoded colors in views)

### Testing
- [ ] New functionality has tests
- [ ] Tests are not ignored
- [ ] Edge cases covered (empty buffer, zero size, wide chars at boundary)
- [ ] New features have integration test (full tree: event → dispatch → render → assert)
- [ ] Integration tests use snapshot assertions at exact coordinates
- [ ] No time-dependent, terminal-size-dependent, or string-search assertions
- [ ] Multi-line buffers used (≥5 lines) — never single-line-only tests for UI

## Value Types (Use Accessors Like Everything Else)

These structs are simple data carriers but still use private fields + accessors:

- `Size`, `Point`, `Rect`
- `Cell`
- `Style`, `StyleId`, `Attrs`, `Color`
- `ViewOptions`
- `Region`
- `Event` variants (enum fields are inherently public — that's fine)
- `KeyMod`

No struct gets `pub` fields. Period.

## Forbidden Patterns

| Pattern | Reason | Fix |
|---------|--------|-----|
| `unsafe` in core/widgets | Rule 10 | Redesign without unsafe |
| `.unwrap()` in non-test | Panics in library code | Use `?` or handle explicitly |
| `pub use module::*` | Unauditable API surface | Explicit re-exports |
| Direct field access on Buffer/Leaf/GroupCore | Encapsulation violation | Use accessor methods |
| `impl` block reaching into another struct's internals | Coupling | Go through trait |
| Hardcoded `Color::*` in view draw code | Not theme-able | Use StyleId + Palette |
| `downcast_ref().unwrap()` | Panics on type mismatch | `if let Some(x) = downcast_ref::<T>()` |
| `as_any_mut()` on View | Rejected pattern | Use Directed events (see architecture.md) |
