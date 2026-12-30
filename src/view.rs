//! The screens, as a list of things to draw and of places to click: DESIGN.md in Rust. What a click does and every word are page.js's.
//! Plain Rust: win.rs draws it, and tells it of the mouse, the keys and new data.
use crate::data::*;
use crate::op::*;
use crate::town;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

const WELL: u32 = 0xff141414;
const BG: u32 = 0xff1a1a1a;
const VEIL: u32 = 0xe61a1a1a;
const CARD: u32 = 0xff222222;
const UP: u32 = 0xff303030;
const ON: u32 = 0xff404040;
const REST: u32 = 0xff5c5c5c;
const SOFT: u32 = 0xffa3a3a3;
const INK: u32 = 0xffededed;
const KIT: u32 = 0xff86b0c2;
const NEED: u32 = 0xffff8a2a;
const SHADE: u32 = 0x99000000;
/// Lines of a graph and the column the mouse is on.
const LINE: u32 = 0x1fffffff;
/// A colour with this: the same one, not to be seen yet.
const CLEAR: u32 = 0x00ff_ffff;

/// The open job, at least. Beside the page from `BESIDE` on, below that it takes its place.
const PANE: f32 = 360.0;
const BESIDE: f32 = 800.0;
/// The line of who waits is opened like a job, under a number that no job has.
const QUEUE: u64 = 0;
/// How high that line is, with the space around it.
const QUEUED: f32 = 45.0;
const HEADER: f32 = 48.0;
const FOOT: f32 = 56.0;
/// A page as narrow as this puts what a job does under its name.
const NARROW: f32 = 640.0;
/// How long things move: after this 99 of 100 parts of the way are done.
const MOVE: i64 = 200;
const FADE: i64 = 140;
const LEAVE: i64 = 110;
/// What stood still has made its first step when it is first drawn: one picture of a usual display.
const FRAME: i64 = 16;
const HOUR: i64 = 3_600_000;
const ROW: f32 = 36.0;
/// The name of a game over its rows, and the space to the plate of the first.
const NAME: f32 = 22.0;
/// A row on a narrow page, with two lines.
const TWO: f32 = 52.0;
/// The two kinds that Now shows, as it names them.
const STUDIO: &str = "Studio";
const PLAYERS: &str = "Roblox Player";
const GAMES: &str = "PC games";
/// What stands in Now, in this order, each under its name.
const KINDS: [&str; 3] = [STUDIO, PLAYERS, GAMES];
fn kind(id: u64) -> usize {
    usize::from(is_player(id)) + usize::from(is_game(id))
}
/// The part with the test accounts.
const ACCOUNTS: Part = Part::Page(5);
const SIGNS: &str = "Finish in the sign-in window, then close it";
/// A list gets no wider: further apart its columns are no row any more.
const WIDE: f32 = 1180.0;
/// A tile whose picture is less wide says in two lines whose it is and what it does, and its title may have two.
const SMALL: f32 = 240.0;

const TICK: &[(f32, f32)] = &[(1.0, 5.5), (4.0, 8.0), (9.0, 2.0)];
const NEXT: &[(f32, f32)] = &[(3.0, 1.0), (7.0, 5.0), (3.0, 9.0)];
const BACK: &[(f32, f32)] = &[(7.0, 1.0), (3.0, 5.0), (7.0, 9.0)];
const DOWN: &[(f32, f32)] = &[(1.0, 3.0), (5.0, 7.0), (9.0, 3.0)];

// ---- What the window sees

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub size: (f32, f32),
    pub ops: Vec<Op>,
    pub spots: Vec<Spot<Hit>>,
    pub scrolls: Vec<Scroll>,
}
/// A part that scrolls: its place, how far it is, how far it can go.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scroll {
    pub r: Rect,
    pub at: f32,
    pub reach: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Page {
    #[default]
    Now,
    Player,
    Done,
    Pc,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum View {
    #[default]
    List,
    Wall,
    Town,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    Page(Page),
    View(View),
    Pause,
    Job(u64),
    /// Its picture, over the whole window.
    Big(u64),
    Town(town::Hit),
    /// The line of who waits.
    Waits,
    /// The choice of game, and one of it ("": all).
    Menu,
    Only(String),
    Failing(bool),
    /// To all that still fails; from the question, in its game.
    Fails,
    Cpu(bool),
    /// Another need in the footer.
    Turn(String),
    Review(u64),
    Close,
    Sure(u64),
    Cancel,
    Stop(u64),
    /// All around a question or an open list.
    Shade,
    Back,
    Answer(bool),
    SetUp,
    Phone(bool),
    /// A switch of `live`.
    Guard(Turn),
    /// Signs this test account in; none: a new one.
    Login(Option<u64>),
    /// Takes the link to a game from the clipboard, or forgets it.
    Link(bool),
    /// Sends this account into that game, and takes it out.
    Join(u64),
    Leave(u64),
    Paste,
    Code,
    Forget(u64),
    /// Only read aloud.
    Text,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
    Enter,
    Escape,
    NextPage,
    LastPage,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Open(Option<u64>),
    Respond {
        ask: Ask,
        yes: bool,
    },
    Pause {
        on: bool,
        /// The Roblox Player's jobs, not kit's.
        player: bool,
    },
    Stop(u64),
    /// `kept()` is to be written down.
    Keep,
    Phone(bool),
    Guard(Turn),
    Login(Option<u64>),
    /// What the clipboard holds goes to `Ui::link`.
    Link,
    Join(u64, String),
    Leave(u64),
    /// "": what the clipboard holds.
    Address(String),
    Code,
    Forget(u64),
}
/// The iPhone's way in, as the window fills it in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Phone {
    pub on: bool,
    pub address: String,
    pub code: Option<(String, i64)>,
    pub phones: Vec<(u64, String, i64)>,
    pub error: String,
}

// ---- Movement

#[derive(Clone, Copy, Debug)]
enum Curve {
    /// For places and sizes: a spring that does not swing over. Sent elsewhere on its way it keeps its speed.
    Out,
    Ease,
    /// For how strong something is: most of it at once.
    Fade,
}
impl Curve {
    /// CSS's cubic-bezier.
    fn at(self, t: f32) -> f32 {
        let [x1, y1, x2, y2] = match self {
            Curve::Ease => [0.25, 0.1, 0.25, 1.0],
            Curve::Fade | Curve::Out => [0.2, 0.8, 0.2, 1.0],
        };
        let part = |a: f32, b: f32, s: f32| {
            let l = 1.0 - s;
            3.0 * l * l * s * a + 3.0 * l * s * s * b + s * s * s
        };
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..16 {
            let mid = (low + high) / 2.0;
            if part(x1, x2, mid) < t { low = mid } else { high = mid }
        }
        part(y1, y2, (low + high) / 2.0)
    }
}

/// How far something is that began then and takes so long, 0 to 1.
fn share(since: i64, ms: i64, now: i64) -> f32 {
    if ms <= 0 { 1.0 } else { ((now - since) as f32 / ms as f32).clamp(0.0, 1.0) }
}

/// A number on its way.
#[derive(Clone, Copy, Debug)]
struct Glide {
    from: f32,
    /// How fast it was when it set out, for each ms.
    speed: f32,
    to: f32,
    since: i64,
    ms: i64,
    curve: Curve,
}
impl Glide {
    fn at(v: f32) -> Self {
        Glide { from: v, speed: 0.0, to: v, since: 0, ms: 0, curve: Curve::Out }
    }
    fn go(&mut self, to: f32, ms: i64, curve: Curve, now: i64) {
        let (from, speed) = self.stands(now);
        let since = if self.ends() > now { now } else { now - FRAME };
        *self = Glide { from, speed, to, since, ms, curve };
    }
    fn get(&self, now: i64) -> f32 {
        self.stands(now).0
    }
    /// A spring's last hundredth takes as long again as two thirds of the rest.
    fn ends(&self) -> i64 {
        self.since + if matches!(self.curve, Curve::Out) { self.ms * 5 / 3 } else { self.ms }
    }
    /// Where it is, and how fast.
    fn stands(&self, now: i64) -> (f32, f32) {
        if now >= self.ends() {
            return (self.to, 0.0);
        }
        let far = self.from - self.to;
        if !matches!(self.curve, Curve::Out) {
            return (self.to + far * (1.0 - self.curve.at(share(self.since, self.ms, now))), 0.0);
        }
        let (stiff, t) = (6.64 / self.ms as f32, (now - self.since) as f32);
        let (push, left) = (self.speed + stiff * far, (-stiff * t).exp());
        let at = far + push * t;
        (self.to + at * left, (push - stiff * at) * left)
    }
}

/// What moves: a word for what it is, whose, and which number of it.
type Name = (&'static str, u64, u8);
fn hash(of: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    of.hash(&mut h);
    h.finish()
}

/// A part that scrolls. Another page or another job begins at its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Part {
    Page(u64),
    Pane(u64),
    Why(u64),
    Printed(u64),
    Sheet,
    Menu,
}
struct Roll {
    at: Glide,
    r: Rect,
    reach: f32,
}

/// All that is on its way. What a scene does not name any more is forgotten.
struct Moves {
    all: HashMap<Name, (Glide, u64)>,
    rolls: HashMap<Part, (Roll, u64)>,
    /// The parts of the last scene's `scrolls`.
    order: Vec<Part>,
    /// Counts the scenes.
    turn: u64,
    /// Until then something moves. 0: the last scene shows how it stays.
    until: i64,
    /// When the scene changes by itself next.
    next: Option<i64>,
    /// Everything is at its place at once: the system wants no movement, or the window has another size.
    still: bool,
    /// The button that is held, and how far it is pressed.
    pressed: Option<Hit>,
    press: Glide,
}
impl Default for Moves {
    fn default() -> Self {
        Moves {
            all: HashMap::new(),
            rolls: HashMap::new(),
            order: vec![],
            turn: 0,
            until: 0,
            next: None,
            still: false,
            pressed: None,
            press: Glide::at(0.0),
        }
    }
}
impl Moves {
    fn ends(&mut self, at: i64) {
        self.until = self.until.max(at);
    }
    fn change(&mut self, at: i64) {
        self.next = Some(self.next.map_or(at, |n| n.min(at)));
    }
    /// Was it in the last scene?
    fn had(&self, name: Name) -> bool {
        self.all.contains_key(&name)
    }
    /// Its number now, while it goes to `v`. What is new begins at `from`.
    fn go(&mut self, name: Name, from: f32, v: f32, ms: i64, curve: Curve, now: i64) -> f32 {
        let ms = if self.still { 0 } else { ms };
        let turn = self.turn;
        let new = if ms > 0 { from } else { v };
        let (g, seen) = self.all.entry(name).or_insert((Glide::at(new), turn));
        *seen = turn;
        if g.to != v || ms == 0 {
            g.go(v, ms, curve, now);
        }
        let (at, end) = (g.get(now), g.ends());
        if end > now {
            self.ends(end);
        }
        at
    }
    fn to(&mut self, name: Name, v: f32, now: i64) -> f32 {
        self.go(name, v, v, MOVE, Curve::Out, now)
    }
    /// How far from (x, y) it stands now, and how strong: what has another place glides there, and what is new comes from 8 above, the way the others make room. `fresh`: this page was there before; else everything stands where it belongs.
    fn place(
        &mut self,
        (kind, id): (&'static str, u64),
        at: (f32, f32),
        fresh: bool,
        now: i64,
    ) -> (f32, f32, f32) {
        let (ms, new) = if fresh { (MOVE, !self.had((kind, id, 0))) } else { (0, false) };
        let high = if new { 8.0 } else { 0.0 };
        let x = self.go((kind, id, 0), at.0, at.0, ms, Curve::Out, now);
        let y = self.go((kind, id, 1), at.1 - high, at.1, ms, Curve::Out, now);
        let from = if new { 0.0 } else { 1.0 };
        let alpha = self.go((kind, id, 2), from, 1.0, ms, Curve::Ease, now);
        (x - at.0, y - at.1, alpha)
    }
    /// A part scrolls to `to`; the next scene keeps it within its reach. What was not seen yet begins there.
    fn roll(&mut self, part: Part, to: f32, ms: i64, now: i64) {
        let turn = self.turn;
        let new = || (Roll { at: Glide::at(0.0), r: Rect::default(), reach: f32::MAX }, turn);
        let roll = &mut self.rolls.entry(part).or_insert_with(new).0;
        let to = to.clamp(0.0, roll.reach);
        if to != roll.at.to {
            roll.at.go(to, if self.still || roll.r.w == 0.0 { 0 } else { ms }, Curve::Out, now);
        }
        let end = roll.at.ends();
        self.ends(end);
    }
}

// ---- The pen: what every screen draws with

fn both(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (w, h) = ((a.x + a.w).min(b.x + b.w) - x, (a.y + a.h).min(b.y + b.h) - y);
    rect(x, y, w.max(0.0), h.max(0.0))
}
/// `t` of the way from one colour to the other.
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let part = |by: u32| {
        let (a, b) = ((a >> by & 0xff) as f32, (b >> by & 0xff) as f32);
        ((a + (b - a) * t.clamp(0.0, 1.0)).round() as u32) << by
    };
    part(24) | part(16) | part(8) | part(0)
}
/// `by` further in on every side.
fn inside(r: Rect, by: f32) -> Rect {
    rect(r.x + by, r.y + by, r.w - 2.0 * by, r.h - 2.0 * by)
}
fn high(font: Type) -> f32 {
    match font {
        Type::Cap | Type::CapBold | Type::Mono => 16.0,
        Type::Body | Type::Bold => 20.0,
        Type::Big => 32.0,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Icon {
    None,
    Tick,
    Cross,
    Next,
    Dot,
}
impl Icon {
    /// With the space after it.
    fn wide(self) -> f32 {
        match self {
            Icon::None => 0.0,
            Icon::Dot => 16.0,
            _ => 18.0,
        }
    }
}
/// How a job stands, in one line.
struct Say {
    icon: Icon,
    text: String,
    color: u32,
    /// It has just ended: its icon grows.
    grows: Option<u64>,
}
fn say(icon: Icon, text: impl Into<String>, color: u32) -> Say {
    Say { icon, text: text.into(), color, grows: None }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plain,
    /// Only an edge: what is better not pressed.
    Edge,
    /// Orange: the owner is needed.
    Yes,
}

struct Pen<'a> {
    s: Scene,
    m: &'a dyn Measure,
    mv: Moves,
    now: i64,
    zone: i64,
    /// `None` too while something lies over what is drawn.
    mouse: Option<(f32, f32)>,
    focus: Option<Hit>,
    /// The ring is only for the keyboard.
    ring: bool,
    /// What is left by the clips.
    view: Vec<Rect>,
    /// How far what is drawn now is from its place.
    off: (f32, f32),
    /// How wide the page will be, once the open job has come or gone: by that it chooses its form.
    page: f32,
    /// The parts that scroll, from the outside in.
    parts: Vec<Part>,
    /// What has to come into sight; where it was found, and what can be seen there.
    reveal: Option<Hit>,
    want: Option<(Part, Rect, Rect)>,
    /// It is on its way out: no clicks.
    mute: bool,
    films: Vec<u32>,
}
impl Pen<'_> {
    fn wide(&self, t: &str, font: Type) -> f32 {
        if t.is_empty() { 0.0 } else { self.m.wide(t, font).ceil() }
    }
    fn view(&self) -> Rect {
        self.view.last().copied().unwrap_or_default()
    }
    /// What of it is seen, there where it is just now.
    fn seen(&self, r: Rect) -> Rect {
        both(rect(r.x + self.off.0, r.y + self.off.1, r.w, r.h), self.view())
    }
    fn sees(&self, r: Rect) -> bool {
        self.seen(r).h > 0.0
    }
    fn over(&self, r: Rect) -> bool {
        self.mouse.is_some_and(|m| self.seen(r).has(m))
    }
    /// How bright something is that answers the mouse: 1 pointed at, 2 held or chosen. That comes at once, the rest quickly, and it goes softly.
    fn glow(&mut self, does: &Hit, to: f32) -> f32 {
        let ms = if to > 1.0 {
            0
        } else if to > 0.0 {
            80
        } else {
            120
        };
        let name = ("glow", hash(format!("{does:?}")), 0);
        self.mv.go(name, to, to, ms, Curve::Fade, self.now)
    }
    fn lit(&mut self, r: Rect, does: &Hit) -> f32 {
        let to = if self.over(r) { 1.0 } else { 0.0 };
        self.glow(does, to)
    }
    fn held(&self, does: &Hit, r: Rect) -> bool {
        self.mv.pressed.as_ref() == Some(does) && self.over(r)
    }
    fn clock(&self, t: i64) -> String {
        clock(t + self.zone)
    }
    /// How long it is since then, and when that reads differently.
    fn age(&mut self, since: i64) -> String {
        let s = ((self.now - since).max(0) + 500) / 1000;
        let next = if s < 60 { s + 1 } else { (s / 60 + 1) * 60 };
        self.mv.change(since + next * 1000 - 500);
        span(self.now - since)
    }
    /// The same for a job that runs. All of them tick together: one new frame a second, not one for each job.
    fn runs(&mut self, since: i64) -> String {
        let tick = self.now.div_euclid(1000) * 1000;
        self.mv.change(tick + 1000);
        watch(tick - since)
    }

    fn fill(&mut self, r: Rect, round: f32, color: u32) {
        if r.w > 0.0 && r.h > 0.0 {
            self.s.ops.push(Op::Fill { r, round, color });
        }
    }
    fn put(&mut self, r: Rect, text: &str, font: Type, color: u32) -> &mut Self {
        if !text.is_empty() && r.w > 0.0 {
            let text = text.to_string();
            let (right, wrap, copy) = (false, false, false);
            self.s.ops.push(Op::Text { r, text, font, right, wrap, color, copy });
        }
        self
    }
    /// One line, cut at `w`.
    fn text(&mut self, x: f32, y: f32, w: f32, text: &str, font: Type, color: u32) {
        self.put(rect(x, y, w, high(font)), text, font, color);
    }
    /// It ends at `x` + `w`.
    fn right(&mut self, x: f32, y: f32, w: f32, t: &str, font: Type, color: u32) {
        let n = self.s.ops.len();
        self.text(x, y, w, t, font, color);
        if let Some(Op::Text { right, .. }) = self.s.ops.get_mut(n) {
            *right = true;
        }
    }
    /// Its middle is the middle of `r`.
    fn middle(&mut self, r: Rect, t: &str, font: Type, color: u32) {
        let w = self.wide(t, font).min(r.w);
        let (x, y) = (r.x + (r.w - w) / 2.0, r.y + (r.h - high(font)) / 2.0);
        self.text(x.round(), y, w, t, font, color);
    }
    /// As many lines as it takes, `most` of them; gives back how high it is.
    fn lines(&mut self, at: Rect, t: &str, font: Type, color: u32, most: f32, can: bool) -> f32 {
        let h = self.m.high(t, font, at.w).clamp(high(font), most * high(font));
        let n = self.s.ops.len();
        self.put(Rect { h, ..at }, t, font, color);
        if let Some(Op::Text { wrap, copy, .. }) = self.s.ops.get_mut(n) {
            (*wrap, *copy) = (true, can);
        }
        h
    }
    fn stroke(&mut self, points: Vec<(f32, f32)>, wide: f32, dash: f32, color: u32) {
        self.s.ops.push(Op::Line { points, wide, dash, color });
    }
    /// 10 x 10 at (x, y), `k` times as large and turned by `turn` quarters around its middle.
    fn path(&mut self, path: &[(f32, f32)], x: f32, y: f32, k: f32, turn: f32, color: u32) {
        let (sin, cos) = (turn * std::f32::consts::FRAC_PI_2).sin_cos();
        let at = |&(a, b): &(f32, f32)| {
            let (a, b) = ((a - 5.0) * k, (b - 5.0) * k);
            (x + 5.0 + a * cos - b * sin, y + 5.0 + a * sin + b * cos)
        };
        self.stroke(path.iter().map(at).collect(), 1.4 * k, 0.0, color);
    }
    fn icon(&mut self, icon: Icon, x: f32, y: f32, k: f32, color: u32) {
        match icon {
            Icon::None => {}
            Icon::Tick => self.path(TICK, x, y, k, 0.0, color),
            Icon::Next => self.path(NEXT, x, y, k, 0.0, color),
            Icon::Cross => {
                self.path(&[(1.0, 1.0), (9.0, 9.0)], x, y, k, 0.0, color);
                self.path(&[(9.0, 1.0), (1.0, 9.0)], x, y, k, 0.0, color);
            }
            Icon::Dot => {
                self.s.ops.push(Op::Circle { at: (x + 4.0, y + 5.0), radius: 4.0, color: NEED })
            }
        }
    }
    /// An icon and one line after it.
    fn say(&mut self, x: f32, y: f32, w: f32, s: &Say, font: Type) {
        let k = match s.grows {
            Some(id) => self.mv.go(("tick", id, 0), 0.3, 1.0, MOVE, Curve::Out, self.now),
            None => 1.0,
        };
        self.icon(s.icon, x, y + (high(font) - 10.0) / 2.0, k, s.color);
        self.text(x + s.icon.wide(), y, w - s.icon.wide(), &s.text, font, s.color);
    }

    fn clip(&mut self, r: Rect) {
        self.s.ops.push(Op::Clip(r));
        self.view.push(both(r, self.view()));
    }
    fn unclip(&mut self) {
        self.s.ops.push(Op::Unclip);
        self.view.pop();
    }
    /// All that `body` draws is moved and this strong; what is at its place needs nothing.
    fn faded(&mut self, (dx, dy, alpha): (f32, f32, f32), body: impl FnOnce(&mut Self)) {
        if (dx, dy, alpha) == (0.0, 0.0, 1.0) {
            return body(self);
        }
        self.s.ops.push(Op::Fade { alpha, dx, dy });
        let was = self.off;
        self.off = (was.0 + dx, was.1 + dy);
        body(self);
        self.off = was;
        self.s.ops.push(Op::Unfade);
    }
    /// What is on its way out (`gone`) takes no clicks.
    fn muted(&mut self, gone: bool, body: impl FnOnce(&mut Self)) {
        let was = self.mute;
        self.mute |= gone;
        body(self);
        self.mute = was;
    }
    /// How high something gets, without drawing it.
    fn dry(&mut self, body: impl FnOnce(&mut Self) -> f32) -> f32 {
        let (ops, spots, scrolls) =
            (self.s.ops.len(), self.s.spots.len(), (self.s.scrolls.len(), self.mv.order.len()));
        let (want, reveal) = (self.want, self.reveal.clone());
        // It is not at its place: nothing begins to move by it.
        let all = std::mem::take(&mut self.mv.all);
        let until = self.mv.until;
        let h = body(self);
        (self.mv.all, self.mv.until) = (all, until);
        self.s.ops.truncate(ops);
        self.s.spots.truncate(spots);
        self.s.scrolls.truncate(scrolls.0);
        self.mv.order.truncate(scrolls.1);
        (self.want, self.reveal) = (want, reveal);
        h
    }
    /// `long` points of something, seen through `r`: how far it is scrolled.
    fn scrolled(&mut self, part: Part, r: Rect, long: f32) -> f32 {
        let now = self.now;
        let (reach, turn) = ((long - r.h).max(0.0).round(), self.mv.turn);
        let new = || (Roll { at: Glide::at(0.0), r, reach }, turn);
        let (roll, seen) = self.mv.rolls.entry(part).or_insert_with(new);
        let ms = if self.mv.still || roll.r.w == 0.0 { 0 } else { MOVE };
        (roll.r, roll.reach, *seen) = (r, reach, turn);
        // The end came nearer: what is seen glides down with it.
        if roll.at.to > reach {
            roll.at.go(reach, ms, Curve::Out, now);
        }
        let (at, end) = (roll.at.get(now), roll.at.ends());
        if end > now {
            self.mv.ends(end);
        }
        if !self.mute {
            self.s.scrolls.push(Scroll { r: self.seen(r), at: at.min(reach), reach });
            self.mv.order.push(part);
        }
        at.round()
    }
    /// A part that scrolls: `body` draws from this y on and says where it ends.
    fn rolled(&mut self, part: Part, r: Rect, body: &dyn Fn(&mut Self, f32) -> f32) {
        let long = self.dry(|p| body(p, 0.0));
        let at = self.scrolled(part, r, long);
        self.clip(r);
        self.parts.push(part);
        body(self, r.y - at);
        self.parts.pop();
        self.unclip();
        if matches!(part, Part::Page(_)) {
            self.goes_on(r, at);
        }
    }
    /// A page that is scrolled has an edge above it.
    fn goes_on(&mut self, r: Rect, at: f32) {
        if at > 0.0 {
            self.fill(rect(r.x + 12.0, r.y, r.w - 24.0, 1.0), 0.0, UP);
        }
    }

    /// It stands there, or will: if it has to come into sight, there.
    fn wants(&mut self, r: Rect, does: &Hit) {
        if let Some(part) = self.parts.last()
            && self.reveal.take_if(|h| h == does).is_some()
        {
            self.want = Some((*part, r, self.view()));
        }
    }
    /// Something that can be clicked, or only read.
    fn spot(&mut self, r: Rect, does: Hit, role: Role, name: String, on: bool, off: bool) {
        if self.mute {
            return;
        }
        if role != Role::Text {
            self.wants(r, &does);
        }
        let (mut seen, view) = (self.seen(r), self.view());
        // What is scrolled away keeps its turn, without a place of its own.
        if seen.h == 0.0 {
            seen.y = seen.y.min(view.y + view.h);
        }
        self.s.spots.push(Spot { r: seen, shape: vec![], does, role, name, on, off });
    }
    fn read(&mut self, r: Rect, name: impl Into<String>) {
        self.spot(r, Hit::Text, Role::Text, name.into(), false, false);
    }
    /// The ring of the focus: 2 inside of the box, or 2 outside of a filled button.
    fn ringed(&mut self, r: Rect, round: f32, does: &Hit, out: bool) {
        if self.ring && !self.mute && self.focus.as_ref() == Some(does) {
            let by = if out { -3.0 } else { 1.0 };
            let (r, round) = (inside(r, by), (round - by).max(0.0));
            self.s.ops.push(Op::Ring { r, round, color: INK });
        }
    }
    /// The plate under what can be opened. Gives back how bright it is, 0 to 2.
    fn plate(&mut self, r: Rect, does: &Hit, on: bool) -> f32 {
        let to = if on || self.held(does, r) {
            2.0
        } else if self.over(r) {
            1.0
        } else {
            0.0
        };
        let at = self.glow(does, to);
        let color = if at > 1.0 { mix(CARD, UP, at - 1.0) } else { mix(CARD & CLEAR, CARD, at) };
        if at > 0.0 {
            self.fill(r, 8.0, color);
        }
        self.ringed(r, 8.0, does, false);
        at
    }

    fn button(&mut self, r: Rect, name: &str, kind: Kind, does: Hit, off: bool) {
        let lit = if off { 0.0 } else { self.lit(r, &does) };
        let (color, ink, font) = match kind {
            Kind::Plain => (mix(UP, ON, lit), INK, Type::Body),
            Kind::Edge => (mix(UP & CLEAR, UP, lit), INK, Type::Body),
            Kind::Yes => (mix(NEED, 0xffff9c4a, lit), 0xff1d0f02, Type::Bold),
        };
        let small = if self.mv.pressed.as_ref() == Some(&does) && !self.mv.still {
            self.mv.press.get(self.now) * 0.015
        } else {
            0.0
        };
        self.faded((0.0, 0.0, if off { 0.4 } else { 1.0 }), |p| {
            let (w, h) = (r.w * small, r.h * small);
            let plate = rect(r.x + w, r.y + h, r.w - 2.0 * w, r.h - 2.0 * h);
            p.fill(plate, 6.0, color);
            if kind == Kind::Edge {
                p.edge(plate);
            }
            p.middle(r, name, font, ink);
        });
        self.ringed(r, 6.0, &does, kind == Kind::Yes);
        self.spot(r, does, Role::Button, name.into(), false, off);
    }
    /// Around a button, 1 wide: a `Ring` would be 2.
    fn edge(&mut self, r: Rect) {
        let (r, c) = (inside(r, 0.5), 5.5);
        let mut edge = vec![];
        for (n, (x, y)) in [
            (r.x + r.w - c, r.y + c),
            (r.x + r.w - c, r.y + r.h - c),
            (r.x + c, r.y + r.h - c),
            (r.x + c, r.y + c),
        ]
        .into_iter()
        .enumerate()
        {
            for i in 0..=6 {
                let a = (n as f32 - 1.0 + i as f32 / 6.0) * std::f32::consts::FRAC_PI_2;
                edge.push((x + c * a.cos(), y + c * a.sin()));
            }
        }
        edge.push(edge[0]);
        self.stroke(edge, 1.0, 0.0, UP);
    }
    /// A plain one that is read aloud by a name of its own: which one of many it is.
    fn named(&mut self, r: Rect, name: &str, aloud: &str, does: Hit, off: bool) {
        let first = self.s.spots.len();
        self.button(r, name, Kind::Plain, does, off);
        if let Some(s) = self.s.spots.get_mut(first) {
            s.name = aloud.into();
        }
    }
    fn button_wide(&self, name: &str, font: Type) -> f32 {
        self.wide(name, font) + 32.0
    }
    /// 32 x 32 with only an icon. `on`: it lies on a picture.
    fn small(&mut self, r: Rect, path: Icon, name: &str, does: Hit, off: bool, on: bool) {
        let lit = if off { 0.0 } else { self.lit(r, &does) };
        if on {
            self.fill(r, 6.0, mix(VEIL, UP, lit));
            self.edge(r);
        } else if lit > 0.0 {
            self.fill(r, 6.0, mix(ON & CLEAR, ON, lit));
        }
        let color = if on { INK } else { mix(SOFT, INK, lit) };
        let (x, y) = (r.x + (r.w - 10.0) / 2.0, r.y + (r.h - 10.0) / 2.0);
        self.faded((0.0, 0.0, if off { 0.4 } else { 1.0 }), |p| match (path, &does) {
            // The one before is the next one from the other side.
            (Icon::Next, _) if name.ends_with("before") => p.path(BACK, x, y, 1.0, 0.0, color),
            _ => p.icon(path, x, y, 1.0, color),
        });
        self.ringed(r, 6.0, &does, false);
        self.spot(r, does, Role::Button, name.into(), false, off);
    }

    /// Several of which one is chosen. The plate under it slides.
    fn switch(&mut self, key: &'static str, x: f32, y: f32, parts: &[(&str, Hit, bool)]) {
        let w = self.switch_wide(parts);
        self.fill(rect(x, y, w, 32.0), 6.0, UP);
        let mut at = x + 2.0;
        let mut rs = vec![];
        for (name, _, on) in parts {
            let r = rect(at, y + 2.0, self.wide(name, Type::Body) + 28.0, 28.0);
            if *on {
                // From its own edge: with the page it moves as a whole.
                let left = x + self.mv.to((key, 0, 0), r.x - x, self.now);
                let wide = self.mv.to((key, 0, 1), r.w, self.now);
                self.fill(rect(left, r.y, wide, r.h), 4.0, ON);
            }
            at += r.w;
            rs.push(r);
        }
        for (r, (name, does, on)) in rs.into_iter().zip(parts) {
            let lit = self.glow(does, if *on || self.over(r) { 1.0 } else { 0.0 });
            self.middle(r, name, Type::Body, mix(SOFT, INK, lit));
            self.ringed(r, 4.0, does, false);
            self.spot(r, does.clone(), Role::Button, name.to_string(), *on, false);
        }
    }
    fn switch_wide(&self, parts: &[(&str, Hit, bool)]) -> f32 {
        4.0 + parts.iter().map(|p| self.wide(p.0, Type::Body) + 28.0).sum::<f32>()
    }

    /// One piece for each step, filled up to the middle of the one it is at. `plate`: how bright it is below.
    fn bar(&mut self, r: Rect, id: u64, (at, of): (usize, usize), plate: f32) {
        if of == 0 {
            return;
        }
        let n = if of > 12 { 1 } else { of.max(1) };
        let full = (at as f32 - 0.5).max(0.0) / of.max(1) as f32;
        let full = self.mv.to(("bar", id, 0), full, self.now) * r.w;
        let each = (r.w + 2.0) / n as f32;
        for i in 0..n {
            let (a, b) = ((each * i as f32).round(), (each * (i + 1) as f32).round() - 2.0);
            self.fill(rect(r.x + a, r.y, b - a, r.h), 0.0, mix(UP, ON, plate - 1.0));
            self.fill(rect(r.x + a, r.y, full.min(b) - a, r.h), 0.0, KIT);
        }
    }
    /// The newest lies on the one before it, which is seen until the new one has been read.
    /// Of an earlier run: then a small plate says so, `when`, and its time after a "when, ".
    /// `says`: what stands on one of this run, and what before the time of an older one; nothing: no label.
    fn picture(
        &mut self,
        r: Rect,
        round: f32,
        all: &[&Picture],
        (new, old): (&str, &str),
        whole: bool,
    ) {
        let last = &all[all.len().saturating_sub(2)..];
        for (i, p) in last.iter().enumerate() {
            let none = if i == 0 { WELL } else { 0 };
            let (path, at, film) = (p.path.clone(), p.at, p.film);
            self.s.ops.push(Op::Picture { r, round, path, at, none, whole, film });
        }
        let says = last.last().map(|p| match (p.before, old) {
            (false, _) if !whole && self.films.contains(&p.film) => (p, "Live".into()),
            (false, _) if !whole && p.no_file() => (p, "No picture yet".into()),
            (false, _) => (p, new.to_string()),
            (true, "") => (p, String::new()),
            (true, _) => (p, format!("{old}, {}", self.clock(p.at))),
        });
        if let Some((p, says)) = says.filter(|s| !s.1.is_empty()) {
            // Reading a picture takes a moment: the plate does not stand on an empty field. Over one of the same run it stays: a player has a new one
            // every 2 s, and it would blink.
            let name = ("flag", p.at as u64, 0);
            let from = if last.len() == 2 && last[0].before == p.before { 1.0 } else { 0.0 };
            let alpha = self.mv.go(name, from, 1.0, MOVE, Curve::Ease, self.now);
            self.faded((0.0, 0.0, alpha), |p| p.flag(r, &says));
        }
    }
    /// A picture that can be pressed to see it over the whole window.
    fn opens(&mut self, r: Rect, round: f32, id: u64, title: &str) {
        self.ringed(r, round, &Hit::Big(id), false);
        self.spot(r, Hit::Big(id), Role::Button, format!("Big picture of {title}"), false, false);
    }
    fn flag(&mut self, r: Rect, t: &str) {
        let w = (self.wide(t, Type::Cap) + 12.0).min(r.w - 12.0);
        let flag = rect(r.x + 6.0, r.y + r.h - 26.0, w, 20.0);
        self.fill(flag, 4.0, VEIL);
        self.text(flag.x + 6.0, flag.y + 2.0, w - 12.0, t, Type::Cap, INK);
    }

    /// As many of these names as fit into one line, and how many more there are.
    fn as_many(&self, all: &[String], w: f32) -> String {
        let said = |n: usize| match all.len() - n {
            0 => all.join(", "),
            more => format!("{} and {} more", all[..n].join(", "), count(more)),
        };
        let fits = |t: &String| self.wide(t, Type::Body) <= w;
        let all_of_them = Some(said(all.len())).filter(fits);
        all_of_them
            .or_else(|| (1..all.len()).map(said).take_while(fits).last())
            .unwrap_or_else(|| said(1))
    }

    /// Over the rows of a list; 20 high.
    fn heading(&mut self, x: f32, y: f32, w: f32, t: &str) {
        self.text(x, y, w, t, Type::Bold, INK);
        self.read(rect(x, y, w, 20.0), t);
    }
    /// What will stand on a page that has nothing yet.
    fn hint(&mut self, area: Rect, t: &str) -> f32 {
        let r = rect(24.0, area.y - 4.0, (area.w - 48.0).min(560.0), 0.0);
        let h = self.lines(r, t, Type::Body, SOFT, 4.0, false);
        self.read(Rect { h, ..r }, t);
        r.y + h
    }
    fn label(&mut self, x: f32, y: f32, w: f32, t: &str) -> f32 {
        self.text(x, y + 16.0, w, t, Type::Cap, SOFT);
        self.read(rect(x, y + 16.0, w, 16.0), t);
        y + 40.0
    }
    /// Names and values in a well.
    fn facts(&mut self, x: f32, y: f32, w: f32, all: &[(&str, String, Type, u32)]) -> f32 {
        let wide = w - 24.0 - 112.0;
        let tall = |p: &Self, t: &str, f| p.m.high(t, f, wide).max(20.0) + 4.0;
        let h: f32 = all.iter().map(|f| tall(self, &f.1, f.2)).sum::<f32>() + 16.0;
        self.fill(rect(x, y, w, h), 8.0, WELL);
        let mut at = y + 8.0;
        for (name, value, font, color) in all {
            let r = rect(x + 124.0, at + 2.0, wide, 20.0);
            self.text(x + 12.0, at + 2.0, 108.0, name, Type::Body, SOFT);
            self.lines(r, value, *font, *color, f32::MAX, true);
            let h = tall(self, value, *font);
            self.read(rect(x + 12.0, at, w - 24.0, h), format!("{name}: {value}"));
            at += h;
        }
        y + h
    }
    /// All of a text, as it was printed.
    fn printed(&mut self, part: Part, x: f32, y: f32, w: f32, t: &str) -> f32 {
        let r = rect(x, y, w, (self.m.high(t, Type::Mono, w - 24.0).max(16.0) + 16.0).min(176.0));
        self.fill(r, 8.0, WELL);
        self.read(r, t);
        self.rolled(part, r, &|p, y| {
            let at = rect(x + 12.0, y + 8.0, w - 24.0, 0.0);
            y + 16.0 + p.lines(at, t, Type::Mono, INK, f32::MAX, true)
        });
        y + r.h
    }
    /// The steps of a job; `at` counts from 1, 0: none. Of a long list only those around it, and how many more there are.
    fn steps(&mut self, x: f32, mut y: f32, w: f32, all: &[&str], at: usize, icon: Icon) -> f32 {
        let shown = around(at, all.len());
        let (before, after) = (shown.start, all.len() - shown.end);
        if before > 0 {
            let t = format!("{before} done");
            self.icon(Icon::Tick, x, y + 9.0, 1.0, SOFT);
            self.text(x + 18.0, y + 4.0, w - 18.0, &t, Type::Body, SOFT);
            self.read(rect(x, y, w, 28.0), t);
            y += 28.0;
        }
        for i in shown {
            let (step, is) = (all[i], (i + 1).cmp(&at));
            let (icon, color) = match is {
                std::cmp::Ordering::Less if !step.is_empty() => (Icon::Tick, SOFT),
                std::cmp::Ordering::Equal => (icon, INK),
                _ => (Icon::None, SOFT),
            };
            if is.is_eq() {
                self.fill(rect(x - 12.0, y, w + 24.0, 28.0), 8.0, UP);
            }
            self.icon(icon, x, y + 9.0, 1.0, color);
            self.text(x + 18.0, y + 4.0, w - 18.0, step, Type::Body, color);
            if !step.is_empty() {
                let how = match icon {
                    Icon::Tick => ", done",
                    Icon::Next => ", now",
                    Icon::Cross => ", failed",
                    _ => "",
                };
                self.read(rect(x, y, w, 28.0), format!("{step}{how}"));
            }
            y += 28.0;
        }
        if after > 0 {
            let t = format!("{after} more");
            self.text(x + 18.0, y + 4.0, w - 18.0, &t, Type::Body, SOFT);
            self.read(rect(x, y, w, 28.0), t);
            y += 28.0;
        }
        y
    }
    /// A piece of a graph or of its key. What is free is dark on dark: only its edge shows it.
    fn block(&mut self, r: Rect, color: u32) {
        self.fill(r, 0.0, color);
        if color == WELL && r.w > 1.0 {
            let r = inside(r, 0.5);
            let (right, low) = (r.x + r.w, r.y + r.h);
            let edge = vec![(r.x, r.y), (right, r.y), (right, low), (r.x, low), (r.x, r.y)];
            self.stroke(edge, 1.0, 0.0, REST);
        }
    }
    /// The numbers of the column `at` that the mouse is on, close beside it and inside `r`.
    fn tip(&mut self, at: Rect, r: Rect, title: &str, all: &[(u32, String, String)]) {
        self.fill(at, 0.0, LINE);
        let each =
            |k: &(u32, String, String)| self.wide(&k.1, Type::Body) + self.wide(&k.2, Type::Body);
        let wide = all.iter().map(each).fold(self.wide(title, Type::Bold), f32::max) + 64.0;
        let high = 20.0 * (all.len() + 1) as f32 + 16.0;
        let right = at.x + at.w + 8.0;
        let x = if right + wide > r.x + r.w { (at.x - 8.0 - wide).max(r.x) } else { right };
        let y = self.mouse.map_or(r.y, |m| m.1 - high / 2.0).min(r.y + r.h - high).max(r.y);
        let (x, y) = (x.round(), y.round());
        self.fill(rect(x, y, wide, high), 8.0, ON);
        self.fill(rect(x + 1.0, y + 1.0, wide - 2.0, high - 2.0), 7.0, BG);
        self.text(x + 12.0, y + 8.0, wide - 24.0, title, Type::Bold, INK);
        for (i, (color, name, value)) in all.iter().enumerate() {
            let y = y + 28.0 + 20.0 * i as f32;
            self.block(rect(x + 12.0, y + 6.0, 8.0, 8.0), *color);
            self.text(x + 28.0, y, wide - 40.0, name, Type::Body, SOFT);
            self.right(x + 12.0, y, wide - 24.0, value, Type::Body, INK);
        }
    }
    /// Colour, what it stands for, how much. Gives back its width.
    fn key(&mut self, x: f32, y: f32, (color, name, value): &(u32, String, String)) -> f32 {
        let (a, b) = (self.wide(name, Type::Body), self.wide(value, Type::Body));
        self.block(rect(x, y + 6.0, 8.0, 8.0), *color);
        self.text(x + 16.0, y, a, name, Type::Body, INK);
        self.text(x + 24.0 + a, y, b, value, Type::Body, SOFT);
        let w = 16.0 + a + if value.is_empty() { 0.0 } else { 8.0 + b };
        self.read(rect(x, y, w, 20.0), format!("{name} {value}").trim_end());
        w
    }
}

