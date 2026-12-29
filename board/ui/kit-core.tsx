// The page kit's shared core: the building blocks the Memory, Models (bb-plugin-composer), Usage
// (bb-plugin-subscriptions), VPS and Loops pages share. Byte-identical copies; this one in bb-plugin-memory/lib is the
// master, the others are copied from it and never edited (dev/check-copies.mjs compares them). Each plugin's own
// kit.tsx re-exports this file and adds what only that plugin needs. The look (filled cards, tinted buttons, data ink,
// amber only for "needs you") follows the plugins' shared spec; look.ts holds its colours and formats.
//
// Rules for this file:
// - Imports: react, react-dom, @get-bb/plugin-sdk/app and the one sibling `./look.js` (every kit plugin has its copy
//   next to this one). No other relative import: it compiles unchanged in every plugin.
// - No two utilities for the same property on one element: in the built CSS a later class does not beat an earlier
//   one. A variant gets its height from its own class, never by adding one after a base that has one.
// - Sizes: Cloudroom's own touch rule, under 768 px wide on a touch screen (`max-md:pointer-coarse:`): a 28 px control
//   becomes 36 px, a 32 px control or an input 40 px, input text 16 px. Layout changes (stacking, dropping a column)
//   follow the width alone (`max-sm:`).
// - Focus: native controls' 1 px ring (`FOCUS`); rows draw it inside; the Switch keeps the native switch's offset ring.
// - Motion: 75 press, 150 colour and menus, 160 lift, 200 content, pill and chevron, 500 bars; all off under
//   prefers-reduced-motion. Animations take their length from `--tw-animation-duration`, never from duration-*: that
//   one also sets a transition length, and with no transition property named every property then changes slowly.
import { useEffect, useId, useLayoutEffect, useRef, useState, type CSSProperties, type KeyboardEvent as ReactKeyboardEvent, type ReactNode, type RefObject } from "react";
import { createPortal } from "react-dom";
import { experimental_Icon as HostIcon, experimental_usePluginId as usePluginId } from "@get-bb/plugin-sdk/app";
import { errText, num, STATE_COLOR, STATE_WORD, type State } from "./look.js";

export * from "./look.js";

export const cn = (...parts: (string | false | null | undefined)[]) => parts.filter(Boolean).join(" ");

// ---- Constants

/** Colour and background changes: Cloudroom's 150 ms, eased both ways. */
export const MOTION = "transition duration-150 ease-in-out motion-reduce:transition-none";
/** Something that appears (a notice, a tab's content): it fades in and settles from 4 px above, 200 ms. */
export const ENTER = "animate-in fade-in-0 slide-in-from-top-1 [--tw-animation-duration:200ms] ease-out motion-reduce:animate-none";
/** Native controls' keyboard ring: 1 px of --ring, no offset. */
export const FOCUS = "focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring";
/** A chevron that turns when its list opens or its row unfolds: 200 ms ease-out. */
export const TURN = "transition-transform duration-200 ease-out motion-reduce:transition-none";
/** A bar that grows to its value. */
export const GROW = "transition-[width] duration-500 ease-out motion-reduce:transition-none";

/** Warning text (a real warning, never a failure). */
export const WARN_TEXT = "text-[var(--warning-text,var(--warning,#f59e0b))]";
/** Error text: anything that failed. */
export const ERROR_TEXT = "text-[var(--destructive-text,var(--destructive,#ef4444))]";
// Coloured words on their own tint, as native's blue chips (Settings > Cloud: bg-primary/15 text-primary-text). The
// light theme's blue reads 2.9:1 on its tint and the dark one 4.2:1 (measured), so the words take a little of the text
// colour: the least that reaches 4.5:1. The theme class on the root picks.
/** Blue words on the page: the chosen state, running now. */
export const BLUE_TEXT = "text-[color-mix(in_oklab,var(--primary-text,var(--primary))_65%,var(--foreground))] [.dark_&]:text-primary-text";
/** Blue words on a blue tint (a badge): >= 4.5:1 in both themes. */
export const BLUE_BADGE = "bg-primary/15 text-[color-mix(in_oklab,var(--primary-text,var(--primary))_65%,var(--foreground))] [.dark_&]:text-[color-mix(in_oklab,var(--primary-text,var(--primary))_80%,var(--foreground))]";
/** Amber words (needs you): >= 4.5:1 in both themes, also on an amber tint. */
export const NEEDS_TEXT = "text-[color-mix(in_oklab,var(--warning-text,#f59e0b)_85%,var(--foreground))] [.dark_&]:text-[var(--warning-text,#f59e0b)]";
/** Amber words on an amber tint (a needs-you badge). */
export const NEEDS_BADGE = cn("bg-[color-mix(in_oklab,var(--warning-text,#f59e0b)_15%,transparent)]", NEEDS_TEXT);
const RED_INK = "text-[color-mix(in_oklab,var(--destructive-text,#ef4444)_85%,var(--foreground))]";
/** Red words on a red tint (failed): >= 4.5:1 in both themes. */
export const FAILED_BADGE = cn("bg-[color-mix(in_oklab,var(--destructive,#ef4444)_14%,transparent)]", RED_INK);

// ---- Surfaces

/** A card: a soft fill of the text colour (4.5 %) and a 1 px ring inside it (6 %), 12 px corners, no shadow. */
export const TILE = "rounded-xl bg-foreground/[0.045] ring-1 ring-inset ring-foreground/[0.06]";
/** A card that opens something: its fill and ring rise a little under the pointer (7 % and 9 %). */
export const TILE_HOVER = cn(MOTION, "hover:bg-foreground/[0.07] hover:ring-foreground/[0.09]");
/** The rules between a card's rows: 7 % of the text colour. Put it on the card (it styles the children). */
export const RULES = "divide-y divide-foreground/[0.07]";
/** A 20 px badge without its colours: 12 px words, 6 px corners. Pill gives it a tone. */
export const BADGE = "inline-flex h-5 shrink-0 items-center gap-1 rounded-md px-1.5 text-xs font-medium leading-none tabular-nums";
/** Data ink for charts, meters and strips: the host's blue-grey (DATA_INK in look.ts), so the action blue keeps its one meaning. `DATA_SOFT`: its lighter step. */
export const DATA_BG = "bg-[var(--timeline-accent,#7f9cc4)]";
export const DATA_SOFT = "bg-[color-mix(in_oklab,var(--timeline-accent,#7f9cc4)_65%,transparent)]";

// Hover (the user's choice, 2026-11-17): what you press lifts 1 px, grows a little and casts a soft neutral shadow,
// 160 ms ease-out both ways, and shrinks a little while pressed. Never an outline, never a coloured glow. Rows of a
// list or a table do not grow: they tint (ROW_HOVER). Something disabled does not react.
export const LIFT = "transition-[translate,scale,box-shadow,background-color,border-color,color,opacity] duration-[160ms] ease-out motion-reduce:transition-none active:duration-75";
const SETTLE = "active:translate-y-0 motion-reduce:hover:translate-y-0 motion-reduce:hover:scale-100";
/** The one neutral hover shadow. */
const SHADOW = "hover:shadow-[0_4px_12px_#00000030]";
/** Small targets (cells of a period, chips): +5 %. */
export const INFLATE = cn(LIFT, "hover:z-10 hover:-translate-y-px hover:scale-[1.05]", SHADOW, "active:scale-[0.97]", SETTLE);
/** Cards and wide controls (stat cells, a select, a model picker): +2 %. */
export const INFLATE_CARD = cn(LIFT, "hover:z-10 hover:-translate-y-px hover:scale-[1.02]", SHADOW, "active:scale-[0.99]", SETTLE);
/** Buttons: +4 %. */
export const INFLATE_BTN = cn(LIFT, "hover:z-10 hover:-translate-y-px hover:scale-[1.04]", SHADOW, "active:scale-[0.96]", SETTLE);
/** An item inside a bordered control (a segmented choice, an arrow): it grows in place, no shadow. */
export const INFLATE_INNER = cn(LIFT, "hover:z-10 hover:scale-[1.06] active:scale-[0.95] motion-reduce:hover:scale-100");
/** A row you can press: it tints under the pointer and a little more while pressed; its ring is drawn inside. */
export const ROW_HOVER = cn(MOTION, "cursor-pointer hover:bg-state-hover active:bg-state-active focus-visible:ring-inset");
/** A row you only read: a quiet tint, the arrow cursor, no pressed state. */
export const READ_HOVER = cn(MOTION, "hover:bg-state-hover/50");
/** A row's button shown only while its row (a `Row`, or any `group/row`) is pointed at or holds the focus; always on touch. */
export const REVEAL = "opacity-0 transition-opacity duration-150 group-hover/row:opacity-100 group-focus-within/row:opacity-100 pointer-coarse:opacity-100 motion-reduce:transition-none";

/** The 32 px bordered control (select, input, segmented shell); 40 px on a touch phone. */
export const CONTROL = "inline-flex shrink-0 items-center rounded-md border border-input bg-transparent text-xs font-medium text-foreground h-8 max-md:pointer-coarse:h-10";
/** A 26 px item inside a CONTROL (2 px inset); 34 px on a touch phone. */
export const INNER = cn("relative inline-flex h-[26px] shrink-0 cursor-pointer items-center justify-center rounded-sm max-md:pointer-coarse:h-[34px]", FOCUS);
/** A text input: CONTROL at full width, 16 px text on a touch phone (no zoom on focus). */
export const INPUT = cn(CONTROL, "w-full min-w-0 px-3 font-normal outline-none placeholder:text-muted-foreground focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50 max-md:pointer-coarse:text-base", MOTION);

// ---- Media

/** Whether a media query matches now, kept up to date. */
export function useMedia(query: string): boolean {
  const [on, setOn] = useState(() => typeof matchMedia === "function" && matchMedia(query).matches);
  useEffect(() => {
    if (typeof matchMedia !== "function") return;
    const m = matchMedia(query);
    const f = () => setOn(m.matches);
    f();
    m.addEventListener("change", f);
    return () => m.removeEventListener("change", f);
  }, [query]);
  return on;
}
/** The page is laid out for a narrow screen: narrower than 640 px (`max-sm:`), any pointer (columns stack or drop). */
export const useNarrow = () => useMedia("(max-width: 639.98px)");
/** Controls have their touch sizes: narrower than 768 px with a touch screen (`max-md:pointer-coarse:`), as Cloudroom's own controls. */
export const useTouchSize = () => useMedia("(max-width: 767.98px) and (pointer: coarse)");

// ---- Formats: num, short, plural, pct, dur, money, dateShort, dateRange, monthShort, timeShort, clock, timeAgo, labelled and SEP live in look.ts (re-exported above).

// ---- Icons

// Host icon names for everything the plugins draw, so no plugin needs its own icon paths.
const GLYPHS = {
  down: "ChevronDown", up: "ChevronUp", left: "ChevronLeft", right: "ChevronRight", check: "Check", x: "X", search: "Search", info: "Info", plus: "Plus",
  done: "CircleCheck", failed: "CircleX", warn: "AlertTriangle", alert: "AlertCircle", question: "CircleQuestion", ban: "Unavailable",
  spin: "Loading", clock: "Clock", calendar: "Calendar", bell: "BellDot", play: "Play", pause: "Pause", repeat: "Repeat", refresh: "ArrowReloadHorizontal", rotate: "RotateCcw", undo: "ArrowTurnBackward",
  merge: "GitMerge", branch: "GitBranch", pr: "GitPullRequest", chat: "MessageSquare", send: "Send", sparkle: "AiContentGenerator01", bot: "Bot", brain: "Brain", memory: "Memory",
  trash: "Trash2", edit: "Edit", copy: "Copy", pin: "Pin", archive: "Archive", download: "Download", external: "ExternalLink", link: "Link", more: "MoreHorizontal",
  folder: "Folder", file: "FileText", cloud: "Cloud", server: "Server", cpu: "Cpu", drive: "HardDrive", terminal: "Terminal", laptop: "Laptop", globe: "Globe",
  lock: "Lock", shield: "SecurityCheck", eye: "Eye", eyeOff: "EyeOff", sliders: "SlidersHorizontal", filter: "FilterHorizontal", sort: "Sort", settings: "Settings",
  chart: "ChartColumn", layers: "Layers", zap: "Zap", card: "CreditCard", plug: "ElectricPlugs",
  bug: "Bug", clean: "Clean", user: "UserRound", puzzle: "Puzzle",
} as const;
export type GlyphName = keyof typeof GLYPHS;
/**
 * A host icon (the same shapes and stroke as Cloudroom's own). `size`: 14 (compact, the default), 16, or 12 (inside a
 * quiet control). `className` adds colour, motion or position, never a size. "spin" turns, except under reduced motion.
 */
