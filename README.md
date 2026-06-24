# PREM Downloader 🚀

**PREM Downloader** is a high-performance, blazingly fast Terminal UI (TUI) download manager built in Rust. It embraces a sleek, modern **Cyberpunk 2026** aesthetic complete with vivid RGB colors, dynamic real-time sparkline graphs, and fluid active task spinners.

## 🔥 Features
- **Cyberpunk UI**: Custom 24-bit RGB layouts, thick borders, and animated spinners right in your terminal.
- **Global Bandwidth Sparkline**: Watch your network speeds in real time with an actively moving history graph.
- **Task Control (Pause/Resume/Delete)**: Built-in Tokio handlers let you instantly abort and seamlessly resume downloads via HTTP `Range` headers without wasting bytes.
- **Chrome/Edge Extension Integration**: Comes with a native Manifest V3 extension. Right-click any link or let the auto-interceptor catch native browser downloads to automatically push URLs to the background PREM server.
- **Content-Disposition Aware**: Automatically resolves the real filename directly from the server's HTTP headers.

## 📥 Installation & Setup
Ensure you have [Rust installed](https://www.rust-lang.org/tools/install).
```bash
git clone https://github.com/premdwt/prem-downloader.git
cd prem-downloader
cargo build --release
```
The optimized executable will be located in `target/release/prem.exe`.

## 🕹️ Controls
- `A` - Add a new URL manually
- `Up / Down` - Navigate the active downloads list
- `P` - Pause the selected download
- `R` - Resume the selected download
- `D` - Delete the selected download (removes from list and wipes partial files)
- `Q` - Quit the application

## 🌐 Browser Extension Setup
1. Open your Chromium-based browser (Chrome, Edge, Brave).
2. Go to your extensions page (`chrome://extensions` or `edge://extensions`) and enable **Developer Mode**.
3. Click **Load unpacked** and select the `/extension` directory inside this repository.
4. Pin the **PREM NetRunner** extension to your toolbar. Clicking on direct links or right-clicking media will now forward the task to your local PREM server (`127.0.0.1:9876`).
