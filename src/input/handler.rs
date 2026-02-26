use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use crate::app::{App, Focus, SidebarTab};
use crate::components::editor::EditorCommand;

pub fn handle_event(app: &mut App, event: Event, tx: &crossbeam_channel::Sender<crate::event::AppEvent>) {
    match event {
        Event::Key(key) => handle_key(app, key, tx),
        Event::Mouse(mouse) => handle_mouse(app, mouse),
        Event::Resize(_, _) => {} // handled by render
        _ => {}
    }
}

fn handle_key(app: &mut App, key: KeyEvent, tx: &crossbeam_channel::Sender<crate::event::AppEvent>) {
    // Handle terminal tab rename mode
    if app.renaming_terminal {
        match key.code {
            KeyCode::Enter => {
                if !app.rename_buffer.is_empty() {
                    app.terminal.active_mut().title = app.rename_buffer.clone();
                }
                app.renaming_terminal = false;
                app.rename_buffer.clear();
            }
            KeyCode::Esc => {
                app.renaming_terminal = false;
                app.rename_buffer.clear();
            }
            KeyCode::Backspace => {
                app.rename_buffer.pop();
            }
            KeyCode::Char(c) => {
                app.rename_buffer.push(c);
            }
            _ => {}
        }
        return;
    }

    // Global keybindings (always intercepted)
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('q') => {
                app.quit();
                return;
            }
            KeyCode::Char('b') => {
                app.toggle_sidebar();
                return;
            }
            KeyCode::Char('e') => {
                app.close_editor();
                return;
            }
            KeyCode::Char('w') => {
                app.cycle_focus();
                return;
            }
            KeyCode::Char('1') => {
                app.switch_tab(SidebarTab::Files);
                return;
            }
            KeyCode::Char('2') => {
                app.switch_tab(SidebarTab::Search);
                return;
            }
            KeyCode::Char('3') => {
                app.switch_tab(SidebarTab::Git);
                return;
            }
            KeyCode::Char('n') => {
                // New terminal tab
                let _ = app.terminal.new_tab(tx);
                app.focus = Focus::Terminal;
                return;
            }
            KeyCode::Char('r') => {
                // Rename current terminal tab
                app.renaming_terminal = true;
                app.rename_buffer = app.terminal.active().title.clone();
                return;
            }
            _ => {}
        }
    }

    // Ctrl+Shift terminal tab navigation
    if key.modifiers.contains(KeyModifiers::CONTROL | KeyModifiers::SHIFT) {
        match key.code {
            KeyCode::Right | KeyCode::Char(']') => {
                app.terminal.next_tab();
                return;
            }
            KeyCode::Left | KeyCode::Char('[') => {
                app.terminal.prev_tab();
                return;
            }
            KeyCode::Char('W') | KeyCode::Char('w') => {
                // Close terminal tab (Ctrl+Shift+W)
                let idx = app.terminal.active_tab;
                app.terminal.close_tab(idx);
                return;
            }
            _ => {}
        }
    }

    // Route to focused pane
    match app.focus {
        Focus::Terminal => handle_terminal_key(app, key),
        Focus::Sidebar => handle_sidebar_key(app, key, tx),
        Focus::Editor => handle_editor_key(app, key),
    }
}

fn handle_terminal_key(app: &mut App, key: KeyEvent) {
    let bytes = key_event_to_bytes(key);
    if !bytes.is_empty() {
        app.terminal.write_input(&bytes);
    }
}

fn handle_sidebar_key(app: &mut App, key: KeyEvent, tx: &crossbeam_channel::Sender<crate::event::AppEvent>) {
    match app.sidebar_tab {
        SidebarTab::Files => handle_file_tree_key(app, key),
        SidebarTab::Search => handle_search_key(app, key, tx),
        SidebarTab::Git => handle_git_key(app, key),
    }
}

fn handle_file_tree_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char('j') | KeyCode::Down => app.file_tree.move_down(),
        KeyCode::Char('k') | KeyCode::Up => app.file_tree.move_up(),
        KeyCode::Char('h') | KeyCode::Left => app.file_tree.collapse_or_parent(),
        KeyCode::Char('l') | KeyCode::Right | KeyCode::Enter => {
            if let Some(path) = app.file_tree.expand() {
                app.open_file(path);
            } else {
                // expand() handles directory toggling, but we need to ensure children are loaded
                if let Some(node) = app.file_tree.flat.get(app.file_tree.selected) {
                    if node.is_dir {
                        let path = node.path.clone();
                        crate::utils::fs::ensure_children_loaded(&mut app.file_tree.root, &path);
                        app.file_tree.rebuild_flat();
                    }
                }
            }
        }
        KeyCode::Home => app.file_tree.go_home(),
        KeyCode::End => app.file_tree.go_end(),
        KeyCode::PageUp => app.file_tree.page_up(20),
        KeyCode::PageDown => app.file_tree.page_down(20),
        _ => {}
    }
}

