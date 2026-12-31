// The page: once a second it reads what goes on (board/core.ts) and draws what has changed. It writes only the owner's own clicks:
// a yes or a no, the pause, a stop.
import { answerFar, ask, bytes, join, pcDay, readdir, readFile } from "./host.js";
import { Day, dayFile, jobView, live, pause, respond } from "./board/core.ts";

const esc = (s) => String(s ?? "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const short = (s, n) => (s.length > n ? `${s.slice(0, n - 1)}…` : s), many = (n, one, more = `${one}s`) => `${n.toLocaleString("en")} ${n === 1 ? one : more}`;
const sum = (l, f) => l.reduce((n, x) => n + f(x), 0), MINUTE = 60_000, HOUR = 60 * MINUTE;
let watchmaker = null; // kept: a new one for each row is slow. After a sleep a new one, he may wake up in another time zone
document.addEventListener("visibilitychange", () => { watchmaker = null; });
const clock = (t) => (watchmaker ??= new Intl.DateTimeFormat("en-US", { hour: "numeric", minute: "2-digit" })).format(t).toLowerCase(), hour = (h) => `${h % 12 || 12} ${h < 12 || h === 24 ? "am" : "pm"}`;
const span = (ms) => { const s = Math.max(0, Math.round(ms / 1000)); return s < 60 ? `${s} s` : s < 3600 ? `${Math.floor(s / 60)} min` : `${Math.floor(s / 3600)} h ${String(Math.floor((s % 3600) / 60)).padStart(2, "0")} min`; };
/** How long a job runs, like a stopwatch: "0:43", "1:12". */
const watch = (ms) => { const s = Math.max(0, Math.round(ms / 1000)); return s < 3600 ? `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}` : span(ms); };
const kept = (k, v) => { if (v === undefined) try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } localStorage.setItem(k, JSON.stringify(v)); };

// ---- What the page knows
const ui = { view: kept("view") ?? "list", players: kept("players") ?? "wall", page: "now", job: null, need: "", review: null, shots: [], failing: false, only: "", cpu: false, sure: 0, stopping: 0, paused: {}, says: "", at: "" };
/** A job that has ended stays so long, to show how: page.html fades it in the last of that time. */
const STAYS = 2500;
let day = null, l = null, gone = [], known = {}, error = "", pc = null, before = null, samples = (kept("load") ?? []).filter((s) => s[0] > Date.now() - 24 * HOUR);
const chats = new Map(kept("chats")), jobs = new Map(), pictures = new Map(), broken = new Set();
const OTHER = "Other";
/** The tool of the Roblox Player writes kit's files into a folder of its own (player.md). Its jobs get numbers, keys and pictures' paths of their own, here and nowhere else. */
const THEIRS = 1e9, home = (job) => (job > THEIRS ? "player" : ""), dir = (job) => join(home(job), "jobs", String(job % THEIRS));
const theirs = (r) => ({ ...r, job: r.job + THEIRS, key: `player\n${r.key}`, ...(r.picture && { picture: `player/${r.picture}` }) });
/** `open`: one for each player that is open, with its job or free. */
let player = { open: [], running: [], waiting: 0, runs: new Map(), day: null, paused: false };
const lastRun = (key) => day.runs.get(key) ?? player.runs.get(key);
/** What he calls things: the chat's name and its project in Cloudroom. A chat it does not know has no name, and its jobs stand under "Other". */
const nameOf = (id) => chats.get(id)?.title ?? "", gameOf = (id) => chats.get(id)?.game || OTHER, from = (j) => line(gameOf(j.chat) === OTHER ? "" : gameOf(j.chat), nameOf(j.chat));
const inOrder = (a, b) => (a === OTHER) - (b === OTHER) || a.localeCompare(b, "en", { numeric: true });

let whole = false;
/** This PC, every 10 s, and one point a minute for the graph: [when, GB in use, % busy, GB of the Studios, % of the Studios]. */
async function measure(now) {
  if (pc?.cpu >= 0 && now - pc.at < 10_000) return;
  const p = await ask("pc"), cpu = before && p.all > before.all ? ((p.busy - before.busy) / (p.all - before.all)) * 100 : (pc?.cpu ?? -1);
  before = p; pc = { at: now, total: p.total, used: p.total - p.free, cpu, cores: p.cores };
  // The phone sleeps, the PC does not: the PC's own hours at every start, after a sleep, and again until they have come. Else a hole in the phone's copy would stay for a day.
  if (pcDay() && (!whole || now - (samples.at(-1)?.[0] ?? 0) > 2 * MINUTE)) { const all = await ask("hours").catch(() => null); whole = !!all; samples = all ?? samples; }
  if (cpu < 0 || now - (samples.at(-1)?.[0] ?? 0) < MINUTE) return;
  samples = [...samples.filter((s) => s[0] > now - 24 * HOUR), [now, pc.used, cpu, l?.studios?.gb ?? 0, ((l?.studios?.cpu ?? 0) / p.cores) * 100].map((n) => Math.round(n * 100) / 100)];
  kept("load", samples);
}
/** Names and to-do lists come from Cloudroom, one chat after the other: it is slow. The ones at work every two minutes, the others every half hour. */
let asking = false;
async function names() {
  if (asking) return;
  asking = true; let read = false;
  for (;;) {
    const now = Date.now(), busy = new Set([...l.running, ...player.running, ...l.waiting, ...l.asks].map((j) => j.chat)), id = [...busy, ...day.chats.keys(), ...(player.day?.chats.keys() ?? [])].find((c) => c.startsWith("thr_") && now - (chats.get(c)?.read ?? 0) > (busy.has(c) ? 2 : 30) * MINUTE);
    if (!id || document.hidden) break;
    const c = await ask("chat", { chat: id }).catch(() => null), had = chats.get(id);
    if (c?.project && !(c.project in known)) known = await ask("projects").catch(() => known);
    read = true; chats.delete(id); chats.set(id, { title: c?.title || had?.title || "", game: known[c?.project] ?? had?.game ?? "", todos: c?.todos ?? had?.todos ?? [], read: now });
    draw();
  }
  if (read) kept("chats", [...chats].slice(-80));
  asking = false;
}
/** A running job's own steps and pictures: its text never changes, its folder does. */
async function look(j) {
  const had = jobs.get(j.job), runs = j.part !== undefined;
  if (had?.answer || (had && Date.now() - had.read < 3000)) return;
  jobs.set(j.job, { steps: [], ...had, read: Date.now() });
  // While it runs only new pictures can come: its text is read once, its answer when it has ended.
  const [names, v] = await Promise.all([runs ? readdir(dir(j.job)).catch(() => null) : null, runs && had?.text ? had : jobView(home(j.job), j.job % THEIRS)]);
  if (had?.text && !(runs ? names : v.text)) return; // not read: what was there stays
  const pictures = names ? names.filter((n) => /\.(png|jpe?g)$/i.test(n)).sort((a, b) => a.localeCompare(b, "en", { numeric: true })) : v.pictures;
  jobs.set(j.job, { ...v, pictures, steps: had?.steps?.length ? had.steps : stepsOf(v.text, v.nth), read: Date.now() });
  if (jobs.size > 60) jobs.delete(jobs.keys().next().value);
}

/** A picture as a small blob: the files are up to 4,000 pixels wide. `null` while it comes and when there is none. Three come at a time. */
let coming = 0, came = "";
function thumb(path, at) {
  if (!path) return null;
  const key = `${path}|${at}`, had = pictures.get(key);
  if (had !== undefined || coming > 2) return had ?? null;
  pictures.set(key, null); coming++;
  ask("picture", { path }).then(async (b64) => {
    const map = await createImageBitmap(new Blob([bytes(b64)]), { resizeWidth: 800, resizeQuality: "medium" }), c = new OffscreenCanvas(map.width, map.height);
    c.getContext("2d").drawImage(map, 0, 0); map.close();
    pictures.set(key, came = URL.createObjectURL(await c.convertToBlob({ type: "image/jpeg", quality: 0.8 }))); broken.delete(path);
    if (pictures.size > 160) { const [k, url] = pictures.entries().next().value; if (url) URL.revokeObjectURL(url); pictures.delete(k); }
  }).catch(() => { broken.add(path); setTimeout(() => pictures.delete(key), 10_000); }).finally(() => { coming--; draw(); came = ""; }); // half written, or gone: another try later
  return null;
}
/** The pictures of a job, the newest last: of the run before, then its own. `any`: one is there or comes, its place is kept free. `old`: the one on top is not of this run: of which, and when it was taken. */
function pictureOf(j) {
  const ended = j.run ?? (j.part === undefined ? j : null), run = ended ?? lastRun(j.key), own = j.part === undefined ? [] : (jobs.get(j.job)?.pictures ?? []).slice(-2);
  const all = [[run?.picture, run?.picture_at], ...own.map((n) => [`${dir(j.job)}/${n}`, 0])].filter((p) => p[0]).map(([path, at]) => ({ url: thumb(path, at), path, at })), here = all.filter((p) => p.url), at = here.at(-1)?.at;
  return { any: all.some((p) => !broken.has(p.path)), urls: here.slice(-2).map((p) => p.url), old: at && at !== ended?.at ? [ended ? "Earlier run" : "Last run", clock(at)] : null };
}

