use crate::app::{
    App, ConversationView, InspectorView, MEMBERS, NavView, Pane, ROOMS, SPACES, display_name,
};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
};

const ACCENT: Color = Color::Rgb(134, 185, 255);
const MUTED: Color = Color::Rgb(130, 146, 165);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    Three,
    Two,
    One,
}

pub fn mode(width: u16) -> LayoutMode {
    if width >= 120 {
        LayoutMode::Three
    } else if width >= 80 {
        LayoutMode::Two
    } else {
        LayoutMode::One
    }
}

pub fn render(frame: &mut Frame, app: &App) {
    let outer = frame.area();
    if outer.height < 4 || outer.width < 15 {
        return;
    }
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(outer);
    render_menu(frame, rows[0], app);
    render_panels(frame, rows[1], app);
    render_hints(frame, rows[2], app);
}

fn render_menu(frame: &mut Frame, area: Rect, app: &App) {
    let right_width = area.width.min(26);
    let regions = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(0), Constraint::Length(right_width)])
        .split(area);
    let name = if app.pane == Pane::Conversation {
        let room = app.room();
        Line::from(vec![
            Span::styled(
                if room.encrypted { " 🔒 " } else { " " },
                Style::default().fg(ACCENT),
            ),
            Span::styled(room.name, Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(if app.active_thread.is_some() {
                "  · Thread"
            } else {
                ""
            }),
        ])
    } else {
        Line::raw("")
    };
    frame.render_widget(Paragraph::new(name), regions[0]);
    frame.render_widget(
        Paragraph::new("● Online  Verified  Mock")
            .alignment(ratatui::layout::Alignment::Right)
            .style(Style::default().fg(Color::Rgb(155, 200, 174))),
        regions[1],
    );
}

fn pane(frame: &mut Frame, area: Rect, name: &str, id: u8, focused: bool) -> Rect {
    let border = if focused {
        ACCENT
    } else {
        Color::Rgb(68, 82, 98)
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!(" {name} · F{id} "))
        .border_style(Style::default().fg(border));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
}

fn render_panels(frame: &mut Frame, area: Rect, app: &App) {
    match mode(area.width) {
        LayoutMode::Three => {
            let widths = [27, area.width.saturating_sub(27 + 29 + 2), 29];
            if widths[1] < 1 {
                return;
            }
            let left = Rect::new(area.x, area.y, widths[0], area.height);
            let center = Rect::new(area.x + 28, area.y, widths[1], area.height);
            let right = Rect::new(center.x + center.width + 1, area.y, widths[2], area.height);
            render_navigation(frame, left, app);
            render_conversation(frame, center, app);
            render_inspector(frame, right, app);
        }
        LayoutMode::Two => {
            let left = Rect::new(area.x, area.y, 27, area.height);
            let right = Rect::new(
                area.x + 28,
                area.y,
                area.width.saturating_sub(28),
                area.height,
            );
            render_navigation(frame, left, app);
            if app.pane == Pane::Inspector {
                render_inspector(frame, right, app);
            } else {
                render_conversation(frame, right, app);
            }
        }
        LayoutMode::One => match app.pane {
            Pane::Navigation => render_navigation(frame, area, app),
            Pane::Conversation => render_conversation(frame, area, app),
            Pane::Inspector => render_inspector(frame, area, app),
        },
    }
}

fn tabs<'a>(frame: &mut Frame, area: Rect, labels: impl Iterator<Item = (&'a str, bool)>) -> Rect {
    if area.height == 0 {
        return area;
    }
    let mut spans = Vec::new();
    for (label, active) in labels {
        spans.push(Span::styled(
            format!(" {label} "),
            Style::default()
                .fg(if active { ACCENT } else { MUTED })
                .add_modifier(if active {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        ));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)),
        Rect { height: 1, ..area },
    );
    Rect {
        y: area.y + 1,
        height: area.height.saturating_sub(1),
        ..area
    }
}

fn render_list(frame: &mut Frame, area: Rect, values: Vec<String>, selected: usize, focused: bool) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let items: Vec<ListItem> = values.into_iter().map(ListItem::new).collect();
    let list = List::new(items)
        .highlight_style(
            Style::default()
                .fg(if focused { ACCENT } else { MUTED })
                .add_modifier(if focused {
                    Modifier::BOLD | Modifier::UNDERLINED
                } else {
                    Modifier::empty()
                }),
        )
        .highlight_symbol(if focused { "▸ " } else { "  " });
    let mut state = ListState::default();
    if !list.is_empty() {
        state.select(Some(selected));
    }
    frame.render_stateful_widget(list, area, &mut state);
}

fn render_navigation(frame: &mut Frame, area: Rect, app: &App) {
    let inner = pane(frame, area, "Navigation", 1, app.pane == Pane::Navigation);
    let content = tabs(
        frame,
        inner,
        app.nav_views()
            .iter()
            .map(|v| (v.title(), *v == app.nav_view)),
    );
    let data = match app.nav_view {
        NavView::Spaces => SPACES.iter().map(|s| format!("◇ {s}")).collect(),
        NavView::Rooms => {
            let mut result = Vec::new();
            if app.room_filter.is_some() {
                result.push("← All Rooms".to_owned());
            }
            for index in app.visible_rooms() {
                let room = ROOMS[index];
                result.push(format!(
                    "{} # {}",
                    if index == app.active_room { "●" } else { " " },
                    room.name
                ));
            }
            result
        }
        NavView::Threads => {
            if app.has_threads() {
                vec!["↳ UI architecture".to_owned()]
            } else {
                Vec::new()
            }
        }
    };
    render_list(
        frame,
        content,
        data,
        app.nav_cursor[app.nav_index()],
        app.pane == Pane::Navigation,
    );
}

