mod app;
mod components;
mod event;
mod input;
mod ui;
mod utils;

use std::io;

use anyhow::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;

use app::App;
use event::{AppEvent, create_channel, spawn_input_thread, spawn_tick_thread};

fn main() -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = ratatui::Terminal::new(backend)?;

    let result = run(&mut terminal);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(e) = result {
        eprintln!("Error: {}", e);
    }

    Ok(())
}

fn run(terminal: &mut ratatui::Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let working_dir = std::env::current_dir()?;
    let mut app = App::new(working_dir.clone())?;

    let (tx, rx) = create_channel();

    // Spawn background threads
    spawn_input_thread(tx.clone());
    spawn_tick_thread(tx.clone());
    app.terminal.spawn_reader(tx.clone())?;

    // Spawn file watcher
    let _watcher = utils::watcher::spawn_watcher(&working_dir, tx.clone());

    // Load git file statuses for tree
    let git_statuses = utils::git::get_file_statuses(&working_dir);
    app.file_tree.update_git_status(&git_statuses);

    // Main event loop
    loop {
        // Render
        terminal.draw(|frame| {
            ui::render(frame, &mut app);
        })?;

        if !app.running {
            break;
        }

        // Process events
        match rx.recv() {
            Ok(event) => {
                process_event(&mut app, event, &tx);
                // Drain any additional events
                while let Ok(event) = rx.try_recv() {
                    process_event(&mut app, event, &tx);
                }
            }
            Err(_) => break,
        }
    }

    Ok(())
}

fn process_event(
    app: &mut App,
    event: AppEvent,
    tx: &crossbeam_channel::Sender<AppEvent>,
) {
    match event {
        AppEvent::Input(ev) => {
            input::handler::handle_event(app, ev, tx);
        }
        AppEvent::TerminalOutput(id, data) => {
            app.terminal.process_output(id, &data);
        }
        AppEvent::Tick => {}
        AppEvent::FileChanged(_paths) => {
            app.file_tree.refresh();
            let git_statuses = utils::git::get_file_statuses(&app.working_dir);
            app.file_tree.update_git_status(&git_statuses);
            app.git_status.refresh(&app.working_dir);
        }
        AppEvent::SearchResult(results) => {
            app.search.add_results(results);
        }
        AppEvent::SearchComplete => {
            app.search.search_complete();
        }
        AppEvent::TerminalExited(id) => {
            app.terminal.mark_exited(id);
        }
    }
}