/** kit's words for a step, as a person says them. The words are those of src/job.rs. */
const SAY = [
  [/^(edit|change|build)\b/, () => "Edits the place"], [/^(server|run|play|lua|luau|code|script|exec|eval|assert|check|expect|print|return|until|waituntil|waitfor)\b *(until\b)? *(.*)/, (_, w, u, r) => (u || /until|waitfor/.test(w) ? "Waits for a check" : "Runs a check on the server")],
  [/^(client|local|localscript)\b *(player=(\d+))? *(until\b)? *(.*)/, (_, w, p, n, u, r) => (u ? "Waits for a check" : `Runs a check as player ${n ?? 1}`)], [/^(game|start|launch)\b.*?(players=(\d+))?/, (m) => { const n = /players=(\d+)/.exec(m.input)?.[1]; return n > 1 ? `Starts the game with ${n} players` : "Starts the game"; }],
  [/^(key|press|hold|keypress|keydown|move|walk) +(\S+) *(\d+m?s)?/, (_, w, k, t) => (t ? `Holds ${k} for ${t.replace(/(\d)(m?s)/, "$1 $2")}` : `Presses ${k}`)], [/^(type|input|text) +(.*)/, (_, w, t) => `Types “${t.replace(/^"|"$/g, "")}”`],
  [/^(click|tap|button) +(.*)/, (_, w, t) => `Clicks “${t.replace(/^"|"$/g, "")}”`], [/^(hover|mouse) +(.*)/, (_, w, t) => `Points at “${t.replace(/^"|"$/g, "")}”`], [/^(wait|sleep|delay|pause)\b *(\S*)/, (_, w, t) => `Waits ${t.replace(/(\d)(m?s)$/, "$1 $2")}`],
  [/^(shot|screenshot|screen|picture|image|photo|capture|snapshot|look)\b/, () => "Takes a picture"], [/^(noerrors|errors|error|log|logs|console|output)\b/, () => "Looks for errors"], [/^(save|store|write)\b/, () => "Saves the place"], [/^(keep|stay)\b/, () => "Keeps the game open"], [/^(diff|compare)\b/, () => "Compares two places"],
  [/^(tree|list|ls|outline|contents|explorer|dump|read|source|sources|scripts|hierarchy)\b/, () => "Reads the place"], [/^(pull|sync)\b/, () => "Takes the edits home"], [/^(publish|upload|deploy)\b/, (m) => (/\bdraft\b/.test(m.input) ? "Saves a draft on Roblox" : "Publishes")], [/^cloud\b/, () => "Runs in Roblox's cloud"], [/^(studio|tool|mcp) +(\S+)/, (_, w, t) => `Uses ${t.replaceAll("_", " ")}`],
];
function say(text) {
  for (const [r, f] of SAY) { const m = r.exec(text); if (m) return f.length === 1 ? f(m) : f(...m); }
  return text ? text[0].toUpperCase() + text.slice(1) : "";
}
/** The steps of the `nth` job of a text: each line that begins with `--@`. */
function stepsOf(text, nth) {
  const all = [[]];
  for (const line of text.split("\n")) { const w = /^\s*--@\s*(.*\S)/.exec(line)?.[1]; if (!w) continue; if (/^(job|title|name)\b/.test(w)) { if (all.at(-1).length || all.length > 1 || all.named) all.push([]); all.named = true; } else all.at(-1).push(say(w)); }
  return all[nth] ?? all[0];
}
/** "3 of 5: click Buy": where a running job is. */
const stepOf = (j) => { const m = /^(\d+) of (\d+): (.*)$/s.exec(j.part); return m ? { at: +m[1], of: +m[2], say: say(m[3]) } : { at: 0, of: 0, say: j.part[0].toUpperCase() + j.part.slice(1) }; };

/** Every game of today: what is done, who works on it, the steps out of its chats' to-do lists. */
function games(stuck) {
  const all = new Map(), get = (name) => all.get(name) ?? all.set(name, { name, jobs: 0, ms: 0, ids: new Set(), last: 0, running: [], asks: null, stuck: null }).get(name);
  for (const c of day.chats.values()) { const g = get(gameOf(c.id)); g.jobs += c.done; g.ms += c.ms; g.last = Math.max(g.last, c.last); g.ids.add(c.id); }
  for (const j of l.running) { const g = get(gameOf(j.chat)); g.running.push(j); g.ids.add(j.chat); }
  for (const j of l.asks) { const g = get(gameOf(j.chat)); g.asks = j; g.ids.add(j.chat); }
  for (const s of stuck) get(gameOf(s.id)).stuck = s;
  return [...all.values()].map((g) => { const todos = [...g.ids].flatMap((id) => chats.get(id)?.todos ?? []); return { ...g, chats: g.ids.size, all: todos.length, done: todos.filter((t) => t.status === "completed").length }; }).sort((a, b) => inOrder(a.name, b.name));
}
/** The jobs that keep failing, each with its last run. */
const failing = (d) => (d?.chatList(Date.now()) ?? []).flatMap((c) => { const run = c.stuck && d.runs.get(c.stuck.key); return run ? [{ ...c, run }] : []; });
/** What a publish is called: by its folder, which is the exact one, in the game's spelling when both say the same. */
const called = (a) => { const plain = (t) => t.toLowerCase().replace(/[^\p{L}\p{N}]/gu, ""), game = gameOf(a.chat); return plain(game) === plain(a.folder) ? game : a.folder; };
/** The question in one line: the bar at the bottom and the sheet say the same. */
const question = (a) => (a.what === "publish" ? `Publish ${called(a)}?` : a.what === "draft" ? `Save ${called(a)} on Roblox?` : `Run ${called(a)} in Roblox's cloud?`);
/** What kit itself knows of the folder that asks, whatever its agent says: today's jobs, each with its last run. */
const jobsOf = (a) => [...day.runs.values()].filter((r) => r.folder.toLowerCase() === a.folder.toLowerCase()), badNames = (all) => [...new Set(all.filter((r) => !r.ok).map((r) => r.title))], stillFail = (n) => `${count(n)} of its jobs still ${n === 1 ? "fails" : "fail"}`;
/** Its files cannot be read, and not only for a moment. */
const unread = () => error && Date.now() - l.at > 5000;
/** What waits for his answer: that stands in the bar. What keeps failing stands at its job. */
const forHim = (list) => list.filter((n) => !n.stuck);
/** What needs him, the most pressing first, and what keeps failing. */
function needs(stuck) {
  return [
    ...(unread() ? [{ title: "kit's folder cannot be read", text: error }] : []),
    ...(ui.says && !ui.job && !ui.review ? [{ title: "That did not work", text: ui.says }] : []),
    ...(l.stale !== null ? [{ title: "kit does not answer", text: l.stale ? `since ${clock(l.stale)}, and jobs wait` : "and jobs wait" }] : []),
    ...l.trouble.map((t) => ({ title: t.say, text: `since ${clock(t.since)}` })),
    ...l.asks.map((a) => { const all = jobsOf(a), n = badNames(all).length; return { title: question(a), text: n ? stillFail(n) : all.length && l.stale === null ? (busyOf(a) ? "Its jobs pass so far" : "None of its jobs fail") : a.say, go: `review:${a.job}`, button: "Review" }; }),
    ...stuck.map((s) => ({ title: s.run.title, text: `Same error ${s.stuck.n} times`, go: `job:${s.run.job}`, key: s.run.key, stuck: s.stuck })),
  ];
}