fn render_conversation(frame: &mut Frame, area: Rect, app: &App) {
    let show_composer = app.composer_visible() && area.height >= 8;
    let sections = if show_composer {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(5)])
            .split(area)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(0)])
            .split(area)
    };

    let timeline_focused =
        app.pane == Pane::Conversation && app.conversation_view == ConversationView::Timeline;
    let timeline_block = Block::default()
        .borders(Borders::ALL)
        .title(" Conversation · F2 ")
        .border_style(Style::default().fg(if timeline_focused || !show_composer {
            ACCENT
        } else {
            MUTED
        }));
    let timeline_inner = timeline_block.inner(sections[0]);
    frame.render_widget(timeline_block, sections[0]);

    let messages: Vec<ListItem> = app
        .messages_in_view()
        .iter()
        .map(|message| {
            let name = display_name(message.sender_id);
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("[{}][{}]: ", message.timestamp, name),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::raw(message.body.clone()),
            ]))
        })
        .collect();
    let timeline_list = List::new(messages)
        .highlight_style(
            Style::default()
                .fg(if timeline_focused { ACCENT } else { MUTED })
                .add_modifier(if timeline_focused {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        )
        .highlight_symbol(if timeline_focused { "▸ " } else { "  " });
    let mut timeline_state = ListState::default();
    if !timeline_list.is_empty() {
        timeline_state.select(Some(app.timeline_cursor));
    }
    frame.render_stateful_widget(timeline_list, timeline_inner, &mut timeline_state);

    if show_composer {
        let composer_focused =
            app.pane == Pane::Conversation && app.conversation_view == ConversationView::Composer;
        let composer_block = Block::default()
            .borders(Borders::ALL)
            .title(" Composer ")
            .border_style(Style::default().fg(if composer_focused { ACCENT } else { MUTED }));
        let composer_inner = composer_block.inner(sections[1]);
        frame.render_widget(composer_block, sections[1]);

        let selection = app
            .composer_selection
            .map(|anchor| anchor.min(app.composer_cursor)..anchor.max(app.composer_cursor));
        let mut lines = Vec::new();
        let mut spans = Vec::new();
        let mut cursor_drawn = false;
        for (index, ch) in app.composer.iter().enumerate() {
            if composer_focused && index == app.composer_cursor {
                spans.push(Span::styled("│", Style::default().fg(ACCENT)));
                cursor_drawn = true;
            }
            let selected = selection
                .as_ref()
                .is_some_and(|range| range.contains(&index));
            let style = if selected {
                Style::default().add_modifier(Modifier::REVERSED)
            } else {
                Style::default()
            };
            if *ch == '\n' {
                lines.push(Line::from(std::mem::take(&mut spans)));
            } else {
                spans.push(Span::styled(ch.to_string(), style));
            }
        }
        if composer_focused && !cursor_drawn {
            spans.push(Span::styled("│", Style::default().fg(ACCENT)));
        }
        lines.push(Line::from(spans));
        if app.composer.is_empty() {
            lines = vec![Line::from(Span::styled(
                "Write a message…",
                Style::default().fg(MUTED),
            ))];
        }
        frame.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: false }),
            composer_inner,
        );
    }
}

fn render_inspector(frame: &mut Frame, area: Rect, app: &App) {
    let inner = pane(frame, area, "Inspector", 3, app.pane == Pane::Inspector);
    let names = [
        InspectorView::Details,
        InspectorView::Members,
        InspectorView::Pinned,
    ];
    let content = tabs(
        frame,
        inner,
        names.iter().map(|v| (v.title(), *v == app.inspector_view)),
    );
    let values: Vec<String> = match app.inspector_view {
        InspectorView::Details => vec![
            format!("Room\n{}", app.room().name),
            format!("Topic\n{}", app.room().topic),
            format!(
                "Encryption\n{}",
                if app.room().encrypted {
                    "Enabled"
                } else {
                    "Disabled"
                }
            ),
            "Room version\n12".into(),
        ],
        InspectorView::Members => MEMBERS.iter().map(|s| s.to_string()).collect(),
        InspectorView::Pinned => {
            if app.has_threads() {
                vec!["UI architecture discussion".into()]
            } else {
                vec![]
            }
        }
    };
    render_list(
        frame,
        content,
        values,
        app.inspector_cursor[app.inspector_index()],
        app.pane == Pane::Inspector,
    );
}

fn render_hints(frame: &mut Frame, area: Rect, app: &App) {
    let hint = match app.pane {
        Pane::Navigation => " ←→ Panel   ↑↓ Navigate   Tab Switch tab   Enter Open",
        Pane::Conversation if app.conversation_view == ConversationView::Composer => {
            " Enter Close   Cmd/Ctrl+Enter Send   Shift+Enter Newline   Shift+Arrow Select"
        }
        Pane::Conversation => " ←→ Panel   ↑↓ Messages   Enter Compose   Tab (no Timeline tabs)",
        Pane::Inspector => " ←→ Panel   ↑↓ Navigate   Tab Switch tab   Enter Details",
    };
    frame.render_widget(
        Paragraph::new(hint).style(Style::default().fg(Color::Rgb(203, 213, 225))),
        area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn responsive_modes() {
        assert_eq!(mode(119), LayoutMode::Two);
        assert_eq!(mode(120), LayoutMode::Three);
        assert_eq!(mode(79), LayoutMode::One);
        assert_eq!(mode(80), LayoutMode::Two);
    }
}
