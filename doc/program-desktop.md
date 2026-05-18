# Program, Desktop, and TabPanel Design

## Hierarchy

```
Program (GroupCore<ProgramChrome>)
│ Layout: PackLayout(Vertical) — 3 slots
│ ProgramChrome: minimal (bg fill, no decoration)
│
├── MenuBar (Leaf) ← slot 0, optional, height=1
├── Desktop (GroupCore<DesktopChrome>) ← slot 1, stretch=max
│   │ Layout: app-defined (HSplit, VSplit, or custom)
│   │ DesktopChrome: draws separators from layout line segments
│   │
│   ├── TabPanel (GroupCore<TabPanelChrome>)
│   │   │ Layout: PackLayout(Vertical) — 2 slots (bar + stack)
│   │   │ TabPanelChrome: coordinates TabBar ↔ content
│   │   │
│   │   ├── TabBar (Leaf) ← slot 0, height=1
│   │   └── [active child View] ← slot 1, stretch=max
│   │
│   ├── TabPanel ...
│   └── TabPanel ...
│
└── StatusBar (Leaf) ← slot 2, height=1
```

## Program

Top-level application container. Owns three slots:

| Slot | Content | Size |
|------|---------|------|
| 0 | MenuBar (optional — may be empty/hidden) | height=1 or 0 |
| 1 | Desktop | stretch=max (fills remaining) |
| 2 | StatusBar | height=1 |

ProgramChrome is minimal — fills background, no borders. Its job is structural:
hold the three zones together.

```rust
pub type Program = GroupCore<ProgramChrome>;
```

### Desktop Swapping

Program owns its desktop as `Box<dyn View>` in slot 1. To switch desktop
implementations (e.g., tiling → floating → single-window):

1. Remove child at slot 1 (returns `Box<dyn View>`)
2. Optionally migrate children from old desktop to new
3. Insert new desktop at slot 1

GroupCore already supports `remove_child(id)` and `add_child(z, view)`.
For child migration, the old desktop exposes its children via Directed events
or a "drain children" command pattern.

Alternative: if only the arrangement changes (same children, different positions),
call `desktop.set_layout(new_layout)` — no child migration needed.

## Desktop

The desktop is a GroupCore whose chrome draws separators and whose layout
manages panel positions.

```rust
pub type Desktop = GroupCore<DesktopChrome>;
```

### DesktopChrome

Draws separators based on layout's `LineSegment` declarations. Does NOT know
about tabs, panels, or their contents — it only draws lines where the layout
says to draw them.

```rust
pub struct DesktopChrome {
    // No state needed — reads line segments from layout result
}

impl GroupChrome for DesktopChrome {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, slots: &[ChildSlot], _focused: idx) {
        // Draw line segments declared by layout
        // Lines use GlyphId::BORDER_SPLIT (theme resolves to LineChars)
    }
}
```

### Layout

The desktop's layout is application-defined. Kairn uses a custom layout that:
- Divides space into left/center/right panels (VSplit-like)
- Declares vertical separator line segments between panels
- Supports resizable separators (drag to resize)

Other apps might use:
- `StackLayout` — single panel, full size (simple apps)
- `FixedLayout` — free-positioned overlapping windows
- Custom tiling layouts

## TabPanel

A group that shows one child at a time, with a TabBar on top.

```rust
pub type TabPanel = GroupCore<TabPanelChrome>;
```

### TabPanelChrome

Coordinates between TabBar (visual) and the child stack (content):

```rust
pub struct TabPanelChrome {
    tab_bar: TabBar,        // manages labels, order, dirty indicators
    dropdown_open: bool,    // dropdown overlay state
}
```

Responsibilities:
- Owns a `TabBar` instance for label/order management
- Tells the group which child is visible (active tab)
- Handles tab-switching keys (delegates to TabBar)
- Manages dropdown overlay (open/close, filter, select)

### Layout

TabPanel uses a vertical PackLayout with 2 slots:
- Slot 0: TabBar (height=1, fixed)
- Slot 1: active child (stretch=max)

Only the active child is rendered. Inactive children exist in the group
but are skipped during render (size=0 or hidden flag).

### Transparent Cells (TabBar ↔ Separator Interaction)

TabBar renders tab labels in row 0. Where there are no tab labels (the
"empty" region to the right of the last tab), TabBar emits **transparent
cells**. During compositing:

