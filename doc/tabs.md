# Tab Bar Styling & Behavior Design

## Tab Order (trait, pluggable)

```rust
pub trait TabOrder: Send {
    /// Reorder tabs when one is activated (e.g., LRU moves to front).
    fn reorder_on_activate(&mut self, tabs: &mut [TabId], activated: TabId);
    /// Where to insert a new tab.
    fn position_for_new(&self, tabs: &[TabId]) -> usize;
}
```

Default implementations:
- **FixedOrder**: no reordering, new tabs append at end. For panels (Files/Git/Todo).
- **LruOrder**: activated tab moves to front, new tabs insert at front. For editors.

## Display Modes

| Mode | When | Look |
|------|------|------|
| Collapsed | Single indicator | `Files ▾3────` or `Git ▾•3────` |
| Spread | All tabs fit | `│ Current.rs • │₁Previous.rs │₂Older.rs │` |
| Auto | Default | Spread if fits, overflow indicator for rest |

## Collapsed Look

```
 Title ▾ • N ────────
```

- Title: active tab label
- ▾: dropdown indicator
- •: dirty indicator (if active is modified)
- N: badge with total tab count
- ────: fill to width

## Spread Look

```
│ Current.rs • │₁Previous.rs │₂Older.rs │ ▾4 │
```

- Active tab: distinct background (brighter)
- Inactive tabs: subtle background
- Numbers (₁₂₃ or 1: 2:): M-N accelerator, shown on inactive only
- •: dirty indicator on modified tabs
- ▾N: overflow count (opens dropdown)
- Focused TabBar: active tab bg changes (focus indicator)

## Separator Styles

| Style | Unicode | ASCII | Use case |
|-------|---------|-------|----------|
| Thin | `│` | `\|` | Default, clean |
| Decorated | `▾N──` fill | `vN--` | Collapsed mode |
| Powerline | `` | `>` | Nerd Font users |

## Dropdown (universal)

Opened by: overflow click, M-0, explicit command. Works for any layout.

```
╭──────────────────╮
│ > filter_        │   ← filter input (M-0 starts here)
├──────────────────┤
│ ▸ Current.rs   • │   ← cursor/highlighted
│   Previous.rs    │
│   Older.rs       │
│   Oldest.rs      │
╰──────────────────╯
```

- Rounded corners (╭╮╰╯), solid background, no frame lines
- Up/Down navigates, Enter selects, Escape closes
- Type to filter (fuzzy match)
- Shows dirty indicator (•) per tab
- Shows M-N numbers

## M-0: Find Tab by Name

Same dropdown, but filter input is focused immediately. Works regardless
of current display mode (collapsed, spread, auto).

## Keyboard

| Key | Action |
|-----|--------|
| M-1..M-9 | Activate tab by position (LRU: 1=previous, 2=older...) |
| M-0 | Open dropdown with filter focused |
| Ctrl+Tab | Next tab (in display order) |
| Ctrl+Shift+Tab | Previous tab |
| Ctrl+W | Close active tab |

## Configuration

```rust
pub struct TabBarConfig {
    order: Box<dyn TabOrder>,
    display: TabDisplay,
    show_index: bool,
    show_dirty: bool,
    separator: TabSeparator,
    max_label_width: u16,
}
```

## Color Relationships (from kairn)

- Active tab bg = accent color (e.g., blue)
- Inactive tab bg = subtle (e.g., dark gray)
- Tab bar bg = matches panel chrome
- Badge/count = contrasting fg on tab bg
- Dirty indicator = distinct color (e.g., orange dot)
- Focused vs unfocused: active tab bg shifts (brighter when focused)
- File tree icons: colored circles with fg matching active tab bg (visual coherence)
