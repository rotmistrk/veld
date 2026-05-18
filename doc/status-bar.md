# Status Bar Design

## Architecture

StatusBar is a `GroupCore<StatusBarChrome>` — a horizontal group of child Views.
Each item is a `Leaf<SomeItem>` (LeafContent impl). Items participate in normal
GroupCore dispatch — no custom event routing needed.

```
StatusBar (GroupCore<StatusBarChrome>)
│ Layout: StatusBarLayout (horizontal, gravity-aware)
│ Chrome: StatusBarChrome (bg fill, separator glyphs)
│
├── KeyLabelItem (preprocess=true, visible or zero-width)
├── KeyLabelItem (preprocess=true, zero-width = hidden hotkey)
├── PrefixItem (can go modal for key sequences)
├── CommandItem (can go modal for M-x input)
├── ConfirmItem (can go modal for y/n prompt)
├── MessageItem (right-aligned, auto-clear)
├── ContextItem (right-aligned, updates from events)
├── ServiceItem (right-aligned, spinner/status)
├── ClockItem (right-aligned, tick-driven)
└── BranchItem (right-aligned, git branch)
```

## Key Design Decisions

### Items are Views (LeafContent impls)

No `StatusItem` trait needed. Each item is a standard LeafContent that:
- `draw()` renders its label (or nothing if hidden)
- `handle_event()` handles its keys/commands
- `size_hint()` reports its width (0 = invisible but still dispatched)
- `options()` declares preprocess/modal as needed

### Gravity via Layout

StatusBarLayout arranges children:
- Left-gravity items pack from x=0 rightward
- Right-gravity items pack from x=width leftward
- Items declare gravity through a marker (layout reads from size_hint or a trait)

### Exclusive Mode = Modal

When CommandItem or PrefixItem activates:
- It sets `options().modal = true` (or emits a command to request modal)
- GroupCore's dispatch routes all events to the modal child
- The item draws across the full bar width (its size expands)
- On deactivate: modal cleared, size returns to normal

### Hidden Hotkeys = Zero-Width Preprocess Items

A KeyLabelItem with no visible label:
- `size_hint()` returns width=0
- `draw()` does nothing
- `options().preprocess = true` — sees all events before focused child
- Handles its key, emits command via ParentHandle

### No Custom StatusAction Enum

Items communicate through standard mechanisms:
- `HandleResult::Consumed` — event handled
- `ParentHandle::put_event(Event::Command { id, data })` — emit command
- Modal flag — request exclusive input

## StatusBarLayout

Custom layout that understands gravity:

```rust
pub struct StatusBarLayout {
    gravities: Vec<Gravity>,  // per-child gravity assignment
}

enum Gravity { Left, Right }
```

Layout algorithm:
1. Collect size_hint().preferred.w from each child
2. Left items: assign origins left-to-right (x=0, x+=w1, x+=w2, ...)
3. Right items: assign origins right-to-left (x=total_w-w_last, ...)
4. If overlap: truncate right items (left has priority)

## StatusBarChrome

Minimal chrome — fills background with status bar style:

```rust
pub struct StatusBarChrome;

impl GroupChrome for StatusBarChrome {
    fn draw(&mut self, buf: &mut dyn Drawable, size: Size, _slots: &[ChildSlot], _focused: usize) {
        buf.set_style(StyleId::STATUS_BAR);
        buf.fill_rect(0, 0, size.w(), 1, ' ');
    }
}
```

## Framework-Provided Items

### KeyLabelItem

Key → command binding with optional visible label.

```rust
KeyLabelItem::new(key, command, "F1:Help")   // visible, left
KeyLabelItem::hidden(key, command)            // zero-width, preprocess
KeyLabelItem::with_data(key, command, data)   // carries payload
```

- Visible: draws label, handles its key
- Hidden: zero-width, preprocess=true, handles key silently

### PrefixItem

Key sequence hierarchy. On prefix key → goes modal, shows sub-bindings.

```rust
PrefixItem::new(ctrl('x'))
    .bind('2', CM_SPLIT, "split")
    .bind('3', CM_VSPLIT, "vsplit")
    .bind('o', CM_OTHER, "other")
    .nest('4', PrefixItem::new_sub()
        .bind('f', CM_OPEN_OTHER, "open-other"))
```

Behavior:
- Prefix key activates → requests modal, expands to full width
- Shows: `C-x: [2:split] [3:vsplit] [o:other] [4:→]`
- Arrow/Tab navigates highlight
- Typing key directly fires command (no need to navigate)
- Enter fires highlighted, Esc/timeout deactivates
- Nested: selecting `4:→` enters next level
- Scrollable if bindings exceed bar width

