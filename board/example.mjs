// A believable day of kit in a home folder of its own, to look at the board without a Studio. It plays the hub's part:
// docs/DESIGN.md, "What the board reads and writes".
//   node board/example.mjs [folder]        fills it: 16 chats, 400 jobs, three running, one waiting, one that asks, one lost
//   node board/example.mjs play [folder]   then lives in it: a new second every second (Ctrl+C ends it)
import { execFileSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { crc32, deflateSync } from "node:zlib";

const play = process.argv[2] === "play";
const HOME = process.argv[play ? 3 : 2] ?? "C:/tmp/kit-new/board-home";
const at = (...p) => join(HOME, ...p);
const json = (file, v) => { writeFileSync(`${file}.part`, JSON.stringify(v)); renameSync(`${file}.part`, file); };
const pad = (n) => String(n).padStart(2, "0");
const day = (t) => { const d = new Date(t); return at("days", `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}.jsonl`); };
let seed = 7;
const rnd = () => { seed = (seed * 16807) % 2147483647; return seed / 2147483647; };
const pick = (list) => list[Math.floor(rnd() * list.length)];

const PLACES = { "Slime Shop": 81234567890, City: 81234567901, Rounds: 81234567912, "Hat Trade": 81234567923 };
const CHATS = [
  ["Shop chat", "Slime Shop", "Fix the coin sound, then publish", 9, 11, ["Does the shop open and take the coins?", "Buy button on a phone", "Prices from the table"]],
  ["Map chat", "City", "Light the harbour at night", 6, 11, ["Four pictures of the harbour", "Lamps on the pier", "Count parts without anchor"]],
  ["Rounds chat", "Rounds", "Write the tests for round 3", 3, 10, ["Round logic: 42 tests", "The timer ends the round", "Late player joins"]],
  ["Trade chat", "Hat Trade", "Two players swap a hat", 1, 5, ["Two players trade a hat", "Trade window closes", "Hat goes back on cancel"]],
  ["Pets that follow", "Slime Shop", "Pets stay behind doors", 4, 7, ["Pet walks through the door"]], ["Boat physics", "City", "Tune the turning", 2, 6, ["Boat turns in 4 seconds"]],
  ["Menu on phones", "Slime Shop", "Check every menu at 402 px", 5, 6, ["Settings menu on a phone"]], ["Leaderboard", "Rounds", "Sort by wins", 2, 3, ["Ten players in order"]],
  ["Traffic lights", "City", "Cars wait at red", 7, 9, ["Cars stop at red"]], ["Quest texts", "Slime Shop", "Shorten the first quest", 3, 4, ["Quest 1 can be finished"]],
  ["Spectator camera", "Rounds", "Follow the last player", 1, 4, ["Camera follows the winner"]], ["Hat models", "Hat Trade", "Shrink the big hats", 8, 12, ["Hats fit every head"]],
  ["Save data", "Slime Shop", "Move old saves over", 2, 8, ["Old save loads"]], ["City sounds", "City", "Quieter wind", 5, 5, ["Sounds near the park"]],
  ["Frame times", "City", "Find the slow script", 3, 5, ["Frame time downtown"]], ["Anti-cheat", "Rounds", "Speed check on the server", 4, 9, ["Too fast gets sent back"]],
].map(([title, place, now, done, all, jobs], i) => ({ id: `thr_example${pad(i + 1)}`, title, place, now, done, all, jobs, cwd: at("projects", place.replace(" ", "-")) }));
/** The steps of every job here, in kit's own words. */
const STEPS = ["game", "client", 'click "Buy"', "key W 5s", "shot after"];
const ERRORS = ["Hat is not a valid member of Backpack \"Player1.Backpack\"", "expected 120 coins, got 100", "attempt to index nil with 'Position'", "no button \"Buy\" on the screen"];

/** A small picture for a job: a few houses by day, at dusk, at night or in the rain, each job its own. */
function picture(file) {
  const k = +(/(\d+)[\\/][^\\/]*$/.exec(file)?.[1] ?? 7), of = (list, n) => list[n % list.length], w = 480, h = 270, rows = Buffer.alloc(h * (w * 3 + 1));
  const [top, low, lit] = of([[[84, 134, 196], [172, 204, 216]], [[62, 52, 96], [236, 154, 112], 1], [[12, 18, 38], [44, 60, 98], 1], [[140, 148, 156], [200, 203, 206]]], k), ground = of([[74, 122, 82], [198, 174, 122], [82, 86, 94], [122, 104, 82], [60, 98, 104]], k >> 2);
  const houses = Array.from({ length: 4 + (k % 4) }, (_, i) => [(k * (i + 1) * 97) % 440, 60 + ((k * (i + 5) * 23) % 110), 44 + ((k * (i + 3) * 17) % 60), of([[214, 170, 110], [196, 92, 74], [226, 220, 206], [104, 128, 150], [122, 96, 140], [90, 140, 120]], k + i * 2)]).sort((a, b) => a[1] - b[1]);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const a = houses.find((o) => x >= o[0] && x < o[0] + o[2] && y >= o[1] && y < 206), pane = a && (x - a[0]) % 16 > 5 && (x - a[0]) % 16 < 12 && (y - a[1]) % 20 > 7 && (y - a[1]) % 20 < 15 && y < 198, dim = lit ? 0.45 : 1;
    const c = pane ? (lit && (x * 7 + a[1]) % 5 ? [255, 214, 120] : [58, 72, 84]) : a ? a[3].map((v) => v * dim * (x > a[0] + a[2] * 0.7 ? 0.8 : 1)) : y > 196 ? ground.map((v) => v * (lit ? 0.5 : 1) * (1.08 - (y - 196) / 400)) : top.map((v, i) => v + ((low[i] - v) * y) / 196);
    rows.set(c.map((v) => Math.min(255, v)), y * (w * 3 + 1) + 1 + x * 3);
  }
  const part = (type, data) => { const b = Buffer.concat([Buffer.from(type), data]), n = Buffer.alloc(4), c = Buffer.alloc(4); n.writeUInt32BE(data.length); c.writeUInt32BE(crc32(b)); return Buffer.concat([n, b, c]); };
  const head = Buffer.alloc(13); head.writeUInt32BE(w, 0); head.writeUInt32BE(h, 4); head.set([8, 2], 8);
  writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), part("IHDR", head), part("IDAT", deflateSync(rows)), part("IEND", Buffer.alloc(0))]));
}

