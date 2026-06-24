document.getElementById('sendBtn').addEventListener('click', () => {
  const statusEl = document.getElementById('status');
  statusEl.innerText = "UPLOADING...";
  statusEl.style.color = "#c5c6c7";
  
  // Get current tab URL
  chrome.tabs.query({ active: true, currentWindow: true }, async (tabs) => {
    if (!tabs || tabs.length === 0) {
      statusEl.innerText = "ERROR: NO ACTIVE TAB";
      statusEl.style.color = "#ff0055";
      return;
    }

    const url = tabs[0].url;
    let filename = "page_download.html"; // Default for current page
    
    try {
      const urlObj = new URL(url);
      const parts = urlObj.pathname.split('/');
      const last = parts[parts.length - 1];
      if (last) filename = last;
    } catch (e) {}

    try {
      const response = await fetch("http://127.0.0.1:9876/add", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ url, filename })
      });
      
      if (response.ok) {
        statusEl.innerText = "TRANSMISSION SUCCESS";
        statusEl.style.color = "#66fcf1";
      } else {
        statusEl.innerText = "SERVER REJECTED (" + response.status + ")";
        statusEl.style.color = "#ff0055";
      }
    } catch (err) {
      statusEl.innerText = "PREM SERVER OFFLINE";
      statusEl.style.color = "#ff0055";
    }
  });
});
