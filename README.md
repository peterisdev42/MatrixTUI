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

## Navigation

| Key | Behavior |
| --- | --- |
| F1 / F2 / F3 | Focus Navigation / Conversation / Inspector |
| Ctrl+← / Ctrl+→ | Move focus to previous / next pane (terminal-dependent fallback) |
| Ctrl+O | Cycle focused pane |
| Tab / Shift+Tab | Cycle views within focused pane |
| ↑ / ↓ | Move through list items |
| ← / → | Previous/next page (currently five items) |
| PageUp / PageDown | Alternative paging |
| Home / End | Start/end of loaded list |
| Enter | Activate selected item; in Composer, send mock message |
| R (Timeline) | Reply to focused message |
| Esc (Thread) | Return to room Timeline |
| Shift+Enter or Ctrl+J (Composer) | Insert newline (subject to terminal support) |

The pane titles use **Navigation · F1**, **Conversation · F2** and **Inspector · F3** in the top border. F1–F3 are the primary bindings. Ctrl+← / Ctrl+→ and Ctrl+O provide fallback pane switching. Ctrl+number shortcuts are intentionally not used because many terminal keyboard protocols do not report them reliably.

### Layout

- **120+ columns**: Navigation + Conversation + Inspector.
- **80–119 columns**: Navigation + Conversation, or Navigation + Inspector when F3 is focused.
- **Under 80 columns**: the focused pane only.

Pane widths use terminal **character columns**, not percentages. The top menu-information bar and context-only bottom hint bar each occupy one terminal row.

### Views

- Navigation: Spaces, Rooms, and a contextual Threads tab if the current room has threads.
- Selecting a Space opens Rooms filtered to that space; **← All Rooms** clears the filter.
- Conversation: Timeline and Composer are sibling views; Tab switches between them. The Composer is hidden when Timeline is focused and appears below it when Composer is focused.
- Timeline messages show the mapped display name on the left, message time on the right, and body on the following line. Mock Matrix sender IDs are resolved through the local `USERS` profile table; a live client should populate this mapping from room member/profile state.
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

This is a **working UI foundation**, not an SDK-connected client. It intentionally omits login, network synchronization, real encryption, persistence, message receipts, and a production text editor. The demo Composer uses character-based editing and should be upgraded for Unicode grapheme-aware editing, IME and bracketed paste before real messaging. Page navigation currently advances five list items; viewport-aware paging and variable-height Timeline scrolling should be implemented before production use.

Future work: define a typed Action Registry, swap mock state for a Service Facade and matrix-rust-sdk adapter, add resilient async state, and compare fixed vs dynamic Threads tabs.

License: GPL-3.0-only (see [LICENSE](LICENSE)).
