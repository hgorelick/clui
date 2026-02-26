use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders};
use ratatui::Frame;

use crate::app::{App, Focus};

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let is_focused = app.focus == Focus::Editor;
    let border_style = if is_focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let title = if app.editor.command_mode {
        format!(
            " :{} ",
            app.editor.command_buffer
        )
    } else {
        let modified_indicator = if app.editor.modified { " [+]" } else { "" };
        format!(
            " {}{} ",
            app.editor
                .file_name()
                .unwrap_or_else(|| "untitled".to_string()),
            modified_indicator
        )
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

    if let Some(ref ta) = app.editor.textarea {
        frame.render_widget(ta, inner);
    }
}
