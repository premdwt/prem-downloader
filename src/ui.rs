use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph, Row, Table, Cell, BorderType, Clear, Sparkline},
};

const NEON_CYAN: Color = Color::Rgb(0, 243, 255);
const HOT_PINK: Color = Color::Rgb(255, 0, 60);
const VIVID_GREEN: Color = Color::Rgb(0, 255, 102);
const DIM_GRAY: Color = Color::Rgb(80, 80, 80);
use crate::app::{SharedState, DownloadStatus, InputMode};

pub fn draw(f: &mut Frame, state: SharedState) {
    let size = f.size();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),
            Constraint::Min(10),
            Constraint::Length(1),
        ])
        .split(size);

    // --- HEADER ---
    let ascii_art = "
  _____   _____  ______  __  __ 
 |  __ \\ |  __ \\|  ____||  \\/  |
 | |__) || |__) | |__   | \\  / |
 |  ___/ |  _  /|  __|  | |\\/| |
 | |     | | \\ \\| |____ | |  | |
 |_|     |_|  \\_\\______||_|  |_|
";
    
    let header_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    let banner = Paragraph::new(ascii_art)
        .style(Style::default().fg(NEON_CYAN).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Left);
    
    let mut st = state.lock().unwrap();
    
    let mut total_speed = 0;
    let mut active_count = 0;
    let mut queued_count = 0;

    for d in &st.downloads {
        match d.status {
            DownloadStatus::Active => {
                active_count += 1;
                total_speed += d.speed;
            }
            DownloadStatus::Queued => queued_count += 1,
            _ => {}
        }
    }

    let speed_str = format_speed(total_speed);
    
    let stats_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Length(4)])
        .split(header_layout[1]);

    let global_stats_text = vec![
        Line::from(vec![
            Span::styled("TOTAL SPEED: ", Style::default().fg(Color::DarkGray)),
            Span::styled(speed_str, Style::default().fg(VIVID_GREEN).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("ACTIVE: ", Style::default().fg(Color::DarkGray)),
            Span::styled(format!("{} ", active_count), Style::default().fg(NEON_CYAN)),
            Span::styled("| QUEUED: ", Style::default().fg(Color::DarkGray)),
            Span::styled(format!("{} ", queued_count), Style::default().fg(NEON_CYAN)),
        ]),
    ];
    let stats = Paragraph::new(global_stats_text).alignment(Alignment::Right);

    let max_speed = st.speed_history.iter().copied().max().unwrap_or(1).max(1);

    let sparkline = Sparkline::default()
        .block(Block::default().title(" Bandwidth ").borders(Borders::ALL).border_type(BorderType::Rounded).border_style(Style::default().fg(DIM_GRAY)))
        .data(&st.speed_history)
        .max(max_speed)
        .style(Style::default().fg(NEON_CYAN));

    f.render_widget(banner, header_layout[0]);
    f.render_widget(stats, stats_layout[0]);
    f.render_widget(sparkline, stats_layout[1]);

    // --- MAIN LIST ---
    let header_cells = ["File Name", "Progress", "%", "Size", "Speed", "ETA"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(NEON_CYAN).add_modifier(Modifier::BOLD)));
    let header = Row::new(header_cells).height(1).bottom_margin(1);

    let spinners = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
    let spinner = spinners[st.tick_count % spinners.len()];

    let mut rows = Vec::new();
    for d in &st.downloads {
        let is_paused = d.status == DownloadStatus::Paused;
        let base_style = if is_paused { Style::default().fg(DIM_GRAY) } else { Style::default().fg(Color::White) };
        
        let prefix = if d.status == DownloadStatus::Active { format!("{} ", spinner) } else { "".to_string() };
        let name_cell = Cell::from(format!("{}{}", prefix, d.filename)).style(base_style);
        
        let pct = if let Some(tot) = d.total_bytes {
            if tot > 0 {
                (d.downloaded_bytes as f64 / tot as f64) * 100.0
            } else {
                0.0
            }
        } else {
            0.0
        };
        
        let pct_str = match d.status {
            DownloadStatus::Failed(_) => "ERR".to_string(),
            _ => format!("{:.0}%", pct),
        };
        
        let bar_width = 20;
        let filled = ((pct / 100.0) * bar_width as f64).round() as usize;
        let filled = filled.min(bar_width);
        let empty = bar_width - filled;
        
        let bar_str = format!("{}{}", "█".repeat(filled), "░".repeat(empty));
        let bar_color = match d.status {
            DownloadStatus::Completed => VIVID_GREEN,
            DownloadStatus::Active => NEON_CYAN,
            DownloadStatus::Failed(_) => HOT_PINK,
            DownloadStatus::Queued => DIM_GRAY,
            DownloadStatus::Paused => DIM_GRAY,
        };
        let bar_cell = Cell::from(bar_str).style(Style::default().fg(bar_color));
        let pct_cell = Cell::from(pct_str).style(Style::default().fg(bar_color));

        let size_str = if let Some(tot) = d.total_bytes {
            format!("{} / {}", format_bytes(d.downloaded_bytes), format_bytes(tot))
        } else {
            format!("{}", format_bytes(d.downloaded_bytes))
        };
        let size_cell = Cell::from(size_str).style(Style::default().fg(Color::DarkGray));

        let speed_cell = match d.status {
            DownloadStatus::Active => Cell::from(format_speed(d.speed)).style(Style::default().fg(NEON_CYAN)),
            DownloadStatus::Failed(_) => Cell::from("FAILED").style(Style::default().fg(HOT_PINK)),
            DownloadStatus::Paused => Cell::from("PAUSED").style(Style::default().fg(DIM_GRAY)),
            _ => Cell::from("0 B/s").style(Style::default().fg(DIM_GRAY)),
        };

        let eta_cell = match &d.status {
            DownloadStatus::Completed => Cell::from("Done").style(Style::default().fg(VIVID_GREEN)),
            DownloadStatus::Failed(e) => Cell::from(e.clone()).style(Style::default().fg(HOT_PINK)),
            DownloadStatus::Queued => Cell::from("Queued").style(Style::default().fg(DIM_GRAY)),
            DownloadStatus::Paused => Cell::from("Paused").style(Style::default().fg(DIM_GRAY)),
            DownloadStatus::Active => {
                if let Some(secs) = d.eta_seconds {
                    Cell::from(format_eta(secs)).style(Style::default().fg(NEON_CYAN))
                } else {
                    Cell::from("...").style(Style::default().fg(NEON_CYAN))
                }
            }
        };

        rows.push(Row::new(vec![name_cell, bar_cell, pct_cell, size_cell, speed_cell, eta_cell]));
    }

    let widths = [
        Constraint::Percentage(30),
        Constraint::Percentage(20),
        Constraint::Percentage(5),
        Constraint::Percentage(20),
        Constraint::Percentage(10),
        Constraint::Percentage(15),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .title(" Downloads ")
                .title_style(Style::default().fg(NEON_CYAN).add_modifier(Modifier::BOLD))
                .borders(Borders::ALL)
                .border_type(BorderType::Thick)
                .border_style(Style::default().fg(NEON_CYAN)),
        )
        .highlight_style(Style::default().bg(DIM_GRAY).fg(NEON_CYAN).add_modifier(Modifier::BOLD))
        .highlight_symbol(">> ")
        .column_spacing(2);

    f.render_stateful_widget(table, chunks[1], &mut st.table_state);

    // --- FOOTER / STATUS BAR ---
    let footer_text = " [▲/▼] Select   [A] Add URL   [P] Pause   [R] Resume   [D] Delete   [Q] Quit ";

    let footer = Paragraph::new(footer_text)
        .style(Style::default().fg(Color::Black).bg(NEON_CYAN).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center);

    f.render_widget(footer, chunks[2]);

    if st.input_mode == InputMode::Editing {
        let area = centered_rect(60, 20, size);
        f.render_widget(Clear, area);

        let input_block = Block::default()
            .title(" Add Download URL (Enter to Submit, Esc to Cancel) ")
            .title_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Yellow));
        
        let input_text = Paragraph::new(st.input.as_str())
            .style(Style::default().fg(Color::White))
            .block(input_block);

        f.render_widget(input_text, area);

        // Place cursor
        let text_len = st.input.chars().count() as u16;
        let x = area.x + 1 + text_len;
        let y = area.y + 1;
        f.set_cursor(x, y);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

fn format_speed(bytes_per_sec: u64) -> String {
    format!("{}/s", format_bytes(bytes_per_sec))
}

fn format_eta(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{:02}:{:02}:{:02}", h, m, s)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}