/** The call: its folder, its text and the promise that it gets an answer. */
function call(job, chat, title, sent, open) {
  mkdirSync(at("jobs", String(job)), { recursive: true });
  json(at("jobs", String(job), "call.json"), { job, chat: chat.id, cwd: chat.cwd, title, what: `${chat.place}.rbxl`, nth_place: 0, nth_job: 0, place: `${chat.cwd}/${chat.place}.rbxl`, copy: "place.rbxl", saves: [], sent });
  writeFileSync(at("jobs", String(job), "job.luau"), `--@ job ${title}\n--@ ${STEPS[0]}\n--@ ${STEPS[1]}\nlocal shop = game.Players.LocalPlayer.PlayerGui:WaitForChild("Shop")\nreturn shop.Enabled\n${STEPS.slice(2).map((s) => `--@ ${s}\n`).join("")}`);
  if (open) writeFileSync(at("line", String(job)), "");
}
/** The end: the answer in the folder, one line in the day's file, the promise gone. */
function end(job, chat, title, sent, began, ended, more = {}) {
  const l = { job, chat: chat.id, cwd: chat.cwd, title, place: `${chat.cwd}/${chat.place}.rbxl`, verdict: "OK", why: "", sent, began, ended, tries: 1, gb: 1.2, cpu_s: 4.1, world: "game", ...more };
  const bad = l.verdict === "FAIL";
  const parts = [{ n: 1, line: 3, what: "client", ms: 900, value: "true", error: null, files: [] }, { n: 2, line: 6, what: 'click "Buy"', ms: 400, value: null, error: bad ? l.why : null, files: [] }];
  if (l.picture) { picture(at("jobs", String(job), l.picture)); parts.push({ n: 5, line: 8, what: "shot after", ms: 600, value: null, error: null, files: [l.picture] }); }
  json(at("jobs", String(job), "answer.json"), { verdict: l.verdict, why: l.why, ms: ended - began, parts, errors: bad ? [l.why] : [], warnings: 0, noise: 3 });
  appendFileSync(day(ended), `${JSON.stringify({ ...l, picture: l.picture && at("jobs", String(job), l.picture) })}\n`);
  rmSync(at("line", String(job)), { force: true });
}

