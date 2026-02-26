use std::path::Path;
use std::path::PathBuf;

use crate::components::file_tree::GitFileStatus;
use crate::components::git_status::{StatusEntry, StatusKind, WorktreeInfo};

pub fn get_status(
    working_dir: &Path,
) -> (Vec<StatusEntry>, Vec<StatusEntry>, Vec<StatusEntry>, Option<String>) {
    let repo = match git2::Repository::discover(working_dir) {
        Ok(r) => r,
        Err(_) => return (Vec::new(), Vec::new(), Vec::new(), None),
    };

    let branch = get_branch_name(&repo);

    let mut staged = Vec::new();
    let mut modified = Vec::new();
    let mut untracked = Vec::new();

    let statuses = match repo.statuses(Some(
        git2::StatusOptions::new()
            .include_untracked(true)
            .recurse_untracked_dirs(true),
    )) {
        Ok(s) => s,
        Err(_) => return (staged, modified, untracked, branch),
    };

    let workdir = repo.workdir().unwrap_or(working_dir);

    for entry in statuses.iter() {
        let path = match entry.path() {
            Some(p) => workdir.join(p),
            None => continue,
        };

        let status = entry.status();

        if status.intersects(
            git2::Status::INDEX_NEW
                | git2::Status::INDEX_MODIFIED
                | git2::Status::INDEX_DELETED
                | git2::Status::INDEX_RENAMED,
        ) {
            let kind = if status.contains(git2::Status::INDEX_NEW) {
                StatusKind::Added
            } else if status.contains(git2::Status::INDEX_DELETED) {
                StatusKind::Deleted
            } else if status.contains(git2::Status::INDEX_RENAMED) {
                StatusKind::Renamed
            } else {
                StatusKind::Modified
            };
            staged.push(StatusEntry {
                path: path.clone(),
                status: kind,
            });
        }

        if status.intersects(
            git2::Status::WT_MODIFIED | git2::Status::WT_DELETED | git2::Status::WT_RENAMED,
        ) {
            let kind = if status.contains(git2::Status::WT_DELETED) {
                StatusKind::Deleted
            } else if status.contains(git2::Status::WT_RENAMED) {
                StatusKind::Renamed
            } else {
                StatusKind::Modified
            };
            modified.push(StatusEntry {
                path: path.clone(),
                status: kind,
            });
        }

        if status.contains(git2::Status::WT_NEW) {
            untracked.push(StatusEntry {
                path,
                status: StatusKind::Added,
            });
        }
    }

    (staged, modified, untracked, branch)
}

pub fn get_branch_name(repo: &git2::Repository) -> Option<String> {
    repo.head()
        .ok()
        .and_then(|h| h.shorthand().map(|s| s.to_string()))
}

pub fn list_worktrees(working_dir: &Path) -> Vec<WorktreeInfo> {
    let repo = match git2::Repository::discover(working_dir) {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };

    let mut result = Vec::new();

    // Add the main worktree
    if let Some(workdir) = repo.workdir() {
        let branch = get_branch_name(&repo);
        let (staged, modified, untracked, _) = get_status(workdir);
        result.push(WorktreeInfo {
            name: workdir
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "main".to_string()),
            path: workdir.to_path_buf(),
            branch,
            is_main: true,
            staged,
            modified,
            untracked,
        });
    }

    // List additional worktrees
    if let Ok(worktrees) = repo.worktrees() {
        for wt_name in worktrees.iter().flatten() {
            if let Ok(wt) = repo.find_worktree(wt_name) {
                let wt_path = wt.path().to_path_buf();
                if let Ok(wt_repo) = git2::Repository::open(&wt_path) {
                    let branch = get_branch_name(&wt_repo);
                    let (staged, modified, untracked, _) = get_status(&wt_path);
                    result.push(WorktreeInfo {
                        name: wt_name.to_string(),
                        path: wt_path,
                        branch,
                        is_main: false,
                        staged,
                        modified,
                        untracked,
                    });
                }
            }
        }
    }

    result
}

pub fn get_file_statuses(working_dir: &Path) -> Vec<(PathBuf, GitFileStatus)> {
    let repo = match git2::Repository::discover(working_dir) {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };

    let statuses = match repo.statuses(Some(
        git2::StatusOptions::new()
            .include_untracked(true)
            .recurse_untracked_dirs(true),
    )) {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };

    let workdir = repo.workdir().unwrap_or(working_dir);
    let mut result = Vec::new();

    for entry in statuses.iter() {
        let path = match entry.path() {
            Some(p) => workdir.join(p),
            None => continue,
        };
        let status = entry.status();

        let git_status = if status.contains(git2::Status::CONFLICTED) {
            GitFileStatus::Conflicted
        } else if status.contains(git2::Status::WT_NEW) || status.contains(git2::Status::INDEX_NEW)
        {
            GitFileStatus::Untracked
        } else if status.contains(git2::Status::INDEX_DELETED)
            || status.contains(git2::Status::WT_DELETED)
        {
            GitFileStatus::Deleted
        } else if status.contains(git2::Status::INDEX_RENAMED)
            || status.contains(git2::Status::WT_RENAMED)
        {
            GitFileStatus::Renamed
        } else if status.contains(git2::Status::INDEX_MODIFIED)
            || status.contains(git2::Status::WT_MODIFIED)
        {
            GitFileStatus::Modified
        } else {
            continue;
        };

        result.push((path, git_status));
    }

    result
}
