use ratatui::layout::{Constraint, Direction, Layout, Rect};

use crate::app::App;

pub struct AppLayout {
    pub sidebar: Rect,
    pub editor: Option<Rect>,
    pub terminal: Rect,
    pub status_bar: Rect,
}

pub fn compute_layout(area: Rect, app: &App) -> AppLayout {
    // Split: main content | status bar
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(3),
            Constraint::Length(1),
        ])
        .split(area);

    let main_area = vertical[0];
    let status_bar = vertical[1];

    if app.sidebar_visible {
        let sidebar_width = app.sidebar_width.min(main_area.width.saturating_sub(20));

        let horizontal = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(sidebar_width),
                Constraint::Min(20),
            ])
            .split(main_area);

        let sidebar = horizontal[0];
        let right_pane = horizontal[1];

        let (editor, terminal) = split_right_pane(right_pane, app);

        AppLayout {
            sidebar,
            editor,
            terminal,
            status_bar,
        }
    } else {
        let (editor, terminal) = split_right_pane(main_area, app);

        AppLayout {
            sidebar: Rect::default(),
            editor,
            terminal,
            status_bar,
        }
    }
}

fn split_right_pane(area: Rect, app: &App) -> (Option<Rect>, Rect) {
    if app.editor.is_open() {
        let split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(50),
                Constraint::Percentage(50),
            ])
            .split(area);
        (Some(split[0]), split[1])
    } else {
        (None, area)
    }
}