// ---- How it draws
const icon = (d) => `<svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.4"><path d="${d}"/></svg>`, CLOSE = icon("M1 1L9 9M9 1L1 9"), TICK = icon("M1 5.5L4 8L9 2"), NEXT = icon("M3 1L7 5L3 9");
/** The tabs of a phone: what goes on, who plays, what is done, the PC. */
const TABS = Object.fromEntries(Object.entries({ now: '<path d="M3 12h4l3-7.5 4 15 3-7.5h4"/>', player: '<rect x="2.5" y="6.5" width="19" height="11" rx="4.5"/><path d="M8 10v4M6 12h4M15 13.2v.1M18 10.7v.1"/>', done: '<circle cx="12" cy="12" r="8.7"/><path d="M8.3 12.3l2.5 2.5 4.9-5.3"/>', pc: '<rect x="3" y="4.5" width="18" height="12" rx="2"/><path d="M9 20h6M12 16.5V20"/>' }).map(([k, d]) => [k, `<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`]));
/** `old`: of an earlier run. */
const frame = (urls, more = "") => `<div class="pic">${urls.map((u) => `<i ${u === came ? 'class="new"' : ""} data-key="${u}" style="background-image:url(${u})"></i>`).join("")}${more}</div>`;
const label = (t) => `<div class="cap label">${t}</div>`, fact = (a, b, c = "") => `<div class="fact"><span class="soft">${a}</span><span class="copy ${c}">${esc(b)}</span></div>`;
/** All of a text, in its scrolling well. */
const full = (t) => `<div class="well out copy">${esc(t.length > 20_000 ? `${t.slice(0, 20_000)}\nCut here` : t)}</div>`;
const seg = (list) => `<div class="seg">${list.map(([go, t, on]) => `<button data-do="${go}" class="${on ? "on" : ""}">${t}</button>`).join("")}</div>`;
const head = (t, sub, right = "") => `<div class="head"><div class="sum"><h1 class="cut num">${t}</h1><div class="soft cut">${sub}</div></div>${right}</div>`;
/** Of a long list only the seven around the one it is at, and how many more there are. */
const stepList = (steps, at, icon = NEXT) => {
  const n = steps.length, row = (is, mark, t) => `<div class="row step ${is}">${mark}<span class="cut">${esc(t)}</span></div>`;
  let from = n > 9 ? Math.min(Math.max(at - 4, 0), n - 7) : 0; if (from < 2) from = 0;
  let to = n > 9 ? from + 7 : n; if (n - to < 2) to = n;
  return (from ? row("soft", TICK, `${from} done`) : "") + steps.slice(from, to).map((t, k) => { const i = from + k; return row(i + 1 === at ? "now" : "soft", t && i + 1 < at ? TICK : i + 1 === at ? icon : "<i></i>", t); }).join("") + (to < n ? row("soft", "<i></i>", `${n - to} more`) : "");
};
const stuckOn = (list, j) => list.find((n) => n.key === j.key);
const line = (...parts) => parts.filter(Boolean).join(" · ");
/** What the line waits for: "memory", "the processor" ("the processor is full: 9 Studios burn 14.2 of 16"), "a free Studio" (kit says "needs 1 more Studio, 0 to give: Studio lets this PC open 12 at most, 12 are open"), else kit's own words. */
const lacks = (w) => (l.paused ? "until you resume" : /needs [\d.]+ GB/.test(w.why) ? "for memory" : /needs \d+ more Studio/.test(w.why) ? "for a free Studio" : /^the processor/.test(w.why) ? "for the processor" : /^its Studio starts/.test(w.why) ? (w.why.includes("slow") ? "for a Studio, Roblox is slow" : "for a Studio to start") : /^kit has not/.test(w.why) ? "for kit to start" : /^waits for the first job/.test(w.why) ? (w.why.includes("same place") ? "for the same place" : "for the first job on a big new place") : `(${w.why})`);
/** Who waits, one entry for each reason, and all of it in one line: "40 waiting for a free Studio", "47 waiting · 40 for a free Studio · 7 for memory". */
const lineUp = () => [...Map.groupBy(l.waiting, lacks)], count = (n) => n.toLocaleString("en"), inLine = (all) => (all.length > 1 ? line(`${count(sum(all, (w) => w[1].length))} waiting`, ...all.map(([on, jobs]) => `${count(jobs.length)} ${on}`)) : all.map(([on, jobs]) => `${count(jobs.length)} waiting ${on}`).join(""));
/** The size of the window, and what a phone (or a window as narrow) has no room for: the town. The players have a choice of their own. */
const phone = () => innerWidth <= 560, tall = () => globalThis.innerHeight ?? 760, view = () => (ui.page === "player" ? ui.players : phone() && ui.view === "town" ? "list" : ui.view);
const views = () => seg([["list", "List"], ["wall", "Wall"], ...(phone() || ui.page === "player" ? [] : [["town", "Town"]])].map(([v, t]) => [`view:${v}`, t, view() === v]));

/** How a job stands, in one line: what it does, what keeps failing, or how it ended. */
function stand(j, list) {
  if (j.free) return { say: "", bar: "" };
  const s = stepOf(j), bad = stuckOn(list, j), is = j.run;
  return { loud: is ? !is.ok : bad, bar: s.of && !is ? `<div class="bar" style="--n:${s.of > 12 ? 1 : s.of}"><i style="transform:scaleX(${((s.at - 0.5) / s.of).toFixed(3)})"></i></div>` : "", say: ui.stopping === j.job ? "<span>Stopping</span>" : is ? (is.ok ? `<span class="row tight end">${TICK}Passed</span>` : `<span class="row tight end bad">${CLOSE}<span class="cut">${esc(is.why.split("\n")[0])}</span></span>`) : bad ? `<span class="row tight"><span class="dot"></span><span class="cut">${bad.text}</span></span>` : `<span class="cut" title="${s.of ? `Step ${s.at} of ${s.of}` : ""}">${esc(s.say)}</span>` };
}
const age = (j) => (j.since ? (j.part === undefined || j.free ? span : watch)((j.ended ?? Date.now()) - j.since) : "");
/** The jobs that run, and for a moment those that have just ended, in the order they began: nothing trades places under the mouse. */
const atWork = () => [...l.running, ...gone.filter((j) => Date.now() - j.ended < STAYS)].sort((a, b) => a.since - b.since || a.job - b.job);

