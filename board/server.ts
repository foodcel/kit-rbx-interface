// The board of kit in Cloudroom: reads kit's home folder (core.ts), measures this PC every 10 s, and knows the chats'
// names and to-do lists. It writes only the owner's yes or no and the pause. The page is page.tsx.
import { execFile } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { readdir, readFile, stat } from "node:fs/promises";
import { cpus, freemem, totalmem } from "node:os";
import { basename, join } from "node:path";
import { promisify } from "node:util";
import { defineRpcContract, type BbPluginApi } from "@get-bb/plugin-sdk";
import { z } from "zod";
import { Day, dayFile, jobView, live, pause, respond, type ChatDay, type JobRef, type JobView, type Live } from "./core.ts";

const run = promisify(execFile);
const DAY = 86_400_000, WINDOW = 6 * 3_600_000, STEPS = 180;
/** When, memory in use (GB), processor (%), and the Studios' share of both (`null`: nobody knew). */
type Load = [t: number, mem: number, cpu: number, gb: number | null, own: number | null];
export interface Head extends ChatDay { title: string; now: string; step: number; steps: number }
type Past = { jobs: number; done: number; waited: number; lost: JobRef[] };
export interface Board {
  now: number; missing: boolean; example: boolean; live: Live;
  /** `points`: the last 6 hours in 180 steps, `null` where nothing was measured. */
  load: { total: number; points: (Load | null)[]; from: number; last: Load | null };
  lost: JobRef[]; names: Record<string, string>; heads: Head[];
  today: { hours: number[]; done: number; each: number; before: number; again: number; unread: number; per: number; commits: [string, number][] } & ReturnType<Day["today"]>;
}
const out = <T>() => z.custom<T>();
const job = z.number().int().positive();
export const rpcContract = defineRpcContract({
  board: { input: z.null(), output: out<Board>() },
  job: { input: z.object({ job }), output: out<JobView>() },
  respond: { input: z.object({ job, as: z.enum(["yes", "no"]), what: z.string(), place: z.number(), file: z.string() }), output: z.null() },
  pause: { input: z.object({ on: z.boolean() }), output: z.null() },
  close: { input: z.object({ job, at: z.number() }), output: z.null() },
});

/** Everything that hangs on one home folder: another one in the settings starts afresh. */
class Home {
  day: Day; past = new Map<string, Past>(); chats = new Map<string, { title: string; now: string; step: number; steps: number; read: number }>();
  commits: [string, number][] = []; counted = 0; pastRead = false;
  /** An example says so itself, and brings its chats and its hours of memory along (example.mjs). */
  example: { pc: Load[]; chats: Record<string, { title: string; now: string; done: number; all: number }> } | null = null;
  readonly dir: string;
  constructor(dir: string) {
    this.dir = dir;
    this.day = new Day(dayFile(dir, Date.now()));
    if (existsSync(join(dir, "example.json"))) this.example = JSON.parse(readFileSync(join(dir, "example.json"), "utf8"));
  }
}

