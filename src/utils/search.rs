use std::path::Path;

use crossbeam_channel::Sender;
use ignore::WalkBuilder;
use regex::Regex;

use crate::components::search::SearchResult;
use crate::event::AppEvent;

pub fn spawn_search(root: &Path, pattern: &str, tx: Sender<AppEvent>) {
    let root = root.to_path_buf();
    let pattern = pattern.to_string();

    std::thread::spawn(move || {
        let regex = match Regex::new(&pattern) {
            Ok(r) => r,
            Err(_) => {
                // Try as literal string
                match Regex::new(&regex::escape(&pattern)) {
                    Ok(r) => r,
                    Err(_) => {
                        let _ = tx.send(AppEvent::SearchComplete);
                        return;
                    }
                }
            }
        };

        let walker = WalkBuilder::new(&root)
            .hidden(false)
            .git_ignore(true)
            .git_global(true)
            .git_exclude(true)
            .build();

        let mut batch = Vec::new();

        for entry in walker.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }

            // Skip binary files
            let content = match std::fs::read_to_string(path) {
                Ok(c) => c,
                Err(_) => continue,
            };

            for (line_idx, line) in content.lines().enumerate() {
                if let Some(m) = regex.find(line) {
                    batch.push(SearchResult {
                        path: path.to_path_buf(),
                        line_number: line_idx + 1,
                        line_content: line.to_string(),
                        match_range: (m.start(), m.end()),
                    });

                    // Send results in batches
                    if batch.len() >= 50 {
                        let _ = tx.send(AppEvent::SearchResult(std::mem::take(&mut batch)));
                    }
                }
            }
        }

        if !batch.is_empty() {
            let _ = tx.send(AppEvent::SearchResult(batch));
        }
        let _ = tx.send(AppEvent::SearchComplete);
    });
}