/** The runs of today, and the jobs nobody has repaired yet: the same number as in Finished. The runs that failed are in This PC. */
const today = (d) => { const n = sum(d?.hours ?? [], (n) => n); return n ? `${many(n, "run")} today` : ""; }, unrepaired = (runs) => { const n = [...runs.values()].filter((r) => !r.ok).length; return n ? `${many(n, "job")} still failing` : ""; };
function working(list, ps) {
  const n = l.running.length;
  const sub = line(!l.paused ? "" : n ? `${n} still running` : "New jobs wait until you resume", l.waiting.length ? `${count(l.waiting.length)} waiting` : "", today(day), l.kept.length ? `${many(l.kept.length, "game stays", "games stay")} open for the next job` : "", unrepaired(day.runs) && `<button class="link" data-do="fails">${unrepaired(day.runs)}${NEXT}</button>`)
    || (n || list.length || l.waiting.length ? "" : "When an agent sends a job to Roblox Studio, it shows up here.");
  return head(l.paused ? "Paused" : n ? `${n} running` : "Nothing is running", sub, phone() && atWork().length ? views() : "") + { list: rows, wall, town }[view()](list, ps);
}
/** A row: its name, what it does with its bar (narrow: its game when it has none), whose it is, and when. */
const row = (key, name, does, whose, when, more = "") => `<div class="job" data-key="${esc(key)}" ${more}><span class="cut" title="${esc(name)}">${esc(name)}</span>${does}<span class="soft cut whose">${esc(whose)}</span><span class="num soft">${when}</span></div>`;
const does = (what, loud = false) => `<div class="row does ${loud ? "loud" : ""}">${what}</div>`, gameOnly = (j) => `<span class="cut game">${gameOf(j.chat) === OTHER ? "" : esc(gameOf(j.chat))}</span>`;
const opens = (j) => (j.free ? "data-free" : `data-do="job:${j.job}" role="button" tabindex="0" ${ui.job === j.job ? 'aria-current="true"' : ""}`);
/** `name`: of the Roblox Player it is in. It stands before whose job it is, on a narrow page before what it does. */
const running = (j, list, key = j.job, name = "") => { const s = stand(j, list); return row(key, j.title, does((name && `<span class="who">${esc(name)}${s.say && !s.loud ? " ·" : ""}</span>`) + s.say + s.bar, s.loud), line(name, nameOf(j.chat)), age(j), `${opens(j)} ${OUT(j)}`); };
const ended = (r) => row(r.key, r.title, does((r.ok ? `<span class="row tight">${TICK}<span class="cut">Passed${r.failed ? ` after ${many(r.failed, "fail")}` : ""}</span></span>` : `<span class="row tight">${CLOSE}<span class="cut" title="${esc(r.why.slice(0, 300))}">${esc(r.why.split("\n")[0])}</span></span>`) + gameOnly(r), !r.ok), from(r), clock(r.at), opens(r));
function rows(list) {
  const groups = Map.groupBy(atWork(), (j) => gameOf(j.chat)), names = [...groups.keys()].sort(inOrder);
  return `<div class="page ${fresh()}" data-key="list">${names.map((g) => `<div class="group" ${OUT({ ended: groups.get(g).every((j) => j.ended) })} data-key="g:${esc(g)}">${names.length > 1 || g !== OTHER ? `<h2>${esc(g)}</h2>` : ""}${groups.get(g).map((j) => running(j, list)).join("")}</div>`).join("") || recent()}${waits()}</div>`;
}
/** Nothing runs: what ended last, instead of an empty page. */
const recent = () => { const all = [...day.runs.values()].sort((a, b) => b.at - a.at).slice(0, 5); return all.length ? `<div class="group" data-key="last"><h2>Last finished</h2>${all.map(ended).join("")}</div>` : ""; };
/** Who ends fades where he stands and is gone by then; who is stopped or lost fades as he leaves. */
const OUT = (j) => (j.ended ? "data-gone" : 'data-out="none"');
/** Who waits: the last row under the list and under the wall. It opens like a job. */
const waits = () => (l.waiting.length ? `<button class="waits" data-key="waits" data-do="waits" ${ui.job === "line" ? 'aria-current="true"' : ""}><span class="cut">${esc(inLine(lineUp()))}</span>${NEXT}</button>` : "");
/** A tile keeps its place while its job runs. A place that gets free is filled by a new job, else by the last tile. A new job waits until who has just ended has left: else the wall is one larger for that moment. */
let seats = [], room = 0;
function seated() {
  const all = new Map(atWork().map((j) => [j.job, j])), come = [...all.keys()].filter((n) => !seats.includes(n)), n = l.running.length;
  seats = seats.map((n) => (all.has(n) ? n : come.shift())); seats.push(...come.slice(0, Math.max(0, Math.max(n, all.size - n) - seats.length)));
  for (let i; (i = seats.indexOf(undefined)) >= 0; ) { const last = seats.pop(); if (i < seats.length) seats[i] = last; }
  return seats.map((n) => all.get(n));
}
/** Three to six in a row: the fewest with which all fit, while a picture stays 200 px wide; more scroll. A phone has two. */
function columns(n, below) {
  const W = innerWidth - 24 - (isOpen() && innerWidth > 799 ? 360 : 0), most = phone() ? 2 : Math.max(1, Math.min(6, Math.floor(W / 224))), high = tall() - 112 - below;
  let cols = Math.min(3, most); while (cols < most && Math.ceil(n / cols) * (((W / cols - 24) * 9) / 16 + 64) > high) cols++;
  return cols;
}
/** Its newest picture, its bar, what it is called and what it does. Who has no picture has the same tile with an empty field. `name`: of the Roblox Player it is in, before its game. The few pictures that are of this run are marked, not all the others: those say so when they are pointed at, and in the open job. */
function tile(key, j, list, name = "") {
  const s = stand(j, list), p = pictureOf(j), bad = !j.run && stuckOn(list, j), game = j.free ? "" : gameOf(j.chat);
  const over = p.any ? "" : `<div class="cap why">${j.free ? esc(j.title) : bad ? esc(bad.stuck.why) : "No picture yet"}</div>`;
  return `<div class="tile" data-key="${key}" ${opens(j)} ${OUT(j)}>${frame(p.urls, over || (p.old ? `<div class="old" title="${esc(p.old.join(", "))}"></div>` : p.urls.length ? '<div class="flag">This run</div>' : ""))}${s.bar || '<div class="bar"></div>'}<div class="words">${j.free ? `<span class="soft cut">${esc(name)}</span>` : `<b title="${esc(j.title)}">${esc(j.title)}</b>`}<span class="cap num">${age(j)}</span>${j.free ? "" : `<div class="row cap what"><span class="whose">${esc(line(name, game))}${s.loud ? "" : "<i> ·</i>"}</span> <span class="row says ${s.loud ? "loud" : ""}">${s.say}</span></div>`}</div></div>`;
}
/** One job less does not change the size. */
function wall(list) {
  const all = seated(), n = all.length; if (n > room || n < room - 1) room = n;
  return `<div class="page ${fresh()}" data-key="wall">${all.length ? `<div class="wall" style="--cols:${columns(room, (forHim(list).length ? 56 : 0) + (l.waiting.length ? 49 : 0))}">${all.map((j) => tile(j.job, j, list)).join("")}</div>` : recent()}${waits()}</div>`;
}
/** The Roblox Players that are open, however many. On the wall each has a place of its own, "Player 10" after "Player 9"; in the list the free ones come last. */
function playing(list) {
  const { open, paused, waiting, day: d } = player, n = sum(open, (p) => !p.job.free);
  if (!open.length && !paused) return head("No agent is playing", "When an agent plays a game, you see it here.");
  const sub = paused ? (open.length ? line(`${many(open.length, "player")} open`, n ? `${n} still at work` : "") : "New jobs wait until you resume")
    : line(n ? `${n} at work` : "", waiting ? `${waiting} waiting` : "", today(d), unrepaired(player.runs));
  // As in Now, under the name of the game; the free ones last.
  const by = Map.groupBy(open, (p) => (p.job.free ? "" : gameOf(p.job.chat))), named = [...by.keys()].sort((a, b) => !a - !b || inOrder(a, b));
  const body = view() === "wall" ? `<div class="wall" style="--cols:${columns(open.length, forHim(list).length ? 56 : 0)}">${open.map((p) => tile(`p${p.id}`, p.job, list, p.name)).join("")}</div>` : named.map((g) => `<div class="group" data-key="g:${esc(g)}"><h2>${esc(g || "Free")}</h2>${by.get(g).map((p) => running(p.job, list, `p${p.id}`, p.name)).join("")}</div>`).join("");
  return `${head(paused ? "Paused" : `${many(open.length, "player")} open`, sub, phone() ? views() : "")}<div class="page ${fresh()}" data-key="players-${view()}">${body}</div>`;
}
function town(list, ps) {
  const p = ps.find((x) => x.stuck), n = p && list.find((x) => x.job === p.stuck.run.job), t = pc?.total ?? 1, cpu = Math.max(0, pc?.cpu ?? 0);
  const card = n && { project: p, title: p.stuck.run.title, say: n.text, url: thumb(p.stuck.run.picture, p.stuck.run.picture_at), go: n.go };
  // How large it is drawn, so that its words keep their size: beside the open job, above the line of what needs him.
  const k = Math.min((innerWidth - (isOpen() && innerWidth > 799 ? 360 : 0)) / 1500, (tall() - (forHim(list).length ? 104 : 48)) / 1072);
  return townOf(ps, { other: Math.max(0, (pc?.used ?? 0) - (l.studios?.gb ?? 0)) / t, studios: (l.studios?.gb ?? 0) / t, cpu: Math.round(cpu / 10) / 10, say: `${Math.round(pc?.used ?? 0)} of ${Math.round(t)} GB · ${Math.round(cpu)}% busy` }, l.waiting.length, card, k);
}

/** At which step a job failed: its answer names it by number and by its words. 0: it does not say, or two steps read the same. */
function brokeAt(v) {
  const p = v?.answer?.parts?.find((x) => x.error), t = p && say(p.what), i = v?.steps.indexOf(t);
  return !t ? 0 : v.steps[p.n - 1] === t ? p.n : i === v.steps.lastIndexOf(t) ? i + 1 : 0;
}
/** What the open job is now: it runs, it was the last run, or it ended this second. None of them: its Studio was lost, he stopped it, or the day is new. */
const opened = () => ui.job && [...l.running, ...player.running, ...day.runs.values(), ...player.runs.values(), ...gone.map((j) => j.run)].find((j) => j?.job === ui.job);
/** `ui.job` is a job's number, or "line": who waits. */
const isOpen = () => (ui.job === "line" ? l.waiting.length > 0 : !!opened());
/** Beside the page, on a phone a sheet from below. */
const beside = (name, body) => `${phone() ? '<div class="shade" data-key="pane" data-out="sheet" data-do="close">' : ""}<aside class="pane ${phone() ? "sheet" : ""}" data-key="pane" data-do="" ${phone() ? 'role="dialog" aria-modal="true"' : ""} aria-label="${esc(name)}" tabindex="-1"><button class="bare shut" data-do="close" title="Close">${CLOSE}</button>${body}</aside>${phone() ? "</div>" : ""}`;
/** Who waits: what for, then each with whose it is and since when. */
function queue() {
  const all = lineUp(), one = all.length === 1, name = `${count(l.waiting.length)} waiting`;
  return beside(name, `<div class="about top"><h2 class="num">${name}</h2><div class="soft">${esc(one ? all[0][0] : line(...all.map(([on, jobs]) => `${count(jobs.length)} ${on}`)))}</div></div><div class="in" data-key="line">${all.map(([on, jobs]) => `${one ? "" : `<h2 class="row"><span class="grow">${esc(on[0].toUpperCase() + on.slice(1))}</span><span class="soft num">${count(jobs.length)}</span></h2>`}${jobs.slice(0, 100).map((w) => row(w.job, w.title, does(`<span class="cut">${esc(from(w))}</span>`), "", age(w))).join("")}${jobs.length > 100 ? `<div class="none">and ${count(jobs.length - 100)} more</div>` : ""}`).join("")}</div>`);
}
function pane(list) {
  if (!isOpen()) return "";
  if (ui.job === "line") return queue();
  const j = opened();
  const run = j.part !== undefined, s = run ? stepOf(j) : null, bad = stuckOn(list, j), v = jobs.get(j.job), last = run ? lastRun(j.key) : j, fails = last && !last.ok && (bad || !run), p = pictureOf(j);
  const same = bad?.stuck, printed = run ? "" : (v?.answer?.parts ?? []).map((x) => x.value).filter(Boolean).join("\n"), known = v?.steps.length === s?.of;
  // Until its steps are read, the ones to come have their empty rows: nothing below them moves.
  const steps = !run ? [] : known ? v.steps : Array.from({ length: s.of || 1 }, (_, i) => (i + 1 === (s.at || 1) ? s.say : ""));
  const broke = run || j.ok ? 0 : brokeAt(v), picture = p.any ? frame(p.urls, p.old ? `<div class="flag num">${p.old.join(", ")}</div>` : "") : "", name = `<div class="about"><h2>${esc(j.title)}</h2><div class="soft cut">${esc(line(player.open.find((o) => o.job === j)?.name, from(j) || j.folder))}</div>`;
  const how = run ? "" : broke ? `Step ${broke} of ${v.steps.length}` : j.ok ? `Passed at ${clock(j.at)}` : "", took = run ? "" : line(`Took ${watch(j.ms)}`, j.n > 1 && !same ? `${count(j.n)} runs today` : "");
  const stop = !run ? "" : ui.stopping === j.job ? "<button disabled>Stopping</button>" : ui.sure === j.job ? `<div class="cap">Its work so far is lost.</div><button class="edge" data-do="stop:${j.job}">Stop now</button><button data-do="sure:0">Keep running</button>` : `<button data-do="sure:${j.job}">Stop this job</button>`;
  return beside(j.title, `<div class="in" data-key="${j.job}">
   ${fails ? `${name}${label(same ? `Failed ${same.n} times, ${clock(same.since)} to ${clock(last.at)}` : `Failed at ${clock(last.at)}`)}${full(last.why)}</div>${picture}` : `${picture}${name}</div>`}<div class="about">
   ${run ? `<div class="row cap label"><span class="grow">${s.of ? `${bad ? "Trying again, step" : "Step"} ${s.at} of ${s.of}` : "Now"}</span><span class="num">${age(j)} · ${j.gb.toFixed(1)} GB memory</span></div>${stepList(steps, s.at || 1)}${s.of || !v?.steps.length ? "" : label("Then") + stepList(v.steps, 0)}` : `<div class="row cap label"><span class="grow">${how || took}</span>${how && `<span class="num">${took}</span>`}</div>${broke ? stepList(v.steps, broke, CLOSE) : ""}`}
   ${printed ? `${label("Printed")}${full(printed)}` : ""}</div></div>
   ${ui.says || stop ? `<div class="foot">${ui.says ? `<div>${esc(ui.says)}</div>` : ""}${stop}</div>` : ""}`);
}

