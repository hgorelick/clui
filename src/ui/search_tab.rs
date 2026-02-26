use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use ratatui::Frame;

use crate::app::App;

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // search input
            Constraint::Min(1),   // results
        ])
        .split(area);

    // Search input
    let input_style = if app.search.editing_query {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::White)
    };

    let input_block = Block::default()
        .borders(Borders::BOTTOM)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(Span::styled(
            " Search ",
            Style::default().fg(Color::Cyan),
        ));

    let cursor_indicator = if app.search.editing_query { "_" } else { "" };
    let input_text = format!("{}{}", app.search.query, cursor_indicator);
    let input = Paragraph::new(input_text)
        .style(input_style)
        .block(input_block);

    frame.render_widget(input, chunks[0]);

    // Results
    let results_area = chunks[1];
    let height = results_area.height as usize;
    app.search.ensure_visible(height);

    if app.search.searching {
        let spinner = Paragraph::new(" Searching...")
            .style(Style::default().fg(Color::Yellow));
        frame.render_widget(spinner, results_area);
        return;
    }

    if app.search.results.is_empty() {
        if !app.search.query.is_empty() && !app.search.editing_query {
            let no_results = Paragraph::new(" No results found")
                .style(Style::default().fg(Color::DarkGray));
            frame.render_widget(no_results, results_area);
        }
        return;
    }

    let items: Vec<ListItem> = app
        .search
        .results
        .iter()
        .enumerate()
        .skip(app.search.scroll_offset)
        .take(height)
        .map(|(idx, result)| {
            let is_selected = idx == app.search.selected;

            // Show relative path and line number
            let rel_path = result
                .path
                .strip_prefix(&app.working_dir)
                .unwrap_or(&result.path);
            let path_str = format!("{}:{}", rel_path.display(), result.line_number);

            let trimmed_line = result.line_content.trim();

            let line = Line::from(vec![
                Span::styled(
                    path_str,
                    Style::default().fg(Color::Cyan),
                ),
                Span::raw(" "),
                Span::styled(
                    trimmed_line.to_string(),
                    Style::default().fg(Color::White),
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
    frame.render_widget(list, results_area);
}
