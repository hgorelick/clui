use std::path::PathBuf;

use crate::components::editor::EditorManager;
use crate::components::file_tree::FileTree;
use crate::components::git_status::GitStatusModel;
use crate::components::search::SearchState;
use crate::components::terminal::Terminal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarTab {
    Files,
    Search,
    Git,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Sidebar,
    Editor,
    Terminal,
}

pub struct App {
    pub running: bool,
    pub focus: Focus,
    pub sidebar_visible: bool,
    pub sidebar_tab: SidebarTab,
    pub sidebar_width: u16,
    pub sidebar_dragging: bool,

    pub file_tree: FileTree,
    pub search: SearchState,
    pub git_status: GitStatusModel,
    pub editor: EditorManager,
    pub terminal: Terminal,

    pub working_dir: PathBuf,
    pub terminal_area_size: (u16, u16),

    // Terminal tab rename state
    pub renaming_terminal: bool,
    pub rename_buffer: String,
}

impl App {
    pub fn new(working_dir: PathBuf) -> anyhow::Result<Self> {
        let file_tree = FileTree::new(&working_dir);
        let git_status = GitStatusModel::new(&working_dir);
        let terminal = Terminal::new(&working_dir)?;

        Ok(Self {
            running: true,
            focus: Focus::Terminal,
            sidebar_visible: true,
            sidebar_tab: SidebarTab::Files,
            sidebar_width: 30,
            sidebar_dragging: false,

            file_tree,
            search: SearchState::new(),
            git_status,
            editor: EditorManager::new(),
            terminal,

            working_dir,
            terminal_area_size: (0, 0),
            renaming_terminal: false,
            rename_buffer: String::new(),
        })
    }

    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn toggle_sidebar(&mut self) {
        self.sidebar_visible = !self.sidebar_visible;
        if !self.sidebar_visible && self.focus == Focus::Sidebar {
            if self.editor.is_open() {
                self.focus = Focus::Editor;
            } else {
                self.focus = Focus::Terminal;
            }
        }
    }

    pub fn cycle_focus(&mut self) {
        self.focus = match self.focus {
            Focus::Sidebar => {
                if self.editor.is_open() {
                    Focus::Editor
                } else {
                    Focus::Terminal
                }
            }
            Focus::Editor => Focus::Terminal,
            Focus::Terminal => {
                if self.sidebar_visible {
                    Focus::Sidebar
                } else if self.editor.is_open() {
                    Focus::Editor
                } else {
                    Focus::Terminal
                }
            }
        };
    }

    pub fn close_editor(&mut self) {
        self.editor.close();
        if self.focus == Focus::Editor {
            self.focus = Focus::Terminal;
        }
    }

    pub fn switch_tab(&mut self, tab: SidebarTab) {
        self.sidebar_tab = tab;
        if self.sidebar_visible {
            self.focus = Focus::Sidebar;
        }
    }

    pub fn open_file(&mut self, path: PathBuf) {
        if let Err(e) = self.editor.open_file(path) {
            eprintln!("Failed to open file: {}", e);
        } else {
            self.focus = Focus::Editor;
        }
    }
}