function finished(ps) {
  const all = [...day.runs.values()].filter((r) => !ui.only || gameOf(r.chat) === ui.only), bad = all.filter((r) => !r.ok), shown = (ui.failing ? bad : all).sort((a, b) => b.at - a.at), g = ps.find((p) => p.name === ui.only), runs = `${many(sum(shown, (r) => r.n), "run")} today`;
  if (!day.done) return head("Nothing has finished today", "");
  return `${head(ui.failing && !bad.length ? "Nothing is failing" : ui.failing ? `${bad.length.toLocaleString("en")} still failing` : `${many(all.length, "job")} today`, line(ui.failing ? `of ${many(all.length, "job")} today` : runs, ui.failing ? "" : `${bad.length.toLocaleString("en")} still failing`, g?.all ? `${g.done} of ${many(g.all, "to-do")} done` : ""), `${ps.length > 1 ? `<select data-do="only"><option value="">All games</option>${ps.map((p) => `<option ${p.name === ui.only ? "selected" : ""}>${esc(p.name)}</option>`).join("")}</select>` : ""}${seg([["failing:", "All", !ui.failing], ["failing:1", "Still failing", ui.failing]])}`)}
   <div class="page ${fresh()}" data-key="done">${shown.slice(0, 200).map(ended).join("")}${shown.length > 200 ? `<div class="none">and ${(shown.length - 200).toLocaleString("en")} more</div>` : ""}</div>`;
}

function thisPc(ps) {
  if (!(pc?.cpu >= 0)) return head("This PC", "Measuring");
  const cpu = ui.cpu, all_ = lineUp(), all = cpu ? 100 : pc.total, unit = (v) => (cpu ? `${Math.round(v)}%` : `${v.toFixed(1)} GB`), used = cpu ? pc.cpu : pc.used, studios = Math.min(used, cpu ? ((l.studios?.cpu ?? 0) / pc.cores) * 100 : (l.studios?.gb ?? 0));
  const key = (c, t, n = "") => `<span class="row tight"><i style="background:${c}"></i>${t}${n && `<span class="soft num">${n}</span>`}</span>`, fill = (share, c) => `<i style="transform:scaleX(${share.toFixed(3)});background:${c}"></i>`, tx = (s, a, b, more = "") => `<text x="${a}" y="${b}" ${more}>${s}</text>`, mid = 'text-anchor="middle"', right = 'text-anchor="end"';
  const card = (name, side, body) => `<div class="card"><div class="row keys"><b class="grow">${name}</b>${side}</div>${body}</div>`, over = (x, w, h, when, says, W) => `<g class="at ${ui.at === when ? "on" : ""}" data-at="${when}"><rect x="${x.toFixed(1)}" width="${w.toFixed(1)}" height="${h}" fill="transparent"/>${tx(`${when}: ${says}`, W, -22, right)}</g>`;
  const names = `<div class="row keys">${key("var(--kit)", "Studios", unit(studios))}${key("var(--rest)", "Other programs", unit(used - studios))}</div>`;

  // The day in steps of five minutes, and only what was measured: while the window rests there is a gap. The step that is not over yet is left out; the line ends now, at the number over the graph.
  const now = Date.now(), STEP = 5 * MINUTE, today = samples.filter((s) => s[0] >= new Date(now).setHours(0, 0, 0, 0)), from = Math.floor((today[0]?.[0] ?? now) / STEP) * STEP, last = new Date(now).getHours(), ran = day.hours.findIndex((n) => n), first = Math.min(last, new Date(from).getHours(), ran < 0 ? last : ran), begin = new Date(now).setHours(first, 0, 0, 0), to = Math.max(now, begin + HOUR), live = [0, used, studios];
  const bins = [...Map.groupBy(today, (s) => Math.floor(s[0] / STEP) * STEP)].filter((b) => b[0] < Math.min(Math.floor(now / STEP) * STEP, Math.max(now - STEP, from + 2 * STEP))).map(([t, s]) => { const mean = (k) => sum(s, (x) => x[k]) / s.length, u = mean(cpu ? 2 : 1); return [t, u, Math.min(u, mean(cpu ? 4 : 3))]; });
  const W = innerWidth - (phone() ? 64 : 80), X = 48, h = 160, x = (t) => X + ((t - begin) / (to - begin)) * (W - X), y = (v) => h - (Math.min(v, all) / all) * h;
  const spans = []; for (const b of bins) if (b[0] - spans.at(-1)?.at(-1)[0] <= 2 * STEP) spans.at(-1).push(b); else spans.push([b]);
  /** A line at value `k` over a quiet area down to the ground, through the middle of each step; both ends go on as steep as they came. The area is opaque: nothing behind it shows through. */
  const area = (k, c) => spans.map((r) => { const a = r[0], z = r.at(-1), end = (e, n = e) => Math.max(0, e[k] + (e[k] - n[k]) / 2), p = (t, v) => `L${x(t).toFixed(1)} ${y(v).toFixed(1)}`; const top = `${p(a[0], end(a, r[1]))}${r.map((b) => p(b[0] + STEP / 2, b[k])).join("")}${now - z[0] <= 3 * STEP ? p(now, live[k]) : p(z[0] + STEP, end(z, r.at(-2)))}`; return `<path d="M${x(a[0]).toFixed(1)} ${h}${top}V${h}Z" style="fill:color-mix(in srgb,${c} 35%,var(--card))"/><path d="M${top.slice(1)}" fill="none" stroke="${c}" stroke-width="2" stroke-linejoin="round"/>`; }).join("");
  const free = l.waiting.map((q) => /([\d.]+) stay free/.exec(q.why)?.[1]).find(Boolean); if (free) kept("free", +free);
  const keep = cpu ? 0 : (kept("free") ?? 0), every = HOUR * Math.max(1, Math.ceil((to - begin) / HOUR / Math.min(8, W / 80))), marks = []; for (let t = Math.ceil(begin / HOUR) * HOUR; t <= to; t += every) marks.push(t);
  const graph = bins.length < 2 ? '<div class="none">The graph begins now and grows while this window is open.</div>' : `<svg viewBox="0 0 ${W} ${h + 24}" class="graph" data-key="${cpu ? "cpu" : "memory"}">${area(1, "var(--rest)")}${area(2, "var(--kit)")}
    ${[0, all / 2, all].map((v, i) => `<path class="line" d="M${X} ${y(v)}H${W}" stroke="var(--on)"/>${tx(cpu ? `${v}%` : i === 2 ? `${Math.round(v)} GB` : Math.round(v), 0, y(v) + 4)}`).join("")}${keep ? `<path class="line" d="M${X} ${y(all - keep)}H${W}" stroke="var(--ink)" stroke-dasharray="4 4"/>` : ""}
    ${bins.map(([t, u, s]) => over(x(t), x(t + STEP) - x(t), h, clock(t), `Studios ${unit(s)}, other programs ${unit(u - s)}`, W)).join("")}${marks.filter((t) => t === begin || x(t) < W - 44).map((t) => tx(hour(new Date(t).getHours()), x(t), h + 20, t === begin ? "" : mid)).join("")}${tx("now", W, h + 20, right)}</svg>`;

  const worked = ps.filter((p) => p.ms && p.name !== OTHER), T = [...worked].sort((a, b) => b.ms - a.ms).slice(0, 5), whole = sum(worked, (p) => p.ms), B = T.length && W >= 652 - 32 ? (W - 44) / 2 : W, J = day.hours.slice(first, last + 1), most_ = Math.max(1, ...J), tick = [1, 10, 100, 1e3, 1e4].flatMap((e) => [1, 2, 2.5, 5].map((n) => n * e)).find((n) => n % 1 === 0 && Math.ceil(most_ / n) <= 3) ?? most_, most = Math.ceil(most_ / tick) * tick, bw = (B - X + 4) / Math.max(3, J.length), px = (n) => (n / most) * 96, ticks = Array.from({ length: most / tick + 1 }, (_, i) => i * tick), failed = sum(day.fails, (n) => n);
  const bars = !day.done ? '<div class="none">Nothing yet today</div>' : `<svg viewBox="0 0 ${B} 128" class="graph">${J.map((n, i) => { const f = day.fails[first + i], at = X + i * bw, up = f && Math.max(1, px(f)), more = J.length - 1 - i; return `<rect x="${at}" y="${104 - px(n)}" width="${bw - 4}" height="${px(n)}" fill="var(--rest)"/><rect x="${at}" y="${104 - Math.max(px(n), up)}" width="${bw - 4}" height="${up}" fill="var(--ink)"/>${more && (i % Math.ceil(J.length / 6) || more * bw < 44) ? "" : tx(more ? hour(first + i) : "now", at + (bw - 4) / 2, 124, mid)}${over(at - 2, bw, 104, hour(first + i), `${(n - f).toLocaleString("en")} passed, ${f.toLocaleString("en")} failed`, B)}`; }).join("")}${ticks.map((n) => `<path class="line" d="M${X} ${(104 - px(n)).toFixed(1)}H${B}" stroke="var(--ink)" stroke-opacity=".12"/>${tx(n.toLocaleString("en"), 0, (108 - px(n)).toFixed(1))}`).join("")}</svg>`;
  const time = T.map((p) => `<div class="row time"><span class="cut">${esc(p.name)}</span><div class="bar">${fill(p.ms / whole, "var(--kit)")}</div><span class="soft num">${span(p.ms)}</span></div>`).join("");
  return `${head(cpu ? `${Math.round(pc.cpu)}% busy` : `${(pc.total - pc.used).toFixed(1)} GB free`, line(cpu ? `${pc.cores} cores` : `${pc.used.toFixed(1)} of ${Math.round(pc.total)} GB used`, esc(cpu ? inLine(all_.filter(([on]) => on === "for the processor")) : all_.length > 1 ? `${count(l.waiting.length)} waiting` : inLine(all_))), seg([["cpu:", "Memory", !cpu], ["cpu:1", "Processor", cpu]]))}<div class="page pc" data-key="pc">${card(cpu ? "Processor today" : "Memory today", bins.length > 1 && keep ? `<span class="row tight cap"><svg width="16" height="2"><path d="M0 1H16" stroke="var(--ink)" stroke-dasharray="4 2"/></svg>${keep} GB stay free</span>` : "", names + graph)}
    <div class="two">${card("Runs an hour", day.done ? key("var(--rest)", `${(day.done - failed).toLocaleString("en")} passed`) + key("var(--ink)", `${failed.toLocaleString("en")} failed`) : "", bars)}${time ? card("Studio time by game", `<span class="cap num">${line(T.length < worked.length ? "top 5" : "", `${span(whole)} in all`)}</span>`, time) : ""}</div></div>`;
}

