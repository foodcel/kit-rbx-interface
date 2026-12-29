// The page without its window, to work on it: node look.mjs [kit's folder] [port], then http://127.0.0.1:4180
// It plays the part of src/main.rs, with the same words. Without a folder: the example of board/example.mjs. It never writes into another.
// The folder of the Roblox Player's tool: KIT_PLAYER_HOME, else none.
import { existsSync } from "node:fs";
import { link, open, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { cpus, freemem, totalmem } from "node:os";
import { join } from "node:path";
import { build } from "./build.mjs";

const HOME = process.argv[2] ?? "C:/tmp/kit-new/board-home", PLAYER = process.env.KIT_PLAYER_HOME ?? join(HOME, "player"), at = (q) => { const p = q.replace(/^player\//, ""); if (/(^|[\\/])(\.\.|token[. ]*)([\\/]|$)|:|^[\\/]/i.test(p)) throw new Error(`not in kit's folder: ${p}`); return join(p === q ? HOME : PLAYER, p); }, example = existsSync(at("example.json"));
const mine = (go) => { if (!example) throw new Error("only looking: this folder is not the example"); return go().then(() => null); };
const DO = {
  list: async ({ path }) => readdir(at(path)),
  stat: async ({ path }) => { const s = await stat(at(path)); return { size: s.size }; },
  read: async ({ path, from, most }) => { const f = await open(at(path)); try { const { buffer, bytesRead } = await f.read(Buffer.alloc(Math.min(most, (await f.stat()).size - from)), 0, null, from); return buffer.toString("base64", 0, bytesRead); } finally { await f.close(); } },
  write: ({ path, text }) => mine(() => writeFile(at(path), text, { flag: path === "pause" ? "w" : "wx" })),
  link: ({ path, to }) => mine(() => link(at(path), at(to))),
  rm: ({ path }) => mine(() => rm(at(path), { force: true })),
  picture: async ({ path }) => (await readFile(/^([a-z]:|[\\/])/i.test(path.replace(/^player\//, "")) ? path.replace(/^player\//, "") : at(path))).toString("base64"),
  pc: async () => { const t = cpus().reduce(([b, a], { times }) => { const all = Object.values(times).reduce((x, y) => x + y, 0); return [b + all - times.idle, a + all]; }, [0, 0]); return { total: totalmem() / 2 ** 30, free: freemem() / 2 ** 30, busy: t[0], all: t[1], cores: cpus().length }; },
  chat: async ({ chat: id }) => { const c = example && JSON.parse(await readFile(at("example.json"), "utf8")).chats[id]; if (!c) throw new Error("no such chat"); const s = (n, status, text) => Array.from({ length: n }, (_, i) => ({ status, text: text ?? `Step ${i + 1}` })); return { title: c.title, project: c.project, todos: [...s(c.done, "completed"), ...s(1, "in_progress", c.now), ...s(Math.max(0, c.all - c.done - 1), "pending")] }; },
  projects: async () => Object.fromEntries(Object.values(JSON.parse(await readFile(at("example.json"), "utf8")).chats).map((c) => [c.project, c.project])),
  stop: async () => { throw new Error("nothing is stopped from here"); },
};
createServer(async (req, res) => {
  if (req.method !== "POST") return res.setHeader("content-type", "text/html; charset=utf-8").end(build());
  if (req.headers.origin !== `http://${req.headers.host}`) return res.writeHead(403).end(); // another page in his browser
  let body = "";
  for await (const part of req) body += part;
  const { what, ...more } = JSON.parse(body);
  res.end(JSON.stringify(await Promise.resolve().then(() => DO[what](more)).then((ok) => ({ ok: ok ?? null }), (e) => ({ error: e.message }))));
}).listen(Number(process.argv[3] ?? 4180), "127.0.0.1", () => console.log(`process ${process.pid}`));