export function Glyph({ name, size = 14, className }: { name: GlyphName; size?: 12 | 14 | 16; className?: string }) {
  return <HostIcon name={GLYPHS[name]} className={cn(size === 16 ? "size-4" : size === 12 ? "size-3" : "size-3.5", "shrink-0", name === "spin" && "animate-spin motion-reduce:animate-none", className)} aria-hidden="true" />;
}

/** The sign of something that folds open under its row: down, and up while it is `open`. At the row's right edge. (A chevron to the right goes to a page: GoLink.) */
export const Chevron = ({ open, className }: { open?: boolean; className?: string }) => <Glyph name="down" className={cn("text-muted-foreground", TURN, open && "rotate-180", className)} />;

// ---- Portals

/** The attributes that give an element drawn outside the page (a portal on <body>) this plugin's styles. */
export function usePortalRoot(): {
  "data-room-plugin-root": "";
  "data-room-plugin": string;
  "data-room-portaled-overlay": "";
  "data-bb-plugin-root": "";
  "data-bb-plugin": string;
  "data-bb-portaled-overlay": "";
} {
  const id = usePluginId();
  return {
    "data-room-plugin-root": "",
    "data-room-plugin": id,
    "data-room-portaled-overlay": "",
    "data-bb-plugin-root": "",
    "data-bb-plugin": id,
    "data-bb-portaled-overlay": "",
  };
}

/** Left and right of the nearest parent that cuts what leaves it sideways (without its scrollbar), else the window. */
function sides(el: HTMLElement): { left: number; right: number } {
  const wide = document.documentElement.clientWidth;
  for (let p = el.parentElement; p; p = p.parentElement) {
    if (getComputedStyle(p).overflowX === "visible") continue;
    const left = p.getBoundingClientRect().left + p.clientLeft;
    return { left: Math.max(0, left), right: Math.min(wide, left + p.clientWidth) };
  }
  return { left: 0, right: wide };
}

/** Where a hanging list stands: `y` is its top under the button, or its bottom over it (`up`), from the window's edge. */
export type Hang = { left: number; y: number; up: boolean; width?: number; minWidth: number; maxHeight: number };

/**
 * Where a list that hangs from a button goes. It is drawn over the whole window (a portal, like the app's own menus),
 * so no card cuts it and the page never scrolls for it. Under the button when its full height (`full()`) fits there,
 * else on the side with more room, as tall as that room allows; sideways inside the box the page cuts at, with its left
 * edge on the button's (`align` "start") or its right edge ("end"). `width(room)`: a set width; none = its own width, at
 * least the button's. Placed before the first paint, then again when the window changes size or anything scrolls (it
 * keeps the side it opened on).
 */
export function useHang(open: boolean, anchor: RefObject<HTMLElement | null>, list: RefObject<HTMLElement | null>, opts: { align: "start" | "end"; full: () => number; width?: (room: number) => number }): Hang | null {
  const [hang, setHang] = useState<Hang | null>(null);
  const latest = useRef(opts);
  latest.current = opts;
  useLayoutEffect(() => {
    if (!open) return;
    let up: boolean | null = null;
    const place = () => {
      const a = anchor.current;
      const l = list.current;
      if (!a || !l) return;
      const { align, full, width } = latest.current;
      const r = a.getBoundingClientRect();
      const box = sides(a);
      const w = width ? width(box.right - box.left - 16) : Math.max(l.offsetWidth, r.width);
      const left = Math.max(box.left + 8, Math.min(align === "end" ? r.right - w : r.left, box.right - 8 - w));
      const high = document.documentElement.clientHeight;
      const below = high - r.bottom - 12;
      const above = r.top - 12;
      if (up === null) up = below < full() && above > below;
      const next: Hang = { left, y: up ? high - r.top + 4 : r.bottom + 4, up, width: width ? w : undefined, minWidth: r.width, maxHeight: Math.max(120, up ? above : below) };
      setHang((p) => (p && p.left === next.left && p.y === next.y && p.up === next.up && p.width === next.width && p.minWidth === next.minWidth && p.maxHeight === next.maxHeight ? p : next));
    };
    place();
    window.addEventListener("resize", place);
    window.addEventListener("scroll", place, true);
    return () => {
      window.removeEventListener("resize", place);
      window.removeEventListener("scroll", place, true);
      setHang(null);
    };
  }, [open, anchor, list]);
  return hang;
}
/**
 * A hanging list's place. Before it has one it stands at the window's corner, not hidden: it is placed before the
 * first paint anyway, and a hidden list could not take the focus its search asks for as it opens.
 */
export const hangStyle = (h: Hang | null): CSSProperties =>
  h ? { left: h.left, width: h.width, minWidth: h.minWidth, maxHeight: h.maxHeight, ...(h.up ? { bottom: h.y } : { top: h.y }) } : { left: 0, top: 0 };
/** How a hanging list appears: it fades and grows from the button's side, 150 ms. */
export const hangIn = (h: Hang | null) =>
  cn("fixed z-50 animate-in fade-in-0 zoom-in-95 ease-out [--tw-animation-duration:150ms] motion-reduce:animate-none", h?.up ? "origin-bottom slide-in-from-bottom-1" : "origin-top slide-in-from-top-1");

// ---- Page structure

/**
 * A tab's first heading: its name, one muted line, and controls on the right. On a narrow screen the controls go
 * under the text, at the left.
 */
export function PageHead({ title, description, actions }: { title: ReactNode; description?: ReactNode; actions?: ReactNode }) {
  return (
    <header className="flex items-center justify-between gap-4 max-sm:flex-col max-sm:items-start max-sm:gap-2">
      {/* max-w-full: stacked on a phone, a long name in one line is cut at the page's width instead of widening it. */}
      <div className="flex min-w-0 max-w-full flex-col gap-0.5">
        <h1 className="text-base font-semibold leading-6 text-foreground">{title}</h1>
        {description ? <p className="text-balance text-xs text-muted-foreground">{description}</p> : null}
      </div>
      {actions ? <div className="flex shrink-0 items-center gap-2 max-sm:max-w-full max-sm:flex-wrap">{actions}</div> : null}
    </header>
  );
}

/**
 * A settings-type tab's lead: one 13 px muted line saying what the tab is for (the tab bar already names it), its
 * controls on the right, under it on a narrow page. No card: the notification-like HeadCard is for status tabs only.
 * `title`: a heading for screen readers only; `id`: the line's id, to name a region by.
 */
export function Lead({ id, title, children, actions }: { id?: string; title?: string; children: ReactNode; actions?: ReactNode }) {
  return (
    <div className="flex min-h-8 flex-wrap items-center justify-between gap-x-4 gap-y-2">
      {title ? <h1 className="sr-only">{title}</h1> : null}
      <p id={id} className="min-w-0 flex-1 basis-72 text-pretty text-sm leading-5 text-muted-foreground">{children}</p>
      {actions ? <div className="flex max-w-full shrink-0 flex-wrap items-center gap-2">{actions}</div> : null}
    </div>
  );
}

/** A first section's heading (Section's own type) with its description in a "?" tip, and the controls on the right. Never the tab's own name. */
export function TipLead({ title, tip, actions }: { title: string; tip: ReactNode; actions?: ReactNode }) {
  return (
    <div className="flex min-h-8 flex-wrap items-center justify-between gap-x-4 gap-y-2">
      <h2 className={cn("flex items-center gap-1.5", SECTION_TITLE)}>{title}<Tip label={`About ${title.toLowerCase()}`}>{tip}</Tip></h2>
      {actions ? <div className="flex max-w-full shrink-0 flex-wrap items-center gap-2">{actions}</div> : null}
    </div>
  );
}

/**
 * A heading, one muted line under it, and controls on its right; the content 8 px under it. On a narrow screen the
 * muted line runs under both, so a long line never shares its width with a button, and a bordered control reaches
 * into the gap above the heading instead of pushing the muted line down. `icon` with no description: the Accounts
 * heading (a 32 px row, the mark, the title cut to one line). `footnote`: one muted line under the content.
 */
export function Section({ title, description, actions, children, icon, footnote, className, testId }: { title?: ReactNode; description?: ReactNode; actions?: ReactNode; children?: ReactNode; icon?: ReactNode; footnote?: ReactNode; className?: string; testId?: string }) {
  const both = !!actions && !!description;
  let head: ReactNode = null;
  if (icon && !description && title) {
    head = (
      <header className="flex min-h-8 items-center gap-2 pl-0.5">
        {icon}
        <h2 className={cn("min-w-0 flex-1 truncate", SECTION_TITLE)}>{title}</h2>
        {actions ? <div className="flex shrink-0 items-center gap-1">{actions}</div> : null}
      </header>
    );
  } else if (title || actions) {
    head = (
      <header className={cn("grid items-center gap-x-4 gap-y-0.5", actions ? "grid-cols-[minmax(0,1fr)_auto]" : "grid-cols-1", both && "sm:min-h-8")}>
        {title ? <h2 className={cn("col-start-1", SECTION_TITLE, !!icon && "flex items-center gap-2")}>{icon}{icon ? <span className="min-w-0">{title}</span> : title}</h2> : null}
        {/* Without a description the heading row stays (nearly) as tall as its title: a button reaches out of it above and below. */}
        {actions ? <div className={cn("col-start-2 row-start-1 flex shrink-0 items-center gap-2", both ? "max-sm:has-[.border-input]:-mb-0.5 max-sm:has-[.border-input]:-mt-2.5 sm:row-span-2" : "has-[.border-input]:-my-1")}>{actions}</div> : null}
        {description ? <p className={cn("col-start-1 text-xs text-muted-foreground", both && "max-sm:col-span-2")}>{description}</p> : null}
      </header>
    );
  }
  return (
    <section className={cn("flex flex-col gap-2", className)} data-testid={testId}>
      {head}
      {children}
      {footnote ? <p className="pl-0.5 text-xs text-muted-foreground">{footnote}</p> : null}
    </section>
  );
}

/** A section's title: 14 / 20 / 600 (one step over the 13 px body; it grows with the host's touch step). For a heading that draws its own row. */
export const SECTION_TITLE = "text-[length:calc(var(--text-sm)_+_1px)] font-semibold leading-5 text-foreground";

/** A card (TILE) whose children are rows separated by 7 % rules. */
export function Group({ children, className }: { children: ReactNode; className?: string }) {
  return <div className={cn("overflow-hidden", TILE, RULES, className)}>{children}</div>;
}

/**
 * A Settings row: title and hint on the left (its icon beside the first line), a control on the right (`REVEAL` on the control shows it only while the
 * row is pointed at or focused). `stack`: the control goes under the text on a
 * narrow screen, lined up with it (the unseen second icon keeps the icon's width). `lines`: "one" cuts title and hint with an ellipsis at every size, "any" never cuts them; left out,
 * they are cut on a wide screen and wrap on a narrow one. `muted`: a row that is off. With `onClick` the whole row is
 * pressable and tints like any list row; its text is the button the keyboard and screen readers use (named by `label`),
 * and a press on a button inside the row is that button's own. `open`: the row opens something under it (it says so to
 * screen readers).
 */