// ---- Words

/// Which of `n` steps are shown: all of nine, else seven, and a line for the others only when it stands for two or more.
fn around(at: usize, n: usize) -> std::ops::Range<usize> {
    if n <= 9 {
        return 0..n;
    }
    let from = at.saturating_sub(4).min(n - 7);
    let from = if from < 2 { 0 } else { from };
    let to = (from + 7).min(n);
    from..if n - to < 2 { n } else { to }
}
fn dots(parts: &[&str]) -> String {
    parts.iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join(" · ")
}
/// "1,204"
fn count(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}
/// "1 job", "2 jobs"
fn many(n: usize, one: &str) -> String {
    format!("{} {one}{}", count(n), if n == 1 { "" } else { "s" })
}
/// "7 failed", or nothing.
fn some(n: usize, what: &str) -> String {
    if n > 0 { format!("{} {what}", count(n)) } else { String::new() }
}
/// The runs of today, or nothing.
fn ran(d: &Data) -> String {
    match d.runs.iter().sum() {
        0 => String::new(),
        n => many(n, "run") + " today",
    }
}
/// The jobs nobody has repaired yet: the same number as in Finished. The runs that failed are in This PC.
fn broken(d: &Data) -> String {
    match d.finished.iter().filter(|r| !r.ok).count() {
        0 => String::new(),
        n => many(n, "job") + " still failing",
    }
}
fn first(t: &str) -> &str {
    t.lines().next().unwrap_or("")
}
fn lower(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_lowercase().chain(c).collect())
}
/// Game and chat; a chat nobody knows has neither.
fn from(game: &str, chat: &str) -> String {
    dots(&[if game == OTHER { "" } else { game }, chat])
}
fn who_waits(d: &Data) -> String {
    count(d.waiting.iter().map(|w| w.jobs.len()).sum())
}
/// "25 for a free Studio · 4 for memory"
fn reasons(d: &Data) -> String {
    let all: Vec<String> =
        d.waiting.iter().map(|w| format!("{} {}", count(w.jobs.len()), w.on)).collect();
    all.join(" · ")
}
/// The hour at which both graphs of today begin: the first that was measured or had a run.
fn first_hour(d: &Data, now: i64) -> usize {
    let hour = |t: i64| (t + d.zone).div_euclid(HOUR).rem_euclid(24) as usize;
    let last = hour(now);
    let runs = d.runs.iter().position(|n| *n > 0).unwrap_or(last);
    d.load.bins.first().map_or(last, |b| hour(b.at)).min(runs).min(last)
}
fn line_up(d: &Data) -> impl Iterator<Item = (&str, String)> {
    d.waiting.iter().map(|w| (&*w.on, format!("{} waiting {}", count(w.jobs.len()), w.on)))
}
/// By what a need is known, whatever its number of tries.
fn id(n: &Need) -> String {
    match &n.go {
        Go::Nowhere => n.title.clone(),
        Go::Review(id) => format!("review:{id}"),
    }
}

// ---- The screens

/// What lies over the window.
#[derive(Clone, Debug, PartialEq)]
enum Sheet {
    /// What he answers is what he was shown: a copy, whatever the job's file says by then.
    Ask(Ask),
    Phone,
    Big(Big),
}
/// A picture over the whole window: a copy, for the last one stays when its job has ended.
#[derive(Clone, Debug, Default, PartialEq)]
struct Big {
    id: u64,
    player: String,
    title: String,
    all: Vec<Picture>,
    runs: bool,
}
/// What is open beside the page.
enum Opened<'a> {
    Runs(&'a Job),
    Ended(&'a Run),
    /// Who waits.
    Queue,
}
/// Right of the title.
enum Aside<'a> {
    Menu,
    Switch(&'static str, Vec<(&'a str, Hit, bool)>),
    /// A switch whose parts do not say what it turns: its name before it, and how it stands for the screen reader.
    Named(&'static str, String, Vec<(&'a str, Hit, bool)>),
    /// The last word: it cannot be pressed now.
    Button(&'static str, Hit, bool),
}
struct Row<'a> {
    title: &'a str,
    does: Say,
    /// Whose bar, at which step, of how many. Of 0: only its room, that the words stand below each other.
    bar: Option<(u64, (usize, usize))>,
    chat: &'a str,
    /// On a narrow page at the right of the second line, where no bar is.
    game: &'a str,
    time: String,
}
type AtWork<'a> = Vec<(&'a Job, Option<&'a Ended>)>;

#[derive(Default)]
pub struct Ui {
    pub still: bool,
    /// The programs that are filmed just now.
    pub films: Vec<u32>,
    pub phone: Phone,
    /// Nothing: `live` is not installed, or was not asked yet.
    guard: Option<Guard>,
    /// Where he has just turned its switches, until that is answered.
    turning: Vec<Turn>,
    /// For whom he has opened the sign-in window, until it is closed.
    signing: Vec<Option<u64>>,
    /// The game that accounts are sent into. A private server's link is a kind of key: it is kept nowhere else.
    link: String,
    /// Whom he has just sent into a game or taken out, and the word for it, until that is answered.
    moving: Vec<(u64, &'static str)>,
    data: Rc<Data>,
    known: bool,
    /// What the Roblox Player's folder says.
    player: Rc<Data>,
    /// The two in one, for Now: the Roblox players are at work beside kit's jobs.
    both: Rc<Data>,
    size: (f32, f32),
    mv: Moves,
    page: Page,
    view: View,
    /// The page Roblox Player shows a list, not the wall.
    listed: bool,
    /// The header has no room for the Town, or for no view at all.
    tight: bool,
    narrow: bool,
    open: Option<u64>,
    sure: Option<u64>,
    /// And if kit has said that it did.
    stopping: Option<(u64, bool)>,
    /// What he has just chosen for kit and for the player, until its folder says the same: a reading from before does not turn it back.
    pausing: [Option<(bool, i64)>; 2],
    /// Which need the footer shows.
    need: String,
    failing: bool,
    only: String,
    cpu: bool,
    /// Why his last click did not work.
    says: String,
    menu: bool,
    menu_at: Rect,
    sheet: Option<Sheet>,
    leaving: Option<Sheet>,
    answering: bool,
    /// Where the focus was before a sheet or a list opened.
    before: Option<Hit>,
    focus: Option<Hit>,
    ring: bool,
    /// Has to come into sight.
    reveal: Option<Hit>,
    /// The first and the last one that Tab reaches in a sheet.
    ends: Option<(Hit, Hit)>,
    /// The list has to begin at this game.
    jump: Option<String>,
    mouse: Option<(f32, f32)>,
    /// The Wall: who has which place, and for how many it has room.
    seats: Vec<u64>,
    room: usize,
    /// The same of the other wall: Now and Roblox Player have one each.
    others: (Vec<u64>, usize),
    /// Who was stopped or lost, since when, and where he stood.
    lost: Vec<(Job, i64, (f32, f32))>,
    /// What the footer says, and while it goes, what it said last.
    feet: Vec<Need>,
    /// Whose place at the right it is, until it is closed.
    shown: Option<u64>,
    town: town::Keep,
    strolls: bool,
}

impl Ui {
    /// Is it a game from a shop, and no Roblox Player?
    pub fn is_game(&self, pid: u32) -> bool {
        let mut games = self.both.running.iter().filter(|j| is_game(j.id));
        games.any(|j| j.pictures.iter().any(|p| p.film == pid))
    }
    // ---- What comes in

    pub fn take(&mut self, mut data: Data, now: i64) {
        let player = data.player;
        let side = if player { &mut self.player } else { &mut self.data };
        let old = std::mem::take(side);
        // Who closes a job still sees it go.
        if self.open.is_none() && self.shown.is_some() {
            data.open = old.open.clone();
        }
        // Who left no result just goes, but not from one moment to the next.
        self.lost.retain(|l| now - l.1 < LEAVE);
        let kind = if self.view() == View::Wall { "tile" } else { "row" };
        for j in old.running.iter().chain(&old.free).chain(&old.others) {
            let there = |n| self.mv.all.get(&(kind, j.id, n)).map(|g| g.0.to);
            if let (Some(x), Some(y)) = (there(0), there(1))
                && data.running.iter().chain(&data.free).chain(&data.others).all(|r| r.id != j.id)
                && data.ended.iter().all(|e| e.job.id != j.id)
            {
                self.lost.push((j.clone(), now, (x, y)));
            }
        }
        self.stopping = self.stopping.filter(|s| !s.1 || is_player(s.0) != player);
        // It has ended after all: that it could not be stopped is no news any more.
        let runs = |d: &Data| d.running.iter().any(|j| Some(j.id) == self.open);
        if runs(&old) && !runs(&data) {
            self.says.clear();
        }
        let runs = |id: &u64| data.running.iter().any(|j| j.id == *id);
        self.sure = self.sure.filter(|id| is_player(*id) != player || runs(id));
        let choice = &mut self.pausing[usize::from(player)];
        *choice = choice.filter(|p| p.0 != data.paused && now < p.1);
        if player {
            self.player = Rc::new(data);
        } else {
            self.take_kit(data);
        }
        self.both = Rc::new(with_players(&self.data, &self.player));
        if let Some(Sheet::Big(b)) = &mut self.sheet {
            b.follow(&self.both);
            // Of a game that was only filmed nothing is left to show.
            if !b.runs && b.all.iter().all(Picture::no_file) {
                self.close();
            }
        }
        // Only the reading of its own folder says that the open job is gone.
        if self.open.is_some_and(|id| id == QUEUE || is_player(id) == player)
            && self.opened(&self.here()).is_none()
        {
            self.shut();
        }
    }
    fn take_kit(&mut self, data: Data) {
        if !data.games.iter().any(|g| g.name == self.only) {
            self.only.clear();
        }
        if data.games.len() < 2 {
            self.menu = false;
        }
        let gone = match &mut self.sheet {
            Some(Sheet::Ask(a)) => {
                let same = |n: &&Ask| {
                    (n.id, &n.file, &n.place, &n.what) == (a.id, &a.file, &a.place, &a.what)
                };
                match data.asks.iter().find(same) {
                    Some(n) => {
                        // How the tests stand goes on; the pictures stay those it opened with.
                        (a.tests, a.published) = (n.tests.clone(), n.published.clone());
                        false
                    }
                    None => true,
                }
            }
            _ => false,
        };
        if gone {
            if !self.answering {
                self.says = "The question has changed or was answered elsewhere.".into();
            }
            self.close();
        }
        self.data = Rc::new(data);
        self.known = true;
    }

    /// Something is on its way, or due: draw again.
    pub fn moves(&mut self, now: i64) -> bool {
        self.mv.until > 0 || self.mv.next.is_some_and(|t| t <= now)
    }
    pub fn wake(&self, _: i64) -> Option<i64> {
        self.mv.next
    }

    /// True when he moves the Town: that will be no click.
    pub fn mouse(&mut self, at: Option<(f32, f32)>, now: i64) -> bool {
        self.mouse = at;
        at.is_some_and(|at| self.town.camera.drag(at, now))
    }
    /// Only the water and the foxes move.
    pub fn strolls(&self) -> bool {
        self.strolls
    }
    /// The Town can be seen, nothing lies over it.
    fn in_town(&self) -> bool {
        let town = self.page == Page::Now && self.view() == View::Town;
        town && self.sheet.is_none() && !self.menu && !(self.open.is_some() && self.covers())
    }
    /// The mouse takes hold of the Town, to move it or, `turns`, to turn it.
    pub fn grab(&mut self, at: (f32, f32), turns: bool) {
        if self.in_town() && self.town.camera.room.has(at) {
            self.town.camera.grab(at, turns);
        }
    }
    pub fn let_go(&mut self, now: i64) {
        self.town.camera.free(now);
    }
    /// A key that moves the Town goes down or up. False: it is none.
    pub fn steer(&mut self, key: u16, down: bool) -> bool {
        let own = matches!(self.focus, Some(Hit::Close | Hit::Menu));
        let town = self.in_town() && !own;
        self.town.camera.key(key, down && town) && town
    }
    pub fn lost_focus(&mut self) {
        self.town.camera.let_go();
    }
    pub fn down(&mut self, hit: Option<&Hit>, now: i64) {
        if hit.is_some() {
            self.mv.pressed = hit.cloned();
        }
        let to = if hit.is_some() { 1.0 } else { 0.0 };
        if self.mv.press.to != to {
            self.mv.press.go(to, 100, Curve::Ease, now);
            self.mv.ends(now + 100);
        }
        if hit.is_none() && self.still {
            self.mv.pressed = None;
        }
    }
    /// `soft`: it comes in notches. A touchpad's fingers are followed at once.
    pub fn wheel(&mut self, at: (f32, f32), by: f32, soft: bool, now: i64) {
        if self.in_town() && self.town.camera.room.has(at) {
            return self.town.camera.zoom(at, by);
        }
        // The innermost that can still go there.
        let can = |p: &&Part| {
            self.mv
                .rolls
                .get(p)
                .is_some_and(|(r, _)| r.r.has(at) && (r.at.to + by).clamp(0.0, r.reach) != r.at.to)
        };
        if let Some(part) = self.mv.order.iter().rev().find(can).copied() {
            self.go(part, by, if soft { MOVE } else { 0 }, now);
        }
    }
    fn go(&mut self, part: Part, by: f32, ms: i64, now: i64) {
        if let Some((r, _)) = self.mv.rolls.get(&part) {
            let at = r.at.get(now);
            // Who turns round goes back from what he sees, not from where it was still going.
            let from = if (r.at.to - at) * by < 0.0 { at.round() } else { r.at.to };
            self.mv.roll(part, (from + by).clamp(0.0, r.reach), ms, now);
        }
    }
    /// The bar of a part is dragged: it is there at once.
    pub fn scroll(&mut self, n: usize, to: f32, now: i64) {
        if let Some(part) = self.mv.order.get(n).copied() {
            self.mv.roll(part, to, 0, now);
        }
    }

    /// Tab went there (`Some`), or the mouse clicked somewhere.
    pub fn focus(&mut self, hit: Option<Hit>) {
        self.ring = hit.is_some();
        self.reveal = hit.clone();
        // All around a sheet is only for the mouse: Tab goes on to the other end.
        self.focus = match (hit, &self.ends) {
            (Some(Hit::Shade), Some((first, last))) => {
                Some(if self.focus.as_ref() == Some(first) { last } else { first }.clone())
            }
            (hit, _) => hit,
        };
    }
    pub fn focused(&self) -> Option<&Hit> {
        self.focus.as_ref()
    }

    /// The view of Now, then that of Roblox Player.
    pub fn kept(&self) -> String {
        let now = match self.view {
            View::List => "list",
            View::Wall => "wall",
            View::Town => "town",
        };
        format!("{now} {}", if self.listed { "list" } else { "wall" })
    }
    pub fn keep(&mut self, text: &str) {
        let mut words = text.split_whitespace();
        self.view = match words.next() {
            Some("wall") => View::Wall,
            Some("town") => View::Town,
            _ => View::List,
        };
        self.listed = words.next() == Some("list");
    }

    // ---- What he does

