use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Tabs};
use ratatui::Frame;

use crate::app::{App, Focus, SidebarTab};

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let is_focused = app.focus == Focus::Sidebar;
    let border_style = if is_focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let block = Block::default()
        .borders(Borders::RIGHT)
        .border_style(border_style);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 2 || inner.width < 4 {
        return;
    }

    // Split: tab bar | content
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(1)])
        .split(inner);

    // Render tab bar
    let tab_titles = vec![
        Line::from(" Files "),
        Line::from(" Search "),
        Line::from(" Git "),
    ];
    let selected_idx = match app.sidebar_tab {
        SidebarTab::Files => 0,
        SidebarTab::Search => 1,
        SidebarTab::Git => 2,
    };
    let tabs = Tabs::new(tab_titles)
        .select(selected_idx)
        .style(Style::default().fg(Color::DarkGray))
        .highlight_style(
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .divider(Span::raw("|"));

    frame.render_widget(tabs, chunks[0]);

    // Render active tab content
    let content_area = chunks[1];
    match app.sidebar_tab {
        SidebarTab::Files => {
            super::file_tree_tab::render(frame, app, content_area);
        }
        SidebarTab::Search => {
            super::search_tab::render(frame, app, content_area);
        }
        SidebarTab::Git => {
            super::git_tab::render(frame, app, content_area);
        }
    }
}
