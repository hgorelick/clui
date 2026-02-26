use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use tui_textarea::TextArea;

pub struct EditorManager {
    pub textarea: Option<TextArea<'static>>,
    pub file_path: Option<PathBuf>,
    pub modified: bool,
    pub command_mode: bool,
    pub command_buffer: String,
}

impl EditorManager {
    pub fn new() -> Self {
        Self {
            textarea: None,
            file_path: None,
            modified: false,
            command_mode: false,
            command_buffer: String::new(),
        }
    }

    pub fn is_open(&self) -> bool {
        self.textarea.is_some()
    }

    pub fn open_file(&mut self, path: PathBuf) -> Result<()> {
        let content = fs::read_to_string(&path)?;
        let lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
        let lines = if lines.is_empty() {
            vec![String::new()]
        } else {
            lines
        };

        let mut textarea = TextArea::new(lines);
        textarea.set_line_number_style(
            ratatui::style::Style::default().fg(ratatui::style::Color::DarkGray),
        );
        textarea.set_cursor_line_style(
            ratatui::style::Style::default()
                .bg(ratatui::style::Color::Rgb(40, 40, 40)),
        );

        self.textarea = Some(textarea);
        self.file_path = Some(path);
        self.modified = false;
        self.command_mode = false;
        self.command_buffer.clear();
        Ok(())
    }

    pub fn open_file_at_line(&mut self, path: PathBuf, line: usize) -> Result<()> {
        self.open_file(path)?;
        if let Some(ta) = &mut self.textarea {
            let target = if line > 0 { line - 1 } else { 0 };
            // Move cursor to the target line
            for _ in 0..target {
                ta.move_cursor(tui_textarea::CursorMove::Down);
            }
        }
        Ok(())
    }

    pub fn close(&mut self) {
        self.textarea = None;
        self.file_path = None;
        self.modified = false;
        self.command_mode = false;
        self.command_buffer.clear();
    }

    pub fn save(&mut self) -> Result<()> {
        if let (Some(ta), Some(path)) = (&self.textarea, &self.file_path) {
            let content = ta.lines().join("\n");
            fs::write(path, content + "\n")?;
            self.modified = false;
        }
        Ok(())
    }

    pub fn handle_command(&mut self) -> EditorCommand {
        let cmd = self.command_buffer.trim().to_string();
        self.command_mode = false;
        self.command_buffer.clear();

        match cmd.as_str() {
            "w" => {
                let _ = self.save();
                EditorCommand::Saved
            }
            "q" => EditorCommand::Close,
            "wq" | "x" => {
                let _ = self.save();
                EditorCommand::Close
            }
            "q!" => EditorCommand::Close,
            _ => EditorCommand::None,
        }
    }

    pub fn file_name(&self) -> Option<String> {
        self.file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
    }
}

pub enum EditorCommand {
    None,
    Saved,
    Close,
}
