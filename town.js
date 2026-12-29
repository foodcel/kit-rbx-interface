// A tiny drawing kit for the town: blocks seen from a corner, three flat shades each, painted back to front.
const C = 19, H = 19;
const shade = (hex, k) => "#" + [1, 3, 5].map((i) => Math.max(0, Math.min(255, Math.round(parseInt(hex.slice(i, i + 2), 16) * k))).toString(16).padStart(2, "0")).join("");
function land(ox = 0, oy = 0) {
  const p = (x, y, z = 0) => [ox + (x - y) * C, oy + ((x + y) * C) / 2 - z * H], P = (...q) => q.map((v) => p(...v).map((n) => n.toFixed(1)).join(" ")).join("L");
  const items = [], put = (key, svg) => items.push([key, svg]);
  const face = (d, c) => `<path d="M${d}Z" fill="${c}"/>`;
  const box = (x, y, z, w, d, h, c, key = x + y + (w + d) / 2 + z * 0.01) => put(key,
    face(P([x, y + d, z], [x + w, y + d, z], [x + w, y + d, z + h], [x, y + d, z + h]), shade(c, 0.78)) +
    face(P([x + w, y, z], [x + w, y + d, z], [x + w, y + d, z + h], [x + w, y, z + h]), shade(c, 0.58)) +
    face(P([x, y, z + h], [x + w, y, z + h], [x + w, y + d, z + h], [x, y + d, z + h]), c));
  const line = (key, c, w, dash, ...q) => put(key, `<path d="M${P(...q)}" fill="none" stroke="${c}" stroke-width="${w}"${dash ? ` stroke-dasharray="${dash}"` : ""} stroke-linejoin="round"/>`);
  /** A window on the wall towards us (side 0) or the right wall (side 1). */
  const pane = (key, side, x, y, z, w, h, c) => put(key, face(side ? P([x, y, z], [x, y + w, z], [x, y + w, z + h], [x, y, z + h]) : P([x, y, z], [x + w, y, z], [x + w, y, z + h], [x, y, z + h]), c));
  return { p, box, line, pane, put, draw: () => items.sort((a, b) => a[0] - b[0]).map((i) => i[1]).join("") };
}

// The town: an island for each game, a house for each step of its chats' to-do lists, a fox for each job that runs.
const GRASS = "#6fa35c", SAND = "#d9c48f", FOX = "fox.png", LOOKS = [
  { h: [2.8, 4.4, 2, 5.2, 3.2, 3.8], wall: ["#e9e4d8", "#c9dbe6", "#f0cfb4"], roof: ["#c8553d", "#4f6d7a", "#8a9ba3"] },
  { h: [1.5, 1.9, 1.5, 2.3], wall: ["#c79b74", "#dcb58c", "#b98a63"], roof: ["#8f3029", "#a5382f"] },
  { ground: "#7f8a78", h: [1.6, 2.6, 2, 3.4, 1.4], wall: ["#8b7f72", "#a08a76", "#74757a"], roof: ["#5a4a42", "#6d5a4a"] },
  { h: [1.8, 2.2, 1.6], wall: ["#b9a0d6", "#cbb8e2"], roof: ["#7d5aa8", "#6b4c94"] },
  { h: [2.2, 1.7, 3], wall: ["#e8e2d4", "#cfd8c4"], roof: ["#4f7f9b", "#d19a3f"] },
];
/** The same look for the same name, every day. */
const lookOf = (name) => LOOKS[[...name].reduce((n, c) => (n * 31 + c.charCodeAt(0)) >>> 0, 7) % LOOKS.length];
const fox = (l, x, y, key, job) => { const [a, b] = l.p(x, y); l.put(key, `<g ${job ? `data-do="job:${job.job}" tabindex="0" class="fox" data-key="${job.job}"` : ""}>${job && ui.job === job.job ? `<ellipse cx="${a}" cy="${b}" rx="17" ry="8" fill="none" stroke="#fff" stroke-width="2.5"/>` : ""}<image href="${FOX}" x="${a - 13}" y="${b - 24}" width="26" height="26"/>${job ? `<path class="hit" d="M${a} ${b - 12}h.01"/><title>${esc(job.title)}</title>` : ""}</g>`); };

