# Agent instructions

- Project: MatrixTUI, a Rust 2024 / Ratatui application.
- macOS is the baseline. Use macOS GitHub Actions; do not add Linux CI without an explicit decision.
- Preserve the menu bar (one row), Fieldset-like pane borders (`Navigation · F1`, `Conversation · F2`, `Inspector · F3`) and context-only hint bar.
- F1/F2/F3 focus panes. Tab/Shift+Tab change a View *inside the active pane*. Timeline and Composer are sibling Views, even though they are vertically stacked when both visible.
- Navigation owns Spaces, Rooms and Threads. Inspector must not control the central Timeline directly.
- Selecting a Space filters Rooms; the first `All Rooms` row clears that filter.
- Arrow keys navigate lists; PageUp/PageDown, Home/End are additional list navigation commands. Do not impose list navigation on an active text editor.
- Focus is separate from activation. Merely changing list cursor must not switch the active room.
- Adapt layout to terminal column widths: 3 panes, 2 panes (Navigation + focused right pane), 1 focused pane.
- No Matrix SDK, homeserver calls, or real E2EE until a separately specified integration stage. Keep mock data explicitly labeled.
- Keep behavior and rendering separate. Prefer state-derived visibility to independent boolean flags.
- Run `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` before claiming acceptance. If they cannot be run, report the limitation.
