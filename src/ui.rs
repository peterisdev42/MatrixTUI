use crate::app::{
    App, ConversationView, InspectorView, MEMBERS, NavView, Pane, ROOMS, SPACES, display_name,
};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, HighlightSpacing, List, ListItem, ListState, Paragraph, Wrap},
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

fn three_panel_widths(width: u16) -> [u16; 3] {
    let available = width.saturating_sub(2);
    let side = (u32::from(available) * 28 / 100) as u16;
    [side, available - side * 2, side]
}

fn two_panel_widths(width: u16) -> [u16; 2] {
    let available = width.saturating_sub(1);
    let left = (u32::from(available) * 40 / 100) as u16;
    [left, available - left]
}

fn render_panels(frame: &mut Frame, area: Rect, app: &App) {
    match mode(area.width) {
        LayoutMode::Three => {
            let widths = three_panel_widths(area.width);
            if widths[1] < 1 {
                return;
            }
            let left = Rect::new(area.x, area.y, widths[0], area.height);
            let center = Rect::new(area.x + widths[0] + 1, area.y, widths[1], area.height);
            let right = Rect::new(center.x + center.width + 1, area.y, widths[2], area.height);
            render_navigation(frame, left, app);
            render_conversation(frame, center, app);
            render_inspector(frame, right, app);
        }
        LayoutMode::Two => {
            let widths = two_panel_widths(area.width);
            let left = Rect::new(area.x, area.y, widths[0], area.height);
            let right = Rect::new(area.x + widths[0] + 1, area.y, widths[1], area.height);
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
        .highlight_spacing(HighlightSpacing::Always)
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
        .highlight_spacing(HighlightSpacing::Always)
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

fn member_row(name: &str, role: Option<&str>, width: usize) -> String {
    let Some(role) = role else {
        return name.to_owned();
    };
    let role_width = Line::raw(role).width();
    if width <= role_width + 1 {
        return name.to_owned();
    }
    let name_limit = width - role_width - 1;
    let mut label = String::new();
    let mut label_width = 0;
    for ch in name.chars() {
        let ch_width = Span::raw(ch.to_string()).width();
        if label_width + ch_width > name_limit {
            break;
        }
        label.push(ch);
        label_width += ch_width;
    }
    let padding = width - role_width - label_width;
    format!("{label}{}{role}", " ".repeat(padding))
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
        InspectorView::Members => MEMBERS
            .iter()
            .map(|&(name, role)| {
                member_row(name, role, usize::from(content.width.saturating_sub(2)))
            })
            .collect(),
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
    fn panel_widths_scale_with_terminal_size() {
        assert_eq!(three_panel_widths(120), [33, 52, 33]);
        assert_eq!(three_panel_widths(200), [55, 88, 55]);
        assert_eq!(two_panel_widths(80), [31, 48]);
        assert_eq!(two_panel_widths(119), [47, 71]);
    }

    #[test]
    fn members_align_roles_and_omit_default_role() {
        assert_eq!(
            member_row("Alice", Some("Admin"), 20),
            "Alice          Admin"
        );
        assert_eq!(
            member_row("Bob", Some("Moderator"), 20),
            "Bob        Moderator"
        );
        assert_eq!(member_row("Charlie", None, 20), "Charlie");
        assert_eq!(member_row("用户", Some("Admin"), 12), "用户   Admin");
        assert_eq!(member_row("Long Name", Some("Admin"), 10), "Long Admin");
    }

    #[test]
    fn responsive_modes() {
        assert_eq!(mode(119), LayoutMode::Two);
        assert_eq!(mode(120), LayoutMode::Three);
        assert_eq!(mode(79), LayoutMode::One);
        assert_eq!(mode(80), LayoutMode::Two);
    }
}
