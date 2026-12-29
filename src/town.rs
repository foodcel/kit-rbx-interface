//! The Town in 3D: an island for each game, a house for each step of its chats' to-do lists, a fox for each job that runs.
//! Units: a house is 1.6 wide. x and y lie on the ground, z goes up. world.rs draws it, camera.rs looks at it, and the
//! names and pictures over it are in points.
use crate::camera::{Camera, P3};
use crate::op::*;
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

#[derive(Clone, Debug, Default)]
pub struct Town {
    /// Between the header and the footer, without the open job.
    pub room: Rect,
    pub games: Vec<Game>,
    pub pc: Pc,
    pub waiting: usize,
    /// Whose picture may hang at his fox, the most wanted first: what keeps failing, with or without one.
    pub cards: Vec<Card>,
    /// The job that is open: its fox gets a ring.
    pub open: Option<u64>,
    pub mouse: Option<(f32, f32)>,
    pub now: i64,
    /// No movement is wanted.
    pub still: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game {
    pub name: String,
    /// To-dos of its chats.
    pub done: usize,
    pub all: usize,
    /// Jobs of today, said when there are no to-dos.
    pub jobs: usize,
    pub running: Vec<Job>,
    pub asks: Option<Ask>,
    pub stuck: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Job {
    pub id: u64,
    pub title: String,
    pub fails: bool,
    /// Step `at` of `of`; 0 of 0: it does not say.
    pub at: usize,
    pub of: usize,
    /// It has just ended: whether it passed.
    pub ended: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    pub job: u64,
    /// "publish", "draft" or "cloud", in kit's words.
    pub what: String,
}

/// Shares from 0 to 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pc {
    pub other: f32,
    pub studios: f32,
    /// In steps of 0.1, or the chimneys never rest.
    pub cpu: f32,
    pub say: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub job: u64,
    pub game: String,
    pub title: String,
    pub picture: Option<(PathBuf, i64)>,
    /// "Same error 6 times", or "12:34 pm" for a picture that is not of this run, else "".
    pub says: String,
    pub fails: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    Job(u64),
    /// Its name: to its jobs.
    Game(String),
    /// Its island: the camera goes there.
    Fly(String),
    /// The camera goes back to everything.
    Whole,
    /// The question of this job.
    Publish(u64),
    Pc,
    Waiting,
    Card(u64),
}

const INK: u32 = 0xffededed;
const NEED: u32 = 0xffff8a2a;
const BG: u32 = 0xff1a1a1a;
/// Under words that stand over the picture.
const PLATE: u32 = 0xe61a1a1a;
const CARD: u32 = 0xff222222;
const SOFT: u32 = 0xffa3a3a3;
const WELL: u32 = 0xff141414;

const SEA: u32 = 0xff16303c;
/// The air far away.
const HAZE: u32 = 0xff1b3947;
const SHOAL: u32 = 0xff3f7f8c;
const KIT: u32 = 0xff86b0c2;
const SAND: u32 = 0xffd9c48f;
const CRANE: u32 = 0xfff2c14e;
const POLE: u32 = 0xfff0e6cf;
const HULL: u32 = 0xfff2f4f5;
const WOOD: u32 = 0xffa9784c;
const ORANGE: u32 = 0xfff07a28;
const CREAM: u32 = 0xfffaf1e4;
const DARK: u32 = 0xff33272a;
const TRUNK: u32 = 0xff7a5a3e;
const LEAVES: [u32; 3] = [0xff5b8f4c, 0xff6a9d55, 0xff4d8046];

/// The kinds of world.hlsl.
const HOUSE: f32 = 1.0;
const GLOWS: f32 = 2.0;
const WATER: f32 = 3.0;
const SHALLOW: f32 = 4.0;
const PLOT: f32 = 5.0;
const RING: f32 = 6.0;

/// From house to house, and from the last one to the edge of the grass.
const GAP: f32 = 2.4;
const EDGE: f32 = 1.7;
const WIDE: f32 = 1.6;
const ROOF: f32 = 0.24;
/// The top of the water; the grass is at 0.
const LOW: f32 = -0.85;
/// The most plots of an island, and those of a game without to-dos.
const MOST: usize = 40;
const FEW: usize = 4;
/// At least so much water between two islands: a boat and its pier fit in.
const APART: f32 = 7.0;
/// How long the pier of a boat is.
const PIER: f32 = 3.0;
/// A fox is never lower on the screen, in points.
const FOX: f32 = 22.0;
const TALL: f32 = 1.45;
/// The seat of who builds the next house, wherever that is.
const SITE: usize = usize::MAX;

struct Look {
    ground: u32,
    h: &'static [f32],
    wall: &'static [u32],
    roof: &'static [u32],
}
const GRASS: u32 = 0xff6fa35c;
const LOOKS: [Look; 5] = [
    Look {
        ground: GRASS,
        h: &[2.8, 4.4, 2.0, 5.2, 3.2, 3.8],
        wall: &[0xffe9e4d8, 0xffc9dbe6, 0xfff0cfb4],
        roof: &[0xffc8553d, 0xff4f6d7a, 0xff8a9ba3],
    },
    Look {
        ground: GRASS,
        h: &[1.5, 1.9, 1.5, 2.3],
        wall: &[0xffc79b74, 0xffdcb58c, 0xffb98a63],
        roof: &[0xff8f3029, 0xffa5382f],
    },
    Look {
        ground: 0xff7f8a78,
        h: &[1.6, 2.6, 2.0, 3.4, 1.4],
        wall: &[0xff8b7f72, 0xffa08a76, 0xff74757a],
        roof: &[0xff5a4a42, 0xff6d5a4a],
    },
    Look {
        ground: GRASS,
        h: &[1.8, 2.2, 1.6],
        wall: &[0xffb9a0d6, 0xffcbb8e2],
        roof: &[0xff7d5aa8, 0xff6b4c94],
    },
    Look {
        ground: GRASS,
        h: &[2.2, 1.7, 3.0],
        wall: &[0xffe8e2d4, 0xffcfd8c4],
        roof: &[0xff4f7f9b, 0xffd19a3f],
    },
];
/// The same look for the same name, every day.
fn look_of(name: &str) -> &'static Look {
    let first = |c: char| c.encode_utf16(&mut [0; 2])[0] as u32;
    let n = name.chars().fold(7u32, |n, c| n.wrapping_mul(31).wrapping_add(first(c)));
    &LOOKS[n as usize % LOOKS.len()]
}

/// "1 job", "1,204 jobs"
fn jobs(n: usize) -> String {
    let mut s = n.to_string();
    for at in (1..s.len()).rev().filter(|at| (s.len() - at) % 3 == 0).collect::<Vec<_>>() {
        s.insert(at, ',');
    }
    format!("{s} job{}", if n == 1 { "" } else { "s" })
}

fn share(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }
}
fn rgb(c: u32) -> P3 {
    [16, 8, 0].map(|at| (c >> at & 255) as f32 / 255.0)
}
fn hash(of: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    of.hash(&mut h);
    h.finish()
}
/// 0 to 1, the same every day.
fn dice(of: impl Hash) -> f32 {
    (hash(of) % 10_000) as f32 / 10_000.0
}
fn turned((x, y): (f32, f32), by: f32) -> (f32, f32) {
    let (s, c) = by.sin_cos();
    (x * c - y * s, x * s + y * c)
}

// ---- The things

