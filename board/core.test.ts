// Only what could lie silently: a page that looks alive when nobody works, a yes that hits something the owner did not
// see, and a big day that is read slowly, twice or not to its end.
import assert from "node:assert/strict";
import { appendFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test, type TestContext } from "node:test";
import { Day, live, respond } from "./core.ts";

const NOW = Date.now();
function home(t: TestContext) {
  const dir = mkdtempSync(join(tmpdir(), "kit-board-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  mkdirSync(join(dir, "line"));
  const job = (n: number, sent: number, asks?: object) => {
    mkdirSync(join(dir, "jobs", String(n)), { recursive: true });
    writeFileSync(join(dir, "jobs", String(n), "call.json"), JSON.stringify({ chat: "thr_a", title: `job ${n}`, sent }));
    if (asks) writeFileSync(join(dir, "jobs", String(n), "asks"), JSON.stringify(asks));
    writeFileSync(join(dir, "line", String(n)), "");
  };
  const says = (at: number, more = {}) => writeFileSync(join(dir, "now.json"), JSON.stringify({ at, studios: [{ state: "plays", job: 1, since: at, gb: 1, cpu: 1 }], waiting: [], trouble: [], ...more }));
  return { dir, job, says, has: (n: number, f: string) => existsSync(join(dir, "jobs", String(n), f)) };
}

test("an old now.json while jobs wait is said, and its Studios are not shown as running", async (t) => {
  const h = home(t);
  h.job(1, NOW - 60_000);
  h.says(NOW - 2000);
  assert.deepEqual([(await live(h.dir, NOW)).stale, (await live(h.dir, NOW)).running.length], [null, 1]);
  h.says(NOW - 11_000);
  const l = await live(h.dir, NOW);
  assert.deepEqual([l.stale, l.running.length, l.waiting.length, l.studios], [NOW - 11_000, 0, 1, null]);
  rmSync(join(h.dir, "now.json"));
  assert.equal((await live(h.dir, NOW)).stale, 0, "never written counts too");
  writeFileSync(join(h.dir, "pause"), "");
  assert.equal((await live(h.dir, NOW)).stale, null, "his own pause is no trouble");
});

test("nobody works and nothing waits: no alarm, also for a job sent just now or one that waits for him", async (t) => {
  const h = home(t);
  h.says(NOW - 3_600_000);
  h.job(2, NOW - 3000);
  h.job(3, NOW - 900_000, { what: "publish", place: 5, say: "", file: "f" });
  const l = await live(h.dir, NOW);
  assert.deepEqual([l.stale, l.running.length, l.asks.map((a) => a.job)], [null, 0, [3]]);
});

test("a job the hub does not name shows as waiting", async (t) => {
  const h = home(t);
  h.job(1, NOW - 60_000); h.job(2, NOW - 60_000);
  h.says(NOW);
  assert.deepEqual((await live(h.dir, NOW)).waiting.map((w) => w.job), [2]);
});

test("a yes counts once, for exactly the job, the place and the file he was shown", async (t) => {
  const h = home(t), shown = { what: "publish", place: 5, file: "f1" };
  h.job(1, NOW, { ...shown, say: "" }); h.job(2, NOW, { ...shown, say: "", place: 6 }); h.job(3, NOW);
  await assert.rejects(respond(h.dir, 2, "yes", shown), /something else/);
  await assert.rejects(respond(h.dir, 1, "yes", { ...shown, file: "f0" }), /something else/);
  await assert.rejects(respond(h.dir, 1, "yes", { ...shown, what: "cloud" }), /something else/);
  await assert.rejects(respond(h.dir, 3, "yes", shown), /no longer asks/);
  assert.ok(![1, 2, 3].some((n) => h.has(n, "yes")), "nothing was written");
  await respond(h.dir, 1, "yes", shown);
  assert.equal(readFileSync(join(h.dir, "jobs/1/yes"), "utf8"), "f1");
  await assert.rejects(respond(h.dir, 1, "no", shown), /already/);
  assert.ok(!h.has(1, "no") && !h.has(2, "yes"));
});

test("a yes and a no at the same moment: one of them counts, the other one is told", async (t) => {
  const h = home(t), shown = { what: "publish", place: 5, file: "f1" };
  for (let n = 1; n <= 40; n++) {
    h.job(n, NOW, { ...shown, say: "" });
    const said = await Promise.allSettled([respond(h.dir, n, "yes", shown), respond(h.dir, n, "no", shown), respond(h.dir, n, "yes", shown)]);
    assert.deepEqual([said.filter((s) => s.status === "fulfilled").length, Number(h.has(n, "yes")) + Number(h.has(n, "no")), h.has(n, "answer.part")], [1, 1, false]);
  }
});

test("a day of 30,000 lines is read in under a second, then only its new end, and no half line", async (t) => {
  const h = home(t), file = join(h.dir, "day.jsonl");
  const line = (job: number) => `${JSON.stringify({ job, chat: `thr_${job % 16}`, cwd: "C:/x", title: `t${job % 50} é`, place: "Town.rbxl", verdict: job % 20 ? "OK" : "FAIL", why: `line ${job}`, sent: NOW - 9000, began: NOW - 8000, ended: NOW, tries: 1, gb: 1.3, cpu_s: 4.1, world: "game" })}\n`;
  writeFileSync(file, Array.from({ length: 30_000 }, (_, i) => line(i + 1)).join(""));
  const day = new Day(file), from = performance.now();
  await day.read();
  const first = performance.now() - from;
  assert.deepEqual([day.done, day.errors.size, day.unread], [30_000, 1, 0]);
  assert.ok(first < 1000, `${first} ms`);
  const [half, rest] = [line(30_001).slice(0, 40), line(30_001).slice(40)];
  appendFileSync(file, half);
  await day.read();
  assert.equal(day.done, 30_000);
  appendFileSync(file, rest + line(30_002));
  const again = performance.now();
  await Promise.all([day.read(), day.read()]);
  assert.deepEqual([day.done, day.unread], [30_002, 0]);
  assert.ok(performance.now() - again < first / 4, "the whole day was read again");
  t.diagnostic(`first ${first.toFixed(0)} ms, the new end ${(performance.now() - again).toFixed(1)} ms`);
});

/** A day with these lines: a passed job of Town in chat a, unless said otherwise. */
async function dayOf(t: TestContext, ...lines: object[]) {
  const file = join(home(t).dir, "day.jsonl");
  writeFileSync(file, lines.map((l, i) => `${JSON.stringify({ job: i + 1, chat: "a", title: "coins", place: "Town.rbxl", verdict: "OK", sent: NOW, ended: NOW + i, ...l })}\n`).join(""));
  const day = new Day(file);
  await day.read();
  return day;
}

test("a failed job is fixed only by the same job in the same place", async (t) => {
  const failed = { verdict: "FAIL", why: "no coins" };
  assert.equal((await dayOf(t, failed, { place: "Other.rbxl" })).today().errors[0]!.fixed, false);
  assert.equal((await dayOf(t, failed, {})).today().errors[0]!.fixed, true);
});

test("what is counted is the whole day, also where the list is cut", async (t) => {
  const many = (n: number, more: (i: number) => object) => Array.from({ length: n }, (_, i) => more(i));
  const { count, ...lists } = (await dayOf(t, ...many(21, (i) => ({ verdict: "FAIL", why: `fault ${"x".repeat(i)}` })), ...many(51, (i) => ({ saved: `C:/${i}` })),
    ...many(51, () => ({ published: 7 })), ...many(51, () => ({ verdict: "BROKEN" })))).today();
  assert.deepEqual(count, { failed: 21, errors: 21, published: 51, drafts: 0, saved: 51, lost: 51 });
  assert.deepEqual([lists.errors.length, lists.saved.length, lists.published.length, lists.lost.length], [20, 50, 50, 50]);
});

test("a draft is not published", async (t) => {
  const { published, drafts } = (await dayOf(t, { published: 7 }, { published: 123456, draft: true })).today();
  assert.deepEqual([published.map((j) => j.to), drafts.map((j) => j.to)], [[7], [123456]]);
});

test("a job that plays says what it does, or that it plays", async (t) => {
  const h = home(t), part = async (s: object) => { h.says(NOW, { studios: [{ state: "plays", job: 1, since: NOW, gb: 1, cpu: 1, ...s }] }); return (await live(h.dir, NOW)).running[0]!.part; };
  h.job(1, NOW);
  assert.deepEqual([await part({}), await part({ part: "3 of 5: click Buy" }), await part({ state: "starts" })], ["plays", "3 of 5: click Buy", "Studio starts"]);
});

test("a line too long to read is counted once and the day goes on behind it", { timeout: 5000 }, async (t) => {
  const file = join(home(t).dir, "day.jsonl"), good = `${JSON.stringify({ job: 1, chat: "a", verdict: "OK", sent: NOW, ended: NOW })}\n`, day = new Day(file);
  writeFileSync(file, good + "x".repeat(2_500_000));
  await day.read();
  assert.deepEqual([day.done, day.unread], [1, 1]);
  appendFileSync(file, `yy\n${good}`);
  await day.read();
  assert.deepEqual([day.done, day.unread], [2, 1]);
});

test("a day that cannot be read is no day without failures, and one that got shorter is counted anew", async (t) => {
  const h = home(t), file = join(h.dir, "day.jsonl"), line = (job: number, verdict = "OK") => `${JSON.stringify({ job, chat: "a", title: `t${job}`, place: "Town.rbxl", verdict, why: "", sent: NOW, ended: NOW })}\n`;
  const day = new Day(file);
  await day.read(); // not there yet
  mkdirSync(join(h.dir, "a folder"));
  await assert.rejects(new Day(join(h.dir, "a folder")).read());
  writeFileSync(file, line(1) + line(2) + line(3));
  await day.read();
  writeFileSync(file, line(1) + line(4, "FAIL"));
  await day.read();
  assert.deepEqual([day.done, day.chats.get("a")!.failed], [2, 1]);
});

test("a job that ran three times is one row, with its last result, its failures and its last picture", async (t) => {
  const day = await dayOf(t, { cwd: "C:\\Repos\\Town", picture: "a.jpg" }, { verdict: "FAIL", why: "no coins", cwd: "C:/Repos/Town" }, { cwd: "C:/Repos/Town" }, { title: "other", cwd: "C:/Repos/Hat" });
  const [coins, other] = [...day.runs.values()];
  assert.deepEqual([coins!.n, coins!.failed, coins!.ok, coins!.picture, coins!.job, other!.n], [3, 1, true, "a.jpg", 3, 1]);
  assert.deepEqual([coins!.folder, other!.folder, day.chatList(NOW)[0]!.ms], ["Town", "Hat", coins!.ms * 4]);
});
