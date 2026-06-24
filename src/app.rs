use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use ratatui::widgets::TableState;
use tokio::task::JoinHandle;

#[derive(Clone, Debug, PartialEq)]
pub enum DownloadStatus {
    Queued,
    Active,
    Paused,
    Completed,
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct DownloadItem {
    pub id: usize,
    pub url: String,
    pub filename: String,
    pub status: DownloadStatus,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed: u64,
    pub eta_seconds: Option<u64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputMode {
    Normal,
    Editing,
}

pub struct AppState {
    pub downloads: Vec<DownloadItem>,
    pub next_id: usize,
    pub should_quit: bool,
    pub input_mode: InputMode,
    pub input: String,
    pub table_state: TableState,
    pub task_handles: HashMap<usize, JoinHandle<()>>,
    pub tick_count: usize,
    pub speed_history: Vec<u64>,
}

impl AppState {
    pub fn new() -> Self {
        let mut table_state = TableState::default();
        table_state.select(Some(0));

        Self {
            downloads: Vec::new(),
            next_id: 1,
            should_quit: false,
            input_mode: InputMode::Normal,
            input: String::new(),
            table_state,
            task_handles: HashMap::new(),
            tick_count: 0,
            speed_history: vec![0; 100], // pre-fill with zeroes for the sparkline
        }
    }

    pub fn add_download(&mut self, url: String, filename: String) {
        self.downloads.push(DownloadItem {
            id: self.next_id,
            url,
            filename,
            status: DownloadStatus::Queued,
            downloaded_bytes: 0,
            total_bytes: None,
            speed: 0,
            eta_seconds: None,
        });
        self.next_id += 1;
    }

    pub fn next(&mut self) {
        if self.downloads.is_empty() {
            return;
        }
        let i = match self.table_state.selected() {
            Some(i) => {
                if i >= self.downloads.len().saturating_sub(1) {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    pub fn previous(&mut self) {
        if self.downloads.is_empty() {
            return;
        }
        let i = match self.table_state.selected() {
            Some(i) => {
                if i == 0 {
                    self.downloads.len().saturating_sub(1)
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    pub fn update_global_speed(&mut self) {
        let mut total_speed = 0;
        for d in &self.downloads {
            if d.status == DownloadStatus::Active {
                total_speed += d.speed;
            }
        }
        // Normalize to KB/s for sparkline internal graph plotting
        self.speed_history.push(total_speed / 1024);
        if self.speed_history.len() > 100 {
            self.speed_history.remove(0);
        }
    }
}

pub type SharedState = Arc<Mutex<AppState>>;
