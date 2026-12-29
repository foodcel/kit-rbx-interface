// The plugins' shared look without React or Tailwind: the `--pk-*` CSS variables (mapped onto Cloudroom's own tokens)
// and the formats every plugin writes numbers and times with. This one in bb-plugin-memory/lib is the master; each
// plugin carries a byte-identical copy (dev/check-copies.mjs). kit-core.tsx re-exports it; the plugins that style with
// CSS strings (Project tree, Subagents, Composer stack, Dictation) use it directly.
//
// Rules for this file: no imports, no DOM work. A CSS-string plugin puts LOOK_CSS at the top of its own style text.

// ---- Colours, surfaces, radii, motion

/** The state colours as host tokens, with the dark theme's values as fallbacks. Usable where LOOK_CSS is not installed. */
export const STATE_COLOR = {
  /** Done, healthy, passed: dots and icons only, the word stays ink. */
  done: "var(--success, oklch(74% .15 155))",
  /** On, chosen, running now. */
  on: "var(--primary, #4f8ff7)",
  /** Needs you: only what the user must act on. */
  needs: "var(--warning-text, var(--warning, #f59e0b))",
  /** Failed, destructive. */
  failed: "var(--destructive-text, var(--destructive, #ef4444))",
  /** Off, no reading. */
  off: "color-mix(in oklab, var(--muted-foreground, #999b9e) 60%, transparent)",
} as const;
export type State = keyof typeof STATE_COLOR;
/** One name per state (the wording rule). */
export const STATE_WORD: Record<State, string> = { done: "Done", on: "Running", needs: "Needs you", failed: "Failed", off: "Off" };
/** A sidebar-footer icon's corner dot for a health level: amber for "warn", red for "error", none otherwise. */
export const footDot = (level: string): string | null => (level === "warn" ? STATE_COLOR.needs : level === "error" ? STATE_COLOR.failed : null);

const fg = (p: number) => `color-mix(in oklab, var(--foreground) ${p}%, transparent)`;

/** The chart ink: bars, lines, meters and heat. Cloudroom's own blue-grey (`--timeline-accent`, the user's pick), apart
 *  from the action blue and the green "good". The host sets it per theme. */
export const DATA_INK = "var(--timeline-accent, #7f9cc4)";

/**
 * One `:root` block of `--pk-*` variables. Fills are shares of the text colour, so they follow the theme. Cards: fill
 * 4.5 % + 1 px ring 6 % (7 / 9 % when they open). Rows inside: 7 % rules. Secondary buttons and neutral badges: 7 %
 * tint. Charts, meters and heat: `--pk-data`, the chart ink (DATA_INK), never the action blue.
 */
export const LOOK_CSS = `:root{
--pk-card:${fg(4.5)};--pk-card-hover:${fg(7)};--pk-ring:${fg(6)};--pk-ring-hover:${fg(9)};--pk-rule:${fg(7)};
--pk-tint:${fg(7)};--pk-tint-hover:${fg(11)};--pk-tint-ring:${fg(6)};--pk-track:${fg(5)};--pk-meter:${fg(10)};
--pk-raised:var(--composer);--pk-nested:color-mix(in oklab, var(--background) 75%, transparent);
--pk-on:${STATE_COLOR.on};--pk-done:${STATE_COLOR.done};--pk-needs:${STATE_COLOR.needs};--pk-failed:${STATE_COLOR.failed};--pk-off:${STATE_COLOR.off};
--pk-data:${DATA_INK};
--pk-r-cell:4px;--pk-r-control:6px;--pk-r-nested:8px;--pk-r-card:12px;
--pk-press:75ms;--pk-color:150ms;--pk-lift:160ms;--pk-content:200ms;--pk-bars:500ms;
--pk-ease:ease-in-out;--pk-ease-out:ease-out;--pk-ease-fold:cubic-bezier(.2,.8,.2,1);
}`;

// ---- Formats (one set for every plugin)