/// Puts things into the world, all counted from `o`.
#[derive(Default)]
struct Make {
    o: P3,
    blocks: Vec<Solid>,
    balls: Vec<Solid>,
    flats: Vec<Solid>,
}
impl Make {
    fn solid(&self, [x, y, z]: P3, size: P3, color: u32) -> Solid {
        let at = [self.o[0] + x, self.o[1] + y, self.o[2] + z];
        Solid { at, size, color: rgb(color), top: [1.0, 1.0], ..Solid::default() }
    }
    /// From its corner, as wide, deep and high as that.
    fn block(&mut self, [x, y, z]: P3, size: P3, round: f32, color: u32) -> &mut Solid {
        let s = self.solid([x + size[0] / 2.0, y + size[1] / 2.0, z], size, color);
        self.blocks.push(Solid { round, ..s });
        self.blocks.last_mut().expect("just put there")
    }
    /// Around the middle of its foot.
    fn ball(&mut self, at: P3, size: P3, color: u32) -> &mut Solid {
        let s = self.solid(at, size, color);
        self.balls.push(Solid { round: -1.0, ..s });
        self.balls.last_mut().expect("just put there")
    }
    fn flat(&mut self, [x, y, z]: P3, (w, d): (f32, f32), what: f32, color: u32) -> &mut Solid {
        let s = self.solid([x + w / 2.0, y + d / 2.0, z], [w, d, 0.0], color);
        self.flats.push(Solid { what, ..s });
        self.flats.last_mut().expect("just put there")
    }
    /// Land in the water: a rim of sand, the ground, and shallow water all around.
    fn land(&mut self, w: f32, d: f32, rim: u32, ground: u32) {
        self.block([-0.9, -0.9, -1.4], [w + 1.8, d + 1.8, 0.95], 1.7, rim);
        self.block([0.0, 0.0, -0.6], [w, d, 0.6], 1.2, ground);
        let s = self.flat([-3.7, -3.7, LOW + 0.01], (w + 7.4, d + 7.4), SHALLOW, SHOAL);
        (s.round, s.lit) = (1.7, 2.8);
    }
    /// A fox that stands there and looks that way, `k` times as large as it is.
    fn fox(&mut self, at: P3, looks: f32, k: f32) {
        const BALLS: [(P3, P3, u32); 11] = [
            ([-0.46, 0.0, 0.02], [0.78, 0.30, 0.30], ORANGE),
            ([-0.80, 0.0, 0.07], [0.30, 0.21, 0.21], CREAM),
            ([0.0, 0.0, 0.0], [0.60, 0.54, 0.80], ORANGE),
            ([0.17, 0.0, 0.06], [0.34, 0.36, 0.56], CREAM),
            ([0.05, 0.0, 0.58], [0.62, 0.76, 0.58], ORANGE),
            ([0.20, 0.19, 0.61], [0.36, 0.34, 0.30], CREAM),
            ([0.20, -0.19, 0.61], [0.36, 0.34, 0.30], CREAM),
            ([0.33, 0.0, 0.65], [0.36, 0.22, 0.20], CREAM),
            ([0.48, 0.0, 0.72], [0.12, 0.12, 0.10], DARK),
            ([0.32, 0.15, 0.87], [0.09, 0.10, 0.11], DARK),
            ([0.32, -0.15, 0.87], [0.09, 0.10, 0.11], DARK),
        ];
        let there = |[x, y, z]: P3| {
            let (x, y) = turned((x * k, y * k), looks);
            [at[0] + x, at[1] + y, at[2] + z * k]
        };
        for (off, size, color) in BALLS {
            self.ball(there(off), size.map(|v| v * k), color).turn = looks;
        }
        for (y, z, wide, high, color) in
            [(0.24, 1.0, 0.26, 0.42, ORANGE), (0.24, 1.0, 0.15, 0.3, DARK)]
        {
            for y in [y, -y] {
                let x = if color == DARK { 0.10 } else { 0.0 };
                let s =
                    self.solid(there([x, y, z]), [wide * 0.8, wide, high].map(|v| v * k), color);
                self.blocks.push(Solid { turn: looks, top: [0.05, 0.05], ..s });
            }
        }
        for y in [0.13, -0.13] {
            let s = self.solid(there([0.2, y, 0.0]), [0.18, 0.14, 0.26].map(|v| v * k), DARK);
            self.blocks.push(Solid { turn: looks, round: 0.06 * k, ..s });
        }
    }
}

/// One game. Its plots fill up from the back; above the most of them a house stands for several to-dos, for as many on
/// every island.
struct Isle<'a> {
    game: &'a Game,
    look: &'static Look,
    id: u64,
    cols: usize,
    plots: usize,
    built: usize,
    w: f32,
    d: f32,
    /// Its corner in the world.
    o: (f32, f32),
    /// Which job works at which plot.
    foxes: Vec<(&'a Job, usize)>,
}
impl<'a> Isle<'a> {
    fn new(game: &'a Game, each: usize) -> Self {
        let (look, id) = (look_of(&game.name), hash(&game.name));
        // Without to-dos it is as small as they get.
        let plots = if game.all > 0 { game.all.div_ceil(each) } else { FEW };
        let built = if game.done < game.all { game.done / each } else { plots };
        let cols = (plots as f32 * 1.7).sqrt().ceil() as usize;
        let long = |n: usize| n as f32 * GAP - (GAP - WIDE) + 2.0 * EDGE;
        let (w, d) = (long(cols), long(plots.div_ceil(cols)));
        Isle { game, look, id, cols, plots, built, w, d, o: (0.0, 0.0), foxes: vec![] }
    }
    fn at(&self, i: usize) -> (f32, f32) {
        (EDGE + (i % self.cols) as f32 * GAP, EDGE + (i / self.cols) as f32 * GAP)
    }
    fn high(&self, i: usize) -> f32 {
        self.look.h[i * 5 % self.look.h.len()]
    }
    /// Above the highest roof and the cranes.
    fn cloud(&self) -> P3 {
        let high = self.look.h.iter().fold(2.4, |a, b| f32::max(a, *b));
        [self.w / 2.0, self.d / 2.0, high + 3.4]
    }
    /// In open water, at the end of a small pier.
    fn boat(&self) -> P3 {
        [(self.w - 5.4) / 2.0, self.d + 0.9 + PIER, LOW]
    }
    /// The first one builds the next house, the others are on the highest roofs, where they are seen; each stays there while its job runs.
    fn settle(&mut self, seats: &mut HashMap<u64, usize>) {
        let mut roofs: Vec<usize> = (0..self.built).collect();
        roofs.sort_by(|&a, &b| self.high(b).total_cmp(&self.high(a)).then(b.cmp(&a)));
        let new: Vec<usize> =
            std::iter::once(SITE).chain(roofs).chain(self.built + 1..self.plots).collect();
        let mut jobs: Vec<&Job> = self.game.running.iter().collect();
        jobs.sort_by_key(|j| !seats.contains_key(&j.id));
        for job in jobs {
            let old = seats.remove(&job.id);
            let fits = |seat: &usize| {
                let plot = if *seat == SITE { self.built } else { *seat };
                let free = plot < self.plots && self.foxes.iter().all(|f| f.1 != plot);
                free.then_some((*seat, plot))
            };
            if let Some((seat, plot)) = old.iter().chain(&new).find_map(fits) {
                seats.insert(job.id, seat);
                self.foxes.push((job, plot));
            }
        }
    }
    /// The world's corners of what stands on it from `low` to `high`.
    fn corners(&self, (x, y): (f32, f32), (w, d): (f32, f32), low: f32, high: f32) -> [P3; 8] {
        let (x, y) = (self.o.0 + x, self.o.1 + y);
        std::array::from_fn(|i| {
            let pick = |bit: usize, a: f32, b: f32| if i >> bit & 1 == 0 { a } else { b };
            [pick(0, x, x + w), pick(1, y, y + d), pick(2, low, high)]
        })
    }
    /// All of it, for the camera.
    fn around(&self) -> [P3; 8] {
        let high = (0..self.plots).map(|i| self.high(i)).fold(1.0, f32::max);
        self.corners((-0.9, -0.9), (self.w + 1.8, self.d + 1.8), LOW, high)
    }
    /// The next house: `up` from the ground, the job so far through its steps. Gives back how high its fox stands.
    fn site(&self, m: &mut Make, plot: usize, up: f32, far: f32, swing: f32) -> f32 {
        let ((x, y), high) = (self.at(plot), self.high(plot));
        let (t, h) = ((high + 0.5) * up, high * up * (0.12 + 0.6 * far));
        m.block([x, y, 0.0], [WIDE, WIDE, h], 0.0, 0xffb9b4a8).what = HOUSE;
        for (a, b) in
            [(-0.16, -0.16), (WIDE + 0.08, -0.16), (-0.16, WIDE + 0.08), (WIDE + 0.08, WIDE + 0.08)]
        {
            m.block([x + a, y + b, 0.0], [0.08, 0.08, t], 0.0, POLE);
        }
        for z in [t * 0.36, t * 0.7, t] {
            for (a, b, w, d) in [
                (-0.16, -0.16, WIDE + 0.32, 0.08),
                (-0.16, WIDE + 0.08, WIDE + 0.32, 0.08),
                (-0.16, -0.16, 0.08, WIDE + 0.32),
                (WIDE + 0.08, -0.16, 0.08, WIDE + 0.32),
            ] {
                m.block([x + a, y + b, z - 0.07], [w, d, 0.07], 0.0, POLE);
            }
        }
        // The crane stands behind it and swings its load over it.
        let (cx, cy, top) = (x - 0.42, y - 0.42, t + 2.1 * up);
        m.block([cx - 0.11, cy - 0.11, 0.0], [0.22, 0.22, top + 0.5 * up], 0.0, CRANE);
        let angle = std::f32::consts::FRAC_PI_4 + 0.55 * swing;
        let mut beam = |from: f32, to: f32, z: f32, thick: f32, color: u32| {
            let (a, b) = turned(((from + to) / 2.0 * up, 0.0), angle);
            let s = m.solid([cx + a, cy + b, z], [(to - from) * up, thick, thick], color);
            m.blocks.push(Solid { turn: angle, ..s });
        };
        beam(-0.9, 2.5, top, 0.16, CRANE);
        beam(-0.95, -0.5, top - 0.2, 0.34, 0xff8d9296);
        let reach = 1.35 + 0.8 * far;
        let (a, b) = turned((reach * up, 0.0), angle);
        let hook = (top - h - 1.9 * up).max(0.3);
        m.block([cx + a - 0.02, cy + b - 0.02, top - hook], [0.04, 0.04, hook], 0.0, POLE);
        m.block(
            [cx + a - 0.17, cy + b - 0.17, top - hook - 0.26 * up],
            [0.34, 0.34, 0.26 * up],
            0.0,
            WOOD,
        );
        h
    }
}

