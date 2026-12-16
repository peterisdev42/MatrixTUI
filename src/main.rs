mod app;
mod ui;

use std::io;
use std::time::Duration;

use app::App;
use crossterm::event::{self, Event, KeyEventKind};

fn main() -> io::Result<()> {
    ratatui::run(|mut terminal| {
        let mut app = App::default();
        loop {
            terminal.draw(|frame| ui::render(frame, &app))?;
            if event::poll(Duration::from_millis(250))? {
                match event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => app.on_key(key),
                    Event::Resize(_, _) => {}
                    _ => {}
                }
            }
            if app.should_quit {
                return Ok(());
            }
        }
    })
}