    fn view(&self) -> View {
        if self.page == Page::Player {
            return if self.listed { View::List } else { View::Wall };
        }
        if self.tight && self.view == View::Town { View::List } else { self.view }
    }
    /// How wide the open job is: all of a small window; in a large one what a list leaves, or its share beside pictures.
    fn pane_wide(&self) -> f32 {
        let w = self.size.0;
        let beside = match (self.page, self.view()) {
            (Page::Now | Page::Player, View::Wall | View::Town) => w * 0.28,
            _ => w - WIDE,
        };
        if self.covers() { w } else { beside.max(PANE) }
    }
    fn covers(&self) -> bool {
        self.size.0 < BESIDE
    }
    /// What the page is about: the Roblox Player's jobs, kit's, or in Now both. The Town has Studios only.
    fn here(&self) -> Rc<Data> {
        match self.page {
            Page::Player => &self.player,
            Page::Now if self.view() != View::Town => &self.both,
            _ => &self.data,
        }
        .clone()
    }
    fn paused(&self) -> bool {
        let player = self.page == Page::Player;
        self.pausing[usize::from(player)].map_or(self.here().paused, |p| p.0)
    }
    fn opened<'a>(&self, d: &'a Data) -> Option<Opened<'a>> {
        self.job(d, self.open.filter(|_| self.page != Page::Pc)?)
    }
    fn job<'a>(&self, d: &'a Data, id: u64) -> Option<Opened<'a>> {
        if id == QUEUE {
            return (!d.waiting.is_empty()).then_some(Opened::Queue);
        }
        let ended = || d.finished.iter().chain(d.ended.iter().map(|e| &e.run)).find(|r| r.id == id);
        d.running
            .iter()
            .chain(&d.free)
            .find(|j| j.id == id)
            .map(Opened::Runs)
            .or_else(|| ended().map(Opened::Ended))
    }
    fn row_hit(&self, id: u64) -> Hit {
        match (self.page, self.view(), id) {
            (Page::Now, View::Town, QUEUE) => Hit::Town(town::Hit::Waiting),
            (Page::Now, View::Town, _) => Hit::Town(town::Hit::Job(id)),
            (.., QUEUE) => Hit::Waits,
            _ => Hit::Job(id),
        }
    }
    /// A click on the open job closes it.
    fn toggle(&mut self, id: u64) -> Option<Act> {
        if self.open == Some(id) {
            return self.shut();
        }
        let page = match self.page {
            Page::Now if self.view() != View::Town => Page::Now,
            _ if is_player(id) => Page::Player,
            Page::Player | Page::Pc => Page::Now,
            page => page,
        };
        self.turn(page);
        (self.open, self.reveal) = (Some(id), Some(Hit::Job(id)));
        // Where it covers the page the focus goes into it, beside the list it stays there.
        if self.covers() {
            self.focus = Some(Hit::Close);
        }
        Some(Act::Open(self.open))
    }
    fn shut(&mut self) -> Option<Act> {
        self.sure = None;
        let id = self.open.take()?;
        if self.covers() || self.focus == Some(Hit::Close) {
            self.focus = Some(self.row_hit(id));
        }
        Some(Act::Open(None))
    }
    fn turn(&mut self, page: Page) -> Option<Act> {
        if page != self.page {
            // Now and Roblox Player are made of the same parts: nothing glides or stays scrolled from the one to the other.
            self.mv.all.retain(|n, _| ["tab", "foot", "need", "glow"].contains(&n.0));
            self.mv.rolls.clear();
            self.lost.clear();
        }
        if (page == Page::Player) != (self.page == Page::Player) {
            let mine = (std::mem::take(&mut self.seats), self.room);
            (self.seats, self.room) = std::mem::replace(&mut self.others, mine);
        }
        self.page = page;
        self.sure = None;
        self.open.take().map(|_| Act::Open(None))
    }
    /// Opens a sheet, the focus on its cross.
    fn show(&mut self, sheet: Sheet) {
        self.before = self.focus.take();
        self.focus = self.before.is_some().then_some(Hit::Back);
        (self.sheet, self.leaving, self.answering) = (Some(sheet), None, false);
    }
    fn close(&mut self) {
        if let Some(sheet) = self.sheet.take() {
            self.leaving = Some(sheet);
            self.focus = self.before.take();
        }
    }
    fn review(&mut self, id: u64) {
        if let Some(ask) = self.data.asks.iter().find(|a| a.id == id).cloned() {
            self.show(Sheet::Ask(ask));
        }
    }

    /// A click, or Enter or Space on what has the focus.
    pub fn press(&mut self, hit: &Hit, now: i64) -> Option<Act> {
        // One answer at a time: the question stays until it is written.
        if self.answering {
            return None;
        }
        self.says.clear();
        match hit {
            Hit::Page(page) => return self.turn(*page),
            Hit::View(view) => {
                match self.page {
                    Page::Player => self.listed = *view == View::List,
                    _ => self.view = *view,
                }
                // Another page, as wide as it is from the start.
                self.mv.all.remove(&("side", 0, 0));
                self.turn(self.page);
                return Some(Act::Keep);
            }
            Hit::Pause => {
                let (on, player) = (!self.paused(), self.page == Page::Player);
                let choice = &mut self.pausing[usize::from(player)];
                if choice.is_none_or(|p| p.1 < i64::MAX) {
                    *choice = Some((on, i64::MAX));
                    return Some(Act::Pause { on, player });
                }
            }
            Hit::Job(id) => return self.toggle(*id),
            Hit::Big(id) => {
                let (d, mut b) = (self.here(), Big { id: *id, ..Default::default() });
                b.follow(&d);
                if b.all.is_empty()
                    && let Some(open @ Opened::Ended(r)) = self.job(&d, *id)
                {
                    b.title = r.title.clone();
                    b.all = pictures_of(&d, &open).into_iter().cloned().collect();
                }
                if !b.all.is_empty() {
                    self.show(Sheet::Big(b));
                }
            }
            Hit::Town(hit) => match hit {
                town::Hit::Job(id) | town::Hit::Card(id) => return self.toggle(*id),
                town::Hit::Publish(id) => self.review(*id),
                town::Hit::Pc => return self.turn(Page::Pc),
                town::Hit::Fly(name) => self.town.fly(name),
                town::Hit::Whole => self.town.camera.whole(),
                town::Hit::Waiting => return self.press(&Hit::Waits, now),
                town::Hit::Game(name) => {
                    let Some(first) = self.data.running.iter().find(|j| j.game == *name) else {
                        (self.only, self.failing) = (name.clone(), false);
                        return self.turn(Page::Done);
                    };
                    (self.view, self.jump) = (View::List, Some(name.clone()));
                    self.focus = Some(Hit::Job(first.id));
                    self.turn(Page::Now);
                    return Some(Act::Keep);
                }
            },
            Hit::Waits if self.open == Some(QUEUE) => return self.shut(),
            Hit::Waits => {
                (self.open, self.sure) = (Some(QUEUE), None);
                if self.covers() {
                    self.focus = Some(Hit::Close);
                }
                return Some(Act::Open(None));
            }
            Hit::Menu => {
                self.menu = true;
                self.before = Some(Hit::Menu);
                self.focus = Some(Hit::Only(self.only.clone()));
                self.reveal = self.focus.clone();
            }
            Hit::Only(name) => {
                let act = if *name == self.only { None } else { self.turn(Page::Done) };
                self.only = name.clone();
                self.fold();
                return act;
            }
            Hit::Failing(on) => {
                self.failing = *on;
                return self.turn(Page::Done);
            }
            Hit::Fails => {
                // Those of the game that asks, or all.
                self.only = match &self.sheet {
                    Some(Sheet::Ask(a)) => a.game.clone(),
                    _ => String::new(),
                };
                self.failing = true;
                self.close();
                return self.turn(Page::Done);
            }
            Hit::Cpu(on) => self.cpu = *on,
            Hit::Turn(id) => self.need = id.clone(),
            Hit::Review(id) => self.review(*id),
            Hit::Close => return self.shut(),
            Hit::Sure(id) => {
                self.sure = Some(*id);
                // It stands in the same place: a second Enter stops nothing.
                self.focus = self.focus.take().map(|_| Hit::Cancel);
            }
            Hit::Cancel => {
                let id = self.sure.take();
                self.focus = self.focus.take().and(id).map(Hit::Sure);
            }
            Hit::Stop(id) => {
                (self.sure, self.stopping) = (None, Some((*id, false)));
                return Some(Act::Stop(*id));
            }
            Hit::Shade if self.menu => {
                if !self.mouse.is_some_and(|m| self.menu_at.has(m)) {
                    self.fold();
                }
            }
            Hit::Shade => {
                let over = self.mouse.is_some_and(|m| self.menu_at.has(m));
                if !over {
                    self.close();
                }
            }
            Hit::Back => self.close(),
            Hit::Answer(yes) => {
                if let Some(Sheet::Ask(ask)) = &self.sheet
                    && !(*yes && ask.tests.silent)
                {
                    self.answering = true;
                    return Some(Act::Respond { ask: ask.clone(), yes: *yes });
                }
            }
            Hit::SetUp => self.show(Sheet::Phone),
            Hit::Phone(on) => return Some(Act::Phone(*on)),
            Hit::Guard(turn) => {
                if self.stands(turn.0) != Some(turn.1) {
                    self.turning.retain(|t| t.0 != turn.0);
                    self.turning.push(*turn);
                    return Some(Act::Guard(*turn));
                }
            }
            Hit::Login(who) => {
                if !self.signs(*who) {
                    self.signing.push(*who);
                    return Some(Act::Login(*who));
                }
            }
            Hit::Link(true) => return Some(Act::Link),
            Hit::Link(false) => {
                self.link.clear();
                // Its cross is gone with it.
                self.focus = self.focus.take().map(|_| Hit::Link(true));
            }
            Hit::Join(id) => {
                if !self.link.is_empty() && self.under_way(*id).is_none() {
                    self.moving.push((*id, "Joining"));
                    return Some(Act::Join(*id, self.link.clone()));
                }
            }
            Hit::Leave(id) => {
                if self.under_way(*id).is_none() {
                    self.moving.push((*id, "Leaving"));
                    return Some(Act::Leave(*id));
                }
            }
            Hit::Paste => return Some(Act::Address(String::new())),
            Hit::Code => return Some(Act::Code),
            Hit::Forget(id) => return Some(Act::Forget(*id)),
            Hit::Text => {}
        }
        None
    }
    /// The list of games closes.
    fn fold(&mut self) {
        self.menu = false;
        self.focus = self.before.take();
    }

    /// What no focused spot has taken.
    pub fn key(&mut self, key: Key, now: i64) -> Option<Act> {
        if self.menu {
            let names = self.names();
            let at = names.iter().position(|n| self.focus == Some(Hit::Only(n.clone())));
            let to = match (key, at) {
                (Key::Escape, _) => {
                    self.fold();
                    return None;
                }
                (Key::Enter, Some(i)) => return self.press(&Hit::Only(names[i].clone()), now),
                (Key::Up, Some(i)) => i.saturating_sub(1),
                (Key::Down, Some(i)) => (i + 1).min(names.len() - 1),
                (Key::PageUp | Key::Home, _) => 0,
                (Key::PageDown | Key::End, _) => names.len() - 1,
                (Key::Up | Key::Down, None) => 0,
                _ => return None,
            };
            self.focus = Some(Hit::Only(names[to].clone()));
            self.reveal = self.focus.clone();
            return None;
        }
        let part = if self.sheet.is_some() {
            Some(Part::Sheet)
        } else {
            let pane = self.open.filter(|_| self.covers() || self.focus == Some(Hit::Close));
            pane.map(Part::Pane).filter(|p| self.mv.order.contains(p)).or_else(|| {
                // Under the players the accounts scroll for themselves: when the focus is there.
                let low = matches!(
                    self.focus,
                    Some(Hit::Login(Some(_)) | Hit::Link(_) | Hit::Join(_) | Hit::Leave(_))
                );
                let pages = self.mv.order.iter().filter(|p| matches!(p, Part::Page(_)));
                pages.copied().min_by_key(|p| (*p == ACCOUNTS) != low)
            })
        };
        let page = part.and_then(|p| self.mv.rolls.get(&p)).map_or(0.0, |r| r.0.r.h - 40.0);
        let by = match key {
            Key::Escape if self.sheet.is_some() => {
                if self.answering {
                    return None;
                }
                self.says.clear();
                self.close();
                return None;
            }
            Key::Escape if self.sure.is_some() => return self.press(&Hit::Cancel, now),
            Key::Escape => return self.shut(),
            Key::NextPage | Key::LastPage if self.sheet.is_some() => return None,
            Key::NextPage | Key::LastPage => {
                let all = [Page::Now, Page::Player, Page::Done, Page::Pc];
                let step = if key == Key::NextPage { 1 } else { all.len() - 1 };
                return self.turn(all[(self.page as usize + step) % all.len()]);
            }
            Key::Down if self.focus == Some(Hit::Menu) => return self.press(&Hit::Menu, now),
            Key::Enter => return None,
            Key::Home if self.in_town() => return self.press(&Hit::Town(town::Hit::Whole), now),
            Key::Up => -40.0,
            Key::Down => 40.0,
            Key::PageUp => -page.max(40.0),
            Key::PageDown => page.max(40.0),
            Key::Home => f32::MIN,
            Key::End => f32::MAX,
        };
        if let Some(part) = part {
            self.go(part, by, MOVE, now);
        }
        None
    }

    /// How it went.
    pub fn said(&mut self, act: Act, done: Result<(), String>, now: i64) {
        let ok = done.is_ok();
        let late = |id| self.data.running.iter().chain(&self.player.running).all(|j| j.id != id);
        let late = matches!(act, Act::Stop(id) if late(id));
        match act {
            Act::Respond { .. } => {
                self.answering = false;
                if ok {
                    self.close();
                }
            }
            Act::Pause { on, player } => {
                self.pausing[usize::from(player)] = ok.then_some((on, now + 3000));
            }
            Act::Stop(id) => {
                if self.stopping.is_some_and(|s| s.0 == id) {
                    self.stopping = ok.then_some((id, true));
                }
                if ok && self.open == Some(id) {
                    self.shut();
                }
            }
            Act::Login(who) => self.signing.retain(|s| *s != who),
            Act::Join(id, _) | Act::Leave(id) => self.moving.retain(|m| m.0 != id),
            _ => {}
        }
        if let Err(e) = done
            && !late
        {
            // It can come when another job is open.
            let mut all = self.data.running.iter().chain(&self.player.running);
            let other = all.find(|j| act == Act::Stop(j.id) && self.open != Some(j.id));
            self.says = other.map_or(e.clone(), |j| format!("“{}”: {e}", j.title));
        }
    }

    /// What `live` says, asked for nothing more or to turn a switch. What did not work leaves that where it was.
    pub fn guard(&mut self, turn: Option<Turn>, got: Option<Result<Guard, String>>) {
        // One from before his click leaves his choice standing: the answer to that one follows.
        self.turning.retain(|t| Some(*t) != turn);
        match got {
            None => self.guard = None,
            Some(Ok(g)) => self.guard = Some(g),
            Some(Err(why)) if turn.is_some() => self.says = upper(&why),
            Some(Err(why)) => self.guard.get_or_insert_default().says = upper(&why),
        }
    }
    /// Where a switch of `live` stands, as he sees it.
    fn stands(&self, which: Switch) -> Option<bool> {
        let turned = self.turning.iter().find(|t| t.0 == which).map(|t| t.1);
        turned.or(self.guard.as_ref().and_then(|g| match which {
            Switch::Several => g.on,
            Switch::Window => g.window,
        }))
    }
    /// What he copied. Other text than a link is not shown and not kept.
    pub fn link(&mut self, copied: &str) {
        match link(copied) {
            Some(link) => self.link = link.into(),
            None => self.says = "First copy a game link or an invite link".into(),
        }
    }
    /// A link is of no use to a `live` that knows no window, nor without an account.
    fn links(&self) -> bool {
        let some = |g: &Guard| g.window.is_some() && g.accounts.iter().flatten().next().is_some();
        self.guard.as_ref().is_some_and(some)
    }
    /// Ctrl+V means the link.
    pub fn takes_link(&self) -> bool {
        self.page == Page::Player && self.sheet.is_none() && self.links()
    }
    fn under_way(&self, id: u64) -> Option<&'static str> {
        self.moving.iter().find(|m| m.0 == id).map(|m| m.1)
    }
    /// Is its sign-in window open? He may have opened it before this window was.
    fn signs(&self, who: Option<u64>) -> bool {
        let says = |g: &Guard| match who {
            None => g.signing,
            Some(_) => g.accounts.iter().flatten().any(|a| Some(a.id) == who && a.signing),
        };
        self.signing.contains(&who) || self.guard.as_ref().is_some_and(says)
    }
    pub fn on_players(&self) -> bool {
        self.page == Page::Player
    }

    /// For `--shot`. What is to be read for it comes back as `Act::Open`.
    pub fn page(&mut self, name: &str, _: i64) -> Option<Act> {
        // "playerjob" is there what "job" is in Now.
        let (page, name) = match name.strip_prefix("player") {
            Some(name) => (Page::Player, if name.is_empty() { "wall" } else { name }),
            None => (Page::Now, name),
        };
        (self.sheet, self.menu) = (None, false);
        self.turn(page);
        self.listed = page == Page::Player && name == "list";
        let d = self.here();
        let mut open = None;
        match name {
            "wall" | "big" => self.view = View::Wall,
            "town" => self.view = View::Town,
            "done" => self.page = Page::Done,
            "failing" | "fail" => {
                if page == Page::Now {
                    (self.page, self.failing) = (Page::Done, true);
                }
                let bad = d.finished.iter().filter(|r| !r.ok);
                open = bad.max_by_key(|r| r.stuck.is_some()).map(|r| r.id);
                open = open.filter(|_| name == "fail");
            }
            "donejob" => {
                self.page = Page::Done;
                open = d.finished.first().map(|r| r.id);
            }
            "pc" | "cpu" => (self.page, self.cpu) = (Page::Pc, name == "cpu"),
            "phone" => {
                self.page = Page::Pc;
                self.show(Sheet::Phone);
            }
            _ => self.view = View::List,
        }
        match name {
            "job" | "stop" => open = d.running.first().map(|j| j.id),
            "review" => {
                if let Some(a) = d.asks.first() {
                    self.review(a.id);
                }
            }
            "queue" => open = (!d.waiting.is_empty()).then_some(QUEUE),
            "big" => {
                if let Some(j) = d.running.iter().find(|j| !j.pictures.is_empty()) {
                    self.press(&Hit::Big(j.id), 0);
                }
            }
            "link" | "join" => {
                self.link("https://www.roblox.com/games/920587237/Slime-Shop?privateServerLinkCode=48213377490162835517");
                let all = self.guard.iter().flat_map(|g| &g.accounts).flatten();
                if let Some(id) = all.filter(|a| a.free && name == "join").map(|a| a.id).next() {
                    self.press(&Hit::Join(id), 0);
                }
            }
            _ => {}
        }
        self.open = open;
        self.sure = open.filter(|_| name == "stop");
        open.map(|id| Act::Open(Some(id)))
    }

    // ---- What is seen

    pub fn scene(&mut self, size: (f32, f32), now: i64, m: &dyn Measure) -> Scene {
        let d = self.here();
        let mut mv = std::mem::take(&mut self.mv);
        if now >= mv.until {
            mv.until = 0;
        }
        mv.still = self.still || size != self.size;
        (mv.next, mv.turn, self.size) = (None, mv.turn + 1, size);
        mv.order.clear();
        self.lost.retain(|l| now - l.1 < LEAVE && !self.still);
        let mut p = Pen {
            s: Scene { size, ..Default::default() },
            m,
            mv,
            now,
            zone: self.data.zone,
            mouse: self.mouse.filter(|_| self.sheet.is_none() && !self.menu),
            focus: self.focus.clone(),
            ring: self.ring,
            view: vec![rect(0.0, 0.0, size.0, size.1)],
            off: (0.0, 0.0),
            page: size.0,
            parts: vec![],
            reveal: self.reveal.take(),
            want: None,
            mute: false,
            films: self.films.clone(),
        };
        self.header(&mut p, &d);
        // The player's first reading comes a moment after the window.
        if if self.page == Page::Player { d.player } else { self.known } {
            self.body(&mut p, &d);
        }
        self.over(&mut p, &d);

        if let Some((part, r, view)) = p.want {
            let at = p.mv.rolls.get(&part).map_or(0.0, |x| x.0.at.get(now));
            // The least that brings it into sight, above all its upper edge.
            let low = (r.y + r.h - view.y - view.h).max(0.0).min((r.y - view.y).max(0.0));
            let by = if r.y < view.y { r.y - view.y } else { low };
            if by != 0.0 {
                p.mv.roll(part, at + by, MOVE, now);
            }
        }
        let is = |h: &Hit| p.s.spots.iter().any(|s| s.role != Role::Text && !s.off && s.does == *h);
        self.focus = self.focus.take().filter(is);
        let turn = p.mv.turn;
        p.mv.all.retain(|_, g| g.1 == turn);
        p.mv.rolls.retain(|_, r| r.1 == turn);
        self.mv = p.mv;
        p.s
    }

    /// Tabs at the left; the views and the pause at the right.
    fn header(&mut self, p: &mut Pen, d: &Data) {
        let mut x = 12.0;
        for (page, name) in [
            (Page::Now, "Now"),
            (Page::Player, "Roblox Player"),
            (Page::Done, "Finished"),
            (Page::Pc, "This PC"),
        ] {
            let (w, does, on) = (p.wide(name, Type::Body), Hit::Page(page), self.page == page);
            let r = rect(x, 0.0, w + 24.0, HEADER);
            let lit = p.glow(&does, if on || p.over(r) { 1.0 } else { 0.0 });
            p.text(x + 12.0, 14.0, w, name, Type::Body, mix(SOFT, INK, lit));
            if on {
                let left = p.mv.to(("tab", 0, 0), x + 12.0, p.now);
                let wide = p.mv.to(("tab", 0, 1), w, p.now);
                p.fill(rect(left, 42.0, wide, 2.0), 0.0, INK);
            }
            p.ringed(r, 0.0, &does, false);
            p.spot(r, does, Role::Tab, name.into(), on, false);
            x += r.w + 8.0;
        }
        let hold = p.button_wide("Pause queue", Type::Body);
        let end = p.s.size.0 - 24.0 - hold;
        // As on a phone: the page has no Town where it has no room, and a small window has its views beside the title.
        let room = |parts: &[(&str, Hit, bool)]| end - 12.0 - p.switch_wide(parts) >= x - 12.0;
        self.tight = false;
        self.tight = !room(&self.views());
        let parts = self.views();
        self.narrow = !room(&parts);
        // Without the tool there is nothing to see and nothing to pause.
        let runs = matches!(self.page, Page::Now | Page::Player);
        if !runs || self.page == Page::Player && !d.there {
            return;
        }
        if !self.narrow {
            p.switch("view", end - 12.0 - p.switch_wide(&parts), 8.0, &parts);
        }
        let name = if self.paused() { "Resume" } else { "Pause queue" };
        // It keeps new jobs waiting, also before the first one comes.
        p.button(rect(end, 8.0, hold, 32.0), name, Kind::Plain, Hit::Pause, false);
        if self.page == Page::Player
            && let Some(s) = p.s.spots.last_mut()
        {
            s.name = format!("{name}, only what runs in the Roblox Player");
        }
    }
    fn views(&self) -> Vec<(&'static str, Hit, bool)> {
        let all = [("List", View::List), ("Wall", View::Wall), ("Town", View::Town)];
        let n = if self.tight || self.page == Page::Player { 2 } else { 3 };
        all[..n].iter().map(|(t, v)| (*t, Hit::View(*v), self.view() == *v)).collect()
    }
    /// The views when the header has no room for them.
    fn aside(&self) -> Vec<Aside<'static>> {
        self.narrow.then(|| Aside::Switch("view", self.views())).into_iter().collect()
    }

    fn needs(&self, d: &Data) -> Vec<Need> {
        let mut all = self.data.needs.clone();
        // What is wrong with the player's folder stands only where its players are.
        if self.page == Page::Player {
            all.splice(0..0, self.player.needs.iter().cloned());
        }
        if !self.says.is_empty() && self.opened(d).is_none() && self.sheet.is_none() {
            let (title, text) = ("That did not work".into(), self.says.clone());
            let at = usize::from(!d.error.is_empty()).min(all.len());
            all.insert(at, Need { title, text, go: Go::Nowhere });
        }
        all
    }

    fn body(&mut self, p: &mut Pen, d: &Data) {
        let (w, h) = p.s.size;
        let needs = self.needs(d);
        let (some, now) = (!needs.is_empty(), p.now);
        // The footer comes up from below, and the page makes room for it.
        let foot =
            p.mv.go(("foot", 0, 0), 0.0, if some { FOOT } else { 0.0 }, MOVE, Curve::Out, now);
        let low = h - foot.round();
        // The open job comes from the right, and the page makes room for it: one movement, there and back.
        let (open, side) = (self.opened(d).is_some(), self.pane_wide());
        let to = if open { side } else { 0.0 };
        let room = p.mv.go(("side", 0, 0), 0.0, to, MOVE, Curve::Out, now).round();
        // What the open job covers is still laid out as wide as it was, but cannot be clicked.
        let wide = |room: f32| if self.covers() { w } else { w - room };
        p.page = wide(to);
        // The Town has a movement of its own.
        let town = self.page == Page::Now && self.view() == View::Town;
        let wide = if town { p.page } else { wide(room) };
        let part = rect(0.0, HEADER, wide, (low - HEADER).max(0.0));
        p.clip(rect(0.0, HEADER, w - room, part.h));
        match self.page {
            Page::Now => self.now(p, d, part, some),
            Page::Player => self.players(p, d, part, some),
            Page::Done => self.finished(p, d, part),
            Page::Pc => self.pc(p, d, part),
        }
        p.unclip();
        // Another job in the same place comes softly; the first one comes with its place.
        let from = if self.shown.is_some() { 0.3 } else { 1.0 };
        self.shown = if open { self.open } else { self.shown.filter(|_| room > 0.0) };
        if let Some(id) = self.shown {
            let r = rect(w - room, HEADER, side, part.h);
            p.fill(r, 0.0, CARD);
            let alpha = p.mv.go(("pane", id, 0), from, 1.0, FADE, Curve::Fade, now);
            if let Some(job) = &self.job(d, id) {
                p.muted(!open, |p| self.pane(p, d, job, alpha, r));
            }
        }
        self.footer(p, needs, low);
    }

    /// Title, a soft line on the same base line, switches at the right or, where they have no room, below, in as many lines as they need. Gives back the page under it.
    fn head(
        &mut self,
        p: &mut Pen,
        part: Rect,
        title: &str,
        sub: &str,
        aside: &[Aside],
        soft: u32,
    ) -> Rect {
        let (x, y, w) = (24.0, part.y + 16.0, part.w - 48.0);
        let games = self.names().iter().map(|n| p.wide(menu(n), Type::Body)).fold(0.0, f32::max);
        let one = |a: &Aside| match a {
            Aside::Menu => (games + 44.0).min(240.0),
            Aside::Switch(_, parts) => p.switch_wide(parts),
            Aside::Named(name, _, parts) => p.wide(name, Type::Body) + 8.0 + p.switch_wide(parts),
            Aside::Button(name, ..) => p.button_wide(name, Type::Body),
        };
        // A name belongs to the switch behind it, not to the one before.
        let gap = |a: &Aside| if matches!(a, Aside::Named(..)) { 24.0 } else { 12.0 };
        let wides: Vec<f32> = aside.iter().map(one).collect();
        let gaps = aside.iter().rev().skip(1).map(gap).sum::<f32>();
        let long = wides.iter().sum::<f32>() + gaps;
        let (player, some) = (self.page == Page::Player, !aside.is_empty());
        let below = some && (p.page <= NARROW || player) && 280.0 + 12.0 + long > p.page - 48.0;
        let room = if aside.is_empty() || below { w } else { w - long - 12.0 };
        let a = p.wide(title, Type::Big).min(room);
        p.text(x, y, a, title, Type::Big, INK);
        // Beside title and views there is no room for the soft line, and beside the player's switches not for a long one.
        let cut = player && some && a + 12.0 + p.wide(sub, Type::Body) > room;
        let low = !sub.is_empty() && (cut || matches!(aside, [Aside::Switch("view", _)]));
        let (left, top, ends) =
            if low { (x, y + 36.0, w) } else { (x + a + 12.0, y + 10.0, room - a - 12.0) };
        p.read(rect(x, y, room, 32.0), [title, sub].join(", ").trim_end_matches(", "));
        // What still fails opens those jobs. Finished has none of the Roblox Player's.
        let fails = if self.page == Page::Now { broken(&self.data) } else { String::new() };
        let own = p.wide(&fails, Type::Body);
        let from = p.wide(sub, Type::Body) - own;
        match sub.strip_suffix(&*fails).filter(|_| own > 0.0 && from + own + 18.0 <= ends) {
            Some(before) => {
                p.text(left, top, from, before, Type::Body, soft);
                let r = rect(left + from - 8.0, top - 4.0, own + 34.0, 28.0);
                let lit = p.lit(r, &Hit::Fails);
                p.fill(r, 6.0, mix(UP & CLEAR, UP, lit));
                p.text(left + from, top, own, &fails, Type::Body, mix(soft, INK, lit));
                p.path(NEXT, left + from + own + 8.0, top + 5.0, 1.0, 0.0, soft);
                p.ringed(r, 6.0, &Hit::Fails, false);
                p.spot(r, Hit::Fails, Role::Button, fails, false, false);
            }
            None => p.text(left, top, ends, sub, Type::Body, soft),
        }
        let under = if low { 20.0 } else { 0.0 };
        let (mut at, mut y) = if below { (x, y + 44.0 + under) } else { (x + w - long, y) };
        for (a, wide) in aside.iter().zip(wides) {
            if below && at > x && at + wide > x + w {
                (at, y) = (x, y + 40.0);
            }
            match a {
                Aside::Switch(key, parts) => p.switch(key, at, y, parts),
                Aside::Named(name, aloud, parts) => {
                    let own = p.wide(name, Type::Body);
                    p.text(at, y + 6.0, own, name, Type::Body, SOFT);
                    p.read(rect(at, y + 6.0, own, 20.0), aloud.as_str());
                    p.switch(name, at + own + 8.0, y, parts);
                }
                Aside::Button(name, does, off) => {
                    p.button(rect(at, y, wide, 32.0), name, Kind::Plain, does.clone(), *off);
                }
                Aside::Menu => {
                    let r = rect(at, y, wide, 32.0);
                    let lit = p.glow(&Hit::Menu, if p.over(r) || self.menu { 1.0 } else { 0.0 });
                    p.fill(r, 6.0, mix(UP, ON, lit));
                    let name = menu(&self.only);
                    p.text(at + 12.0, y + 6.0, wide - 44.0, name, Type::Body, INK);
                    p.path(DOWN, at + wide - 22.0, y + 11.0, 1.0, 0.0, SOFT);
                    p.ringed(r, 6.0, &Hit::Menu, false);
                    let name = format!("Game: {name}");
                    p.spot(r, Hit::Menu, Role::Button, name, false, false);
                    if self.menu {
                        self.menu_at = r;
                    }
                }
            }
            at += wide + gap(a);
        }
        let top = y + 48.0 + if below { 0.0 } else { under };
        rect(0.0, top, part.w, (part.y + part.h - top).max(0.0))
    }
    fn names(&self) -> Vec<String> {
        let games = self.data.games.iter().map(|g| g.name.clone());
        std::iter::once(String::new()).chain(games).collect()
    }

    // ---- Now

    fn now(&mut self, p: &mut Pen, d: &Data, part: Rect, needs: bool) {
        let (n, paused, view) = (d.running.len(), self.paused(), self.view());
        let left = match (paused, n) {
            (false, _) => String::new(),
            (true, 0) => "New jobs wait until you resume".into(),
            (true, n) => format!("{n} still running"),
        };
        let held = match d.held.len() {
            0 => String::new(),
            1 => "1 game stays open for the next job".into(),
            n => format!("{n} games stay open for the next job"),
        };
        let sub = dots(&[&left, &ran(d), &held, &broken(d)]);
        let title = match (paused, n) {
            (true, _) => "Paused".into(),
            (false, 0) => "Nothing is running".into(),
            (false, n) => format!("{n} running"),
        };
        if view == View::Town {
            self.town(p, d, part);
            // Anything may lie under it.
            let more = if sub.is_empty() { 24.0 } else { p.wide(&sub, Type::Body) + 60.0 };
            let w = p.wide(&title, Type::Big) + more;
            p.fill(rect(12.0, part.y + 12.0, w.min(part.w - 24.0), 40.0), 8.0, 0xe61a1a1a);
            self.head(p, part, &title, &sub, &[], SOFT);
            return;
        }
        let area = self.head(p, part, &title, &sub, &self.aside(), SOFT);
        let new = d.finished.is_empty() && d.waiting.is_empty() && d.error.is_empty();
        match view {
            _ if self.at_work(p.now, d).is_empty() => {
                if new {
                    p.hint(area, "When an agent sends a job to Roblox Studio, it shows up here.");
                } else {
                    self.rest(p, d, area);
                }
            }
            View::Wall => self.wall(p, d, area, if needs { FOOT } else { 0.0 }),
            _ => self.list(p, d, area),
        }
    }

    // ---- Roblox Player

    /// Everybody who plays, with the parts of Now.
    fn players(&mut self, p: &mut Pen, d: &Data, part: Rect, needs: bool) {
        let (busy, paused) = (d.running.len(), self.paused());
        // Those of `live` are players too, but not of this folder.
        let tests = self.guard.as_ref().is_some_and(|g| g.players > 0);
        let open = many(busy + d.free.len(), "player") + " open";
        let done = [ran(d), broken(d)];
        let (title, work) = match (paused, busy + d.free.len()) {
            (true, 0) => ("Paused".into(), "New jobs wait until you resume".into()),
            (true, _) => ("Paused".into(), dots(&[&open, &some(busy, "still at work")])),
            (false, 0) if !d.error.is_empty() || tests => ("Roblox Player".into(), String::new()),
            (false, 0) => ("No agent is playing".into(), String::new()),
            (false, _) => (open, format!("{busy} at work")),
        };
        let nobody = self.nobody(p.now, d);
        let mut aside = if nobody { vec![] } else { self.aside() };
        aside.extend(self.controls());
        let says = self.guard.as_ref().map_or("", |g| &g.says);
        let sub = if nobody { says.into() } else { dots(&[&work, says, &done[0], &done[1]]) };
        let mut area = self.head(p, part, &title, &sub, &aside, SOFT);
        if nobody && d.error.is_empty() {
            let mut y = area.y;
            if !tests {
                let t = "When an agent plays a game in Roblox, its picture and what it does show up here.";
                y = p.hint(area, t) + 24.0;
            }
            let r = Rect { y, h: (area.y + area.h - y).max(0.0), ..area };
            return p.rolled(ACCOUNTS, r, &|p, y| self.several(p, y, area) + 24.0);
        }
        // Under who plays, at the lower edge. The pictures are what the page is for: ten accounts scroll in two fifths of it.
        let long = p.dry(|p| self.several(p, 0.0, area));
        let long = long.min((area.h * 0.4).max(68.0));
        let low = Rect { y: area.y + area.h - 16.0 - long, h: long, ..area };
        let row = if long > 0.0 { long + 28.0 } else { 0.0 };
        area.h = (area.h - row).max(0.0);
        if self.view() == View::List {
            self.list(p, d, area);
        } else {
            self.wall(p, d, area, row + if needs { FOOT } else { 0.0 });
        }
        if long > 0.0 {
            p.rolled(ACCOUNTS, low, &|p, y| self.several(p, y, area));
        }
    }
    /// What the tool `live` has to turn, beside the title. A new account cannot be added twice at once.
    fn controls(&self) -> Vec<Aside<'static>> {
        let Some(g) = &self.guard else { return vec![] };
        let turns = |which, name, ways: [&'static str; 2]| {
            let stands = self.stands(which);
            let parts = [(ways[0], false), (ways[1], true)]
                .map(|(name, on)| (name, Hit::Guard((which, on)), stands == Some(on)));
            let how = stands.map_or("not known".into(), |on| lower(ways[usize::from(on)]));
            Aside::Named(name, format!("{name}, {how}"), parts.into())
        };
        let mut all = vec![turns(Switch::Several, "Multi-client", ["Off", "On"])];
        if g.window.is_some() {
            // "New": those that run stay as they are.
            all.push(turns(Switch::Window, "New test players", ["Hidden", "Window"]));
        }
        if g.accounts.is_some() {
            all.push(Aside::Button("Add account", Hit::Login(None), self.signs(None)));
        }
        all
    }
    /// The link, and the test accounts of `live`. Gives back where that ends.
    fn several(&self, p: &mut Pen, mut y: f32, area: Rect) -> f32 {
        let Some(g) = &self.guard else { return y };
        let Some(all) = &g.accounts else { return y };
        let (links, ready) = (self.links(), self.links() && !self.link.is_empty());
        // All as wide as the widest: one column.
        let wide = p.button_wide("Sign in", Type::Body);
        let (x, w) = (24.0, area.w - 48.0);
        if links {
            let name = p.wide("Link", Type::Bold);
            p.fill(rect(x, y, w, 48.0), 8.0, CARD);
            p.text(x + 16.0, y + 14.0, name, "Link", Type::Bold, INK);
            let at = rect(x + w - 16.0 - wide, y + 8.0, wide, 32.0);
            let field = rect(x + 28.0 + name, at.y, at.x - 40.0 - x - name, 32.0);
            p.fill(field, 6.0, WELL);
            p.edge(field);
            // The room is for what tells one link from another.
            let short = self.link.trim_start_matches("https://").trim_start_matches("www.");
            let (says, ink, end) = match ready {
                true => (short, INK, 32.0),
                false => ("Paste a game or invite link here", SOFT, 12.0),
            };
            p.text(field.x + 12.0, y + 14.0, field.w - 12.0 - end, says, Type::Body, ink);
            p.read(field, format!("Link, {}", lower(says)));
            if ready {
                let cross = Rect { x: field.x + field.w - 32.0, w: 32.0, ..field };
                p.small(cross, Icon::Cross, "Remove the link", Hit::Link(false), false, false);
            }
            p.named(at, "Paste", "Paste a link", Hit::Link(true), false);
            // An empty field is pressed as its button is. One that is filled is not: he may only want to read it.
            if let Some(s) = p.s.spots.last_mut().filter(|s| !ready && s.does == Hit::Link(true)) {
                (s.r.x, s.r.w) = (field.x, s.r.x + s.r.w - field.x);
            }
            y += 60.0;
        }
        // Rows as in the List, 4 more apart for their buttons.
        let high = tall(p.page);
        let says = match (self.signs(None), all.is_empty(), all.iter().any(|a| a.free)) {
            (true, ..) => SIGNS,
            (_, true, _) => "For agents to play with, beside your own",
            (_, _, true) if links && !ready => "Paste a link above, then press Join",
            (_, _, false) if ready => "None is free to join",
            _ => "",
        };
        let more = if all.is_empty() { 0.0 } else { (high + 4.0) * all.len() as f32 + 4.0 };
        let (name, own) = ("Test accounts", p.wide("Test accounts", Type::Bold));
        p.fill(rect(x, y, w, 48.0 + more), 8.0, CARD);
        p.text(x + 16.0, y + 14.0, own, name, Type::Bold, INK);
        p.text(x + 28.0 + own, y + 14.0, w - 44.0 - own, says, Type::Body, SOFT);
        p.read(rect(x + 16.0, y + 14.0, own, 20.0), dots(&[name, says]));
        y += 48.0;
        for a in all {
            let (signs, word) = (self.signs(Some(a.id)), self.under_way(a.id));
            let does = word.unwrap_or(if signs { SIGNS } else { &a.does });
            let button = match a {
                _ if signs || word.is_some() => None,
                _ if a.out => Some(("Sign in", "Sign in", Hit::Login(Some(a.id)), false)),
                // Pale until there is a link: so he sees what the link is for.
                _ if a.free && links => Some(("Join", "Join as", Hit::Join(a.id), !ready)),
                _ if a.joined && links => Some(("Leave", "Leave as", Hit::Leave(a.id), false)),
                _ => None,
            };
            let mut r = rect(28.0, y + 2.0, area.w - 56.0, high);
            let at = rect(r.x + r.w - 12.0 - wide, r.y + (high - 32.0) / 2.0, wide, 32.0);
            // In one line the button stands where the folder and the time would.
            if button.is_some() && high == TWO {
                r.w -= wide + 12.0;
            }
            // Only who is seen has a time that runs, and it is not read aloud: it would be told anew each minute.
            // Who was sent from here has only this app's own folder, and "Leave" stands where the time would.
            let bare = word.is_some() || a.joined;
            let (since, folder) = if bare { (0, "") } else { (a.since, &*a.folder) };
            let time = if since > 0 && p.sees(r) { p.age(since) } else { String::new() };
            let aloud = [&*a.name, &lower(does), folder];
            let aloud = aloud.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", ");
            let does = say(Icon::None, does, SOFT);
            let row = Row { title: &a.name, does, bar: None, chat: folder, game: folder, time };
            self.row(p, r, &row, None, aloud);
            if let Some((name, aloud, hit, off)) = button {
                p.named(at, name, &format!("{aloud} {}", a.name), hit, off);
            }
            y += high + 4.0;
        }
        if all.is_empty() { y } else { y + 4.0 }
    }
    /// Nothing to see on the page Roblox Player, and nothing to pause.
    fn nobody(&self, now: i64, d: &Data) -> bool {
        self.at_work(now, d).is_empty() && d.waiting.is_empty() && !self.paused()
    }

    /// Who runs, for a moment who has just ended, and the players that are free.
    fn at_work<'a>(&self, now: i64, d: &'a Data) -> AtWork<'a> {
        let ended = d.ended.iter().filter(|e| now - e.at < STAYS);
        // One that has just ended its job is not there twice.
        // shortcut: by the time, not by its program: a second one that gets free in the same 2.5 s shows up that much later. Better once `Ended` knows its program.
        let twice = |j: &Job| ended.clone().any(|e| (e.at - j.since).abs() < STAYS);
        let free = d.free.iter().filter(|j| !twice(j)).map(|j| (j, None));
        let ended = ended.clone().map(|e| (&e.job, Some(e)));
        let mut all: AtWork =
            d.running.iter().map(|j| (j, None)).chain(ended).chain(free).collect();
        all.sort_by_key(|(j, _)| (is_free(j.id), j.since, j.id));
        all
    }
    /// How strong somebody who ended still is.
    fn going(&self, p: &mut Pen, ended: Option<&Ended>) -> f32 {
        let Some(e) = ended else { return 1.0 };
        let (fades, gone) = (e.at + STAYS - 200, e.at + STAYS);
        p.mv.change(gone);
        if self.still || p.now < fades {
            if !self.still {
                p.mv.change(fades);
            }
            return 1.0;
        }
        p.mv.ends(gone);
        1.0 - Curve::Ease.at(share(fades, 200, p.now))
    }
    fn stand(&self, j: &Job, ended: Option<&Ended>) -> Say {
        if self.stopping.is_some_and(|s| s.0 == j.id) {
            return say(Icon::None, "Stopping", SOFT);
        }
        match (ended, &j.stuck) {
            (Some(e), _) if e.run.ok => Say { grows: Some(j.id), ..say(Icon::Tick, "Passed", INK) },
            (Some(e), _) => Say { grows: Some(j.id), ..say(Icon::Cross, first(&e.run.why), INK) },
            (None, Some(s)) => say(Icon::Dot, format!("Same error {} times", s.n), INK),
            _ => say(Icon::None, &*j.does, SOFT),
        }
    }
    /// How long it has run, or ran.
    fn age(&self, p: &mut Pen, j: &Job, ended: Option<&Ended>) -> String {
        match ended {
            Some(e) => watch(e.at - j.since),
            None if is_free(j.id) => p.age(j.since),
            None => p.runs(j.since),
        }
    }
    /// For the screen reader, without the time: it would say every second.
    fn aloud(&self, j: &Job, says: &Say, ended: bool) -> String {
        let step =
            if j.of > 0 && !ended { format!("step {} of {}", j.at, j.of) } else { String::new() };
        let all = [j.player.clone(), j.title.clone(), lower(&says.text), step, j.chat.clone()];
        all.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", ")
    }

    fn row(&self, p: &mut Pen, r: Rect, row: &Row, does: Option<Hit>, name: String) {
        if !p.sees(r) {
            // Tab reaches it all the same.
            let role = if does.is_some() { Role::Row } else { Role::Text };
            return p.spot(r, does.unwrap_or(Hit::Text), role, name, false, false);
        }
        let on = matches!(does, Some(Hit::Job(id)) if self.open == Some(id));
        let plate = does.as_ref().map_or(0.0, |does| p.plate(r, does, on));
        let (x, w) = (r.x + 12.0, r.w - 24.0);
        let ink = if matches!(does, Some(Hit::Job(id)) if is_free(id)) { SOFT } else { INK };
        if r.h == ROW {
            let part = (w - 72.0 - 48.0).max(0.0) / 16.0;
            let name = (5.25 * part).min(284.0).floor();
            let b = (x + name + 16.0).round();
            let chat = (4.0 * part).min(200.0).floor();
            let c = (x + w - 72.0 - 16.0 - chat).round();
            let (y, mut at) = (r.y + 8.0, b);
            p.text(x, y, name, row.title, Type::Body, ink);
            if let Some((id, steps)) = row.bar {
                let wide = ((c - 16.0 - b) * 0.35).min(120.0).round();
                p.bar(rect(b, y + 8.0, wide, 4.0), id, steps, plate);
                at += wide + 12.0;
            }
            p.say(at, y, c - 16.0 - at, &row.does, Type::Body);
            p.text(c, y, chat, row.chat, Type::Body, SOFT);
            p.right(x + w - 72.0, y, 72.0, &row.time, Type::Body, SOFT);
        } else {
            let (y, time) = (r.y + 6.0, p.wide(&row.time, Type::Body));
            p.text(x, y, w - time - 12.0, row.title, Type::Body, ink);
            p.right(x + w - time, y, time, &row.time, Type::Body, SOFT);
            let y = y + 20.0;
            let mut long = w;
            if let Some((id, steps)) = row.bar.filter(|b| b.1.1 > 0) {
                p.bar(rect(x + w - 64.0, y + 8.0, 64.0, 4.0), id, steps, plate);
                long -= 76.0;
            } else if !row.game.is_empty() {
                let wide = p.wide(row.game, Type::Body).min((w * 0.4).floor());
                p.right(x + w - wide, y, wide, row.game, Type::Body, SOFT);
                long -= wide + 12.0;
            }
            p.say(x, y, long, &row.does, Type::Body);
        }
        let role = if does.is_some() { Role::Row } else { Role::Text };
        p.spot(r, does.unwrap_or(Hit::Text), role, name, on, false);
    }
    fn job_row(&self, p: &mut Pen, r: Rect, j: &Job, ended: Option<&Ended>) {
        let mut does = self.stand(j, ended);
        let name = self.aloud(j, &does, ended.is_some());
        let time = self.age(p, j, ended);
        let bar = Some((j.id, (j.at, if ended.is_none() { j.of } else { 0 })));
        // A narrow row has no room for the chat, but always says which player it is.
        let chat = dots(&[&j.player, &j.chat]);
        if r.h != ROW {
            does.text = dots(&[&j.player, &does.text]);
        }
        let row = Row { title: &j.title, does, bar, chat: &chat, game: "", time };
        self.row(p, r, &row, Some(Hit::Job(j.id)), name);
    }

    fn list(&mut self, p: &mut Pen, d: &Data, area: Rect) {
        let (fresh, come) = turned(p, ("list", tall(p.page) as u64, 0));
        let mut jobs = self.at_work(p.now, d);
        // Kit's first, and the Roblox players and the games under names of their own.
        let kind = |j: &Job| if self.page == Page::Now { kind(j.id) } else { 0 };
        jobs.sort_by(|a, b| kind(a.0).cmp(&kind(b.0)).then_with(|| in_order(&a.0.game, &b.0.game)));
        let split = jobs.iter().any(|j| kind(j.0) > 0);
        let named = split || jobs.iter().any(|j| j.0.game != OTHER);
        let (tall, w) = (tall(p.page), area.w.min(WIDE) - 24.0);
        let (mut y, mut names, mut rows) = (0.0, vec![], vec![]);
        for group in jobs.chunk_by(|a, b| (kind(a.0), &a.0.game) == (kind(b.0), &b.0.game)) {
            let game = &group[0].0.game;
            let whose = KINDS[kind(group[0].0)];
            let name = if split { format!("{whose} · {game}") } else { game.clone() };
            if named {
                y += if y > 0.0 { 16.0 } else { 0.0 };
                // It goes with the last one of its jobs.
                let last = group.iter().map(|j| j.1).max_by_key(|e| e.map_or(i64::MAX, |e| e.at));
                names.push((name, y, last.flatten()));
                y += NAME;
            }
            for (job, ended) in group {
                rows.push((*job, *ended, y));
                y += tall;
            }
        }
        let part = Part::Page(1);
        if let Some(game) = self.jump.take()
            && let Some(n) =
                names.iter().find(|n| [&game, &format!("{STUDIO} · {game}")].contains(&&n.0))
        {
            p.mv.roll(part, n.1, MOVE, p.now);
        }
        p.faded(come, |p| {
            self.live(p, d, area, part, (w, y), fresh, &|p, top| {
                for (game, y, last) in &names {
                    let (dx, dy, a) = p.mv.place(("name", hash(game)), (0.0, *y), fresh, p.now);
                    let a = a * self.going(p, *last);
                    p.faded((dx, dy, a), |p| p.heading(24.0, top + y, w - 24.0, game));
                }
                for (job, ended, y) in &rows {
                    let (dx, dy, a) = p.mv.place(("row", job.id), (12.0, *y), fresh, p.now);
                    let a = a * self.going(p, *ended);
                    p.faded((dx, dy, a), |p| {
                        self.job_row(p, rect(12.0, top + y, w, tall), job, *ended);
                    });
                }
                self.ghosts(p, |p, job, (x, y)| {
                    self.job_row(p, rect(x, top + y, w, tall), job, None);
                });
            });
        });
    }
    /// Nobody works: what ended last, and who waits.
    fn rest(&mut self, p: &mut Pen, d: &Data, area: Rect) {
        let runs: Vec<&Run> = d.finished.iter().take(5).collect();
        let (fresh, come) = turned(p, ("rest", tall(p.page) as u64, 0));
        let long = if runs.is_empty() { 0.0 } else { NAME + tall(p.page) * runs.len() as f32 };
        let w = area.w.min(WIDE) - 24.0;
        p.faded(come, |p| {
            self.live(p, d, area, Part::Page(4), (w, long), fresh, &|p, top| {
                if !runs.is_empty() {
                    p.heading(24.0, top, w - 24.0, "Last finished");
                    self.ended(p, &runs, area.w, top + NAME, fresh);
                }
            });
        });
    }
    /// Who was stopped or lost fades where he stood.
    fn ghosts(&self, p: &mut Pen, draw: impl Fn(&mut Pen, &Job, (f32, f32))) {
        for (job, since, at) in &self.lost {
            p.mv.ends(since + LEAVE);
            let alpha = 1.0 - Curve::Fade.at(share(*since, LEAVE, p.now));
            p.muted(true, |p| p.faded((0.0, 0.0, alpha), |p| draw(p, job, *at)));
        }
    }

    /// A page of jobs, `long` points high and `wide` wide, and below it who waits: at the lower edge while the jobs scroll.
    #[allow(clippy::too_many_arguments)]
    fn live(
        &self,
        p: &mut Pen,
        d: &Data,
        area: Rect,
        part: Part,
        (wide, long): (f32, f32),
        fresh: bool,
        body: &dyn Fn(&mut Pen, f32),
    ) {
        let line = if d.waiting.is_empty() { 0.0 } else { QUEUED };
        let at = p.scrolled(part, area, long + line);
        let mut end = area.y + area.h;
        if line > 0.0 {
            // It glides with the jobs above it.
            let ms = if fresh { MOVE } else { 0 };
            let long = p.mv.go(("waits", 0, 0), long, long, ms, Curve::Out, p.now);
            end = (area.y + long - at).min(end - line).max(area.y).round();
        }
        p.clip(rect(area.x, area.y, area.w, end - area.y));
        p.parts.push(part);
        body(p, area.y - at);
        p.parts.pop();
        p.unclip();
        p.goes_on(Rect { w: wide + 24.0, ..area }, at);
        if line > 0.0 {
            p.clip(rect(area.x, end, area.w, area.y + area.h - end));
            let r = rect(12.0, end + 6.0, area.w.min(WIDE) - 24.0, ROW);
            p.fill(rect(12.0, end + 2.0, wide, 1.0), 0.0, UP);
            p.plate(r, &Hit::Waits, self.open == Some(QUEUE));
            let say = match line_up(d).nth(1) {
                None => line_up(d).map(|w| w.1).collect(),
                Some(_) => format!("{} waiting · {}", who_waits(d), reasons(d)),
            };
            let long = p.wide(&say, Type::Body).min(r.w - 44.0);
            p.text(24.0, r.y + 8.0, long, &say, Type::Body, SOFT);
            p.path(NEXT, 34.0 + long, r.y + 13.0, 1.0, 0.0, SOFT);
            p.spot(r, Hit::Waits, Role::Row, say, self.open == Some(QUEUE), false);
            p.unclip();
        }
    }
    /// Who waits, opened like a job: fifty that wait for the same are one thing to read, so what they wait for stands over them.
    fn queue(&self, p: &mut Pen, d: &Data, x: f32, y: f32, w: f32) -> f32 {
        let (top, title) = (y + 16.0, format!("{} waiting", who_waits(d)));
        let mut y = top + p.lines(rect(x, top, w - 32.0, 0.0), &title, Type::Big, INK, 1.0, false);
        let alone = d.waiting.len() == 1;
        if alone {
            p.text(x, y, w, &d.waiting[0].on, Type::Body, SOFT);
            p.read(rect(x, top, w, y + 20.0 - top), format!("{title} {}", d.waiting[0].on));
            y += 32.0;
        } else {
            p.read(rect(x, top, w, y - top), title);
            // All reasons first: the number over a group is not the whole.
            let all = reasons(d);
            y += p.lines(rect(x, y, w, 0.0), &all, Type::Body, SOFT, 3.0, false);
            p.read(rect(x, y - 20.0, w, 20.0), all);
        }
        for all in &d.waiting {
            if !alone {
                p.right(x, y + 16.0, w, &count(all.jobs.len()), Type::Body, SOFT);
                p.heading(x, y + 16.0, w - 60.0, &upper(&all.on));
                y += 16.0 + NAME;
            }
            for j in all.jobs.iter().take(100) {
                let r = rect(x - 12.0, y, w + 24.0, TWO);
                let whose = from(&j.game, &j.chat);
                let name = format!("{}, waiting, {whose}", j.title);
                // Only who is seen has a time that runs.
                let time = if p.sees(r) { p.age(j.since) } else { String::new() };
                let does = say(Icon::None, whose, SOFT);
                let row = Row { title: &j.title, does, bar: None, chat: "", game: "", time };
                self.row(p, r, &row, None, name);
                y += TWO;
            }
            if all.jobs.len() > 100 {
                let more = format!("and {} more", count(all.jobs.len() - 100));
                p.text(x, y + 8.0, w, &more, Type::Body, SOFT);
                y += ROW;
            }
        }
        y + 24.0
    }

    /// Who runs keeps his place. A place that gets free is filled by a new job, else by the last one.
    /// A new job waits until who has just ended has left: else the wall is one larger for that moment, and all move.
    fn seated(&mut self, all: &AtWork) {
        let ids = || all.iter().map(|j| j.0.id);
        let is = |id: &u64| ids().any(|i| i == *id);
        let mut come: std::collections::VecDeque<u64> =
            ids().filter(|id| !self.seats.contains(id)).collect();
        for seat in &mut self.seats {
            if !is(seat) {
                *seat = come.pop_front().unwrap_or(0);
            }
        }
        let ended = all.iter().filter(|j| j.1.is_some()).count();
        let most = ended.max(ids().count() - ended);
        come.truncate(most.saturating_sub(self.seats.len()));
        self.seats.extend(come);
        while let Some(i) = self.seats.iter().position(|s| *s == 0) {
            self.seats.swap_remove(i);
        }
    }
    /// `under`: how much of the window something below it takes.
    fn wall(&mut self, p: &mut Pen, d: &Data, area: Rect, under: f32) {
        let (mut theirs, mut all): (AtWork, AtWork) =
            self.at_work(p.now, d).into_iter().partition(|j| is_player(j.0.id));
        // Each player has a place of its own, "Player 10" after "Player 9". Its next job waits there until the one that ended has left.
        let ended: Vec<&str> =
            theirs.iter().filter(|j| j.1.is_some()).map(|j| &*j.0.player).collect();
        theirs.retain(|j| j.1.is_some() || !ended.contains(&&*j.0.player));
        theirs.sort_by_key(|j| (kind(j.0.id), j.0.player.len(), &j.0.player));
        self.seats.retain(|id| !is_player(*id));
        self.seated(&all);
        // How many there are of each kind.
        let games = theirs.iter().filter(|j| is_game(j.0.id)).count();
        let kinds = [self.seats.len(), theirs.len() - games, games];
        // In Now each kind has a name over it, as soon as there is more than kit's.
        let split = self.page == Page::Now && !theirs.is_empty();
        self.seats.extend(theirs.iter().map(|j| j.0.id));
        all.append(&mut theirs);
        // One job less does not change the size.
        let n = self.seats.len();
        if n > self.room || n + 1 < self.room {
            self.room = n;
        }
        // Three to six in a row: the fewest with which all fit, while a picture stays 200 wide. To fit it may get as low as 2.3 : 1.
        let w = p.page - 24.0;
        let most = ((w / 224.0) as usize).clamp(1, 6);
        let line = if d.waiting.is_empty() { 0.0 } else { QUEUED };
        let named = kinds.iter().filter(|n| **n > 0).count() as f32;
        let names = if split { named * (NAME + 16.0) - 16.0 } else { 0.0 };
        let high = p.s.size.1 - 112.0 - line - under - names;
        let within = |cols: usize| w / cols as f32 - 24.0;
        let title = |cols| {
            // Less the time beside it.
            let two = |j: &(&Job, _)| p.wide(&j.0.title, Type::Bold) > within(cols) - 44.0;
            (self.page == Page::Player || within(cols) < SMALL) && all.iter().any(two)
        };
        // By the width, not by the words: a step more or less moves nothing. A player and his game need both lines.
        let apart = |cols| self.page == Page::Player || split || within(cols) < SMALL;
        let below = |cols| {
            64.0 + if title(cols) { 20.0 } else { 0.0 } + if apart(cols) { 16.0 } else { 0.0 }
        };
        let tile = |cols, flat: f32| within(cols) / flat + below(cols);
        let rows = |cols| match split {
            true => kinds.iter().map(|n| n.div_ceil(cols)).sum::<usize>() as f32,
            false => self.room.div_ceil(cols) as f32,
        };
        let mut cols = most.min(3);
        while cols < most && rows(cols) * tile(cols, 2.3) > high {
            cols += 1;
        }
        let two = (title(cols), apart(cols));
        let (each, natural) = (w / cols as f32, tile(cols, 16.0 / 9.0));
        let fits = (high / rows(cols).max(1.0)).floor();
        let tall = if fits >= tile(cols, 2.3) { natural.min(fits) } else { natural };
        let (fresh, come) = turned(p, ("wall", 0, 0));
        // Where the name of each kind stands; its tiles are below.
        let mut from = [0.0; 3];
        for k in 1..3 {
            let high = NAME + (kinds[k - 1].div_ceil(cols) as f32 * tall).round() + 16.0;
            from[k] = from[k - 1] + if kinds[k - 1] > 0 { high } else { 0.0 };
        }
        let seat = |mut i: usize| {
            let (mut k, mut top) = (0, 0.0);
            if split {
                while k < 2 && i >= kinds[k] {
                    (i, k) = (i - kinds[k], k + 1);
                }
                top = from[k] + NAME;
            }
            let (x, y) = ((i % cols) as f32, (i / cols) as f32);
            let (a, b) = ((12.0 + x * each).round(), (12.0 + (x + 1.0) * each).round());
            let (c, e) = ((y * tall).round(), ((y + 1.0) * tall).round());
            rect(a, top + c, b - a, e - c)
        };
        let find = |id: &u64| all.iter().find(|j| j.0.id == *id);
        let tiles: Vec<_> = self.seats.iter().filter_map(find).enumerate().collect();
        let long = tiles.last().map(|t| seat(t.0)).map_or(0.0, |r| r.y + r.h);
        p.faded(come, |p| {
            self.live(p, d, area, Part::Page(2), (area.w - 24.0, long), fresh, &|p, top| {
                for k in (0..3).filter(|k| split && kinds[*k] > 0) {
                    let (name, y) = (KINDS[k], from[k]);
                    let (dx, dy, a) = p.mv.place(("name", hash(name)), (0.0, y), fresh, p.now);
                    p.faded((dx, dy, a), |p| p.heading(24.0, top + y, area.w - 48.0, name));
                }
                let mut all = vec![];
                for (i, (job, ended)) in &tiles {
                    let (r, ms) = (seat(*i), if fresh { MOVE } else { 0 });
                    p.wants(rect(r.x, top + r.y, r.w, r.h), &Hit::Job(job.id));
                    let (name, open) = (|n| ("tile", job.id, n), self.open.or(self.shown));
                    let (open, turn) = (open == Some(job.id), p.mv.turn);
                    let was = |n| p.mv.all.get(&name(n)).map_or(0.0, |g| g.0.to);
                    let cell = |x: f32, y: f32, w: f32, h: f32| ((x / w).floor(), (y / h).round());
                    // Who gets another seat comes there anew: he does not fly over all the others. Only the opened one is followed.
                    if fresh
                        && !open
                        && was(4) > 0.0
                        && cell(was(0), was(1), was(3), was(4)) != cell(r.x, r.y, r.w, r.h)
                    {
                        for (n, v) in (0..).zip([r.x, r.y - 8.0, 0.3, r.w, r.h]) {
                            p.mv.all.insert(name(n), (Glide::at(v), turn));
                        }
                        p.mv.go(name(2), 0.3, 1.0, FADE, Curve::Fade, p.now);
                    }
                    let by = p.mv.place(("tile", job.id), (r.x, r.y), fresh, p.now);
                    let w = p.mv.go(name(3), r.w, r.w, ms, Curve::Out, p.now);
                    let h = p.mv.go(name(4), r.h, r.h, ms, Curve::Out, p.now);
                    let over = if (by.0, by.1) == (0.0, 0.0) { 0 } else { 1 + u8::from(open) };
                    all.push((over, by, rect(r.x, top + r.y, w, h), *job, *ended));
                }
                // Who goes to another place passes over the others, the opened one over all.
                all.sort_by_key(|t| t.0);
                for (over, (dx, dy, a), r, job, ended) in all {
                    let a = a * self.going(p, ended);
                    p.faded((dx, dy, a), |p| {
                        if over > 0 {
                            p.fill(r, 8.0, BG);
                        }
                        self.tile(p, r, job, ended, two);
                    });
                }
                self.ghosts(p, |p, job, (x, y)| {
                    self.tile(p, rect(x, top + y, seat(0).w, seat(0).h), job, None, two);
                });
            });
        });
    }
    /// On every page the same: the picture, its title and how long it runs, whose it is and what it does. `two`: with room for two lines of title, and for two below it.
    fn tile(
        &self,
        p: &mut Pen,
        r: Rect,
        j: &Job,
        ended: Option<&Ended>,
        (two, apart): (bool, bool),
    ) {
        let says = self.stand(j, ended);
        let (does, on, free) = (Hit::Job(j.id), self.open == Some(j.id), is_free(j.id));
        let name = self.aloud(j, &says, ended.is_some());
        let mut big = None;
        if p.sees(r) {
            let plate = p.plate(r, &does, on);
            let (x, w) = (r.x + 12.0, r.w - 24.0);
            let below = if two { 20.0 } else { 0.0 } + if apart { 16.0 } else { 0.0 };
            let at = rect(x, r.y + 8.0, w, r.h - 64.0 - below);
            let all = pictures(j, ended);
            if all.is_empty() {
                // Under the mouse the plate has the field's own colour.
                p.fill(at, 8.0, mix(CARD, UP, plate.min(2.0 - plate)));
                let d = self.here();
                let why = match self.fails(&d, &Opened::Runs(j)) {
                    _ if free => &j.title,
                    Some(last) if says.icon == Icon::Dot => first(&last.why),
                    _ => "No picture yet",
                };
                let low = p.m.high(why, Type::Cap, w - 32.0).min(48.0);
                let y = at.y + at.h - 12.0 - low;
                p.lines(rect(x + 16.0, y, w - 32.0, 0.0), why, Type::Cap, SOFT, 3.0, false);
            } else {
                // The few that are new are marked, not all the others: those say so when they are pointed at.
                // A game has no run before this one, and a word on each new picture would blink.
                let new = if is_game(j.id) { "" } else { "This run" };
                let when = (new, if p.over(r) { "Last run" } else { "" });
                p.picture(at, 8.0, &all, when, false);
                big = Some(at);
            }
            let mut y = at.y + at.h + 4.0;
            if ended.is_none() && !free {
                p.bar(rect(x, y, w, 4.0), j.id, (j.at, j.of), plate);
            }
            y += 8.0;
            let time = self.age(p, j, ended);
            let wide = p.wide(&time, Type::Cap);
            let long = w - wide - 12.0;
            p.right(x + w - wide, y + 2.0, wide, &time, Type::Cap, SOFT);
            if free {
                p.text(x, y, long, &j.player, Type::Body, SOFT);
            } else {
                let lines = if two { 2.0 } else { 1.0 };
                y += p.lines(rect(x, y, long, 0.0), &j.title, Type::Bold, INK, lines, false);
                let mut whose = dots(&[&j.player, &j.game]);
                if apart {
                    p.text(x, y, w, &whose, Type::Cap, SOFT);
                    p.say(x, y + 16.0, w, &says, Type::Cap);
                } else {
                    // An icon parts them as well as a dot.
                    let icon = says.icon != Icon::None;
                    whose += if icon || whose.is_empty() { "" } else { " ·" };
                    let wide = p.wide(&whose, Type::Cap).min((w * 0.6).floor());
                    p.text(x, y, wide, &whose, Type::Cap, SOFT);
                    let from = wide + if icon { 8.0 } else { 4.0 };
                    p.say(x + from, y, w - from, &says, Type::Cap);
                }
            }
        }
        p.spot(r, does, Role::Row, name, on, false);
        if let Some(at) = big {
            p.opens(at, 8.0, j.id, &j.title);
        }
    }

    fn town(&mut self, p: &mut Pen, d: &Data, room: Rect) {
        let l = &d.load;
        let (total, cpu) = (l.total.max(1.0), l.cpu.max(0.0));
        let part = |v: f64| (v / total).clamp(0.0, 1.0) as f32;
        let pc = town::Pc {
            other: part(l.used - l.studios),
            studios: part(l.studios),
            cpu: (cpu / 10.0).round() as f32 / 10.0,
            say: format!("{:.0} of {total:.0} GB · {cpu:.0}% busy", l.used),
        };
        let work = self.at_work(p.now, d);
        for e in work.iter().filter_map(|w| w.1) {
            p.mv.change(e.at + STAYS);
        }
        let (games, mut cards) = town_of(p, d, &work);
        cards.sort_by_key(|c| Some(c.job) != self.open);
        let new = town::Town {
            room,
            games,
            pc,
            waiting: d.waiting.iter().map(|w| w.jobs.len()).sum(),
            cards,
            open: self.open,
            mouse: p.mouse.filter(|m| p.view().has(*m)),
            now: p.now,
            still: p.mv.still,
        };
        // On a page that has just opened everything stands where it belongs.
        let (fresh, (.., alpha)) = turned(p, ("town", 0, 0));
        let (mv, now) = (&mut p.mv, p.now);
        let ms = if fresh { MOVE } else { 0 };
        let (ops, spots, moves) = town::town(&new, &mut self.town, p.m, &mut |name, from, to| {
            mv.go(name, from, to, ms, Curve::Out, now)
        });
        p.clip(room);
        // The sea is there at once.
        let mut ops = ops.into_iter();
        p.s.ops.extend(ops.next());
        p.faded((0.0, 0.0, alpha), |p| p.s.ops.extend(ops));
        for s in spots {
            let does = Hit::Town(s.does);
            p.ringed(inside(s.r, -2.0), 8.0, &does, false);
            p.spot(s.r, does, s.role, s.name, s.on, s.off);
            if let Some(last) = p.s.spots.last_mut() {
                last.shape = s.shape;
            }
        }
        // How to move it, until he has done it; then the way back.
        let (camera, low) = (&self.town.camera, room.y + room.h - 16.0);
        if camera.own {
            let (name, does) = ("Whole town", Hit::Town(town::Hit::Whole));
            let w = p.button_wide(name, Type::Body);
            p.button(
                rect(room.x + room.w - 16.0 - w, low - 32.0, w, 32.0),
                name,
                Kind::Plain,
                does,
                false,
            );
        } else if !camera.known && room.w >= 675.0 {
            let how = "Drag to move, right-drag to turn, scroll to zoom";
            let w = p.wide(how, Type::Cap);
            let r = rect(room.x + room.w - 32.0 - w, low - 24.0, w + 16.0, 24.0);
            p.fill(r, 6.0, 0xe61a1a1a);
            p.text(r.x + 8.0, r.y + 4.0, w, how, Type::Cap, SOFT);
        }
        p.unclip();
        // The water and the foxes alone need no more than 30 pictures a second.
        self.strolls = moves && !camera.moves && p.mv.until <= p.now;
        if moves {
            p.mv.ends(p.now + 1);
        }
    }

    // ---- Finished

    fn finished(&mut self, p: &mut Pen, d: &Data, part: Rect) {
        if d.runs.iter().all(|n| *n == 0) {
            self.head(p, part, "Nothing has finished today", "", &[], SOFT);
            return;
        }
        let all: Vec<&Run> =
            d.finished.iter().filter(|r| self.only.is_empty() || r.game == self.only).collect();
        let bad = all.iter().filter(|r| !r.ok).count();
        let shown: Vec<&Run> = all.iter().copied().filter(|r| !self.failing || !r.ok).collect();
        let title = match (self.failing, bad) {
            (true, 0) => "Nothing is failing".into(),
            (true, n) => format!("{} still failing", count(n)),
            _ => format!("{} today", many(all.len(), "job")),
        };
        let runs = format!("{} today", many(shown.iter().map(|r| r.n).sum(), "run"));
        // The runs of these few beside those of all would be two numbers for one thing.
        let (runs, failing) = if self.failing {
            (format!("of {} today", many(all.len(), "job")), String::new())
        } else {
            (runs, format!("{} still failing", count(bad)))
        };
        let game = d.games.iter().find(|g| g.name == self.only && g.all > 0);
        let todos = game.map(|g| format!("{} of {} done", g.done, many(g.all, "to-do")));
        let sub = dots(&[&runs, &failing, &todos.unwrap_or_default()]);
        let which = vec![
            ("All", Hit::Failing(false), !self.failing),
            ("Still failing", Hit::Failing(true), self.failing),
        ];
        let mut aside = vec![Aside::Switch("failing", which)];
        if d.games.len() > 1 {
            aside.insert(0, Aside::Menu);
        }
        // The switches end where the rows do.
        let list = Rect { w: part.w.min(WIDE), ..part };
        let area = Rect { w: part.w, ..self.head(p, list, &title, &sub, &aside, SOFT) };
        // Another choice is another page: rows that fly to their new places cross the ones that come.
        let which = hash((&self.only, self.failing, tall(p.page) as u64));
        let (fresh, come) = turned(p, ("done", which, 0));
        let more = shown.len().saturating_sub(200);
        p.faded(come, |p| {
            p.rolled(Part::Page(which), area, &|p, top| {
                let y = self.ended(p, &shown[..shown.len() - more], area.w, top, fresh);
                if more > 0 {
                    let t = format!("and {} more", count(more));
                    p.text(24.0, y + 8.0, list.w - 48.0, &t, Type::Body, SOFT);
                    return y + ROW + 24.0;
                }
                y + 24.0
            });
        });
    }
    /// Rows of jobs that have ended, from `top` on; gives back where they end.
    fn ended(&self, p: &mut Pen, runs: &[&Run], page: f32, top: f32, fresh: bool) -> f32 {
        let (tall, w) = (tall(p.page), page.min(WIDE) - 24.0);
        for (i, r) in runs.iter().enumerate() {
            let does = if r.ok {
                let after = format!("Passed after {}", many(r.failed, "fail"));
                say(Icon::Tick, if r.failed > 0 { &after } else { "Passed" }, SOFT)
            } else {
                say(Icon::Cross, first(&r.why), INK)
            };
            let how = if r.ok { lower(&does.text) } else { format!("failed: {}", does.text) };
            let (chat, time) = (from(&r.game, &r.chat), p.clock(r.at));
            let name = format!("{}, {how}, {chat}, {time}", r.title);
            let game = if r.game == OTHER { "" } else { &r.game };
            let row = Row { title: &r.title, does, bar: None, chat: &chat, game, time };
            let y = tall * i as f32;
            let moved = p.mv.place(("done", hash(&r.key)), (12.0, y), fresh, p.now);
            p.faded(moved, |p| {
                self.row(p, rect(12.0, top + y, w, tall), &row, Some(Hit::Job(r.id)), name);
            });
        }
        top + tall * runs.len() as f32
    }

    // ---- This PC

    fn pc(&mut self, p: &mut Pen, d: &Data, part: Rect) {
        let l = &d.load;
        let area = if l.cpu < 0.0 || l.total <= 0.0 {
            self.head(p, part, "This PC", "Measuring", &[], SOFT)
        } else {
            let which = vec![
                ("Memory", Hit::Cpu(false), !self.cpu),
                ("Processor", Hit::Cpu(true), self.cpu),
            ];
            let (title, used) = if self.cpu {
                (format!("{:.0}% busy", l.cpu), format!("{} cores", l.cores))
            } else {
                let used = format!("{:.1} of {:.0} GB used", l.used, l.total);
                (format!("{:.1} GB free", l.total - l.used), used)
            };
            let mut sub = vec![used];
            let waits = line_up(d).filter(|w| !self.cpu || w.0 == "for the processor");
            sub.extend(waits.map(|w| w.1));
            let sub = dots(&sub.iter().map(|s| &**s).collect::<Vec<_>>());
            self.head(p, part, &title, &sub, &[Aside::Switch("cpu", which)], SOFT)
        };
        let (_, come) = turned(p, ("pc", 0, 0));
        p.faded(come, |p| {
            p.rolled(Part::Page(4), area, &|p, y| {
                self.cards(p, d, rect(24.0, y, area.w - 48.0, area.h - 24.0)) + 24.0
            });
        });
    }
    /// All cards; where `r` has more room than they need, the graphs grow. Gives back where they end.
    fn cards(&self, p: &mut Pen, d: &Data, r: Rect) -> f32 {
        let Rect { x, mut y, w, h } = r;
        if d.load.cpu < 0.0 || d.load.total <= 0.0 {
            return self.way_in(p, x, y, w);
        }
        let mut top: Vec<&Game> = d.games.iter().filter(|g| g.ms > 0 && g.name != OTHER).collect();
        let (worked, some) = (top.len(), !top.is_empty());
        let whole = top.iter().map(|g| g.ms).sum::<i64>();
        top.sort_by_key(|g| std::cmp::Reverse(g.ms));
        // A wide and low window: the graph at the left over the full height, all others in a column beside it.
        let beside = w >= 1552.0 && self.size.1 <= 920.0;
        top.truncate(if beside { ((h / 2.0 - 104.0) / 56.0).max(5.0) as usize } else { 5 });
        let col = if beside { (w * 0.32).floor() } else { w };
        let two = !beside && some && w >= 652.0;
        let half = if two { ((w - 12.0) / 2.0).floor() } else { col };
        // As low as they can be, and what is left.
        let graph = if beside { 0.0 } else { p.dry(|p| self.load(p, d, x, y, w, 0.0)) + 12.0 };
        let runs = p.dry(|p| self.hours(p, d, x, y, half, 0.0));
        let time = |each: f32| if some { 68.0 + each * top.len() as f32 } else { 0.0 };
        let low = if two { runs.max(time(32.0)) } else { runs + time(32.0) };
        let gap = if some && !two { 12.0 } else { 0.0 };
        let more = (h - graph - low - gap - 60.0).max(0.0);
        // Without a run there is nothing that could grow.
        let grow = if d.runs.iter().all(|n| *n == 0) {
            0.0
        } else if beside {
            1.0
        } else {
            0.4
        };
        let low = low + (more * grow).floor();
        if beside {
            self.load(p, d, x, y, w - col - 12.0, h.max(low + gap + 60.0));
        } else {
            y +=
                self.load(p, d, x, y, w, h.max(graph + low + gap + 60.0) - low - gap - 72.0) + 12.0;
        }
        let x = x + w - col;
        let (runs, time) = if two {
            (low, low)
        } else {
            let time = (low / 2.0).min(time(64.0)).min(low - runs).max(time(32.0)).floor();
            (low - time, time)
        };
        self.hours(p, d, x, y, half, runs);
        if some {
            let y = if two { y } else { y + runs + 12.0 };
            self.time(p, &top, worked, whole, rect(x + col - half, y, half, time));
        }
        self.way_in(p, x, y + low + gap + 12.0, col)
    }
    /// The iPhone's way in, one quiet row.
    fn way_in(&self, p: &mut Pen, x: f32, y: f32, w: f32) -> f32 {
        let r = rect(x, y, w, 48.0);
        p.fill(r, 8.0, CARD);
        let name = p.wide("iPhone", Type::Bold);
        let says = match (&*self.phone.error, self.phone.on, self.phone.phones.len()) {
            ("", false, _) => "Off".into(),
            ("", true, 0) => "On, no phone yet".into(),
            ("", true, n) => {
                let last = self.phone.phones.iter().map(|f| f.2).max().unwrap_or(0);
                format!("{}, last here {} ago", many(n, "phone"), p.age(last))
            }
            (e, ..) => upper(e),
        };
        let what = if self.phone.on { "Manage" } else { "Set up" };
        let wide = p.button_wide(what, Type::Body);
        p.text(x + 16.0, y + 14.0, name, "iPhone", Type::Bold, INK);
        let left = x + 28.0 + name;
        p.text(left, y + 14.0, x + w - 28.0 - wide - left, &says, Type::Body, SOFT);
        // Without the time, which would be told anew each time it changes.
        p.read(
            rect(x + 16.0, y + 14.0, name, 20.0),
            if self.phone.on { "iPhone, on" } else { "iPhone, off" },
        );
        p.button(
            rect(x + w - 16.0 - wide, y + 8.0, wide, 32.0),
            what,
            Kind::Plain,
            Hit::SetUp,
            false,
        );
        y + 48.0
    }

    /// Memory or processor: how it is now, and today. Gives back how high the card is, at least `least`.
    fn load(&self, p: &mut Pen, d: &Data, x: f32, y: f32, w: f32, least: f32) -> f32 {
        let (l, cpu) = (&d.load, self.cpu);
        let (all, used) = if cpu { (100.0, l.cpu.min(100.0)) } else { (l.total, l.used) };
        let studios = if cpu { l.studios_cpu } else { l.studios }.min(used);
        // "+ 0.0": no Studio at all is a sum of -0.0.
        let unit =
            |v: f64| if cpu { format!("{:.0}%", v + 0.0) } else { format!("{:.1} GB", v + 0.0) };
        let (x, w) = (x + 16.0, w - 32.0);
        let keys = [
            (KIT, "Studios".into(), unit(studios)),
            (REST, "Other programs".into(), unit(used - studios)),
        ];
        let beside = w >= 480.0;
        let graph: f32 = if beside { 60.0 } else { 88.0 };
        let h = (graph + 188.0).max(least);
        p.fill(rect(x - 16.0, y, w + 32.0, h), 8.0, CARD);
        let title = if cpu { "Processor today" } else { "Memory today" };
        let wide = p.wide(title, Type::Bold);
        p.text(x, y + 16.0, wide, title, Type::Bold, INK);
        p.read(rect(x, y + 16.0, wide, 20.0), title);
        let keep = if cpu { 0.0 } else { l.stay_free };
        if keep > 0.0 {
            let t = format!("{keep} GB stay free");
            let a = p.wide(&t, Type::Cap);
            p.text(x + w - a, y + 18.0, a, &t, Type::Cap, SOFT);
            let at = x + w - a - 24.0;
            for i in 0..3 {
                p.fill(rect(at + 6.0 * i as f32, y + 25.5, 4.0, 1.0), 0.0, INK);
            }
        }
        if !beside {
            let mut x = x;
            for key in &keys {
                x += p.key(x, y + 52.0, key) + 24.0;
            }
        }
        // As wide as the longest name, with its colour before it.
        let side = if beside { 32.0 + p.wide(&keys[1].1, Type::Cap) } else { 0.0 };
        let (_, (.., alpha)) = turned(p, ("graph", u64::from(cpu), 0));
        p.faded((0.0, 0.0, alpha), |p| {
            let r = rect(x, y + graph, w - side, h - graph - 40.0);
            self.graph(p, d, r, all, keep, &unit);
            if beside {
                // In the middle of its area as it is now, one below the other.
                let at = |v: f64| r.y + r.h * (1.0 - v / all) as f32 - 16.0;
                let low = at(studios / 2.0).min(r.y + r.h - 32.0);
                let high = at((studios + used) / 2.0).min(low - 40.0);
                for ((color, name, value), y) in keys.iter().zip([low, high]) {
                    let (x, w) = (r.x + r.w + 16.0, side - 32.0);
                    p.block(rect(x, y + 4.0, 8.0, 8.0), *color);
                    p.text(x + 16.0, y, w, name, Type::Cap, INK);
                    p.text(x + 16.0, y + 16.0, w, value, Type::Cap, SOFT);
                    p.read(rect(x, y, w + 16.0, 32.0), format!("{name} {value}"));
                }
            }
        });
        h
    }
    /// Today in steps of five minutes; what was not measured is a gap.
    fn graph(
        &self,
        p: &mut Pen,
        d: &Data,
        r: Rect,
        all: f64,
        keep: f64,
        unit: &dyn Fn(f64) -> String,
    ) {
        let (bins, cpu) = (&d.load.bins, self.cpu);
        let (left, low) = (r.x + 48.0, r.y + r.h);
        let wide = r.w - 48.0;
        let last = (p.now + d.zone).div_euclid(HOUR) * HOUR - d.zone;
        let begin =
            last - (last + d.zone).rem_euclid(24 * HOUR) + first_hour(d, p.now) as i64 * HOUR;
        let to = p.now.max(begin + HOUR);
        let x = |t: i64| left + (t - begin) as f32 / (to - begin) as f32 * wide;
        let y = |v: f64| low - (v / all).clamp(0.0, 1.0) as f32 * r.h;
        let values = |b: &Bin| if cpu { (b.cpu, b.studios_cpu) } else { (b.used, b.studios) };
        let l = &d.load;
        let live = if cpu { (l.cpu, l.studios_cpu) } else { (l.used, l.studios) };
        for run in bins.chunk_by(|a, b| b.at - a.at <= 2 * STEP) {
            for (nth, color) in [REST, KIT].into_iter().enumerate() {
                let v = |b: &Bin| if nth == 0 { values(b).0 } else { values(b).1 };
                let (a, z) = (&run[0], &run[run.len() - 1]);
                // Both ends go on as steep as they came.
                let end = |e: &Bin, next: &Bin| (v(e) + (v(e) - v(next)) / 2.0).max(0.0);
                let mut points =
                    vec![(x(a.at), low), (x(a.at), y(end(a, run.get(1).unwrap_or(a))))];
                points.extend(run.iter().map(|b| (x(b.at + STEP / 2), y(v(b)))));
                // Who is still measured ends now, at the number over the graph.
                let last = if p.now - z.at <= 3 * STEP {
                    (x(p.now), y(if nth == 0 { live.0 } else { live.1.min(live.0) }))
                } else {
                    (x(z.at + STEP), y(end(z, &run[run.len().saturating_sub(2)])))
                };
                points.push(last);
                let top = points[1..].to_vec();
                points.push((last.0, low));
                // A quiet area under a clear line. First what lies under it is taken away.
                p.s.ops.push(Op::Shape { points: points.clone(), color: CARD });
                p.s.ops.push(Op::Shape { points, color: color & 0x00ff_ffff | 0x5900_0000 });
                p.stroke(top, 2.0, 0.0, color);
            }
        }
        // Over the areas, so that a big one can be read too.
        let lines = if r.h < 320.0 { 2 } else { 4 };
        for i in 0..=lines {
            let v = all * f64::from(i) / f64::from(lines);
            p.fill(rect(left, y(v).round(), wide, 1.0), 0.0, LINE);
            let t = match (cpu, i == lines) {
                (true, _) => format!("{v:.0}%"),
                (_, true) => format!("{v:.0} GB"),
                _ => format!("{v:.0}"),
            };
            p.text(r.x, y(v).round() - 9.0, 48.0, &t, Type::Cap, SOFT);
        }
        if keep > 0.0 {
            let y = y(all - keep).round() + 0.5;
            p.stroke(vec![(left, y), (left + wide, y)], 1.0, 4.0, INK);
        }
        let hours = (to - begin) as f32 / HOUR as f32;
        let every = HOUR * (hours / (r.w / 80.0).clamp(1.0, 8.0)).ceil().max(1.0) as i64;
        let mut t = (begin + d.zone + HOUR - 1).div_euclid(HOUR) * HOUR - d.zone;
        while t <= to {
            // The first one begins where the graph does, and the last place is for "now".
            if t == begin {
                p.text(left, low + 7.0, 60.0, &hour(t + d.zone), Type::Cap, SOFT);
            } else if x(t) < left + wide - 72.0 {
                let r = rect(x(t) - 30.0, low + 7.0, 60.0, 16.0);
                p.middle(r, &hour(t + d.zone), Type::Cap, SOFT);
            }
            t += every;
        }
        p.right(left + wide - 40.0, low + 7.0, 40.0, "now", Type::Cap, SOFT);
        if bins.len() < 2 {
            let none = "The graph grows while this window is open.";
            // Beside the first step, where there is more room, below the dashed line.
            let first = x(bins.first().map_or(begin, |b| b.at));
            let (from, to) = if first - left > wide / 2.0 {
                (left + 12.0, first - 12.0)
            } else {
                (first + 24.0, left + wide - 12.0)
            };
            let at = rect(from, r.y + r.h / 2.0 + 12.0, to - from, 0.0);
            p.lines(at, none, Type::Body, SOFT, 3.0, false);
        }
        let column = |b: &Bin| rect(x(b.at), r.y, x(b.at + STEP) - x(b.at), r.h);
        if let Some(b) = bins.iter().find(|b| p.over(column(b))) {
            // Rounded first: what is shown adds up.
            let by = if cpu { 1.0 } else { 10.0 };
            let round = |v: f64| (v * by).round() / by;
            let (used, studios) = (round(values(b).0), round(values(b).1));
            let all = [
                (KIT, "Studios".into(), unit(studios)),
                (REST, "Other programs".into(), unit(used - studios)),
                (WELL, "Free".into(), unit(all - used)),
            ];
            p.tip(column(b), r, &p.clock(b.at), &all);
        }
    }
    /// Runs an hour. The card is as high as it has to be, at least `least`.
    fn hours(&self, p: &mut Pen, d: &Data, x: f32, y: f32, w: f32, least: f32) -> f32 {
        let (x, w) = (x + 16.0, w - 32.0);
        let (done, failed) = (d.runs.iter().sum::<usize>(), d.fails.iter().sum::<usize>());
        let keys = [
            (REST, format!("{} passed", count(done.saturating_sub(failed))), String::new()),
            (INK, format!("{} failed", count(failed)), String::new()),
        ];
        let title = "Runs an hour";
        let long = p.wide(title, Type::Bold);
        let wides = keys.each_ref().map(|k| p.dry(|p| p.key(0.0, 0.0, k)));
        let wide = wides[0] + 24.0 + wides[1];
        let lift = if done > 0 && long + 24.0 + wide > w { 28.0 } else { 0.0 };
        let top = y + 52.0 + lift;
        let h = (top - y + if done > 0 { 128.0 } else { ROW } + 16.0).max(least);
        p.fill(rect(x - 16.0, y, w + 32.0, h), 8.0, CARD);
        p.text(x, y + 16.0, long, title, Type::Bold, INK);
        p.read(rect(x, y + 16.0, long, 20.0), title);
        if done == 0 {
            p.text(x, top + 8.0, w, "Nothing yet today", Type::Body, SOFT);
            return h;
        }
        let name = |h: usize| hour(h as i64 * HOUR);
        let last = (p.now + d.zone).div_euclid(HOUR).rem_euclid(24) as usize;
        let begin = first_hour(d, p.now);
        let all = &d.runs[begin..=last];
        let most = all.iter().copied().max().unwrap_or(0).max(1);
        // The hours share the whole width; a bar alone does not become a wall.
        let each = (w - 48.0) / all.len() as f32;
        let thick = (each * 0.75).min(96.0).round();
        let names = (48.0 / each).ceil() as usize;
        let (left, deep) = (x + 48.0, h - (top - y) - 40.0);
        let low = top + deep;
        // Round numbers, as many as have room; the last one is not under the highest bar.
        let lines = if deep < 160.0 { 3 } else { 5 };
        let mut steps = (0..).flat_map(|e| [10, 20, 25, 50].map(|n| n * 10usize.pow(e) / 10));
        let step = steps.find(|s| most.div_ceil(*s) <= lines).unwrap_or(most);
        let most = most.next_multiple_of(step);
        let tall = |n: usize| n as f32 / most as f32 * (deep - 8.0);
        for (i, n) in all.iter().enumerate() {
            let (hour_, bad, at) = (begin + i, d.fails[begin + i], left + i as f32 * each);
            let up = if bad > 0 { tall(bad).max(1.0) } else { 0.0 };
            let high = tall(*n).max(up);
            let bar = (at + (each - thick) / 2.0).round();
            p.fill(rect(bar, low - high, thick, high), 0.0, REST);
            p.fill(rect(bar, low - high, thick, up), 0.0, INK);
            // The hour that still runs is "now", as in the graph above; another name does not come near it.
            let more = all.len() - 1 - i;
            if more == 0 || i % names == 0 && more as f32 * each >= 44.0 {
                let r = rect(at + each / 2.0 - 30.0, low + 7.0, 60.0, 16.0);
                let name = if more == 0 { "now".into() } else { name(hour_) };
                p.middle(r, &name, Type::Cap, SOFT);
            }
        }
        for n in (0..=most).step_by(step) {
            let y = (low - tall(n)).round();
            p.fill(rect(left, y, w - 48.0, 1.0), 0.0, LINE);
            p.text(x, y - 9.0, 48.0, &count(n), Type::Cap, SOFT);
        }
        let column = |i: usize| rect(left + i as f32 * each, top, each, deep);
        if let Some(i) = (0..all.len()).find(|i| p.over(column(*i))) {
            let (n, bad) = (all[i], d.fails[begin + i]);
            let all = [
                (REST, "Passed".into(), count(n.saturating_sub(bad))),
                (INK, "Failed".into(), count(bad)),
            ];
            p.tip(column(i), rect(left, top, w - 48.0, deep), &name(begin + i), &all);
        }
        p.key(x + w - wide, y + 16.0 + lift, &keys[0]);
        p.key(x + w - wides[1], y + 16.0 + lift, &keys[1]);
        h
    }
    /// `whole`: the Studio time of all `worked` games. A bar is a game's share of that.
    fn time(&self, p: &mut Pen, top: &[&Game], worked: usize, whole: i64, r: Rect) {
        let (x, w) = (r.x + 16.0, r.w - 32.0);
        p.fill(r, 8.0, CARD);
        let title = "Studio time by game";
        let name = p.wide(title, Type::Bold);
        p.text(x, r.y + 16.0, name, title, Type::Bold, INK);
        p.read(rect(x, r.y + 16.0, name, 20.0), title);
        let some = if top.len() < worked { format!("top {}", top.len()) } else { String::new() };
        let t = dots(&[&some, &format!("{} in all", span(whole))]);
        p.right(x + name + 12.0, r.y + 18.0, w - name - 12.0, &t, Type::Cap, SOFT);
        let each = ((r.h - 68.0) / top.len() as f32).clamp(32.0, 64.0).floor();
        for (i, g) in top.iter().enumerate() {
            let (y, part) = (r.y + 52.0 + each * i as f32, g.ms as f32 / whole.max(1) as f32);
            // With room for it the bar gets a line of its own.
            let own = each >= 56.0;
            let at = y + ((each - if own { 32.0 } else { 20.0 }) / 2.0).floor();
            let (name, bar) = if own {
                (w - 100.0, rect(x, at + 28.0, w, 4.0))
            } else {
                (112.0, rect(x + 124.0, at + 8.0, w - 224.0, 4.0))
            };
            p.text(x, at, name, &g.name, Type::Body, INK);
            p.right(x + w - 88.0, at, 88.0, &span(g.ms), Type::Body, SOFT);
            p.fill(bar, 0.0, UP);
            p.fill(rect(bar.x, bar.y, bar.w * part, 4.0), 0.0, KIT);
            p.read(rect(x, y, w, each), format!("{}: {}", g.name, span(g.ms)));
        }
    }

    // ---- The open job

    fn pane(&self, p: &mut Pen, d: &Data, open: &Opened, alpha: f32, r: Rect) {
        let (id, running) = match open {
            // A game from a shop is its agent's to close.
            Opened::Runs(j) => (j.id, !is_free(j.id) && !is_game(j.id)),
            Opened::Ended(e) => (e.id, false),
            Opened::Queue => (QUEUE, false),
        };
        let (x, w) = (r.x + 24.0, r.w - 48.0);
        let says = if self.says.is_empty() {
            0.0
        } else {
            p.m.high(&self.says, Type::Body, w).min(100.0) + 8.0
        };
        let sure = running && self.sure == Some(id);
        // How far the question is there. Its last button stands where "Stop this job" was.
        let to = if sure { 1.0 } else { 0.0 };
        let ask = p.mv.go(("sure", id, 0), to, to, FADE, Curve::Fade, p.now);
        let more = (68.0 * ask).round();
        let buttons = if running { 32.0 + more } else { -8.0 };
        let foot = if running || says > 0.0 { 28.0 + says + buttons } else { 0.0 };
        let view = rect(r.x, r.y, r.w, (r.h - foot).max(0.0));
        let first = p.s.spots.len();
        let on = self.shows(d, open).is_some();
        p.clip(view);
        p.faded((0.0, 0.0, alpha), |p| {
            // Above a button the space below the last line is there already.
            let less = if foot > 0.0 { 16.0 } else { 0.0 };
            p.rolled(Part::Pane(id), view, &|p, y| self.words(p, d, open, x, y, w) - less);
        });
        p.unclip();
        let cross = rect(r.x + r.w - 48.0, r.y + 16.0, 32.0, 32.0);
        p.small(cross, Icon::Cross, "Close", Hit::Close, false, on);
        // Tab meets it first.
        if let Some(s) = p.s.spots.pop() {
            p.s.spots.insert(first.min(p.s.spots.len()), s);
        }
        let mut y = r.y + r.h - foot + 12.0;
        // Over the whole page no button as long as the page.
        let long = if self.covers() && w > 432.0 { 200.0 } else { w };
        if says > 0.0 {
            p.lines(rect(x, y, w, 0.0), &self.says, Type::Body, INK, 5.0, false);
            p.read(rect(x, y, w, says - 8.0), &*self.says);
            y += says;
        }
        if !running {
            return;
        }
        if ask > 0.0 {
            let body = |p: &mut Pen| {
                let (y, stop) = (y + more - 68.0, Hit::Stop(id));
                p.text(x, y, w, "Its work so far is lost.", Type::Body, SOFT);
                p.read(rect(x, y, w, 20.0), "Its work so far is lost.");
                p.button(rect(x, y + 28.0, long, 32.0), "Stop now", Kind::Edge, stop, false);
            };
            p.muted(!sure, |p| p.faded((0.0, 0.0, ask), body));
        }
        let r = rect(x, y + more, long, 32.0);
        if self.stopping.is_some_and(|s| s.0 == id) {
            p.button(r, "Stopping", Kind::Plain, Hit::Text, true);
        } else if sure {
            // "Keep running" stands where "Stop this job" was: a double click stops nothing.
            p.button(r, "Keep running", Kind::Plain, Hit::Cancel, false);
        } else {
            p.button(r, "Stop this job", Kind::Plain, Hit::Sure(id), false);
        }
    }
    /// The last run of the same job, when it failed: then its error stands above everything. A job that runs shows it only while it keeps failing.
    fn fails<'a>(&self, d: &'a Data, open: &Opened<'a>) -> Option<&'a Run> {
        match open {
            Opened::Runs(j) => {
                j.stuck.as_ref()?;
                d.finished.iter().find(|r| r.key == j.key && !r.ok)
            }
            Opened::Ended(r) => Some(*r).filter(|r| !r.ok),
            Opened::Queue => None,
        }
    }
    /// The pictures at the top, if that is where they are.
    fn shows<'a>(&self, d: &'a Data, open: &Opened<'a>) -> Option<Vec<&'a Picture>> {
        let all = pictures_of(d, open);
        (!all.is_empty() && self.fails(d, open).is_none()).then_some(all)
    }
    fn words(&self, p: &mut Pen, d: &Data, open: &Opened, x: f32, y: f32, w: f32) -> f32 {
        let known = d.open.as_ref();
        let (id, title, player, game, chat, folder, stuck, ended) = match open {
            Opened::Runs(j) => {
                (j.id, &j.title, &*j.player, &j.game, &j.chat, &j.folder, j.stuck.as_ref(), None)
            }
            Opened::Ended(r) => {
                (r.id, &r.title, "", &r.game, &r.chat, &r.folder, r.stuck.as_ref(), Some(*r))
            }
            Opened::Queue => return self.queue(p, d, x, y, w),
        };
        let known = known.filter(|o| ended.is_some_and(|r| r.id == o.id));
        let (fails, all) = (self.fails(d, open), pictures_of(d, open));
        let page = w + 48.0;
        // A low window keeps its room for the words, a large one is there for the picture.
        let part = if self.covers() { 1.0 / 3.0 } else { (page / 1440.0).min(0.5) };
        let high = (page * 9.0 / 16.0).min(p.s.size.1 * part).round();
        let when = ("", if ended.is_some() { "Earlier run" } else { "Last run" });
        let mut y = y;
        let mut free = 32.0;
        if fails.is_none() && !all.is_empty() {
            let r = rect(x - 24.0, y, page, high);
            p.picture(r, 0.0, &all, when, false);
            p.opens(r, 0.0, id, title);
            (y, free) = (y + high, 0.0);
        }
        y += 16.0;
        let game = if game == FREE { "" } else { game };
        let from = Some(from(game, chat)).filter(|f| !f.is_empty()).unwrap_or(folder.clone());
        let from = dots(&[player, &from]);
        let top = y;
        y += p.lines(rect(x, y, w - free, 0.0), title, Type::Big, INK, 3.0, false);
        p.text(x, y, w, &from, Type::Body, SOFT);
        y += 20.0;
        p.read(rect(x, top, w, y - top), format!("{title}, {from}"));
        if let Some(last) = fails {
            let t = match stuck {
                Some(s) => {
                    format!("Failed {} times, {} to {}", s.n, p.clock(s.since), p.clock(last.at))
                }
                None => format!("Failed at {}", p.clock(last.at)),
            };
            y = p.label(x, y, w, &t);
            y = p.printed(Part::Why(last.id), x, y, w, &last.why);
            if !all.is_empty() {
                let r = rect(x - 24.0, y + 16.0, page, high);
                p.picture(r, 0.0, &all, when, false);
                p.opens(r, 0.0, id, title);
                y += 16.0 + high;
            }
        }
        match open {
            Opened::Runs(j) => {
                let says = match (j.of, stuck) {
                    _ if is_free(j.id) => "Free".into(),
                    (0, _) => "Now".into(),
                    (of, None) => format!("Step {} of {of}", j.at),
                    (of, _) => format!("Trying again, step {} of {of}", j.at),
                };
                let gb =
                    if is_game(j.id) { String::new() } else { format!("{:.1} GB memory", j.gb) };
                let time = if is_free(j.id) { p.age(j.since) } else { p.runs(j.since) };
                p.right(x, y + 16.0, w, &dots(&[&time, &gb]), Type::Cap, SOFT);
                p.read(rect(x + w / 2.0, y + 16.0, w / 2.0, 16.0), gb);
                y = p.label(x, y, w, &says);
                let at = j.at.max(1);
                // Until its steps are read the ones to come have their empty rows: nothing below them moves.
                let steps: Vec<&str> = if j.of > 0 && j.steps.len() == j.of {
                    j.steps.iter().map(|s| &**s).collect()
                } else {
                    (1..=j.of.max(1)).map(|i| if i == at { &*j.does } else { "" }).collect()
                };
                if !is_free(j.id) {
                    y = p.steps(x, y, w, &steps, at, Icon::Next);
                }
                if j.of == 0 && !j.steps.is_empty() {
                    y = p.label(x, y, w, "Then");
                    let steps: Vec<&str> = j.steps.iter().map(|s| &**s).collect();
                    y = p.steps(x, y, w, &steps, 0, Icon::None);
                }
            }
            Opened::Ended(r) => {
                // How often it ran stands above already when it keeps failing.
                let runs = if r.n > 1 && stuck.is_none() {
                    count(r.n) + " runs today"
                } else {
                    String::new()
                };
                let took = dots(&[&format!("Took {}", watch(r.ms)), &runs]);
                let broke = known.filter(|o| fails.is_some() && o.broke > 0);
                let says = match broke {
                    Some(o) => format!("Step {} of {}", o.broke, o.steps.len()),
                    None if r.ok => format!("Passed at {}", p.clock(r.at)),
                    None => String::new(),
                };
                if says.is_empty() {
                    y = p.label(x, y, w, &took);
                } else {
                    p.right(x, y + 16.0, w, &took, Type::Cap, SOFT);
                    y = p.label(x, y, w, &says);
                    p.read(rect(x + w / 2.0, y - 24.0, w / 2.0, 16.0), took);
                }
                if let Some(o) = broke {
                    let steps: Vec<&str> = o.steps.iter().map(|s| &**s).collect();
                    y = p.steps(x, y, w, &steps, o.broke, Icon::Cross);
                }
                if let Some(o) = known.filter(|o| !o.printed.is_empty()) {
                    y = p.label(x, y, w, "Printed");
                    y = p.printed(Part::Printed(o.id), x, y, w, &o.printed);
                }
            }
            Opened::Queue => {}
        }
        y + 24.0
    }

    // ---- What needs him

    fn footer(&mut self, p: &mut Pen, needs: Vec<Need>, y: f32) {
        let gone = needs.is_empty();
        if !gone {
            self.feet = needs;
        }
        if y < p.s.size.1 {
            p.muted(gone, |p| self.need(p, &self.feet, y));
        }
    }
    fn need(&self, p: &mut Pen, all: &[Need], y: f32) {
        // By its name, not by its place in the row: what he looks at stays there when something else comes.
        let at = all.iter().position(|n| id(n) == self.need).unwrap_or(0);
        let Some(n) = all.get(at) else { return };
        let w = p.s.size.0;
        p.fill(rect(0.0, y, w, FOOT), 0.0, CARD);
        p.icon(Icon::Dot, 24.0, y + 23.0, 1.0, NEED);
        let mut end = w - 24.0;
        let button = |n: &Need| match &n.go {
            Go::Review(id) => Some(("Review", Hit::Review(*id))),
            Go::Nowhere => None,
        };
        // The room of the widest one: the arrows stay under the mouse.
        let wide = |p: &Pen, n: &Need| button(n).map_or(0.0, |b| p.button_wide(b.0, Type::Bold));
        let most = all.iter().map(|n| wide(p, n)).fold(0.0, f32::max);
        end -= if most > 0.0 { most + 12.0 } else { 0.0 };
        let button = button(n).map(|(name, does)| {
            let wide = p.button_wide(name, Type::Bold);
            (rect(w - 24.0 - wide, y + 12.0, wide, 32.0), name, does)
        });
        let turn = (all.len() > 1).then(|| {
            let t = format!("{} of {}", at + 1, all.len());
            let wide = p.wide(&t, Type::Body);
            end -= wide + 80.0 + 12.0;
            (end + 12.0, wide, t)
        });
        // As on the iPhone a small window has two lines for it.
        let low = w <= NARROW && !n.text.is_empty();
        let id_ = id(n);
        let alpha = p.mv.go(("need", hash(&id_), 0), 0.3, 1.0, FADE, Curve::Fade, p.now);
        p.faded((0.0, 0.0, alpha), |p| {
            if low {
                p.text(44.0, y + 8.0, end - 44.0, &n.title, Type::Bold, INK);
                return p.text(44.0, y + 28.0, end - 44.0, &n.text, Type::Body, SOFT);
            }
            let title = p.wide(&n.title, Type::Bold).min(end - 44.0);
            p.text(44.0, y + 18.0, title, &n.title, Type::Bold, INK);
            let left = 44.0 + title + 12.0;
            // Less than a word is no sentence.
            if end - left >= 64.0 {
                p.text(left, y + 18.0, end - left, &n.text, Type::Body, SOFT);
            }
        });
        p.read(rect(44.0, y + 18.0, end - 44.0, 20.0), format!("{}, {}", n.title, n.text));
        if let Some((x, wide, t)) = turn {
            let to = |i: Option<usize>| i.and_then(|i| all.get(i)).map(id);
            let (before, after) = (to(at.checked_sub(1)), to(Some(at + 1)));
            let (r, off) = (rect(x, y + 12.0, 32.0, 32.0), before.is_none());
            let does = Hit::Turn(before.unwrap_or_default());
            p.small(r, Icon::Next, "The one before", does, off, false);
            p.text(x + 40.0, y + 18.0, wide, &t, Type::Body, SOFT);
            let (r, off) = (rect(x + 48.0 + wide, y + 12.0, 32.0, 32.0), after.is_none());
            let does = Hit::Turn(after.unwrap_or_default());
            p.small(r, Icon::Next, "The next one", does, off, false);
        }
        if let Some((r, name, does)) = button {
            let kind = if self.sheet.is_some() { Kind::Plain } else { Kind::Yes };
            p.button(r, name, kind, does, false);
        }
    }

    // ---- What lies over the window

    fn over(&mut self, p: &mut Pen, d: &Data) {
        self.ends = None;
        if self.menu || self.sheet.is_some() {
            // Nothing under it can be clicked, scrolled or reached with Tab.
            p.s.spots.clear();
            p.s.scrolls.clear();
            p.mv.order.clear();
            p.mouse = self.mouse;
            let all = rect(0.0, 0.0, p.s.size.0, p.s.size.1);
            p.spot(all, Hit::Shade, Role::Button, "Close".into(), false, false);
        }
        // It comes softly and goes faster, from wherever it stands.
        let now = p.now;
        let come = |p: &mut Pen, name, there: bool| {
            let (to, ms) = if there { (1.0, FADE) } else { (0.0, LEAVE) };
            p.mv.go((name, 0, 0), 0.0, to, ms, Curve::Fade, now)
        };
        let (menu, sheet) = (come(p, "menu", self.menu), come(p, "sheet", self.sheet.is_some()));
        if menu > 0.0 {
            p.muted(!self.menu, |p| self.list_of_games(p, menu));
        }
        if let Some(open) = self.sheet.clone() {
            self.menu_at = self.sheet(p, d, &open, sheet);
        } else if sheet == 0.0 {
            self.leaving = None;
        } else if let Some(gone) = &self.leaving {
            p.muted(true, |p| {
                self.sheet(p, d, gone, sheet);
            });
        }
        let mut stops = p.s.spots.iter().filter(|s| s.role != Role::Text && !s.off).skip(1);
        if self.menu || self.sheet.is_some() {
            self.ends =
                stops.next().map(|a| (a.does.clone(), stops.last().unwrap_or(a).does.clone()));
        }
    }

    fn list_of_games(&self, p: &mut Pen, alpha: f32) {
        let (names, b) = (self.names(), self.menu_at);
        let widest = names.iter().map(|n| p.wide(menu(n), Type::Body)).fold(0.0, f32::max);
        let w = (widest + 58.0).max(b.w).min(p.s.size.0 - 48.0);
        let y = b.y + 36.0;
        let h = (names.len() as f32 * 32.0 + 8.0).min(p.s.size.1 - y - 8.0);
        let r = rect(b.x.min(p.s.size.0 - 24.0 - w), y, w, h);
        let (this, only) = (&*self, &self.only);
        p.faded((0.0, 8.0 * (alpha - 1.0), alpha), |p| {
            p.fill(r, 8.0, ON);
            p.fill(inside(r, 1.0), 7.0, UP);
            p.rolled(Part::Menu, inside(r, 4.0), &|p, y| {
                for (i, name) in names.iter().enumerate() {
                    let r = rect(r.x + 4.0, y + 32.0 * i as f32, r.w - 8.0, 32.0);
                    let (does, on) = (Hit::Only(name.clone()), name == only);
                    let at = p.over(r) || this.focus.as_ref() == Some(&does);
                    let lit = p.glow(&does, if at { 1.0 } else { 0.0 });
                    p.fill(r, 4.0, mix(UP, ON, lit));
                    p.text(r.x + 8.0, r.y + 6.0, r.w - 34.0, menu(name), Type::Body, INK);
                    if on {
                        p.icon(Icon::Tick, r.x + r.w - 18.0, r.y + 11.0, 1.0, INK);
                    }
                    p.spot(r, does, Role::Row, menu(name).into(), on, false);
                }
                y + 32.0 * names.len() as f32
            });
        });
    }

    /// A click anywhere closes it, so nothing in it is spared from that.
    fn big(&self, p: &mut Pen, b: &Big, alpha: f32) -> Rect {
        let (w, h) = p.s.size;
        let all = rect(0.0, 0.0, w, h);
        let live = b.all.last().is_some_and(|l| p.films.contains(&l.film));
        let how = match b.runs {
            false => "Ended",
            true if live => "Live",
            true => "",
        };
        let says = dots(&[&b.player, &b.title, how]);
        let old = dots(&[&says, if b.runs { "Last run" } else { "Earlier run" }]);
        p.faded((0.0, 0.0, alpha), |p| {
            p.fill(all, 0.0, WELL);
            p.picture(all, 0.0, &b.all.iter().collect::<Vec<_>>(), (&says, &old), true);
            let cross = rect(w - 48.0, 16.0, 32.0, 32.0);
            p.small(cross, Icon::Cross, "Close", Hit::Back, false, true);
        });
        p.read(all, says);
        Rect::default()
    }
    /// The box of a question: title, sentence, what `body` draws, and buttons that stay when a low window lets the rest scroll. Gives back its place.
    fn sheet(&self, p: &mut Pen, d: &Data, sheet: &Sheet, alpha: f32) -> Rect {
        let (w, h) = (496f32.min(p.s.size.0 - 24.0), p.s.size.1);
        let x = ((p.s.size.0 - w) / 2.0).round();
        let (title, sentence) = match sheet {
            Sheet::Ask(a) => (
                match &*a.what {
                    "publish" => format!("Publish {}?", a.called),
                    "draft" => format!("Save {} on Roblox?", a.called),
                    _ => format!("Run {} in Roblox's cloud?", a.called),
                },
                match &*a.what {
                    "publish" => "Players get it at once. You can't take it back from here.",
                    "draft" => "Players do not get it.",
                    _ => "It runs on Roblox's own machines, not on this PC.",
                },
            ),
            Sheet::Phone => (
                "Your iPhone".into(),
                match (self.phone.on, self.phone.address.is_empty(), self.phone.phones.is_empty()) {
                    (false, true, _) => {
                        "First this PC's address: copy it in Tailscale, then paste it here."
                    }
                    (false, false, _) => "Switch it on, and a code for your iPhone appears here.",
                    (true, _, true) => "Open this address on your iPhone and type in the code.",
                    _ => "Open this address on your iPhone, at home or away.",
                },
            ),
            Sheet::Big(b) => return self.big(p, b, alpha),
        };
        let (left, wide) = (x + 24.0, w - 48.0);
        let body = |p: &mut Pen, top: f32| {
            let cross = rect(x + w - 48.0, top + 16.0, 32.0, 32.0);
            let name = if matches!(sheet, Sheet::Ask(_)) { "Later" } else { "Close" };
            p.small(cross, Icon::Cross, name, Hit::Back, false, false);
            let mut y = top + 16.0;
            y += p.lines(rect(left, y, wide - 32.0, 0.0), &title, Type::Big, INK, 3.0, false);
            y += p.lines(rect(left, y, wide, 0.0), sentence, Type::Body, SOFT, 3.0, false);
            let r = rect(left, top + 16.0, wide, y - top - 16.0);
            p.read(r, format!("{title} {sentence}"));
            match sheet {
                Sheet::Ask(a) => self.question(p, d, a, left, y + 16.0, wide),
                _ => self.phone(p, left, y + 16.0, wide),
            }
        };
        let tall = p.dry(|p| body(p, 0.0)) + 80.0;
        let tall = tall.min(h - 24.0);
        let r = rect(x, ((h - tall) / 2.0).round(), w, tall);
        let all = rect(0.0, 0.0, p.s.size.0, h);
        p.faded((0.0, 0.0, alpha), |p| p.fill(all, 0.0, SHADE));
        p.faded((0.0, 8.0 * (1.0 - alpha), alpha), |p| {
            p.fill(r, 8.0, CARD);
            p.rolled(Part::Sheet, rect(r.x, r.y, r.w, r.h - 80.0), &body);
            let foot = rect(left, r.y + r.h - 56.0, wide, 32.0);
            match sheet {
                Sheet::Ask(a) => self.answers(p, a, foot),
                _ => {
                    let (on, why) = (self.phone.on, upper(&self.phone.error));
                    // It waits for the address.
                    let off = !on && self.phone.address.is_empty();
                    let name = if on { "Switch off" } else { "Switch on" };
                    let b = p.button_wide(name, Type::Bold);
                    let r = rect(foot.x + wide - b, foot.y, b, 32.0);
                    p.button(r, name, Kind::Plain, Hit::Phone(!on), off);
                    if off && why.is_empty() {
                        let t = "Needs the address first";
                        p.right(foot.x, foot.y + 8.0, wide - b - 12.0, t, Type::Cap, SOFT);
                    }
                    self.refusal(p, rect(foot.x, foot.y, wide - b - 8.0, 32.0), &why);
                }
            }
        });
        r
    }
    /// Why it did not work, left of the buttons.
    fn refusal(&self, p: &mut Pen, r: Rect, why: &str) {
        if why.is_empty() {
            return;
        }
        let h = p.m.high(why, Type::Cap, r.w - 16.0).clamp(16.0, 32.0);
        p.icon(Icon::Dot, r.x, r.y + 11.0, 1.0, NEED);
        let at = rect(r.x + 16.0, r.y + (32.0 - h) / 2.0, r.w - 16.0, 0.0);
        p.lines(at, why, Type::Cap, SOFT, 2.0, false);
        p.read(r, why);
    }
    fn answers(&self, p: &mut Pen, a: &Ask, r: Rect) {
        let go = match &*a.what {
            "publish" => "Publish",
            "draft" => "Save it",
            _ => "Run it",
        };
        let (no, anyway) = (format!("Don't {}", go.to_lowercase()), format!("{go} anyway"));
        let bad = !a.tests.failing.is_empty();
        // As wide in every state: nothing moves under the mouse.
        let yes = p.button_wide(&anyway, Type::Body).max(136.0);
        let wide = p.button_wide(&no, Type::Body);
        let x = r.x + r.w - yes;
        self.refusal(p, rect(r.x, r.y, x - 8.0 - wide - 8.0 - r.x, 32.0), &self.says);
        p.button(
            rect(x - 8.0 - wide, r.y, wide, 32.0),
            &no,
            Kind::Plain,
            Hit::Answer(false),
            false,
        );
        let (name, kind) = if bad { (&*anyway, Kind::Edge) } else { (go, Kind::Yes) };
        p.button(rect(x, r.y, yes, 32.0), name, kind, Hit::Answer(true), a.tests.silent);
    }
    fn question(&self, p: &mut Pen, _: &Data, a: &Ask, x: f32, y: f32, w: f32) -> f32 {
        // Always 60 high.
        let t = &a.tests;
        let n = t.failing.len();
        let how = if n == 1 { "fails" } else { "fail" };
        let fail = format!("{} of its jobs still {how}", count(n));
        let runs = some(t.running, "still running");
        // What still runs can still fail, and a publish cannot be taken back: no tick before all have ended.
        let so_far = format!("{runs}, none fail so far");
        let (icon, says) = match (t.silent, n > 0, t.any) {
            (true, ..) => (Icon::None, "No answer from kit, these results may be old"),
            (_, true, _) => (Icon::Cross, &*fail),
            _ if t.running > 0 => (Icon::None, &*so_far),
            (.., true) => (Icon::Tick, "None of its jobs fail"),
            _ => (Icon::None, "No job has run today"),
        };
        let good = match t.good {
            0 => String::new(),
            1 => "1 failed before and passes now".into(),
            n => format!("{n} failed before and pass now"),
        };
        let more = dots(&[
            if t.silent && n > 0 { &*fail } else { "" },
            if t.silent || n > 0 { &*runs } else { "" },
            &good,
        ]);
        let (left, mut low) = (x + icon.wide(), y + 20.0);
        let long = w - icon.wide();
        if icon == Icon::Cross {
            let r = rect(x - 12.0, y - 6.0, w + 24.0, 52.0);
            let lit = p.lit(r, &Hit::Fails);
            p.fill(r, 8.0, mix(UP & CLEAR, UP, lit));
            p.ringed(r, 8.0, &Hit::Fails, false);
            let end = left + p.wide(says, Type::Body);
            p.path(NEXT, end + 8.0, y + 5.0, 1.0, 0.0, SOFT);
            let names = p.as_many(&t.failing, long);
            p.text(left, low, long, &names, Type::Body, SOFT);
            p.spot(r, Hit::Fails, Role::Button, format!("{says}, {names}"), false, false);
            low += 20.0;
        }
        p.icon(icon, x, y + 5.0, 1.0, INK);
        p.text(left, y, long, says, Type::Body, INK);
        p.text(left, low, long, &more, Type::Body, SOFT);
        p.read(rect(x, y, w, 60.0), dots(&[says, &more]));

        let y = y + 72.0;
        let chat = if a.chat.is_empty() { "an unknown chat" } else { &a.chat };
        let last = a.published.as_ref().map(|(at, what)| {
            format!("{}, {}", if what.is_empty() { "today" } else { what }, p.clock(*at))
        });
        let ago = format!("{} ago", p.age(a.since));
        let asked = if a.say.is_empty() { format!("{chat}, {ago}") } else { chat.into() };
        let mut facts = vec![
            ("Version", a.title.clone(), Type::Bold, INK),
            ("Last published", last.unwrap_or("not today".into()), Type::Body, INK),
            ("Place", a.place.clone(), Type::Body, INK),
            ("Asked by", asked, Type::Body, INK),
        ];
        if !a.say.is_empty() {
            facts.push(("Agent said", format!("{ago}: {}", a.say), Type::Body, SOFT));
        }
        let mut y = p.facts(x, y, w, &facts);
        if !a.shots.is_empty() {
            y += 16.0;
            let each = ((w - 24.0) / 3.0).floor();
            let high = (each * 5.0 / 9.0).round();
            let mut low = y;
            for (i, (title, picture)) in a.shots.iter().take(3).enumerate() {
                let x = x + (each + 12.0) * i as f32;
                let (r, time) = (rect(x, y, each, high), p.clock(picture.at));
                let (path, at) = (picture.path.clone(), picture.at);
                p.s.ops.push(Op::Picture {
                    r,
                    round: 8.0,
                    path,
                    at,
                    none: WELL,
                    whole: false,
                    film: 0,
                });
                p.flag(r, &time);
                let name = rect(x, y + high + 4.0, each, 0.0);
                low = low.max(name.y + p.lines(name, title, Type::Cap, INK, 2.0, false));
                p.read(r, format!("Picture: {title}, {time}"));
            }
            y = low;
        }
        y
    }
    fn phone(&self, p: &mut Pen, x: f32, y: f32, w: f32) -> f32 {
        let f = &self.phone;
        let none = f.address.is_empty();
        let address = if none { "like https://pc.name.ts.net" } else { &f.address };
        let color = if none { SOFT } else { INK };
        let mut y = p.facts(x, y, w, &[("Address", address.into(), Type::Body, color)]);
        if !f.on {
            let name = if none { "Paste address" } else { "Paste another address" };
            let wide = p.button_wide(name, Type::Bold);
            p.button(rect(x, y + 8.0, wide, 32.0), name, Kind::Plain, Hit::Paste, false);
            // As high as with a code: the box stays where it is when he switches it on.
            return y + 72.0;
        }
        let nobody = f.phones.is_empty();
        y = p.label(x, y, w, if nobody { "Code" } else { "Code for another phone" });
        let new = p.button_wide("New code", Type::Bold);
        let code = f.code.as_ref().filter(|c| c.1 > p.now);
        let mut left = x;
        let says = if let Some((code, until)) = code {
            let wide = p.wide(code, Type::Big);
            p.lines(rect(x, y, wide, 0.0), code, Type::Big, INK, 1.0, true);
            p.read(rect(x, y, wide, 32.0), format!("Code {code}"));
            left += wide + 12.0;
            // Rounded up: "1 min left" until there is none.
            let s = (until - p.now + 999) / 1000;
            let step = if s > 60 { (s - 1) / 60 * 60 } else { s - 1 };
            p.mv.change(until - step * 1000);
            if s > 60 { format!("{} min left", (s + 59) / 60) } else { format!("{s} s left") }
        } else {
            "None now".into()
        };
        p.text(left, y + 6.0, x + w - new - 12.0 - left, &says, Type::Body, SOFT);
        p.button(rect(x + w - new, y, new, 32.0), "New code", Kind::Plain, Hit::Code, false);
        y += 32.0;
        if nobody {
            return y;
        }
        y = p.label(x, y, w, "Phones");
        let remove = p.button_wide("Remove", Type::Body);
        for (i, (id, name, last)) in f.phones.iter().enumerate() {
            let y = y + 40.0 * i as f32;
            let (room, ago) = (w - remove - 12.0, format!("{} ago", p.age(*last)));
            let wide = p.wide(&ago, Type::Body).min(room);
            let long = p.wide(name, Type::Body).min(room - wide - 12.0);
            p.text(x, y + 6.0, long, name, Type::Body, INK);
            p.text(x + long + 12.0, y + 6.0, wide, &ago, Type::Body, SOFT);
            let (r, first) = (rect(x + w - remove, y, remove, 32.0), p.s.spots.len());
            p.button(r, "Remove", Kind::Plain, Hit::Forget(*id), false);
            // Read aloud it says which one.
            if let Some(s) = p.s.spots.get_mut(first) {
                s.name = format!("Remove {name}");
            }
        }
        y + 40.0 * f.phones.len() as f32 - 8.0
    }
}

