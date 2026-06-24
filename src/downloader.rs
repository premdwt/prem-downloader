use crate::app::{DownloadStatus, SharedState};
use futures_util::StreamExt;
use reqwest::Client;
use std::time::Instant;
use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt;
use tokio::time::{sleep, Duration};

pub async fn run_downloader(state: SharedState) {
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .unwrap();
    
    // Ensure downloads directory exists
    let _ = fs::create_dir_all("./downloads").await;

    loop {
        // Find a queued download
        let mut queued_item = None;
        {
            let mut st = state.lock().unwrap();
            if let Some(item) = st.downloads.iter_mut().find(|d| d.status == DownloadStatus::Queued) {
                item.status = DownloadStatus::Active;
                queued_item = Some(item.clone());
            }
        }

        if let Some(item) = queued_item {
            let state_clone = state.clone();
            let client_clone = client.clone();
            
            // Spawn a task for the download so we can process multiple queue items
            let handle = tokio::spawn(async move {
                let id = item.id;
                if let Err(e) = download_file(state_clone.clone(), client_clone, item.id, &item.url, &item.filename).await {
                    let err_msg = format!("Download failed for {}: {:#?}", item.url, e);
                    if let Ok(mut log_file) = tokio::fs::OpenOptions::new().create(true).append(true).open("prem_error.log").await {
                        let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
                        let _ = log_file.write_all(format!("[{}] {}\n\n", timestamp, err_msg).as_bytes()).await;
                    }

                    let mut st = state_clone.lock().unwrap();
                    if let Some(d) = st.downloads.iter_mut().find(|d| d.id == id) {
                        d.status = DownloadStatus::Failed(e.to_string());
                        d.speed = 0;
                        d.eta_seconds = None;
                    }
                    st.task_handles.remove(&id);
                }
            });
            state.lock().unwrap().task_handles.insert(item.id, handle);
        }

        sleep(Duration::from_millis(500)).await;
    }
}

async fn download_file(
    state: SharedState,
    client: Client,
    id: usize,
    url: &str,
    filename: &str,
) -> anyhow::Result<()> {
    let mut actual_filename = filename.to_string();
    let filepath = format!("./downloads/{}", actual_filename);
    
    let mut existing_bytes = 0;
    if let Ok(metadata) = tokio::fs::metadata(&filepath).await {
        existing_bytes = metadata.len();
    }

    let mut req = client.get(url);
    if existing_bytes > 0 {
        req = req.header(reqwest::header::RANGE, format!("bytes={}-", existing_bytes));
    }

    let res = req.send().await?;

    if existing_bytes == 0 {
        if let Some(disp) = res.headers().get(reqwest::header::CONTENT_DISPOSITION) {
            if let Ok(disp_str) = disp.to_str() {
                if let Some(idx) = disp_str.find("filename=") {
                    let rest = &disp_str[idx + 9..];
                    let mut name = rest.split(';').next().unwrap_or(rest).trim();
                    if name.starts_with('"') && name.ends_with('"') && name.len() >= 2 {
                        name = &name[1..name.len() - 1];
                    }
                    if !name.is_empty() {
                        actual_filename = name.to_string();
                    }
                }
            }
        }
    }

    let filepath = format!("./downloads/{}", actual_filename);

    let total_size = if res.status() == reqwest::StatusCode::PARTIAL_CONTENT {
        res.content_length().map(|len| len + existing_bytes)
    } else {
        existing_bytes = 0;
        res.content_length()
    };

    {
        let mut st = state.lock().unwrap();
        if let Some(d) = st.downloads.iter_mut().find(|d| d.id == id) {
            d.total_bytes = total_size;
            d.filename = actual_filename.clone();
        }
    }

    let mut file = if existing_bytes > 0 {
        tokio::fs::OpenOptions::new().append(true).open(&filepath).await?
    } else {
        File::create(&filepath).await?
    };

    let mut stream = res.bytes_stream();

    let mut downloaded: u64 = existing_bytes;
    let mut last_update = Instant::now();
    let mut bytes_since_last_update: u64 = 0;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        file.write_all(&chunk).await?;
        
        let chunk_len = chunk.len() as u64;
        downloaded += chunk_len;
        bytes_since_last_update += chunk_len;

        let now = Instant::now();
        let elapsed = now.duration_since(last_update).as_secs_f64();
        
        if elapsed >= 0.5 { // Update speed/ETA twice a second
            let speed = (bytes_since_last_update as f64 / elapsed) as u64;
            let eta = if speed > 0 {
                total_size.map(|total| (total.saturating_sub(downloaded)) / speed)
            } else {
                None
            };

            {
                let mut st = state.lock().unwrap();
                if let Some(d) = st.downloads.iter_mut().find(|d| d.id == id) {
                    d.downloaded_bytes = downloaded;
                    d.speed = speed;
                    d.eta_seconds = eta;
                }
            }

            last_update = now;
            bytes_since_last_update = 0;
        }
    }

    {
        let mut st = state.lock().unwrap();
        if let Some(d) = st.downloads.iter_mut().find(|d| d.id == id) {
            d.downloaded_bytes = downloaded;
            d.status = DownloadStatus::Completed;
            d.speed = 0;
            d.eta_seconds = None;
        }
        st.task_handles.remove(&id);
    }

    Ok(())
}
