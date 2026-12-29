// host.js as it runs on the iPhone, without a browser: what goes over the air, and what a lost net does.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const sent = [], off = { id: "off", setAttribute() {}, remove() { over = null; } };
let over = null, gone = "", reply;
const own = Date.now, PC = own() + 3_600_000, head = (more) => ({ headers: { get: () => `${PC} 2026-12-24` }, status: 200, ok: true, ...more });
Object.assign(globalThis, {
  document: { querySelector: (q) => (q === "meta[name=kit-phone]" ? { content: `${PC} 2026-12-24` } : null), addEventListener() {}, getElementById: () => over, createElement: () => off, documentElement: { append: (d) => { over = d; } } },
  location: { replace: (to) => { gone = to; } },
  fetch: async (url, o) => { const q = o.body && JSON.parse(o.body); sent.push([url, q, o.headers["x-once"]]); return reply(url, q); },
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
  let n = 0; reply = () => { n++; throw new TypeError("net"); };
  const read = host.stat("a"); await new Promise((ok) => setTimeout(ok, 1500)); assert.equal(over, null);
  await new Promise((ok) => setTimeout(ok, 2700)); assert.equal(over, off); assert.ok(n < 7);
  reply = fine; assert.equal(await read, "a"); assert.equal(over, null);
});
test("a thrown-out phone goes to the code page", async () => {
  reply = () => head({ status: 401, ok: false }); host.stat("a"); await new Promise((ok) => setTimeout(ok, 50)); assert.equal(gone, "/");
});
