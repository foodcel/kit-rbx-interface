// host.js as it runs on the iPhone, without a browser: what goes over the air, and what a lost net does.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const sent = [], turned = [], off = { id: "off", setAttribute() {}, remove() { over = null; } };
let over = null, gone = "", reply, waits = (mark) => (mark ? new Promise(() => {}) : head({ json: async () => ({ mark: 1, set: {} }) })); // the PC's first answer, then nothing is new
const own = Date.now, PC = own() + 3_600_000, head = (more) => ({ headers: { get: () => `${PC} 2026-12-24` }, status: 200, ok: true, ...more });
Object.assign(globalThis, {
  document: { querySelector: (q) => (q === "meta[name=kit-phone]" ? { content: `${PC} 2026-12-24` } : null), addEventListener: (_, f) => { turned.push(f); }, getElementById: () => over, createElement: () => off, documentElement: { append: (d) => { over = d; } } },
  location: { replace: (to) => { gone = to; } },
  fetch: async (url, o) => { if (url === "/wait") return waits(+o.body, o.signal); const q = o.body && JSON.parse(o.body); sent.push([url, q, o.headers["x-once"]]); return reply(url, q); },
});
const host = await import(`data:text/javascript;base64,${Buffer.from(readFileSync(join(import.meta.dirname, "host.js"))).toString("base64")}`);
const fine = (url, q) => head({ json: async () => (url === "/ask" ? q.map((x) => (x.path === "none" ? { error: "os error 2" } : { ok: x.path ?? x.what })) : url === "/once" ? "v1" : { ok: null }) });