/// The PC: 32 blocks for its memory, 16 chimneys for its processor.
const PC: (f32, f32) = (13.2 * PC_K, 6.6 * PC_K);
/// So large are its things: the games are the main thing here.
const PC_K: f32 = 0.7;
fn power(pc: &Pc, cpu: f32, m: &mut Make) {
    const TALL: [f32; 16] =
        [0.9, 0.3, 0.6, 0.2, 0.5, 0.8, 0.25, 0.4, 0.7, 0.2, 0.55, 0.3, 0.45, 0.35, 0.6, 0.15];
    let (other, all) = (share(pc.other) * 32.0, (share(pc.other) + share(pc.studios)) * 32.0);
    m.land(PC.0, PC.1, 0xff8e959b, 0xffa9b0b5);
    let (blocks, flats) = (m.blocks.len(), m.flats.len());
    for i in 0..32 {
        let (x, y) = (0.9 + (i % 8) as f32 * 0.88, 0.95 + (i / 8) as f32 * 1.25);
        if (i as f32) < all {
            let color = if (i as f32) < other { 0xff5d666d } else { KIT };
            m.block([x, y, 0.0], [0.64, 0.86, 1.1], 0.1, color);
            m.block([x + 0.16, y + 0.2, 1.1], [0.32, 0.46, 0.09], 0.08, 0xffc9ced2);
        } else {
            m.flat([x, y, 0.012], (0.64, 0.86), PLOT, 0xff1c262c);
        }
    }
    for (i, tall) in TALL.iter().enumerate() {
        let (x, y) = (8.5 + (i % 4) as f32 * 1.0, 0.95 + (i / 4) as f32 * 1.25);
        m.block([x, y, 0.0], [0.66, 0.66, 0.3 + 5.0 * share(cpu) * tall], 0.12, 0xffdfe4e7);
    }
    for s in m.blocks[blocks..].iter_mut().chain(&mut m.flats[flats..]) {
        s.at = std::array::from_fn(|i| m.o[i] + (s.at[i] - m.o[i]) * PC_K);
        s.size = s.size.map(|v| v * PC_K);
        s.round *= PC_K;
    }
}

/// What waits for the owner's yes, with its pier. `come`: 0 out at sea, 1 at its place.
fn boat(i: &Isle, come: f32, bob: f32, m: &mut Make) {
    let [x, y, z] = i.boat();
    m.block([x + 4.0, i.d + 0.5, LOW - 0.5], [0.8, PIER + 0.3, 0.72], 0.0, WOOD);
    for d in [0.8, 1.9, 2.9] {
        for a in [3.92, 4.72] {
            m.block([x + a, i.d + 0.5 + d, LOW - 0.6], [0.16, 0.16, 1.1], 0.0, 0xff86603c);
        }
    }
    let (o, was) = (m.o, m.blocks.len());
    m.o = [o[0] + x - 7.0 * (1.0 - come), o[1] + y, o[2] + z + 0.07 * bob];
    m.block([0.0, 0.1, -0.35], [5.0, 1.7, 0.95], 0.55, HULL).top = [1.08, 1.12];
    m.block([0.06, 0.16, -0.36], [4.88, 1.58, 0.5], 0.55, 0xffc8553d).top = [1.02, 1.03];
    m.block([0.35, 0.35, 0.6], [1.15, 1.2, 1.15], 0.12, HULL);
    m.block([0.42, 0.28, 1.15], [1.14, 1.34, 0.34], 0.1, 0xff2a3b44);
    m.block([0.25, 0.25, 1.75], [1.35, 1.4, 0.14], 0.14, 0xffc8553d);
    for (low, x, high) in
        [(0xffc8553d, 1.85, 0xff4f8f5e), (0xff4f7f9b, 2.87, 0xffc8553d), (0xffd19a3f, 3.89, 0)]
    {
        m.block([x, 0.35, 0.6], [0.92, 1.24, 0.72], 0.0, low);
        if high != 0 {
            m.block([x, 0.35, 1.34], [0.92, 1.24, 0.72], 0.0, high);
        }
    }
    m.block([0.88, 0.9, 1.85], [0.08, 0.08, 1.75], 0.0, HULL);
    // It flies out to sea.
    m.block([-0.26, 0.92, 2.95], [1.14, 0.04, 0.62], 0.0, NEED).what = GLOWS;
    for s in &mut m.blocks[was..] {
        s.lean += 0.012 * bob;
    }
    m.o = o;
}

/// Over what keeps failing.
fn cloud([x, y, z]: P3, time: f32, k: f32, m: &mut Make) {
    let x = x + 0.35 * (time * 0.35).sin();
    for (a, b, c, w, d, h) in [
        (0.0, 0.0, 0.0, 3.4, 2.4, 1.9),
        (-1.5, 0.25, -0.05, 2.3, 1.8, 1.25),
        (1.55, -0.1, -0.05, 2.4, 1.9, 1.4),
        (0.6, 0.75, -0.1, 2.0, 1.6, 1.15),
        (-0.55, -0.8, -0.05, 2.1, 1.6, 1.2),
    ] {
        m.ball([x + a * k, y + b * k, z + c * k], [w * k, d * k, h * k], 0xff9fb0ba);
    }
    for i in 0..16 {
        let (a, b) = (dice((i, 1)) * 3.6 - 1.8, dice((i, 2)) * 1.9 - 0.95);
        let fall = (time * 0.9 + dice((i, 3))).fract();
        let drop = m.solid(
            [x + (a - 0.35 * fall) * k, y + b * k, z - 0.5 - 2.9 * fall],
            [0.05 * k, 0.05 * k, 0.55 * k * (1.0 - (2.0 * fall - 1.0).powi(6))],
            0xffa9c3d1,
        );
        m.blocks.push(Solid { lean: 0.12, what: GLOWS, ..drop });
    }
}

// ---- Where the islands lie

/// The middle of an island, and how wide and deep it is.
type Land = [f32; 4];
/// Each keeps its place as long as it has room there. A new one gets the free place nearest to the middle, as the window is wide.
fn lay(lands: &mut HashMap<u64, Land>, isles: &[Isle]) {
    let clash = |a: &Land, b: &Land| {
        (0..2).all(|i| (a[i] - b[i]).abs() < (a[i + 2] + b[i + 2]) / 2.0 + APART)
    };
    lands.retain(|id, _| isles.iter().any(|i| i.id == *id));
    // The PC lies in the middle, the raft before it.
    let mut taken: Vec<Land> = vec![[0.0, 1.6, PC.0, PC.1 + 3.2]];
    let mut new = vec![];
    for i in isles {
        let here = lands.get(&i.id).map(|l| [l[0], l[1], i.w, i.d]);
        match here.filter(|h| taken.iter().all(|t| !clash(h, t))) {
            Some(h) => {
                lands.insert(i.id, h);
                taken.push(h);
            }
            None => new.push(i),
        }
    }
    // The large ones first: the small ones fit in between.
    new.sort_by(|a, b| (b.w * b.d).total_cmp(&(a.w * a.d)).then(a.id.cmp(&b.id)));
    for i in new {
        let far = |x: f32, y: f32| ((x - y) / 1.75).powi(2) + (x + y).powi(2);
        // The nearest free place touches one or two of the others: one it lies beside or in a corner of two.
        let beside = |k: usize, long: f32| {
            let off = move |t: &Land| (t[k + 2] + long) / 2.0 + APART + 0.01;
            taken.iter().flat_map(|t| [t[k] - off(t), t[k] + off(t)]).collect::<Vec<f32>>()
        };
        let (xs, ys) = (beside(0, i.w), beside(1, i.d));
        // Where `far` is least on a line along x or y.
        let k = (1.0 - 1.75f32.powi(2)) / (1.0 + 1.75f32.powi(2));
        let all = xs.iter().flat_map(|&x| ys.iter().map(move |&y| (x, y)));
        let all = all.chain(xs.iter().map(|&x| (x, k * x))).chain(ys.iter().map(|&y| (k * y, y)));
        let free = all.filter(|&(x, y)| taken.iter().all(|t| !clash(&[x, y, i.w, i.d], t)));
        let best = free.min_by(|a, b| far(a.0, a.1).total_cmp(&far(b.0, b.1)));
        // There is always one: beside the outermost.
        let (x, y) = best.unwrap_or_default();
        lands.insert(i.id, [x, y, i.w, i.d]);
        taken.push([x, y, i.w, i.d]);
    }
}

// ---- All of it

/// What stays from one scene to the next.
#[derive(Default)]
pub struct Keep {
    pub camera: Camera,
    lands: HashMap<u64, Land>,
    /// Which house a job has.
    seats: HashMap<u64, usize>,
    /// The foxes of the scene before, and those that are just going.
    foxes: Vec<Gone>,
    gone: Vec<Gone>,
    hung: Vec<Hung>,
    /// Where each name stands beside its island.
    names: HashMap<u64, usize>,
    /// Seconds that something has moved: at rest the water stands still too.
    time: f32,
    when: i64,
}
#[derive(Clone)]
struct Gone {
    job: u64,
    at: P3,
}
/// A card, how far its corner is from what it belongs to, and if it has a place now or is just going.
struct Hung {
    card: Card,
    off: (f32, f32),
    here: bool,
    at: (f32, f32),
}
/// A number on its way (view.rs, `Moves::go`): what moves, where it begins when it is new, and where it goes.
pub type Go<'a> = dyn FnMut((&'static str, u64, u8), f32, f32) -> f32 + 'a;