/// How high a row is on a page this wide.
fn tall(page: f32) -> f32 {
    if page > NARROW { ROW } else { TWO }
}
/// Is this page still the one of the scene before, and how it comes: from 8 below, and never as an empty frame.
fn turned(p: &mut Pen, name: Name) -> (bool, (f32, f32, f32)) {
    let had = p.mv.had(name);
    let low = p.mv.go((name.0, name.1, 1), 8.0, 0.0, MOVE, Curve::Out, p.now);
    (had, (0.0, low, p.mv.go(name, 0.3, 1.0, FADE, Curve::Fade, p.now)))
}
/// Kit's page with the Roblox players that are at work in it, too, and the agents' games. All else on it is kit's.
fn with_players(kit: &Data, player: &Data) -> Data {
    let mut d = kit.clone();
    d.running.extend_from_slice(&player.running);
    d.running.extend_from_slice(&player.others);
    d.free.extend_from_slice(&player.free);
    d.ended.extend_from_slice(&player.ended);
    // Its open job has more to read, whichever of the two it belongs to
    d.open = d.open.or_else(|| player.open.clone());
    d
}
/// What the choice calls a game.
fn menu(name: &str) -> &str {
    if name.is_empty() { "All games" } else { name }
}
impl Big {
    /// A player goes from job to job: his next one is watched on, and until it has a picture the last one stays.
    fn follow(&mut self, d: &Data) {
        let same = |j: &&Job| !self.player.is_empty() && j.player == self.player;
        let next = d.running.iter().find(|j| j.id == self.id);
        let next = next.or_else(|| d.running.iter().find(same));
        let ended = d.ended.iter().find(|e| e.job.id == self.id).map(|e| (&e.job, Some(e)));
        self.runs = next.is_some();
        // What is left of the job before: whatever its player does now is not of that one.
        if next.is_none_or(|j| j.pictures.iter().all(|p| p.before)) {
            self.all.iter_mut().for_each(|p| p.film = 0);
        }
        let Some((j, ended)) = next.map(|j| (j, None)).or(ended) else { return };
        let all = pictures(j, ended);
        (self.id, self.player, self.title) = (j.id, j.player.clone(), j.title.clone());
        if !all.is_empty() {
            self.all = all.into_iter().cloned().collect();
        }
    }
}
/// A running or ended job's pictures, its own ones last.
fn pictures<'a>(j: &'a Job, ended: Option<&'a Ended>) -> Vec<&'a Picture> {
    let own = ended.and_then(|e| e.run.picture.as_ref()).filter(|p| !p.before);
    let (before, new): (Vec<_>, Vec<_>) = j.pictures.iter().partition(|p| p.before);
    before.into_iter().chain(own).chain(new).collect()
}
fn pictures_of<'a>(d: &'a Data, open: &Opened<'a>) -> Vec<&'a Picture> {
    match open {
        Opened::Runs(j) => pictures(j, None),
        Opened::Ended(r) => match d.open.as_ref().filter(|o| o.id == r.id) {
            Some(o) => o.pictures.iter().collect(),
            // Its folder has not been read yet.
            None => r.picture.iter().collect(),
        },
        Opened::Queue => vec![],
    }
}

