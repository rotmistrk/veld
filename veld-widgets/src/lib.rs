//! Veld widgets — concrete LeafContent and GroupChrome implementations.

/// Saturating cast from usize to u16.
#[inline]
fn sat_u16(val: usize) -> u16 {
    u16::try_from(val).unwrap_or(u16::MAX)
}

mod columnar;
mod command_palette;
mod completable;
mod completer;
mod completion;
mod dialog;
mod diff_styles;
mod diff_view;
mod editor_view;
mod expandable;
mod filterable;
mod history;
mod inline_editable;
mod input_line;
mod list_items;
mod list_view;
mod memory_history;
mod menu;
mod navigable;
mod progress_bar;
mod scroll_content;
mod scroll_view;
mod selectable;
mod side_by_side_diff;
mod simple_table;
mod simple_tree;
mod simple_tree_table;
mod sort_dir;
mod split_container;
mod split_dir;
mod static_text;
mod status_bar_chrome;
mod string_items;
mod tab_bar;
mod tab_order;
mod table_items;
mod table_view;
mod text_nav;
mod tree_item_source;
mod tree_node;
mod tree_table_source;
mod tree_table_view;
mod tree_view;
mod window_chrome;

pub use columnar::Columnar;
pub use command_palette::CommandPalette;
pub use completable::Completable;
pub use completer::Completer;
pub use completion::Completion;
pub use dialog::{Dialog, DialogResult};
pub use diff_styles::DiffStyles;
pub use diff_view::DiffView;
pub use editor_view::{EditorView, EditorViewConfig};
pub use expandable::Expandable;
pub use filterable::Filterable;
pub use history::History;
pub use inline_editable::InlineEditable;
pub use input_line::InputLine;
pub use list_items::ListItems;
pub use list_view::ListView;
pub use memory_history::MemoryHistory;
pub use menu::{Menu, MenuItem};
pub use navigable::Navigable;
pub use progress_bar::{ProgressBar, ProgressMode};
pub use scroll_content::ScrollContent;
pub use scroll_view::ScrollView;
pub use selectable::Selectable;
pub use side_by_side_diff::SideBySideDiff;
pub use simple_table::SimpleTable;
pub use simple_tree::SimpleTree;
pub use simple_tree_table::SimpleTreeTable;
pub use sort_dir::SortDir;
pub use split_container::SplitContainer;
pub use split_dir::SplitDir;
pub use static_text::StaticText;
pub use status_bar_chrome::StatusBarChrome;
pub use string_items::StringItems;
pub use tab_bar::TabBar;
pub use tab_order::{FixedOrder, LruOrder, TabId, TabOrder};
pub use table_items::TableItems;
pub use table_view::TableView;
pub use tree_item_source::TreeItemSource;
pub use tree_node::TreeNode;
pub use tree_table_source::TreeTableSource;
pub use tree_table_view::TreeTableView;
pub use tree_view::TreeView;
pub use window_chrome::WindowChrome;
