use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::Result;
use crossbeam_channel::Sender;
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};

use crate::event::AppEvent;

pub struct TerminalInstance {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    pub parser: Arc<Mutex<vt100::Parser>>,
    pub size: (u16, u16),
    pub exited: bool,
    pub id: usize,
    pub title: String,
}

impl TerminalInstance {
    pub fn new(working_dir: &Path, id: usize) -> Result<Self> {
        let pty_system = native_pty_system();

        let initial_size = PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        };

        let pair = pty_system.openpty(initial_size)?;

        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
        let mut cmd = CommandBuilder::new(&shell);
        cmd.cwd(working_dir);
        cmd.env("TERM", "xterm-256color");

        let _child = pair.slave.spawn_command(cmd)?;
        drop(pair.slave);

        let writer = pair.master.take_writer()?;
        let parser = Arc::new(Mutex::new(vt100::Parser::new(
            initial_size.rows,
            initial_size.cols,
            0,
        )));

        Ok(Self {
            master: pair.master,
            writer,
            parser,
            size: (initial_size.cols, initial_size.rows),
            exited: false,
            id,
            title: format!("Terminal {}", id + 1),
        })
    }

    pub fn spawn_reader(&self, tx: Sender<AppEvent>) -> Result<()> {
        let mut reader = self.master.try_clone_reader()?;
        let id = self.id;
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => {
                        let _ = tx.send(AppEvent::TerminalExited(id));
                        break;
                    }
                    Ok(n) => {
                        let data = buf[..n].to_vec();
                        if tx.send(AppEvent::TerminalOutput(id, data)).is_err() {
                            break;
                        }
                    }
                    Err(_) => {
                        let _ = tx.send(AppEvent::TerminalExited(id));
                        break;
                    }
                }
            }
        });
        Ok(())
    }

    pub fn process_output(&self, data: &[u8]) {
        if let Ok(mut parser) = self.parser.lock() {
            parser.process(data);
        }
    }

    pub fn write_input(&mut self, data: &[u8]) {
        let _ = self.writer.write_all(data);
        let _ = self.writer.flush();
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        if cols == 0 || rows == 0 {
            return;
        }
        if (cols, rows) == self.size {
            return;
        }
        self.size = (cols, rows);
        let _ = self.master.resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        });
        if let Ok(mut parser) = self.parser.lock() {
            parser.set_size(rows, cols);
        }
    }
}

pub struct Terminal {
    pub tabs: Vec<TerminalInstance>,
    pub active_tab: usize,
    next_id: usize,
    working_dir: PathBuf,
}

impl Terminal {
    pub fn new(working_dir: &Path) -> Result<Self> {
        let instance = TerminalInstance::new(working_dir, 0)?;
        Ok(Self {
            tabs: vec![instance],
            active_tab: 0,
            next_id: 1,
            working_dir: working_dir.to_path_buf(),
        })
    }

    pub fn spawn_reader(&self, tx: Sender<AppEvent>) -> Result<()> {
        for tab in &self.tabs {
            tab.spawn_reader(tx.clone())?;
        }
        Ok(())
    }

    pub fn active(&self) -> &TerminalInstance {
        &self.tabs[self.active_tab]
    }

    pub fn active_mut(&mut self) -> &mut TerminalInstance {
        &mut self.tabs[self.active_tab]
    }

    pub fn process_output(&self, id: usize, data: &[u8]) {
        if let Some(tab) = self.tabs.iter().find(|t| t.id == id) {
            tab.process_output(data);
        }
    }

    pub fn write_input(&mut self, data: &[u8]) {
        self.active_mut().write_input(data);
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        // Resize all tabs so they're ready when switched to
        for tab in &mut self.tabs {
            tab.resize(cols, rows);
        }
    }

    pub fn mark_exited(&mut self, id: usize) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.exited = true;
        }
    }

    pub fn is_active_exited(&self) -> bool {
        self.active().exited
    }

    pub fn new_tab(&mut self, tx: &Sender<AppEvent>) -> Result<()> {
        let id = self.next_id;
        self.next_id += 1;
        let instance = TerminalInstance::new(&self.working_dir, id)?;
        instance.spawn_reader(tx.clone())?;
        self.tabs.push(instance);
        self.active_tab = self.tabs.len() - 1;
        Ok(())
    }

    pub fn close_tab(&mut self, index: usize) {
        if self.tabs.len() <= 1 {
            return; // Don't close the last tab
        }
        self.tabs.remove(index);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
    }

    pub fn next_tab(&mut self) {
        if !self.tabs.is_empty() {
            self.active_tab = (self.active_tab + 1) % self.tabs.len();
        }
    }

    pub fn prev_tab(&mut self) {
        if !self.tabs.is_empty() {
            self.active_tab = if self.active_tab == 0 {
                self.tabs.len() - 1
            } else {
                self.active_tab - 1
            };
        }
    }

    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }
}
