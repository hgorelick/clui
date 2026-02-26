use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem, Paragraph};
use ratatui::Frame;

use crate::app::App;
use crate::components::git_status::StatusKind;

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    if !app.git_status.available {
        let msg = Paragraph::new(" Not a git repository")
            .style(Style::default().fg(Color::DarkGray));
        frame.render_widget(msg, area);
        return;
    }

    let height = area.height as usize;
    app.git_status.ensure_visible(height);

    // Branch info at top
    let branch_text = app
        .git_status
        .branch
        .as_deref()
        .unwrap_or("(detached)")
        .to_string();

    let mut items: Vec<ListItem> = Vec::new();
    let mut current_idx = 0;

    // Branch header
    items.push(ListItem::new(Line::from(vec![
        Span::styled(" ", Style::default().fg(Color::Cyan)),
        Span::styled(
            format!(" {}", branch_text),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
    ])));

    // Worktree info
    if app.git_status.worktrees.len() > 1 {
        items.push(ListItem::new(Line::from(vec![Span::styled(
            format!("  {} worktrees (Tab to cycle)", app.git_status.worktrees.len()),
            Style::default().fg(Color::DarkGray),
        )])));
    }

    // Staged section
    if !app.git_status.staged.is_empty() {
        let expanded = app.git_status.expanded_sections[0];
        let icon = if expanded { "▼" } else { "▶" };
        let header = ListItem::new(Line::from(vec![
            Span::styled(
                format!(" {} Staged ({})", icon, app.git_status.staged.len()),
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
        ]));

        let is_selected = current_idx == app.git_status.selected;
        items.push(if is_selected {
            header.style(Style::default().bg(Color::Rgb(40, 40, 60)))
        } else {
            header
        });
        current_idx += 1;

        if expanded {
            for entry in &app.git_status.staged {
                let is_selected = current_idx == app.git_status.selected;
                let status_char = status_char(entry.status);
                let rel_path = entry
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();

                let item = ListItem::new(Line::from(vec![
                    Span::styled(
                        format!("   {} ", status_char),
                        Style::default().fg(Color::Green),
                    ),
                    Span::styled(rel_path, Style::default().fg(Color::White)),
                ]));

                items.push(if is_selected {
                    item.style(Style::default().bg(Color::Rgb(40, 40, 60)))
                } else {
                    item
                });
                current_idx += 1;
            }
        }
    }

    // Modified section
    if !app.git_status.modified.is_empty() {
        let expanded = app.git_status.expanded_sections[1];
        let icon = if expanded { "▼" } else { "▶" };
        let header = ListItem::new(Line::from(vec![
            Span::styled(
                format!(" {} Modified ({})", icon, app.git_status.modified.len()),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        ]));

        let is_selected = current_idx == app.git_status.selected;
        items.push(if is_selected {
            header.style(Style::default().bg(Color::Rgb(40, 40, 60)))
        } else {
            header
        });
        current_idx += 1;

        if expanded {
            for entry in &app.git_status.modified {
                let is_selected = current_idx == app.git_status.selected;
                let status_char = status_char(entry.status);
                let rel_path = entry
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();

                let item = ListItem::new(Line::from(vec![
                    Span::styled(
                        format!("   {} ", status_char),
                        Style::default().fg(Color::Yellow),
                    ),
                    Span::styled(rel_path, Style::default().fg(Color::White)),
                ]));

                items.push(if is_selected {
                    item.style(Style::default().bg(Color::Rgb(40, 40, 60)))
                } else {
                    item
                });
                current_idx += 1;
            }
        }
    }

    // Untracked section
    if !app.git_status.untracked.is_empty() {
        let expanded = app.git_status.expanded_sections[2];
        let icon = if expanded { "▼" } else { "▶" };
        let header = ListItem::new(Line::from(vec![
            Span::styled(
                format!(
                    " {} Untracked ({})",
                    icon,
                    app.git_status.untracked.len()
                ),
                Style::default()
                    .fg(Color::Rgb(128, 128, 128))
                    .add_modifier(Modifier::BOLD),
            ),
        ]));

        let is_selected = current_idx == app.git_status.selected;
        items.push(if is_selected {
            header.style(Style::default().bg(Color::Rgb(40, 40, 60)))
        } else {
            header
        });
        current_idx += 1;

        if expanded {
            for entry in &app.git_status.untracked {
                let is_selected = current_idx == app.git_status.selected;
                let rel_path = entry
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();

                let item = ListItem::new(Line::from(vec![
                    Span::styled(
                        "   ? ".to_string(),
                        Style::default().fg(Color::Rgb(128, 128, 128)),
                    ),
                    Span::styled(rel_path, Style::default().fg(Color::DarkGray)),
                ]));

                items.push(if is_selected {
                    item.style(Style::default().bg(Color::Rgb(40, 40, 60)))
                } else {
                    item
                });
                current_idx += 1;
            }
        }
    }

    if items.is_empty() {
        let msg = Paragraph::new(" No changes")
            .style(Style::default().fg(Color::DarkGray));
        frame.render_widget(msg, area);
        return;
    }

    let list = List::new(items);
    frame.render_widget(list, area);
}

fn status_char(kind: StatusKind) -> char {
    match kind {
        StatusKind::Modified => 'M',
        StatusKind::Added => 'A',
        StatusKind::Deleted => 'D',
        StatusKind::Renamed => 'R',
        StatusKind::Conflicted => '!',
    }
}
