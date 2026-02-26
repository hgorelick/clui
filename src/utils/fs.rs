use std::path::Path;

use ignore::WalkBuilder;

use crate::components::file_tree::TreeNode;

pub fn build_tree(root: &Path, depth: usize) -> Vec<TreeNode> {
    let mut dirs = Vec::new();
    let mut files = Vec::new();

    let walker = WalkBuilder::new(root)
        .max_depth(Some(1))
        .hidden(false)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            // Skip .git directory itself but show dotfiles
            name != ".git"
        })
        .sort_by_file_name(|a, b| a.cmp(b))
        .build();

    for entry in walker.flatten() {
        let path = entry.path().to_path_buf();
        if path == root {
            continue;
        }

        let name = entry
            .file_name()
            .to_string_lossy()
            .to_string();

        let is_dir = path.is_dir();

        let node = TreeNode {
            name,
            path: path.clone(),
            is_dir,
            depth,
            expanded: false,
            children: if is_dir {
                // Lazy: children loaded on expand
                Vec::new()
            } else {
                Vec::new()
            },
            git_status: None,
        };

        if is_dir {
            dirs.push(node);
        } else {
            files.push(node);
        }
    }

    // Directories first, then files, both alphabetical
    dirs.append(&mut files);
    dirs
}

pub fn expand_node(node: &mut TreeNode) {
    if node.is_dir && node.children.is_empty() {
        node.children = build_tree(&node.path, node.depth + 1);
    }
    node.expanded = true;
}

pub fn ensure_children_loaded(nodes: &mut [TreeNode], path: &Path) {
    for node in nodes.iter_mut() {
        if node.path == path && node.is_dir && node.children.is_empty() {
            node.children = build_tree(&node.path, node.depth + 1);
            return;
        }
        if node.is_dir && node.expanded {
            ensure_children_loaded(&mut node.children, path);
        }
    }
}
