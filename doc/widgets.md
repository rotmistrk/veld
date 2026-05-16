# Widget Design

## Trait Composition Model

Widgets are Leaf views enhanced by optional plugin traits. Each trait adds a
capability with a default implementation. A widget can adopt any combination
(down to none) of these traits.

## InputLine

Base: single-line text editor (cursor, insert, delete, home/end, word-nav).

| Trait | Adds | Default behavior |
|-------|------|------------------|
| `Selectable` | Shift+arrow selection, cut/copy/paste, drop-on-type, disappear-on-nav | Selection buffer cleared on any non-nav key or backspace |
| `Navigable` | Up/down history traversal, optional dropdown overlay | Empty history, no dropdown |
| `Completable` | Async completions, tab-cycle through matches, popup list | No completions |

### Variants

- **PasswordLine**: InputLine with `echo_char: Some('*')` — masks display, disables copy.
- **CommandLine**: InputLine + Navigable + Completable — the `:` palette input.
- **SearchLine**: InputLine + Navigable (search history) + incremental callback.

### Trait: Selectable

```rust
pub trait Selectable {
    fn selection(&self) -> Option<(usize, usize)>;  // start, end
    fn select_range(&mut self, start: usize, end: usize);
    fn clear_selection(&mut self);
    fn selected_text(&self) -> &str;
    fn delete_selection(&mut self);  // backspace/del with selection → delete selected
    // Default: any non-nav key with active selection → delete selection first
    // Default: nav key with active selection → clear selection, move cursor
}
```

### Trait: Navigable

```rust
pub trait Navigable {
    fn history(&self) -> &dyn History;
    fn history_mut(&mut self) -> &mut dyn History;
    fn navigate_up(&mut self);    // previous history entry
    fn navigate_down(&mut self);  // next history entry
    fn show_dropdown(&mut self);  // optional: show history as dropdown
    fn hide_dropdown(&mut self);
}

pub trait History: Send {
    fn entries(&self) -> &[String];
    fn push(&mut self, entry: String);
    fn search(&self, prefix: &str) -> Vec<&str>;
}
```

### Trait: Completable

```rust
pub trait Completable {
    fn completer(&self) -> &dyn Completer;
    fn complete(&mut self);           // trigger completion
    fn next_completion(&mut self);    // tab → next match
    fn prev_completion(&mut self);    // shift+tab → prev match
    fn accept_completion(&mut self);  // enter/tab on single match
    fn dismiss_completions(&mut self);
}

/// Async-capable completer. Must be Send+Sync.
pub trait Completer: Send + Sync {
    fn complete_sync(&self, input: &str, cursor: usize) -> Vec<Completion>;
    fn complete_async(
        &self, input: &str, cursor: usize,
        callback: Box<dyn FnOnce(Vec<Completion>) + Send>,
    );
}

pub struct Completion {
    pub text: String,
    pub display: String,      // what to show in popup
    pub detail: Option<String>,
}
```

## ListView

Base: scrollable list of items with single selection and keyboard navigation.

| Trait | Adds |
|-------|------|
| `InlineEditable` | Enter on item → inline InputLine overlay, confirm/cancel |
| `Filterable` | Type-to-filter (incremental narrowing) |
| `MultiSelectable` | Shift+arrow range select, Ctrl+click toggle |

### Trait: InlineEditable

```rust
pub trait InlineEditable {
    fn begin_edit(&mut self, index: usize);
    fn commit_edit(&mut self);
    fn cancel_edit(&mut self);
    fn is_editing(&self) -> bool;
    fn edit_value(&self) -> Option<&str>;
}
```

The inline editor is a modal state within the ListView — the selected row is
temporarily replaced by an InputLine. The ListView handles rendering this overlay
and routing keys to the editor while active.

### Trait: Filterable

```rust
pub trait Filterable {
    fn set_filter(&mut self, pattern: &str);
    fn clear_filter(&mut self);
    fn filter_pattern(&self) -> &str;
    fn visible_count(&self) -> usize;  // items matching filter
}
```

### Trait: MultiSelectable

```rust
pub trait MultiSelectable {
    fn selected_indices(&self) -> &[usize];
    fn toggle_selection(&mut self, index: usize);
    fn select_range(&mut self, start: usize, end: usize);
    fn clear_selection(&mut self);
}
```

## TreeView

TreeView = ListView + Expandable.

Items have indent level and expand/collapse state. Rendering shows indent guides.
Keyboard: left collapses or moves to parent, right expands or moves to first child.

### Trait: Expandable

```rust
pub trait Expandable {
    fn is_expanded(&self, index: usize) -> bool;
    fn toggle(&mut self, index: usize);
    fn expand(&mut self, index: usize);
    fn collapse(&mut self, index: usize);
    fn depth(&self, index: usize) -> u16;
    fn has_children(&self, index: usize) -> bool;
}
```

## TableView

TableView = ListView + Columnar.

Adds column headers, column widths (resizable), optional sort indicators.

### Trait: Columnar

```rust
pub trait Columnar {
    fn column_count(&self) -> usize;
    fn column_title(&self, col: usize) -> &str;
    fn column_width(&self, col: usize) -> u16;
    fn set_column_width(&mut self, col: usize, width: u16);
    fn sort_column(&self) -> Option<(usize, SortDir)>;
    fn set_sort(&mut self, col: usize, dir: SortDir);
}

pub enum SortDir { Asc, Desc }
```

## TreeTableView

TreeTableView = TreeView + Columnar. Combines tree expand/collapse with columnar
display. First column shows the tree structure; additional columns show metadata.

## TabBar

A Leaf that renders tab labels. NOT a Group — tabs are data, not child views.

Behavior:
- When all tabs fit: render `│Tab1│Tab2│Tab3│` with active highlighted
- When tabs overflow: render `│Active Tab│ ▾3 more│` with dropdown on click
- Keyboard: Ctrl+Tab / Ctrl+Shift+Tab cycles
- Mouse: click tab to activate, click overflow to show dropdown
- Close button (×) on each tab if closeable

The TabBar emits events (TabSelected, TabClosed) via ParentHandle. The parent
Group responds by showing/hiding the corresponding child view.

## Implementation Order

1. **InputLine** (base editing) — foundation for everything
2. **InputLine + Selectable** — selection buffer
3. **InputLine + Navigable** — history
4. **InputLine + Completable** — async completions
5. **ListView** (base) — scrollable selection list
6. **ListView + InlineEditable** — inline editing
7. **ListView + Filterable** — type-to-filter
8. **TreeView** (ListView + Expandable)
9. **TableView** (ListView + Columnar)
10. **TreeTableView** (TreeView + Columnar)
11. **TabBar** — collapsible tab labels

Each step includes integration tests exercising the full event→render→assert cycle.

## Chrome Implementations (parallel track)

- **WindowChrome**: title bar + border (┌─ title ─┐ │ │ └──┘)
- **StatusBarChrome**: no border, horizontal items
- **DialogChrome**: centered modal with shadow
