# Migration Plan: TXV → Veld (COMPLETED)

> Historical document. Migration from TXV to Veld is complete.
> Framework is frozen. Kairn migration (app layer) is next.

## Phase 1: Scaffold veld-core (3-4 days)

### Copy unchanged
- `Cell`, `Style`, `Color`, `Attrs`
- `Rect`, `Point`
- `Event`, `KeyCode`, `KeyMod`, `MouseEvent`, `MouseAction`, `MouseButton`
- `CommandId`, command constants
- `Palette`, `PaletteStyle`, `ThemeMode` + defaults
- `GlyphSet`, `BoxGlyphs`, `ChromeGlyphs`, etc. + defaults
- `Completion`
- `Message`, `MsgLevel`

### Rewrite
- `View` trait — minimal, with `render()`/`draw()` split
- `Leaf<C>` generic + `LeafContent` trait
- `Group<C>` generic + `GroupChrome` trait + three-phase dispatch
- `Buffer` — add `draw_border`, `draw_border_smart`
- `ViewOptions` — same concept, maybe rename fields
- `EventQueue` — same

### Delete
- `ViewState` — absorbed into `Leaf<C>`
- `GroupState` — absorbed into `Group<C>`
- `delegate_view_state!` — unnecessary
- `delegate_group_state!` — unnecessary
- `delegate_view!` — unnecessary
- `Surface` / `SubSurface` — merge into Buffer

## Phase 2: Port veld-render (1 day)

Copy from txv-render, change `txv_core` → `veld_core` imports:
- `CrosstermBackend`
- `TermBuf` + VTE handler + scrollback
- `diff_cells`
- `ColorMode` + downgrade
- `text` utilities (display_width, wrap, truncate)
- `event_translate`
- `key_encode`

## Phase 3: Port widgets (8-10 days)

### As LeafContent impls
- `TextArea`
- `InputLine`
- `InlineEditor`
- `TreeView` / `FileTree`
- `ListView`
- `Table`
- `FuzzySelect`
- `ProgressBar`
- `Scrollbar`
- `PtyTerminal`

### As GroupChrome impls
- `TabChrome` (was TabGroup)
- `SplitChrome` (was SplitPane)
- `DialogChrome` (was Dialog)
- `OverlayChrome` (was Overlay)
- `MenuChrome` (was Menu)
- `ProgramChrome` (was Program)

### StatusBar
- Rethink: preprocess handler + item system
- Possibly `Group<StatusChrome>` with items as children
- Or a specialized `Leaf` with tick-driven items

## Phase 4: Port Kairn app (2-3 days)

- Change dependencies: `txv-*` → `veld-*`
- Adapt to new API (Group<TabChrome> instead of TabGroup, etc.)
- Type aliases for ergonomics: `type TabGroup = Group<TabChrome>`

## Phase 5: Test + stabilize (2-3 days)

- Port existing tests
- Verify MockBackend works with new architecture
- Integration tests for dispatch, layout, compositing

## Risk Mitigations

1. Start with TabGroup (hardest widget) to validate Group<C> design
2. Keep veld-render identical to txv-render initially
3. Can maintain compat shim during transition