function fill() {
  // Never empties a folder that is not an example.
  if (existsSync(HOME) && !existsSync(at("example.json"))) throw new Error(`${HOME} is there and is no example: nothing done`);
  rmSync(HOME, { recursive: true, force: true });
  for (const d of ["line", "jobs", "days"]) mkdirSync(at(d), { recursive: true });
  const now = Date.now(), start = Math.max(new Date(now).setHours(0, 0, 0, 0), now - 10 * 3_600_000);
  const pc = Array.from({ length: 2160 }, (_, i) => {
    const a = i / 90, gb = 2.4 + Math.sin(a) + Math.sin(a * 2.7) * 0.7, cpu = 9 + 7 * Math.sin(a * 1.3) + rnd() * 3;
    return [now - (2160 - i) * 10_000, 23.5 + Math.sin(a / 3) + gb, 24 + 9 * Math.sin(a / 2) + cpu, gb, cpu];
  });
  json(at("example.json"), { pc, chats: Object.fromEntries(CHATS.map((c) => [c.id, { title: c.title, project: c.place, now: c.now, done: c.done, all: c.all }])) });
  for (const c of CHATS) if (!existsSync(c.cwd)) {
    mkdirSync(c.cwd, { recursive: true });
    const git = (...a) => execFileSync("git", ["-C", c.cwd, "-c", "user.name=example", "-c", "user.email=example@example.invalid", ...a], { stdio: "ignore", windowsHide: true });
    git("init");
    for (let i = 0; i < 3; i++) git("commit", "--allow-empty", "-m", `step ${i + 1}`);
  }
  // Three days before, only their lines: 10,000 jobs each.
  for (let d = 1; d <= 3; d++) {
    const noon = new Date(now).setHours(12, 0, 0, 0) - d * 86_400_000;
    appendFileSync(day(noon), Array.from({ length: 10_000 }, (_, i) => `${JSON.stringify({ job: d * 10_000 + i, chat: CHATS[i % 16].id, cwd: CHATS[i % 16].cwd, title: CHATS[i % 16].jobs[0], place: `${CHATS[i % 16].place}.rbxl`, verdict: i % 40 ? "OK" : "FAIL", why: "", sent: noon + i * 1000, began: noon + i * 1000 + 2000, ended: noon + i * 1000 + 19_000, tries: i % 900 ? 1 : 2, gb: 1.2, cpu_s: 4, world: "game" })}\n`).join(""));
  }
  const ends = Array.from({ length: 400 }, () => start + rnd() * (now - 20_000 - start)).sort((a, b) => a - b).map(Math.round);
  ends.forEach((ended, i) => {
    const job = 40_400 + i, chat = CHATS[Math.floor(rnd() ** 1.7 * 16)], title = chat === CHATS[3] ? pick(chat.jobs.slice(1)) : pick(chat.jobs), ms = 4000 + rnd() * 18_000, sent = Math.round(ended - ms - 1500);
    call(job, chat, title, sent, false);
    // The Trade chat fails the same step for the last 50 minutes; one job is lost to Studio; the rest is mostly fine.
    const more = i === 300 ? { verdict: "BROKEN", why: "Studio closed by itself three times; nothing was saved", tries: 3 }
      : i === 380 ? { published: PLACES[chat.place], draft: true, version: 46 } : i % 67 === 0 ? { published: PLACES[chat.place], version: 40 + i / 67 } : i % 45 === 0 ? { saved: `${chat.cwd}/${chat.place}.rbxl` }
      : chat.title !== "Trade chat" && rnd() < 0.05 ? { verdict: "FAIL", why: pick(ERRORS.slice(1)) } : i % 90 === 1 ? { tries: 2 } : {};
    end(job, chat, title, sent, sent + 1500, ended, { ...more, ...(i % 7 === 0 ? { picture: "after.png" } : {}) });
  });
  for (let i = 0; i < 6; i++) { const t = now - 52 * 60_000 + i * 10 * 60_000; call(40_800 + i, CHATS[3], CHATS[3].jobs[0], t - 9000, false); end(40_800 + i, CHATS[3], CHATS[3].jobs[0], t - 9000, t - 8000, t, { verdict: "FAIL", why: ERRORS[0] }); }
  call(40_806, CHATS[0], "Slime Shop, version 46", now - 240_000, true);
  json(at("jobs", "40806", "asks"), { what: "publish", place: PLACES["Slime Shop"], say: "212 changes since version 45, all 42 tests passed", file: "a41f09c2" });
  [0, 1, 2, 3].forEach((c, i) => call(40_807 + i, CHATS[c], CHATS[c].jobs[0], now - [12, 8, 19, 15][i] * 1000, true));
  json(at("now.json"), { at: now, pid: 0, exe: "example", studios: [0, 1, 2].map((i) => studio(40_807 + i, now - [12, 8, 19][i] * 1000, i)), waiting: [{ job: 40_810, why: "needs 9 GB of memory, 2.1 to give and 2 stay free; 3 at work" }], trouble: [] });
}