/** `p`: name, done, all, chats, running, stuck. More than 40 steps: a house stands for several. */
function island(p) {
  const style = lookOf(p.name), each = Math.max(1, Math.ceil(p.all / 40)), plots = p.all ? Math.ceil(p.all / each) : Math.max(2, p.chats), built = p.all && p.done < p.all ? Math.floor(p.done / each) : plots;
  const cols = Math.ceil(Math.sqrt(plots * 1.7)), rows = Math.ceil(plots / cols), l = land(), G = 2.3, w = cols * G + 0.9, d = rows * G + 0.9;
  // The first fox builds the next house, the others are in the last ones.
  const where = p.running.slice(0, plots).map((job, i) => [built < plots ? (built - i + plots) % plots : plots - 1 - i, job]), lit = new Set(where.map((x) => x[0])); let spot = null;
  l.box(-0.7, -0.7, -1.1, w + 1.4, d + 1.4, 0.55, SAND, -99); l.box(-0.2, -0.2, -0.55, w + 0.4, d + 0.4, 0.55, style.ground ?? GRASS, -98);
  for (let i = 0; i < plots; i++) {
    const x = 0.7 + (i % cols) * G, y = 0.7 + Math.floor(i / cols) * G, k = x + y + 1.6, h = style.h[(i * 5) % style.h.length];
    if (i < built) {
      l.box(x, y, 0, 1.6, 1.6, h, style.wall[i % style.wall.length], k); l.box(x - 0.1, y - 0.1, h, 1.8, 1.8, 0.28, style.roof[(i * 7) % style.roof.length], k + 0.1);
      for (let z = 0.4; z + 0.5 < h; z += 0.95) for (const q of [0.25, 0.95]) for (const side of [0, 1]) l.pane(k + 0.05, side, side ? x + 1.6 : x + q, side ? y + q : y + 1.6, z, 0.42, 0.5, lit.has(i) ? "#ffd977" : "#2a3b44");
    } else if (lit.has(i)) {
      const t = h + 0.5; l.box(x, y, 0, 1.6, 1.6, t * 0.45, "#b9b4a8", k);
      for (const [a, b] of [[0, 1.6], [1.6, 1.6], [1.6, 0], [0, 0]]) l.line(k + 0.2, "#f0e6cf", 1.6, "", [x + a, y + b, 0], [x + a, y + b, t]);
      for (const z of [t * 0.6, t]) l.line(k + 0.2, "#f0e6cf", 1.6, "", [x, y, z], [x + 1.6, y, z], [x + 1.6, y + 1.6, z], [x, y + 1.6, z], [x, y, z]);
      l.box(x - 0.25, y - 0.25, 0, 0.18, 0.18, t + 1.6, "#f2c14e", k - 1.5); l.box(x - 0.25, y - 0.25, t + 1.6, 2.1, 0.18, 0.18, "#f2c14e", k - 1.4);
    } else l.line(k - 1, "#ffffff70", 1.3, "4 4", [x, y], [x + 1.6, y], [x + 1.6, y + 1.6], [x, y + 1.6], [x, y]);
  }
  for (const [i, job] of where) { const x = 0.7 + (i % cols) * G, y = 0.7 + Math.floor(i / cols) * G; fox(l, x + 1.75, y + 1.9, 500 + x + y, job); if (job.key === p.stuck?.run.key) spot = l.p(x + 1.75, y + 1.9); } // before all houses: no roof takes its click
  if (p.stuck) l.put(1e3, cloud(l.p(w / 2 - 0.6, d / 2 - 0.6, 6.2)));
  const high = Math.max(...style.h) + (p.stuck ? 5 : 2);
  return { svg: l.draw(), spot, box: [l.p(-0.7, d + 0.7)[0], Math.min(l.p(-0.7, -0.7)[1], l.p(1, 1, high)[1]), l.p(w + 0.7, -0.7)[0], l.p(w + 0.7, d + 0.7, -1.1)[1]], foot: l.p(w + 0.7, d + 0.7, -1.1) };
}
/** The PC: 32 batteries for its memory, 16 chimneys for its processor. */
function power(other, studios, cpu) { const l = land(); l.box(-0.7, -0.7, -1.1, 13, 6.6, 0.55, "#8e959b", -99); l.box(-0.2, -0.2, -0.55, 12, 5.6, 0.55, "#a9b0b5", -98);
  for (let i = 0; i < 32; i++) { const x = 0.4 + (i % 8) * 0.85, y = 0.5 + Math.floor(i / 8) * 1.2, c = i < other * 32 ? "#5d666d" : i < (other + studios) * 32 ? "#86b0c2" : null; if (c) l.box(x, y, 0, 0.62, 0.8, 1.1, c); else l.line(x + y, "#33414a", 1.2, "3 3", [x, y], [x + 0.62, y], [x + 0.62, y + 0.8], [x, y + 0.8], [x, y]); }
  for (let i = 0; i < 16; i++) l.box(7.7 + (i % 4) * 0.95, 0.5 + Math.floor(i / 4) * 1.2, 0, 0.6, 0.6, 0.3 + 6 * cpu * [0.9, 0.3, 0.6, 0.2, 0.5, 0.8, 0.25, 0.4, 0.7, 0.2, 0.55, 0.3, 0.45, 0.35, 0.6, 0.15][i], "#dfe4e7");
  return l.draw(); }
