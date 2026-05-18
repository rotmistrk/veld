# Status Bar Design

## Architecture

StatusBar is a `LeafContent` that owns a flat list of `StatusItem` trait objects.
One item at a time may be **exclusive** (takes over the full bar width for input).

```
StatusBar (LeafContent)
├── items: Vec<Box<dyn StatusItem>>
├── exclusive: Option<usize>
└── toast: Option<Toast>          // floating message above bar
```

## Core Trait

```rust
trait StatusItem: Send {
    /// Current display text. Empty string = hidden.
    fn label(&self) -> &str;

    /// Configured alignment (set by developer, not item type).
    fn gravity(&self) -> Gravity;

    /// Style for this item's label.
    fn style_id(&self) -> StyleId { StyleId::DEFAULT }

    /// Handle an event. Returns action to take.
    fn handle_event(&mut self, event: &Event) -> StatusAction;

    /// Periodic update (clock, spinner, timeout).
    fn tick(&mut self) {}

    /// Whether this item is currently in exclusive mode.
    fn is_exclusive(&self) -> bool { false }

    /// Draw exclusive content (full bar width). Only called when exclusive.
    fn draw_exclusive(&self, buf: &mut dyn Drawable, width: u16) {}
}
```

## StatusAction

```rust
enum StatusAction {
    Ignored,
    Consumed,
    Emit(CommandId, Option<Box<dyn Any + Send>>),
    Activate,     // request exclusive mode
    Deactivate,   // release exclusive mode
}
```

## Gravity

```rust
enum Gravity { Left, Right }
```

Set by the developer at construction time. Any item type can be left or right.

## Framework-Provided Items

### KeyLabelItem
Key → command binding with optional visible label.

```rust
KeyLabelItem::new(key, command, "F1:Help").gravity(Gravity::Left)
KeyLabelItem::hidden(key, command)  // no label, just binding
KeyLabelItem::with_data(key, command, data)  // carries payload
```

### PrefixItem
Key sequence hierarchy. On prefix key press → goes exclusive, shows sub-bindings.
Sub-bindings are navigable with arrows/tab and scrollable if they overflow.

```rust
PrefixItem::new(ctrl('x'))
    .bind('2', CM_SPLIT, "split")
    .bind('3', CM_VSPLIT, "vsplit")
    .bind('o', CM_OTHER, "other")
    .nest('4', PrefixItem::new_sub()    // nested prefix
        .bind('f', CM_OPEN_OTHER, "open-other")
        .bind('b', CM_BUF_OTHER, "buf-other"))
    .gravity(Gravity::Left)
```

Display when exclusive:
```
C-x: [2:split] [3:vsplit] [o:other] [4:→] [0:close]
      ^^^^^^^^ highlighted = cursor position (arrow/tab navigable)
```

Behavior:
- Prefix key activates exclusive mode
- Shows all sub-bindings as selectable labels
- Arrow keys / Tab move highlight
- Typing the key directly fires the command (no need to navigate)
- Enter fires highlighted command
- Esc / timeout deactivates
- Nested prefix: selecting `4:→` enters next level
- Scrollable if bindings exceed bar width

### CommandItem (M-x palette)
Exclusive input line with completion.

```rust
CommandItem::new(&[alt('x')], CM_EXECUTE)
    .label("M-x")
    .completer(completer)
    .gravity(Gravity::Left)
```

### ConfirmItem
Exclusive yes/no prompt.

```rust
ConfirmItem::new(CM_CONFIRM, CM_CONFIRM_RESPONSE)
```

Activated by receiving CM_CONFIRM event. Shows prompt, waits for y/n/Esc.

### MessageItem
Flash message with configurable timeout.

```rust
MessageItem::new(5)  // 5 second timeout
    .gravity(Gravity::Right)
```

Receives CM_MESSAGE events, displays text, auto-clears after timeout.

### ClockItem
Time display, updates on tick.

```rust
ClockItem::new(60)  // update every 60 ticks
    .gravity(Gravity::Right)
```

### ContextItem
Generic label that updates from directed events.

```rust
ContextItem::new("Ln 1, Col 1")
    .on_event::<CursorPos>(|pos| format!("Ln {}, Col {}", pos.line, pos.col))
    .gravity(Gravity::Right)
```

### ServiceItem
Status indicator with spinner/progress for background services.

```rust
ServiceItem::new("LSP")
    .gravity(Gravity::Right)
```

States: idle (hidden), starting (spinner glyph), ready (✓), error (✗), progress (%).
Spinner uses `GlyphId::SPINNER` which resolves to `Glyph::Seq` (animated).

## Toast

Floating message that appears above the status bar. Configurable:

```rust
struct Toast {
    message: String,
    style_id: StyleId,
    timeout_ticks: u16,
    remaining: u16,
    position: ToastPosition,  // Above status bar, or top-right
}
```

StatusBar draws toast as an overlay row above itself when active.
Triggered by `CM_TOAST` event with payload.

## Layout

Normal mode:
```
[left1] [left2] [left3]          [right3] [right2] [right1]
```

Exclusive mode (e.g., PrefixItem active):
```
C-x: [2:split] [3:vsplit] [o:other] [4:→] [0:close]
```

Exclusive mode (CommandItem active):
```
M-x: compile█                    (completion popup above)
```

## Event Flow

1. StatusBar receives event
2. If exclusive item exists → route only to that item
3. Otherwise → iterate all items, first Consumed wins
4. ActiveOnly items (hidden hotkeys) checked even when another item consumed visually
5. StatusAction::Emit → StatusBar emits command via ParentHandle
6. StatusAction::Activate → set exclusive
7. StatusAction::Deactivate → clear exclusive

## GlyphIds Used

| GlyphId | Purpose |
|---------|---------|
| SPINNER | Animated service indicator (Glyph::Seq) |
| PROGRESS | Progress bar fill character |
| PREFIX_ARROW | "→" indicator for nested prefix |
| SEPARATOR | Item separator (thin vertical or space) |
