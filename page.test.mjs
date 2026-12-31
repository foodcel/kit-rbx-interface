// Every screen of the page with the example's data, without a browser: nothing undefined in it, and each tag closed.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { build } from "./build.mjs";

const home = join(mkdtempSync(join(tmpdir(), "kit-page-")), "home"), here = (f) => join(import.meta.dirname, f), url = "http://127.0.0.1:4187";
execFileSync(process.execPath, [here("board/example.mjs"), home]);
// The player's folder: kit's files under other jobs' names, and one player that is open but free. Job 40807 is there as here.
const theirs = join(home, "..", "player"), jobs = (n) => join("jobs", String(n)), read = (p) => JSON.parse(readFileSync(p, "utf8"));
for (const n of [40807, 40800]) cpSync(join(home, jobs(n)), join(theirs, jobs(n)), { recursive: true });
for (const d of ["line", "days"]) mkdirSync(join(theirs, d));
writeFileSync(join(theirs, jobs(40807), "call.json"), JSON.stringify({ ...read(join(home, jobs(40807), "call.json")), title: "Buy a slime" }));
writeFileSync(join(theirs, jobs(40807), "shot-2.png"), ""); writeFileSync(join(theirs, jobs(40807), "shot-10.png"), "");
const alive = () => writeFileSync(join(theirs, "now.json"), JSON.stringify({ at: Date.now(), waiting: [], trouble: [], studios: [{ pid: 3, name: "Left door", state: "empty", since: Date.now() - 61_000, gb: 1, cpu: 0 }, { pid: 1, state: "plays", job: 40807, part: "2 of 5: walks to the shop", since: Date.now() - 5000, gb: 1, cpu: 0 }, { pid: 2, state: "empty", since: 0, gb: 1, cpu: 0 }] }));
const host = spawn(process.execPath, [here("look.mjs"), home, "4187"], { env: { ...process.env, KIT_PLAYER_HOME: theirs } });
await new Promise((up) => host.stdout.once("data", up));
after(() => { host.kill(); rmSync(join(home, ".."), { recursive: true, force: true }); });