### CommandItem (M-x palette)

Modal input line with completion.

```rust
CommandItem::new(&[alt('x')], CM_EXECUTE)
    .label("M-x")
    .completer(completer)
```

- Dormant: shows "M-x" label (or nothing)
- Active: goes modal, expands to full width, shows input with cursor
- Completion popup rendered as overlay above (by Program, not StatusBar)
- Enter → emits CM_EXECUTE with input text, deactivates
- Esc → deactivates

### ConfirmItem

Modal yes/no prompt.

```rust
ConfirmItem::new(CM_CONFIRM, CM_CONFIRM_RESPONSE)
```

- Dormant: invisible (zero-width)
- Activated by receiving CM_CONFIRM command (payload = prompt text)
- Shows: `Save changes? [y/n]`
- y/n/Esc → emits CM_CONFIRM_RESPONSE with char, deactivates

### MessageItem

Flash message with timeout and toast coordination.

```rust
MessageItem::new(timeout_ticks)
    .with_toast_sink(sink)
```

- Receives messages via Directed event
- Shows latest message, auto-clears after timeout
- On displacement (new message while showing): old → toast_sink
- On TTL expiry: expired message → toast_sink (dedup mode)

### ClockItem

Time display, updates on tick.

```rust
ClockItem::new(interval_ticks)
```

- Tick-driven: updates label every N ticks
- Right-aligned

### ContextItem

Generic label updated from Directed events.

```rust
ContextItem::new("Ln 1, Col 1")
```

- Receives typed Directed events, updates label via closure/handler
- Right-aligned
- App defines what events update it

### ServiceItem

Background service status with spinner.

```rust
ServiceItem::new("LSP")
```

States: idle (hidden), starting (spinner), ready (✓), error (✗), progress (%).
Spinner uses GlyphId::SPINNER (Glyph::Seq, animated on tick).

### BranchItem

Git branch indicator.

```rust
BranchItem::new(root_dir)
```

- Reads current branch from .git/HEAD
- Updates on file watch or periodic check
- Right-aligned

## Toast (Program-Level, Not StatusBar)

Toast is an overlay View owned by **Program**, not StatusBar.

```
Program
├── Desktop
├── StatusBar
└── Toast (overlay, z-order above Desktop, non-focusable)
```

### Positioning

Program's layout handles toast placement:
- Layout knows StatusBar's position (slot geometry)
- Toast placed adjacent: above if StatusBar is at bottom, below if at top
- No item or widget needs positioning knowledge
- Width: content-dependent or full screen width
- Height: 1-3 lines (accumulates recent messages)

### Lifecycle

1. MessageItem emits `CM_SHOW_TOAST` (payload = message) via ParentHandle
2. Command bubbles up to Program
3. ProgramChrome inserts/updates Toast overlay child
4. Program's layout positions it adjacent to StatusBar
5. Toast auto-dismisses per-message after TTL (~minutes)
6. Hotkey (invisible status item) emits `CM_DISMISS_TOAST` → Program removes overlay
7. Hotkey emits `CM_SHOW_MESSAGES` → app opens Messages window

### Behavior

- Non-focusable (does not steal focus)
- Auto-dismisses per-message after TTL (~minutes)
- Hotkey to dismiss all (handled by invisible status item → Program)
- Hotkey to open Messages window (app command)

### Message Flow

```
Message produced
    → MessageRingBuffer (bounded, stores all)
    → Broadcast to sinks:
        1. MessageItem: shows latest, TTL ~3s
        2. Toast: receives displaced/expired messages
        3. Messages window (if open): full list

MessageItem logic:
    if empty → show message (no toast needed)
    if showing → old message → toast_sink, new → display
    on TTL expiry → expired → toast_sink (dedup mode)
```

Dedup mode (default): toast only shows messages that disappeared from
MessageItem. Avoids showing same text in two places simultaneously.

## StatusBar Position

StatusBar position is configurable — not hardcoded to bottom:

```rust
pub enum StatusPosition { Top, Bottom }
```

ProgramChrome's layout respects this setting. Toast positioning adapts
accordingly (always adjacent to StatusBar).

## Tick

StatusBar receives periodic tick events (from Program's event loop).
GroupCore dispatches tick to all children. Items that need periodic
updates (ClockItem, ServiceItem spinner, MessageItem TTL) handle it
in their `handle_event()`.

## GlyphIds Used

| GlyphId | Purpose |
|---------|---------|
| SPINNER | Animated service indicator (Glyph::Seq) |
| PROGRESS | Progress bar fill character |
| PREFIX_ARROW | "→" for nested prefix |
| SEPARATOR | Item separator (optional) |