/** As many names as fit into one line of the question, and how many more there are. */
function asMany(all) {
  const long = (Math.min(496, innerWidth) - (phone() ? 32 : 48) - 18) / 6.8, said = (n) => (n < all.length ? `${all.slice(0, n).join(", ")} and ${count(all.length - n)} more` : all.join(", "));
  let n = all.length; while (n > 1 && said(n).length > long) n--;
  return said(n);
}
/** How many jobs of the folder that asks still run: they can still fail, and a publish cannot be taken back. */
const busyOf = (a) => l.running.filter((j) => j.folder.toLowerCase() === a.folder.toLowerCase()).length;
/** The question itself. What he answers is what he was shown: `ui.review` is a copy, and core.ts compares it with the job's file. */
function review() {
  const a = ui.review, live_ = day.published.filter((r) => r.to === a.place).at(-1), mine = jobsOf(a), bad = badNames(mine), good = mine.filter((r) => r.ok && r.failed_at > (live_?.at ?? 0)).length, silent = l.stale !== null || unread() || Math.abs(Date.now() - heard) > 10_000, busy = busyOf(a), runs = busy ? `${busy} still running` : "";
  const ago = `${span(Date.now() - a.since)} ago`, go = a.what === "publish" ? "Publish" : a.what === "draft" ? "Save it" : "Run it", fail = bad.length ? stillFail(bad.length) : "", state = silent ? "No answer from kit, these results may be old" : fail || (busy ? `${runs}, none fail so far` : mine.length ? "None of its jobs fail" : "No job has run today"), more = line(silent ? fail : "", silent || fail ? runs : "", good ? `${good} failed before and ${good === 1 ? "passes" : "pass"} now` : "");
  return `<div class="shade" data-key="ask" data-out="${phone() ? "sheet" : "none"}" data-do="back"><div class="box ${phone() ? "sheet" : ""}" data-do="" role="dialog" aria-modal="true" tabindex="-1"><h2>${esc(question(a))}</h2><button class="bare shut" data-do="back" title="Later">${CLOSE}</button><div class="soft">${a.what === "publish" ? "Players get it at once. You can't take it back from here." : a.what === "draft" ? "Players do not get it." : "It runs on Roblox's own machines, not on this PC."}</div>
   <div class="tests">${bad.length && !silent ? `<button class="fails" data-do="fails" title="${esc(bad.join(", "))}"><span class="row tight">${CLOSE}${state}${NEXT}</span><span class="soft cut">${esc(asMany(bad))}</span></button>` : `<div class="row tight">${!silent && mine.length && !busy ? TICK : ""}<span class="cut">${state}</span></div>`}${more ? `<div class="soft cut">${more}</div>` : ""}</div>
   <div class="well">${fact("Version", a.title)}${fact("Last published", live_ ? `${live_.why || "today"}, ${clock(live_.at)}` : "not today")}${fact("Place", a.place)}${fact("Asked by", `${nameOf(a.chat) || "an unknown chat"}${a.say ? "" : `, ${ago}`}`)}${a.say ? fact("Agent said", `${ago}: ${a.say}`, "soft") : ""}</div>
   ${ui.shots.some((r) => !broken.has(r.picture)) ? `<div class="shots">${ui.shots.filter((r) => !broken.has(r.picture)).map((r) => `<div>${frame([thumb(r.picture, r.picture_at)].filter(Boolean), `<div class="flag num">${clock(r.picture_at)}</div>`)}<div class="two-lines" title="${esc(r.title)}">${esc(r.title)}</div></div>`).join("")}</div>` : ""}
   <div class="row act">${ui.says ? `<span class="row tight cap grow"><span class="dot"></span>${esc(ui.says)}</span>` : ""}<button data-do="no">Don't ${go.toLowerCase()}</button><button class="${bad.length ? "edge" : "yes"}" data-do="yes" ${silent ? "disabled" : ""}>${go}${bad.length ? " anyway" : ""}</button></div></div></div>`;
}

function shell(list, ps) {
  // What he looks at below stays there when something else comes: by its name, not by its place in the row.
  const id = (n) => n && (n.go ?? n.title), all = forHim(list), at = Math.max(0, all.findIndex((n) => id(n) === ui.need)), n = all[at], behind = ui.review ? "inert" : "", under = behind || (phone() && ui.page !== "pc" && isOpen() ? "inert" : ""), to = (n) => (n ? `data-do="turn:${esc(id(n))}"` : "disabled"), tab = (page, t) => `<button class="tab ${ui.page === page ? "on" : ""}" data-do="page:${page}" ${ui.page === page ? 'aria-current="page"' : ""}>${phone() ? TABS[page] : ""}${t}</button>`;
  // The players have a pause of their own. It stands only where something runs.
  const theirs = ui.page === "player", off = (theirs ? player : l).paused, pauses = theirs ? off || player.open.length : ui.page === "now";
  const turn = all.length > 1 ? `<span class="row tight soft num"><button class="bare" ${to(all[at - 1])} title="The one before">${icon("M7 1L3 5L7 9")}</button><span class="count">${at + 1} of ${all.length}</span><button class="bare" ${to(all[at + 1])} title="The next one">${NEXT}</button></span>` : "";
  return `<header ${under}><nav>${tab("now", "Now")}${tab("player", phone() ? "Player" : "Roblox Player")}${tab("done", "Finished")}${tab("pc", "This PC")}</nav>${!phone() && (ui.page === "now" || (theirs && player.open.length)) ? `<div class="views">${views()}</div>` : ""}${pauses ? `<button class="pause" data-do="pause" ${theirs ? `aria-label="${off ? "Resume" : "Pause queue"} in the Roblox Player"` : ""}>${off ? "Resume" : "Pause queue"}</button>` : ""}</header>
   <main ${behind} class="${ui.page === "now" && view() === "town" ? "sea" : ""}"><div class="view" ${under}>${ui.page === "done" ? finished(ps) : ui.page === "pc" ? thisPc(ps) : theirs ? playing(list) : working(list, ps)}</div>${ui.page === "pc" ? "" : pane(list)}</main>
   ${n ? `<footer ${under} class="row" data-key="needs" data-out="translateY(8px)"><span class="dot"></span><span class="grow cut need" data-key="${esc(id(n))}"><b>${esc(n.title)}</b><span class="soft">${esc(n.text)}</span></span>${turn}${n.go ? `<button class="yes" data-do="${n.go}">${n.button}</button>` : ""}</footer>` : ""}${ui.review ? review() : ""}`;
}