impl Keep {
    /// The camera goes to this island.
    pub fn fly(&mut self, name: &str) {
        if let Some(&[x, y, w, d]) = self.lands.get(&hash(name)) {
            let (w, d) = (w / 2.0 + 0.9, d / 2.0 + 0.9);
            let all = [(-w, -d), (w, -d), (-w, d), (w, d)];
            let at = |z: f32| all.map(|(a, b)| [x + a, y + b, z]);
            self.camera.fly(&[at(LOW), at(3.6)].concat());
        }
    }
}

/// How words are set: larger in a large window.
#[derive(Clone, Copy)]
struct Print {
    cap: Type,
    bold: Type,
    line: f32,
}
fn line(r: Rect, text: &str, font: Type, color: u32) -> Op {
    Op::Text { r, text: text.into(), font, right: false, wrap: false, color, copy: false }
}
fn over(a: &Rect, b: &Rect, gap: f32) -> bool {
    a.x < b.x + b.w + gap && b.x < a.x + a.w + gap && a.y < b.y + b.h + gap && b.y < a.y + a.h + gap
}
fn faded(alpha: f32, ops: &mut Vec<Op>, body: impl FnOnce(&mut Vec<Op>)) {
    if alpha < 1.0 {
        ops.push(Op::Fade { alpha, dx: 0.0, dy: 0.0 });
    }
    body(ops);
    if alpha < 1.0 {
        ops.push(Op::Unfade);
    }
}