1. Desktop draws horizontal separator lines (from layout line segments)
2. TabPanel is composited on top
3. TabBar's transparent cells let the separator show through
4. TabBar's non-transparent cells (tab labels) overwrite the separator

Result: tabs appear to "sit on" the separator line. The tab label region
breaks the line; the empty region preserves it. No special protocol needed —
just the existing transparency compositing.

```
Before compositing:
Desktop:  ─────────────────────────────
TabBar:   │ file.rs │ main.rs │░░░░░░░░  (░ = transparent)

After compositing:
Result:   │ file.rs │ main.rs │─────────
```

### Tab Stack (Showing One Child)

The group owns all tab children but only the active one participates in
layout and rendering. Options:

**A. StackLayout** — a layout that gives full size to one child (by index)
and zero size to others. GroupCore skips zero-size children in render.

**B. Visibility flag** — children have a visible/hidden state. GroupCore
skips hidden children.

Option A is preferred — it uses the existing layout mechanism without adding
new concepts. StackLayout already exists in veld-core.

### Dropdown

The dropdown is an overlay within the TabPanel group:
- Higher z-order than the content child
- Shown/hidden by TabPanelChrome
- Contains a filtered list of all tabs
- Rendered with rounded corners (GlyphId::DROPDOWN_TL/TR/BL/BR)
- Keyboard: arrows navigate, type to filter, Enter selects, Esc closes

The dropdown is a child View (Leaf with a list widget) that TabPanelChrome
inserts/removes or shows/hides as needed.

## Child Management

TabPanelChrome needs to:
- Insert new tabs (add child + register in TabBar)
- Remove tabs (remove child + deregister from TabBar)
- Reorder tabs (TabBar handles order; children stay in group)
- Query tab state (title, dirty, closeable)

This is done through methods on TabPanelChrome, which internally calls
GroupCore's child management API and keeps TabBar in sync.

### API Surface (on TabPanelChrome or via type alias methods)

```rust
impl TabPanelChrome {
    fn insert_tab(&mut self, title: &str, closeable: bool) -> usize;
    fn close_tab(&mut self, index: usize) -> Option<Box<dyn View>>;
    fn set_active(&mut self, index: usize);
    fn active_index(&self) -> usize;
    fn tab_count(&self) -> usize;
    fn set_tab_title(&mut self, index: usize, title: &str);
    fn set_tab_dirty(&mut self, index: usize, dirty: bool);
}
```

Note: these methods coordinate TabBar state with GroupCore's child list.
The actual child insertion/removal goes through GroupCore's API.

## StatusBar

StatusBar is a **Leaf** (LeafContent) that owns StatusItems. It lives in
Program's slot 2 — completely independent of the desktop.

See `doc/status-bar.md` for StatusItem trait and item designs.

StatusBar has a single `add()` method. Items self-describe their visibility
via `label()` (empty = hidden) and their gravity (left/right).

## Completer

The `Completer` trait lives in **veld-core** because it's needed by:
- InputLine (veld-widgets)
- StatusBar items like CommandItem (veld-widgets)
- EditorView completions (veld-widgets)
- InlineEditor in ListView/TreeView (veld-widgets)
- Application code (kairn provides completers)

Since apps implement it and widgets consume it, it's a framework-level trait
like View or LeafContent.

```rust
// veld-core/src/completer.rs
pub trait Completer: Send + Sync {
    fn complete(&self, input: &str, cursor: usize) -> Vec<Completion>;
}
```

## TreeItemSource

The `TreeItemSource` trait must NOT return concrete structs (`&TreeNode`).
It exposes data through trait methods:

```rust
pub trait TreeItemSource: Send {
    fn visible_count(&self) -> usize;
    fn label(&self, index: usize) -> &str;
    fn depth(&self, index: usize) -> usize;
    fn is_expandable(&self, index: usize) -> bool;
    fn is_expanded(&self, index: usize) -> bool;
    fn toggle(&mut self, index: usize);
    fn expand(&mut self, index: usize);
    fn collapse(&mut self, index: usize);
    fn parent_of(&self, index: usize) -> Option<usize>;
}
```

This removes the struct-to-struct dependency on TreeNode. TreeNode may still
exist as a convenience type for SimpleTree's internal storage, but it's not
part of the public trait contract.

Note: uses visible-index (not ID) to keep the interface simple. The source
maintains its own flattened visible list internally.