export function Row({ title, hint, icon, children, stack, lines, muted, onClick, label, open }: { title: ReactNode; hint?: ReactNode; icon?: ReactNode; children?: ReactNode; stack?: boolean; lines?: "one" | "any"; muted?: boolean; onClick?: () => void; label?: string; open?: boolean }) {
  const cut = lines === "one" ? "truncate" : lines === "any" ? "text-balance" : "sm:truncate";
  const left = (
    <div className="flex min-w-0 items-start gap-3">
      {/* Beside the first line, however long the text runs. */}
      {icon ? <span className="flex h-5 shrink-0 items-center">{icon}</span> : null}
      <div className="flex min-w-0 flex-col gap-0.5">
        <div className={cn("text-sm font-medium leading-5 text-foreground", cut)}>{title}</div>
        {hint ? <div className={cn("text-xs text-muted-foreground", lines === "any" ? "text-pretty" : cut)}>{hint}</div> : null}
      </div>
    </div>
  );
  return (
    <div
      onClick={onClick ? (e) => { if (!(e.target as HTMLElement).closest("button, a, input")) onClick(); } : undefined}
      className={cn("group/row flex min-h-12 items-center justify-between gap-4 px-4 py-2", onClick && ROW_HOVER, stack && "max-sm:flex-col max-sm:items-stretch max-sm:gap-2", muted && "opacity-50")}
    >
      {onClick ? (
        <button type="button" aria-label={label} aria-expanded={open} onClick={onClick} className={cn("-mx-1 -my-1 flex min-w-0 flex-1 cursor-pointer rounded-sm px-1 py-1 text-left", FOCUS)}>
          {left}
        </button>
      ) : (
        left
      )}
      {children ? <div className={cn("flex shrink-0 items-center gap-2", stack && "max-sm:w-full")}>{stack && icon ? <span aria-hidden="true" className="invisible mr-1 sm:hidden">{icon}</span> : null}{children}</div> : null}
    </div>
  );
}

/**
 * Something that folds open and shut under its row. Its height runs to its content's and back (interpolate-size; a
 * browser without it shows and hides it at once), and it fades, 200 ms. It is in the page only while open or folding;
 * `children` is called only then. While it folds shut it keeps what it last showed. It clips while it moves and no
 * longer once its height has finished opening, so a popover inside it (an ⓘ panel) is not cut off at its edge.
 */
export function Fold({ open, id, children }: { open: boolean; id?: string; children: () => ReactNode }) {
  const [mounted, setMounted] = useState(open);
  const [shown, setShown] = useState(open);
  const [settled, setSettled] = useState(open);
  const box = useRef<HTMLDivElement>(null);
  const last = useRef<ReactNode>(null);
  if (open) last.current = children();
  useEffect(() => {
    if (open) {
      setMounted(true);
      return;
    }
    setShown(false);
    setSettled(false);
    const t = setTimeout(() => setMounted(false), 220);
    return () => clearTimeout(t);
  }, [open]);
  // Open, in the page, still shut: its shut height is read first, so the change to open is a change the browser runs.
  useLayoutEffect(() => {
    if (!open || !mounted || shown) return;
    void box.current?.offsetHeight;
    setShown(true);
  }, [open, mounted, shown]);
  // Settled once no height transition of its own runs: at its transitionend, at once when none starts (reduced motion,
  // no interpolate-size), or by a late fallback. An end that leaves one running (a cut-short close, reopened) is not it.
  const moving = () => !!box.current?.getAnimations().some((a) => (a as CSSTransition).transitionProperty === "height");
  useEffect(() => {
    if (!shown || settled) return;
    if (!moving()) return setSettled(true);
    const t = setTimeout(() => setSettled(true), 500);
    return () => clearTimeout(t);
  }, [shown, settled]);
  if (!mounted) return null;
  return (
    <div ref={box} id={id} data-open={shown} data-settled={settled} onTransitionEnd={(e) => { if (shown && e.target === e.currentTarget && e.propertyName === "height" && !moving()) setSettled(true); }} className="h-0 overflow-hidden opacity-0 transition-[height,opacity] duration-200 ease-[cubic-bezier(.2,.8,.2,1)] [interpolate-size:allow-keywords] data-[open=true]:h-auto data-[open=true]:opacity-100 data-[settled=true]:overflow-visible motion-reduce:transition-none">
      {last.current}
    </div>
  );
}

/** "About these numbers": a closed 40 px row (ⓘ, label, chevron) that opens to its paragraphs. One look on every page. */
export function About({ testId, children }: { testId: string; children: ReactNode }) {
  const [open, setOpen] = useState(false);
  return (
    <div className={TILE} data-testid={testId}>
      <button type="button" aria-expanded={open} aria-controls={`${testId}-body`} onClick={() => setOpen((v) => !v)}
        className={cn("flex h-10 w-full items-center gap-2 rounded-xl px-4 text-left text-xs font-medium text-muted-foreground", ROW_HOVER, FOCUS, "hover:text-foreground", open && "rounded-b-none text-foreground")}>
        <Glyph name="info" size={16} className="shrink-0" />
        About these numbers
        <Chevron open={open} className="ml-auto" />
      </button>
      <Fold open={open} id={`${testId}-body`}>{() => <div className="flex flex-col gap-2 border-t border-foreground/[0.07] px-4 py-3 text-xs leading-5 text-muted-foreground">{children}</div>}</Fold>
    </div>
  );
}

// ---- Buttons

export type ButtonVariant = "default" | "primary" | "quiet" | "danger";
// Secondary (default) and danger: a 7 % tint of the text colour with a 6 % ring inside, never an outline. Primary: the
// host's blue, the one filled button of a view.
const TINT = "bg-foreground/[0.07] ring-1 ring-inset ring-foreground/[0.06] hover:bg-foreground/[0.11]";
const BUTTON: Record<ButtonVariant, string> = {
  default: cn(TINT, "text-foreground"),
  // The offset keeps the 1 px focus ring visible against the blue.
  primary: "bg-primary text-primary-foreground hover:bg-primary/90 focus-visible:ring-offset-1 focus-visible:ring-offset-background",
  quiet: "text-muted-foreground hover:bg-state-hover hover:text-foreground",
  // The dark theme's red reads 3.7:1 on the tint (measured): the words take a little of the text colour there, as BLUE_TEXT does.
  danger: cn(TINT, ERROR_TEXT, "[.dark_&]:text-[color-mix(in_oklab,var(--destructive-text,var(--destructive,#ef4444))_65%,var(--foreground))]"),
};
/** 28 px (rows, tables; 36 on a touch phone, 12 px words) or 32 px (cards, headers; 40 on a touch phone, 13 px words). */
export type ButtonSize = 28 | 32;
const SIZE: Record<ButtonSize, string> = {
  28: "h-7 rounded-md text-xs max-md:pointer-coarse:h-9",
  32: "h-8 rounded-md text-sm max-md:pointer-coarse:h-10",
};
/**
 * SmallButton's classes, for an element that must be something else than a <button> (a link that looks like one).
 * One source: SmallButton uses it too.
 */
export function buttonClass(variant: ButtonVariant = "default", size: ButtonSize = 28): string {
  const pad = variant === "quiet" ? (size === 32 ? "px-2.5" : "px-2") : size === 32 ? "px-3" : "px-2.5";
  return cn("relative inline-flex shrink-0 cursor-pointer items-center justify-center gap-1.5 whitespace-nowrap font-medium disabled:pointer-events-none disabled:opacity-50", SIZE[size], pad, BUTTON[variant], INFLATE_BTN, FOCUS);
}
/**
 * The page's button: 28 px by default (36 on a touch phone), `size={32}` in cards and headers. `primary` is the one
 * filled button of a view, `quiet` is muted words that tint under the pointer, `danger` names a destructive action (red
 * words on the tint). `label` names it for screen readers when its words are not enough; `title` may repeat
 * something, never be the only place it is written.
 */
export function SmallButton({ children, onClick, disabled, label, title, variant = "default", size = 28, type = "button" }: { children: ReactNode; onClick?: () => void; disabled?: boolean; label?: string; title?: string; variant?: ButtonVariant; size?: ButtonSize; type?: "button" | "submit" }) {
  return (
    <button
      type={type}
      disabled={disabled}
      onClick={onClick}
      aria-label={label}
      title={title}
      className={buttonClass(variant, size)}
    >
      {children}
    </button>
  );
}

/**
 * A 28 px button with one 14 px glyph (36 px on a touch phone). `label` is required: it names the button for screen
 * readers and is its tooltip.
 */
export function IconButton({ label, onClick, children, disabled }: { label: string; onClick?: () => void; children: ReactNode; disabled?: boolean }) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      disabled={disabled}
      onClick={onClick}
      className={cn(
        "relative inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-md text-muted-foreground hover:bg-state-hover hover:text-foreground disabled:pointer-events-none disabled:opacity-50 max-md:pointer-coarse:size-9",
        INFLATE_BTN,
        FOCUS,
      )}
    >
      {children}
    </button>
  );
}

/** Refresh (read again): an icon that turns while `busy`. Never disabled: that would drop the keyboard focus. */
export function RefreshButton({ label = "Refresh", busy, onClick }: { label?: string; busy?: boolean; onClick: () => void }) {
  return <IconButton label={label} onClick={() => { if (!busy) onClick(); }}><Glyph name={busy ? "spin" : "refresh"} /></IconButton>;
}

/** Back to where an opened view came from: a chevron and that place's name ("‹ All loops"). */
export function Back({ children, onClick }: { children: ReactNode; onClick: () => void }) {
  return <button type="button" onClick={onClick} className={cn("-ml-2 self-start", buttonClass("quiet"))}><Glyph name="left" size={12} />{children}</button>;
}

/**
 * ‹ value › in one CONTROL: a month to step through, a limit to raise. An arrow that is `off` keeps the keyboard
 * (aria-disabled: a disabled button drops the focus to the page). `label` names the group; `children`: the value.
 */
export function StepControl({ label, back, next, children }: { label: string; back: Step; next: Step; children: ReactNode }) {
  const arrow = (s: Step, name: "left" | "right") => (
    <button type="button" aria-label={s.label} title={s.label} aria-disabled={s.off} onClick={() => { if (!s.off) s.onClick(); }}
      className={cn(INNER, "w-[26px] text-muted-foreground max-md:pointer-coarse:w-9 max-md:pointer-coarse:before:absolute max-md:pointer-coarse:before:-inset-y-1", s.off ? "opacity-50 aria-disabled:cursor-default" : cn(INFLATE_INNER, "hover:bg-state-hover hover:text-foreground"))}>
      <Glyph name={name} />
    </button>
  );
  return (
    <div role="group" aria-label={label} className={cn(CONTROL, "gap-0.5 p-0.5")}>
      {arrow(back, "left")}
      <span aria-live="polite" className="min-w-6 px-1 text-center tabular-nums">{children}</span>
      {arrow(next, "right")}
    </div>
  );
}
type Step = { label: string; off?: boolean; onClick: () => void };

/** The native Settings switch; its tap area reaches 8 px past it on every side (10 on a touch screen: 36 px). `id`: a `<label htmlFor>` toggles it too. */
export function Switch({ checked, onChange, disabled, label, id }: { checked: boolean; onChange: (v: boolean) => void; disabled?: boolean; label: string; id?: string }) {
  return (
    <button
      id={id}
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={cn(
        "relative inline-flex h-4 w-7 shrink-0 cursor-pointer items-center rounded-full border border-transparent shadow-xs after:absolute after:-inset-2 pointer-coarse:after:-inset-2.5 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
        MOTION,
        checked ? "border-ring bg-primary" : "bg-input",
      )}
    >
      <span className={cn("pointer-events-none block size-3 rounded-full bg-background shadow-sm", MOTION, checked ? "translate-x-[13px]" : "translate-x-px")} />
    </button>
  );
}

// ---- The sliding pill (tabs, segmented controls)

type Spot = { x: number; y: number; w: number; h: number };
/**
 * The pill that slides to the chosen item of a row of buttons. `items` takes each button's element. `spot` is where the
 * chosen one sits inside the row: null until it was measured, and the chosen button then carries the colour itself. It
 * is measured after every render (a label that changes width moves its neighbours) and again when the row or an item
 * changes size. `slides` is false for the first placement, which must not come sliding in from the corner.
 */
