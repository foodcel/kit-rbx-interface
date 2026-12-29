// Only for the start while the PC is off: without it iOS shows its own error page. It keeps no data.
const OFF = `<!doctype html><html lang="en"><meta charset="utf-8"><title>Kit</title><meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"><meta name="apple-mobile-web-app-status-bar-style" content="black-translucent">
<style>body{margin:0;height:100dvh;display:grid;place-content:center;text-align:center;padding:32px;box-sizing:border-box;background:#1a1a1a;color:#ededed;font:14px/20px -apple-system,"Segoe UI",sans-serif}h2{font-size:20px;line-height:26px;margin:0}p{color:#a3a3a3;margin:8px 0 0}</style>
<h2>No answer from the PC</h2><p>It is off, asleep or out of reach.<br>This comes back by itself.</p>
<script>setInterval(()=>fetch("/",{cache:"no-store",signal:AbortSignal.timeout(4000)}).then((r)=>r.ok&&location.reload(),()=>{}),3000)</script></html>`;
const off = () => new Response(OFF, { headers: { "content-type": "text/html; charset=utf-8" } });
addEventListener("install", () => skipWaiting());
addEventListener("activate", (e) => e.waitUntil(clients.claim()));
addEventListener("fetch", (e) => { if (e.request.mode === "navigate") e.respondWith(fetch(e.request, { signal: AbortSignal.timeout(6000) }).then((r) => (r.status >= 500 ? off() : r), off)); });
