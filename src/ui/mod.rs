pub mod editor_pane;
pub mod file_tree_tab;
pub mod git_tab;
pub mod layout;
pub mod search_tab;
pub mod sidebar;
pub mod status_bar;
pub mod terminal_pane;

use ratatui::Frame;

use crate::app::App;

pub fn render(frame: &mut Frame, app: &mut App) {
    let areas = layout::compute_layout(frame.area(), app);

    // Render sidebar if visible
    if app.sidebar_visible {
        sidebar::render(frame, app, areas.sidebar);
    }

    // Render editor if open
    if app.editor.is_open() {
        if let Some(editor_area) = areas.editor {
            editor_pane::render(frame, app, editor_area);
        }
    }

    // Render terminal
    terminal_pane::render(frame, app, areas.terminal);

    // Render status bar
    status_bar::render(frame, app, areas.status_bar);

    // Store terminal area size for PTY resize
    // Account for the border (2 chars each side) and optional tab bar (1 row)
    let term_inner = areas.terminal;
    let tab_bar_height: u16 = if app.terminal.tab_count() > 1 { 1 } else { 0 };
    let inner_width = term_inner.width.saturating_sub(2);
    let inner_height = term_inner.height.saturating_sub(2 + tab_bar_height);
    let new_size = (inner_width, inner_height);
    if new_size != app.terminal_area_size {
        app.terminal_area_size = new_size;
        app.terminal.resize(new_size.0, new_size.1);
    }
}