const still = matchMedia("(prefers-reduced-motion: reduce)"), GLIDE = { duration: 220, easing: "cubic-bezier(.2,.8,.2,1)" };
/** Where everything in sight stands that may get another place: what is chosen in the header, rows, tiles, names of games, the line of those that wait. In a sheet it counts from the sheet's own place, for that glides too. */
function places() {
  const all = new Map(), put = (k, x, r = x.getBoundingClientRect()) => { if (r.bottom > 0 && r.top < innerHeight) all.set(k, [x, r]); };
  if (still.matches) return all;
  for (const x of document.querySelectorAll(".tab.on, .seg .on")) put(x.dataset.do.split(":")[0], x);
  for (const x of document.querySelectorAll(".page .job, .page .tile, .group > h2, .waits")) put(page + (x.dataset.key ?? x.parentNode.dataset.key), x);
  const side = document.querySelector("body .pane"), from = side?.getBoundingClientRect(); for (const x of side?.querySelectorAll(".job") ?? []) { const r = x.getBoundingClientRect(); put(`w${x.dataset.key}`, x, { left: r.left - from.left, top: r.top - from.top, bottom: r.bottom }); }
  const sheet = document.querySelector("body .sheet"); if (sheet) put("sheet", sheet); // it is as tall as what it says, and glides when that changes
  const town = document.querySelector(".town"); if (town) { const { a, e, f } = town.getScreenCTM(); all.set("town", [town, { width: a, left: e, top: f }]); }
  const wall = document.querySelector(".wall"); if (wall) all.set("wall", [wall, { left: `${wall.style.cssText}${innerWidth > 799 && !!document.querySelector(".pane")}` }]);
  return all;
}
/** What has another place now glides there from the old one: a gap closes, columns make room, the choice slides over. The page is done already, this only shows how. */
function glide(old) {
  const now = places(), turned = old.has("wall") && now.has("wall") && old.get("wall")[1].left !== now.get("wall")[1].left;
  for (const [k, [x, r]] of now) {
    const [was, o] = old.get(k) ?? []; if (!o || (turned && x.matches(".tile"))) continue;
    const dx = o.left - r.left, dy = o.top - r.top;
    if (x.dataset.do && x.nodeName === "BUTTON") { if (was.dataset.do !== x.dataset.do || was !== x) x.animate({ transform: [`translateX(${dx}px) scaleX(${o.width / r.width})`, "none"] }, { ...GLIDE, pseudoElement: "::after" }); }
    else if (k === "wall") { if (turned) x.animate({ opacity: [0.3, 1] }, 140); } // other columns, or another width: the tiles would fly over each other
    else if (k === "town") { const z = o.width / r.width, m = x.parentNode.getBoundingClientRect(); if (Math.abs(z - 1) > 0.01) x.animate({ transform: [`translate(${o.left - z * r.left}px,${o.top - m.top - z * (r.top - m.top)}px) scale(${z})`, "none"] }, GLIDE); }
    else if (Math.abs(dx) + Math.abs(dy) > 1) x.animate({ transform: [`translate(${dx}px,${dy}px)`, "none"] }, GLIDE);
  }
}
/** What slid in slides out, as a picture of itself: the page under it is the new one already. */
function leave(x) {
  if (x.dataset?.out && !still.matches) {
    const { left, top, width, height } = x.getBoundingClientRect(), c = x.cloneNode(true);
    c.inert = true; c.classList.add("left"); c.style.cssText = `position:fixed;left:${left}px;top:${top}px;width:${width}px;height:${height}px`;
    document.documentElement.append(c);
    const sheet = c.querySelector(".sheet"), inner = (n) => n.querySelector(".in, .box");
    if (sheet) inner(c).scrollTop = inner(x).scrollTop;
    // One that he has pulled goes on from where his finger left it.
    const how = { duration: sheet ? 220 : 110, easing: sheet?.style.transform ? "ease-out" : "ease-in", fill: "forwards" };
    if (sheet) c.animate({ backgroundColor: "#0000" }, how);
    (sheet ? sheet.animate({ transform: "translateY(100%)" }, how) : c.animate({ opacity: [1, 0], transform: ["none", x.dataset.out] }, how)).finished.finally(() => c.remove());
  }
  x.remove();
}
/** Puts a node elsewhere. Safari has no `moveBefore`: there it counts as new, so its entry is held back until it stands, and the focus is given back. */
function move(a, found, x) {
  if (a.moveBefore) return a.moveBefore(found, x);
  const had = document.activeElement;
  found.classList.add("moved"); a.insertBefore(found, x); found.getBoundingClientRect(); found.classList.remove("moved");
  if (found.contains(had)) had.focus({ preventScroll: true });
}
/** Makes `a` what `b` is and keeps every node that can stay: a click, the focus and the scrolled place outlive the second. */
function morph(a, b) {
  // Who is gone goes first, so that nobody who stays has to change places: a node put elsewhere counts as new and slides in again.
  const stay = new Set([...b.childNodes].map((y) => y.dataset?.key));
  for (const x of [...a.childNodes]) if (x.dataset?.key && !stay.has(x.dataset.key)) leave(x);
  for (let i = 0; i < b.childNodes.length; i++) {
    let x = a.childNodes[i]; const y = b.childNodes[i], key = y.dataset?.key;
    if (key && x?.dataset?.key !== key) { const found = [...a.children].find((c) => c.dataset.key === key); if (found) { move(a, found, x); x = found; } }
    if (!x) { a.append(y.cloneNode(true)); continue; }
    if (x.nodeName !== y.nodeName || x.dataset?.key !== key) { a.insertBefore(y.cloneNode(true), x); if (!x.dataset?.key || x.dataset.key === key) leave(x); continue; }
    if (x.nodeType !== 1) { if (x.data !== y.data) x.data = y.data; continue; }
    if (x.isEqualNode(y)) continue;
    for (const { name, value } of [...y.attributes]) if (x.getAttribute(name) !== value) x.setAttribute(name, value);
    for (const { name } of [...x.attributes]) if (!y.hasAttribute(name)) x.removeAttribute(name);
    morph(x, y);
    if (x.nodeName === "SELECT") x.value = y.value; // once he has chosen, its attributes no longer rule it
  }
  while (a.childNodes.length > b.childNodes.length) leave(a.lastChild);
}
/** What is scrolled ends at a line. On a phone the whole view scrolls, and only its title stays. */
const scrolls = () => document.querySelectorAll(".view, .page"), edge = () => scrolls().forEach((p) => p.classList.toggle("down", p.scrollTop > 0));
let shown = "", page = "", inPane = null, pull = null;
/** Rows slide in when they are new, not when he turns to their page. */
const fresh = () => (page === ui.page + view() ? "on" : "");
function draw() {
  if (error && !l) { document.body.innerHTML = `<div class="page" style="padding:24px"><h1>${esc(error)}</h1></div>`; shown = ""; return; }
  if (!l || !day || pull?.on) return; // a sheet under his finger stays as it is
  const stuck = failing(day), ps = games(stuck);
  if (!ps.some((p) => p.name === ui.only)) ui.only = ""; // a new day begins without yesterday's games
  const html = shell(needs([...stuck, ...failing(player.day).map((s) => ({ ...s, run: theirs(s.run) }))]), ps);
  if (html === shown) return;
  const next = document.createElement("template"); next.innerHTML = html;
  const old = places();
  morph(document.body, next.content); document.querySelector("body .sheet")?.addEventListener("touchmove", pulled, { passive: false }); shown = html; if (page !== ui.page + view()) document.querySelector(".view").scrollTo({ top: 0, behavior: "instant" }); page = ui.page + view(); glide(old); edge();
  if (ui.review && !document.activeElement.closest(".box")) document.querySelector(".box").focus();
  // Where the job covers the page the focus goes into it, and afterwards back to its row. Beside the list it stays in the list.
  const job = isOpen() ? ui.job : null, was = inPane; inPane = job;
  if (job !== was && innerWidth < 800) (job ? document.querySelector(".pane") : document.querySelector(`.view [data-do="${was === "line" ? "waits" : `job:${was}`}"]`))?.focus({ preventScroll: true });
}