/** What waits for his yes, tied up at its island. */
function boat() { const l = land(), box = l.box; box(0, 0, -0.9, 5.4, 1.9, 0.7, "#f2f4f5", 0); box(0.1, 0.2, -0.2, 1.2, 1.5, 1.5, "#f2f4f5", 1); l.pane(1.1, 1, 1.3, 0.5, 0.5, 0.9, 0.5, "#ffd977");
  [["#c8553d", 1.7], ["#4f7f9b", 2.8], ["#d19a3f", 3.9]].forEach(([c, x], i) => { box(x, 0.3, -0.2, 0.95, 1.3, 0.8, c, 2 + i); if (i < 2) box(x, 0.3, 0.6, 0.95, 1.3, 0.8, ["#4f8f5e", "#c8553d"][i], 2.5 + i); });
  l.line(9, "#f2f4f5", 2, "", [0.7, 1, 1.3], [0.7, 1, 3.2]); const [a, b] = l.p(0.7, 1, 3.2); l.put(10, `<path d="M${a} ${b}h26l-7 7 7 7h-26z" fill="#ff8a2a"/>`); return l.draw(); }
function raft(n) { const l = land(); l.box(0, 0, -0.5, 6.4, 1.9, 0.35, "#a9784c", 0); for (let i = 0; i < Math.min(n, 3); i++) fox(l, 1.1 + i * 2.1, 1, 9 + i); return l.draw(); }
const cloud = ([x, y]) => `<g fill="#8fa0aa"><circle cx="${x - 34}" cy="${y}" r="17"/><circle cx="${x - 8}" cy="${y - 10}" r="24"/><circle cx="${x + 24}" cy="${y - 2}" r="19"/><rect x="${x - 50}" y="${y}" width="92" height="17" rx="8.5"/></g><g stroke="#a9c3d1" stroke-width="2" stroke-linecap="round">${[-38, -20, -2, 16, 32].map((q, i) => `<path d="M${x + q} ${y + 26 + (i % 2) * 8}l-5 14M${x + q - 7} ${y + 50 + (i % 2) * 8}l-5 14"/>`).join("")}</g>`;
const WAVES = Array.from({ length: 60 }, (_, i) => `<path d="M${(i * 911) % 1500} ${(i * 577 + (i % 7) * 60) % 1072}h${16 + (i * 13) % 28}" stroke="#20404d" stroke-width="2.4" stroke-linecap="round"/>`).join("");

