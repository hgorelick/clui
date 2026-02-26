use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem};
use ratatui::Frame;

use crate::app::App;
use crate::components::file_tree::GitFileStatus;

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let height = area.height as usize;
    app.file_tree.ensure_visible(height);

    let items: Vec<ListItem> = app
        .file_tree
        .flat
        .iter()
        .enumerate()
        .skip(app.file_tree.scroll_offset)
        .take(height)
        .map(|(idx, node)| {
            let indent = "  ".repeat(node.depth);
            let icon = if node.is_dir {
                if node.expanded {
                    " "
                } else {
                    " "
                }
            } else {
                "  "
            };

            let name_style = match node.git_status {
                Some(GitFileStatus::Modified) => Style::default().fg(Color::Yellow),
                Some(GitFileStatus::Added | GitFileStatus::Untracked) => {
                    Style::default().fg(Color::Green)
                }
                Some(GitFileStatus::Deleted) => Style::default().fg(Color::Red),
                Some(GitFileStatus::Renamed) => Style::default().fg(Color::Blue),
                Some(GitFileStatus::Conflicted) => Style::default().fg(Color::Magenta),
                None => {
                    if node.is_dir {
                        Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(Color::White)
                    }
                }
            };

            let git_indicator = match node.git_status {
                Some(GitFileStatus::Modified) => " M",
                Some(GitFileStatus::Added) => " A",
                Some(GitFileStatus::Deleted) => " D",
                Some(GitFileStatus::Renamed) => " R",
                Some(GitFileStatus::Untracked) => " ?",
                Some(GitFileStatus::Conflicted) => " !",
                None => "",
            };

            let is_selected = idx == app.file_tree.selected;
            let line = Line::from(vec![
                Span::raw(indent),
                Span::raw(icon),
                Span::styled(&node.name, name_style),
                Span::styled(
                    git_indicator,
                    Style::default().fg(Color::DarkGray),
                ),
            ]);

            if is_selected {
                ListItem::new(line).style(
                    Style::default()
                        .bg(Color::Rgb(40, 40, 60))
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                ListItem::new(line)
            }
        })
        .collect();

    let list = List::new(items);
    frame.render_widget(list, area);
}