const studio = (job, since, i, step = 3) => ({ pid: 9000 + i, state: "plays", job, part: `${step} of 5: ${STEPS[step - 1]}`, since, gb: [1.4, 1, 0.7][i], cpu: [0.9, 0.5, 0.3][i], window: false });

function live() {
  const read = (job) => JSON.parse(readFileSync(at("jobs", String(job), "call.json"), "utf8"));
  const first = JSON.parse(readFileSync(at("now.json"), "utf8"));
  let next = 40_811, waiting = first.waiting.map((w) => w.job);
  while (existsSync(at("jobs", String(next)))) next++;
  const runs = first.studios.map((s) => ({ job: s.job, since: Date.now(), last: 9 + rnd() * 15 }));
  const chatOf = (c) => CHATS.find((x) => x.id === c.chat);
  setInterval(() => {
    const now = Date.now(), paused = existsSync(at("pause"));
    runs.forEach((r, i) => {
      if (r.job && now - r.since > r.last * 1000) {
        const c = read(r.job), hat = c.title === CHATS[3].jobs[0], bad = hat || rnd() < 0.08;
        end(r.job, chatOf(c), c.title, c.sent, r.since, now, bad ? { verdict: "FAIL", why: hat ? ERRORS[0] : pick(ERRORS.slice(1)) } : rnd() < 0.3 ? { picture: "after.png" } : {});
        r.job = 0;
      }
      if (!r.job && !paused && waiting.length && rnd() < 0.5) runs[i] = { job: waiting.shift(), since: now, last: 8 + rnd() * 16 };
    });
    if (waiting.length < 3 && rnd() < 0.22) { const c = pick(CHATS); call(next, c, pick(c.jobs), now, true); waiting.push(next++); }
    // His answer to the job that asks, as the hub would take it.
    if (existsSync(at("line", "40806")) && existsSync(at("jobs", "40806", "yes"))) end(40_806, CHATS[0], "Slime Shop, version 46", now - 9000, now - 3000, now, { published: PLACES["Slime Shop"], version: 46 });
    else if (existsSync(at("line", "40806")) && existsSync(at("jobs", "40806", "no"))) end(40_806, CHATS[0], "Slime Shop, version 46", now - 9000, now - 3000, now, { verdict: "STOPPED", why: "the owner said no" });
    json(at("now.json"), { at: now, pid: process.pid, exe: "example", trouble: [], waiting: waiting.map((job) => ({ job, why: "needs 1.3 GB of memory, 0.4 to give and 2 stay free; 3 at work" })),
      studios: runs.flatMap((r, i) => (r.job ? [studio(r.job, r.since, i, 1 + Math.min(4, Math.floor(((now - r.since) / r.last) * 0.005)))] : paused ? [] : [{ pid: 9000 + i, state: "empty", since: now, gb: 0.6, cpu: 0.1, window: false }])) });
  }, 1000);
}

if (play) live(); else fill();
