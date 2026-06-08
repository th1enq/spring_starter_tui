use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{app::App, generator::generate_project, model::Step};

pub fn handle_editing_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.cancel_edit(),
        KeyCode::Enter => app.commit_edit(),
        KeyCode::Backspace => {
            app.input.pop();
        }
        KeyCode::Char(c) if key.modifiers != KeyModifiers::CONTROL => app.input.push(c),
        _ => {}
    }
}

pub fn handle_normal_key(app: &mut App, key: KeyEvent) {
    if app.confirming {
        handle_confirm_key(app, key);
        return;
    }

    if app.step == Step::Dependencies && app.filter_active {
        handle_filter_key(app, key);
        return;
    }

    match key.code {
        KeyCode::Esc if app.step == Step::Dependencies && !app.dependency_filter.is_empty() => {
            app.clear_filter();
        }
        KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
        KeyCode::Char('g') => app.confirming = true,
        KeyCode::Char('u') => app.previous_step(),
        KeyCode::Tab | KeyCode::Char('n') => app.next_step(),
        KeyCode::BackTab | KeyCode::Char('p') => app.previous_step(),
        KeyCode::Up | KeyCode::Char('k') => app.move_up(),
        KeyCode::Down | KeyCode::Char('j') => app.move_down(),
        KeyCode::Left | KeyCode::Char('h') => app.previous_option(),
        KeyCode::Right | KeyCode::Char('l') => app.next_option(),
        KeyCode::Enter
            if matches!(
                app.step,
                Step::Language | Step::Build | Step::Java | Step::Packaging | Step::Metadata
            ) =>
        {
            app.select_current()
        }
        KeyCode::Enter => app.select_current(),
        KeyCode::Char('i') if app.step == Step::Metadata => app.begin_edit(),
        KeyCode::Char(' ') if app.step == Step::Dependencies => app.toggle_dependency(),
        KeyCode::Char('/') if app.step == Step::Dependencies => {
            app.filter_active = true;
            app.status.clear();
        }
        _ => {}
    }
}

fn handle_confirm_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char('g') | KeyCode::Enter | KeyCode::Char('y') => {
            app.confirming = false;
            match generate_project(app) {
                Ok(path) => {
                    app.status = format!("Generated project at {}", path.display());
                    app.should_quit = true;
                }
                Err(error) => app.status = format!("Generate failed: {error:#}"),
            }
        }
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('n') => {
            app.confirming = false;
        }
        _ => {}
    }
}

fn handle_filter_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') => app.filter_active = false,
        KeyCode::Backspace => app.backspace_filter(),
        KeyCode::Char('u') if key.modifiers == KeyModifiers::CONTROL => app.clear_filter(),
        KeyCode::Char(c) if key.modifiers != KeyModifiers::CONTROL => app.update_filter(c),
        _ => {}
    }
    app.clamp_dependency_cursor();
}
