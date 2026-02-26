use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::app::{App, Focus, SidebarTab};

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let focus_str = match app.focus {
        Focus::Sidebar => "SIDEBAR",
        Focus::Editor => "EDITOR",
        Focus::Terminal => "TERMINAL",
    };

    let tab_str = match app.sidebar_tab {
        SidebarTab::Files => "Files",
        SidebarTab::Search => "Search",
        SidebarTab::Git => "Git",
    };

    let file_str = app
        .editor
        .file_name()
        .unwrap_or_else(|| "—".to_string());

    let branch_str = app
        .git_status
        .branch
        .as_deref()
        .unwrap_or("—");

    let terminal_str = if app.terminal.tab_count() > 1 {
        format!(
            "{} [{}/{}]",
            app.terminal.active().title,
            app.terminal.active_tab + 1,
            app.terminal.tab_count()
        )
    } else {
        app.terminal.active().title.clone()
    };

    let line = Line::from(vec![
        Span::styled(
            format!(" {} ", focus_str),
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(" {} ", tab_str),
            Style::default()
                .fg(Color::Black)
                .bg(Color::DarkGray),
        ),
        Span::styled(
            format!(" {} ", file_str),
            Style::default().fg(Color::White),
        ),
        Span::raw(" │ "),
        Span::styled(
            format!(" {}", branch_str),
            Style::default().fg(Color::Magenta),
        ),
        Span::raw(" │ "),
        Span::styled(
            format!(" {}", terminal_str),
            Style::default().fg(Color::Green),
        ),
        Span::styled(
            " ^q:Quit ^b:Sidebar ^w:Focus ^n:NewTerm ",
            Style::default().fg(Color::DarkGray),
        ),
    ]);

    let status = Paragraph::new(line).style(
        Style::default()
            .bg(Color::Rgb(30, 30, 30)),
    );

    frame.render_widget(status, area);
}
