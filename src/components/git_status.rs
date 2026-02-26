use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct StatusEntry {
    pub path: PathBuf,
    pub status: StatusKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Modified,
    Added,
    Deleted,
    Renamed,
    Conflicted,
}

#[derive(Debug, Clone)]
pub struct WorktreeInfo {
    pub name: String,
    pub path: PathBuf,
    pub branch: Option<String>,
    pub is_main: bool,
    pub staged: Vec<StatusEntry>,
    pub modified: Vec<StatusEntry>,
    pub untracked: Vec<StatusEntry>,
}

pub struct GitStatusModel {
    pub worktrees: Vec<WorktreeInfo>,
    pub active_worktree: usize,
    pub staged: Vec<StatusEntry>,
    pub modified: Vec<StatusEntry>,
    pub untracked: Vec<StatusEntry>,
    pub selected: usize,
    pub scroll_offset: usize,
    pub branch: Option<String>,
    pub available: bool,
    pub expanded_sections: [bool; 3], // staged, modified, untracked
}

impl GitStatusModel {
    pub fn new(working_dir: &Path) -> Self {
        let mut model = Self {
            worktrees: Vec::new(),
            active_worktree: 0,
            staged: Vec::new(),
            modified: Vec::new(),
            untracked: Vec::new(),
            selected: 0,
            scroll_offset: 0,
            branch: None,
            available: false,
            expanded_sections: [true, true, true],
        };
        model.refresh(working_dir);
        model
    }

    pub fn refresh(&mut self, working_dir: &Path) {
        let (staged, modified, untracked, branch) =
            crate::utils::git::get_status(working_dir);
        self.staged = staged;
        self.modified = modified;
        self.untracked = untracked;
        self.branch = branch;
        self.worktrees = crate::utils::git::list_worktrees(working_dir);
        self.available = true;
        self.clamp_selected();
    }

    pub fn total_entries(&self) -> usize {
        let mut count = 0;
        if self.expanded_sections[0] {
            count += self.staged.len();
        }
        if !self.staged.is_empty() {
            count += 1; // section header
        }
        if self.expanded_sections[1] {
            count += self.modified.len();
        }
        if !self.modified.is_empty() {
            count += 1;
        }
        if self.expanded_sections[2] {
            count += self.untracked.len();
        }
        if !self.untracked.is_empty() {
            count += 1;
        }
        count
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn move_down(&mut self) {
        let total = self.total_entries();
        if total > 0 && self.selected < total - 1 {
            self.selected += 1;
        }
    }

    pub fn toggle_section(&mut self) {
        // Find which section header the cursor is on
        let mut idx = 0;
        for section in 0..3 {
            let entries = match section {
                0 => &self.staged,
                1 => &self.modified,
                2 => &self.untracked,
                _ => unreachable!(),
            };
            if entries.is_empty() {
                continue;
            }
            if self.selected == idx {
                self.expanded_sections[section] = !self.expanded_sections[section];
                return;
            }
            idx += 1;
            if self.expanded_sections[section] {
                idx += entries.len();
            }
        }
    }

    pub fn selected_file(&self) -> Option<&PathBuf> {
        let mut idx = 0;
        for section in 0..3 {
            let entries = match section {
                0 => &self.staged,
                1 => &self.modified,
                2 => &self.untracked,
                _ => unreachable!(),
            };
            if entries.is_empty() {
                continue;
            }
            // header
            if self.selected == idx {
                return None;
            }
            idx += 1;
            if self.expanded_sections[section] {
                for entry in entries {
                    if self.selected == idx {
                        return Some(&entry.path);
                    }
                    idx += 1;
                }
            }
        }
        None
    }

    fn clamp_selected(&mut self) {
        let total = self.total_entries();
        if total == 0 {
            self.selected = 0;
        } else if self.selected >= total {
            self.selected = total - 1;
        }
    }

    pub fn cycle_worktree(&mut self) {
        if !self.worktrees.is_empty() {
            self.active_worktree = (self.active_worktree + 1) % self.worktrees.len();
        }
    }

    pub fn ensure_visible(&mut self, height: usize) {
        if height == 0 {
            return;
        }
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset + height {
            self.scroll_offset = self.selected - height + 1;
        }
    }
}