/** Who lies where: the one that asks beside the free water, the stuck one above its card, the rest by size. */
const SPOTS = { top: [690, 100, 720, 470], left: [70, 490, 620, 370], first: [90, 150, 470, 310], right: [1070, 600, 380, 300], mid: [735, 490, 320, 320] };
/** `k`: how large it is shown. Its words are 12 px at every size, and beside the open job in a small window only names are left. */
function townOf(projects, pc, waiting, card, k) {
  const free = { ...SPOTS }, put = [], take = (p, spot) => { if (p && free[spot]) { put.push([p, free[spot]]); delete free[spot]; return true; } return false; };
  const list = [...projects].sort((a, b) => Number(!!(b.asks || b.stuck)) - Number(!!(a.asks || a.stuck)) || b.running.length - a.running.length || b.last - a.last).slice(0, 5).sort((a, b) => (b.all || b.chats) - (a.all || a.chats));
  const asks = list.find((p) => p.asks), stuck = list.find((p) => p === card?.project && p !== asks) ?? list.find((p) => p.stuck && p !== asks);
  take(asks, "first"); take(stuck, "mid");
  for (const p of list) if (p !== asks && p !== stuck) for (const spot of ["top", "left", "first", "right", "mid"]) if (take(p, spot)) break;
  const px = (n) => +(n / k).toFixed(1), small = k < 0.45, SOFT = "var(--soft)", INK = "var(--ink)", NEED = "var(--need)", BOLD = 'font-weight="600"';
  const text = (x, y, t, c = SOFT, b = "") => `<text x="${x}" y="${y}" font-size="${px(12)}" style="fill:${c}" ${b}>${t}</text>`, dot = (x, y) => `<circle cx="${x}" cy="${y - px(4)}" r="${px(4)}" fill="${NEED}"/>`, two = (x, y, name, sub) => text(x, y, name, INK, BOLD) + (small ? "" : text(x, y + px(16), sub));
  let from = null;
  const land_ = put.map(([p, [sx, sy, sw, sh]]) => {
    const i = island(p), [x0, y0, x1, y1] = i.box, z = Math.min(1.1, sw / (x1 - x0), sh / (y1 - y0)), ox = sx + (sw - (x1 - x0) * z) / 2 - x0 * z, oy = sy + (sh - (y1 - y0) * z) / 2 - y0 * z, says = line(p.all ? `${p.done} of ${p.all} to-dos` : `${many(p.jobs, "job")} today`, p.running.length ? `${p.running.length} running` : "");
    const x = Math.min(1500 - px(small ? 80 : says.length * 6.2), ox + i.foot[0] * z + 64), y = oy + i.foot[1] * z - 2 + (small ? px(9) : 0);
    if (p === card?.project) from = i.spot ? [ox + i.spot[0] * z, oy + (i.spot[1] - 24) * z] : [ox + i.foot[0] * z, oy + (i.foot[1] - 60) * z];
    return `<g data-do="isle:${esc(p.name)}" tabindex="0" class="isle"><g style="--px:${(1 / k / z).toFixed(3)}px" transform="translate(${ox.toFixed(1)} ${oy.toFixed(1)}) scale(${z.toFixed(3)})">${i.svg}</g>${two(x, y, esc(p.name), says)}</g>${p.asks ? `<g data-do="review:${p.asks.job}" tabindex="0" class="isle"><g transform="translate(${x + 150} ${y - 84 - (small ? px(9) : 0)})">${boat()}</g>${text(x + 150, y - 144 - (small ? px(9) : 0), p.asks.what === "publish" ? "Publish?" : p.asks.what === "draft" ? "Save it?" : "Run it?", NEED, BOLD)}</g>` : ""}`;
  }).join("");
  const wide = px(192), tall = card?.url ? 120 : 0, bx = 790, by = Math.min(846, 1064 - tall - px(56)), r = px(8), box = card && !small && `${from ? `<path d="M${bx + wide / 2} ${by}L${from}" stroke="${INK}" stroke-width="1.6"/><circle cx="${from[0]}" cy="${from[1]}" r="5" fill="${INK}"/>` : ""}
    <g data-do="${card.go}" tabindex="0" class="isle"><clipPath id="r"><path d="M${bx} ${by + tall}V${by + r}a${r} ${r} 0 0 1 ${r} ${-r}H${bx + wide - r}a${r} ${r} 0 0 1 ${r} ${r}V${by + tall}Z"/></clipPath><rect x="${bx}" y="${by}" width="${wide}" height="${tall + px(56)}" rx="${r}" fill="var(--bg)"/>${tall ? `<image href="${card.url}" x="${bx}" y="${by}" width="${wide}" height="${tall}" preserveAspectRatio="xMidYMid slice" clip-path="url(#r)"/>` : ""}
    ${text(bx + px(12), by + tall + px(24), esc(short(card.title, 26)), INK, BOLD)}${dot(bx + px(16), by + tall + px(40))}${text(bx + px(28), by + tall + px(40), esc(card.say), "#a3a3a3")}</g>`;
  return `<svg class="town" style="--px:${px(1)}px" viewBox="0 0 1500 1072" preserveAspectRatio="xMidYMid meet">${WAVES}${land_}<g data-do="page:pc" tabindex="0" class="isle"><g transform="translate(172 872)">${power(pc.other, pc.studios, pc.cpu)}</g>${two(404, 1050 - px(16), "This PC", pc.say)}</g>
    ${waiting ? `<g data-do="view:list" tabindex="0" class="isle"><g transform="translate(680 940)">${raft(waiting)}</g>${text(712, 1050, `${waiting} waiting`, SOFT, 'text-anchor="middle"')}</g>` : ""}${box || ""}${projects.length > put.length && !small ? text(1290, 1050, `and ${projects.length - put.length} more`) : ""}</svg>`;
}
