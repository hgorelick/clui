use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct TreeNode {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub depth: usize,
    pub expanded: bool,
    pub children: Vec<TreeNode>,
    pub git_status: Option<GitFileStatus>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitFileStatus {
    Modified,
    Added,
    Deleted,
    Renamed,
    Untracked,
    Conflicted,
}

#[derive(Debug, Clone)]
pub struct FlatNode {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub depth: usize,
    pub expanded: bool,
    pub git_status: Option<GitFileStatus>,
}

pub struct FileTree {
    pub root: Vec<TreeNode>,
    pub flat: Vec<FlatNode>,
    pub selected: usize,
    pub scroll_offset: usize,
    pub root_path: PathBuf,
}

impl FileTree {
    pub fn new(root_path: &Path) -> Self {
        let root = crate::utils::fs::build_tree(root_path, 0);
        let mut tree = Self {
            root,
            flat: Vec::new(),
            selected: 0,
            scroll_offset: 0,
            root_path: root_path.to_path_buf(),
        };
        tree.rebuild_flat();
        tree
    }

    pub fn rebuild_flat(&mut self) {
        self.flat.clear();
        flatten_nodes(&self.root, &mut self.flat);
    }

    pub fn refresh(&mut self) {
        let old_expanded: std::collections::HashSet<PathBuf> = self
            .flat
            .iter()
            .filter(|n| n.is_dir && n.expanded)
            .map(|n| n.path.clone())
            .collect();

        self.root = crate::utils::fs::build_tree(&self.root_path, 0);
        restore_expanded(&mut self.root, &old_expanded);
        self.rebuild_flat();

        if self.selected >= self.flat.len() && !self.flat.is_empty() {
            self.selected = self.flat.len() - 1;
        }
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if !self.flat.is_empty() && self.selected < self.flat.len() - 1 {
            self.selected += 1;
        }
    }

    pub fn page_up(&mut self, page_size: usize) {
        self.selected = self.selected.saturating_sub(page_size);
    }

    pub fn page_down(&mut self, page_size: usize) {
        if !self.flat.is_empty() {
            self.selected = (self.selected + page_size).min(self.flat.len() - 1);
        }
    }

    pub fn go_home(&mut self) {
        self.selected = 0;
    }

    pub fn go_end(&mut self) {
        if !self.flat.is_empty() {
            self.selected = self.flat.len() - 1;
        }
    }

    pub fn toggle_or_open(&mut self) -> Option<PathBuf> {
        if let Some(node) = self.flat.get(self.selected) {
            let path = node.path.clone();
            if node.is_dir {
                toggle_dir(&mut self.root, &path);
                self.rebuild_flat();
                None
            } else {
                Some(path)
            }
        } else {
            None
        }
    }

    pub fn collapse_or_parent(&mut self) {
        if let Some(node) = self.flat.get(self.selected) {
            let path = node.path.clone();
            if node.is_dir && node.expanded {
                toggle_dir(&mut self.root, &path);
                self.rebuild_flat();
            } else if let Some(parent) = path.parent() {
                // Navigate to parent directory
                if let Some(idx) = self.flat.iter().position(|n| n.path == parent) {
                    self.selected = idx;
                }
            }
        }
    }

    pub fn expand(&mut self) -> Option<PathBuf> {
        if let Some(node) = self.flat.get(self.selected) {
            if node.is_dir && !node.expanded {
                let path = node.path.clone();
                toggle_dir(&mut self.root, &path);
                self.rebuild_flat();
                None
            } else if !node.is_dir {
                Some(node.path.clone())
            } else {
                // Already expanded dir, move down
                self.move_down();
                None
            }
        } else {
            None
        }
    }

    pub fn click_at(&mut self, index: usize) -> Option<PathBuf> {
        if index < self.flat.len() {
            self.selected = index;
            self.toggle_or_open()
        } else {
            None
        }
    }

    pub fn update_git_status(&mut self, statuses: &[(PathBuf, GitFileStatus)]) {
        apply_git_status(&mut self.root, statuses);
        self.rebuild_flat();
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

fn flatten_nodes(nodes: &[TreeNode], flat: &mut Vec<FlatNode>) {
    for node in nodes {
        flat.push(FlatNode {
            name: node.name.clone(),
            path: node.path.clone(),
            is_dir: node.is_dir,
            depth: node.depth,
            expanded: node.expanded,
            git_status: node.git_status,
        });
        if node.is_dir && node.expanded {
            flatten_nodes(&node.children, flat);
        }
    }
}

fn toggle_dir(nodes: &mut [TreeNode], path: &Path) {
    for node in nodes.iter_mut() {
        if node.path == path && node.is_dir {
            if !node.expanded && node.children.is_empty() {
                // Lazy load children
                node.children = crate::utils::fs::build_tree(&node.path, node.depth + 1);
            }
            node.expanded = !node.expanded;
            return;
        }
        if node.is_dir && node.expanded {
            toggle_dir(&mut node.children, path);
        }
    }
}

fn restore_expanded(nodes: &mut [TreeNode], expanded: &std::collections::HashSet<PathBuf>) {
    for node in nodes.iter_mut() {
        if node.is_dir && expanded.contains(&node.path) {
            node.expanded = true;
            restore_expanded(&mut node.children, expanded);
        }
    }
}

fn apply_git_status(nodes: &mut [TreeNode], statuses: &[(PathBuf, GitFileStatus)]) {
    for node in nodes.iter_mut() {
        node.git_status = statuses
            .iter()
            .find(|(p, _)| p == &node.path)
            .map(|(_, s)| *s);
        if node.is_dir {
            apply_git_status(&mut node.children, statuses);
        }
    }
}