function useThumb(index: number) {
  const row = useRef<HTMLDivElement>(null);
  const items = useRef<(HTMLElement | null)[]>([]);
  const [spot, setSpot] = useState<Spot | null>(null);
  const [slides, setSlides] = useState(false);
  const measure = () => {
    const el = items.current[index];
    const next = el && el.offsetWidth ? { x: el.offsetLeft, y: el.offsetTop, w: el.offsetWidth, h: el.offsetHeight } : null;
    setSpot((old) => (old && next && old.x === next.x && old.y === next.y && old.w === next.w && old.h === next.h ? old : next));
  };
  useLayoutEffect(measure);
  useEffect(() => {
    if (!row.current || typeof ResizeObserver !== "function") return;
    // The row and every item: a font that loads late changes the items' widths without changing the row's.
    const seen = new ResizeObserver(measure);
    seen.observe(row.current);
    for (const el of items.current) if (el) seen.observe(el);
    return () => seen.disconnect();
  }, [index]);
  const placed = spot !== null;
  useEffect(() => {
    if (!placed) return;
    const f = requestAnimationFrame(() => setSlides(true));
    return () => cancelAnimationFrame(f);
  }, [placed]);
  // The chosen item stays in sight in a strip that scrolls sideways (also when it is picked elsewhere).
  useEffect(() => {
    const item = items.current[index];
    const box = row.current;
    if (!item || !box || box.scrollWidth <= box.clientWidth) return;
    const b = box.getBoundingClientRect();
    const r = item.getBoundingClientRect();
    const dx = r.left < b.left + 2 ? r.left - b.left - 2 : r.right > b.right - 2 ? r.right - b.right + 2 : 0;
    const still = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (dx) box.scrollBy({ left: dx, behavior: still ? "auto" : "smooth" });
  }, [index]);
  return { row, items, spot, slides };
}
function Thumb({ spot, slides, className }: { spot: Spot | null; slides: boolean; className: string }) {
  if (!spot) return null;
  return (
    <span
      aria-hidden="true"
      className={cn("pointer-events-none absolute left-0 top-0", slides && "transition-[transform,width,height] duration-200 ease-out motion-reduce:transition-none", className)}
      style={{ width: spot.w, height: spot.h, transform: `translate(${spot.x}px, ${spot.y}px)` }}
    />
  );
}
/** Arrow keys over a row of choices: move and choose the next item. Home and End go to the ends. */
function stepChoice<T extends string>(e: ReactKeyboardEvent, i: number, list: { id: T }[], onChange: (v: T) => void, items: RefObject<(HTMLElement | null)[]>) {
  const n = list.length;
  const next = e.key === "Home" ? 0 : e.key === "End" ? n - 1 : e.key === "ArrowRight" || e.key === "ArrowDown" ? (i + 1) % n : e.key === "ArrowLeft" || e.key === "ArrowUp" ? (i - 1 + n) % n : null;
  if (next === null) return;
  e.preventDefault();
  onChange(list[next]!.id);
  items.current[next]?.focus();
}
/** A strip that scrolls sideways: a 24 px fade at its right edge while more of it is out of sight there. */
function useFade(ref: RefObject<HTMLElement | null>): string {
  const [more, setMore] = useState(false);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const f = () => setMore(el.scrollLeft + el.clientWidth < el.scrollWidth - 1);
    f();
    el.addEventListener("scroll", f, { passive: true });
    const seen = typeof ResizeObserver === "function" ? new ResizeObserver(f) : null;
    seen?.observe(el);
    return () => {
      el.removeEventListener("scroll", f);
      seen?.disconnect();
    };
  }, [ref]);
  return more ? "[mask-image:linear-gradient(to_right,#000_calc(100%-24px),transparent)]" : "";
}

/** A count after a tab's name ("Loops 26"): muted, ink when its tab is chosen, blue when `accent` (new items to look at). None for 0. */
export function TabCount({ n, accent = false, selected = false }: { n: number | null | undefined; accent?: boolean; selected?: boolean }) {
  if (!n) return null;
  return <span className={cn("ml-1.5 tabular-nums", accent && !selected ? cn("font-medium", BLUE_TEXT) : selected ? "font-medium text-foreground" : "text-muted-foreground")}>{n}</span>;
}

/**
 * Page tabs, the Settings > Agents tab bar: 13 px tabs over a hairline; the --accent pill slides to the chosen tab. One
 * tab stop: the arrow keys, Home and End move and choose. On a narrow screen the tabs pack tighter; tabs that still do
 * not fit scroll sideways under a fade. `id` names the bar; the content goes in a `TabPanel` with the same `id`.
 * `action`: the page's one action at the right end, as tall as a tab; on a narrow screen only its icon shows (`open`: whether
 * what it opens is open). `bare`: a
 * filter over a list, without the page's rule and gap.
 */
export function Tabs<T extends string>({ value, tabs, onChange, label, id, testId, action, bare }: { value: T; tabs: { id: T; label: ReactNode }[]; onChange: (v: T) => void; label: string; id: string; testId?: string; action?: { label: string; icon?: GlyphName; open?: boolean; onClick: () => void }; bare?: boolean }) {
  const thumb = useThumb(tabs.findIndex((t) => t.id === value));
  const fade = useFade(thumb.row);
  return (
    <div className={cn("flex items-start gap-2", !bare && "mb-6 border-b border-border")}>
    <div ref={thumb.row} role="tablist" aria-label={label} data-testid={testId} className={cn("relative flex min-w-0 flex-1 flex-nowrap gap-1 overflow-x-auto pb-2 [scrollbar-width:none] max-sm:gap-0.5", fade)}>
      <Thumb spot={thumb.spot} slides={thumb.slides} className="rounded-md bg-accent" />
      {tabs.map((t, i) => {
        const on = value === t.id;
        return (
          <button
            key={t.id}
            ref={(el) => {
              thumb.items.current[i] = el;
            }}
            id={`${id}-tab-${t.id}`}
            type="button"
            role="tab"
            aria-selected={on}
            aria-controls={on ? `${id}-panel` : undefined}
            tabIndex={on ? 0 : -1}
            onClick={() => onChange(t.id)}
            onKeyDown={(e) => stepChoice(e, i, tabs, onChange, thumb.items)}
            className={cn("relative cursor-pointer whitespace-nowrap rounded-md px-2.5 py-1 text-sm max-sm:px-1.5 max-md:pointer-coarse:min-h-9", MOTION, FOCUS, on ? cn("text-foreground", !thumb.spot && "bg-accent") : "text-muted-foreground hover:bg-accent hover:text-foreground")}
          >
            {t.label}
          </button>
        );
      })}
    </div>
    {action ? (
      <button type="button" title={action.label} aria-expanded={action.open} onClick={action.onClick} className={cn(buttonClass(), "max-md:pointer-coarse:min-w-9")}>
        <Glyph name={action.icon ?? "plus"} />
        <span className="max-sm:sr-only">{action.label}</span>
      </button>
    ) : null}
    </div>
  );
}
/** The content of the chosen tab of the `Tabs` with the same `id`. */
export function TabPanel({ id, value, children, className }: { id: string; value: string; children: ReactNode; className?: string }) {
  return (
    <div role="tabpanel" id={`${id}-panel`} aria-labelledby={`${id}-tab-${value}`} className={className}>
      {children}
    </div>
  );
}

/**
 * Segmented control: a CONTROL shell with 26 px items inset 2 px (34 px on a touch phone); the chosen item's background
 * slides to it. One tab stop: arrow keys, Home and End move and choose. Too many choices for the width scroll sideways
 * (the chosen one kept in view); with `wrap` they go onto a second line instead. One look everywhere, also over a list.
 * The other items grow a little under the pointer; the chosen one stays still.
 * `className`: where it stands in its row (order, margin), never its size.
 */
export function Segmented<T extends string>({ value, options, onChange, label, wrap, className }: { value: T; options: { id: T; label: ReactNode; title?: string }[]; onChange: (v: T) => void; label: string; wrap?: boolean; className?: string }) {
  const index = options.findIndex((o) => o.id === value);
  const thumb = useThumb(index);
  // The filled track: a 5 % tint with a 6 % ring, 28 px items inset 2 px; the chosen one is raised (the composer's
  // surface and a small shadow).
  const track = "inline-flex shrink-0 items-center rounded-lg bg-foreground/[0.05] p-0.5 text-xs font-medium text-foreground ring-1 ring-inset ring-foreground/[0.06]";
  const shell = wrap ? cn(track, "min-h-8 flex-wrap max-md:pointer-coarse:min-h-10") : cn(track, "h-8 overflow-x-auto [scrollbar-width:none] max-md:pointer-coarse:h-10");
  const chosen = "bg-[var(--composer)] shadow-[0_1px_2px_#00000040]";
  const fade = useFade(thumb.row);
  return (
    <div ref={thumb.row} role="radiogroup" aria-label={label} className={cn(shell, "relative max-w-full gap-0.5", !wrap && fade, className)}>
      <Thumb spot={thumb.spot} slides={thumb.slides} className={cn("rounded-md", chosen)} />
      {options.map((o, i) => {
        const on = value === o.id;
        return (
          <button
            key={o.id}
            ref={(el) => {
              thumb.items.current[i] = el;
            }}
            type="button"
            role="radio"
            aria-checked={on}
            // With nothing chosen (a custom value) the first item takes the tab stop.
            tabIndex={on || (index < 0 && i === 0) ? 0 : -1}
            title={o.title}
            onClick={() => onChange(o.id)}
            onKeyDown={(e) => stepChoice(e, i, options, onChange, thumb.items)}
            className={cn("relative inline-flex h-7 shrink-0 cursor-pointer items-center justify-center gap-1.5 whitespace-nowrap rounded-md px-2 max-md:pointer-coarse:h-9", FOCUS, on ? cn(MOTION, "text-foreground", !thumb.spot && chosen) : cn(INFLATE_INNER, "text-muted-foreground hover:bg-state-hover/60 hover:text-foreground"))}
          >
            {o.label}
          </button>
        );
      })}
    </div>
  );
}

// ---- Select

/**
 * One choice of a Select: `detail` is muted words on its right in the menu (a count, a tool's @name). Folding (only a
 * menu that groups chats under topics): `fold` puts a chevron on the row, `onFold` flips it (the caller leaves a closed
 * group's rows out of `options`), `parent` is the id of the row a child belongs to (indented; ArrowLeft goes back to it).
 */
export type SelectOption<T extends string> = { id: T; label: string; icon?: ReactNode; title?: string; detail?: ReactNode; parent?: T; fold?: "open" | "closed"; onFold?: () => void };

/**
 * The native Settings dropdown: a CONTROL trigger (w-[10.5rem] unless `className` gives a width), its menu 4 px under it
 * with a check on the chosen item, the keyboard of the app's own selects (arrows, Home, End, Enter, Space, Escape; Tab
 * closes), focus stays on the trigger. The menu is drawn over the whole window (useHang): no card cuts it, it follows
 * its trigger when anything scrolls and flips above it when there is no room below. `quiet`: no border, muted words as
 * wide as they are (a list's own options). `align`: the trigger edge the menu lines up on. `placeholder`: what the
 * trigger says while no option is the value (a menu that adds); such a menu has no checks.
 */
