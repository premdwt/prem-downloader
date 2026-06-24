chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: "download-with-prem",
    title: "Download with PREM",
    contexts: ["all"]
  });
});

chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId === "download-with-prem") {
    // 1. Try native link/image URL
    let targetUrl = info.linkUrl || info.srcUrl;
    
    // 2. Fallback to highlighted text if it looks like a URL
    if (!targetUrl && info.selectionText) {
      const text = info.selectionText.trim();
      if (text.startsWith("http://") || text.startsWith("https://")) {
        targetUrl = text;
      }
    }
    
    if (targetUrl) {
      sendToPrem(targetUrl);
    } else {
      console.warn("No valid URL found to send to PREM.");
    }
  }
});

function getFilenameFromUrl(url) {
  try {
    const urlObj = new URL(url);
    const pathname = urlObj.pathname;
    const parts = pathname.split('/');
    const last = parts[parts.length - 1];
    if (last) {
      return last;
    }
  } catch (e) {}
  return "downloaded_file.bin";
}

async function sendToPrem(url, overrideFilename = null) {
  const filename = overrideFilename || getFilenameFromUrl(url);
  try {
    const response = await fetch("http://127.0.0.1:9876/add", {
      method: "POST",
      headers: {
        "Content-Type": "application/json"
      },
      body: JSON.stringify({ url, filename })
    });
    if (response.ok) {
      console.log("Successfully sent to PREM:", url);
    } else {
      console.error("Failed to send to PREM", response.status);
    }
  } catch (err) {
    console.error("Network error sending to PREM (Is the server running?)", err);
  }
}

// 3. IDM Hijack (Auto-Interception)
// Triggers anytime the browser naturally attempts to download a file
chrome.downloads.onCreated.addListener((downloadItem) => {
  const url = downloadItem.finalUrl || downloadItem.url;
  
  if (!url.startsWith("http")) return;

  // Immediately cancel the native browser download
  chrome.downloads.cancel(downloadItem.id, () => {
    console.log("Intercepted native download, forwarding to PREM:", url);
    
    // Pass the browser-resolved filename (which might be better than our URL parse)
    let extractedFilename = null;
    if (downloadItem.filename) {
      // In Chrome, downloadItem.filename is often an absolute local path 
      // e.g. "C:\Users\Name\Downloads\file.zip", so we extract the basename
      const parts = downloadItem.filename.split(/[/\\]/);
      extractedFilename = parts[parts.length - 1];
    }

    sendToPrem(url, extractedFilename);
  });
});