/** Between the parts of one line: " · ", never "|". */
export const SEP = " · ";
/** A whole count with its thousands separators: 14,022. */
export const num = (n: number) => n.toLocaleString("en-US");
/** 840, 372k, 2.9M, 1.2B. */
export const short = (n: number) => (n >= 999.95e6 ? `${(n / 1e9).toFixed(1)}B` : n >= 999500 ? `${(n / 1e6).toFixed(1)}M` : n >= 1000 ? `${Math.round(n / 1000)}k` : String(Math.round(n)));
/** "1 chat", "2 memories", "3 fixes", "14,022 calls". */
export const plural = (n: number, w: string) => `${num(n)} ${n === 1 ? w : /[^aeiou]y$/.test(w) ? `${w.slice(0, -1)}ies` : /(s|x|z|ch|sh)$/.test(w) ? `${w}es` : `${w}s`}`;
/** A share as a percentage that never rounds a real share to 0: "12%", "0.4%", "0.03%", "<0.01%". */
export const pct = (f: number) => (f <= 0 ? "0%" : f < 0.00005 ? "<0.01%" : f < 0.001 ? `${(f * 100).toFixed(2)}%` : f < 0.1 ? `${(f * 100).toFixed(1)}%` : `${Math.round(f * 100)}%`);
/** A length of time, compact, two units at most: "45s", "12m", "10h 31m", "2d 13h". The future: `in ${dur(ms)}`. */
export function dur(ms: number): string {
  const s = Math.max(0, Math.round(ms / 1000));
  if (s < 60) return `${s}s`;
  const m = Math.round(s / 60);
  if (m < 60) return `${m}m`;
  const h = Math.floor(m / 60);
  if (h < 24) return m % 60 ? `${h}h ${m % 60}m` : `${h}h`;
  const d = Math.floor(h / 24);
  return h % 24 ? `${d}d ${h % 24}h` : `${d}d`;
}
const MONTH_DAY: Intl.DateTimeFormatOptions = { month: "short", day: "numeric" };
const thisYear = (d: Date) => d.getFullYear() === new Date().getFullYear();
/** A day, month first: "Dec 3" ("Dec 3, 2025" when it is not this year). */
export function dateShort(t: number): string {
  const d = new Date(t);
  return d.toLocaleDateString("en-US", thisYear(d) ? MONTH_DAY : { ...MONTH_DAY, year: "numeric" });
}
/** A span of days: "Dec 3–9", "Nov 27 – Dec 3", one day "Dec 3" (the year when it is not this one: "Dec 3–9, 2025"). */
export function dateRange(from: number, to: number): string {
  const a = new Date(from), b = new Date(to);
  if (a.toDateString() === b.toDateString()) return dateShort(from);
  if (a.getFullYear() !== b.getFullYear()) return `${dateShort(from)} – ${dateShort(to)}`;
  const year = thisYear(b) ? "" : `, ${b.getFullYear()}`;
  const start = a.toLocaleDateString("en-US", MONTH_DAY);
  return a.getMonth() === b.getMonth() ? `${start}–${b.getDate()}${year}` : `${start} – ${b.toLocaleDateString("en-US", MONTH_DAY)}${year}`;
}
/** A month: "Dec 2026". */
export const monthShort = (t: number) => new Date(t).toLocaleDateString("en-US", { month: "short", year: "numeric" });
/** US dollars, as short as is still honest: "<$0.01", "$0.42", "$4.20", "$27", "$1.4k", "$14k", "$2.3M". Negative: "-$2.40". */
export function money(usd: number): string {
  const a = Math.abs(usd);
  const sign = usd < 0 ? "-" : "";
  if (a === 0) return "$0";
  if (a < 0.01) return `${sign}<$0.01`;
  if (a < 10) return `${sign}$${a.toFixed(2)}`;
  if (a < 999.5) return `${sign}$${Math.round(a)}`;
  if (a < 999_500) return `${sign}$${(a / 1000).toFixed(a < 9950 ? 1 : 0)}k`;
  return `${sign}$${(a / 1e6).toFixed(1)}M`;
}
/** Which bars of a chart show their value: the peak (the first highest) and the last, never a zero. */
export const labelled = (values: readonly number[], i: number) => (values[i] ?? 0) > 0 && (i === values.length - 1 || i === values.indexOf(Math.max(...values)));
/** A clock time in the browser's own words, hour unpadded: "5:17 p.m." or "17:17". */
export const timeShort = (t: number) => new Date(t).toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });
/** When, as a clock: "5:17 p.m." today, "Thu 5:17 p.m." within 6 days, else "Dec 3". */
export function clock(t: number, now = Date.now()): string {
  const d = new Date(t);
  if (d.toDateString() === new Date(now).toDateString()) return timeShort(t);
  if (Math.abs(now - t) < 6 * 864e5) return `${d.toLocaleDateString(undefined, { weekday: "short" })} ${timeShort(t)}`;
  return dateShort(t);
}
/** When something happened: "just now", "12m ago", "3h ago", "Yesterday", then the day. "" for no time. */
export function timeAgo(t: number | string | null | undefined, now = Date.now()): string {
  if (t === null || t === undefined || t === "") return "";
  const ms = typeof t === "number" ? t : Date.parse(t);
  if (!Number.isFinite(ms)) return "";
  const m = Math.round((now - ms) / 60000);
  if (m < 1) return "just now";
  if (m < 60) return `${m}m ago`;
  const start = new Date(now);
  start.setHours(0, 0, 0, 0);
  if (ms >= start.getTime()) return `${Math.round(m / 60)}h ago`;
  if (ms >= start.getTime() - 86400000) return "Yesterday";
  return dateShort(ms);
}
/** `timeAgo` inside a sentence or after a word ("updated yesterday"): the same, lower case. */
export const ago = (t: number | string | null | undefined, now = Date.now()) => timeAgo(t, now).replace("Yesterday", "yesterday");
/** What an error says, on one line and without its "HTTP 500:"; a dropped connection or a timeout gets plain words. For after a sentence of your own. */
export function errText(e: unknown): string {
  const t = String((e as Error | null)?.message || e || "unknown error").replace(/\s+/g, " ").replace(/^(Error: )?HTTP \d+: /, "");
  return /^(failed to fetch|networkerror|load failed|signal timed out|the operation (was aborted|timed out))/i.test(t) ? "Cloudroom didn't answer" : t.slice(0, 200);
}