export function Select<T extends string>({ value, options, onChange, label, className, quiet, align = "start", placeholder, disabled }: { value: T; options: SelectOption<T>[]; onChange: (v: T) => void; label: string; className?: string; quiet?: boolean; align?: "start" | "end"; placeholder?: ReactNode; disabled?: boolean }) {
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  const root = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const listId = useId();
  const index = options.findIndex((o) => o.id === value);
  const selected = Math.max(0, index);
  const close = (focus = true) => {
    setOpen(false);
    if (focus) button.current?.focus();
  };
  const choose = (i: number) => {
    const o = options[i];
    if (o) onChange(o.id);
    close();
  };
  useEffect(() => {
    if (!open) return;
    // The list is drawn outside the page: a press in it is not a press away.
    const away = (e: MouseEvent) => {
      const t = e.target as Node;
      if (!root.current?.contains(t) && !list.current?.contains(t)) setOpen(false);
    };
    document.addEventListener("mousedown", away);
    return () => document.removeEventListener("mousedown", away);
  }, [open]);
  const openList = () => {
    setActive(selected);
    setOpen(true);
  };
  const onKey = (e: ReactKeyboardEvent) => {
    if (!open) {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        openList();
      }
      return;
    }
    const n = options.length;
    const keys: Record<string, () => void> = {
      ArrowDown: () => setActive((i) => (i + 1) % n),
      ArrowUp: () => setActive((i) => (i - 1 + n) % n),
      Home: () => setActive(0),
      End: () => setActive(n - 1),
      Enter: () => choose(active),
      " ": () => choose(active),
      ArrowRight: () => {
        if (options[active]?.fold === "closed") options[active].onFold?.();
      },
      ArrowLeft: () => {
        const o = options[active];
        if (o?.fold === "open") o.onFold?.();
        else if (o?.parent) setActive(Math.max(0, options.findIndex((p) => p.id === o.parent)));
      },
      Escape: () => {
        e.stopPropagation();
        close();
      },
    };
    if (keys[e.key]) {
      e.preventDefault();
      keys[e.key]!();
    } else if (e.key === "Tab") setOpen(false);
  };
  const cur = index >= 0 || placeholder === undefined ? options[selected] : undefined;
  return (
    <div ref={root} className={cn("relative shrink-0", className ?? (quiet ? "min-w-0 max-w-full" : "w-[10.5rem]"))} onKeyDown={onKey}>
      <button
        ref={button}
        type="button"
        role="combobox"
        aria-label={label}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={open ? listId : undefined}
        aria-activedescendant={open ? `${listId}-${active}` : undefined}
        data-state={open ? "open" : "closed"}
        title={cur?.title}
        disabled={disabled}
        onClick={() => (open ? close(false) : openList())}
        className={cn(
          quiet
            ? cn("relative inline-flex h-7 max-w-full cursor-pointer items-center gap-1 rounded-md pl-2 pr-1.5 text-xs text-muted-foreground hover:text-foreground data-[state=open]:text-foreground max-md:pointer-coarse:h-9", INFLATE_BTN)
            : cn(CONTROL, "relative w-full cursor-pointer justify-between gap-2 pl-3 pr-2", INFLATE_CARD),
          FOCUS,
          "hover:bg-state-hover data-[state=open]:bg-state-active disabled:pointer-events-none disabled:opacity-50",
        )}
      >
        <span className="flex min-w-0 items-center gap-2">
          {cur ? (
            <>
              {cur.icon}
              <span className="truncate">{cur.label}</span>
            </>
          ) : (
            placeholder
          )}
        </span>
        <Glyph name="down" size={quiet ? 12 : 14} className={cn(!quiet && "text-muted-foreground", TURN, open && "rotate-180")} />
      </button>
      {open ? <Menu id={listId} label={label} options={options} value={index >= 0 ? value : undefined} active={active} setActive={setActive} choose={choose} anchor={button} list={list} align={align} /> : null}
    </div>
  );
}

/** The list under a Select: Cloudroom's own menu (rounded-md, p-1, shadow-md), 26 px rows (36 on a touch phone). */
function Menu<T extends string>({ id, label, options, value, active, setActive, choose, anchor, list, align }: { id: string; label: string; options: SelectOption<T>[]; value?: T; active: number; setActive: (i: number) => void; choose: (i: number) => void; anchor: RefObject<HTMLButtonElement | null>; list: RefObject<HTMLUListElement | null>; align: "start" | "end" }) {
  const portal = usePortalRoot();
  const folds = options.some((o) => o.fold);
  const hang = useHang(true, anchor, list, { align, full: () => list.current?.scrollHeight ?? 0 });
  // The keyboard's row stays in sight in a list taller than the menu (and the chosen one is in sight on opening).
  useEffect(() => {
    if (hang) document.getElementById(`${id}-${active}`)?.scrollIntoView({ block: "nearest" });
  }, [hang !== null, active, id]);
  return createPortal(
    <ul
      ref={list}
      id={id}
      role="listbox"
      aria-label={label}
      {...portal}
      style={hangStyle(hang)}
      // A folding menu keeps one width while topics open and shut; long chat names truncate instead of widening it.
      // The host menu's look (Cloudroom's + menu): its surface, 7 % edge and shadow.
      className={cn("flex max-h-72 flex-col overflow-y-auto rounded-md border border-[var(--menu-border,var(--border))] bg-[var(--menu-surface,var(--popover))] p-1 text-popover-foreground shadow-[var(--shadow-menu,0_4px_6px_-1px_#0000001a)]", folds ? "w-64 max-w-[calc(100vw-1rem)]" : "w-max", hangIn(hang))}
    >
      {options.map((o, i) => (
        <li
          key={o.id}
          id={`${id}-${i}`}
          role="option"
          aria-selected={o.id === value}
          title={o.title}
          onMouseEnter={() => setActive(i)}
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => choose(i)}
          // shrink-0: in a list taller than the menu, the rows keep their height instead of squeezing to fit.
          // 26 px like the native menus' rows (12 px text, 5 px above and below); 36 on a touch phone.
          className={cn("flex h-[1.625rem] shrink-0 cursor-pointer select-none items-center justify-between gap-2 whitespace-nowrap rounded-sm px-2 text-xs text-foreground max-md:pointer-coarse:h-9", MOTION, "active:bg-state-active", i === active && "bg-state-hover")}
        >
          <span className="flex min-w-0 items-center gap-2">
            {o.fold ? (
              <button
                type="button"
                tabIndex={-1}
                aria-label={`Show chats of ${o.label}`}
                aria-expanded={o.fold === "open"}
                onClick={(e) => {
                  e.stopPropagation();
                  o.onFold?.();
                }}
                className={cn("relative -ml-1 flex size-5 shrink-0 max-md:pointer-coarse:before:absolute max-md:pointer-coarse:before:-inset-2 cursor-pointer items-center justify-center rounded-sm text-muted-foreground hover:bg-state-active hover:text-foreground", MOTION)}
              >
                <Glyph name="right" size={12} className={cn(TURN, o.fold === "open" && "rotate-90")} />
              </button>
            ) : folds ? (
              <span className={cn("-ml-1 shrink-0", o.parent ? "w-9" : "w-5")} />
            ) : null}
            {o.icon}
            <span className="truncate">{o.label}</span>
          </span>
          <span className="flex shrink-0 items-center gap-2">
            {o.detail ? <span className="text-muted-foreground">{o.detail}</span> : null}
            {value !== undefined ? <Glyph name="check" className={cn("text-foreground", o.id === value ? "opacity-100" : "opacity-0")} /> : null}
          </span>
        </li>
      ))}
    </ul>,
    document.body,
  );
}

// ---- Lists and states

/** A list card's first line: a search over the list, with a button that clears it. */
export function SearchRow({ value, onChange, placeholder, label }: { value: string; onChange: (v: string) => void; placeholder: string; label: string }) {
  return (
    <div className={cn("group relative flex h-10 items-center focus-within:bg-state-hover/30 focus-within:ring-1 focus-within:ring-inset focus-within:ring-ring", MOTION)}>
      <Glyph name="search" className={cn("pointer-events-none absolute left-4 text-muted-foreground group-focus-within:text-foreground", MOTION)} />
      <input
        type="search"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        aria-label={label}
        className="h-full w-full min-w-0 bg-transparent pl-10 pr-10 text-xs text-foreground outline-none placeholder:text-muted-foreground max-md:pointer-coarse:text-base [&::-webkit-search-cancel-button]:hidden"
      />
      {value ? (
        <span className="absolute right-1.5">
          <IconButton label="Clear search" onClick={() => onChange("")}>
            <Glyph name="x" />
          </IconButton>
        </span>
      ) : null}
    </div>
  );
}

/** What a card says in place of its rows: one sentence and the next step, left-aligned. Always inside the card. */
export function Empty({ children, action }: { children: ReactNode; action?: ReactNode }) {
  return (
    <div className="flex min-h-16 flex-col items-start justify-center gap-2 px-4 py-4 text-left text-sm text-muted-foreground">
      {children}
      {action}
    </div>
  );
}

/**
 * Rows that stand in for rows still loading, in the card where they will be. `kind`: "account" (56 px: a mark, two
 * lines, a meter on the right), "row" (a 48 px Settings row: two lines), "line" (a 32 px table row: one line and a figure).
 * `bare`: no card of its own (inside a card that has one).
 */
export function SkeletonGroup({ rows = 2, label = "Loading", kind = "account", bare }: { rows?: number; label?: string; kind?: "account" | "row" | "line"; bare?: boolean }) {
  const pulse = "animate-pulse rounded-sm motion-reduce:animate-none";
  return (
    <div role="status" aria-label={label} className={cn(!bare && cn("overflow-hidden", TILE), RULES)}>
      {Array.from({ length: rows }, (_, i) =>
        kind === "line" ? (
          <div key={i} className="flex h-8 items-center justify-between gap-4 px-4">
            <span className={cn("h-2.5 w-40 bg-muted", pulse)} />
            <span className={cn("h-2.5 w-10 bg-muted/70", pulse)} />
          </div>
        ) : kind === "row" ? (
          <div key={i} className="flex min-h-12 flex-col justify-center gap-1.5 px-4 py-2">
            <span className={cn("h-3 w-32 bg-muted", pulse)} />
            <span className={cn("h-2.5 w-56 max-w-full bg-muted/70", pulse)} />
          </div>
        ) : (
          <div key={i} className="flex h-14 items-center gap-3 py-2.5 pl-3.5 pr-2">
            <span className={cn("size-4 shrink-0 rounded-full bg-muted", pulse)} />
            <span className="flex min-w-0 flex-1 flex-col gap-1.5">
              <span className={cn("h-3 w-24 bg-muted", pulse)} />
              <span className={cn("h-2.5 w-40 bg-muted/70", pulse)} />
            </span>
            <span className={cn("mr-9 hidden h-2.5 w-44 bg-muted/70 sm:block", pulse)} />
          </div>
        ),
      )}
    </div>
  );
}

/** The last row of a list whose rows come a page at a time: one wide button. Word it "Show N more · M left". */
export function MoreRow({ children, onClick }: { children: ReactNode; onClick: () => void }) {
  return (
    <button type="button" onClick={onClick} className={cn("flex h-9 w-full items-center justify-center gap-1.5 text-xs text-muted-foreground hover:text-foreground max-md:pointer-coarse:h-10", ROW_HOVER, FOCUS)}>
      {children}
    </button>
  );
}

/**
 * One filled line that says what just happened, with its buttons; the buttons that do not fit beside the text go
 * under it. Screen readers hear it: `role="status"`, or `role="alert"` for `tone="error"` (the text in the error colour).
 * `accent`: a result worth noticing (a blue ring).
 */
export function Notice({ children, actions, tone = "info" }: { children: ReactNode; actions?: ReactNode; tone?: "info" | "accent" | "error" }) {
  return (
    <div
      role={tone === "error" ? "alert" : "status"}
      className={cn(
        "flex min-h-10 flex-wrap items-center gap-2 rounded-lg px-4 py-2 text-xs ring-1 ring-inset",
        ENTER,
        tone === "error"
          ? cn(ERROR_TEXT, "bg-[color-mix(in_oklab,var(--destructive,#ef4444)_7%,transparent)] ring-[color-mix(in_oklab,var(--destructive-text,#ef4444)_25%,transparent)]")
          : tone === "accent"
            ? "bg-primary/[0.06] text-foreground ring-primary/40"
            : "bg-foreground/[0.045] text-foreground ring-foreground/[0.06]",
      )}
    >
      <span className="min-w-0 flex-auto">{children}</span>
      {actions ? <span className="flex shrink-0 items-center gap-2">{actions}</span> : null}
    </div>
  );
}

/** A failed write or field, next to the control that failed: the error colour, never cut, heard at once. */
export const ErrorLine = ({ children }: { children: ReactNode }) => <p role="alert" className={cn("text-xs [overflow-wrap:anywhere]", ERROR_TEXT)}>{children}</p>;

/** Something that could not be read: what, and that it is read again ("Couldn't read the stats. Trying again in a minute."), with Try again. */
export function LoadError({ text, retry }: { text: ReactNode; retry: () => void }) {
  return <Notice tone="error" actions={<SmallButton onClick={retry}>Try again</SmallButton>}>{text}</Notice>;
}

/** Label and value rows in one card. */
export function Facts({ items }: { items: [string, ReactNode][] }) {
  return (
    <dl className={cn("overflow-hidden", TILE, RULES)}>
      {items.map(([k, v]) => (
        <div key={k} className="grid min-h-9 grid-cols-[7rem_minmax(0,1fr)] items-center gap-3 px-4 text-xs">
          <dt className="text-muted-foreground">{k}</dt>
          <dd className="min-w-0 py-2 text-pretty break-words text-foreground">{v}</dd>
        </div>
      ))}
    </dl>
  );
}