/// The games as the Town has them, and whose pictures may hang there: first what keeps failing, then the newest one of
/// each game, then the others.
fn town_of(p: &Pen, d: &Data, work: &AtWork) -> (Vec<town::Game>, Vec<town::Card>) {
    let job = |(j, ended): &(&Job, Option<&Ended>)| town::Job {
        id: j.id,
        title: j.title.clone(),
        fails: j.stuck.is_some(),
        at: j.at,
        of: j.of,
        ended: ended.map(|e| e.run.ok),
    };
    let game = |g: &Game| town::Game {
        name: g.name.clone(),
        done: g.done,
        all: g.all,
        jobs: g.runs,
        running: work.iter().filter(|(j, _)| j.game == g.name).map(job).collect(),
        asks: g.asks.and_then(|id| {
            let ask = d.asks.iter().find(|a| a.id == id)?;
            Some(town::Ask { job: id, what: ask.what.clone() })
        }),
        stuck: g.stuck.is_some(),
    };
    let card = |job, game: &str, title: &str, picture: Option<&Picture>, says, fails| town::Card {
        job,
        game: game.into(),
        title: title.into(),
        picture: picture.map(|x| (x.path.clone(), x.at)),
        says,
        fails,
    };
    let stuck = d.games.iter().filter_map(|g| {
        let run = d.finished.iter().find(|r| Some(&r.key) == g.stuck.as_ref())?;
        Some((run.stuck.as_ref()?.n, g, run))
    });
    let mut worst: Vec<_> = stuck.collect();
    worst.sort_by_key(|s| std::cmp::Reverse(s.0));
    let mut cards: Vec<town::Card> = worst
        .into_iter()
        .map(|(n, g, run)| {
            let says = format!("Same error {n} times");
            // While it tries again its fox is there, and the line goes to that one.
            let now = d.running.iter().find(|j| j.key == run.key);
            // One of an earlier run would show how it went well.
            let picture = run.picture.as_ref().filter(|x| !x.before);
            card(now.map_or(run.id, |j| j.id), &g.name, &run.title, picture, says, true)
        })
        .collect();
    let mut rest: Vec<(i64, town::Card)> = vec![];
    for (j, ended) in work {
        let all = pictures(j, *ended);
        let Some(last) = all.last().filter(|_| cards.iter().all(|c| c.job != j.id)) else {
            continue;
        };
        let says = if last.before { format!("Last run, {}", p.clock(last.at)) } else { "".into() };
        rest.push((last.at, card(j.id, &j.game, &j.title, Some(last), says, false)));
    }
    rest.sort_by_key(|r| std::cmp::Reverse(r.0));
    let nth = |i: usize| rest[..i].iter().filter(|r| r.1.game == rest[i].1.game).count();
    let nth: Vec<usize> = (0..rest.len()).map(nth).collect();
    let mut rest: Vec<_> = nth.into_iter().zip(rest).collect();
    rest.sort_by_key(|r| r.0);
    cards.extend(rest.into_iter().map(|r| r.1.1));
    (d.games.iter().map(game).collect(), cards)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// About as wide as Segoe UI.
    struct Wide;
    impl Measure for Wide {
        fn wide(&self, text: &str, font: Type) -> f32 {
            let each = match font {
                Type::Cap => 5.8,
                Type::CapBold => 6.2,
                Type::Body => 6.6,
                Type::Bold => 7.0,
                Type::Big => 12.0,
                Type::Mono => 7.0,
            };
            // As Windows: nothing is a little wide too.
            text.chars().count() as f32 * each + 0.1
        }
        fn high(&self, text: &str, font: Type, w: f32) -> f32 {
            let line = |l: &str| (self.wide(l, font) / w.max(1.0)).ceil().max(1.0);
            text.split('\n').map(line).sum::<f32>() * high(font)
        }
    }
    const T: i64 = 1_800_000_000_000;
    const SIZE: (f32, f32) = (1180.0, 820.0);
    #[rustfmt::skip]
    const PAGES: [&str; 24] = [
        "list", "wall", "town", "done", "failing", "pc", "cpu", "job", "fail", "review", "stop",
        "queue", "donejob", "phone",
        "player", "playerlist", "playerjob", "playerstop", "playerfail", "playerqueue",
        "playerlink", "playerjoin", "big", "playerbig",
    ];

    fn job(id: u64, long: bool) -> Job {
        let more = if long {
            " and this name never seems to come to its end".repeat(4)
        } else {
            "".into()
        };
        let games = ["City", "Hat Trade", "Rounds", "Slime Shop"];
        let steps =
            ["Starts the game", "Clicks “Buy”", "Holds W for 5 s", "Waits 5 s", "Takes a picture"];
        let picture = Picture { path: "a.png".into(), at: T - HOUR, before: true, film: 0 };
        Job {
            id,
            player: String::new(),
            key: format!("key {id}"),
            title: format!("Job {id}{more}"),
            chat: format!("Chat {}{more}", id % 7),
            game: format!("{}{more}", games[id as usize % 4]),
            folder: "shop".into(),
            does: format!("{}{more}", steps[id as usize % 5]),
            at: id as usize % 5 + 1,
            of: 5,
            steps: steps.map(|s| format!("{s}{more}")).into(),
            since: T - 30_000 - id as i64 * 1000,
            gb: 1.4,
            stuck: (id == 2).then_some(Stuck { n: 6, since: T - HOUR }),
            pictures: if id % 3 == 0 { vec![] } else { vec![picture] },
        }
    }
    fn run(j: &Job, ok: bool) -> Run {
        Run {
            id: j.id + 1000,
            key: j.key.clone(),
            title: j.title.clone(),
            chat: j.chat.clone(),
            game: j.game.clone(),
            folder: j.folder.clone(),
            at: T - 60_000 * j.id as i64,
            ms: 19_000,
            ok,
            why: if ok {
                "".into()
            } else {
                format!("expected 120 coins, got {}\nin line 3", j.does)
            },
            n: 7,
            failed: 3,
            failed_at: T - HOUR,
            stuck: j.stuck.clone().filter(|_| !ok),
            picture: j.pictures.first().cloned(),
        }
    }
    fn ask() -> Ask {
        let shot = Picture { path: "b.png".into(), at: T - HOUR, before: false, film: 0 };
        Ask {
            id: 900,
            title: "Slime Shop, version 46".into(),
            chat: "Shop chat".into(),
            game: "Slime Shop".into(),
            called: "Slime Shop".into(),
            what: "publish".into(),
            place: "81234567890".into(),
            say: "212 changes since version 45".into(),
            file: "abc".into(),
            since: T - 240_000,
            published: Some((T - 5 * HOUR, "version 43".into())),
            tests: Tests { any: true, good: 2, running: 1, ..Default::default() },
            shots: vec![("Pet walks through the door".into(), shot); 3],
        }
    }
    fn data(n: u64, long: bool) -> Data {
        let mut running: Vec<Job> = (1..=n).map(|id| job(id, long)).collect();
        running.sort_by(|a, b| in_order(&a.game, &b.game).then(a.since.cmp(&b.since)));
        let finished: Vec<Run> = (1..=n * 5).map(|id| run(&job(id, long), id % 5 != 2)).collect();
        let mut games: Vec<Game> = vec![];
        for j in &running {
            if games.iter().all(|g| g.name != j.game) {
                let ids = running.iter().filter(|r| r.game == j.game).map(|r| r.id).collect();
                let name = j.game.clone();
                games.push(Game {
                    name,
                    chats: 3,
                    runs: 31,
                    ms: 900_000,
                    done: 9,
                    all: 17,
                    running: ids,
                    ..Default::default()
                });
            }
        }
        let wait = |id| Waiting {
            id,
            title: job(id, long).title,
            chat: job(id, long).chat,
            game: job(id, long).game,
            since: T - 31_000,
        };
        let mut d = Data { finished: finished.into(), games, running, ..Default::default() };
        d.load = Load {
            total: 32.0,
            used: 22.4,
            cpu: 42.0,
            cores: 16,
            studios: 12.4,
            studios_cpu: 11.0,
            stay_free: 2.0,
            bins: vec![],
        };
        d.load.bins = (0..60)
            .map(|i| Bin {
                at: T.div_euclid(STEP) * STEP - (61 - i) * STEP,
                used: 20.0 + (i % 7) as f64,
                cpu: 40.0,
                studios: 5.0,
                studios_cpu: 11.0,
            })
            .collect();
        if n > 0 {
            d.waiting = vec![
                Waits {
                    on: "for a free Studio".into(),
                    jobs: (500..500 + n * 3).map(wait).collect(),
                },
                Waits { on: "for memory".into(), jobs: vec![wait(700)] },
            ];
            (d.runs, d.fails) = ([1234; 24], [7; 24]);
            d.asks = vec![ask()];
            d.needs = vec![
                Need {
                    title: "Slime Shop wants to publish".into(),
                    text: job(1, long).title,
                    go: Go::Review(900),
                },
                Need {
                    title: "Hat Trade wants to publish".into(),
                    text: "None of its jobs fail".into(),
                    go: Go::Review(901),
                },
            ];
        }
        d
    }
    /// The same jobs under the same numbers, but in the Roblox Player; one player in four is free.
    fn players(n: u64, long: bool) -> Data {
        let of = |id: u64| number(id as i64, true);
        let mut d = Data { player: true, there: true, asks: vec![], ..data(n, long) };
        d.running.iter_mut().for_each(|j| {
            (j.player, j.id) = (format!("Player {}", j.id), of(j.id));
        });
        let finished = d.finished.iter().map(|r| Run { id: of(r.id), ..r.clone() });
        d.finished = finished.collect::<Vec<_>>().into();
        d.needs.clear();
        let free = |i| Job {
            id: of(5000 + i) + of(1),
            player: format!("Player {i}"),
            title: "Open, nothing to do".into(),
            game: FREE.into(),
            since: T - 60_000,
            ..Default::default()
        };
        d.free = (1..=n.div_ceil(4)).map(free).collect();
        d
    }
    fn accounts(n: u64, long: bool) -> Vec<Account> {
        let one = |id: u64| {
            let (name, more) =
                (format!("tester{id}"), if long { job(id, long).title } else { String::new() });
            let (does, since) = match id % 4 {
                1 => ("Playing Slime Shop", T - 720_000),
                2 => ("Open in Slime Shop, nothing to do", T - 4 * HOUR),
                3 => ("Free", 0),
                _ => ("Signed out", 0),
            };
            Account {
                id,
                name: name + &more,
                does: if since > 0 { format!("{does}{more}") } else { does.into() },
                out: id % 4 == 0,
                free: id % 4 == 3,
                since,
                folder: if since > 0 { format!("pt{id}{more}") } else { String::new() },
                ..Default::default()
            }
        };
        (1..=n).map(one).collect()
    }
    fn still(d: Data) -> Ui {
        let mut ui = Ui { still: true, ..Default::default() };
        ui.take(d, T);
        ui
    }
    /// The place of a text, where it is seen.
    fn find(s: &Scene, t: &str) -> Option<Rect> {
        seen(s).into_iter().find(|x| x.1 == t).map(|x| x.0)
    }
    fn hits(s: &Scene) -> Vec<&Hit> {
        s.spots.iter().filter(|s| s.role != Role::Text).map(|s| &s.does).collect()
    }

    /// Every text that is seen, as far as its letters go, and all of its own place. What a box covers that lies over the window is gone.
    fn seen(s: &Scene) -> Vec<(Rect, String, Rect, Rect)> {
        let mut all: Vec<(Rect, String, Rect, Rect)> = vec![];
        let (mut clips, mut moves) = (vec![rect(0.0, 0.0, s.size.0, s.size.1)], vec![(0.0, 0.0)]);
        for op in &s.ops {
            let (by, clip) = (*moves.last().unwrap(), *clips.last().unwrap());
            let moved = |r: Rect| rect(r.x + by.0, r.y + by.1, r.w, r.h);
            match op {
                Op::Clip(r) => clips.push(both(moved(*r), clip)),
                Op::Unclip => drop(clips.pop()),
                Op::Fade { dx, dy, .. } => moves.push((by.0 + dx, by.1 + dy)),
                Op::Unfade => drop(moves.pop()),
                Op::Fill { r, .. } if (r.w, r.h) == s.size => all.clear(),
                // The list of games.
                Op::Fill { r, color: ON, round: 8.0 } => {
                    all.retain(|t| both(t.0, *r).w * both(t.0, *r).h == 0.0)
                }
                Op::Text { r, text, font, right, wrap, .. } => {
                    let r = moved(*r);
                    let w = if *wrap { r.w } else { Wide.wide(text, *font).min(r.w) };
                    let x = if *right { r.x + r.w - w } else { r.x };
                    let ink = both(rect(x, r.y, w, r.h), clip);
                    if ink.w > 0.0 && ink.h > 0.0 {
                        all.push((ink, text.clone(), r, clip));
                    }
                }
                _ => {}
            }
        }
        assert_eq!((clips.len(), moves.len()), (1, 1), "something is not closed");
        all
    }

    #[test]
    fn nothing_lies_outside_its_place_or_over_something_else() {
        std::thread::scope(|all| {
            for size in [(480.0, 480.0), (860.0, 600.0), SIZE, (2560.0, 1400.0)] {
                all.spawn(move || {
                    for (n, long) in [
                        (0, false),
                        (0, true),
                        (3, false),
                        (3, true),
                        (12, false),
                        (12, true),
                        (60, false),
                        (60, true),
                    ] {
                        let mut d = data(n, long);
                        if n == 0 {
                            d.finished = data(12, true).finished;
                        }
                        for page in PAGES {
                            for (menu, own) in [
                                (false, None),
                                (true, None),
                                (false, Some(0)),
                                (false, Some(1)),
                                (false, Some(4)),
                                (false, Some(10)),
                            ] {
                                if own.is_some() && !page.starts_with("player") {
                                    continue;
                                }
                                let mut ui = still(d.clone());
                                ui.take(players(n, long), T);
                                ui.phone = Phone {
                                    on: long,
                                    address: "https://pc.name.ts.net".into(),
                                    code: Some(("123456".into(), T + 90_000)),
                                    phones: vec![(1, job(1, long).title, T)],
                                    error: job(1, long).title,
                                };
                                ui.guard = (n != 3 || own.is_some()).then(|| Guard {
                                    on: Some(long),
                                    says: if long { job(1, long).title } else { String::new() },
                                    players: 0,
                                    signing: long && own == Some(4),
                                    // An older one has no second switch and takes no link.
                                    window: (n != 12).then_some(long),
                                    accounts: own.map(|own| {
                                        let mut all = accounts(own, long);
                                        all.iter_mut().for_each(|a| a.joined = n != 12 && a.id % 4 == 2);
                                        all
                                    }),
                                });
                                ui.page(page, T);
                                if long && !ui.link.is_empty() {
                                    ui.link(&format!("https://{}", "a".repeat(492)));
                                }
                                if menu && (ui.page != Page::Done || n == 0) {
                                    continue;
                                }
                                let mut s = ui.scene(size, T, &Wide);
                                if menu {
                                    ui.press(&Hit::Menu, T);
                                    s = ui.scene(size, T, &Wide);
                                }
                                // The last of ten can be reached, and so can its button.
                                if own == Some(10) && ui.open.is_none() && ui.sheet.is_none() {
                                    ui.go(ACCOUNTS, f32::MAX, MOVE, T);
                                    s = ui.scene(size, T, &Wide);
                                    let last = accounts(10, long).remove(9).name;
                                    assert!(find(&s, &last).is_some(), "{page} {size:?}, {n} jobs");
                                }
                                let at = format!(
                                    "{page} {size:?}, {n} jobs, long: {long}, menu: {menu}, accounts: {own:?}"
                                );
                                let texts = seen(&s);
                                for (i, (ink, text, r, clip)) in texts.iter().enumerate() {
                                    assert!(
                                        r.x >= clip.x - 0.1 && r.x + ink.w <= clip.x + clip.w + 0.1
                                            || size.0 < BESIDE && ui.open.is_some(),
                                        "{at}: “{text}” {r:?} sticks out of {clip:?}"
                                    );
                                    for (other, t, ..) in &texts[..i] {
                                        let b = both(*ink, *other);
                                        assert!(
                                            b.w < 0.6 || b.h < 0.6,
                                            "{at}: “{text}” {ink:?} lies over “{t}” {other:?}"
                                        );
                                    }
                                }
                                for x in &s.spots {
                                    let r = x.r;
                                    let cross = x.does == Hit::Link(false);
                                    let over = |t: &Rect| both(*t, r).w > 0.6 && both(*t, r).h > 0.6;
                                    assert!(!cross || !texts.iter().any(|t| over(&t.0)), "{at}: {x:?}");
                                    assert!(
                                        r.x >= 0.0
                                            && r.y >= 0.0
                                            && r.x + r.w <= size.0
                                            && r.y + r.h <= size.1,
                                        "{at}: {x:?}"
                                    );
                                }
                            }
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn the_design_s_own_numbers() {
        let mut ui = still(data(12, false));
        let s = ui.scene(SIZE, T, &Wide);
        // DESIGN.md: 12 jobs in 4 games are 568 high; the plate at 12, text at 24, columns 284 and what is left, the chat 200 beside the time.
        let place = |t| find(&s, t).map(|r| (r.x, r.y));
        assert_eq!(place("City"), Some((24.0, 112.0)));
        let rows: Vec<Rect> =
            s.spots.iter().filter(|s| matches!(s.does, Hit::Job(_))).map(|s| s.r).collect();
        assert_eq!((rows[0], rows.len()), (rect(12.0, 134.0, 1156.0, 36.0), 12));
        assert_eq!(rows[11].y + 36.0 - 112.0, 568.0);
        // All of it and the waiting line fit into a window of this size.
        assert!(568.0 + QUEUED <= SIZE.1 - 112.0 - FOOT);
        assert_eq!(find(&s, "Holds W for 5 s").map(|r| r.x), Some(456.0));
        assert_eq!(place("2 of 2").or(place("1 of 2")).map(|p| p.1), Some(782.0));
        // A larger window gives a row no more width.
        for page in ["list", "done"] {
            ui.page(page, T);
            let s = ui.scene((2560.0, 1400.0), T, &Wide);
            let row = s.spots.iter().find(|s| matches!(s.does, Hit::Job(_)));
            assert_eq!(row.map(|s| (s.r.x, s.r.w)), Some((12.0, 1156.0)), "{page}");
        }
        // 4 columns, 3 rows, all in sight.
        ui.page("wall", T);
        let s = ui.scene(SIZE, T, &Wide);
        let tiles: Vec<Rect> =
            s.spots.iter().filter(|s| matches!(s.does, Hit::Job(_))).map(|s| s.r).collect();
        assert_eq!((tiles[0].y, tiles[3].y, tiles[4].y, tiles.len()), (112.0, 112.0, 314.0, 12));
        // How old a picture is only the tile says that the mouse is on.
        let dated = |s: &Scene| {
            let says =
                |o: &&Op| matches!(o, Op::Text { text, .. } if text.starts_with("Last run, "));
            s.ops.iter().filter(says).count()
        };
        assert_eq!(dated(&s), 0);
        ui.mouse(Some((tiles[5].x + 30.0, tiles[5].y + 30.0)), T);
        assert_eq!(dated(&ui.scene(SIZE, T, &Wide)), 1);
        ui.mouse(None, T);
        // The question: 496 x 502 in the middle, with two lines for each name.
        ui.page("review", T);
        ui.scene(SIZE, T, &Wide);
        assert_eq!(ui.menu_at, rect(342.0, 159.0, 496.0, 502.0));
    }

    #[test]
    fn this_pc_uses_the_whole_window_and_no_more() {
        for (size, beside) in [
            (SIZE, false),
            ((1500.0, 1100.0), false),
            ((700.0, 1300.0), false),
            ((1600.0, 720.0), true),
            ((2560.0, 900.0), true),
            ((1920.0, 1000.0), false),
            ((2560.0, 1400.0), false),
        ] {
            for (n, page) in [(12, "pc"), (12, "cpu"), (0, "pc")] {
                let mut ui = still(data(n, false));
                ui.page(page, T);
                let s = ui.scene(size, T, &Wide);
                let cards: Vec<Rect> = s
                    .ops
                    .iter()
                    .filter_map(|o| match o {
                        Op::Fill { r, round: 8.0, color: CARD } => Some(*r),
                        _ => None,
                    })
                    .collect();
                let low = size.1 - 24.0 - if n > 0 { FOOT } else { 0.0 };
                let end = |r: &Rect| r.y + r.h;
                assert_eq!(s.scrolls[0].reach, 0.0, "{size:?} {n}");
                assert_eq!(cards.iter().map(end).fold(0.0, f32::max), low, "{size:?} {n}");
                assert_eq!(end(&cards[0]) == low, beside, "{size:?} {n}");
                // The hours reach the right edge, and what the mouse is on says its numbers.
                if n > 0 {
                    let hours = cards[1];
                    let last = (hours.x + hours.w - 24.0, end(&hours) - 60.0);
                    ui.mouse(Some(last), T);
                    let s = ui.scene(size, T, &Wide);
                    let told = find(&s, "1,227").unwrap();
                    assert!(told.x > hours.x && told.x < last.0 && told.y < end(&hours));
                }
            }
        }
    }

    #[test]
    fn the_question() {
        let mut d = data(3, false);
        let mut places = vec![];
        for (silent, failing) in [(false, 0), (false, 2), (true, 0), (true, 2)] {
            for said in [false, true] {
                let mut a = ask();
                a.tests.silent = silent;
                a.tests.failing = vec!["Two players trade a hat".into(); failing];
                d.asks = vec![a.clone()];
                let mut ui = still(d.clone());
                ui.press(&Hit::Review(900), T);
                if said {
                    let act = Act::Respond { ask: a.clone(), yes: false };
                    ui.said(act, Err("the job no longer asks".into()), T);
                }
                let s = ui.scene(SIZE, T, &Wide);
                let yes = s.spots.iter().find(|s| s.does == Hit::Answer(true)).unwrap();
                let no = s.spots.iter().find(|s| s.does == Hit::Answer(false)).unwrap();
                places.push((yes.r, no.r, ui.menu_at));
                assert_eq!((yes.off, no.off), (silent, false));
                assert_eq!(yes.name, if failing > 0 { "Publish anyway" } else { "Publish" });
                assert_eq!(said, find(&s, "the job no longer asks").is_some());
                let act = ui.press(&Hit::Answer(true), T);
                assert_eq!(act, (!silent).then_some(Act::Respond { ask: a, yes: true }));
                // One answer at a time.
                assert_eq!(ui.press(&Hit::Answer(false), T).is_none(), !silent);
            }
        }
        assert!(places.iter().all(|p| *p == places[0]), "{places:?}");
    }

    #[test]
    fn what_still_fails_has_whole_names_and_opens_all_of_them() {
        let mut d = data(3, false);
        let all: Vec<String> = (1..=30).map(|n| format!("Quest {n} can be finished")).collect();
        d.asks[0].tests.failing = all.clone();
        let game = d.asks[0].game.clone();
        let mut ui = still(d);
        ui.press(&Hit::Review(900), T);
        let s = ui.scene(SIZE, T, &Wide);
        assert!(find(&s, "30 of its jobs still fail").is_some());
        let names = s.ops.iter().find_map(|o| match o {
            Op::Text { r, text, .. } if text.starts_with(&*all[0]) => Some((r.w, text.clone())),
            _ => None,
        });
        let (w, names) = names.unwrap();
        let (some, more) = names.split_once(" and ").unwrap();
        let some = some.split(", ").collect::<Vec<_>>();
        assert!(some.iter().zip(&all).all(|(a, b)| a == b) && Wide.wide(&names, Type::Body) <= w);
        assert_eq!(more, format!("{} more", 30 - some.len()));
        assert!(ui.press(&Hit::Fails, T).is_none() && ui.sheet.is_none());
        assert_eq!((ui.page, &ui.only, ui.failing), (Page::Done, &game, true));
    }

    #[test]
    fn no_tick_while_a_job_of_the_folder_still_runs() {
        for (running, says) in
            [(2, "2 still running, none fail so far"), (0, "None of its jobs fail")]
        {
            let mut d = data(3, false);
            d.asks[0].tests.running = running;
            let mut ui = still(d);
            ui.press(&Hit::Review(900), T);
            assert!(find(&ui.scene(SIZE, T, &Wide), says).is_some(), "{says}");
        }
    }

    #[test]
    fn the_question_closes_when_another_one_stands_there() {
        let mut ui = still(data(3, false));
        ui.press(&Hit::Review(900), T);
        let mut d = data(3, false);
        d.asks[0].tests.failing.push("Old save loads".into());
        d.asks[0].shots.clear();
        ui.take(d.clone(), T);
        // How the tests stand goes on, the pictures stay.
        assert!(
            matches!(&ui.sheet, Some(Sheet::Ask(a)) if a.tests.failing.len() == 1 && a.shots.len() == 3)
        );
        d.asks[0].file = "another".into();
        ui.take(d, T);
        assert_eq!(ui.sheet, None);
        assert!(ui.says.starts_with("The question has changed"));
        ui.press(&Hit::Review(900), T);
        ui.take(Data { asks: vec![], ..data(3, false) }, T);
        assert_eq!(ui.press(&Hit::Answer(true), T), None);
        assert_eq!(ui.sheet, None);
    }

    #[test]
    fn who_ends_stays_a_moment_with_his_result() {
        for page in ["list", "wall"] {
            let mut ui = Ui::default();
            ui.take(data(3, false), T);
            ui.page(page, T);
            ui.scene(SIZE, T, &Wide);
            ui.scene(SIZE, T + 1000, &Wide);
            let mut d = data(3, false);
            let gone = d.running.remove(0);
            let hit = Hit::Job(gone.id);
            let at = T + 2000;
            let run = Run { ok: false, why: "no coins".into(), ..run(&gone, false) };
            d.ended = vec![Ended { job: gone, at, run }];
            ui.take(d, at);
            let y = |s: &Scene| s.spots.iter().find(|s| s.does == hit).map(|s| s.r.y);
            let first = ui.scene(SIZE, at, &Wide);
            assert_eq!(ui.wake(at).map(|t| t <= at + 1000), Some(true));
            let late = ui.scene(SIZE, at + 2499, &Wide);
            assert!(ui.moves(at + 2499), "{page}: it fades");
            assert_eq!((y(&first).is_some(), y(&late)), (true, y(&first)), "{page}");
            assert!(find(&late, "no coins").is_some() && find(&first, "no coins").is_some());
            assert_eq!(y(&ui.scene(SIZE, at + 2500, &Wide)), None, "{page}");
        }
    }

    #[test]
    fn the_next_job_waits_for_the_place_of_who_ends() {
        let tiles = |s: &Scene| -> Vec<(Hit, Rect)> {
            let all = s.spots.iter().filter(|s| matches!(s.does, Hit::Job(_)));
            all.map(|s| (s.does.clone(), s.r)).collect()
        };
        let mut ui = still(data(12, false));
        ui.page("wall", T);
        let before = tiles(&ui.scene(SIZE, T, &Wide));
        let mut d = data(12, false);
        let gone = d.running.remove(4);
        let next = Job { id: 777, since: T, ..gone.clone() };
        let was = Hit::Job(gone.id);
        let run = run(&gone, true);
        d.running.push(next);
        d.ended = vec![Ended { job: gone, at: T, run }];
        // Also for who opens the wall in that moment.
        let mut late = still(d.clone());
        late.page("wall", T);
        assert_eq!(tiles(&late.scene(SIZE, T, &Wide)).len(), 12);
        ui.take(d, T);
        assert_eq!(tiles(&ui.scene(SIZE, T, &Wide)), before);
        let after = tiles(&ui.scene(SIZE, T + STAYS, &Wide));
        let mut want = before;
        want.iter_mut().find(|t| t.0 == was).unwrap().0 = Hit::Job(777);
        assert!(after.len() == 12 && want.iter().all(|t| after.contains(t)), "{after:?}");
    }

    #[test]
    fn nothing_runs_and_the_last_five_stand_there() {
        for page in ["list", "wall"] {
            let d = Data { running: vec![], ..data(3, false) };
            let (five, mut ui) = (d.finished[..5].to_vec(), still(d));
            ui.page(page, T);
            let s = ui.scene(SIZE, T, &Wide);
            assert!(find(&s, "Nothing is running").is_some());
            let jobs = |s: &Scene| -> Vec<Hit> {
                hits(s).into_iter().filter(|h| matches!(h, Hit::Job(_))).cloned().collect()
            };
            let all: Vec<Hit> = five.iter().map(|r| Hit::Job(r.id)).collect();
            assert_eq!(jobs(&s), all, "{page}");
            assert!(hits(&s).iter().any(|h| matches!(h, Hit::Waits)));
            // A click opens it beside them.
            assert_eq!(ui.press(&all[1], T), Some(Act::Open(Some(five[1].id))));
            let s = ui.scene(SIZE, T, &Wide);
            assert!(hits(&s).contains(&&Hit::Close) && jobs(&s) == all && ui.page == Page::Now);
        }
    }

    #[test]
    fn a_long_list_shows_the_steps_around_the_one_it_is_at() {
        let of = |at, n| (around(at, n).start, around(at, n).end);
        assert_eq!([of(5, 5), of(9, 9), of(0, 10)], [(0, 5), (0, 9), (0, 7)]);
        assert_eq!([of(5, 10), of(6, 20), of(25, 48)], [(0, 7), (2, 9), (21, 28)]);
        assert_eq!([of(16, 20), of(20, 20), of(19, 20)], [(12, 20), (13, 20), (13, 20)]);
        for at in 1..=48 {
            assert!(around(at, 48).contains(&(at - 1)), "{at}");
        }
    }

    #[test]
    fn who_waits_opens_beside_the_jobs() {
        for page in ["list", "wall", "town", "playerlist"] {
            let mut ui = still(data(12, false));
            ui.take(players(12, false), T);
            ui.page(page, T);
            let line = if page == "town" { Hit::Town(town::Hit::Waiting) } else { Hit::Waits };
            assert!(hits(&ui.scene(SIZE, T, &Wide)).contains(&&line), "{page}");
            assert_eq!(ui.press(&line, T), Some(Act::Open(None)), "{page}");
            let s = ui.scene(SIZE, T, &Wide);
            // Two reasons, each over its own; the jobs that run are all still there.
            assert!(find(&s, "37 waiting").is_some() && find(&s, "For a free Studio").is_some());
            assert!(hits(&s).contains(&&line) && hits(&s).contains(&&Hit::Close), "{page}");
            // When nobody waits any more it closes itself.
            for d in [data(12, false), players(12, false)] {
                ui.take(Data { waiting: vec![], ..d }, T);
            }
            let s = ui.scene(SIZE, T, &Wide);
            assert!(ui.open.is_none() && find(&s, "37 waiting").is_none(), "{page}");
        }
    }

    #[test]
    fn escape_takes_back_stop_first() {
        let mut ui = still(data(3, false));
        assert_eq!(ui.press(&Hit::Job(1), T), Some(Act::Open(Some(1))));
        ui.press(&Hit::Sure(1), T);
        assert!(hits(&ui.scene(SIZE, T, &Wide)).contains(&&Hit::Stop(1)));
        assert_eq!(ui.key(Key::Escape, T), None);
        let s = ui.scene(SIZE, T, &Wide);
        assert!(hits(&s).contains(&&Hit::Sure(1)) && !hits(&s).contains(&&Hit::Stop(1)));
        assert_eq!(ui.key(Key::Escape, T), Some(Act::Open(None)));
        assert_eq!(ui.key(Key::Escape, T), None);
    }

    #[test]
    fn movement_ends_where_stillness_is() {
        for size in [SIZE, (700.0, 600.0)] {
            for page in PAGES {
                let (mut a, mut b) = (Ui::default(), still(data(12, false)));
                a.take(data(12, false), T);
                a.take(players(12, false), T);
                b.take(players(12, false), T);
                a.scene(size, T, &Wide);
                b.scene(size, T, &Wide);
                for ui in [&mut a, &mut b] {
                    ui.page(page, T);
                    ui.scene(size, T, &Wide);
                    for mut d in [data(14, false), players(14, false)] {
                        d.running.retain(|j| j.id != number(3, d.player));
                        d.running.iter_mut().for_each(|j| j.at = 5);
                        ui.take(d, T + 100);
                    }
                }
                let mut now = T + 100;
                while a.moves(now) && !a.strolls() || now == T + 100 {
                    a.scene(size, now, &Wide);
                    now += 16;
                    assert!(now < T + 1000, "{page} never rests");
                }
                // While somebody works there its water and foxes go on.
                if a.strolls() {
                    assert_eq!(page, "town");
                    continue;
                }
                b.scene(size, now, &Wide);
                now += 16;
                let (a, b) = (a.scene(size, now, &Wide), b.scene(size, now, &Wide));
                assert_eq!(a.spots, b.spots, "{page}");
                let differs = a.ops.iter().zip(&b.ops).find(|x| x.0 != x.1);
                assert_eq!(
                    (differs, a.ops.len(), a.scrolls),
                    (None, b.ops.len(), b.scrolls),
                    "{page}"
                );
            }
        }
    }

    #[test]
    fn who_clicks_again_turns_the_movement_round_where_it_stands() {
        // Where the open job begins.
        let edge = |s: &Scene| {
            let card = |o: &Op| match o {
                Op::Fill { r, round: 0.0, color: CARD } if r.y == HEADER => Some(r.x),
                _ => None,
            };
            s.ops.iter().find_map(card).unwrap_or(s.size.0)
        };
        for size in [SIZE, (900.0, 700.0), (700.0, 600.0)] {
            for page in ["list", "wall", "done"] {
                let (mut a, mut b) = (Ui::default(), still(data(12, false)));
                a.take(data(12, false), T);
                for ui in [&mut a, &mut b] {
                    ui.page(page, T);
                    ui.scene(size, T, &Wide);
                }
                let s = a.scene(size, T, &Wide);
                let hit = *hits(&s).iter().find(|h| matches!(h, Hit::Job(_))).unwrap();
                let mut was = size.0;
                // Seven clicks, each in the middle of what the one before has set going.
                for ms in 0..1200 {
                    let now = T + ms;
                    if ms < 350 && ms % 50 == 0 {
                        a.press(hit, now);
                        b.press(hit, now);
                    }
                    let is = edge(&a.scene(size, now, &Wide));
                    assert!((is - was).abs() < size.0 * 0.12, "{page} {ms}: {was} to {is}");
                    was = is;
                }
                b.scene(size, T + 1200, &Wide);
                let (s, still) = (a.scene(size, T + 1200, &Wide), b.scene(size, T + 1200, &Wide));
                assert!(!a.moves(T + 1200) && was < size.0, "{page}");
                assert_eq!((s.ops, s.spots), (still.ops, still.spots), "{page} {size:?}");
            }
        }
    }

    #[test]
    fn a_wheel_turned_round_goes_back_at_once() {
        let mut ui = Ui::default();
        ui.take(data(60, false), T);
        ui.scene(SIZE, T, &Wide);
        let at = |ui: &mut Ui, ms| ui.scene(SIZE, T + ms, &Wide).scrolls[0].at;
        assert!(at(&mut ui, 1) == 0.0);
        (0..5).for_each(|_| ui.wheel((400.0, 300.0), 100.0, true, T + 10));
        let there = at(&mut ui, 60).round();
        assert!(there > 50.0 && there < 450.0, "{there}");
        ui.wheel((400.0, 300.0), -100.0, true, T + 60);
        at(&mut ui, 61);
        assert_eq!(at(&mut ui, 1000), (there - 100.0).max(0.0));
        // Fingers on a touchpad: no glide of its own.
        ui.wheel((400.0, 300.0), 33.0, false, T + 1000);
        assert_eq!(at(&mut ui, 1000), (there - 100.0).max(0.0) + 33.0);
    }

    #[test]
    fn from_the_town_to_a_game_the_list_begins_there() {
        for (n, scrolls) in [(4, false), (60, true)] {
            let mut ui = Ui::default();
            ui.take(data(n, false), T);
            ui.page("town", T);
            ui.scene(SIZE, T, &Wide);
            ui.press(&Hit::Town(town::Hit::Game("Slime Shop".into())), T);
            let mut at = |ms| ui.scene(SIZE, T + ms, &Wide).scrolls[0].at;
            let first = at(0);
            assert!((first > 0.0) == scrolls && first == at(60) && first == at(900), "{first}");
        }
    }

    #[test]
    fn the_keyboard_reaches_and_shows_everything() {
        let mut ui = still(data(60, false));
        let s = ui.scene(SIZE, T, &Wide);
        let last = s.spots.iter().rev().find(|s| matches!(s.does, Hit::Job(_))).unwrap();
        assert_eq!(last.r.h, 0.0);
        let does = last.does.clone();
        ui.focus(Some(does.clone()));
        ui.scene(SIZE, T, &Wide);
        let s = ui.scene(SIZE, T, &Wide);
        assert_eq!(s.spots.iter().find(|s| s.does == does).map(|s| s.r.h), Some(36.0));
        assert!(s.ops.iter().any(|o| matches!(o, Op::Ring { .. })));
        // No time in a name, or a screen reader would talk every second.
        let j = &ui.data.running[0];
        let name = format!("{}, {}, step {} of 5, {}", j.title, lower(&j.does), j.at, j.chat);
        assert!(s.spots.iter().any(|s| s.name == name));
        // A sheet keeps Tab inside, and gives the focus back.
        ui.focus(Some(Hit::Review(900)));
        ui.press(&Hit::Review(900), T);
        let s = ui.scene(SIZE, T, &Wide);
        assert_eq!((ui.focused(), s.scrolls.len()), (Some(&Hit::Back), 1));
        ui.focus(Some(Hit::Shade));
        assert_eq!(ui.focused(), Some(&Hit::Answer(true)));
        ui.focus(Some(Hit::Shade));
        assert_eq!(ui.focused(), Some(&Hit::Back));
        ui.key(Key::Escape, T);
        ui.scene(SIZE, T, &Wide);
        assert_eq!(ui.focused(), Some(&Hit::Review(900)));
        // The choice of game: arrows, Enter.
        ui.page("done", T);
        ui.scene(SIZE, T, &Wide);
        ui.press(&Hit::Menu, T);
        ui.scene(SIZE, T, &Wide);
        ui.key(Key::Down, T);
        ui.key(Key::Down, T);
        ui.scene(SIZE, T, &Wide);
        ui.key(Key::Enter, T);
        ui.scene(SIZE, T, &Wide);
        assert_eq!((&*ui.only, ui.menu, ui.focused()), ("Hat Trade", false, Some(&Hit::Menu)));
    }

    #[test]
    fn a_picture_fills_the_window() {
        let mut ui = still(data(3, false));
        let mut d = players(3, false);
        ui.take(d.clone(), T);
        ui.page("player", T);
        let big = |s: &Scene| {
            let whole = |o: &Op| match o {
                Op::Picture { r, path, whole: true, .. } => Some((*r, path.clone())),
                _ => None,
            };
            s.ops.iter().filter_map(whole).last()
        };
        let hit = |s: &Scene, at| crate::pick::hit(s, at).map(|s| s.does.clone());
        let middle = |r: Rect| (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let (id, name) = (d.running[0].id, d.running[0].player.clone());
        let s = ui.scene(SIZE, T, &Wide);
        // The picture opens it, the words below it still open the job.
        let its = |s: &Scene, h: Hit| s.spots.iter().find(|s| s.does == h).unwrap().r;
        let (tile, at) = (its(&s, Hit::Job(id)), its(&s, Hit::Big(id)));
        assert_eq!(hit(&s, middle(at)), Some(Hit::Big(id)));
        assert_eq!(hit(&s, (at.x, tile.y + tile.h - 10.0)), Some(Hit::Job(id)));
        assert!(big(&s).is_none());
        ui.press(&Hit::Big(id), T);
        let all = rect(0.0, 0.0, SIZE.0, SIZE.1);
        assert_eq!(big(&ui.scene(SIZE, T, &Wide)), Some((all, "a.png".into())));

        // The player's next job has no picture yet: the last one stays. Then its own comes.
        let mut next = Job { id: id + 1000, title: "Next".into(), ..d.running.remove(0) };
        let new = Picture { path: "b.png".into(), at: T, before: false, film: 0 };
        next.pictures.clear();
        for (pictures, path) in [(vec![], "a.png"), (vec![new], "b.png")] {
            d.running.retain(|j| j.id != next.id);
            d.running.push(Job { pictures, ..next.clone() });
            ui.take(d.clone(), T);
            let s = ui.scene(SIZE, T, &Wide);
            assert_eq!(big(&s), Some((all, path.into())));
            assert!(s.spots.iter().any(|s| s.name == format!("{name} · Next")));
        }
        // It is filmed: that is said. In the job after it nobody has allowed that yet.
        d.running.last_mut().unwrap().pictures[0].film = 9;
        ui.films = vec![9];
        ui.take(d.clone(), T);
        let film = |s: &Scene| {
            let film = |o: &Op| {
                if let Op::Picture { film, whole: true, .. } = o { Some(*film) } else { None }
            };
            s.ops.iter().filter_map(film).last()
        };
        let s = ui.scene(SIZE, T, &Wide);
        assert!(film(&s) == Some(9) && find(&s, &format!("{name} · Next · Live")).is_some());
        let after = Job { id: id + 2000, pictures: vec![], ..next.clone() };
        *d.running.last_mut().unwrap() = after;
        ui.take(d.clone(), T);
        assert_eq!(film(&ui.scene(SIZE, T, &Wide)), Some(0));
        // Between two jobs it stays, and says so. Stopped by hand it leaves no result, and is not filmed any more either.
        d.running.last_mut().unwrap().pictures =
            vec![Picture { path: "c.png".into(), at: T, before: false, film: 9 }];
        ui.take(d.clone(), T);
        assert_eq!(film(&ui.scene(SIZE, T, &Wide)), Some(9));
        d.running.retain(|j| j.player != name);
        ui.take(d, T);
        let s = ui.scene(SIZE, T, &Wide);
        assert_eq!(film(&s), Some(0));
        assert!(big(&s).is_some() && find(&s, &format!("{name} · Next · Ended")).is_some());
        // A click anywhere closes it, and so does Escape.
        assert_eq!(hit(&s, middle(all)), Some(Hit::Shade));
        ui.mouse(Some(middle(all)), T);
        ui.press(&Hit::Shade, T);
        assert!(big(&ui.scene(SIZE, T, &Wide)).is_none());

        // A game that was only filmed leaves nothing: then it closes by itself.
        let steam = r"E:\steamapps\common\Portal 2\portal2.exe".into();
        let g = game(std::path::Path::new("none"), (77, steam, T, true)).unwrap();
        ui.page("wall", T);
        ui.take(Data { others: vec![g.clone()], ..players(1, false) }, T);
        ui.press(&Hit::Big(g.id), T);
        assert_eq!(film(&ui.scene(SIZE, T, &Wide)), Some(77));
        assert!(ui.is_game(77) && !ui.is_game(9));
        ui.take(players(1, false), T);
        assert!(big(&ui.scene(SIZE, T, &Wide)).is_none());

        // In the open job the cross lies on the picture.
        let id = ui.data.running[0].id;
        ui.page("list", T);
        ui.press(&Hit::Job(id), T);
        let s = ui.scene(SIZE, T, &Wide);
        assert_eq!(hit(&s, middle(its(&s, Hit::Close))), Some(Hit::Close));
        assert_eq!(hit(&s, middle(its(&s, Hit::Big(id)))), Some(Hit::Big(id)));
        ui.press(&Hit::Big(id), T);
        assert!(big(&ui.scene(SIZE, T, &Wide)).is_some());
        ui.key(Key::Escape, T);
        assert!(big(&ui.scene(SIZE, T, &Wide)).is_none() && ui.open == Some(id));
    }

    #[test]
    fn job_7_here_and_job_7_there_are_two_jobs() {
        let mut ui = still(data(12, false));
        ui.take(players(12, false), T);
        let (kit, player) = (7, number(7, true));
        let shown = |ui: &mut Ui| {
            let s = ui.scene(SIZE, T, &Wide);
            let on = |id| s.spots.iter().any(|s| s.does == Hit::Job(id) && s.on);
            (on(kit), on(player), hits(&s).contains(&&Hit::Sure(kit)), ui.page)
        };
        for view in ["", "list"] {
            assert_eq!(ui.press(&Hit::Job(kit), T), Some(Act::Open(Some(kit))));
            assert_eq!(shown(&mut ui), (true, false, true, Page::Now), "{view}");
            ui.press(&Hit::Page(Page::Player), T);
            assert_eq!(ui.press(&Hit::Job(player), T), Some(Act::Open(Some(player))));
            ui.listed = view == "list";
            assert_eq!(shown(&mut ui), (false, true, false, Page::Player), "{view}");
            ui.press(&Hit::Sure(player), T);
            // Kit's own job 7 ends: that is nobody's business here.
            let mut d = data(12, false);
            d.running.retain(|j| j.id != kit);
            ui.take(d, T);
            assert!(hits(&ui.scene(SIZE, T, &Wide)).contains(&&Hit::Stop(player)));
            assert_eq!(ui.press(&Hit::Stop(player), T), Some(Act::Stop(player)));
            // It fails while another job is open: there it says whose failure that is.
            ui.press(&Hit::Job(kit), T);
            ui.said(Act::Stop(player), Err("No answer.".into()), T);
            assert!(ui.says.starts_with('“') && ui.says.ends_with("”: No answer."), "{}", ui.says);
            ui.press(&Hit::Job(player), T);
            ui.said(Act::Stop(player), Err("No answer.".into()), T);
            assert_eq!(ui.says, "No answer.");
            ui.said(Act::Stop(player), Ok(()), T);
            assert_eq!(ui.open, None);
            ui.take(data(12, false), T);
            ui.take(players(12, false), T);
        }
    }

    #[test]
    fn a_missing_or_broken_player_folder_changes_nothing_in_now() {
        let error = "now.json is not whole".to_string();
        let need = Need {
            title: "The Roblox Player's folder cannot be read".into(),
            text: error.clone(),
            go: Go::Nowhere,
        };
        let none = Data { player: true, ..Default::default() };
        let broken = Data { error, needs: vec![need.clone()], ..none.clone() };
        for page in ["list", "wall", "town", "job", "stop", "done", "pc", "review"] {
            let [mut a, mut b, mut c] = [(); 3].map(|_| still(data(3, false)));
            b.take(none.clone(), T);
            c.take(broken.clone(), T);
            let [a, b, c] = [&mut a, &mut b, &mut c].map(|ui| {
                ui.page(page, T);
                ui.scene(SIZE, T, &Wide)
            });
            assert!(a == b && a == c, "{page}");
        }
        // On its own page it says so, and there is nothing to pause.
        let mut ui = still(data(3, false));
        ui.page("player", T);
        ui.take(none, T);
        let s = ui.scene(SIZE, T, &Wide);
        assert!(find(&s, "No agent is playing").is_some() && find(&s, &need.title).is_none());
        assert!(!s.spots.iter().any(|s| matches!(s.does, Hit::Pause | Hit::View(_))));
        ui.take(broken, T);
        let s = ui.scene(SIZE, T, &Wide);
        assert!(find(&s, "No agent is playing").is_none() && find(&s, &need.title).is_some());
    }

    #[test]
    fn now_shows_studio_and_the_roblox_players_apart() {
        let mut ui = still(data(4, false));
        let names = |ui: &mut Ui| {
            let s = ui.scene(SIZE, T, &Wide);
            let all = seen(&s).into_iter().filter(|x| x.0.x == 24.0);
            let is = |t: &str| KINDS.iter().any(|k| t.starts_with(k));
            all.filter(|x| is(&x.1) && x.0.y > HEADER).map(|x| (x.1, x.0.y)).collect::<Vec<_>>()
        };
        // Kit alone: as it always was.
        ui.page("wall", T);
        assert!(names(&mut ui).is_empty());
        ui.take(players(2, false), T);
        let player = number(1, true);
        for page in ["wall", "list"] {
            ui.page(page, T);
            let (all, s) = (names(&mut ui), ui.scene(SIZE, T, &Wide));
            assert!(all[0].0.starts_with(STUDIO), "{page}: {all:?}");
            let of = |id| s.spots.iter().find(|s| s.does == Hit::Job(id)).unwrap().r.y;
            let theirs = all.iter().find(|n| n.0.starts_with(PLAYERS)).unwrap().1;
            assert!((1..=4).all(|id| of(id) < theirs) && of(player) > theirs, "{page}: {all:?}");
            assert!(find(&s, "6 running").is_some(), "{page}");
            // He opens and leaves here, and what kit reads next does not close him.
            ui.press(&Hit::Job(player), T);
            ui.take(data(4, false), T);
            assert_eq!((ui.page, ui.open), (Page::Now, Some(player)), "{page}");
            ui.press(&Hit::Close, T);
        }
        // A game from a shop comes last, under its own name, with nothing to stop, and goes again.
        let path = r"E:\steamapps\common\Portal 2\portal2.exe".into();
        let g = game(std::path::Path::new("none"), (77, path, T, false)).unwrap();
        for page in ["wall", "list"] {
            ui.page(page, T);
            ui.take(Data { others: vec![g.clone()], ..players(2, false) }, T);
            let (all, s) = (names(&mut ui), ui.scene(SIZE, T, &Wide));
            let of = |id| s.spots.iter().find(|s| s.does == Hit::Job(id)).unwrap().r.y;
            let last = all.last().unwrap();
            assert!(last.0.starts_with(GAMES), "{page}: {all:?}");
            assert!(of(number(2, true)) < last.1 && of(g.id) > last.1, "{page}: {all:?}");
            assert!(find(&s, "7 running").is_some(), "{page}");
            ui.press(&Hit::Job(g.id), T);
            let s = ui.scene(SIZE, T, &Wide);
            assert!(!hits(&s).iter().any(|h| matches!(h, Hit::Sure(_) | Hit::Stop(_))), "{page}");
            ui.take(players(2, false), T);
            assert_eq!(ui.open, None, "{page}");
        }
        // Gone, or in the Town: only Studios.
        ui.page("town", T);
        assert!(ui.here().running.iter().all(|j| !is_player(j.id)));
        ui.page("wall", T);
        ui.take(Data { player: true, there: true, ..Default::default() }, T);
        assert!(names(&mut ui).is_empty());
        // Players alone have their name, too.
        ui.take(data(0, false), T);
        ui.take(players(1, false), T);
        assert_eq!(names(&mut ui).len(), 1);
    }

    #[test]
    fn a_live_picture_does_not_blink() {
        let (mut ui, mut d) = (Ui::default(), players(1, false));
        ui.page("player", T);
        let picture = |path: &str, at| Picture { path: path.into(), at, before: false, film: 0 };
        for at in [T, T + 2000, T + 4000] {
            d.running[0].pictures = vec![picture("a.jpg", at - 2000), picture("b.jpg", at)];
            ui.take(d.clone(), at);
            ui.scene(SIZE, at, &Wide);
        }
        let s = ui.scene(SIZE, T + 4000, &Wide);
        let says = |o: &Op| matches!(o, Op::Text { text, .. } if text == "This run");
        let before = &s.ops[..s.ops.iter().position(says).unwrap()];
        let count = |is: fn(&&Op) -> bool| before.iter().filter(is).count();
        assert_eq!(count(|o| matches!(o, Op::Fade { .. })), count(|o| matches!(o, Op::Unfade)));
    }

    #[test]
    fn the_switch_for_several_clients() {
        let mut ui = still(data(3, false));
        ui.take(players(0, false), T);
        ui.page("player", T);
        let several = |on| (Switch::Several, on);
        let on = |ui: &mut Ui| {
            let s = ui.scene(SIZE, T, &Wide);
            let at =
                s.spots.iter().find(|s| matches!(s.does, Hit::Guard((Switch::Several, _))) && s.on);
            (at.map(|s| s.does.clone()), s)
        };
        // Not installed, or not asked yet: no switch.
        assert!(!on(&mut ui).1.spots.iter().any(|s| matches!(s.does, Hit::Guard(_))));
        let is = |on, players| {
            Some(Ok(Guard { on: Some(on), says: String::new(), players, ..Default::default() }))
        };
        ui.guard(None, is(true, 0));
        assert_eq!(on(&mut ui).0, Some(Hit::Guard(several(true))));
        // It turns at once, and an answer from before the click does not turn it back.
        assert_eq!(ui.press(&Hit::Guard(several(true)), T), None);
        assert_eq!(ui.press(&Hit::Guard(several(false)), T), Some(Act::Guard(several(false))));
        assert_eq!(ui.press(&Hit::Guard(several(false)), T), None);
        ui.guard(None, is(true, 0));
        assert_eq!(on(&mut ui).0, Some(Hit::Guard(several(false))));
        // It did not work: why, and the switch stands where it was.
        ui.guard(Some(several(false)), Some(Err("the disk is full".into())));
        let (stands, s) = on(&mut ui);
        assert_eq!(stands, Some(Hit::Guard(several(true))));
        assert!(find(&s, "The disk is full").is_some());
        // Test players run: then nobody says that no player is open.
        assert!(find(&s, "No agent is playing").is_some());
        ui.guard(None, is(true, 2));
        assert!(find(&on(&mut ui).1, "No agent is playing").is_none());
    }

    #[test]
    fn the_test_accounts() {
        let mut ui = still(data(3, false));
        ui.take(players(0, false), T);
        ui.page("player", T);
        let is = |signing, accounts| {
            Some(Ok(Guard { on: Some(true), signing, accounts, ..Default::default() }))
        };
        let logins = |ui: &mut Ui| {
            let s = ui.scene(SIZE, T, &Wide);
            let all = s.spots.iter().filter_map(|x| match x.does {
                Hit::Login(who) if !x.off => Some((who, x.name.clone())),
                _ => None,
            });
            (all.collect::<Vec<_>>(), s)
        };
        // An older `live` has no accounts, and nothing that it does not know can be asked of it.
        ui.guard(None, is(false, None));
        let (all, s) = logins(&mut ui);
        assert!(all.is_empty() && find(&s, "Test accounts").is_none());
        ui.guard(None, is(false, Some(accounts(4, false))));
        let (add, again) =
            ((None, "Add account".to_string()), (Some(4), "Sign in tester4".to_string()));
        let (all, s) = logins(&mut ui);
        assert_eq!(all, [add.clone(), again.clone()]);
        assert!(find(&s, "12 min").is_some() && find(&s, "pt1").is_some());
        assert!(s.spots.iter().any(|s| s.name == "tester1, playing Slime Shop, pt1"));
        for (who, left) in [(None, again.clone()), (Some(4), add.clone())] {
            assert_eq!(ui.press(&Hit::Login(who), T), Some(Act::Login(who)));
            // While that window is open a second click opens no other one, also after `live` was asked again.
            assert_eq!(ui.press(&Hit::Login(who), T), None);
            ui.guard(None, is(false, Some(accounts(4, false))));
            let (all, s) = logins(&mut ui);
            assert!(all == [left] && find(&s, SIGNS).is_some());
            // It is closed: why nobody is signed in, and the button is back.
            ui.said(Act::Login(who), Err("The window was closed".into()), T);
            let (all, s) = logins(&mut ui);
            assert_eq!(all, [add.clone(), again.clone()]);
            assert!(find(&s, "The window was closed").is_some() && find(&s, SIGNS).is_none());
        }
        // Opened before this app was, or by somebody else.
        let mut all = accounts(4, false);
        (all[3].out, all[3].signing) = (false, true);
        ui.guard(None, is(true, Some(all)));
        assert!(logins(&mut ui).0.is_empty());
        assert_eq!(ui.press(&Hit::Login(None), T), None);
        assert_eq!(ui.press(&Hit::Login(Some(4)), T), None);
        // Beside a wall the arrows scroll the players, and the accounts once the focus is there.
        ui.take(players(30, false), T);
        ui.guard(None, is(false, Some(accounts(10, false))));
        ui.scene(SIZE, T, &Wide);
        for focus in [None, Some(Hit::Login(Some(4)))] {
            let low = focus.is_some();
            ui.focus = focus;
            ui.key(Key::End, T);
            assert_eq!(find(&ui.scene(SIZE, T, &Wide), "tester10").is_some(), low);
        }
    }

    #[test]
    fn the_switch_for_hidden_or_window() {
        let mut ui = still(players(0, false));
        ui.page("player", T);
        let is = |on, window| Some(Ok(Guard { on: Some(on), window, ..Default::default() }));
        let on = |ui: &mut Ui| {
            let s = ui.scene(SIZE, T, &Wide);
            let all = s.spots.iter().filter(|s| s.on);
            let all = all.filter_map(|s| if let Hit::Guard(t) = s.does { Some(t) } else { None });
            all.collect::<Vec<_>>()
        };
        let (several, window) = ((Switch::Several, false), (Switch::Window, true));
        // An older `live` has no such switch.
        ui.guard(None, is(true, None));
        let s = ui.scene(SIZE, T, &Wide);
        assert!(!s.spots.iter().any(|s| matches!(s.does, Hit::Guard((Switch::Window, _)))));
        ui.guard(None, is(true, Some(false)));
        assert_eq!(on(&mut ui), [(Switch::Several, true), (Switch::Window, false)]);
        // Both turned, one right after the other: each once, and the answer to the first turns the second not back.
        for turn in [several, window] {
            assert_eq!(ui.press(&Hit::Guard(turn), T), Some(Act::Guard(turn)));
            assert_eq!(ui.press(&Hit::Guard(turn), T), None);
        }
        ui.guard(None, is(true, Some(false)));
        assert_eq!(on(&mut ui), [several, window]);
        ui.guard(Some(several), is(false, Some(false)));
        assert_eq!(on(&mut ui), [several, window]);
        // It did not work: back, and only this one.
        ui.guard(Some(window), Some(Err("the disk is full".into())));
        assert_eq!(on(&mut ui), [several, (Switch::Window, false)]);
        assert_eq!(ui.says, "The disk is full");
    }

    #[test]
    fn a_link_sends_accounts_into_its_game() {
        let mut ui = still(players(0, false));
        ui.page("player", T);
        let is = |window, state: &str| {
            let mut all = accounts(4, false);
            (all[1].joined, all[1].does) = (true, "In Slime Shop".into());
            // What `live` says of the free one.
            (all[2].free, all[2].joined) = (state == "Free", state.starts_with("In "));
            all[2].does = state.into();
            Some(Ok(Guard { on: Some(true), window, accounts: Some(all), ..Default::default() }))
        };
        let buttons = |ui: &mut Ui| {
            let s = ui.scene(SIZE, T, &Wide);
            let ours = |h: &Hit| matches!(h, Hit::Link(_) | Hit::Join(_) | Hit::Leave(_));
            let all = s.spots.iter().filter(|s| ours(&s.does) && !s.off).map(|s| s.name.clone());
            (all.collect::<Vec<_>>(), s)
        };
        let good = "https://www.roblox.com/games/1/x?privateServerLinkCode=2";
        // An older `live` takes no link.
        ui.link(good);
        ui.guard(None, is(None, "Free"));
        let (all, s) = buttons(&mut ui);
        assert!(all.is_empty() && find(&s, "Link").is_none() && !ui.takes_link());
        // Without a link nobody can be sent.
        assert_eq!(ui.press(&Hit::Link(false), T), None);
        ui.guard(None, is(Some(false), "Free"));
        let (all, s) = buttons(&mut ui);
        assert!(all == ["Paste a link", "Leave as tester2"] && ui.takes_link());
        // But he sees how: a field that can be pressed, and the button that waits for it.
        let hint = find(&s, "Paste a game or invite link here").unwrap();
        let field = s.spots.iter().find(|s| s.does == Hit::Link(true)).unwrap();
        assert!(field.has((hint.x + 1.0, hint.y + 1.0)));
        assert!(s.spots.iter().any(|s| s.name == "Join as tester3" && s.off));
        assert!(find(&s, "Paste a link above, then press Join").is_some());
        assert_eq!(ui.press(&Hit::Join(3), T), None);
        assert_eq!(ui.press(&Hit::Link(true), T), Some(Act::Link));
        ui.link(good);
        // Other text is not shown, and the link stays.
        ui.link("hunter2");
        let (all, s) = buttons(&mut ui);
        let every = ["Remove the link", "Paste a link", "Leave as tester2", "Join as tester3"];
        assert_eq!(all, every);
        let short = "roblox.com/games/1/x?privateServerLinkCode=2";
        assert!(find(&s, short).is_some() && !seen(&s).iter().any(|t| t.1.contains("hunter2")));
        assert!(find(&s, "That did not work").is_some());

        // Once, whatever `live` says of it until it has answered.
        let join = Act::Join(3, good.into());
        assert_eq!(ui.press(&Hit::Join(3), T), Some(join.clone()));
        assert_eq!(ui.press(&Hit::Join(3), T), None);
        for state in ["Free", "Starts", "In Slime Shop"] {
            ui.guard(None, is(Some(false), state));
            let (all, s) = buttons(&mut ui);
            assert!(all == every[..3] && find(&s, "Joining").is_some(), "{state}: {all:?}");
        }
        // Refused: why, and he can try again.
        ui.guard(None, is(Some(false), "Free"));
        ui.said(join.clone(), Err("The server is full".into()), T);
        let (all, s) = buttons(&mut ui);
        assert!(all == every && find(&s, "The server is full").is_some());
        ui.press(&Hit::Join(3), T);
        ui.guard(None, is(Some(false), "In Slime Shop"));
        ui.said(join, Ok(()), T);
        let (all, s) = buttons(&mut ui);
        assert_eq!(all[2..], ["Leave as tester2", "Leave as tester3"]);
        assert!(find(&s, "None is free to join").is_some());
        // And out again, also when the link is gone.
        ui.press(&Hit::Link(false), T);
        assert_eq!(ui.press(&Hit::Leave(3), T), Some(Act::Leave(3)));
        assert_eq!(ui.press(&Hit::Leave(3), T), None);
        let (all, s) = buttons(&mut ui);
        assert!(all == ["Paste a link", "Leave as tester2"] && find(&s, "Leaving").is_some());
        ui.guard(None, is(Some(false), "Free"));
        ui.said(Act::Leave(3), Ok(()), T);
        assert!(find(&buttons(&mut ui).1, "Free").is_some());
    }

    #[test]
    fn a_player_that_has_just_ended_its_job_is_there_once() {
        let mut d = players(4, false);
        let gone = d.running.remove(0);
        (d.free[0].since, d.free[0].player) = (T - 500, gone.player.clone());
        let (free, run) = (Hit::Job(d.free[0].id), run(&gone, true));
        let job = Hit::Job(gone.id);
        d.ended = vec![Ended { job: gone, at: T, run }];
        let mut ui = still(data(3, false));
        ui.take(d, T);
        ui.page("player", T);
        for (at, ended) in [(T, true), (T + STAYS, false)] {
            let s = ui.scene(SIZE, at, &Wide);
            assert_eq!((hits(&s).contains(&&job), hits(&s).contains(&&free)), (ended, !ended));
            assert!(find(&s, "4 players open").is_some(), "the head counts who is open");
            let jobs = s.spots.iter().filter(|s| matches!(s.does, Hit::Job(_)));
            let who: Vec<_> = jobs.map(|s| s.name.split(',').next().unwrap()).collect();
            assert_eq!(who, ["Player 1", "Player 2", "Player 3", "Player 4"], "each in its place");
        }
    }

    #[test]
    fn each_page_pauses_its_own() {
        let mut ui = still(data(3, false));
        ui.take(players(3, false), T);
        ui.press(&Hit::Page(Page::Player), T);
        assert_eq!(ui.press(&Hit::Pause, T), Some(Act::Pause { on: true, player: true }));
        let s = ui.scene(SIZE, T, &Wide);
        assert!(find(&s, "Paused").is_some());
        // Finished has only kit's jobs: from here nothing leads there.
        assert!(!s.spots.iter().any(|s| s.does == Hit::Fails));
        let name = s.spots.iter().find(|s| s.does == Hit::Pause).map(|s| &*s.name);
        assert_eq!(name, Some("Resume, only what runs in the Roblox Player"));
        ui.press(&Hit::Page(Page::Now), T);
        assert!(find(&ui.scene(SIZE, T, &Wide), "6 running").is_some());
        // His view of each is kept, and an older file has only one word.
        ui.press(&Hit::View(View::Wall), T);
        ui.press(&Hit::Page(Page::Player), T);
        ui.press(&Hit::View(View::List), T);
        assert_eq!((ui.kept().as_str(), ui.page), ("wall list", Page::Player));
        ui.keep("town");
        assert_eq!(ui.kept(), "town wall");
    }

    #[test]
    fn a_pause_is_not_turned_back_by_an_older_reading() {
        let mut ui = still(data(3, false));
        assert_eq!(ui.press(&Hit::Pause, T), Some(Act::Pause { on: true, player: false }));
        assert_eq!(ui.press(&Hit::Pause, T), None);
        ui.said(Act::Pause { on: true, player: false }, Ok(()), T);
        ui.take(data(3, false), T + 10);
        assert!(find(&ui.scene(SIZE, T, &Wide), "Paused").is_some());
        ui.press(&Hit::Pause, T);
        ui.said(Act::Pause { on: false, player: false }, Err("the disk is full".into()), T);
        let s = ui.scene(SIZE, T, &Wide);
        assert!(find(&s, "That did not work").is_some() && find(&s, "3 running").is_some());
    }

    #[test]
    fn thirty_jobs_are_laid_out_in_two_milliseconds() {
        for page in ["list", "wall"] {
            let mut ui = still(data(30, false));
            ui.page(page, T);
            let once = |ui: &mut Ui| {
                let t = std::time::Instant::now();
                ui.scene(SIZE, T, &Wide);
                t.elapsed()
            };
            // The fastest of many: the other tests run beside this one.
            let best = (0..100).map(|_| once(&mut ui)).min().unwrap();
            assert!(best.as_micros() < 2000, "{page}: {best:?}");
        }
    }
}
