mod app;
mod server;
mod downloader;
mod ui;

use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::prelude::*;
use std::io::stdout;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::app::AppState;

fn main() -> Result<()> {
    // Initialize shared state
    let state = Arc::new(Mutex::new(AppState::new()));

    // Create a Tokio runtime in a background thread
    let rt = tokio::runtime::Runtime::new()?;
    
    // Spawn the axum server and downloader loop on the Tokio runtime
    rt.spawn(server::run_server(state.clone()));
    rt.spawn(downloader::run_downloader(state.clone()));

    // Terminal setup
    stdout().execute(EnterAlternateScreen)?;
    enable_raw_mode()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    // TUI Loop
    let mut last_tick = std::time::Instant::now();
    let mut last_history_tick = std::time::Instant::now();

    loop {
        {
            let mut st = state.lock().unwrap();
            let now = std::time::Instant::now();
            
            if now.duration_since(last_tick) >= Duration::from_millis(100) {
                st.tick_count = st.tick_count.wrapping_add(1);
                last_tick = now;
            }

            if now.duration_since(last_history_tick) >= Duration::from_secs(1) {
                st.update_global_speed();
                last_history_tick = now;
            }

            if st.should_quit {
                break;
            }
        }

        terminal.draw(|f| ui::draw(f, state.clone()))?;

        // Poll non-blocking to keep UI responsive
        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(key) => {
                    if key.kind == KeyEventKind::Press {
                        let mut st = state.lock().unwrap();
                        match st.input_mode {
                            app::InputMode::Normal => match key.code {
                                KeyCode::Char('q') | KeyCode::Char('Q') => {
                                    st.should_quit = true;
                                }
                                KeyCode::Char('a') | KeyCode::Char('A') => {
                                    st.input_mode = app::InputMode::Editing;
                                    st.input.clear();
                                }
                                KeyCode::Up => st.previous(),
                                KeyCode::Down => st.next(),
                                KeyCode::Char('p') | KeyCode::Char('P') => {
                                    if let Some(selected) = st.table_state.selected() {
                                        let mut abort_id = None;
                                        if let Some(item) = st.downloads.get_mut(selected) {
                                            if item.status == app::DownloadStatus::Active {
                                                item.status = app::DownloadStatus::Paused;
                                                item.speed = 0;
                                                item.eta_seconds = None;
                                                abort_id = Some(item.id);
                                            }
                                        }
                                        if let Some(id) = abort_id {
                                            if let Some(handle) = st.task_handles.remove(&id) {
                                                handle.abort();
                                            }
                                        }
                                    }
                                }
                                KeyCode::Char('d') | KeyCode::Char('D') => {
                                    if let Some(selected) = st.table_state.selected() {
                                        if selected < st.downloads.len() {
                                            let item = st.downloads.remove(selected);
                                            if let Some(handle) = st.task_handles.remove(&item.id) {
                                                handle.abort();
                                            }
                                            let _ = std::fs::remove_file(format!("./downloads/{}", item.filename));
                                            
                                            // Adjust selection
                                            let new_len = st.downloads.len();
                                            if new_len == 0 {
                                                st.table_state.select(Some(0));
                                            } else if selected >= new_len {
                                                st.table_state.select(Some(new_len - 1));
                                            }
                                        }
                                    }
                                }
                                KeyCode::Char('r') | KeyCode::Char('R') => {
                                    if let Some(selected) = st.table_state.selected() {
                                        if let Some(item) = st.downloads.get_mut(selected) {
                                            if item.status == app::DownloadStatus::Paused || matches!(item.status, app::DownloadStatus::Failed(_)) {
                                                item.status = app::DownloadStatus::Queued;
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            },
                            app::InputMode::Editing => match key.code {
                                KeyCode::Enter => {
                                    let url = st.input.trim().to_string();
                                    if !url.is_empty() {
                                        let filename = extract_filename(&url);
                                        st.add_download(url, filename);
                                    }
                                    st.input_mode = app::InputMode::Normal;
                                }
                                KeyCode::Char(c) => {
                                    st.input.push(c);
                                }
                                KeyCode::Backspace => {
                                    st.input.pop();
                                }
                                KeyCode::Esc => {
                                    st.input_mode = app::InputMode::Normal;
                                }
                                _ => {}
                            },
                        }
                    }
                }
                Event::Paste(text) => {
                    let mut st = state.lock().unwrap();
                    if st.input_mode == app::InputMode::Editing {
                        st.input.push_str(&text);
                    }
                }
                _ => {}
            }
        }
    }

    // Teardown
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    
    Ok(())
}

fn extract_filename(url: &str) -> String {
    let without_query = url.split('?').next().unwrap_or(url);
    if let Some(last) = without_query.split('/').last() {
        if !last.is_empty() {
            return last.to_string();
        }
    }
    "downloaded_file.bin".to_string()
}