/** A badge's meaning: neutral, on (blue: on, chosen, running), needs (amber: the user must act), failed (red). Done is a Dot, not a badge. */
export type Tone = "neutral" | "on" | "needs" | "failed";
const TONE: Record<Tone, string> = { neutral: "bg-foreground/[0.07] text-muted-foreground", on: BLUE_BADGE, needs: NEEDS_BADGE, failed: FAILED_BADGE };
/** A small state label (BADGE): its words on its own tint. */
export function Pill({ tone = "neutral", children, title }: { tone?: Tone; children: ReactNode; title?: string }) {
  return <span title={title} className={cn(BADGE, TONE[tone])}>{children}</span>;
}

/** A 6 px state dot beside its word: "Done", "Running", "Needs you", "Failed", "Off", or `children` when they say it better. */
export function Dot({ state, children, className }: { state: State; children?: ReactNode; className?: string }) {
  return (
    <span className={cn("inline-flex items-center gap-1.5 whitespace-nowrap text-xs text-foreground", className)}>
      <i aria-hidden="true" className="size-1.5 shrink-0 rounded-full" style={{ background: STATE_COLOR[state] }} />
      {children ?? STATE_WORD[state]}
    </span>
  );
}

/** A needs-you count: a filled amber pill (never a solid red one). `label` is what screen readers hear ("2 need you"). */
export function Count({ n, label }: { n: number; label?: string }) {
  return (
    <span role={label ? "img" : undefined} aria-label={label} className={cn(BADGE, "min-w-5 justify-center", NEEDS_BADGE)}>
      {num(n)}
    </span>
  );
}

/** The title of the "Needs you" Section: the words, its "?" when it has one, the amber count (as many as its rows). */
export const needsTitle = (n: number, tip?: ReactNode) => <span className="inline-flex items-center gap-2">{tip ? tipped("Needs you", tip) : "Needs you"}<Count n={n} /></span>;

// ---- Figures

/** The one hint of a chart: "Point at a bar to read it", "Tap a bar to read it" on touch. `what`: "a day" for a calendar's cells, "the line" for a line. */
export function ReadHint({ what = "a bar" }: { what?: string }) {
  return <span className="text-xs text-muted-foreground"><span className="pointer-coarse:hidden">Point at</span><span className="hidden pointer-coarse:inline">Tap</span> {what} to read it</span>;
}

/**
 * A stat card: a label, a figure, a muted note. As a button it filters the view under it, and inflates under the
 * pointer; read-only it gets the quiet read tint. A number gets its thousands separators. `dense`: three across on a
 * phone, so less padding at the sides. A `label` that is not text (a title with its "?" tip, a sparkline) sits in a row.
 */
export function Stat({ label, value, note, active, dense, onClick, testId }: { label: ReactNode; value: ReactNode; note?: ReactNode; active?: boolean; dense?: boolean; onClick?: () => void; testId?: string }) {
  const text = typeof value === "number" ? num(value) : value;
  const body = (
    <>
      {typeof label === "string" ? <span className="truncate text-xs text-muted-foreground">{label}</span> : <span className="flex min-w-0 items-center gap-2 text-xs text-muted-foreground">{label}</span>}
      {/* A figure that changes fades in, so a new period does not just swap the digits. */}
      {/* The chosen card's figure is blue (BLUE_TEXT: as before in the dark theme, a little darker in the light one). */}
      <strong key={typeof text === "string" ? text : undefined} data-testid={testId} className={cn("truncate text-lg font-semibold leading-6 tabular-nums animate-in fade-in-50 [--tw-animation-duration:300ms] motion-reduce:animate-none", active ? BLUE_TEXT : "text-foreground")}>{text}</strong>
      {note ? <span className="line-clamp-2 text-xs text-muted-foreground">{note}</span> : null}
    </>
  );
  // A filled card; the chosen one (a filter that is on) has a blue ring and a blue figure.
  const box = cn("flex min-w-0 flex-col gap-0.5 rounded-xl px-4 py-3.5 text-left ring-1 ring-inset", dense && "max-sm:px-3", active ? "bg-primary/[0.06] ring-primary/60" : "bg-foreground/[0.045] ring-foreground/[0.06]");
  return onClick ? (
    <button type="button" aria-pressed={!!active} onClick={onClick} className={cn(box, "relative cursor-pointer", INFLATE_CARD, FOCUS, active ? "hover:bg-primary/[0.1]" : "hover:bg-foreground/[0.07] hover:ring-foreground/[0.09]")}>
      {body}
    </button>
  ) : (
    <div className={box}>{body}</div>
  );
}
/** Stat cards side by side: two across on a phone, `count` across from sm (2, 3 or 4). */
export function Stats({ children, count }: { children: ReactNode; count: number }) {
  return <div className={cn("grid grid-cols-2 gap-2", count === 4 ? "sm:grid-cols-4" : count === 3 ? "sm:grid-cols-3" : "")}>{children}</div>;
}

/** False while a bar is first drawn, so it grows from nothing to its length (with GROW) instead of just being there. */
export function useGrown(): boolean {
  const [grown, setGrown] = useState(false);
  useEffect(() => {
    const f = requestAnimationFrame(() => setGrown(true));
    return () => cancelAnimationFrame(f);
  }, []);
  return grown;
}

// ---- Cells of a period (Memory's hours and days, Usage's calendar)

/**
 * The fills of the five heat levels: empty (7 % of the text colour), then four steps of the chart ink (DATA_INK, never
 * the action blue). Full-strength text reads at 4.5:1 or more on every step in both themes, and muted labels on the
 * empty one.
 */
export const HEAT = ["bg-foreground/[0.07]", "bg-[color-mix(in_oklab,var(--timeline-accent,#7f9cc4)_18%,transparent)]", "bg-[color-mix(in_oklab,var(--timeline-accent,#7f9cc4)_27%,transparent)]", "bg-[color-mix(in_oklab,var(--timeline-accent,#7f9cc4)_36%,transparent)]", "bg-[color-mix(in_oklab,var(--timeline-accent,#7f9cc4)_45%,transparent)]"] as const;
/** 0 for nothing, else 1 to 4 by the share of the biggest value. */
export const heatLevel = (v: number, max: number) => (v <= 0 || max <= 0 ? 0 : Math.min(4, 1 + Math.floor((v / max) * 3.999)));
/** The Less ... More key of the cells. */
export function HeatScale({ label = "Less to more" }: { label?: string }) {
  return (
    <div className="flex items-center gap-1 text-xs text-muted-foreground" role="img" aria-label={label}>
      <span className="mr-1" aria-hidden="true">Less</span>
      {HEAT.map((c) => <i key={c} aria-hidden="true" className={cn("size-2.5 rounded-[3px]", c)} />)}
      <span className="ml-1" aria-hidden="true">More</span>
    </div>
  );
}
/**
 * One cell of a period: its label at the top left, its figure at the bottom right, its fill by `level` (0 to 4).
 * `off`: outside the period or still ahead; it shows only its label and cannot be pressed. `selected`: the cell the
 * view is cut to, ringed in the page's blue. `today`: a small blue dot. `center`: on a narrow screen the label and the
 * figure are centred and the figure is 11 px (a month's narrow days). `ariaLabel` names it in full for screen readers.
 */
export function HeatCell({ label, value, short, level, selected, off, today, center, onClick, onKeyDown, title, ariaLabel }: { label: ReactNode; value: string; /** Shown instead of `value` on a narrow screen, where a long figure would be cut. */ short?: string; level: number; selected?: boolean; off?: boolean; today?: boolean; center?: boolean; onClick?: () => void; onKeyDown?: (e: ReactKeyboardEvent) => void; title?: string; ariaLabel?: string }) {
  if (off) {
    return (
      <div aria-label={ariaLabel} className={cn("flex h-10 min-w-0 flex-col rounded bg-foreground/[0.03] px-2 py-1 max-sm:px-1.5", center && "max-sm:items-center max-sm:px-0")}>
        <span className="text-xs leading-4 text-muted-foreground">{label}</span>
      </div>
    );
  }
  return (
    <button
      type="button"
      title={title}
      aria-label={ariaLabel}
      aria-pressed={!!selected}
      aria-current={today ? "date" : undefined}
      onClick={onClick}
      onKeyDown={onKeyDown}
      className={cn(
        "relative flex h-10 min-w-0 cursor-pointer flex-col justify-between rounded px-2 py-1 text-left max-sm:px-1.5",
        center && "max-sm:items-center max-sm:px-0",
        INFLATE,
        FOCUS,
        HEAT[level] ?? HEAT[0],
        selected && "z-[5] ring-[1.5px] ring-primary after:pointer-events-none after:absolute after:inset-0 after:rounded-[inherit] after:bg-primary/15",
      )}
    >
      <span className={cn("relative text-xs leading-4", selected || today ? "font-semibold text-foreground" : level ? "font-medium text-foreground" : "text-muted-foreground")}>{label}</span>
      {today ? <i aria-hidden="true" className={cn("absolute right-2 top-[7px] size-1.5 rounded-full bg-primary", center && "max-sm:right-1 max-sm:top-1")} /> : null}
      <span className={cn("relative self-end truncate text-xs leading-4 tabular-nums", center && "max-sm:max-w-full max-sm:self-center max-sm:text-[length:calc(var(--text-xs)_-_1px)]", level || selected ? "text-foreground" : "text-muted-foreground")}>{short === undefined ? value : <><span className="max-sm:hidden">{value}</span><span className="sm:hidden">{short}</span></>}</span>
    </button>
  );
}

// ---- Status, undo, confirm, ask (the plugin layer every page shares)

/** HeadCard's colour. `needs`: amber tint and ring, and the bell with its dot. `failed`: a red X and a red-tinted ring, no amber.
 *  The rest are calm (the plain card) with the icon tile tinted in the state's colour: `done` green, only when it really
 *  is done or fine ("Nothing needs you"); `on` blue (running, or a set state like a wake); `off` grey. Left out: calm
 *  with a neutral tile. */
export type HeadTone = "needs" | "failed" | "done" | "on" | "off";
const HEAD_GLYPH: Record<HeadTone | "calm", GlyphName> = { needs: "bell", failed: "x", done: "check", on: "spin", off: "pause", calm: "info" };
const HEAD_TILE: Record<HeadTone | "calm", string> = {
  needs: "bg-[color-mix(in_oklab,var(--warning-text,#f59e0b)_18%,transparent)]",
  failed: "bg-[color-mix(in_oklab,var(--destructive,#ef4444)_16%,transparent)]",
  done: "bg-[color-mix(in_oklab,var(--success,#22c55e)_15%,transparent)]",
  on: "bg-primary/15",
  off: "bg-foreground/[0.08]",
  calm: "bg-foreground/[0.08] text-muted-foreground",
};
// Optical centring: every host glyph's box is centred in its tile, but the triangle's weight sits ~1 px low.
const HEAD_NUDGE: Partial<Record<GlyphName, string>> = { warn: "-translate-y-[0.5px]" };
/** The left edge of a HeadCard row: 14 px to its icon column, then a 10 px gap to the text. A row under a HeadCard that
 *  puts these on itself and a `HeadIcon` first lines its icon and its text up with the card's. */
export const HEAD_PAD = "pl-3.5";
export const HEAD_GAP = "gap-2.5";

/**
 * The 22 px icon tile HeadCard leads with, for rows that must line up with one: the glyph (12 px) optically centred,
 * the tile tinted by `tone` (none: neutral grey). `bare`: no tile, a muted glyph in the same 22 px column (the Loops
 * wake rows' clock).
 */
export function HeadIcon({ tone, icon, bare }: { tone?: HeadTone; icon?: GlyphName; bare?: boolean }) {
  const name = icon ?? HEAD_GLYPH[tone ?? "calm"];
  return (
    <span aria-hidden="true" className={cn("relative grid size-[22px] shrink-0 place-items-center rounded-md", bare ? "text-muted-foreground" : HEAD_TILE[tone ?? "calm"], !bare && tone === "on" && BLUE_TEXT)} style={tone && tone !== "on" && !bare ? { color: STATE_COLOR[tone] } : undefined}>
      <Glyph name={name} size={12} className={HEAD_NUDGE[name]} />
      {/* BellDot draws its own dot. The ring is the amber card's own fill, so it cuts no dark or white halo. */}
      {tone === "needs" && !bare && name !== "bell" ? <i className="absolute -right-0.5 -top-0.5 size-1.5 rounded-full bg-[var(--warning-text,#f59e0b)] ring-2 ring-[color-mix(in_oklab,var(--warning-text,#f59e0b)_9%,var(--background))]" /> : null}
    </span>
  );
}

