// What the board knows, read from the files kit writes (docs/DESIGN.md, "What the board reads and writes"), and the
// owner's yes or no. No Cloudroom in here: server.ts adds the PC's own numbers, the chats' names and their to-do lists.
// The app's window runs this same file (build.mjs), so all it uses of node are these calls and nothing else, no Buffer.
import { link, open, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";

/** One line of `days/2026-12-23.jsonl`. `version` is not in kit's first draft: shown when it is there. */
interface Line {
  job: number; chat: string; cwd: string; title: string; place: string; verdict: "OK" | "FAIL" | "BROKEN" | "STOPPED"; why: string;
  sent: number; began: number; ended: number; tries: number; saved?: string; picture?: string; gb?: number; published?: number; version?: number; /** Saved at that place, not live. */ draft?: boolean;
}
export interface JobRef { job: number; title: string; chat: string; place: string; at: number; why: string; times?: number; to?: number }
interface Group { why: string; n: number; first: number; last: JobRef; same: string }
/** One job of the day, however often it ran: its last run, how many runs, how many of them failed. `folder`: the project's. */
export interface Runs extends JobRef { key: string; ok: boolean; n: number; failed: number; /** When it failed last (0: never). */ failed_at: number; ms: number; folder: string; picture: string; /** Which run the picture is of: when that ended. */ picture_at: number }
export interface ChatDay { id: string; done: number; failed: number; /** How long its jobs had a Studio. */ ms: number; last: number; stuck: { n: number; since: number; why: string; /** The job: `Running.key`. */ key: string } | null }
export interface Asks { what: string; place: number; say: string; file: string }
export type Ask = Asks & { job: number; title: string; chat: string; folder: string; since: number };
export interface Running { /** The same job of an earlier run has the same one in `Day.runs`. */ key: string; job: number; title: string; chat: string; place: string; folder: string; part: string; since: number; gb: number; cpu: number; held: boolean }
export interface Waiting { job: number; title: string; chat: string; place: string; folder: string; why: string; since: number }
export interface Live {
  paused: boolean;
  /** Jobs wait and nobody has written `now.json` for 10 s: since when (0: never). What it says of Studios is not shown then. */
  stale: number | null;
  running: Running[]; waiting: Waiting[]; asks: Ask[]; trouble: { what: string; say: string; since: number }[];
  /** What the Studios take now: GB and processor cores; `null` when nobody knows. */
  studios: { n: number; gb: number; cpu: number } | null;
}

const MIN = 60_000, STALE = 10_000;
const parse = <T>(text: string): T | null => { try { return JSON.parse(text) as T; } catch { return null; } };
const readJson = async <T>(file: string): Promise<T | null> => parse<T>(await readFile(file, "utf8").catch(() => ""));
const is = (file: string) => stat(file).then(() => true, () => false);
/** The project a job came from: the last name of its folder. */
const sameJob = (chat: string, place: string | null | undefined, title: string) => `${chat}\n${place ?? ""}\n${title}`;
export const folderOf = (cwd?: string | null) => basename((cwd ?? "").replaceAll("\\", "/")) || "Other";
const pad = (n: number) => String(n).padStart(2, "0");
export const dayFile = (home: string, t: number) => { const d = new Date(t); return join(home, "days", `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}.jsonl`); };
/** The same mistake again: numbers (a line, a count of coins) do not make it another one. */
const sameWhy = (why: string) => why.split("\n")[0]!.replace(/\d+/g, "#").slice(0, 160);

/** One day's file, read once and from then on only its new end. */
export class Day {
  readonly file: string;
  hours: number[] = Array(24).fill(0);
  fails: number[] = Array(24).fill(0);
  /** By `Running.key`. */
  runs = new Map<string, Runs>();
  done = 0; jobs = 0; again = 0; unread = 0; waited = 0;
  chats = new Map<string, ChatDay & { fails: Map<string, Group> }>();
  errors = new Map<string, Group>();
  published: JobRef[] = [];
  drafts: JobRef[] = [];
  saved = new Map<string, JobRef>();
  lost: JobRef[] = [];
  cwds = new Set<string>();
  private okAt = new Map<string, number>();
  private at = 0;
  private long = false;
  private words = new TextDecoder();
  private busy: Promise<void> | null = null;
  constructor(file: string) { this.file = file; }

  /** Reads what was written since the last time. A line that is still being written stays for the next time. */
  read(): Promise<void> { return (this.busy ??= this.more().finally(() => { this.busy = null; })); }
  private async more() {
    // Not there: no job has ended today. Any other fault is one, or a day with failures would look like a day without.
    const f = await open(this.file).catch((e: Error) => { if (/ENOENT|os error [23]\b/.test(e.message)) return null; throw e; });
    if (!f) return;
    try {
      // Shorter than what was read: the PC went off before its last lines were on the disk. It is counted anew.
      if ((await f.stat()).size < this.at) { const { busy, ...anew } = new Day(this.file); Object.assign(this, anew); }
      for (;;) {
        const buf = new Uint8Array(1 << 20);
        const { bytesRead } = await f.read(buf, 0, buf.length, this.at);
        const end = buf.subarray(0, bytesRead).lastIndexOf(10) + 1;
        if (!end) {
          if (bytesRead < buf.length) return;
          // Longer than the buffer, so none of kit's lines: counted once, and skipped to its end.
          if (!this.long) this.unread++;
          this.long = true;
          this.at += bytesRead;
          continue;
        }
        this.at += end;
        const from = this.long ? buf.indexOf(10) + 1 : 0;
        this.long = false;
        for (const text of this.words.decode(buf.subarray(from, end)).split("\n")) if (text.trim()) try { this.add(parse<Line>(text)); } catch { this.unread++; }
      }
    } finally { await f.close(); }
  }

  private add(l: Line | null) {
    if (!l || !l.job || !l.ended || !l.verdict) { this.unread++; return; }
    const ref: JobRef = { job: l.job, title: l.title || `Job ${l.job}`, chat: l.chat, place: basename(l.place ?? "").replace(/\.rbxlx?$/, ""), at: l.ended, why: l.why ?? "" };
    const same = sameJob(l.chat, l.place, ref.title);
    this.jobs++;
    if (l.tries > 1) this.again++;
    if (l.cwd) this.cwds.add(l.cwd);
    let chat = this.chats.get(l.chat);
    if (!chat) this.chats.set(l.chat, chat = { id: l.chat, done: 0, failed: 0, ms: 0, last: 0, stuck: null, fails: new Map() });
    chat.last = Math.max(chat.last, l.ended);
    if (l.verdict === "BROKEN") this.lost.push(ref);
    if (l.verdict !== "OK" && l.verdict !== "FAIL") return;
    this.done++; chat.done++;
    const folder = folderOf(l.cwd), ok = l.verdict === "OK", ms = l.ended - (l.began || l.ended), run = this.runs.get(same);
    chat.ms += ms;
    this.runs.set(same, { ...ref, key: same, ok, ms, folder, n: (run?.n ?? 0) + 1, failed: (run?.failed ?? 0) + Number(!ok), failed_at: ok ? (run?.failed_at ?? 0) : l.ended, ...(l.picture ? { picture: l.picture, picture_at: l.ended } : { picture: run?.picture ?? "", picture_at: run?.picture_at ?? 0 }) });
    if (!ok) this.fails[new Date(l.ended).getHours()]!++;
    this.waited += l.ended - l.sent;
    this.hours[new Date(l.ended).getHours()]!++;
    if (l.verdict === "OK") this.okAt.set(same, l.ended);
    else {
      chat.failed++;
      for (const map of [this.errors, chat.fails]) {
        const g = map.get(sameWhy(ref.why));
        map.set(sameWhy(ref.why), { why: ref.why.split("\n")[0]!, n: (g?.n ?? 0) + 1, first: g?.first ?? l.ended, last: ref, same });
      }
    }
    if (l.published) (l.draft ? this.drafts : this.published).push({ ...ref, to: l.published, why: l.version ? `version ${l.version}` : "" });
    if (l.saved) this.saved.set(l.saved, { ...ref, times: (this.saved.get(l.saved)?.times ?? 0) + 1 });
  }

  /** The job that failed last has passed since: same chat, same place, same title. */
  private fixed = (g: Group) => (this.okAt.get(g.same) ?? 0) > g.last.at;
  /** The day's lists, cut for the page, and `count`: how many there are of each before the cut. Errors by kind, what has not passed since first. */
  today() {
    const cut = (list: JobRef[]) => [...list].sort((a, b) => b.at - a.at).slice(0, 50), errors = [...this.errors.values()], saved = [...this.saved.values()];
    return {
      count: { failed: errors.reduce((n, g) => n + g.n, 0), errors: errors.length, published: this.published.length, drafts: this.drafts.length, saved: saved.length, lost: this.lost.length },
      errors: errors.map((g) => ({ ...g, fixed: this.fixed(g) })).sort((a, b) => Number(a.fixed) - Number(b.fixed) || b.n - a.n).slice(0, 20),
      published: cut(this.published), drafts: cut(this.drafts), saved: cut(saved), lost: cut(this.lost),
    };
  }
  /** Every chat of the day: the stuck ones first, then the latest. Stuck: the same error three times over 20 minutes, the last within the hour, and that job has not passed since. */
  chatList(now: number): ChatDay[] {
    return [...this.chats.values()].sort((a, b) => b.last - a.last).map(({ fails, ...c }) => {
      const g = [...fails.values()].filter((f) => f.n >= 3 && f.last.at - f.first >= 20 * MIN && now - f.last.at < 60 * MIN && !this.fixed(f)).sort((a, b) => b.n - a.n)[0];
      return { ...c, stuck: g ? { n: g.n, since: g.first, why: g.why, key: g.same } : null };
    }).sort((a, b) => Number(!!b.stuck) - Number(!!a.stuck));
  }
}

const jobDir = (home: string, job: number) => join(home, "jobs", String(job));
type Call = { title?: string; chat: string; cwd?: string; what?: string; place?: string; sent: number; nth_job?: number };
const calls = new Map<string, Call>();
/** `call.json` never changes, so each is read once. */
async function callOf(home: string, job: number) {
  const dir = jobDir(home, job), c = calls.get(dir) ?? (await readJson<Call>(join(dir, "call.json")));
  if (c) calls.set(dir, c);
  if (calls.size > 2000) calls.clear();
  return { key: sameJob(c?.chat ?? "", c?.place, c?.title || `Job ${job}`), job, title: c?.title || `Job ${job}`, chat: c?.chat ?? "", place: basename(c?.place ?? c?.what ?? "").replace(/\.rbxlx?$/, ""), folder: folderOf(c?.cwd), sent: c?.sent ?? 0 };
}

const answer = async (home: string, job: number) => (await is(join(jobDir(home, job), "yes"))) || is(join(jobDir(home, job), "no"));
interface Now { at: number; studios: { state: string; job?: number; part?: string; since: number; gb: number; cpu: number }[]; waiting: { job: number; why: string }[]; trouble: Live["trouble"] }

/** What goes on this second. `line/` holds every job without an answer, so a job the hub forgot shows too. */
export async function live(home: string, now = Date.now()): Promise<Live> {
  const [said, line] = await Promise.all([readJson<Now>(join(home, "now.json")), readdir(join(home, "line")).catch(() => [])]);
  const paused = await is(join(home, "pause"));
  const open = await Promise.all(line.map(Number).filter((n) => n > 0).sort((a, b) => a - b).map(async (job) => {
    const [call, asks] = await Promise.all([callOf(home, job), readJson<Asks>(join(jobDir(home, job), "asks"))]);
    const answered = asks && (await answer(home, job));
    return { ...call, asks: answered ? null : asks };
  }));
  const jobs = open.filter((j) => !j.asks);
  const old = Math.abs(now - (said?.at ?? 0)) > STALE;
  const plays = old ? [] : (said?.studios ?? []);
  const running = await Promise.all(plays.filter((s) => s.job && s.state !== "closes").map(async (s): Promise<Running> => {
    const { sent, ...call } = await callOf(home, s.job!);
    return { ...call, part: s.part || (s.state === "starts" ? "Studio starts" : s.state === "plays" ? "plays" : "the place opens"), since: s.since || sent, gb: s.gb, cpu: s.cpu, held: s.state === "held" };
  }));
  const why = new Map((old ? [] : (said?.waiting ?? [])).map((w) => [w.job, w.why]));
  const busy = new Set(plays.map((s) => s.job));
  const waiting = jobs.filter((j) => !busy.has(j.job) && (old || why.has(j.job) || now - j.sent > STALE))
    .map(({ job, title, chat, place, folder, sent }): Waiting => ({ job, title, chat, place, folder, since: sent, why: why.get(job) ?? (paused ? "paused" : "kit has not taken it yet") }));
  // A call starts the hub itself: only a job that has waited 10 s says that nobody came.
  const stale = old && !paused && waiting.some((w) => now - w.since > STALE);
  return {
    paused, running, waiting, stale: stale ? (said?.at ?? 0) : null,
    asks: open.flatMap(({ sent, asks, ...j }) => (asks ? [{ ...j, ...asks, place: asks.place, since: sent }] : [])),
    trouble: old ? [] : (said?.trouble ?? []),
    studios: stale ? null : { n: plays.length, gb: plays.reduce((n, s) => n + (s.gb || 0), 0), cpu: plays.reduce((n, s) => n + (s.cpu || 0), 0) },
  };
}

/** The owner's yes or no, once, for exactly what he was shown: the hub gets its own copy of the fingerprint. */
export async function respond(home: string, job: number, as: "yes" | "no", shown: Omit<Asks, "say">) {
  const dir = jobDir(home, job), asks = await readJson<Asks>(join(dir, "asks"));
  if (await answer(home, job)) throw new Error("this was answered already");
  if (!asks || (await is(join(dir, "answer.json")))) throw new Error("the job no longer asks");
  if (!asks.file || asks.file !== shown.file || asks.place !== shown.place || asks.what !== shown.what) throw new Error("the job asks for something else now, look again");
  // Whole in one move, and never over an answer that is there. One file for both answers: a yes and a no at once, from the board and the app, cannot both begin.
  // shortcut: a PC that dies between these lines leaves the file, and that one question can only be stopped; take over an old one if it ever happens.
  const part = join(dir, "answer.part");
  await writeFile(part, asks.file, { flag: "wx" }).catch(async (e: NodeJS.ErrnoException) => { if (e.code === "ENOSPC") await rm(part, { force: true }); throw new Error("another answer is on its way, look again"); });
  try {
    if (await answer(home, job)) throw new Error("this was answered already");
    await link(part, join(dir, as));
  } finally { await rm(part, { force: true }); }
}
export const pause = (home: string, on: boolean) => (on ? writeFile(join(home, "pause"), "") : rm(join(home, "pause"), { force: true }));

export interface JobView {
  gone: boolean; text: string; /** Which job of that text it is, from 0. */ nth: number; /** Names of files in its folder. */ pictures: string[]; tries: number;
  answer: { verdict: string; why: string; ms: number; errors: string[]; parts: { n: number; what: string; ms: number; value: string | null; error: string | null }[] } | null;
}
/** One job's folder: its answer, its pictures and its text. */
export async function jobView(home: string, job: number): Promise<JobView> {
  const dir = jobDir(home, job), names = await readdir(dir).catch(() => null);
  const text = await readFile(join(dir, "job.luau"), "utf8").catch(() => "");
  const pictures = (names ?? []).filter((n) => /\.(png|jpe?g)$/i.test(n)).slice(0, 4), call = await readJson<Call>(join(dir, "call.json"));
  return { gone: !names, text: text.slice(0, 20_000), nth: call?.nth_job ?? 0, pictures, answer: await readJson(join(dir, "answer.json")), tries: (await readFile(join(dir, "tries"), "utf8").catch(() => "")).length };
}