// ---- What he does
const DO = {
  view: (v) => { const of = ui.page === "player" ? "players" : "view"; ui[of] = v; kept(of, v); ui.job = null; }, page: (p) => { if (ui.page === p) scrolls().forEach((x) => x.scrollTo({ top: 0, behavior: "smooth" })); ui.page = p; ui.job = null; }, job: (n) => { ui.page = home(+n) || (ui.page === "done" ? "done" : "now"); ui.job = ui.job === +n ? null : +n; ui.sure = 0; }, close: () => { ui.job = null; }, back: () => { ui.review = null; },
  isle: (name) => {
    ui.job = null; if (!l.running.some((j) => gameOf(j.chat) === name)) { ui.page = "done"; ui.only = name; ui.failing = false; return; }
    DO.view("list"); draw(); const g = document.querySelector(`[data-key="g:${CSS.escape(name)}"]`); g?.scrollIntoView({ block: "start" }); g?.querySelector(".job").focus({ preventScroll: true });
  },
  turn: (id) => { ui.need = id; }, waits: () => { ui.job = ui.job === "line" ? null : "line"; ui.sure = 0; }, failing: (v) => { ui.failing = !!v; ui.job = null; }, fails: () => { ui.only = ui.review ? gameOf(ui.review.chat) : ""; ui.failing = true; ui.review = null; ui.page = "done"; ui.job = null; }, cpu: (v) => { ui.cpu = !!v; }, review: (n) => { ui.review = l.asks.find((a) => a.job === +n) ?? null; ui.shots = [...day.runs.values()].filter((r) => r.picture && r.folder === ui.review?.folder).sort((x, y) => (x.ok || x.picture_at !== x.at) - (y.ok || y.picture_at !== y.at) || y.picture_at - x.picture_at).slice(0, 3); },
  // The button turns at once; a reading that began before the click does not turn it back.
  pause: async () => { const at = ui.page === "player" ? "player" : "", of = at ? player : l; if (at in ui.paused) return; of.paused = ui.paused[at] = !of.paused; draw(); try { await pause(at, of.paused); await (at ? reading : ticking); } finally { delete ui.paused[at]; } },
  sure: (n) => { ui.sure = +n; }, stop: async (n) => { ui.sure = 0; ui.stopping = +n; draw(); try { await ask("stop", { job: +n % THEIRS, ...(home(+n) && { in: home(+n) }) }); } finally { ui.stopping = 0; } if (ui.job === +n) ui.job = null; },
  yes: () => answer("yes"), no: () => answer("no"),
};
let answering = false;
const answered = new Map();
async function answer(as) {
  const { job, what, place, file } = ui.review;
  answering = true;
  try { await (answerFar ? answerFar(job, as === "yes", { what, place, file }) : respond("", job, as, { what, place, file })); answered.set(job, Date.now()); ui.review = null; } finally { answering = false; }
}
async function act(go) {
  const i = go.indexOf(":"), name = i < 0 ? go : go.slice(0, i);
  if (answering) return; // one answer at a time: the question stays until it is written
  ui.says = "";
  try { await DO[name]?.(i < 0 ? "" : go.slice(i + 1)); } catch (e) { ui.says = e.message; }
  draw(); // his click shows at once, the files after it
  await tick();
}
addEventListener("click", (e) => { const go = e.target.closest?.("[data-do]")?.dataset.do; if (go && go !== "only") act(go); });
// A finger has no pointer to rest on a graph: a tap shows the numbers of that place, a tap elsewhere hides them.
addEventListener("click", (e) => { const at = matchMedia("(hover:none)").matches && e.target.closest?.(".at")?.dataset.at; if ((at || "") !== ui.at) { ui.at = at || ""; draw(); } });
// The finger is down: by the time it is up, the job's steps are read and the pane opens whole.
addEventListener("pointerdown", (e) => { const n = +/^job:(\d+)/.exec(e.target.closest?.("[data-do]")?.dataset.do)?.[1]; if (n) look([...l.running, ...player.running].find((j) => j.job === n) ?? { job: n }).catch(() => {}); });
addEventListener("change", (e) => { if (e.target.dataset.do === "only") { ui.only = e.target.value; ui.job = null; draw(); } });
addEventListener("keydown", (e) => { if (e.key === "Escape") act(ui.review ? "back" : ui.sure ? "sure:0" : "close"); else if ((e.key === "Enter" || e.key === " ") && e.target.matches("[data-do][tabindex='0']")) { e.preventDefault(); act(e.target.dataset.do); } });
addEventListener("resize", draw);
addEventListener("scroll", edge, { capture: true, passive: true });
// A sheet follows the finger down, and goes when it is let go far enough or with a swing. What is scrolled in it scrolls back first.
addEventListener("touchstart", (e) => {
  const sheet = e.target.closest?.(".sheet"), t = e.touches[0]; pull = null;
  if (!sheet || e.touches.length > 1 || !getSelection().isCollapsed) return;
  for (let x = e.target; x !== sheet.parentNode; x = x.parentNode) if (x.scrollTop > 0) return;
  pull = { sheet, x: t.clientX, y: t.clientY, by: 0, speed: 0, at: e.timeStamp };
}, { passive: true });
function pulled(e) {
  const t = e.touches[0], by = t.clientY - pull?.y;
  if (!pull || (!pull.on && (!e.cancelable || e.touches.length > 1 || by <= Math.abs(t.clientX - pull.x)))) { pull = null; return; }
  pull.on = true; e.preventDefault();
  if (e.timeStamp > pull.at) pull.speed = (by - pull.by) / (e.timeStamp - pull.at);
  pull.by = by; pull.at = e.timeStamp;
  const { sheet } = pull, y = Math.max(0, by);
  sheet.style.cssText = `transition:none;transform:translateY(${y}px)`; sheet.parentNode.style.cssText = `transition:none;background-color:rgb(0 0 0 / ${0.6 * (1 - Math.min(1, y / sheet.offsetHeight))})`;
}
for (const end of ["touchend", "touchcancel"]) addEventListener(end, (e) => {
  if (!pull?.on) { pull = null; return; }
  const { sheet, by, speed, at } = pull; pull = null;
  if (end === "touchend" && !answering && (by > sheet.offsetHeight / 3 || (speed > 0.4 && e.timeStamp - at < 80))) act(sheet.parentNode.dataset.do);
  else { sheet.style.cssText = sheet.parentNode.style.cssText = ""; draw(); }
});

/** When kit last wrote what goes on. While a job asks it does so every second: nothing for 10 s means that nobody would hear a yes. */
let heard = 0;
/** core.ts takes a file it could not read for an empty one. So both are read once more: this throws when they cannot be, and is true when `all` lacks what they hold. A file that is not there is no failure: kit is new. */
async function missed(all, now) {
  const none = (e) => { if (/ENOENT|os error [23]\b/.test(e.message)) return null; throw e; };
  const [said, line] = await Promise.all([readFile("now.json").catch(none).then(JSON.parse), readdir("line").catch(none)]);
  heard = said?.at ?? 0;
  if (Math.abs(now - heard) > 5000) return false;
  return (said.studios.length > 0 && !all.studios?.n) || (!all.waiting.length && !all.asks.length && said.waiting.some((w) => line?.includes(String(w.job))));
}
/** The players and their jobs. A folder of its own, read beside kit's: one that is slow or not there holds up nothing. */
let reading = null;
const readPlayers = (now, file) => (reading ??= (async () => {
  const d = player.day?.file === file ? player.day : new Day(file), [all, said] = await Promise.all([live("player", now), readFile("player/now.json").then(JSON.parse, () => null), d.read()]);
  const at = new Map(all.running.map((j) => [j.job, theirs({ ...j, gb: j.gb || 0 })])), open = said && Math.abs(now - said.at) < 10_000 ? said.studios.map((s, i) => ({ ...s, name: s.name || `Player ${i + 1}` })).filter((s) => s.state !== "closes") : [];
  if (open.some((s) => s.job && !at.has(s.job))) return; // written anew between the two readings: the next one is whole
  player = { day: d, runs: new Map([...d.runs.values()].map(theirs).map((r) => [r.key, r])), running: [...at.values()], waiting: all.waiting.length, paused: ui.paused.player ?? all.paused, open: open.map((s, i) => ({ id: Number(s.pid) || i, name: s.name, job: at.get(s.job) ?? { free: true, title: "Open, nothing to do", since: s.since } })).sort((a, b) => a.name.length - b.name.length || (a.name < b.name ? -1 : 1)) };
})().catch(() => {}).finally(() => { reading = null; draw(); }));
let ticking = null;
const tick = () => (ticking ??= (async () => {
  const now = Date.now(), file = pcDay() ? `days/${pcDay()}.jsonl` : dayFile("", now);
  if (day?.file !== file) day = new Day(file);
  readPlayers(now, `player/${file}`);
  let all = await live("", now);
  await day.read(); // after it: who has just ended has his answer in there
  if (await missed(all, now)) { all = await live("", now); if (await missed(all, now)) throw new Error("its files do not come through"); } // the last state stays
  // A Studio that keeps a game open has done its job: nothing of it runs, nothing can be stopped.
  const had = l && now - l.at < 5000 ? l.running : [];
  // He has just answered it: kit is about to take it on, it does not wait in line.
  all.waiting = all.waiting.filter((w) => now - (answered.get(w.job) ?? 0) > 10_000 || !/^kit has not/.test(w.why));
  l = { ...all, paused: ui.paused[""] ?? all.paused, at: now, running: all.running.filter((j) => !j.held), kept: all.running.filter((j) => j.held) }; error = "";
  if (ui.job === "line" && !l.waiting.length) ui.job = null; // the next one that waits opens nothing
  // The last three that ended stay a moment, if they left an answer. (He stopped it: it just goes.)
  const over = had.filter((j) => !l.running.some((r) => r.job === j.job) && day.runs.get(j.key)?.job === j.job).map((j) => ({ ...j, ended: now, run: day.runs.get(j.key) })); // with its result: the next run of the same job may end meanwhile
  gone = [...gone, ...over].filter((j) => now - j.ended < STAYS).slice(-3);
  if (over.length) setTimeout(draw, STAYS);
  const seen = new Set(view() !== "wall" ? [] : ui.page === "now" ? l.running : ui.page === "player" ? player.running : []), open = opened(); if (open) seen.add(open);
  await Promise.all([measure(now), ...[...seen].map(look)]);
  names();
})().catch((e) => { error = e.message; }).finally(() => { ticking = null; draw(); }));
// Nobody looks at a hidden window: it rests, and reads everything again when it comes back.
setInterval(() => { if (!document.hidden) tick(); }, 1000);
document.addEventListener("visibilitychange", () => { if (!document.hidden) { if (l) draw(); tick(); } }); // drawn first: a question from before the sleep must not take a yes
tick();