fn handle_search_key(app: &mut App, key: KeyEvent, tx: &crossbeam_channel::Sender<crate::event::AppEvent>) {
    if app.search.editing_query {
        match key.code {
            KeyCode::Enter => {
                if !app.search.query.is_empty() {
                    app.search.editing_query = false;
                    app.search.searching = true;
                    app.search.results.clear();
                    app.search.selected = 0;
                    crate::utils::search::spawn_search(
                        &app.working_dir,
                        &app.search.query,
                        tx.clone(),
                    );
                }
            }
            KeyCode::Char(c) => app.search.insert_char(c),
            KeyCode::Backspace => app.search.delete_char(),
            KeyCode::Esc => app.search.clear(),
            _ => {}
        }
    } else {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => app.search.move_down(),
            KeyCode::Char('k') | KeyCode::Up => app.search.move_up(),
            KeyCode::Enter => {
                if let Some(result) = app.search.selected_result() {
                    let path = result.path.clone();
                    let line = result.line_number;
                    if let Err(e) = app.editor.open_file_at_line(path, line) {
                        eprintln!("Failed to open file: {}", e);
                    } else {
                        app.focus = Focus::Editor;
                    }
                }
            }
            KeyCode::Esc => {
                app.search.editing_query = true;
            }
            _ => {}
        }
    }
}

fn handle_git_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char('j') | KeyCode::Down => app.git_status.move_down(),
        KeyCode::Char('k') | KeyCode::Up => app.git_status.move_up(),
        KeyCode::Tab => app.git_status.cycle_worktree(),
        KeyCode::Enter => {
            if let Some(path) = app.git_status.selected_file().cloned() {
                app.open_file(path);
            } else {
                app.git_status.toggle_section();
            }
        }
        KeyCode::Char('h') | KeyCode::Left => app.git_status.toggle_section(),
        KeyCode::Char('l') | KeyCode::Right => app.git_status.toggle_section(),
        _ => {}
    }
}

fn handle_editor_key(app: &mut App, key: KeyEvent) {
    if app.editor.command_mode {
        match key.code {
            KeyCode::Enter => {
                let cmd = app.editor.handle_command();
                match cmd {
                    EditorCommand::Close => app.close_editor(),
                    EditorCommand::Saved | EditorCommand::None => {}
                }
            }
            KeyCode::Esc => {
                app.editor.command_mode = false;
                app.editor.command_buffer.clear();
            }
            KeyCode::Backspace => {
                app.editor.command_buffer.pop();
                if app.editor.command_buffer.is_empty() {
                    app.editor.command_mode = false;
                }
            }
            KeyCode::Char(c) => {
                app.editor.command_buffer.push(c);
            }
            _ => {}
        }
        return;
    }

    // Check for : to enter command mode
    if key.code == KeyCode::Char(':') {
        app.editor.command_mode = true;
        app.editor.command_buffer.clear();
        return;
    }

    // Forward to textarea
    if let Some(ta) = &mut app.editor.textarea {
        ta.input(key);
        app.editor.modified = true;
    }
}

fn handle_mouse(app: &mut App, mouse: MouseEvent) {
    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            // Check if clicking on sidebar border for drag
            if app.sidebar_visible {
                let border_col = app.sidebar_width;
                if mouse.column >= border_col.saturating_sub(1)
                    && mouse.column <= border_col + 1
                {
                    app.sidebar_dragging = true;
                    return;
                }
            }

            // Determine which pane was clicked
            if app.sidebar_visible && mouse.column < app.sidebar_width {
                app.focus = Focus::Sidebar;
                handle_sidebar_click(app, mouse);
            } else {
                let right_start = if app.sidebar_visible {
                    app.sidebar_width + 1
                } else {
                    0
                };
                if mouse.column >= right_start {
                    // Determine if click is in editor or terminal area
                    let editor_height = if app.editor.is_open() {
                        // Editor takes top half of right pane
                        (app.terminal_area_size.1) / 2
                    } else {
                        0
                    };

                    if app.editor.is_open() && mouse.row < editor_height + 1 {
                        app.focus = Focus::Editor;
                    } else {
                        app.focus = Focus::Terminal;
                    }
                }
            }
        }
        MouseEventKind::Drag(MouseButton::Left) => {
            if app.sidebar_dragging {
                let max_width = app.terminal_area_size.0 / 2;
                let new_width = mouse.column.max(20).min(max_width);
                app.sidebar_width = new_width;
            }
        }
        MouseEventKind::Up(MouseButton::Left) => {
            app.sidebar_dragging = false;
        }
        MouseEventKind::ScrollUp => {
            if app.sidebar_visible && mouse.column < app.sidebar_width {
                match app.sidebar_tab {
                    SidebarTab::Files => {
                        app.file_tree.scroll_offset = app.file_tree.scroll_offset.saturating_sub(3);
                    }
                    SidebarTab::Search => {
                        app.search.scroll_offset = app.search.scroll_offset.saturating_sub(3);
                    }
                    SidebarTab::Git => {
                        app.git_status.scroll_offset = app.git_status.scroll_offset.saturating_sub(3);
                    }
                }
            }
        }
        MouseEventKind::ScrollDown => {
            if app.sidebar_visible && mouse.column < app.sidebar_width {
                match app.sidebar_tab {
                    SidebarTab::Files => {
                        app.file_tree.scroll_offset += 3;
                    }
                    SidebarTab::Search => {
                        app.search.scroll_offset += 3;
                    }
                    SidebarTab::Git => {
                        app.git_status.scroll_offset += 3;
                    }
                }
            }
        }
        _ => {}
    }
}

