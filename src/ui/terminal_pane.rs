use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Tabs};
use ratatui::Frame;

use crate::app::{App, Focus};

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let is_focused = app.focus == Focus::Terminal;
    let border_style = if is_focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    // Build title with tab info or rename prompt
    let title = if app.renaming_terminal {
        format!(" Rename: {}_ ", app.rename_buffer)
    } else if app.terminal.tab_count() > 1 {
        format!(
            " Terminal [{}/{}] ",
            app.terminal.active_tab + 1,
            app.terminal.tab_count()
        )
    } else {
        " Terminal ".to_string()
    };

    let block = Block::default()
        .title(title)
        .title_style(
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .borders(Borders::ALL)
        .border_style(border_style);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 2 || inner.width < 2 {
        return;
    }

    // Show terminal tab bar if multiple tabs exist
    let (tab_bar_area, terminal_content_area) = if app.terminal.tab_count() > 1 {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Min(1)])
            .split(inner);
        (Some(chunks[0]), chunks[1])
    } else {
        (None, inner)
    };

    // Render tab bar
    if let Some(tab_area) = tab_bar_area {
        let tab_titles: Vec<Line> = app
            .terminal
            .tabs
            .iter()
            .map(|t| {
                let indicator = if t.exited { " [x]" } else { "" };
                Line::from(format!(" {}{} ", t.title, indicator))
            })
            .collect();

        let tabs = Tabs::new(tab_titles)
            .select(app.terminal.active_tab)
            .style(Style::default().fg(Color::DarkGray))
            .highlight_style(
                Style::default()
                    .fg(Color::White)
                    .bg(Color::Rgb(50, 50, 70))
                    .add_modifier(Modifier::BOLD),
            )
            .divider(Span::raw("|"));

        frame.render_widget(tabs, tab_area);
    }

    let active = app.terminal.active();

    if active.exited {
        let msg = Paragraph::new(" Shell exited. Press Enter to respawn or Ctrl+Shift+W to close tab.")
            .style(Style::default().fg(Color::Yellow));
        frame.render_widget(msg, terminal_content_area);
        return;
    }

    // Convert vt100 screen to ratatui
    let parser = active.parser.lock().unwrap();
    let screen = parser.screen();

    let content_area = terminal_content_area;
    let mut lines: Vec<Line> = Vec::with_capacity(content_area.height as usize);

    for row in 0..content_area.height {
        let mut spans: Vec<Span> = Vec::new();
        let mut current_text = String::new();
        let mut current_style = Style::default();

        for col in 0..content_area.width {
            let cell = screen.cell(row, col);
            if let Some(cell) = cell {
                let style = vt100_cell_style(cell);

                if style == current_style {
                    current_text.push(cell.contents().chars().next().unwrap_or(' '));
                } else {
                    if !current_text.is_empty() {
                        spans.push(Span::styled(
                            std::mem::take(&mut current_text),
                            current_style,
                        ));
                    }
                    current_style = style;
                    current_text.push(cell.contents().chars().next().unwrap_or(' '));
                }
            } else {
                if !current_text.is_empty() {
                    spans.push(Span::styled(
                        std::mem::take(&mut current_text),
                        current_style,
                    ));
                }
                current_style = Style::default();
                current_text.push(' ');
            }
        }

        if !current_text.is_empty() {
            spans.push(Span::styled(current_text, current_style));
        }

        lines.push(Line::from(spans));
    }

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, content_area);

    // Show cursor when terminal is focused
    if is_focused && !app.renaming_terminal {
        let cursor = screen.cursor_position();
        let cursor_x = content_area.x + cursor.1;
        let cursor_y = content_area.y + cursor.0;
        if cursor_x < content_area.x + content_area.width
            && cursor_y < content_area.y + content_area.height
        {
            frame.set_cursor_position((cursor_x, cursor_y));
        }
    }
}

fn vt100_cell_style(cell: &vt100::Cell) -> Style {
    let mut style = Style::default();

    style = style.fg(vt100_color_to_ratatui(cell.fgcolor()));
    style = style.bg(vt100_color_to_ratatui(cell.bgcolor()));

    if cell.bold() {
        style = style.add_modifier(Modifier::BOLD);
    }
    if cell.italic() {
        style = style.add_modifier(Modifier::ITALIC);
    }
    if cell.underline() {
        style = style.add_modifier(Modifier::UNDERLINED);
    }
    if cell.inverse() {
        style = style.add_modifier(Modifier::REVERSED);
    }

    style
}

fn vt100_color_to_ratatui(color: vt100::Color) -> Color {
    match color {
        vt100::Color::Default => Color::Reset,
        vt100::Color::Idx(idx) => Color::Indexed(idx),
        vt100::Color::Rgb(r, g, b) => Color::Rgb(r, g, b),
    }
}
