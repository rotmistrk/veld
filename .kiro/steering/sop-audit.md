# SOP: Architecture Audit

Run `make audit` before each milestone commit and periodically during development.

## Automated Checks (enforced by `make audit`)

1. **Line count** — no file exceeds 240 code lines (blank/comment excluded)
2. **No panic paths** — no `.unwrap()` or `.expect(` in non-test code
3. **No unsafe** — zero `unsafe` blocks in veld-core and veld-widgets
4. **Clippy clean** — `cargo clippy -- -D warnings`
5. **Format** — `cargo fmt --check`

## Manual Checklist (review after automated pass)

- [ ] No struct-to-struct dependencies (only trait-to-trait or struct-to-trait)
- [ ] No public fields on component structs (value types exempt)
- [ ] No duplicate concepts (DRY) — same data represented in one type only
- [ ] Trait cohesion — each trait has a single responsibility
- [ ] `#[must_use]` on all result enums that callers must check
- [ ] No hardcoded colors or glyphs in view code (StyleId/GlyphId only)
- [ ] Event communication only through ParentHandle (no backdoor channels)
- [ ] Position never read/set by child (only parent via ChildSlot)

## When to Run

- Before every milestone commit
- After adding a new module or trait
- After any refactor touching >3 files
- Weekly during active development