test("a folder keeps its name with a slash behind it", () => {
  assert.deepEqual(["C:/Repos/Town/", "C:\\Repos\\Town\\", "Town.rbxl", ""].map(host.basename), ["Town", "Town", "Town.rbxl", ""]);
});
test("the PC's day and clock count", () => {
  assert.equal(host.pcDay(), "2026-12-24"); assert.ok(Math.abs(Date.now() - PC) < 5000);
});
test("reads of one moment travel together, each with its own answer; a slow one goes alone", async () => {
  reply = fine; sent.length = 0;
  const all = await Promise.allSettled([host.stat("a"), host.stat("none"), host.readdir("b"), host.ask("chat", { chat: "x" })]);
  assert.deepEqual(all.map((a) => a.value ?? a.reason.message), ["a", "os error 2", "b", "chat"]);
  assert.deepEqual(sent.map(([, q]) => q.length).sort(), [1, 3]);
  sent.length = 0; await Promise.all(Array.from({ length: 70 }, (_, i) => host.stat(`jobs/${1e6 + i}/answer.json`)));
  assert.equal(sent.length, 3); for (const [, q] of sent) assert.ok(JSON.stringify(q).length < 4096);
});
test("a yes is one request with a fresh value, and is never sent again by itself", async () => {
  reply = fine; sent.length = 0;
  await host.answerFar(7, true, { what: "publish", place: 5, file: "abc" });
  assert.deepEqual(sent.map(([url, , once]) => [url, once]), [["/once", undefined], ["/do", "v1"]]);
  assert.deepEqual(sent[1][1], { what: "answer", job: 7, yes: true, asks: "publish", place: 5, file: "abc" });
  await host.rm("pause"); assert.deepEqual(sent.at(-1)[1], { what: "pause", on: false });
  await host.writeFile("player/pause", ""); assert.deepEqual(sent.at(-1)[1], { what: "pause", on: true, in: "player" });
  await host.ask("stop", { job: 7, in: "player" }); assert.deepEqual(sent.at(-1)[1], { what: "stop", job: 7, in: "player" });
  sent.length = 0; reply = (url, q) => { if (url === "/do") throw new TypeError("net"); return fine(url, q); };
  await assert.rejects(host.answerFar(7, true, { what: "publish", place: 5, file: "abc" }), /No answer from the PC/);
  assert.equal(sent.length, 2);
});
test("without the PC a read waits, a calm notice comes after 3 s, and both end by themselves", async () => {
  let n = 0; reply = () => { n++; throw new TypeError("net"); }; const first = waits; waits = async () => { throw new TypeError("net"); }; host.rm("pause").catch(() => {}); // the question begins anew
  const read = host.stat("a"); await new Promise((ok) => setTimeout(ok, 1500)); assert.equal(over, null);
  await new Promise((ok) => setTimeout(ok, 2700)); assert.equal(over, off); assert.ok(n < 7);
  reply = fine; waits = first; assert.equal(await read, "a"); assert.equal(over, null);
});
test("a thrown-out phone goes to the code page", async () => {
  reply = () => head({ status: 401, ok: false }); host.stat("a"); await new Promise((ok) => setTimeout(ok, 50)); assert.equal(gone, "/");
});
/** The page's file once more, with a PC that answers `/wait` as the test says: `asked` holds the open questions, the oldest first. */
async function asking(name) {
  const asked = []; waits = (mark) => new Promise((ok, no) => { asked.push({ mark, no, say: (next, set) => ok(head({ json: async () => ({ mark: next, set }) })) }); });
  const page = await import(`data:text/javascript;base64,${Buffer.from(`${readFileSync(join(import.meta.dirname, "host.js"))}\n// ${name}`).toString("base64")}`);
  return { page, asked, end: () => { waits = () => new Promise(() => {}); } };
}
const soon = (ms = 20) => new Promise((ok) => setTimeout(ok, ms)), line = (...jobs) => ({ "list line": { ok: jobs } });
test("one question after the other: what has come is not asked for, the day's file only as far as it was told", async () => {
  reply = fine; const { page, asked, end } = await asking("one"); sent.length = 0;
  asked[0].say(5, { ...line("7"), "read now.json": { ok: "" }, "stat pause": { error: "os error 2" }, "stat days/x": { ok: { size: 90 } } });
  assert.deepEqual(await page.readdir("line"), ["7"]); assert.equal(await page.readFile("now.json"), ""); await assert.rejects(page.stat("pause"), /os error 2/);
  assert.equal(await page.ask("read", { path: "days/x", from: 90, most: 1000 }), ""); assert.equal(sent.length, 0);
  await page.ask("read", { path: "days/x", from: 80, most: 1000 }); assert.equal(sent.at(-1)[1][0].most, 10);
  assert.deepEqual(asked.map((a) => a.mark), [0, 5]); asked[1].say(6, line()); await soon(); assert.deepEqual(await page.readdir("line"), []); await assert.rejects(page.stat("pause"), /os error 2/); assert.equal(asked[2].mark, 6);
  asked[2].no(new TypeError("net")); await soon(1100); assert.equal(asked[3].mark, 0); end(); // an answer was lost: everything
});
test("an answer that comes after a newer question is thrown away, before the newer answer and after it", async () => {
  reply = fine; const { page, asked, end } = await asking("two"); asked[0].say(1, line("old")); await soon();
  await page.rm("pause"); assert.deepEqual(asked.map((a) => a.mark), [0, 1, 0]);
  let got = null; page.readdir("line").then((v) => { got = v; }); asked[1].say(2, line("late")); await soon(); assert.equal(got, null); assert.equal(asked.length, 3);
  asked[2].say(3, line("new")); await soon(); assert.deepEqual(got, ["new"]); await page.rm("pause"); asked[4].say(4, line("newer")); await soon(); asked[3].say(9, line("late")); await soon();
  assert.deepEqual(await page.readdir("line"), ["newer"]); assert.equal(asked.at(-1).mark, 4); end();
});
test("hidden and shown again it asks at once, and nothing old is shown meanwhile", async () => {
  reply = fine; turned.length = 0; const { page, asked, end } = await asking("turned"); asked[0].say(1, line("old")); await soon(); const turn = (hidden) => { document.hidden = hidden; for (const f of turned) f(); };
  turn(true); await soon(); assert.equal(asked.length, 2); turn(false); assert.deepEqual(asked.map((a) => a.mark), [0, 1, 0]);
  let got = null; page.readdir("line").then((v) => { got = v; }); await soon(); assert.equal(got, null); asked[2].say(2, line("new")); await soon(); assert.deepEqual(got, ["new"]); end();
});
test("a clock set back does not keep the notice away", async () => {
  let back = 0; const real = Date.now; Date.now = () => real() - back; // before the page takes its clock
  reply = fine; const { asked, end } = await asking("three"); Date.now = real; asked[0].say(1, {}); await soon(); over = null;
  waits = async () => { throw new TypeError("net"); }; back = 60_000; asked[1].no(new TypeError("net")); await soon(2500); assert.equal(over, null); await soon(1700); assert.equal(over, off); over = null; end();
});
test("only the question says that the PC is silent: 8 s without its answer, whatever else was answered or has died", async () => {
  reply = fine; const { page, asked, end } = await asking("four"); asked[0].say(1, {}); await soon(); over = null;
  let die; reply = () => new Promise((_, no) => { die = no; }); page.stat("a"); await soon(3100); reply = fine; await page.stat("b"); die(new DOMException("late", "TimeoutError")); await soon(); assert.equal(over, null);
  asked[1].no(new DOMException("late", "TimeoutError")); await soon(); assert.equal(over, off); over = null; end();
});