/// What is drawn, what can be clicked, and whether it goes on moving by itself.
pub fn town(
    t: &Town,
    keep: &mut Keep,
    m: &dyn Measure,
    go: &mut Go,
) -> (Vec<Op>, Vec<Spot<Hit>>, bool) {
    let room = t.room;
    if !(room.w >= 60.0 && room.h >= 60.0) {
        return (vec![Op::Fill { r: room, round: 0.0, color: SEA }], vec![], false);
    }
    // Then there is only room for names.
    let small = room.w < 675.0 || room.h < 482.0;
    let print = if (room.w / 1180.0).min(room.h / 656.0) < 1.4 {
        Print { cap: Type::Cap, bold: Type::CapBold, line: 16.0 }
    } else {
        Print { cap: Type::Body, bold: Type::Bold, line: 20.0 }
    };

    // ---- Who is where
    let each = t.games.iter().map(|g| g.all).max().unwrap_or(0).div_ceil(MOST).max(1);
    let mut isles: Vec<Isle> = t.games.iter().map(|g| Isle::new(g, each)).collect();
    isles.sort_by_key(|i| i.id);
    isles.dedup_by_key(|i| i.id);
    lay(&mut keep.lands, &isles);
    for i in &mut isles {
        let l = keep.lands[&i.id];
        // The camera looks at where it goes, not after it.
        i.o = (l[0] - i.w / 2.0, l[1] - i.d / 2.0);
        i.settle(&mut keep.seats);
    }
    let raft = [-3.2, PC.1 / 2.0 + 1.6, LOW];
    let pc = [-PC.0 / 2.0, -PC.1 / 2.0, 0.0];
    let box_ = |x: f32, y: f32, w: f32, d: f32, high: f32| {
        [(x, y), (x + w, y), (x, y + d), (x + w, y + d)]
            .map(|(x, y)| [[x, y, LOW], [x, y, high]])
            .concat()
    };
    let pc_box = |high: f32| box_(pc[0] - 0.9, pc[1] - 0.9, PC.0 + 1.8, PC.1 + 1.8, high);
    let raft_box = box_(raft[0], raft[1], 6.4, 1.9, 0.3);
    let mut all: Vec<P3> = isles.iter().flat_map(|i| i.around()).collect();
    all.extend(pc_box(0.9).iter().chain(&raft_box));
    let moving = keep.camera.go(room, &all, t.still, t.now);
    let eye = keep.camera.eye();

    // A question may lie there all night: only work moves the water.
    let busy = isles.iter().any(|i| !i.foxes.is_empty()) && !t.still;
    if (busy || moving) && !t.still {
        keep.time += ((t.now - keep.when) as f32 / 1000.0).clamp(0.0, 0.1);
        keep.time %= 3600.0;
    }
    keep.when = t.now;
    let time = keep.time;

    // ---- What can be clicked, the nearer over the further
    let hull = |all: &[P3]| {
        let see = |p: P3| eye.see(p).map(|s| s.0);
        let mut seen: Vec<_> = all.iter().filter_map(|&p| see(p)).collect();
        if seen.is_empty() {
            return None;
        }
        // A part of it is behind the camera: then up to there.
        if seen.len() < all.len() {
            let ways = all.iter().flat_map(|a| all.iter().map(move |b| (a, b)));
            let on = |(a, b): (&P3, &P3), i: usize| {
                std::array::from_fn(|k| a[k] + (b[k] - a[k]) * i as f32 / 16.0)
            };
            seen.extend(ways.flat_map(|w| (1..16).map(move |i| on(w, i))).filter_map(see));
        }
        Some(Body::around(seen))
    };
    let bounds = |b: &Body| {
        let (mut a, mut z) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for p in &b.0 {
            (a, z) = ((a.0.min(p.0), a.1.min(p.1)), (z.0.max(p.0), z.1.max(p.1)));
        }
        rect(a.0, a.1, z.0 - a.0, z.1 - a.1)
    };
    let inside = |r: Rect| {
        let (x, y) = (r.x.max(room.x), r.y.max(room.y));
        let (w, h) = ((r.x + r.w).min(room.x + room.w) - x, (r.y + r.h).min(room.y + room.h) - y);
        (w > 0.0 && h > 0.0).then(|| rect(x, y, w, h))
    };
    let mut spots: Vec<Spot<Hit>> = vec![];
    let put = |spots: &mut Vec<Spot<Hit>>, shape: Vec<Body>, does: Hit, name: String| {
        let all = shape.iter().map(bounds).reduce(|a, b| {
            let (x, y) = (a.x.min(b.x), a.y.min(b.y));
            rect(x, y, (a.x + a.w).max(b.x + b.w) - x, (a.y + a.h).max(b.y + b.h) - y)
        });
        if let Some(r) = all.and_then(inside) {
            spots.push(Spot { r, shape, does, role: Role::Button, name, on: false, off: false });
        }
    };
    let deep = |i: &Isle| {
        let (x, y) = (i.o.0 + i.w / 2.0 - eye.from[0], i.o.1 + i.d / 2.0 - eye.from[1]);
        x * x + y * y
    };
    isles.sort_by(|a, b| deep(b).total_cmp(&deep(a)));
    // Each island on the screen, with its houses.
    let bodies: Vec<(Option<Body>, Vec<Body>)> = isles
        .iter()
        .map(|i| {
            let ground = i.corners((-0.9, -0.9), (i.w + 1.8, i.d + 1.8), LOW, 0.0);
            let house = |n: usize| i.corners(i.at(n), (WIDE, WIDE), 0.0, i.high(n) + ROOF);
            (hull(&ground), (0..i.built).filter_map(|n| hull(&house(n))).collect())
        })
        .collect();
    for (i, (ground, houses)) in isles.iter().zip(&bodies) {
        let all = ground.iter().chain(houses).cloned().collect();
        put(&mut spots, all, Hit::Fly(i.game.name.clone()), format!("Go to {}", i.game.name));
    }
    // What else names and cards keep off.
    let mut things: Vec<Body> = vec![];
    let waits = format!("{} waiting", t.waiting);
    // As high as its chimneys.
    let pc_body = hull(&pc_box(PC_K * (0.3 + 4.5 * share(t.pc.cpu)).max(1.2)));
    if let Some(b) = pc_body.clone() {
        put(&mut spots, vec![b.clone()], Hit::Pc, format!("This PC, {}", t.pc.say));
        things.push(b);
    }
    if let Some(b) = hull(&raft_box).filter(|_| t.waiting > 0) {
        put(&mut spots, vec![b.clone()], Hit::Waiting, waits.clone());
        things.push(b);
    }
    for i in &isles {
        let Some(ask) = &i.game.asks else { continue };
        let [x, y, z] = i.boat();
        if let Some(b) = hull(&i.corners((x, y), (5.2, 1.9), z, 1.6)) {
            let name = format!("{} {}", asks(ask), i.game.name);
            put(&mut spots, vec![b.clone()], Hit::Publish(ask.job), name);
            things.push(b);
        }
    }
    // How many of 25 points of it lie on something, its own ground aside.
    let solid = bodies.iter().flat_map(|(ground, houses)| ground.iter().chain(houses));
    let solid: Vec<(Rect, &Body)> = solid.chain(&things).map(|b| (bounds(b), b)).collect();
    let covers = |r: &Rect, own: Option<&Body>| {
        let near = solid.iter().filter(|(b, _)| over(b, r, 0.0)).map(|b| b.1);
        let all: Vec<&Body> = near.filter(|b| own.is_none_or(|o| !std::ptr::eq(*b, o))).collect();
        (0..25)
            .map(|i| (r.x + r.w * (i % 5) as f32 / 4.0, r.y + r.h * (i / 5) as f32 / 4.0))
            .filter(|p| all.iter().any(|b| b.has(*p)))
            .count() as f32
    };

    // ---- The world
    let mut w = Make::default();
    let wide = eye.far * 60.0;
    w.flat([eye.from[0] - wide / 2.0, eye.from[1] - wide / 2.0, LOW], (wide, wide), WATER, SEA);
    let looks = (eye.from[1]).atan2(eye.from[0]);
    let looks = |p: P3| {
        let (x, y) = (eye.from[0] - p[0], eye.from[1] - p[1]);
        if x == 0.0 && y == 0.0 { looks } else { y.atan2(x) }
    };
    // As large as it is, or as it has to be to be seen.
    let large = |p: P3| eye.see(p).map_or(1.0, |s| (FOX / (TALL * s.1)).max(1.0));
    let pointed = t.mouse;
    let (mut heads, mut foxes): (HashMap<u64, P3>, Vec<Gone>) = Default::default();
    let mut badges = vec![];
    for i in &isles {
        let own = i.id;
        let l = keep.lands[&own];
        let (x, y) = (go(("land", own, 0), l[0], l[0]), go(("land", own, 1), l[1], l[1]));
        let here = go(("isle", own, 0), 0.0, 1.0);
        // A new one comes up out of the sea.
        w.o = [x - i.w / 2.0, y - i.d / 2.0, -7.0 * (1.0 - here)];
        w.land(i.w, i.d, SAND, i.look.ground);
        trees(i, &mut w);
        // A new house grows out of the ground.
        let stands = go(("built", own, 0), i.built as f32, i.built as f32);
        for n in 0..i.plots {
            let ((x, y), work) = (i.at(n), i.foxes.iter().any(|f| f.1 == n));
            if n < i.built {
                let up = 0.15 + 0.85 * share(stands - n as f32);
                let h = i.high(n) * up;
                let lit = go(("lit", own ^ n as u64, 0), 0.0, if work { 1.0 } else { 0.0 });
                let s =
                    w.block([x, y, 0.0], [WIDE, WIDE, h], 0.0, i.look.wall[n % i.look.wall.len()]);
                (s.what, s.lit) = (HOUSE, lit);
                roof(i, n, [x, y, h], &mut w);
            } else if !work {
                w.flat([x, y, 0.012], (WIDE, WIDE), PLOT, !0);
            }
        }
        for &(job, plot) in &i.foxes {
            let id = job.id;
            // The step it is at moves on: the fox hops, the house goes up.
            let step = go(("step", id, 0), job.at as f32, job.at as f32);
            let left = share((job.at as f32 - step).abs());
            let far = if job.of > 0 { share((step - 0.5) / job.of as f32) } else { 0.5 };
            let here = go(("fox", id, 0), 0.0, 1.0);
            let (x, y) = i.at(plot);
            let high = if plot < i.built {
                i.high(plot) + ROOF
            } else {
                let up = go(("site", id << 8 | plot as u64, 0), 0.0, 1.0);
                i.site(&mut w, plot, up, far, (time * 0.5 + dice(id) * 6.0).sin())
            };
            let at = [
                go(("fox", id, 1), x, x),
                go(("fox", id, 2), y, y),
                go(("fox", id, 3), high, high),
            ];
            let at = [at[0] + WIDE / 2.0, at[1] + WIDE / 2.0, at[2]];
            let real = [w.o[0] + at[0], w.o[1] + at[1], w.o[2] + at[2]];
            let k = large(real);
            // While it works it bobs a little, each in its own time.
            let work = if job.ended.is_none() {
                (time * 5.0 + dice(id) * 6.0).sin().abs() * 0.1
            } else {
                0.0
            };
            let hop = (1.6 * left * (1.0 - left) + work) * k;
            let head = [real[0], real[1], real[2] + hop + TALL * k];
            if let Some((p, s)) = eye.see(head) {
                let half = (0.45 * k * s).max(12.0);
                let r = rect(p.0 - half, p.1 - 2.0, 2.0 * half, (TALL * k * s).max(24.0));
                let how = match job.ended {
                    Some(true) => ", passed",
                    Some(false) => ", failed",
                    None if job.fails => ", keeps failing",
                    None => "",
                };
                put(&mut spots, vec![square(&r)], Hit::Job(id), format!("{}{how}", job.title));
                if let Some(ok) = job.ended {
                    badges.push(((p.0 + half * 0.8, p.1 + 4.0), ok, go(("did", id, 0), 0.3, 1.0)));
                }
                let big = if pointed.is_some_and(|m| r.has(m)) && !keep.camera.drags() {
                    1.25
                } else {
                    1.0
                };
                let big = go(("big", id, 0), big, big);
                w.fox([at[0], at[1], at[2] + hop], looks(real), k * big * here);
            }
            if t.open == Some(id) {
                let r = 2.3 * k;
                w.flat([at[0] - r / 2.0, at[1] - r / 2.0, at[2] + 0.02], (r, r), RING, !0);
            }
            // Its card hangs still while it bobs.
            heads.insert(id, [real[0], real[1], real[2] + TALL * k]);
            foxes.push(Gone { job: id, at: real });
        }
        if i.game.stuck {
            cloud(i.cloud(), time, go(("cloud", own, 0), 0.0, 1.0).max(0.01), &mut w);
        }
        if let Some(ask) = &i.game.asks {
            // It comes in from the sea.
            let come = go(("boat", ask.job, 0), 0.0, 1.0);
            boat(i, come, (time * 1.1 + dice(own) * 6.0).sin(), &mut w);
        }
    }
    // Who is no longer there goes.
    keep.seats.retain(|job, _| foxes.iter().any(|f| f.job == *job));
    keep.gone.append(&mut keep.foxes);
    keep.gone.retain(|g| foxes.iter().all(|f| f.job != g.job));
    keep.foxes = foxes;
    w.o = [0.0; 3];
    keep.gone.retain(|g| {
        let here = go(("gone", g.job, 0), 1.0, 0.0);
        if here > 0.0 {
            w.fox(g.at, looks(g.at), large(g.at) * here);
        }
        here > 0.0
    });
    w.o = pc;
    power(&t.pc, go(("cpu", 0, 0), t.pc.cpu, t.pc.cpu), &mut w);
    if t.waiting > 0 {
        let here = go(("raft", 0, 0), 0.0, 1.0);
        w.o = [raft[0], raft[1] + 5.0 * (1.0 - here), raft[2] + 0.05 * (time * 1.3).sin()];
        for n in 0..5 {
            w.block(
                [0.0, n as f32 * 0.38, -0.15],
                [6.4, 0.34, 0.36],
                0.0,
                if n % 2 == 0 { WOOD } else { 0xff9b6c43 },
            );
        }
        for n in 0..t.waiting.min(3) {
            let at = [1.1 + n as f32 * 2.1, 0.95, 0.21];
            let real = [raft[0] + at[0], raft[1] + at[1], at[2] + LOW];
            w.fox(at, looks(real), large(real).min(1.6));
        }
    }

    let middle = eye.ground((room.x + room.w / 2.0, room.y + room.h / 2.0));
    let world = World {
        r: room,
        eye: eye.matrix(),
        from: eye.from,
        light: [-0.36, 0.55, 0.75],
        sun: ([middle.0, middle.1, 0.0], (eye.far * 0.75).clamp(12.0, 90.0)),
        fog: (rgb(HAZE), eye.far * 4.0 + 40.0),
        time,
        blocks: w.blocks,
        balls: w.balls,
        flats: w.flats,
    };
    let mut ops = vec![Op::World(Box::new(world))];

    // ---- Words over it
    for ((x, y), ok, k) in badges {
        ops.push(Op::Circle { at: (x, y), radius: 9.0 * k, color: BG });
        let tick = [(-4.0, 0.5), (-1.0, 3.0), (4.0, -3.0)];
        let cross = [[(-3.0, -3.0), (3.0, 3.0)], [(3.0, -3.0), (-3.0, 3.0)]];
        let lines: &[&[(f32, f32)]] = if ok { &[&tick] } else { &[&cross[0], &cross[1]] };
        ops.extend(lines.iter().map(|l| {
            let points = l.iter().map(|p| (x + p.0 * k, y + p.1 * k)).collect();
            Op::Line { points, wide: 1.6 * k, dash: 0.0, color: INK }
        }));
    }
    // The head of the page lies over the sea, and what stands in the lower corner.
    let mut taken = vec![
        rect(room.x, room.y, room.w.min(480.0), 52.0),
        rect(room.x + room.w - 330.0, room.y + room.h - 48.0, 330.0, 48.0),
    ];
    let mut names: Vec<Name> = vec![];
    for (i, (ground, _)) in isles.iter().zip(&bodies) {
        let g = i.game;
        let mut say = if g.all > 0 {
            format!("{} of {} to-dos", g.done, g.all)
        } else {
            format!("{} today", jobs(g.jobs))
        };
        let n = g.running.iter().filter(|j| j.ended.is_none()).count();
        if n > 0 {
            say += &format!(" · {n} running");
        }
        names.extend(ground.as_ref().map(|b| Name {
            shape: b.clone(),
            on: Some(b),
            first: (g.asks.is_none(), !g.stuck, n == 0),
            name: (g.name.clone(), say, INK),
            does: Hit::Game(g.name.clone()),
        }));
        if let Some(ask) = &g.asks {
            let [x, y, z] = i.boat();
            names.extend(hull(&i.corners((x, y), (5.2, 1.9), z, 0.2)).map(|b| Name {
                shape: b,
                on: None,
                first: (false, false, false),
                name: (asks(ask).to_string(), String::new(), NEED),
                does: Hit::Publish(ask.job),
            }));
        }
    }
    let own = |at: Option<Body>, name: &str, say: &str, does: Hit| {
        let name = (name.to_string(), say.to_string(), INK);
        at.map(|shape| Name { shape, on: None, first: (false, true, true), name, does })
    };
    names.extend(own(pc_body, "This PC", &t.pc.say, Hit::Pc));
    if t.waiting > 0 {
        names.extend(own(hull(&raft_box), &waits, "", Hit::Waiting));
    }
    // Who needs him first gets the place; of the others the nearer one.
    let foot = |n: &Name| n.shape.0.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    names.sort_by(|a, b| a.first.cmp(&b.first).then(foot(b).total_cmp(&foot(a))));
    let up = |does: &Hit, r: &Rect| {
        t.mouse.is_some_and(|m| r.has(m)) && !keep.camera.drags() && *does != Hit::Whole
    };
    // The lines of the cards run below the names.
    let below = ops.len();
    let was = std::mem::take(&mut keep.names);
    for n in names {
        // Of what is mostly outside the picture no name hangs at the edge.
        let (all, seen) = (bounds(&n.shape), n.shape.within(&room));
        if seen.area() < (0.1 * n.shape.area()).min(0.1 * room.w * room.h).max(1.0) {
            continue;
        }
        let (title, say, color) = &n.name;
        let two = !small && !say.is_empty();
        let wide = m
            .wide(title, print.bold)
            .max(if two { m.wide(say, print.cap) } else { 0.0 })
            .ceil()
            .min(260.0)
            + 16.0;
        let high = print.line * if two { 2.0 } else { 1.0 } + 8.0;
        let x = (seen.foot() - wide / 2.0)
            .clamp(room.x + 8.0, (room.x + room.w - wide - 8.0).max(room.x + 8.0));
        let low = (all.y + all.h + 4.0).min(room.y + room.h - high - 8.0);
        // Below it, else on the front of its own ground, else beside that; it stays where it is until that is much better.
        let id = hash(format!("{:?}", n.does));
        let old = was.get(&id).copied();
        let place = |at: usize| {
            let (a, b) = ([0.0, -0.5, 0.5, -1.0, 1.0][at % 5], [0.0, -0.7, -1.4, 1.1][at / 5]);
            (a * wide, b * high)
        };
        let cost = |at: usize| {
            let (a, b) = place(at);
            let r = rect(x + a, low + b, wide, high);
            let out = r.x < room.x + 4.0
                || r.x + r.w > room.x + room.w - 4.0
                || r.y < room.y
                || r.y + r.h > room.y + room.h;
            if out || taken.iter().any(|t| over(&r, t, 3.0)) {
                return None;
            }
            let far = 0.04 * a.abs() + 0.08 * b.abs();
            Some(covers(&r, n.on) + far - if old == Some(at) { 5.0 } else { 0.0 })
        };
        let best = (0..20).filter_map(|at| Some((cost(at)?, at)));
        let Some((_, at)) = best.min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
        keep.names.insert(id, at);
        let (a, b) = place(at);
        taken.push(rect(x + a, low + b, wide, high));
        let r = rect(x + go(("name", id, 0), a, a), low + go(("name", id, 1), b, b), wide, high);
        ops.push(Op::Fill { r, round: 6.0, color: PLATE });
        ops.push(line(
            rect(r.x + 8.0, r.y + 4.0, wide - 16.0, print.line),
            title,
            print.bold,
            *color,
        ));
        if up(&n.does, &r) {
            let y = r.y + 4.0 + print.line - 1.5;
            let points =
                vec![(r.x + 8.0, y), (r.x + 8.0 + m.wide(title, print.bold).min(wide - 16.0), y)];
            ops.push(Op::Line { points, wide: 1.0, dash: 0.0, color: *color });
        }
        if two {
            ops.push(line(
                rect(r.x + 8.0, r.y + 4.0 + print.line, wide - 16.0, print.line),
                say,
                print.cap,
                SOFT,
            ));
        }
        put(
            &mut spots,
            vec![square(&r)],
            n.does,
            [title.as_str(), say].join(", ").trim_end_matches(", ").into(),
        );
    }

    // ---- Cards
    let anchor = |c: &Card| {
        if c.fails {
            let i = isles.iter().find(|i| i.game.name == c.game && i.game.stuck)?;
            let [x, y, z] = i.cloud();
            return Some([i.o.0 + x, i.o.1 + y, z + 1.4]);
        }
        heads.get(&c.job).copied()
    };
    let size = Size::of(&room, print, m);
    let fails = t.cards.iter().filter(|c| c.fails).count().min(3);
    let most = if small || keep.camera.away() { 0 } else { CARDS + fails };
    let mut shown = 0;
    let stood: Vec<bool> =
        keep.hung.iter_mut().map(|h| std::mem::replace(&mut h.here, false)).collect();
    let calm = keep.camera.calm;
    let words = taken.len();
    for c in &t.cards {
        let seen = anchor(c).and_then(|p| eye.see(p)).map(|s| s.0).filter(|p| room.has(*p));
        let (Some((x, y)), true) = (seen, shown < most) else { continue };
        let (w, h) = (size.wide, size.high(c));
        let old = keep.hung.iter().position(|h| h.card.job == c.job && h.card.game == c.game);
        // How good a place is: near, over water, off other foxes. `None`: something is there.
        let cost = |off: (f32, f32)| {
            let r = rect(x + off.0, y + off.1, w, h);
            let out = r.x < room.x + 8.0
                || r.x + w > room.x + room.w - 8.0
                || r.y < room.y + 8.0
                || r.y + h > room.y + room.h - 8.0;
            if out || taken.iter().any(|t| over(&r, t, 8.0)) || r.has((x, y)) {
                return None;
            }
            // The town is there to be seen: a card lies on the water, or it is not there.
            let land = covers(&r, None);
            if land > 6.0 && !c.fails {
                return None;
            }
            let near = (x.clamp(r.x, r.x + w) - x).hypot(y.clamp(r.y, r.y + h) - y);
            let foxes = heads.values().filter_map(|p| eye.see(*p)).filter(|s| r.has(s.0)).count();
            Some(near * 0.5 + 9.0 * land + 60.0 * foxes as f32)
        };
        let was = old.map(|n| keep.hung[n].off);
        let stays = was.and_then(|off| Some((cost(off)?, off)));
        let ring = [30.0, 60.0, 100.0, 150.0].into_iter().flat_map(|far| {
            (0..16).map(move |i| {
                let (s, c) = (i as f32 * std::f32::consts::TAU / 16.0).sin_cos();
                // Its nearest edge is so far away.
                ((far + w / 2.0) * c - w / 2.0, (far + h / 2.0) * s - h / 2.0)
            })
        });
        let best = || ring.filter_map(|o| Some((cost(o)?, o))).min_by(|a, b| a.0.total_cmp(&b.0));
        // While the camera moves it stays at its fox's side, none comes, and one that gets under another goes; at rest it goes only to a much better place.
        let place = match stays {
            _ if !calm => old.filter(|&n| stood[n]).and(was).map(|off| (0.0, off)).filter(|s| {
                let r = rect(x + s.1.0, y + s.1.1, w, h);
                taken[words..].iter().all(|t| !over(&r, t, 0.0))
            }),
            Some(s) => best().filter(|b| b.0 + 30.0 < s.0).or(Some(s)),
            None => best(),
        };
        let Some((_, off)) = place else { continue };
        shown += 1;
        taken.push(rect(x + off.0, y + off.1, w, h));
        let new = Hung { card: c.clone(), off, here: true, at: (x, y) };
        match old {
            Some(n) => keep.hung[n] = new,
            None => keep.hung.push(new),
        }
    }
    let mut lines = vec![];
    keep.hung.retain(|h| {
        let (c, id) = (&h.card, hash((&h.card.game, h.card.job)));
        let here = go(("card", id, 0), 0.0, if h.here { 1.0 } else { 0.0 });
        if here <= 0.0 && !h.here {
            return false;
        }
        let off = (go(("card", id, 1), h.off.0, h.off.0), go(("card", id, 2), h.off.1, h.off.1));
        let r = rect(h.at.0 + off.0, h.at.1 + off.1, size.wide, size.high(c));
        let on = h.here && t.mouse.is_some_and(|m| r.has(m)) && !keep.camera.drags();
        faded(here, &mut lines, |ops| {
            let to = h.at;
            let from =
                (to.0.clamp(r.x + 8.0, r.x + r.w - 8.0), to.1.clamp(r.y + 8.0, r.y + r.h - 8.0));
            ops.push(Op::Line { points: vec![from, to], wide: 1.5, dash: 0.0, color: INK });
            ops.push(Op::Circle { at: to, radius: 3.0, color: INK });
        });
        faded(here, &mut ops, |ops| card(c, &r, &size, on, ops));
        if h.here {
            let name = [c.title.as_str(), &c.says].join(", ").trim_end_matches(", ").into();
            put(&mut spots, vec![square(&r)], Hit::Card(c.job), name);
        }
        true
    });
    ops.splice(below..below, lines);
    // Whom he points at says what it does, unless a card does.
    let on = t.mouse.filter(|_| !keep.camera.drags());
    if let Some(Spot { does: Hit::Job(id), r, .. }) =
        on.and_then(|m| spots.iter().rev().find(|s| s.has(m)))
        && !keep.hung.iter().any(|h| h.here && h.card.job == *id)
        && let Some(job) = t.games.iter().flat_map(|g| &g.running).find(|j| j.id == *id)
    {
        let wide = m.wide(&job.title, print.cap).ceil().min(260.0) + 16.0;
        let x = (r.x + r.w / 2.0 - wide / 2.0)
            .clamp(room.x + 8.0, (room.x + room.w - wide - 8.0).max(room.x + 8.0));
        let r = rect(x, (r.y - print.line - 14.0).max(room.y + 4.0), wide, print.line + 8.0);
        ops.push(Op::Fill { r, round: 6.0, color: PLATE });
        ops.push(line(
            rect(r.x + 8.0, r.y + 4.0, wide - 16.0, print.line),
            &job.title,
            print.cap,
            INK,
        ));
    }
    (ops, spots, busy || moving)
}
struct Name<'a> {
    /// What it belongs to: it stands below that, or on it if that is ground.
    shape: Body,
    on: Option<&'a Body>,
    /// `false` comes first: asks, keeps failing, works.
    first: (bool, bool, bool),
    /// Two lines, and the colour of the first one.
    name: (String, String, u32),
    does: Hit,
}
fn square(r: &Rect) -> Body {
    Body(vec![(r.x, r.y), (r.x + r.w, r.y), (r.x + r.w, r.y + r.h), (r.x, r.y + r.h)])
}
fn asks(ask: &Ask) -> &'static str {
    match ask.what.as_str() {
        "publish" => "Publish?",
        "draft" => "Save it?",
        _ => "Run it?",
    }
}