/**
 * A status tab's notification card, at the top of the tab, and the same card for any icon-plus-sentence header. Shut it
 * is one line, about 40 px: the icon tile, the `lead` ("4 need you"; amber or red with its `tone`), a `tip` ("?") right
 * after it, the muted `tail` clauses ("56 fixes today"), the `time`, `end` controls and a chevron. Tail clauses that do
 * not fit drop whole, last first, never cut mid-word. `sub`: a muted second line (facts); the tile then centres on both
 * lines. `end`: controls on the right, centred on the card (a button, a switch); they stay usable when the card opens.
 * `icon` overrides the tone's own. `children`: 2-4 short lines it shows when opened (200 ms), `action`: at most one
 * quiet button under them. The lead's count must equal the Needs-you list on the same page. `titleId`: the id of its
 * heading, to name the tab's region by.
 */
export function HeadCard({ tone, icon, lead, tip, tail = [], sub, time, end, children, action, titleId, defaultOpen = false }: { tone?: HeadTone; icon?: GlyphName; lead: ReactNode; tip?: ReactNode; tail?: ReactNode[]; sub?: ReactNode; time?: ReactNode; end?: ReactNode; children?: ReactNode; action?: ReactNode; titleId?: string; defaultOpen?: boolean }) {
  const [open, setOpen] = useState(defaultOpen);
  const bodyId = useId();
  const folds = !!children || !!action;
  const needs = tone === "needs", failed = tone === "failed";
  const ink = needs ? NEEDS_TEXT : failed ? RED_INK : "text-foreground";
  return (
    <div className={cn("rounded-xl ring-1 ring-inset", ENTER, needs ? "bg-[color-mix(in_oklab,var(--warning-text,#f59e0b)_9%,var(--background))] ring-[color-mix(in_oklab,var(--warning-text,#f59e0b)_28%,transparent)]" : failed ? "bg-foreground/[0.045] ring-[color-mix(in_oklab,var(--destructive,#ef4444)_38%,transparent)]" : "bg-foreground/[0.045] ring-foreground/[0.06]")}>
      {/* The fold button is the lead, stretched over the whole row (its ::before), so the tip and the end controls can sit
          above it instead of inside it. */}
      <div className={cn("relative flex min-h-10 w-full items-center py-2 pr-3", HEAD_PAD, HEAD_GAP)}>
        <HeadIcon tone={tone} icon={icon} />
        <div className="flex min-w-0 flex-1 flex-col">
          {/* One line with tail clauses: those that wrap onto a second line are cut off by its height, so they drop whole.
              The 8 px above and below (and the row gap that keeps the second line out of them) leave the tip its tap area.
              Without them the lead may wrap (a phone), so a sentence is never cut. */}
          <h2 id={titleId} className={cn("min-w-0 text-sm font-normal leading-5", tail.length ? "-my-2 flex h-9 flex-wrap items-center gap-y-4 overflow-hidden py-2" : "min-h-5")}>
            {/* The lead and its "?" wrap as one, so the tip never drops onto the clipped second line. */}
            <span className={tail.length ? "flex min-w-0 max-w-full items-center" : "contents"}>
              {folds ? (
                <button type="button" aria-expanded={open} aria-controls={open ? bodyId : undefined} onClick={() => setOpen((o) => !o)} className={cn("min-w-0 cursor-pointer text-left font-medium outline-none before:absolute before:inset-0 before:rounded-xl focus-visible:before:ring-1 focus-visible:before:ring-inset focus-visible:before:ring-ring", tail.length > 0 && "truncate", ink)}>
                  {lead}
                </button>
              ) : (
                <span className={cn("min-w-0 font-medium", tail.length > 0 && "truncate", ink)}>{lead}</span>
              )}
              {tip ? <span className="relative z-[1] ml-1.5 inline-flex shrink-0 align-middle">{tip}</span> : null}
            </span>
            {tail.map((t, i) => (
              <span key={i} className="whitespace-nowrap text-muted-foreground">
                {"\u00a0·\u00a0"}
                {t}
              </span>
            ))}
          </h2>
          {sub ? <p className="text-pretty text-xs leading-[18px] text-muted-foreground">{sub}</p> : null}
        </div>
        {/* With controls at its end, a phone keeps the room for the words: the time goes. */}
        {time ? <span className={cn("shrink-0 text-xs text-muted-foreground tabular-nums", !!end && "max-sm:hidden")}>{time}</span> : null}
        {/* -my-1: a 28 px button leaves the card as tall as one without. */}
        {end ? <div className="relative z-[1] -my-1 flex shrink-0 items-center gap-2">{end}</div> : null}
        {folds ? <Chevron open={open} /> : null}
      </div>
      {folds ? (
        <Fold open={open} id={bodyId}>
          {() => (
            <div className={cn("flex flex-col gap-1.5 border-t py-3 pl-[46px] pr-3.5 text-sm leading-5 text-muted-foreground", needs ? "border-[color-mix(in_oklab,var(--warning-text,#f59e0b)_16%,transparent)]" : failed ? "border-[color-mix(in_oklab,var(--destructive,#ef4444)_16%,transparent)]" : "border-foreground/[0.07]")}>
              {children}
              {action ? <div className="pt-1">{action}</div> : null}
            </div>
          )}
        </Fold>
      ) : null}
    </div>
  );
}

/**
 * The "?" by a title: a 16 px round button (40 px to tap on a touch screen) whose tip holds the explaining sentence (descriptions live here, never on
 * the page; live numbers, warnings and choices stay on the page). A mouse resting on it or the keyboard focus opens
 * the tip; a click or tap keeps it open until a second press, Escape or a press elsewhere. The tip hangs under it over
 * the page (it never moves the page). Screen readers hear `children` as the button's description. `label`: its name
 * ("About the quick pass"). `children`: one or two short sentences, inline content only.
 */
export function Tip({ label = "What this means", children }: { label?: string; children: ReactNode }) {
  const [open, setOpen] = useState(false);
  const held = useRef(false);
  const timer = useRef<number | undefined>(undefined);
  const button = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const id = useId();
  const portal = usePortalRoot();
  const hang = useHang(open, button, panel, { align: "start", full: () => panel.current?.offsetHeight ?? 60 });
  const show = (on: boolean) => {
    window.clearTimeout(timer.current);
    if (!on) held.current = false;
    setOpen(on);
  };
  // Leaving the button shuts it a beat later, so the pointer can cross to the tip; a held tip stays.
  const rest = (on: boolean) => (e: { pointerType: string }) => {
    if (e.pointerType !== "mouse") return;
    window.clearTimeout(timer.current);
    if (on) setOpen(true);
    else if (!held.current) timer.current = window.setTimeout(() => setOpen(false), 120);
  };
  useEffect(() => () => window.clearTimeout(timer.current), []);
  useEffect(() => {
    if (!open) return;
    const down = (e: PointerEvent) => {
      if (!button.current?.contains(e.target as Node)) show(false);
    };
    const key = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.stopPropagation();
      show(false);
    };
    document.addEventListener("pointerdown", down, true);
    document.addEventListener("keydown", key, true);
    return () => {
      document.removeEventListener("pointerdown", down, true);
      document.removeEventListener("keydown", key, true);
    };
  }, [open]);
  return (
    <>
      <button
        ref={button}
        type="button"
        aria-label={label}
        aria-describedby={id}
        aria-expanded={open}
        onPointerEnter={rest(true)}
        onPointerLeave={rest(false)}
        onFocus={() => show(true)}
        onBlur={() => show(false)}
        onClick={() => {
          if (open && held.current) return show(false);
          held.current = true;
          setOpen(true);
        }}
        className={cn(
          "relative inline-grid size-4 shrink-0 cursor-help place-items-center rounded-full align-middle text-[11px] font-semibold leading-none before:absolute before:-inset-1 pointer-coarse:before:-inset-3",
          MOTION,
          FOCUS,
          open ? cn("bg-primary/20", BLUE_TEXT) : "bg-foreground/[0.07] text-muted-foreground hover:bg-foreground/[0.14] hover:text-foreground",
        )}
      >
        ?
      </button>
      <span id={id} className="sr-only">{children}</span>
      {open
        ? createPortal(
            <div
              {...portal}
              ref={panel}
              aria-hidden="true"
              onPointerEnter={rest(true)}
              onPointerLeave={rest(false)}
              style={hangStyle(hang)}
              className={cn(hangIn(hang), "w-max max-w-[min(300px,calc(100vw-16px))] text-pretty rounded-lg bg-popover px-2.5 py-2 text-left text-xs font-normal leading-[18px] text-popover-foreground shadow-md ring-1 ring-inset ring-foreground/10 max-sm:max-w-[min(230px,calc(100vw-16px))]")}
            >
              {children}
            </div>,
            document.body,
          )
        : null}
    </>
  );
}

/** A title with its description in a "?" tip: the one place descriptions live (look board 02). */
export const tipped = (title: string, tip: ReactNode) => <span className="inline-flex items-center gap-1.5">{title}<Tip label={`About ${title.toLowerCase()}`}>{tip}</Tip></span>;

const TEXT_LINK = cn("rounded-sm text-xs text-muted-foreground hover:text-foreground max-md:pointer-coarse:-my-3 max-md:pointer-coarse:min-h-10", MOTION, FOCUS);
/** A link inside this plugin: muted words and a chevron ("All 25 loops ›"). Its place: a Section's `actions`, or a line of text. */
export function GoLink({ children, onClick, label }: { children: ReactNode; onClick: () => void; label?: string }) {
  return (
    <button type="button" aria-label={label} onClick={onClick} className={cn("inline-flex shrink-0 cursor-pointer items-center gap-1 whitespace-nowrap", TEXT_LINK)}>
      {children}
      <Glyph name="right" size={12} />
    </button>
  );
}

/**
 * A link to another plugin's page: 12 px grey words, the plugin's `name` in the text colour, and an arrow that nudges
 * 2 px on hover; underlined on hover, the focus ring on focus, never blue at rest. `children`: the words before the name
 * ("of $41.20 total in"; default "Open in"). It opens `/plugins/<plugin>/<panel>/<sub>` in place, the way the plugins
 * already open each other (a history push the app's router follows); a modified or middle click opens it like any link.
 * `panel`: the target's page path, when it is not the plugin id.
 */
export function PluginLink({ plugin, panel = plugin, sub, name, children = "Open in" }: { plugin: string; panel?: string; sub?: string; name: string; children?: ReactNode }) {
  const href = `/plugins/${plugin}/${panel}${sub ? `/${sub}` : ""}`;
  return (
    <a
      href={href}
      onClick={(e) => {
        if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
        e.preventDefault();
        window.history.pushState({}, "", href);
        window.dispatchEvent(new PopStateEvent("popstate"));
      }}
      className={cn("group/pl inline-flex items-center gap-[3px] whitespace-nowrap decoration-foreground/35 underline-offset-[3px] hover:underline", TEXT_LINK)}
    >
      {children}
      <b className="ml-[1px] font-medium text-foreground">{name}</b>
      <span aria-hidden="true" className="transition-transform duration-150 ease-out group-hover/pl:translate-x-0.5 motion-reduce:transition-none">→</span>
    </a>
  );
}

/**
 * Stands in for something the user just closed: one line and Undo, gone after `ms` (held while pointed at or focused,
 * and after a failed Undo so its reason stays). `onUndo` reverses the close on the server; `onGone` drops the row.
 */