fn handle_sidebar_click(app: &mut App, mouse: MouseEvent) {
    // Check if clicking on tab bar (row 0 inside sidebar)
    if mouse.row == 0 {
        let tab_width = app.sidebar_width / 3;
        if mouse.column < tab_width {
            app.sidebar_tab = SidebarTab::Files;
        } else if mouse.column < tab_width * 2 {
            app.sidebar_tab = SidebarTab::Search;
        } else {
            app.sidebar_tab = SidebarTab::Git;
        }
        return;
    }

    // Content area click
    match app.sidebar_tab {
        SidebarTab::Files => {
            // Row 1 is the border, content starts at row 2
            let content_row = mouse.row.saturating_sub(2) as usize;
            let index = app.file_tree.scroll_offset + content_row;
            if let Some(path) = app.file_tree.click_at(index) {
                app.open_file(path);
            } else {
                // It was a directory toggle - ensure children loaded
                if let Some(node) = app.file_tree.flat.get(app.file_tree.selected) {
                    if node.is_dir {
                        let path = node.path.clone();
                        crate::utils::fs::ensure_children_loaded(
                            &mut app.file_tree.root,
                            &path,
                        );
                        app.file_tree.rebuild_flat();
                    }
                }
            }
        }
        SidebarTab::Search => {
            let content_row = mouse.row.saturating_sub(4) as usize; // account for search input
            let index = app.search.scroll_offset + content_row;
            if index < app.search.results.len() {
                app.search.selected = index;
            }
        }
        SidebarTab::Git => {
            let content_row = mouse.row.saturating_sub(2) as usize;
            let index = app.git_status.scroll_offset + content_row;
            if index < app.git_status.total_entries() {
                app.git_status.selected = index;
            }
        }
    }
}

/// Convert a crossterm key event to raw bytes suitable for writing to a PTY.
fn key_event_to_bytes(key: KeyEvent) -> Vec<u8> {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);

    match key.code {
        KeyCode::Char(c) if ctrl => {
            // Ctrl+letter maps to byte 1-26
            let byte = (c as u8).to_ascii_lowercase() - b'a' + 1;
            vec![byte]
        }
        KeyCode::Char(c) if alt => {
            let mut bytes = vec![0x1b]; // ESC
            let mut buf = [0u8; 4];
            let s = c.encode_utf8(&mut buf);
            bytes.extend_from_slice(s.as_bytes());
            bytes
        }
        KeyCode::Char(c) => {
            let mut buf = [0u8; 4];
            let s = c.encode_utf8(&mut buf);
            s.as_bytes().to_vec()
        }
        KeyCode::Enter => vec![b'\r'],
        KeyCode::Backspace => vec![0x7f],
        KeyCode::Tab => vec![b'\t'],
        KeyCode::Esc => vec![0x1b],
        KeyCode::Up => b"\x1b[A".to_vec(),
        KeyCode::Down => b"\x1b[B".to_vec(),
        KeyCode::Right => b"\x1b[C".to_vec(),
        KeyCode::Left => b"\x1b[D".to_vec(),
        KeyCode::Home => b"\x1b[H".to_vec(),
        KeyCode::End => b"\x1b[F".to_vec(),
        KeyCode::PageUp => b"\x1b[5~".to_vec(),
        KeyCode::PageDown => b"\x1b[6~".to_vec(),
        KeyCode::Delete => b"\x1b[3~".to_vec(),
        KeyCode::Insert => b"\x1b[2~".to_vec(),
        KeyCode::F(n) => match n {
            1 => b"\x1bOP".to_vec(),
            2 => b"\x1bOQ".to_vec(),
            3 => b"\x1bOR".to_vec(),
            4 => b"\x1bOS".to_vec(),
            5 => b"\x1b[15~".to_vec(),
            6 => b"\x1b[17~".to_vec(),
            7 => b"\x1b[18~".to_vec(),
            8 => b"\x1b[19~".to_vec(),
            9 => b"\x1b[20~".to_vec(),
            10 => b"\x1b[21~".to_vec(),
            11 => b"\x1b[23~".to_vec(),
            12 => b"\x1b[24~".to_vec(),
            _ => vec![],
        },
        _ => vec![],
    }
}