/// A flat one with an edge on high houses, one with a ridge on the low ones.
fn roof(i: &Isle, n: usize, [x, y, h]: P3, w: &mut Make) {
    let color = i.look.roof[n * 7 % i.look.roof.len()];
    let r = [x - 0.12, y - 0.12, h];
    w.block(r, [WIDE + 0.24, WIDE + 0.24, ROOF], 0.0, color);
    let p = dice((i.id, n));
    if p < 0.55 {
        // A chimney or a box with air for the house, in a corner: the fox stands in the middle.
        let (a, b) = [(0.0, 0.0), (1.1, 0.05), (0.05, 1.1)][(p * 97.0) as usize % 3];
        let size = if i.high(n) > 2.7 { [0.52, 0.42, 0.34] } else { [0.3, 0.3, 0.55] };
        w.block(
            [x + a, y + b, h + ROOF],
            size,
            0.0,
            if size[2] < 0.5 { 0xffc3c9cc } else { 0xff9c6b58 },
        );
    }
}
/// Along the edge of the grass, off the pier.
fn trees(i: &Isle, w: &mut Make) {
    let around = 2.0 * (i.w + i.d);
    let many = (around / 3.6) as usize;
    for n in 0..many {
        let p = |what: u8| dice((i.id, n, what));
        if p(0) < 0.3 {
            continue;
        }
        let far = (n as f32 + 0.2 + 0.6 * p(1)) * around / many as f32;
        let edge = 0.62 + 0.25 * p(2);
        let (x, y) = if far < i.w {
            (far, edge)
        } else if far < i.w + i.d {
            (i.w - edge, far - i.w)
        } else if far < 2.0 * i.w + i.d {
            (far - i.w - i.d, i.d - edge)
        } else {
            (edge, far - 2.0 * i.w - i.d)
        };
        let (x, y) = (x.clamp(0.7, i.w - 0.7), y.clamp(0.7, i.d - 0.7));
        if y > i.d - 1.5 && (x - i.boat()[0] - 4.4).abs() < 1.1 {
            continue;
        }
        let (k, color) = (0.75 + 0.45 * p(3), LEAVES[(p(4) * 3.0) as usize % 3]);
        w.block([x - 0.07, y - 0.07, 0.0], [0.14, 0.14, 0.5 * k], 0.0, TRUNK);
        if p(5) < 0.4 {
            for (z, wide) in [(0.3, 0.95), (0.75, 0.7)] {
                let s = w.block(
                    [x - wide * k / 2.0, y - wide * k / 2.0, z * k],
                    [wide * k, wide * k, 0.85 * k],
                    wide,
                    color,
                );
                s.top = [0.04, 0.04];
            }
        } else {
            w.ball([x, y, 0.32 * k], [0.95 * k, 0.95 * k, 1.0 * k], color).turn = p(6) * 3.0;
        }
    }
}