export function UndoRow({ text, onUndo, onGone, ms = 8000 }: { text: ReactNode; onUndo: () => Promise<unknown>; onGone: () => void; ms?: number }) {
  const [hold, setHold] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const gone = useRef(onGone);
  gone.current = onGone;
  useEffect(() => {
    if (hold || busy || error) return;
    const t = setTimeout(() => gone.current(), ms);
    return () => clearTimeout(t);
  }, [hold, busy, error, ms]);
  const undo = async () => {
    setBusy(true);
    setError(null);
    try {
      await onUndo();
      gone.current();
    } catch (e) {
      setError(errText(e));
      setBusy(false);
    }
  };
  return (
    <div
      role="status"
      onPointerEnter={() => setHold(true)}
      onPointerLeave={() => setHold(false)}
      onFocus={() => setHold(true)}
      onBlur={() => setHold(false)}
      className={cn("flex min-h-11 flex-wrap items-center gap-x-2.5 gap-y-1 rounded-xl bg-foreground/[0.03] py-1.5 pl-4 pr-2 text-sm text-muted-foreground ring-1 ring-inset ring-foreground/[0.05]", ENTER)}
    >
      <Glyph name="check" size={12} />
      <span className="min-w-0 flex-1 text-pretty [overflow-wrap:anywhere]">{text}</span>
      {error ? <span className={cn("text-xs max-sm:order-last max-sm:basis-full", ERROR_TEXT)}>Couldn't undo: {error}</span> : null}
      <SmallButton disabled={busy} onClick={() => void undo()}>
        {busy ? <Glyph name="spin" size={12} /> : null}Undo
      </SmallButton>
    </div>
  );
}

/**
 * The confirm a risky row opens under itself: `title` ("Restart the server?"), what happens (`detail`: "Stops it for about
 * 10 s"), then [`confirm`] [Cancel]. Focus goes to the confirm button when it opens and back to where it came from when
 * it closes; Escape cancels, except while it runs. `onConfirm` does it: a throw shows "Didn't work: …" and the button
 * offers Try again; success shows `done` and closes after 2.5 s. `meta`: a muted line before it runs (a unit name).
 * `danger`: red words on the tint instead of the blue fill.
 */
export function InlineConfirm({ title, detail, meta, confirm, working = "Working…", done = "Done.", danger, disabled, onConfirm, onClose }: { title: string; detail?: ReactNode; meta?: ReactNode; confirm: string; working?: string; done?: string; danger?: boolean; disabled?: boolean; onConfirm: () => Promise<unknown>; onClose: () => void }) {
  const [state, setState] = useState<"ask" | "busy" | "ok" | "failed">("ask");
  const [error, setError] = useState<string | null>(null);
  const acts = useRef<HTMLDivElement>(null);
  const back = useRef<Element | null>(null);
  const close = useRef(onClose);
  close.current = onClose;
  useEffect(() => {
    back.current = document.activeElement;
    acts.current?.querySelector("button")?.focus();
    return () => {
      if (back.current instanceof HTMLElement) back.current.focus();
    };
  }, []);
  useEffect(() => {
    if (state !== "ok") return;
    const t = setTimeout(() => close.current(), 2500);
    return () => clearTimeout(t);
  }, [state]);
  const run = async () => {
    setState("busy");
    setError(null);
    try {
      await onConfirm();
      setState("ok");
    } catch (e) {
      setState("failed");
      setError(errText(e));
    }
  };
  return (
    <div
      role="dialog"
      aria-label={title}
      onKeyDown={(e) => {
        if (e.key === "Escape" && state !== "busy") {
          e.stopPropagation();
          onClose();
        }
      }}
      className={cn("flex items-end justify-between gap-6 border-t border-foreground/[0.07] bg-foreground/[0.03] px-4 py-3.5 max-sm:flex-col max-sm:items-stretch max-sm:gap-3", ENTER)}
    >
      <div className="flex min-w-0 flex-col gap-1">
        <h3 className="text-sm font-medium leading-5 text-foreground">{title}</h3>
        {detail ? <p className="text-pretty text-xs leading-[18px] text-muted-foreground">{detail}</p> : null}
        <p role="status" className={cn("text-xs leading-[18px]", state === "failed" ? ERROR_TEXT : state === "ask" ? "text-muted-foreground" : "text-foreground")}>
          {state === "busy" ? working : state === "ok" ? done : state === "failed" ? `Didn't work: ${error}` : meta}
        </p>
      </div>
      <div ref={acts} className="flex shrink-0 gap-2">
        <SmallButton variant={danger ? "danger" : "primary"} disabled={disabled || state === "busy" || state === "ok"} onClick={() => void run()}>
          {state === "busy" ? <Glyph name="spin" size={12} /> : null}
          {state === "failed" ? "Try again" : confirm}
        </SmallButton>
        <SmallButton disabled={state === "busy"} onClick={onClose}>{state === "ok" ? "Close" : "Cancel"}</SmallButton>
      </div>
    </div>
  );
}

/** The model chip in an AskBox bar (its `tools`), on the picker's own button: 32 px, the harness mark, the model, a
 *  hairline (`ASK_CHIP_RULE`), the effort in muted words and a 12 px chevron. Opens the plugin's model picker. */
export const ASK_CHIP = cn("inline-flex h-8 min-w-0 shrink cursor-pointer items-center gap-1.5 whitespace-nowrap rounded-md px-2 text-xs font-medium text-foreground hover:bg-state-hover max-md:pointer-coarse:h-10", MOTION, FOCUS);
export const ASK_CHIP_RULE = "h-3 w-px shrink-0 bg-foreground/[0.16]";

/**
 * The "ask an agent" box every built-in agent uses, drawn like Cloudroom's own message box. One bar: the ideas button on
 * the left, then `tools` (the model chip, see ASK_CHIP) and Send on the right; Send is grey until there is text, then
 * the one blue thing in the box. Enter sends, Shift+Enter breaks the line. `size`: "full" (default) at the foot of a
 * tab, on the composer surface; "inline" inside a card. `send`: a word on Send ("Add")
 * when it saves instead of asking; left out, the round arrow. `ideas`: ready questions that hang above a full box (they
 * never move the page) when a mouse rests on it or it is focused empty; picking one fills the box. `hint`: one muted
 * line under the ideas (in the bar when inline). The caller sends (`onSend`) and shows the answers above the box.
 */
export function AskBox({ value, onChange, onSend, placeholder, label, sending, disabled, ideas = [], hint, tools, error, size, send: word }: { value: string; onChange: (v: string) => void; onSend: () => void; placeholder: string; label?: string; sending?: boolean; disabled?: boolean; ideas?: string[]; hint?: ReactNode; tools?: ReactNode; error?: string | null; size?: "full" | "inline"; send?: string }) {
  const [focused, setFocused] = useState(false);
  const [hover, setHover] = useState(false);
  const timer = useRef<number | undefined>(undefined);
  const input = useRef<HTMLTextAreaElement>(null);
  const listId = useId();
  useEffect(() => () => window.clearTimeout(timer.current), []);
  const inline = size === "inline";
  const shown = !inline && (focused || hover) && !value && ideas.length > 0;
  const close = () => {
    window.clearTimeout(timer.current);
    setFocused(false);
    setHover(false);
  };
  const canSend = !!value.trim() && !sending && !disabled;
  const send = () => {
    if (canSend) onSend();
  };
  // A mouse resting on the box opens the ideas after a beat; they shut a beat after it leaves (crossing to them keeps them).
  const rest = (on: boolean) => (e: { pointerType: string }) => {
    if (e.pointerType !== "mouse") return;
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setHover(on), on ? 150 : 250);
  };
  return (
    <div
      className="relative flex flex-col"
      onPointerEnter={rest(true)}
      onPointerLeave={rest(false)}
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget as Node | null)) setFocused(false);
      }}
      onKeyDown={(e) => {
        if (e.key === "Escape" && shown) {
          e.stopPropagation();
          close();
        }
      }}
    >
      <form
        onSubmit={(e) => {
          e.preventDefault();
          send();
        }}
        className={cn(
          "flex flex-col ring-1 ring-inset",
          MOTION,
          inline
            ? "rounded-[10px] bg-background/70 ring-foreground/[0.08] has-[textarea:focus-visible]:ring-ring/60"
            : "rounded-xl bg-[var(--composer)] ring-foreground/[0.07] [box-shadow:var(--shadow-message)] has-[textarea:focus-visible]:ring-ring/50",
        )}
      >
        <textarea
          ref={input}
          rows={1}
          value={value}
          onChange={(e) => {
            onChange(e.target.value);
            if (e.target.value) close();
          }}
          onFocus={() => {
            if (!value) setFocused(true);
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) {
              e.preventDefault();
              send();
            }
          }}
          placeholder={placeholder}
          aria-label={label ?? placeholder}
          className={cn(
            "block w-full resize-none bg-transparent text-foreground outline-none [field-sizing:content] placeholder:text-muted-foreground max-md:pointer-coarse:text-base",
            inline ? "max-h-40 min-h-[30px] px-3 pb-0.5 pt-[7px] text-sm leading-[22px]" : "max-h-60 min-h-9 px-4 pb-1 pt-2 text-sm leading-[22px]",
          )}
        />
        <div className={cn("flex flex-wrap items-center gap-x-2 gap-y-1", inline ? "pb-1.5 pl-3 pr-1.5" : "px-2 pb-2 pt-0.5")}>
          {!inline && ideas.length ? (
            <button
              type="button"
              aria-expanded={shown}
              aria-controls={shown ? listId : undefined}
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => {
                if (shown) close();
                else setFocused(true);
                input.current?.focus();
              }}
              className={cn("inline-flex h-8 shrink-0 cursor-pointer items-center gap-1.5 whitespace-nowrap rounded-md px-2 text-xs text-muted-foreground hover:bg-state-hover hover:text-foreground max-md:pointer-coarse:h-10", MOTION, FOCUS)}
            >
              <Glyph name="sparkle" />
              {ideas.length === 1 ? "1 idea" : `${ideas.length} ideas`}
            </button>
          ) : null}
          {inline && hint ? <span className="min-w-[12rem] flex-1 text-xs text-muted-foreground">{hint}</span> : null}
          <div className="ml-auto flex min-w-0 items-center gap-1">
            {tools}
            <button
              type="submit"
              aria-label={sending ? "Sending" : word ?? "Send"}
              disabled={!canSend}
              className={cn("ml-1 inline-flex h-8 shrink-0 cursor-pointer items-center justify-center bg-primary text-primary-foreground enabled:hover:bg-primary/90 disabled:cursor-not-allowed disabled:bg-foreground/10 disabled:text-foreground/55 max-md:pointer-coarse:h-10", word ? "gap-1.5 rounded-md px-3 text-sm font-medium" : "w-8 rounded-full max-md:pointer-coarse:w-10", MOTION, FOCUS)}
            >
              {sending ? (
                <Glyph name="spin" size={16} />
              ) : word ? (
                word
              ) : (
                <svg viewBox="0 0 24 24" width={16} height={16} fill="none" aria-hidden="true">
                  <path d="M12 19.5V4.5M5.4 11.1 12 4.5l6.6 6.6" stroke="currentColor" strokeWidth={2.7} strokeLinecap="round" strokeLinejoin="round" />
                </svg>
              )}
            </button>
          </div>
        </div>
        {error ? <p role="alert" className={cn("pb-2.5 text-xs", inline ? "px-3" : "px-4", ERROR_TEXT)}>{error}</p> : null}
      </form>
      {shown ? (
        // Hung above the box so opening it never moves the page; mousedown keeps the focus in the box while one is picked.
        <div id={listId} className={cn("absolute inset-x-0 bottom-full z-20 mb-2 flex flex-col rounded-xl bg-[var(--composer)] p-1.5 ring-1 ring-inset ring-foreground/[0.09] [box-shadow:var(--shadow-message)]", ENTER)}>
          {ideas.map((c) => (
            <button
              key={c}
              type="button"
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => {
                onChange(c);
                close();
                input.current?.focus();
              }}
              className={cn("flex min-h-9 w-full cursor-pointer items-center rounded-lg px-2.5 text-left text-sm text-foreground hover:bg-state-hover max-md:pointer-coarse:min-h-11", MOTION, FOCUS)}
            >
              {c}
            </button>
          ))}
          {hint ? <p className="mt-1 border-t border-border px-2.5 pb-1 pt-2.5 text-xs text-muted-foreground">{hint}</p> : null}
        </div>
      ) : null}
    </div>
  );
}
