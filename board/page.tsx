// The page: what needs the owner, memory and processor, what runs, where each chat heads, and today. Read every 2 s while
// it is seen. Looks and words follow cloudroom-plugins/DESIGN.md; the pieces come from the kit core (ui/kit-core.tsx, a copy).
import { createContext, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { useBbNavigate, useRpc } from "@get-bb/plugin-sdk/app";
import type { Asks, JobRef, JobView } from "./core";
import type { Board, Head, rpcContract } from "./server";
import { Chevron, clock, cn, DATA_BG, DATA_INK, dur, Empty, ENTER, ERROR_TEXT, FOCUS, Fold, Group, GROW, HeadCard, InlineConfirm, labelled, LoadError, MoreRow, needsTitle, NEEDS_TEXT, num, Pill, plural, ReadHint, Row, ROW_HOVER, Section, SEP, SkeletonGroup, SmallButton, STATE_COLOR, Switch, tipped, TILE, type State } from "./ui/kit-core";

// Old numbers in muted ink. Not opacity: it takes the small words under 4.5:1.
const OLD = "[--timeline-accent:var(--muted-foreground)] [--warning-text:var(--muted-foreground)] [--foreground:var(--muted-foreground)] [--color-foreground:var(--muted-foreground)] [&_i]:!bg-muted-foreground/60";
const Names = createContext<Record<string, string>>({});
type Rpc = ReturnType<typeof useRpc<typeof rpcContract>>;

const Dot = ({ state, hollow }: { state: State; hollow?: boolean }) => <i aria-hidden="true" className="size-1.5 shrink-0 rounded-full" style={hollow ? { boxShadow: `inset 0 0 0 1.5px ${STATE_COLOR.off}` } : { background: STATE_COLOR[state] }} />;
const Num = ({ children, soft }: { children: ReactNode; soft?: boolean }) => <span className={cn("whitespace-nowrap text-xs tabular-nums", soft ? "text-muted-foreground" : "font-medium text-foreground")}>{children}</span>;

function ChatLink({ id, title, strong }: { id: string; title?: string; strong?: boolean }) {
  const nav = useBbNavigate(), names = useContext(Names);
  if (!id.startsWith("thr_")) return <>{id || "a shell"}</>;
  return <button type="button" title="Open the chat" onClick={() => nav.toThread(id)} className={cn("max-w-full cursor-pointer truncate rounded-sm text-left align-bottom hover:underline", strong ? "text-sm font-medium text-foreground" : "text-foreground/80 pointer-coarse:-my-2.5 pointer-coarse:py-2.5", FOCUS)}>{title ?? names[id] ?? "A chat"}</button>;
}

/** The first rows, the rest on demand. `total`: how many there are when `items` itself was cut. */
function Some<T>({ items, n = 6, total = items.length, what, children }: { items: T[]; n?: number; total?: number; what: string; children: (item: T) => ReactNode }) {
  const [all, setAll] = useState(false);
  return <>{(all ? items : items.slice(0, n)).map(children)}{items.length > n && !all ? <MoreRow onClick={() => setAll(true)}>{total > items.length ? `The first ${items.length} of` : "All"} {plural(total, what)}</MoreRow> : null}</>;
}

/** A row that opens something under it. The chat in its second line stays a link of its own. */
function OpenRow({ title, hint, dot, end, label, buttons, children }: { title: ReactNode; hint?: ReactNode; dot: ReactNode; end?: ReactNode; label: string; buttons?: ReactNode; children: () => ReactNode }) {
  const [open, setOpen] = useState(false);
  return (
    <div>
      <div className={ROW_HOVER} onClick={(e) => { if (!(e.target as HTMLElement).closest("button, a")) setOpen(!open); }}>
        <Row title={title} hint={hint} icon={dot} stack={!!buttons}>
          {end}{buttons}
          <button type="button" aria-expanded={open} aria-label={`${open ? "Close" : "Look at"} ${label}`} onClick={() => setOpen(!open)} className={cn("-m-2 cursor-pointer rounded-md p-2 max-sm:p-3", !!buttons && "ml-auto", FOCUS)}><Chevron open={open} /></button>
        </Row>
      </div>
      <Fold open={open}>{() => <div className="border-t border-foreground/[0.07]">{children()}</div>}</Fold>
    </div>
  );
}

const VERDICT: Record<string, [string, State]> = { OK: ["Passed", "done"], FAIL: ["Failed on its own code", "failed"], BROKEN: ["Lost to Studio", "failed"], STOPPED: ["Stopped", "off"] };
/** A job's folder: what came out, its pictures, its text. */
function Job({ job }: { job: number }) {
  const rpc = useRpc<typeof rpcContract>();
  const [v, setV] = useState<JobView | null>(null), [error, setError] = useState(false), [again, setAgain] = useState(0);
  useEffect(() => { setError(false); rpc.call("job", { job }).then(setV, () => setError(true)); }, [job, again]);
  if (error) return <LoadError text="Couldn't read this job." retry={() => setAgain(again + 1)} />;
  if (!v) return <SkeletonGroup rows={1} kind="line" bare label="Reading the job" />;
  if (v.gone) return <p className="px-4 py-3 text-xs text-muted-foreground">Its folder is gone: kit keeps them for three days.</p>;
  const a = v.answer, [word, state] = VERDICT[a?.verdict ?? ""] ?? ["No answer yet", "off" as State];
  const code = "overflow-x-auto whitespace-pre-wrap rounded-lg bg-foreground/[0.045] px-3 py-2 font-mono text-xs leading-5 text-foreground [overflow-wrap:anywhere]";
  return (
    <div className="flex flex-col gap-3 bg-foreground/[0.02] px-4 py-3 text-xs">
      <p className="flex flex-wrap items-center gap-x-2 text-foreground"><Dot state={state} />{word}{a ? <span className="text-muted-foreground">after {dur(a.ms)}{v.tries > 1 ? `, ${v.tries} tries` : ""}</span> : null}</p>
      {a?.why ? <p className={cn("[overflow-wrap:anywhere]", a.verdict === "OK" ? "text-foreground" : ERROR_TEXT)}>{a.why}</p> : null}
      {v.pictures.map((src, i) => <img key={i} src={src} alt={`Picture ${i + 1} of this job`} className="max-h-96 max-w-full self-start rounded-lg" />)}
      {a?.parts.length ? (
        <ol className="flex flex-col gap-1">
          {a.parts.map((p) => <li key={p.n} className="flex gap-3"><span className="min-w-0 flex-1 text-foreground [overflow-wrap:anywhere]">{p.what}{p.error ? <span className={ERROR_TEXT}>: {p.error}</span> : p.value ? <span className="text-muted-foreground">: {p.value.slice(0, 500)}</span> : null}</span><Num soft>{p.ms < 10_000 ? `${(p.ms / 1000).toFixed(1)}s` : dur(p.ms)}</Num></li>)}
        </ol>
      ) : null}
      {v.text ? <div className="flex flex-col gap-1"><h3 className="text-muted-foreground">What the agent sent</h3><pre className={cn(code, "max-h-72 overflow-y-auto")}>{v.text}</pre></div> : null}
      <p className="tabular-nums text-muted-foreground">Job {job}</p>
    </div>
  );
}
const JobRow = ({ j, state, facts, end }: { j: JobRef; state: State; facts?: ReactNode; end?: ReactNode }) => (
  <OpenRow title={j.title} label={j.title} dot={<Dot state={state} />} end={end ?? <Num soft>{clock(j.at)}</Num>} hint={<><ChatLink id={j.chat} />{SEP}{j.place}{facts ? <>{SEP}{facts}</> : null}</>}>{() => <Job job={j.job} />}</OpenRow>
);

/** What he can do about it. The first sentence is the hub's own. */
const HELP: Record<string, string> = {
  login: "Open Roblox Studio and sign in. The jobs go on by themselves.", link: "If it stays, close the Studios you opened yourself and open them again.", studio: "Open Roblox Studio once by hand: it may want an update.",
  uploads: "Look at your newest assets on Roblox and delete what you did not make.", disk: "Free some space on C:.", slow: "Nothing to do: kit tries again by itself.", roblox: "Nothing to do: jobs that need a new Studio wait, and go on by themselves.",
};
const ASKS: Record<string, [title: string, sure: string, yes: string, detail: string]> = {
  publish: ["Publish", "Publish to place", "Yes, publish", "It goes live: the next players who join get it."],
  draft: ["Save on Roblox", "Save, not live, in place", "Yes, save it", "Players do not get it: it is only kept there."],
  cloud: ["Run on Roblox's servers", "Run on the servers of place", "Yes, run it", "It runs with the game's real saved data."],
};
function AskRow({ a, rpc, read }: { a: Board["live"]["asks"][number]; rpc: Rpc; read: () => Promise<void> }) {
  const [sure, setSure] = useState<Asks | null>(null), [fresh, setFresh] = useState(false), [look, setLook] = useState(false), [error, setError] = useState("");
  const [word, to, yes, detail] = ASKS[a.what] ?? [a.what, `${a.what}: place`, "Yes", ""];
  // Another question than the one he pressed yes on: the confirm goes, the row shows the new one.
  useEffect(() => { if (sure && (sure.file !== a.file || sure.place !== a.place || sure.what !== a.what || sure.say !== a.say)) { setSure(null); setFresh(true); } }, [sure, a]);
  const answer = async (as: "yes" | "no", { what, place, file }: Asks) => { await rpc.call("respond", { job: a.job, as, what, place, file }); };
  return (
    <div>
      <Row stack lines="any" icon={<Dot state="needs" />} title={<>{word}: {a.title}</>} hint={<><ChatLink id={a.chat} />{SEP}place {a.place}{SEP}{a.say}</>}>
        <SmallButton onClick={() => setLook(!look)}>{look ? "Close" : "Look"}</SmallButton>
        <SmallButton onClick={() => void answer("no", a).then(read, (e: Error) => setError(e.message))}>No</SmallButton>
        <SmallButton disabled={!!sure} onClick={() => { setSure(a); setFresh(false); }}>{yes}</SmallButton>
      </Row>
      {error ? <p role="alert" className={cn("px-4 pb-3 text-xs", ERROR_TEXT)}>Didn't work: {error}</p> : null}
      {fresh ? <p role="alert" className={cn("px-4 pb-3 text-xs", NEEDS_TEXT)}>The question has changed. This is the new one: nothing was sent.</p> : null}
      {sure ? <InlineConfirm title={`${to} ${sure.place}?`} detail={`${detail} ${sure.say}`} confirm={yes} done="Sent." onConfirm={() => answer("yes", sure)} onClose={() => { setSure(null); void read(); }} /> : null}
      <Fold open={look}>{() => <div className="border-t border-foreground/[0.07]"><Job job={a.job} /></div>}</Fold>
    </div>
  );
}
function Needs({ b, n, rpc, read }: { b: Board; n: number; rpc: Rpc; read: () => Promise<void> }) {
  const { stale, asks, trouble } = b.live;
  return (
    <Section title={needsTitle(n)}>
      <Group>
        {stale !== null ? <Row lines="any" icon={<Dot state="failed" />} title={`kit has stopped with ${plural(b.live.waiting.length, "job")} waiting`} hint={`${stale ? `No sign of it for ${dur(b.now - stale)}.` : "No sign of it yet."} The next job a chat sends starts it again. If this stays, tell the chat that builds kit.`} /> : null}
        {asks.map((a) => <AskRow key={a.job} a={a} rpc={rpc} read={read} />)}
        {trouble.map((t) => <Row key={t.what} lines="any" icon={<Dot state="needs" />} title={t.say} hint={`${HELP[t.what] ?? ""} Since ${clock(t.since)}.`} />)}
        {b.lost.map((j) => <OpenRow key={j.job} label={j.title} dot={<Dot state="failed" />} title={<>Lost to Studio: {j.title}</>} hint={<><ChatLink id={j.chat} />{SEP}{clock(j.at)}{SEP}{j.why}</>}
          buttons={<SmallButton onClick={() => void rpc.call("close", { job: j.job, at: j.at }).then(read)}>Close</SmallButton>}>{() => <Job job={j.job} />}</OpenRow>)}
      </Group>
    </Section>
  );
}

/** One lane: all other programs below, the Studios on top of them. A gap where nothing was measured. */
function Lane({ points, all, own, max }: { points: Board["load"]["points"]; all: 1 | 2; own: 3 | 4; max: number }) {
  const y = (v: number) => (100 - Math.min(100, (v / max) * 100)).toFixed(1);
  const runs: number[][] = [];
  points.forEach((p, i) => { if (p) { if (points[i - 1]) runs.at(-1)!.push(i); else runs.push([i]); } });
  const area = (top: (i: number) => number, low: (i: number) => number) => runs.map((r) => {
    const x = r.length > 1 ? r : [r[0]!, r[0]! + 1], at = (i: number) => (r.includes(i) ? i : r[0]!);
    return `M${x.map((i) => `${i},${y(top(at(i)))}`).join("L")}L${[...x].reverse().map((i) => `${i},${y(low(at(i)))}`).join("L")}Z`;
  }).join("");
  const total = (i: number) => points[i]![all], others = (i: number) => total(i) - (points[i]![own] ?? 0);
  return (
    <svg viewBox={`0 0 ${points.length - 1} 100`} preserveAspectRatio="none" className="h-14 w-full" aria-hidden="true">
      <path d={`M0,.5H${points.length}`} className="stroke-foreground/10" vectorEffect="non-scaling-stroke" />
      <path d={area(others, () => 0)} className="fill-foreground/15" /><path d={area(total, others)} style={{ fill: DATA_INK }} />
    </svg>
  );
}
function Load({ b }: { b: Board }) {
  const { points, last, total, from } = b.load, [at, setAt] = useState<number | null>(null);
  const p = (at === null ? null : points[at]) ?? last;
  if (!p) return null;
  const step = (b.now - from) / points.length, hour = (n: number) => clock(from + (n * (b.now - from)) / 6).replace(/:\d\d/, "");
  const find = (e: { clientX: number; currentTarget: Element }) => { const r = e.currentTarget.getBoundingClientRect(); setAt(Math.max(0, Math.min(points.length - 1, Math.floor(((e.clientX - r.left) / r.width) * points.length)))); };
  const lanes = [["Memory", 1, 3, total, (v: number) => v.toFixed(1), `of ${Math.round(total)} GB`], ["Processor", 2, 4, 100, (v: number) => String(Math.round(v)), "%"]] as const;
  const mark = (bg: string, word: string) => <span className="flex items-center gap-1.5 whitespace-nowrap"><b className={cn("size-2 rounded-[2px]", bg)} />{word}</span>;
  return (
    <Section title={tipped("Memory and processor", "This PC, all programs. The coloured part is what kit's Studios take.")} actions={<Num soft>{at === null ? (last && b.now - last[0] > 30_000 ? clock(last[0]) : "now") : points[at] ? clock(from + at * step) : "nothing measured"}</Num>}
      footnote={<ReadHint what="the chart" />}>
      <div className={cn("flex flex-col gap-3 p-4 max-sm:px-3", TILE)}>
        {lanes.map(([name, all, own, max, fmt, unit]) => (
          <div key={name} className="grid grid-cols-[12rem_minmax(0,1fr)] items-center gap-x-5 gap-y-1.5 max-sm:grid-cols-1">
            <div className="flex flex-col gap-0.5 text-xs text-muted-foreground max-sm:flex-row max-sm:flex-wrap max-sm:justify-between">
              <p className="flex items-baseline justify-between gap-2"><span className="text-foreground">{name}</span><span className="tabular-nums"><b className="text-base font-semibold leading-5 text-foreground">{fmt(p[all])}</b> {unit}</span></p>
              <p className="flex gap-3 tabular-nums">{mark(DATA_BG, `Studios ${p[own] === null ? "unknown" : fmt(p[own])}`)}{mark("bg-foreground/15", `others ${fmt(p[all] - (p[own] ?? 0))}`)}</p>
            </div>
            <div className="relative touch-pan-y" onPointerMove={find} onPointerDown={find} onPointerLeave={() => setAt(null)}>
              <Lane points={points} all={all} own={own} max={max} />
              {at === null ? null : <span aria-hidden="true" className="absolute inset-y-0 border-l border-foreground/40" style={{ left: `${(at / points.length) * 100}%` }} />}
            </div>
          </div>
        ))}
        <div aria-hidden="true" className="flex justify-between text-[11px] text-muted-foreground sm:ml-[13.25rem]"><span>{hour(0)}</span><span>{hour(2)}</span><span>{hour(4)}</span><span>now</span></div>
      </div>
    </Section>
  );
}

function Now({ b, now }: { b: Board; now: number }) {
  const { running, waiting, studios } = b.live;
  return (
    <Section title="Now" description={studios?.n ? `${plural(studios.n, "Studio")} open` : undefined}>
      <Group>
        {running.map((j) => <OpenRow key={j.job} label={j.title} title={j.title} dot={<Dot state={j.held ? "off" : "on"} />} end={<><Num>{dur(now - j.since)}</Num><span className="w-12 text-right"><Num soft>{j.gb.toFixed(1)} GB</Num></span></>}
          hint={<><ChatLink id={j.chat} />{SEP}{j.place}{SEP}{j.held ? "kept open for the chat's next question" : j.part.replace(/^(\d+ of \d+)/, "part $1")}</>}>{() => <Job job={j.job} />}</OpenRow>)}
        <Some items={waiting} what="waiting job">{(j) => <OpenRow key={j.job} label={j.title} title={j.title} dot={<Dot state="off" hollow />} end={<Num>{j.since ? dur(now - j.since) : "–"}</Num>} hint={<><ChatLink id={j.chat} />{SEP}waits: {j.why}</>}>{() => <Job job={j.job} />}</OpenRow>}</Some>
      </Group>
    </Section>
  );
}

const HeadRow = ({ c, now }: { c: Head; now: number }) => (
  <div className="grid min-h-11 grid-cols-[8.5rem_minmax(0,1fr)_5rem_3.5rem_4rem] items-center gap-x-4 px-4 py-2 text-xs text-muted-foreground max-sm:grid-cols-[minmax(0,1fr)_auto] max-sm:gap-y-0.5">
    <ChatLink id={c.id} title={c.title} strong />
    <span className={cn("min-w-0 sm:truncate max-sm:order-3 max-sm:col-span-2", c.stuck && NEEDS_TEXT)} title={c.stuck?.why ?? c.now}>{c.stuck ? `Same error for ${dur(now - c.stuck.since)}, ${c.stuck.n} failed tries` : c.now || "No to-do list"}</span>
    <span className="max-sm:hidden">{c.steps ? <span aria-hidden="true" className="block h-1 overflow-hidden rounded-full bg-foreground/10"><b className={cn("block h-full rounded-full", DATA_BG, GROW)} style={{ width: `${(c.step / c.steps) * 100}%` }} /></span> : null}</span>
    <span className="text-right tabular-nums max-sm:order-2">{c.steps ? `${c.step} of ${c.steps}` : ""}<span className="sm:hidden">{c.steps ? SEP : ""}{plural(c.done, "job")}</span></span>
    <span className="text-right tabular-nums max-sm:hidden">{plural(c.done, "job")}</span>
  </div>
);

function Bars({ hours, now }: { hours: number[]; now: number }) {
  const [at, setAt] = useState<number | null>(null);
  const last = new Date(now).getHours(), first = Math.min(hours.findIndex((n) => n > 0), Math.max(0, last - 5)), shown = hours.slice(first, last + 1), max = Math.max(...shown);
  const hour = (h: number) => clock(new Date(now).setHours(h, 0), now).replace(/:\d\d/, "");
  return (
    <div className="px-4 pb-3 pt-4 max-sm:px-3">
      <div className="flex h-28 items-end gap-1" onPointerLeave={() => setAt(null)}>
        {shown.map((n, i) => (
          <div key={i} role="img" aria-label={`${hour(first + i)}: ${num(n)} done`} onPointerEnter={() => setAt(i)} onPointerDown={() => setAt(i)} className="flex h-full min-w-0 flex-1 flex-col items-center justify-end gap-1">
            {(at === null ? labelled(shown, i) : at === i) ? <span className="text-[11px] tabular-nums leading-none text-foreground">{num(n)}</span> : null}
            <b className={cn("block w-full max-w-10 rounded-t-[3px]", DATA_BG, at !== null && at !== i && "opacity-60")} style={{ height: `${(n / max) * 82}%`, minHeight: n ? 2 : 0 }} />
          </div>
        ))}
      </div>
      <div aria-hidden="true" className="mt-1.5 flex gap-1 text-[11px] text-muted-foreground">{shown.map((_, i) => <span key={i} className="flex min-w-0 flex-1 justify-center whitespace-nowrap">{i === shown.length - 1 ? "now" : (shown.length - 1 - i) % Math.ceil(shown.length / 4) === 0 ? hour(first + i) : ""}</span>)}</div>
    </div>
  );
}
/** The rows under a row: a step in and a shade darker, so that they read as its own. */
const INNER_LIST = "divide-y divide-foreground/[0.07] bg-foreground/[0.02] pl-4";
function Today({ b }: { b: Board }) {
  const t = b.today, n = t.count, made = t.commits.reduce((n, [, c]) => n + c, 0);
  const shipped = [...t.published.map((j) => ({ j, what: `published${j.why ? ` ${j.why}` : ""}` })), ...t.drafts.map((j) => ({ j, what: `draft saved to ${j.to}, not live` })), ...t.saved.map((j) => ({ j, what: j.times! > 1 ? `saved ${j.times} times` : "saved" }))];
  const line = [t.published[0] ? `${t.published[0].place} ${t.published[0].why || "published"}, ${clock(t.published[0].at)}${n.published > 1 ? `, and ${n.published - 1} more` : ""}` : "", n.drafts ? `${plural(n.drafts, "draft")} saved, not live` : "", n.saved ? `${plural(n.saved, "place")} saved` : "", made ? `${plural(made, "commit")} in ${plural(t.commits.length, "project")}` : ""].filter(Boolean);
  return (
    <Section title="Today" description={`${plural(t.done, "job")} done, ${dur(t.each)} each${t.before ? ` (yesterday ${dur(t.before)})` : ""}`} footnote={t.done ? <ReadHint /> : undefined}>
      <Group>
        {t.done ? <Bars hours={t.hours} now={b.now} /> : null}
        {line.length ? <OpenRow label="what was shipped" dot={<Dot state="done" />} title={n.published + n.saved + made ? "Shipped" : "Not live yet"} hint={line.join(SEP)}>{() => (
          <div className={INNER_LIST}>
            <Some items={shipped} total={n.published + n.drafts + n.saved} what="saved or published place">{({ j, what }) => <JobRow key={`${what}${j.job}`} j={j} state="done" facts={what} />}</Some>
            {t.commits.map(([p, n]) => <Row key={p} icon={<Dot state="done" />} title={p}><Num soft>{plural(n, "commit")}</Num></Row>)}
          </div>)}</OpenRow> : null}
        {n.failed ? <OpenRow label="the failed jobs" dot={<Dot state="off" hollow />} title="Failed on the chats' own code" end={<Num>{num(n.failed)}</Num>} hint={t.errors.slice(0, 2).map((g) => `${g.n} × ${g.why}`).join(SEP)}>{() => (
          <div className={INNER_LIST}><Some items={t.errors} total={n.errors} what="different error">{(g) => <JobRow key={g.why} j={{ ...g.last, title: g.why || "No reason given" }} state={g.fixed ? "done" : "failed"} facts={g.fixed ? "the last one passed since" : clock(g.last.at)} end={<Num>{g.n} ×</Num>} />}</Some></div>)}</OpenRow> : null}
        {n.lost ? <OpenRow label="the jobs lost to Studio" dot={<Dot state="failed" />} title={`${plural(n.lost, "job")} lost to Studio`} hint={`${t.again ? `${plural(t.again, "job")} needed a second try` : "No job needed a second try"}`} end={t.per ? <Num>1 in {num(t.per)}</Num> : null}>{() => (
          <div className={INNER_LIST}><Some items={t.lost} total={n.lost} what="lost job">{(j) => <JobRow key={j.job} j={j} state="failed" facts={j.why} />}</Some></div>)}</OpenRow>
          : t.again ? <Row icon={<Dot state="off" hollow />} title="No job lost to Studio" hint={`${plural(t.again, "job")} needed a second try`} /> : null}
        {t.unread ? <Row lines="any" icon={<Dot state="needs" />} title={`${plural(t.unread, "line")} of today's list could not be read`} hint="These jobs are missing in the numbers above." /> : null}
      </Group>
    </Section>
  );
}

export function BoardPage() {
  const rpc = useRpc<typeof rpcContract>();
  const [b, setB] = useState<Board | null>(null), [seen, setSeen] = useState(0), [, tick] = useState(0), [tried, setTried] = useState(false), [busy, setBusy] = useState(false);
  const asked = useRef(false);
  const read = async () => {
    if (asked.current) return;
    asked.current = true;
    try { setB(await rpc.call("board", null)); setSeen(Date.now()); } catch { /* the page says how old it is */ } finally { asked.current = false; setTried(true); }
  };
  useEffect(() => {
    const see = () => { if (document.visibilityState === "visible") void read(); };
    see();
    const a = setInterval(see, 2000), c = setInterval(() => tick((n) => n + 1), 1000);
    document.addEventListener("visibilitychange", see);
    return () => { clearInterval(a); clearInterval(c); document.removeEventListener("visibilitychange", see); };
  }, []);
  const shell = (children: ReactNode) => <div className="flex w-full justify-center overflow-y-auto px-4 pb-12 pt-4 [scrollbar-gutter:stable] md:pt-5"><div className="@container flex w-full max-w-[728px] flex-col gap-8"><h1 className="sr-only">Studio</h1>{children}</div></div>;
  if (!b) return shell(tried ? <LoadError text="Couldn't read the board. Trying again every 2 seconds." retry={() => void read()} /> : <><SkeletonGroup rows={1} kind="line" label="Reading the board" /><SkeletonGroup rows={4} kind="row" label="Reading the jobs" /></>);

  // The PC's clock moves on by this window's: a phone's own clock may be wrong.
  const now = b.now + Date.now() - seen, l = b.live, cut = Date.now() - seen > 10_000, old = cut || l.stale !== null;
  const n = l.asks.length + l.trouble.length + b.lost.length + (l.stale !== null ? 1 : 0), playing = l.running.filter((j) => !j.held).length;
  const facts = [`${num(b.today.hours[new Date(b.now).getHours()]!)} done this hour`, l.stale !== null ? "nothing runs" : `${playing} running`, `${l.waiting.length} waiting`];
  const flip = async (on: boolean) => { setBusy(true); await rpc.call("pause", { on }).catch(() => {}); asked.current = false; await read(); setBusy(false); };
  return shell(
    <Names.Provider value={b.names}>
      <HeadCard tone={old ? "failed" : n ? "needs" : "done"} lead={cut ? "Cloudroom doesn't answer" : n ? `${plural(n, "thing")} ${n === 1 ? "needs" : "need"} you` : "Nothing needs you"}
        sub={cut ? `These numbers are from ${clock(b.now)}` : [...(l.paused ? ["Paused"] : []), ...facts].join(SEP)}
        end={<>{b.example ? <Pill title="Made-up jobs, to look at the page">Example</Pill> : null}<span className="flex items-center gap-2 text-xs text-muted-foreground" title="No new job starts, running ones end, and the Studios go: for an evening of games">Pause<Switch checked={l.paused} disabled={busy || cut} onChange={(on) => void flip(on)} label="Pause all jobs" /></span></>} />
      {n ? <Needs b={b} n={n} rpc={rpc} read={read} /> : null}
      <div className={cn("flex flex-col gap-8", ENTER, old && OLD)}>
        <Load b={b} />
        {l.running.length + l.waiting.length ? <Now b={b} now={now} /> : null}
        {b.heads.length ? <Section title="Where it heads"><Group><Some items={b.heads} what="chat">{(c) => <HeadRow key={c.id} c={c} now={now} />}</Some></Group></Section> : null}
        {b.today.done + b.today.count.lost + b.today.unread ? <Today b={b} /> : <Empty>{b.missing ? "No jobs yet. They show up here when a chat sends the first one with kit." : "No jobs today yet."}</Empty>}
      </div>
    </Names.Provider>,
  );
}