/// At most so many cards, and one more for each of what keeps failing.
const CARDS: usize = 5;
/// How large a card is: a seventh of the room.
struct Size<'a> {
    wide: f32,
    shot: f32,
    t: Print,
    m: &'a dyn Measure,
}
impl<'a> Size<'a> {
    fn of(room: &Rect, t: Print, m: &'a dyn Measure) -> Self {
        let wide = (room.w / 7.0).clamp(150.0, 300.0).round();
        Size { wide, shot: ((wide - 8.0) * 9.0 / 16.0).round(), t, m }
    }
    /// One line or two.
    fn title(&self, c: &Card) -> f32 {
        self.m.high(&c.title, self.t.bold, self.wide - 24.0).min(2.0 * self.t.line)
    }
    fn high(&self, c: &Card) -> f32 {
        let shot = if c.picture.is_some() { self.shot + 10.0 } else { 10.0 };
        let says = if c.says.is_empty() { 0.0 } else { self.t.line };
        shot + self.title(c) + says + 10.0
    }
}
/// A small picture of a job in a dark frame, its name below, and what keeps failing.
fn card(c: &Card, r: &Rect, size: &Size, over: bool, ops: &mut Vec<Op>) {
    ops.push(Op::Fill { r: *r, round: 8.0, color: if over { CARD } else { BG } });
    let mut y = r.y + 10.0;
    if let Some((path, at)) = &c.picture {
        let r = rect(r.x + 4.0, r.y + 4.0, r.w - 8.0, size.shot);
        ops.push(Op::Picture {
            r,
            round: 5.0,
            path: path.clone(),
            at: *at,
            none: WELL,
            whole: false,
            film: 0,
        });
        y = r.y + r.h + 6.0;
    }
    let title = rect(r.x + 12.0, y, r.w - 24.0, size.title(c));
    let mut says = line(title, &c.title, size.t.bold, INK);
    if let Op::Text { wrap, .. } = &mut says {
        *wrap = true;
    }
    ops.push(says);
    let high = size.t.line;
    y += title.h;
    if c.fails {
        ops.push(Op::Circle { at: (r.x + 16.0, y + high / 2.0), radius: 4.0, color: NEED });
    }
    let x = if c.fails { 28.0 } else { 12.0 };
    ops.push(line(rect(r.x + x, y, r.w - 12.0 - x, high), &c.says, size.t.cap, SOFT));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// About as wide as Segoe UI, rather wider.
    struct Wide;
    impl Measure for Wide {
        fn wide(&self, text: &str, font: Type) -> f32 {
            text.chars().count() as f32 * if font == Type::Cap { 6.2 } else { 6.6 }
        }
        fn high(&self, text: &str, font: Type, w: f32) -> f32 {
            (self.wide(text, font) / w).ceil().max(1.0) * 16.0
        }
    }
    const SIZES: [(f32, f32); 4] =
        [(1180.0, 716.0), (860.0, 596.0), (2560.0, 1296.0), (440.0, 540.0)];
    type Seen = (Vec<Op>, Vec<Spot<Hit>>, bool);
    /// The next scene, everything at its place.
    fn scene(t: &Town, keep: &mut Keep) -> Seen {
        town(t, keep, &Wide, &mut |_, _, to| to)
    }
    /// A town by dice, always the same for the same number.
    fn some(seed: u64) -> Town {
        let any = |what: u32, most: usize| (hash((seed, what)) % most as u64) as usize;
        let (w, h) = SIZES[any(0, 4)];
        let mut t =
            Town { room: rect(0.0, 48.0, w, h), waiting: any(1, 5), now: 1000, ..Town::default() };
        for g in 0..any(2, 9) as u32 {
            let any = |what: u32, most: usize| any(100 * (g + 1) + what, most);
            let all = [0, 3, 17, 40, 95][any(0, 5)];
            let name = format!("Game {seed} {g}");
            let running = (0..any(1, 5) as u64)
                .map(|n| Job {
                    id: 1000 * (g as u64 + 1) + n,
                    title: format!("job {n}"),
                    at: any(2, 4),
                    of: 5,
                    ..Job::default()
                })
                .collect::<Vec<_>>();
            let stuck = any(3, 4) == 0;
            t.cards.extend(running.iter().map(|j| Card {
                job: j.id,
                game: name.clone(),
                title: j.title.clone(),
                picture: Some(("a.png".into(), 1)),
                fails: stuck && j.id % 1000 == 0,
                ..Card::default()
            }));
            let asks = (any(4, 4) == 0)
                .then(|| Ask { job: 1000 * (g as u64 + 1), what: "publish".into() });
            t.games.push(Game {
                name,
                all,
                done: all.min(any(5, 50)),
                running,
                stuck,
                asks,
                ..Game::default()
            });
        }
        t
    }

    #[test]
    fn islands_keep_apart_and_stay_where_they_are() {
        for seed in 0..60 {
            let (mut t, mut keep) = (some(seed), Keep::default());
            scene(&t, &mut keep);
            let all: Vec<Land> =
                keep.lands.values().copied().chain([[0.0, 1.6, PC.0, PC.1 + 3.2]]).collect();
            for (n, a) in all.iter().enumerate() {
                for b in &all[..n] {
                    let apart = (0..2)
                        .any(|i| (a[i] - b[i]).abs() >= (a[i + 2] + b[i + 2]) / 2.0 + APART - 0.01);
                    assert!(apart, "{seed}: {a:?} {b:?}");
                }
            }
            // Jobs come and go, a game goes, another one comes.
            let was = keep.lands.clone();
            for g in &mut t.games {
                (g.running, g.done) = (vec![], g.all);
            }
            // As many to-dos as the largest had: a plot stands for as many as before.
            let most = t.games.iter().map(|g| g.all).max().unwrap_or(0);
            t.games.pop();
            t.games.push(Game { name: "new".into(), all: most, ..Game::default() });
            scene(&t, &mut keep);
            for g in &t.games {
                let id = hash(&g.name);
                assert!(
                    g.name == "new" || keep.lands[&id][..2] == was[&id][..2],
                    "{seed}: {} moved",
                    g.name
                );
            }
        }
    }
    #[test]
    fn words_and_cards_lie_free_and_what_is_seen_can_be_clicked() {
        let mut cards = 0;
        for seed in 0..60 {
            let (t, mut keep) = (some(seed), Keep::default());
            let (_, spots, _) = scene(&t, &mut keep);
            let flat = |s: &&Spot<Hit>| {
                matches!(s.does, Hit::Game(_) | Hit::Card(_))
                    || s.name.starts_with("This PC") && s.shape[0].0.len() == 4
            };
            let words: Vec<_> = spots.iter().filter(flat).collect();
            cards += words.iter().filter(|s| matches!(s.does, Hit::Card(_))).count();
            for (n, a) in words.iter().enumerate() {
                assert!(
                    a.r.x >= 0.0
                        && a.r.x + a.r.w <= t.room.w
                        && a.r.y + a.r.h <= t.room.y + t.room.h
                );
                for b in &words[..n] {
                    assert!(!over(&a.r, &b.r, 0.0), "{seed}: {} over {}", a.name, b.name);
                }
                // The middle of each is its own.
                let at = (a.r.x + a.r.w / 2.0, a.r.y + a.r.h / 2.0);
                assert_eq!(spots.iter().rev().find(|s| s.has(at)).map(|s| &s.does), Some(&a.does));
            }
            for g in &t.games {
                let has = |h: Hit| spots.iter().any(|s| s.does == h);
                assert!(has(Hit::Fly(g.name.clone())), "{seed}: no way to {}", g.name);
                assert!(g.running.iter().take(1).all(|j| has(Hit::Job(j.id))));
            }
        }
        assert!(cards > 100, "{cards}");
    }
    #[test]
    fn a_body_is_cut_at_the_edge_and_knows_its_foot() {
        // A square on its tip, 20 wide.
        let b = Body::around(vec![(0.0, 10.0), (10.0, 0.0), (20.0, 10.0), (10.0, 20.0)]);
        assert!((b.area() - 200.0).abs() < 0.01 && (b.foot() - 10.0).abs() < 0.01);
        let half = b.within(&rect(10.0, -50.0, 100.0, 100.0));
        assert!((half.area() - 100.0).abs() < 0.01 && half.foot() > 10.0, "{half:?}");
        let none = b.within(&rect(50.0, 50.0, 9.0, 9.0));
        assert!(none.0.is_empty() && none.area() == 0.0 && none.foot().is_finite());
    }
    #[test]
    fn it_flies_to_an_island_and_back() {
        let mut t = some(7);
        t.games.truncate(4);
        let mut keep = Keep::default();
        scene(&t, &mut keep);
        let far = keep.camera.eye().far;
        keep.fly(&t.games[0].name);
        let rests = |t: &mut Town, keep: &mut Keep| {
            for _ in 0..300 {
                t.now += 16;
                scene(t, keep);
            }
            keep.camera.eye()
        };
        let eye = rests(&mut t, &mut keep);
        let [x, y, ..] = keep.lands[&hash(&t.games[0].name)];
        let ((a, b), _) = eye.see([x, y, 0.0]).unwrap();
        let r = t.room;
        assert!(
            eye.far < far && (a - r.w / 2.0).abs() < 60.0 && (b - r.y - r.h / 2.0).abs() < 90.0,
            "{a} {b}"
        );
        keep.camera.whole();
        assert!((rests(&mut t, &mut keep).far - far).abs() < 0.1);
    }
    #[test]
    fn at_rest_nothing_is_drawn_again() {
        let mut t = Town { room: rect(0.0, 48.0, 1180.0, 716.0), now: 1000, ..Town::default() };
        t.games.push(Game { name: "Slime Shop".into(), all: 9, done: 9, ..Game::default() });
        let mut keep = Keep::default();
        let first = scene(&t, &mut keep);
        t.now += 5000;
        let next = scene(&t, &mut keep);
        assert!(!first.2 && !next.2 && first.0 == next.0, "nothing runs, nobody moves it");
        // Nor when a question, a cloud or a raft is there.
        t.games[0].asks = Some(Ask::default());
        (t.games[0].stuck, t.waiting) = (true, 3);
        assert!(!scene(&t, &mut keep).2);
        t.games[0].running.push(Job { id: 1, ..Job::default() });
        assert!(scene(&t, &mut keep).2);
        t.still = true;
        assert!(!scene(&t, &mut keep).2);
    }
    #[test]
    fn nothing_here_can_fall_over() {
        let odd = [0.0, -1.0, 1.0, 59.0, 61.0, f32::NAN, f32::INFINITY, 1e9];
        for (w, h) in odd.iter().flat_map(|w| odd.iter().map(move |h| (*w, *h))) {
            let mut t = some(3);
            (t.room, t.mouse) = (rect(0.0, 48.0, w, h), Some((w / 2.0, h / 2.0)));
            (t.pc.cpu, t.pc.other) = (f32::NAN, f32::NEG_INFINITY);
            t.games.push(Game { name: String::new(), done: 9, all: 2, ..Game::default() });
            t.games.push(Game { name: String::new(), all: 1_000_000, ..Game::default() });
            scene(&t, &mut Keep::default());
        }
    }
    #[test]
    fn a_full_town_is_cheap() {
        let mut t = some(1);
        t.room = rect(0.0, 48.0, 2560.0, 1296.0);
        t.games = (0..12)
            .map(|g| {
                let running =
                    (0..2).map(|n| Job { id: g * 10 + n, of: 5, ..Job::default() }).collect();
                Game { name: format!("{g}"), all: 400, done: 300, running, ..Game::default() }
            })
            .collect();
        let mut keep = Keep::default();
        scene(&t, &mut keep);
        // Forty new games at once find their places.
        let many = (0..40).map(|g| Game { name: format!("{g}"), all: g, ..Game::default() });
        let many = Town { games: many.collect(), room: t.room, ..Town::default() };
        let from = std::time::Instant::now();
        scene(&many, &mut Keep::default());
        eprintln!("forty new games: {:?}", from.elapsed());
        assert!(from.elapsed().as_millis() < 1500, "{:?}", from.elapsed());
        let from = std::time::Instant::now();
        for _ in 0..20 {
            t.now += 16;
            scene(&t, &mut keep);
        }
        let each = from.elapsed() / 20;
        eprintln!("a full town: {each:?}");
        // Without the compiler's help it takes about ten times as long.
        assert!(each.as_millis() < 40, "{each:?}");
    }
}