export default function plugin(bb: BbPluginApi) {
  const settings = bb.settings.define({ home: { type: "string", label: "kit's folder", description: "Leave blank for the usual one, kit-jobs in your local app data.", default: "" } });
  const db = bb.storage.database();
  bb.storage.migrate(db, ["CREATE TABLE load (t INTEGER PRIMARY KEY, mem REAL, cpu REAL, gb REAL, own REAL)"]);
  let loads: Load[] = db.prepare("SELECT t, mem, cpu, gb, own FROM load WHERE t > ? ORDER BY t").all(Date.now() - DAY).map((r: unknown) => Object.values(r as object) as Load);
  let home: Home | null = null, opened = 0;

  async function here(): Promise<Home> {
    const dir = (await settings.get()).home.trim() || join(process.env.LOCALAPPDATA ?? "", "kit-jobs");
    if (home?.dir !== dir) home = new Home(dir);
    if (home.day.file !== dayFile(dir, Date.now())) home.day = new Day(dayFile(dir, Date.now()));
    await home.day.read();
    return home;
  }

  // ---- This PC
  const ticks = () => cpus().reduce<[number, number]>((n, c) => { const all = Object.values(c.times).reduce((a, b) => a + b, 0); return [n[0] + all - c.times.idle, n[1] + all]; }, [0, 0]);
  let before = ticks();
  async function measure() {
    const h = await here(), t = Date.now(), after = ticks(), { studios } = await live(h.dir, t);
    const all = after[1] - before[1], cpu = all ? ((after[0] - before[0]) / all) * 100 : 0;
    before = after;
    const mem = (totalmem() - freemem()) / 2 ** 30;
    const l: Load = [t, mem, cpu, studios && Math.min(mem, studios.gb), studios && Math.min(cpu, (studios.cpu / cpus().length) * 100)];
    // The example's Studios are made up: they never get into this PC's own history.
    if (h.example) { h.example.pc.push(l); return; }
    loads.push(l);
    db.prepare("INSERT OR REPLACE INTO load VALUES (?, ?, ?, ?, ?)").run(...l);
    if (loads[0]![0] < t - DAY - 600_000) { loads = loads.filter((x) => x[0] > t - DAY); db.prepare("DELETE FROM load WHERE t < ?").run(t - DAY); }
  }
  function load(h: Home, now: number): Board["load"] {
    const from = now - WINDOW, all = h.example?.pc ?? loads, bins: Load[][] = Array.from({ length: STEPS }, () => []);
    for (const l of all) if (l[0] > from && l[0] <= now) bins[Math.min(STEPS - 1, Math.floor(((l[0] - from) / WINDOW) * STEPS))]!.push(l);
    const mean = (b: Load[], i: number) => (b.some((l) => l[i] === null) ? null : Math.round((b.reduce((n, l) => n + l[i]!, 0) / b.length) * 100) / 100);
    return { total: totalmem() / 2 ** 30, from, last: all.at(-1) ?? null, points: bins.map((b) => (b.length ? [b[0]![0], mean(b, 1)!, mean(b, 2)!, mean(b, 3), mean(b, 4)] : null)) };
  }

  // ---- What changes slowly: read behind the page while somebody looks at it, one thing after the other
  async function pastDays(h: Home) {
    for (const name of (await readdir(join(h.dir, "days")).catch(() => [])).filter((n) => n.endsWith(".jsonl"))) {
      const file = join(h.dir, "days", name);
      if (h.past.has(name) || file === h.day.file) continue;
      const size = (await stat(file)).size, key = `past:${file}:${size}`;
      let p = await bb.storage.kv.get<Past>(key);
      if (!p) { const d = new Day(file); await d.read(); await bb.storage.kv.set(key, p = { jobs: d.jobs, done: d.done, waited: d.waited, lost: d.lost.slice(-200) }); }
      h.past.set(name, p);
    }
    h.pastRead = true;
  }
  const state = z.object({ todos: z.object({ items: z.array(z.object({ text: z.string(), status: z.string() })) }).nullable() });
  async function names(h: Home, l: Live) {
    const ids = [...l.running, ...l.waiting, ...l.asks].map((j) => j.chat).concat(h.day.chatList(Date.now()).map((c) => c.id));
    for (const id of [...new Set(ids)].filter((x) => x.startsWith("thr_")).slice(0, 40)) {
      const c = h.example?.chats[id];
      if (c) { h.chats.set(id, { title: c.title, now: c.now, step: c.done, steps: c.all, read: Infinity }); continue; }
      if (Date.now() - (h.chats.get(id)?.read ?? 0) < 60_000) continue;
      const t = (await bb.sdk.threads.get({ threadId: id }).catch(() => null)) as { title?: string | null } | null;
      // The composer plugin keeps the lists; without it a chat shows only its jobs.
      const todos = (await bb.sdk.plugins.callRpc({ pluginId: "composer", method: "thread_state", input: { threadId: id }, outputSchema: state }).catch(() => null))?.todos?.items ?? [];
      h.chats.set(id, { title: t?.title?.trim() || "A chat", now: todos.find((x) => x.status === "in_progress")?.text ?? "", step: todos.filter((x) => x.status === "completed").length, steps: todos.length, read: Date.now() });
    }
  }
  /** Commits of today on the branches of the projects these jobs came from; worktrees of one project count once. */
  async function commits(h: Home) {
    if (Date.now() - h.counted < 300_000) return;
    h.counted = Date.now();
    const git = async (cwd: string, ...a: string[]) => (await run("git", ["-C", cwd, ...a], { windowsHide: true, timeout: 10_000 })).stdout.trim();
    const found = new Map<string, number>(), since = new Date(new Date().setHours(0, 0, 0, 0)).toISOString();
    for (const cwd of [...h.day.cwds].slice(-30)) {
      const repo = await git(cwd, "rev-parse", "--path-format=absolute", "--git-common-dir").catch(() => "");
      if (repo && !found.has(repo)) found.set(repo, Number(await git(cwd, "rev-list", "--count", "--no-merges", "--branches", `--since=${since}`).catch(() => 0)));
    }
    h.commits = [...found].filter(([, n]) => n).map(([repo, n]) => [repo.replace(/\/\.git\/?$/, "").split("/").pop()!, n]);
  }
  let slow: Promise<unknown> | null = null;
  const behind = (h: Home, l: Live) => { slow ??= pastDays(h).then(() => names(h, l)).then(() => commits(h)).catch((e) => bb.log.warn(String(e))).finally(() => { slow = null; }); };

  async function board(): Promise<Board> {
    const h = await here(), now = Date.now(), d = h.day, l = await live(h.dir, now);
    if (!opened) await Promise.race([names(h, l), new Promise((r) => setTimeout(r, 300))]);
    opened = now;
    behind(h, l);
    const past = [...h.past.values()], last = h.past.get(basename(dayFile(h.dir, now - DAY)));
    const closed = new Set((await bb.storage.kv.get<string[]>("closed")) ?? []);
    const allLost = d.lost.length + past.reduce((n, p) => n + p.lost.length, 0);
    return {
      now, missing: !existsSync(h.dir), example: !!h.example, live: l, load: load(h, now),
      lost: [...(last?.lost ?? []), ...d.lost].filter((j) => now - j.at < DAY && !closed.has(`${j.job}:${j.at}`)).reverse(),
      names: Object.fromEntries([...h.chats].map(([id, c]) => [id, c.title])),
      heads: d.chatList(now).map((c) => { const k = h.chats.get(c.id); return { ...c, title: k?.title ?? "A chat", now: k?.now ?? "", step: k?.step ?? 0, steps: k?.steps ?? 0 }; }),
      today: {
        hours: d.hours, done: d.done, each: d.done ? d.waited / d.done : 0, before: last?.done ? last.waited / last.done : 0, again: d.again, unread: d.unread,
        ...d.today(), commits: h.commits, per: allLost && h.pastRead ? Math.round((d.jobs + past.reduce((n, p) => n + p.jobs, 0)) / allLost) : 0,
      },
    };
  }

  /** The page draws pictures out of the answer itself; one over 4 MB is left out. */
  async function view(dir: string, job: number): Promise<JobView> {
    const v = await jobView(dir, job);
    const pictures = await Promise.all(v.pictures.map(async (n) => {
      const b = await readFile(join(dir, "jobs", String(job), n)).catch(() => null);
      return b && b.length <= 4e6 ? `data:image/${/png$/i.test(n) ? "png" : "jpeg"};base64,${b.toString("base64")}` : "";
    }));
    return { ...v, pictures: pictures.filter(Boolean) };
  }

  bb.rpc.register(rpcContract, {
    board,
    job: async ({ job }) => view((await here()).dir, job),
    respond: async ({ job, as, ...shown }) => { await respond((await here()).dir, job, as, shown); return null; },
    pause: async ({ on }) => { await pause((await here()).dir, on); return null; },
    close: async ({ job, at }) => { await bb.storage.kv.set("closed", [...((await bb.storage.kv.get<string[]>("closed")) ?? []), `${job}:${at}`].slice(-200)); return null; },
  });
  const timer = setInterval(() => void measure().catch((e) => bb.log.warn(`measure: ${String(e)}`)), 10_000);
  bb.onDispose(() => clearInterval(timer));
}
