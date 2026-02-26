use std::path::PathBuf;
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender};
use crossterm::event::{self, Event as CrosstermEvent};

use crate::components::search::SearchResult;

#[derive(Debug)]
pub enum AppEvent {
    Input(CrosstermEvent),
    TerminalOutput(usize, Vec<u8>), // (terminal_id, data)
    Tick,
    FileChanged(Vec<PathBuf>),
    SearchResult(Vec<SearchResult>),
    SearchComplete,
    TerminalExited(usize), // terminal_id
}

pub fn spawn_input_thread(tx: Sender<AppEvent>) {
    std::thread::spawn(move || {
        loop {
            match event::poll(Duration::from_millis(50)) {
                Ok(true) => {
                    if let Ok(ev) = event::read() {
                        if tx.send(AppEvent::Input(ev)).is_err() {
                            break;
                        }
                    }
                }
                Ok(false) => {}
                Err(_) => break,
            }
        }
    });
}

pub fn spawn_tick_thread(tx: Sender<AppEvent>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(50));
        if tx.send(AppEvent::Tick).is_err() {
            break;
        }
    });
}

pub fn create_channel() -> (Sender<AppEvent>, Receiver<AppEvent>) {
    crossbeam_channel::unbounded()
}
