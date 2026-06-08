use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, Event, KeyEventKind};

mod app;
mod events;
mod generator;
mod metadata;
mod model;
mod terminal;
mod ui;

use app::App;
use events::{handle_editing_key, handle_normal_key};
use terminal::{Tui, restore_terminal, setup_terminal};

fn main() -> Result<()> {
    let mut terminal = setup_terminal()?;
    let mut app = App::new();

    let result = run_app(&mut terminal, &mut app);
    restore_terminal(&mut terminal)?;

    result
}

fn run_app(terminal: &mut Tui, app: &mut App) -> Result<()> {
    while !app.should_quit {
        terminal.draw(|frame| ui::draw(frame, app))?;

        if !event::poll(Duration::from_millis(120))? {
            continue;
        }

        let Event::Key(key) = event::read()? else {
            continue;
        };

        if key.kind != KeyEventKind::Press && key.kind != KeyEventKind::Repeat {
            continue;
        }

        if app.editing.is_some() {
            handle_editing_key(app, key);
        } else {
            handle_normal_key(app, key);
        }
    }

    Ok(())
}
