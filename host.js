// The way out of the page: every file and every number comes through `ask`, answered by src/main.rs, or by look.mjs while the page is made.
// Below it stand the few calls of node that board/core.ts uses, so that the window runs the very file the board runs.
const web = globalThis.chrome?.webview, open_ = new Map();
let last = 0;
if (web) web.addEventListener("message", ({ data: { id, ok, error } }) => { const p = open_.get(id); open_.delete(id); error === undefined ? p?.[0](ok) : p?.[1](new Error(error)); });
/** Only on the iPhone, served by src/phone.rs, which says so in the page's head. */
const far = ((mark) => {
  if (!mark) return null;
  const own = Date.now, sleep = (ms) => new Promise((ok) => setTimeout(ok, ms));
  let day = "", ahead = 0, since = 0, woke = own(), queue = [];
  // The PC's clock and day count: with its own the phone would take a kit that writes every second for a silent one.
  const heed = (said) => { const [t, d] = said.split(" "); day = d; ahead = Math.abs(t - own()) > 2000 ? t - own() : 0; };
  heed(mark); Date.now = () => own() + ahead;
  document.addEventListener("visibilitychange", () => { woke = own(); });
  globalThis.navigator?.serviceWorker?.register("/sw.js").catch(() => {}); // for a start while the PC is off
  const silent = (began) => { // a short gap says nothing, nor does a request that the phone slept through
    since ||= Math.max(began, woke);
    if (own() - since < 3000 || document.getElementById("off")) return;
    const d = document.createElement("div"); d.id = "off"; d.setAttribute("role", "status"); d.innerHTML = "<h2>No answer from the PC</h2><p>It is off, asleep or out of reach.<br>This comes back by itself.</p>";
    document.documentElement.append(d); // not in <body>: the page draws that one anew
  };
  async function post(url, body, once, wait = 8000) {
    const began = own();
    try {
      const r = await fetch(url, { method: "POST", headers: once ? { "x-once": once } : {}, body: JSON.stringify(body), signal: AbortSignal.timeout(wait) });
      if (r.status === 401) { location.replace("/"); return new Promise(() => {}); } // thrown out: "/" is the code page, and it empties what the phone kept
      if (r.status < 500) {
        since = 0; document.getElementById("off")?.remove();
        if (!r.ok) throw Object.assign(new Error("The PC said no to this request"), { no: true });
        const said = await r.json(); heed(r.headers.get("x-now")); return said;
      }
    } catch (e) { if (e.no) throw e; }
    if (wait === 8000) silent(began);
    throw new Error("No answer from the PC");
  }
  const plain = ({ ok, error }) => { if (error !== undefined) throw new Error(error); return ok; };
  /** Reads of one moment travel together: with a long line it would be hundreds of requests a second. Without an answer they wait for the PC, and the page keeps its last state. */
  async function flush() {
    const all = queue; queue = [];
    for (let i = 0; i < all.length; i += 30) (async (some) => {
      for (;;) try { return (await post("/ask", some.map((s) => s.q))).forEach((a, n) => some[n].ok(a)); } catch (e) { if (e.no) return some.forEach((s) => s.ok({ error: e.message })); await sleep(1000); }
    })(all.slice(i, i + 30));
  }
  const read = (q) => new Promise((ok) => { if (queue.push({ q, ok }) === 1) setTimeout(flush); }).then(plain);
  /** Whole in one request, so that a lost net leaves nothing half done; and never sent again by itself. */
  const change = async (q) => plain(await post("/do", q, await post("/once"), q.what === "stop" ? 30_000 : 8000));
  return {
    day: () => day,
    answer: (job, yes, { what, place, file }) => change({ what: "answer", job, yes, asks: what, place, file }),
    ask(what, more) {
      if (what === "stop") return change({ what, ...more });
      if (what === "write" || what === "rm") return change({ what: "pause", on: what === "write", ...(more.path.startsWith("player/") && { in: "player" }) }); // the page writes nothing else
      return ["picture", "chat", "projects"].includes(what) ? post("/ask", [{ what, ...more }], "", 60_000).then(([a]) => plain(a)) : read({ what, ...more }); // the slow ones go alone
    },
  };
})(globalThis.document?.querySelector("meta[name=kit-phone]")?.content);
export const ask = web
  ? (what, more = {}) => new Promise((...p) => { open_.set(++last, p); web.postMessage({ ...more, id: last, what }); })
  : far ? (what, more = {}) => far.ask(what, more)
  : async (what, more = {}) => { const r = await (await fetch("/ask", { method: "POST", body: JSON.stringify({ what, ...more }) })).json(); if (r.error !== undefined) throw new Error(r.error); return r.ok; };
/** The PC's day and its yes or no, when the page is not on the PC; else nothing. */
export const pcDay = () => far?.day(), answerFar = far?.answer;

/** Files come as base64: a message carries only text. */
export const bytes = (b64) => Uint8Array.fromBase64?.(b64) ?? Uint8Array.from(atob(b64), (c) => c.charCodeAt(0)); // an iPhone before iOS 18.2 has no fromBase64

// ---- node:fs/promises, inside kit's folder: its path is "" here, and the host allows nothing outside it
export const readdir = (path) => ask("list", { path });
export const readFile = async (path) => new TextDecoder().decode(bytes(await ask("read", { path, from: 0, most: 4e6 })));
export const stat = (path) => ask("stat", { path });
export const open = async (path) => {
  const size = await stat(path);
  return { stat: async () => size, read: async (buf, _, most, from) => { const got = bytes(await ask("read", { path, from, most })); buf.set(got); return { bytesRead: got.length }; }, close: async () => {} };
};
/** A file that answers a question is always a new one: the host sees to that itself (`flag` in core.ts). */
export const writeFile = (path, text) => ask("write", { path, text });
export const link = (path, to) => ask("link", { path, to });
export const rm = (path) => ask("rm", { path });
// ---- node:path
export const join = (...p) => p.filter(Boolean).join("/");
export const basename = (p) => p.replace(/[\\/]+$/, "").split(/[\\/]/).pop();
