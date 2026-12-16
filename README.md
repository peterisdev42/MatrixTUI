# MatrixTUI

A keyboard-first [Matrix](https://matrix.org/) terminal client prototype built in Rust with [Ratatui](https://ratatui.rs/).

> **UI-first prototype:** All rooms, members, threads, messages, connection and encryption indicators are **mock data**. No Matrix homeserver is contacted, no E2EE is performed, and outgoing messages exist only in memory.

## Requirements

- Rust **1.100.1** (pinned in `rust-toolchain.toml`), edition 2024
- Ratatui **0.30.2**
- Crossterm **0.29.0**
- A terminal with UTF-8 support (macOS is the baseline platform)

## Run

```sh
git clone https://github.com/peterisdev42/MatrixTUI.git
cd MatrixTUI
cargo run
```

Press **Ctrl+C** to exit, or **Q** when not editing.

## Keyboard model

| Key | Behavior |
| --- | --- |
| ← / → | Switch focus between Navigation, Conversation and Inspector (wraps around) |
| ↑ / ↓ | Navigate items inside the focused panel; in Composer, move the text cursor vertically |
| Tab / Shift+Tab | Cycle the focused panel's own Tabbar; no effect in Conversation |
| Enter (Timeline) | Open Composer |
| Enter (Composer) | Close Composer without sending |
| Cmd+Enter / Ctrl+Enter | Send the message |
| Shift+Enter | Insert a newline |
| ← / → (Composer) | Move the text cursor |
| Ctrl/Cmd+← / → (Composer) | Move to the beginning/end of the current line |
| Ctrl/Cmd+↑ / ↓ (Composer) | Move to the beginning/end of the whole draft |
| Shift+Arrow (Composer) | Extend or shrink the text selection |
| Backspace / Delete | Delete selection or character |
| PageUp / PageDown | Move through the list by five items |
| Home / End | First/last item in a panel |
| F1 / F2 / F3 | Directly focus Navigation / Conversation / Inspector |
| Esc (Thread) | Return to room Timeline |
| Q (outside Composer) | Quit |

Arrow keys are context-sensitive: while the Composer is open, horizontal and vertical arrows belong to text editing; otherwise, ← / → switch panels and ↑ / ↓ navigate the focused panel. Cmd is recognized through terminal key protocols that report the Super modifier; terminal support varies. F1–F3 remain direct-focus fallbacks.

The pane titles use **Navigation · F1**, **Conversation · F2** and **Inspector · F3**.

### Layout

- **120+ columns**: Navigation + Conversation + Inspector.
- **80–119 columns**: Navigation + Conversation, or Navigation + Inspector when F3 is focused.
- **Under 80 columns**: the focused pane only.

Pane widths use terminal **character columns**, not percentages. The top menu-information bar and context-only bottom hint bar each occupy one terminal row.

### Views

- Navigation: Spaces, Rooms, and a contextual Threads tab if the current room has threads.
- Selecting a Space opens Rooms filtered to that space; **← All Rooms** clears the filter.
- Conversation: Timeline and Composer are sibling regions. Enter opens/closes the Composer; Cmd/Ctrl+Enter sends and Shift+Enter inserts a newline. The Composer is hidden when closed.
- Timeline messages use the compact `[TIME][username]: [message]` format. Mock Matrix sender IDs are resolved through the local `USERS` profile table; a live client should populate this mapping from room member/profile state.
- Inspector: Details, Members and Pinned.

The MenuBar currently contains only the E2EE indicator (for mock encrypted rooms), the room name when Conversation is focused, and right-aligned global status. No dropdown menus are implemented.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

The macOS GitHub Actions workflow runs formatting, linting, tests and a release build, then uploads the executable as an artifact. The UI does not set terminal background colors; the terminal theme controls the background.

## Boundaries and next steps

This is a **working UI foundation**, not an SDK-connected client. It intentionally omits login, network synchronization, real encryption, persistence, message receipts, and a production text editor. The demo Composer uses character-based editing with basic cursor movement, line/document boundaries and Shift+Arrow selection; it should be upgraded for Unicode grapheme-aware editing, IME and bracketed paste before real messaging. Page navigation currently advances five list items; viewport-aware paging and variable-height Timeline scrolling should be implemented before production use.

Future work: define a typed Action Registry, swap mock state for a Service Facade and matrix-rust-sdk adapter, add resilient async state, and compare fixed vs dynamic Threads tabs.

License: GPL-3.0-only (see [LICENSE](LICENSE)).
