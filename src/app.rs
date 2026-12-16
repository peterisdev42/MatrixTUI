use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Navigation,
    Conversation,
    Inspector,
}

impl Pane {
    pub fn next(self) -> Self {
        match self {
            Self::Navigation => Self::Conversation,
            Self::Conversation => Self::Inspector,
            Self::Inspector => Self::Navigation,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavView {
    Spaces,
    Rooms,
    Threads,
}

impl NavView {
    pub fn title(self) -> &'static str {
        match self {
            Self::Spaces => "Spaces",
            Self::Rooms => "Rooms",
            Self::Threads => "Threads",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationView {
    Timeline,
    Composer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorView {
    Details,
    Members,
    Pinned,
}

impl InspectorView {
    pub fn title(self) -> &'static str {
        match self {
            Self::Details => "Details",
            Self::Members => "Members",
            Self::Pinned => "Pinned",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Room {
    pub id: &'static str,
    pub name: &'static str,
    pub space: &'static str,
    pub encrypted: bool,
    pub topic: &'static str,
}

pub const ROOMS: [Room; 6] = [
    Room {
        id: "general",
        name: "General",
        space: "WeMatrix",
        encrypted: true,
        topic: "General project discussion",
    },
    Room {
        id: "development",
        name: "Development",
        space: "WeMatrix",
        encrypted: true,
        topic: "Engineering discussion",
    },
    Room {
        id: "design",
        name: "Design",
        space: "WeMatrix",
        encrypted: true,
        topic: "UI and UX",
    },
    Room {
        id: "random",
        name: "Random",
        space: "WeMatrix",
        encrypted: false,
        topic: "Off-topic",
    },
    Room {
        id: "rust",
        name: "Rust",
        space: "Open Source",
        encrypted: false,
        topic: "Rust programming",
    },
    Room {
        id: "matrix",
        name: "Matrix",
        space: "Open Source",
        encrypted: false,
        topic: "Matrix protocol",
    },
];
pub const SPACES: [&str; 2] = ["WeMatrix", "Open Source"];
pub const MEMBERS: [(&str, Option<&str>); 5] = [
    ("Alice", Some("Admin")),
    ("Bob", Some("Moderator")),
    ("Charlie", None),
    ("You", None),
    ("Emma", None),
];

#[derive(Clone)]
pub struct Message {
    pub id: u64,
    pub sender_id: &'static str,
    pub timestamp: &'static str,
    pub body: String,
    pub thread: bool,
}

pub struct UserProfile {
    pub user_id: &'static str,
    pub display_name: &'static str,
}

pub const USERS: [UserProfile; 4] = [
    UserProfile {
        user_id: "@alice:matrix.test",
        display_name: "Alice",
    },
    UserProfile {
        user_id: "@bob:matrix.test",
        display_name: "Bob",
    },
    UserProfile {
        user_id: "@charlie:matrix.test",
        display_name: "Charlie",
    },
    UserProfile {
        user_id: "@you:matrix.test",
        display_name: "You",
    },
];

pub fn display_name(user_id: &str) -> &str {
    USERS
        .iter()
        .find(|user| user.user_id == user_id)
        .map(|user| user.display_name)
        .unwrap_or(user_id)
}

impl Message {
    fn new(
        id: u64,
        sender_id: &'static str,
        timestamp: &'static str,
        body: &str,
        thread: bool,
    ) -> Self {
        Self {
            id,
            sender_id,
            timestamp,
            body: body.to_owned(),
            thread,
        }
    }
}

pub struct App {
    pub should_quit: bool,
    pub pane: Pane,
    pub nav_view: NavView,
    pub conversation_view: ConversationView,
    pub inspector_view: InspectorView,
    pub nav_cursor: [usize; 3],
    pub inspector_cursor: [usize; 3],
    pub timeline_cursor: usize,
    pub room_filter: Option<&'static str>,
    pub active_room: usize,
    pub active_thread: Option<u64>,
    pub messages: Vec<Message>,
    pub thread_messages: Vec<Message>,
    pub composer: Vec<char>,
    pub composer_cursor: usize,
    pub composer_selection: Option<usize>,
    pub replying_to: Option<u64>,
    pub status: String,
    next_id: u64,
}

impl Default for App {
    fn default() -> Self {
        Self {
            should_quit: false,
            pane: Pane::Conversation,
            nav_view: NavView::Rooms,
            conversation_view: ConversationView::Timeline,
            inspector_view: InspectorView::Details,
            nav_cursor: [0, 0, 0],
            inspector_cursor: [0, 0, 0],
            timeline_cursor: 2,
            room_filter: None,
            active_room: 0,
            active_thread: None,
            messages: vec![
                Message::new(
                    1,
                    "@alice:matrix.test",
                    "09:41",
                    "Good morning, everyone!",
                    false,
                ),
                Message::new(
                    2,
                    "@bob:matrix.test",
                    "09:42",
                    "The new Matrix TUI is looking good.",
                    false,
                ),
                Message::new(
                    3,
                    "@alice:matrix.test",
                    "09:43",
                    "Let's discuss the UI architecture and keyboard navigation.",
                    true,
                ),
                Message::new(
                    4,
                    "@you:matrix.test",
                    "09:44",
                    "F1-F3 focus panes; Tab switches views.",
                    false,
                ),
                Message::new(
                    5,
                    "@charlie:matrix.test",
                    "09:45",
                    "How will the composer behave?",
                    false,
                ),
                Message::new(
                    6,
                    "@you:matrix.test",
                    "09:46",
                    "It is a sibling View of the Timeline.",
                    false,
                ),
            ],
            thread_messages: vec![
                Message::new(
                    101,
                    "@alice:matrix.test",
                    "09:47",
                    "Ratatui Block can render the fieldset legend.",
                    false,
                ),
                Message::new(
                    102,
                    "@bob:matrix.test",
                    "09:48",
                    "Use a middle dot between name and shortcut.",
                    false,
                ),
            ],
            composer: Vec::new(),
            composer_cursor: 0,
            composer_selection: None,
            replying_to: None,
            status: "Mock session · offline data".to_owned(),
            next_id: 1000,
        }
    }
}

impl App {
    pub fn room(&self) -> Room {
        ROOMS[self.active_room]
    }

    pub fn visible_rooms(&self) -> Vec<usize> {
        ROOMS
            .iter()
            .enumerate()
            .filter(|(_, room)| self.room_filter.is_none_or(|space| room.space == space))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn has_threads(&self) -> bool {
        self.active_room == 0 && self.messages.iter().any(|m| m.thread)
    }

    pub fn nav_views(&self) -> Vec<NavView> {
        let mut views = vec![NavView::Spaces, NavView::Rooms];
        if self.has_threads() {
            views.push(NavView::Threads);
        }
        views
    }

    pub fn messages_in_view(&self) -> &[Message] {
        if self.active_thread.is_some() {
            &self.thread_messages
        } else {
            &self.messages
        }
    }

    pub fn composer_visible(&self) -> bool {
        self.conversation_view == ConversationView::Composer
    }

    pub fn nav_index(&self) -> usize {
        match self.nav_view {
            NavView::Spaces => 0,
            NavView::Rooms => 1,
            NavView::Threads => 2,
        }
    }

    pub fn inspector_index(&self) -> usize {
        match self.inspector_view {
            InspectorView::Details => 0,
            InspectorView::Members => 1,
            InspectorView::Pinned => 2,
        }
    }

    pub fn item_count(&self) -> usize {
        match self.pane {
            Pane::Navigation => match self.nav_view {
                NavView::Spaces => SPACES.len(),
                NavView::Rooms => {
                    self.visible_rooms().len() + usize::from(self.room_filter.is_some())
                }
                NavView::Threads => usize::from(self.has_threads()),
            },
            Pane::Conversation => self.messages_in_view().len(),
            Pane::Inspector => match self.inspector_view {
                InspectorView::Details => 4,
                InspectorView::Members => MEMBERS.len(),
                InspectorView::Pinned => usize::from(self.has_threads()),
            },
        }
    }

    fn current_cursor(&self) -> usize {
        match self.pane {
            Pane::Navigation => self.nav_cursor[self.nav_index()],
            Pane::Conversation => self.timeline_cursor,
            Pane::Inspector => self.inspector_cursor[self.inspector_index()],
        }
    }

    fn set_cursor(&mut self, i: usize) {
        match self.pane {
            Pane::Navigation => self.nav_cursor[self.nav_index()] = i,
            Pane::Conversation => self.timeline_cursor = i,
            Pane::Inspector => self.inspector_cursor[self.inspector_index()] = i,
        }
    }

    fn move_cursor(&mut self, distance: isize) {
        let len = self.item_count();
        if len == 0 {
            return;
        }
        let next = self
            .current_cursor()
            .saturating_add_signed(distance)
            .min(len - 1);
        self.set_cursor(next);
    }

    fn change_view(&mut self, backwards: bool) {
        match self.pane {
            Pane::Navigation => {
                let views = self.nav_views();
                let old = views.iter().position(|v| *v == self.nav_view).unwrap_or(0);
                self.nav_view =
                    views[(old + if backwards { views.len() - 1 } else { 1 }) % views.len()];
            }
            Pane::Conversation => {}
            Pane::Inspector => {
                self.inspector_view = match (self.inspector_view, backwards) {
                    (InspectorView::Details, false) | (InspectorView::Pinned, true) => {
                        InspectorView::Members
                    }
                    (InspectorView::Members, false) | (InspectorView::Details, true) => {
                        InspectorView::Pinned
                    }
                    _ => InspectorView::Details,
                }
            }
        }
    }

    fn activate(&mut self) {
        match self.pane {
            Pane::Navigation => match self.nav_view {
                NavView::Spaces => {
                    if let Some(space) = SPACES.get(self.nav_cursor[0]) {
                        self.room_filter = Some(space);
                        self.nav_view = NavView::Rooms;
                        self.nav_cursor[1] = 0;
                        self.status = format!("Room filter: {space}");
                    }
                }
                NavView::Rooms => {
                    let index = self.nav_cursor[1];
                    if self.room_filter.is_some() && index == 0 {
                        self.room_filter = None;
                        self.nav_cursor[1] = 0;
                        self.status = "Showing all rooms".into();
                        return;
                    }
                    let visible = self.visible_rooms();
                    let adjusted = index.saturating_sub(usize::from(self.room_filter.is_some()));
                    if let Some(room_index) = visible.get(adjusted) {
                        self.active_room = *room_index;
                        self.active_thread = None;
                        self.timeline_cursor = 0;
                        self.status = format!("Opened #{} ({})", self.room().name, self.room().id);
                    }
                    if !self.has_threads() && self.nav_view == NavView::Threads {
                        self.nav_view = NavView::Rooms;
                    }
                }
                NavView::Threads => self.open_thread(),
            },
            Pane::Conversation => {
                if self.conversation_view == ConversationView::Composer {
                    self.close_composer();
                } else {
                    self.open_composer();
                }
            }
            Pane::Inspector => {
                self.status = format!("Inspector: {}", self.inspector_view.title());
            }
        }
    }

    fn open_thread(&mut self) {
        if self.has_threads() {
            self.active_thread = Some(3);
            self.pane = Pane::Conversation;
            self.conversation_view = ConversationView::Timeline;
            self.timeline_cursor = 0;
            self.status = "Opened thread".into();
        }
    }

    fn reply_to_current(&mut self) {
        if let Some((id, author)) = self
            .messages_in_view()
            .get(self.timeline_cursor)
            .map(|message| (message.id, display_name(message.sender_id)))
        {
            self.replying_to = Some(id);
            self.pane = Pane::Conversation;
            self.conversation_view = ConversationView::Composer;
            self.status = format!("Replying to {author}");
        }
    }

    fn open_composer(&mut self) {
        self.conversation_view = ConversationView::Composer;
        self.composer_cursor = self.composer.len();
        self.composer_selection = None;
        self.status = "Composer opened".into();
    }

    fn close_composer(&mut self) {
        self.conversation_view = ConversationView::Timeline;
        self.composer_selection = None;
        self.status = "Composer closed".into();
    }

    fn send_message(&mut self) {
        let text: String = self.composer.iter().collect();
        if text.trim().is_empty() {
            self.close_composer();
            return;
        }
        let msg = Message {
            id: self.next_id,
            sender_id: "@you:matrix.test",
            timestamp: "now",
            body: text,
            thread: false,
        };
        self.next_id += 1;
        if self.active_thread.is_some() {
            self.thread_messages.push(msg);
            self.timeline_cursor = self.thread_messages.len() - 1;
        } else {
            self.messages.push(msg);
            self.timeline_cursor = self.messages.len() - 1;
        }
        self.composer.clear();
        self.composer_cursor = 0;
        self.composer_selection = None;
        self.replying_to = None;
        self.close_composer();
        self.status = "Message sent locally (mock only)".into();
    }

    fn selection_range(&self) -> Option<std::ops::Range<usize>> {
        self.composer_selection
            .map(|anchor| anchor.min(self.composer_cursor)..anchor.max(self.composer_cursor))
            .filter(|range| !range.is_empty())
    }

    fn delete_selection(&mut self) -> bool {
        if let Some(range) = self.selection_range() {
            self.composer.drain(range.clone());
            self.composer_cursor = range.start;
            self.composer_selection = None;
            true
        } else {
            false
        }
    }

    fn move_composer_cursor(&mut self, next: usize, selecting: bool) {
        if selecting {
            if self.composer_selection.is_none() {
                self.composer_selection = Some(self.composer_cursor);
            }
        } else {
            self.composer_selection = None;
        }
        self.composer_cursor = next.min(self.composer.len());
    }

    fn line_start(&self, cursor: usize) -> usize {
        self.composer[..cursor]
            .iter()
            .rposition(|ch| *ch == '\n')
            .map_or(0, |index| index + 1)
    }

    fn line_end(&self, cursor: usize) -> usize {
        cursor
            + self.composer[cursor..]
                .iter()
                .position(|ch| *ch == '\n')
                .unwrap_or(self.composer.len() - cursor)
    }

    fn vertical_cursor(&self, cursor: usize, down: bool) -> usize {
        let start = self.line_start(cursor);
        let column = cursor - start;
        if down {
            let end = self.line_end(cursor);
            if end == self.composer.len() {
                return cursor;
            }
            let next_start = end + 1;
            let next_end = self.line_end(next_start);
            next_start + column.min(next_end - next_start)
        } else {
            if start == 0 {
                return cursor;
            }
            let previous_end = start - 1;
            let previous_start = self.line_start(previous_end);
            previous_start + column.min(previous_end - previous_start)
        }
    }

    fn edit_composer(&mut self, key: KeyEvent) {
        let mods = key.modifiers;
        let command = mods.intersects(KeyModifiers::CONTROL | KeyModifiers::SUPER);
        let selecting = mods.contains(KeyModifiers::SHIFT);

        if key.code == KeyCode::Enter {
            if selecting {
                self.insert_char('\n');
            } else if command {
                self.send_message();
            } else {
                self.close_composer();
            }
            return;
        }

        let next = match key.code {
            KeyCode::Left if command => Some(self.line_start(self.composer_cursor)),
            KeyCode::Right if command => Some(self.line_end(self.composer_cursor)),
            KeyCode::Up if command => Some(0),
            KeyCode::Down if command => Some(self.composer.len()),
            KeyCode::Left => Some(self.composer_cursor.saturating_sub(1)),
            KeyCode::Right => Some((self.composer_cursor + 1).min(self.composer.len())),
            KeyCode::Up => Some(self.vertical_cursor(self.composer_cursor, false)),
            KeyCode::Down => Some(self.vertical_cursor(self.composer_cursor, true)),
            KeyCode::Home => Some(self.line_start(self.composer_cursor)),
            KeyCode::End => Some(self.line_end(self.composer_cursor)),
            _ => None,
        };
        if let Some(next) = next {
            self.move_composer_cursor(next, selecting);
            return;
        }

        match key.code {
            KeyCode::Char(ch)
                if !mods.intersects(
                    KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER,
                ) =>
            {
                self.insert_char(ch);
            }
            KeyCode::Backspace => {
                if !self.delete_selection() && self.composer_cursor > 0 {
                    self.composer_cursor -= 1;
                    self.composer.remove(self.composer_cursor);
                }
            }
            KeyCode::Delete => {
                if !self.delete_selection() && self.composer_cursor < self.composer.len() {
                    self.composer.remove(self.composer_cursor);
                }
            }
            KeyCode::Esc => self.close_composer(),
            _ => {}
        }
    }

    fn insert_char(&mut self, c: char) {
        self.delete_selection();
        self.composer.insert(self.composer_cursor, c);
        self.composer_cursor += 1;
        self.composer_selection = None;
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        if self.pane == Pane::Conversation && self.composer_visible() {
            // Editing owns the horizontal arrows; Ctrl/Cmd+arrows provide editor boundaries.
            if key.code == KeyCode::Enter
                || key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::SUPER)
                || matches!(
                    key.code,
                    KeyCode::Left
                        | KeyCode::Right
                        | KeyCode::Up
                        | KeyCode::Down
                        | KeyCode::Home
                        | KeyCode::End
                        | KeyCode::Backspace
                        | KeyCode::Delete
                        | KeyCode::Esc
                        | KeyCode::Char(_)
                )
            {
                self.edit_composer(key);
                return;
            }
        }

        match (key.code, key.modifiers) {
            (KeyCode::F(1), _) => self.pane = Pane::Navigation,
            (KeyCode::F(2), _) => self.pane = Pane::Conversation,
            (KeyCode::F(3), _) => self.pane = Pane::Inspector,
            (KeyCode::Left, _) => {
                self.pane = match self.pane {
                    Pane::Navigation => Pane::Inspector,
                    Pane::Conversation => Pane::Navigation,
                    Pane::Inspector => Pane::Conversation,
                };
            }
            (KeyCode::Right, _) => self.pane = self.pane.next(),
            (KeyCode::Tab, _) => self.change_view(false),
            (KeyCode::BackTab, _) => self.change_view(true),
            (KeyCode::Char('c'), mods) if mods.contains(KeyModifiers::CONTROL) => {
                self.should_quit = true;
            }
            _ => match key.code {
                KeyCode::Char('q') => self.should_quit = true,
                KeyCode::Up => self.move_cursor(-1),
                KeyCode::Down => self.move_cursor(1),
                KeyCode::PageUp => self.move_cursor(-5),
                KeyCode::PageDown => self.move_cursor(5),
                KeyCode::Home => self.set_cursor(0),
                KeyCode::End => self.set_cursor(self.item_count().saturating_sub(1)),
                KeyCode::Enter => self.activate(),
                KeyCode::Esc if self.active_thread.is_some() => {
                    self.active_thread = None;
                    self.timeline_cursor = 2;
                    self.status = "Back to room timeline".into();
                }
                KeyCode::Char('r') if self.pane == Pane::Conversation => self.reply_to_current(),
                _ => {}
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spaces_filter_rooms_without_activating_a_room() {
        let mut app = App {
            pane: Pane::Navigation,
            nav_view: NavView::Spaces,
            ..App::default()
        };
        app.activate();
        assert_eq!(app.room_filter, Some("WeMatrix"));
        assert_eq!(app.nav_view, NavView::Rooms);
        assert_eq!(app.active_room, 0);
        assert_eq!(app.item_count(), 5);
        app.activate();
        assert!(app.room_filter.is_none());
    }
    #[test]
    fn thread_tab_is_contextual() {
        let mut app = App::default();
        assert_eq!(app.nav_views().len(), 3);
        app.active_room = 1;
        assert_eq!(app.nav_views().len(), 2);
    }

    #[test]
    fn plain_arrows_cycle_panes_and_vertical_arrows_navigate_items() {
        let mut app = App::default();
        app.on_key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
        assert_eq!(app.pane, Pane::Navigation);
        let before = app.nav_cursor[app.nav_index()];
        app.on_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        assert_eq!(app.nav_cursor[app.nav_index()], before + 1);
        app.on_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
        assert_eq!(app.pane, Pane::Conversation);
    }

    #[test]
    fn tab_changes_panel_tabs_but_not_composer_visibility() {
        let mut app = App::default();
        app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(app.composer_visible());
        app.on_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert!(app.composer_visible());
        app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(!app.composer_visible());
    }

    #[test]
    fn command_enter_sends_and_shift_enter_inserts_newline() {
        let mut app = App::default();
        app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        app.insert_char('a');
        app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT));
        app.insert_char('b');
        assert_eq!(app.composer.iter().collect::<String>(), "a\nb");
        app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL));
        assert!(!app.composer_visible());
        assert_eq!(app.messages.last().unwrap().body, "a\nb");
    }

    #[test]
    fn shift_arrows_select_and_delete_text() {
        let mut app = App::default();
        app.open_composer();
        for ch in "hello".chars() {
            app.insert_char(ch);
        }
        app.on_key(KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT));
        app.on_key(KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT));
        assert_eq!(app.selection_range(), Some(3..5));
        app.on_key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
        assert_eq!(app.composer.iter().collect::<String>(), "hel");
        assert_eq!(app.composer_cursor, 3);
    }

    #[test]
    fn command_arrows_move_to_line_and_document_boundaries() {
        let mut app = App::default();
        app.open_composer();
        app.composer = "abc\ndef".chars().collect();
        app.composer_cursor = app.composer.len();
        app.on_key(KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL));
        assert_eq!(app.composer_cursor, 4);
        app.on_key(KeyEvent::new(KeyCode::Up, KeyModifiers::CONTROL));
        assert_eq!(app.composer_cursor, 0);
        app.on_key(KeyEvent::new(KeyCode::Down, KeyModifiers::CONTROL));
        assert_eq!(app.composer_cursor, 7);
    }

    #[test]
    fn sender_ids_resolve_to_display_names() {
        assert_eq!(display_name("@alice:matrix.test"), "Alice");
        assert_eq!(display_name("@unknown:matrix.test"), "@unknown:matrix.test");
    }

    #[test]
    fn composer_visibility_tracks_explicit_open_state() {
        let mut app = App::default();
        assert!(!app.composer_visible());
        app.open_composer();
        assert!(app.composer_visible());
        app.close_composer();
        app.insert_char('a');
        assert!(!app.composer_visible());
    }
}