// As much of a browser as the page needs to write its text: `html` is the last thing it wrote.
Uint8Array.fromBase64 ??= (s) => new Uint8Array(Buffer.from(s, "base64"));
let html = "", store = {};
const real = fetch, nothing = { childNodes: [], children: [], focus() {}, addEventListener() {}, scrollTo() {}, closest: () => null };
Object.assign(globalThis, {
  localStorage: { getItem: (k) => store[k] ?? null, setItem: (k, v) => { store[k] = v; } }, innerWidth: 1180, addEventListener() {}, setInterval() {}, matchMedia: () => ({ matches: true }),
  document: { hidden: false, body: nothing, activeElement: nothing, addEventListener() {}, querySelector: () => ({ ...nothing, clientWidth: 1180 }), querySelectorAll: () => [], createElement: () => ({ content: nothing, set innerHTML(v) { html = v; } }) },
  fetch: (path, o) => real(url + path, { ...o, headers: { origin: url } }),
});
const page = build(), script = page.slice(page.indexOf('<script type="module">') + 22, page.lastIndexOf("</script>"));
const start = (mark) => import(`data:text/javascript;base64,${Buffer.from(`${script}\n// ${mark}\nglobalThis.page = { ui, act, tick, draw, l: () => l, day: () => day, measured: (s) => { samples = s; }, samples: () => samples, say, ended: (j) => { gone = j; }, hush: (t = 0) => { heard = t; }, player: () => player, readPlayers: () => reading, opened, jobs };`).toString("base64")}`);
await start("the window");
const { ui, act, tick, draw, l, day, measured, ended, hush, player, readPlayers, opened, jobs: read_ } = globalThis.page;

function whole(name) {
  draw();
  const text = html.replace(/data:image[^"]*/g, "");
  assert.doesNotMatch(text, /undefined|NaN|\[object|Infinity/, name);
  const open = [];
  for (const [, end, tag, self] of text.matchAll(/<(\/?)([a-z][a-z0-9]*)(?:"[^"]*"|[^>"])*?(\/?)>/gi)) if (!self && tag !== "img") end ? assert.equal(open.pop(), tag, name) : open.push(tag);
  assert.deepEqual(open, [], name);
  return text;
}
test("every screen is whole", async () => {
  await tick(); await new Promise((r) => setTimeout(r, 1200)); await tick();
  const job = l().running[0], bad = [...day().runs.values()].find((r) => !r.ok);
  assert.match(whole("list"), /3 running/);
  await act(`job:${job.job}`); await act(`sure:${job.job}`); assert.match(whole("open job"), /Its work so far is lost.*Stop now.*Keep running/s); assert.doesNotMatch(whole("open job"), />(Close|Cancel)</); await act("close");
  ended([{ ...job, job: 1, ended: Date.now(), run: { ...bad, job: 1, key: job.key } }]); assert.match(whole("its own result"), new RegExp(`data-key="1".*?${bad.why.split(/["']/)[0]}`, "s")); whole("a job that has just ended"); ended([]);
  // On the wall the next job waits for the place of who has just ended: it never has one tile more for that moment.
  const all = l().running, tiles = () => [...whole("the wall").matchAll(/class="tile" data-key="(\d+)"/g)].map((m) => +m[1]); await act("view:wall"); const was = tiles(); assert.equal(was.length, 3);
  l().running = [...all.filter((j) => j.job !== was[1]), { ...job, job: 777, since: Date.now() }]; ended([{ ...all.find((j) => j.job === was[1]), ended: Date.now(), run: { ...bad, job: was[1] } }]); assert.deepEqual(tiles(), was);
  ended([]); assert.deepEqual(tiles(), was.with(1, 777)); l().running = all; tiles(); await act("view:list");
  l().waiting = [1, 2, 3].map((n) => ({ ...job, job: 900 + n, why: "needs 1 more Studio, 0 to give: Studio lets this PC open 12 at most, 12 are open" }));
  // Who waits is one line, however many reasons there are, and opens like a job.
  const said = () => /data-do="waits"[^>]*><span class="cut">(.*?)<\/span>/.exec(whole("the line"))[1]; assert.equal(said(), "3 waiting for a free Studio");
  l().waiting[2].why = "needs 9 GB of memory, 2.1 to give and 2 stay free; 3 at work"; l().waiting[1].why = "waits for the first job on the same place"; assert.equal(said(), "3 waiting · 1 for a free Studio · 1 for the same place · 1 for memory");
  l().waiting[1].why = "waits for the first job on a big place that kit has not seen yet: j7"; assert.equal(said(), "3 waiting · 1 for a free Studio · 1 for the first job on a big new place · 1 for memory");
  await act("waits"); l().waiting = [1, 2, 3].map((n) => ({ ...job, job: 900 + n, why: "needs 1 more Studio, 0 to give" })); assert.match(whole("the line, open"), /<aside.*3 waiting<\/h2><div class="soft">for a free Studio<.*data-key="903"/s); await act("close");
  for (const v of ["wall", "town"]) { await act(`view:${v}`); whole(v); }
  await act("page:done"); whole("finished"); await act("failing:1"); await act(`job:${bad.job}`); assert.match(whole("a failed job"), /Failed (at|\d+ times)/);
  await act("page:pc"); whole("this PC, new");
  measured(Array.from({ length: 90 }, (_, i) => [new Date().setHours(0, 0, 0, 0) + i * 60_000, 20, 40, 3, 12])); assert.match(whole("this PC"), /Studios 3\.0 GB, other programs 17\.0 GB/); await act("cpu:1"); whole("processor");
  await act(`review:${l().asks[0].job}`); assert.match(whole("the question"), /Players get it at once/); 
  // What the tests say when he is asked: never more than kit knows.
  const { folder, place } = ui.review, mine = () => [...day().runs.values()].filter((r) => r.folder === folder), says = (name) => /class="tests">(.*?)<\/div><\/div>.*?(<button[^>]*data-do="yes".*?<\/button>)/s.exec(whole(name)).slice(1);
  for (const r of mine()) r.ok = true;
  // What still runs can still fail: no tick before all have ended.
  const runs = l().running; assert.match(says("some still run")[0], /\d still running, none fail so far/); assert.doesNotMatch(says("some still run")[0], /<svg|None of its/); l().running = [];
  assert.match(says("all pass")[0], /<svg.*None of its jobs fail/); assert.match(says("all pass")[1], /class="yes".*>Publish</);
  const old = mine()[0]; Object.assign(old, { ok: false, failed_at: 1 }); day().published.push({ to: place, at: Date.now(), why: "version 45" });
  assert.match(says("failed before the last publish, and still")[0], /1 of its jobs still fails/); assert.match(says("still fails")[1], /class="edge" .*>Publish anyway</);
  // Of many that fail as many names as fit, whole; a click shows all of them.
  assert.match(says("one name")[0], new RegExp(`<span class="soft cut">${old.title}</span>`));
  await act("fails"); assert.match(whole("all that still fail"), new RegExp(`1 still failing.*${old.title}`, "s")); await act("failing:"); await act("page:now"); await act(`review:${l().asks[0].job}`);
  // The bar and the sheet tell our own result, before what the agent says.
  assert.match(html, /<footer.*?<b>Publish Slime Shop\?<\/b><span class="soft">1 of its jobs still fails</s); assert.ok(html.indexOf('class="tests"') < html.indexOf("Agent said"));
  old.ok = true; l().running = runs; l().stale = Date.now();
  assert.match(says("kit is silent")[0], /No answer from kit, these results may be old/); assert.doesNotMatch(says("kit is silent")[0], /<svg|None of its jobs fail/); assert.match(says("kit is silent")[1], / disabled>/);
  // The same when nothing else waits: then core.ts has no word for it.
  l().stale = null; hush(); assert.match(says("kit is silent, nothing waits")[1], / disabled>/);
  hush(Date.now() + 60_000); assert.match(says("the clock was set back")[1], / disabled>/);
  await act("back");
  // On a phone: the open job and the question are sheets, and a tab's icon stands over its name.
  globalThis.innerWidth = 393; await act("page:now"); await act("view:list"); await act(`job:${job.job}`); assert.match(whole("a sheet"), /class="shade" data-key="pane"[^>]*data-do="close"><aside class="pane sheet"/); assert.match(html, /<svg[^>]*>.*?<\/svg>Finished</s); await act("close");
  for (const p of ["view:wall", "page:done", "page:pc"]) { await act(p); whole(p); } assert.doesNotMatch(html, /data-do="pause"/);
  await act(`review:${l().asks[0].job}`); whole("the question, a sheet"); await act("back");
  globalThis.innerWidth = 1180; await act("page:now"); await act("view:list");
  Object.assign(l(), { running: [], waiting: [], asks: [], kept: [], paused: true }); await Promise.resolve(); assert.match(html, /<main/);
  assert.match(whole("nothing runs"), /Last finished/); assert.equal(whole("nothing runs").match(/class="job"/g).length, 5);
});

test("the players: their own jobs, however alike the numbers", async () => {
  alive(); await tick(); await readPlayers(); await act("page:player"); await readPlayers();
  const [busy, ...free] = player().open, wall = whole("the players");
  assert.match(wall, /3 players open/); assert.match(wall, /1 at work/);
  // Its name, or its place among all; the free ones last, in the same tile.
  assert.match(wall, /Buy a slime<.*num">0:05<.*whose">Player 2 · Slime Shop<.*Walks to the shop.*Open, nothing to do.*cut">Player 3<.*Open, nothing to do.*cut">Left door<.*1 min</s); assert.ok(free.every((p) => p.job.free)); assert.equal(wall.match(/class="pic"/g).length, 3); assert.equal(wall.match(/class="tile"[^>]*data-do/g).length, 1);
  assert.match(wall, /aria-label="Pause queue in the Roblox Player"/);
  player().paused = true; assert.match(whole("the players, paused"), />Paused<.*>3 players open · 1 still at work</s); player().paused = false;
  await act("view:list"); assert.match(whole("the players as a list"), /Buy a slime.*who">Player 2 ·<.*Open, nothing to do.*who">Left door</s); assert.equal(ui.view, "list");
  // The job 40807 of kit and that of the player stay two.
  assert.notEqual(busy.job.job, 40807); await act(`job:${busy.job.job}`); await tick();
  assert.equal(ui.page, "player"); assert.equal(opened().title, "Buy a slime"); assert.match(whole("a player's job"), /<h2>Buy a slime<\/h2><div class="soft cut">Player 2 · Slime Shop.*Step 2 of 5/s); assert.equal(read_.get(busy.job.job).pictures.at(-1), "shot-10.png");
  await act("page:done"); await act(`job:${[...player().runs.values()][0]?.job ?? busy.job.job}`); assert.equal(ui.page, "player"); await act("close");
  // Nobody writes any more: no player is open, and kit's page does not mind.
  player().open = []; assert.match(whole("no player"), /No agent is playing/); assert.doesNotMatch(html, /data-do="pause"/);
});

test("the phone's graph has no hole that the PC's own has not", async () => {
  // Its copy of the last start: two hours missing, and an end so fresh that nothing seems to lack. The first time the PC's hours do not come.
  const now = Date.now(), point = (ago) => [now - ago * 60_000, 20, 40, 3, 12], day = new Date(now - new Date(now).getTimezoneOffset() * 60_000).toISOString().slice(0, 10), head = { get: () => `${Date.now()} ${day}` };
  store.load = JSON.stringify([point(130), point(1)]); let asked = 0;
  document.querySelector = (q) => (q === "meta[name=kit-phone]" ? { content: head.get() } : nothing); document.getElementById = () => null;
  const one = (q) => (q.what !== "hours" ? fetchOne(q) : asked++ ? { ok: Array.from({ length: 130 }, (_, i) => point(130 - i)) } : { error: "os error 32" }), fetchOne = async (q) => (await real(`${url}/ask`, { method: "POST", body: JSON.stringify(q), headers: { origin: url } })).json();
  globalThis.fetch = async (to, o) => { if (to === "/wait") return JSON.parse(o.body) ? new Promise(() => {}) : { ok: true, status: 200, headers: head, json: async () => ({ mark: 1, set: {} }) }; const all = await Promise.all(JSON.parse(o.body).map(one)); return { ok: true, status: 200, headers: head, json: async () => all }; };
  await start("the phone"); const phone = globalThis.page; await phone.tick(); assert.equal(phone.samples().length, 2);
  await new Promise((r) => setTimeout(r, 300)); await phone.tick(); assert.equal(asked, 2); assert.ok(phone.samples().length >= 130);
});

test("a step in the player's own words stays as it stands", () => {
  assert.deepEqual(["waits for player 2", "runs from the blocks", "wait 5s", "run", "assert(x)"].map(globalThis.page.say), ["Waits for player 2", "Runs from the blocks", "Waits 5 s", "Runs a check on the server", "Runs a check on the server"]);
});
