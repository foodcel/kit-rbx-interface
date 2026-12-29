//! What the parts of the window agree on: what can be drawn, and what can be clicked, focused and read aloud.
//! view.rs and town.rs make a `Scene` of it, win.rs draws it. All in points (96 to an inch), plain Rust.
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
impl Rect {
    pub fn has(&self, (x, y): (f32, f32)) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// What something covers on the screen: the corners all around it, each to the same side of the one before.
#[derive(Clone, Debug, PartialEq)]
pub struct Body(pub Vec<(f32, f32)>);
impl Body {
    /// The smallest one around all of these.
    pub fn around(mut all: Vec<(f32, f32)>) -> Body {
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut hull: Vec<(f32, f32)> = vec![];
        for round in 0..2 {
            let first = hull.len();
            for &p in &all {
                while hull.len() >= first + 2
                    && left(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0
                {
                    hull.pop();
                }
                hull.push(p);
            }
            hull.pop();
            if round == 0 {
                all.reverse();
            }
        }
        Body(hull)
    }
    /// The part of it that lies in there.
    pub fn within(&self, r: &Rect) -> Body {
        // How far a point is inside each of the four edges.
        let edges: [fn(&Rect, (f32, f32)) -> f32; 4] =
            [|r, p| p.0 - r.x, |r, p| r.x + r.w - p.0, |r, p| p.1 - r.y, |r, p| r.y + r.h - p.1];
        let mut all = self.0.clone();
        for far in edges {
            let was = std::mem::take(&mut all);
            for (i, &a) in was.iter().enumerate() {
                let b = was[(i + 1) % was.len()];
                let (p, q) = (far(r, a), far(r, b));
                if p >= 0.0 {
                    all.push(a);
                }
                if (p >= 0.0) != (q >= 0.0) {
                    let k = p / (p - q);
                    all.push((a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k));
                }
            }
        }
        Body(all)
    }
    pub fn area(&self) -> f32 {
        let n = self.0.len();
        (1..n.max(2) - 1).map(|i| left(self.0[0], self.0[i], self.0[i + 1])).sum::<f32>() / 2.0
    }
    /// The middle of its lower end.
    pub fn foot(&self) -> f32 {
        let ys = || self.0.iter().map(|p| p.1);
        let (top, low) = (ys().fold(f32::MAX, f32::min), ys().fold(f32::MIN, f32::max));
        let (mut sum, mut all) = (0.0, 0.0);
        for (i, a) in self.0.iter().enumerate() {
            let b = self.0[(i + 1) % self.0.len()];
            for k in (0..8).map(|k| (k as f32 + 0.5) / 8.0) {
                let (x, y) = (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
                let w = (b.0 - a.0).hypot(b.1 - a.1) * ((y - top) / (low - top).max(1.0)).powi(8);
                (sum, all) = (sum + x * w, all + w);
            }
        }
        sum / all.max(1e-6)
    }
    pub fn has(&self, at: (f32, f32)) -> bool {
        let n = self.0.len();
        n > 2 && (0..n).all(|i| left(self.0[i], self.0[(i + 1) % n], at) >= 0.0)
    }
}
/// Above 0: `c` lies on that side of the way from `a` to `b`.
fn left(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// One thing of the 3D world, as the graphics card takes it (world.hlsl). x and y lie on the ground, z goes up.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Solid {
    /// The middle of its foot.
    pub at: [f32; 3],
    /// How far it is turned on the ground.
    pub turn: f32,
    pub size: [f32; 3],
    /// Radius of its corners; below 0: all round.
    pub round: f32,
    pub color: [f32; 3],
    /// One of the kinds in world.hlsl, 0 for a plain one.
    pub what: f32,
    /// How wide its top is, as a share of its foot.
    pub top: [f32; 2],
    /// How much light comes out of its windows; how wide the shallow water of a `SHALLOW` is.
    pub lit: f32,
    /// How far it leans over.
    pub lean: f32,
}
/// The Town as the camera sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    pub r: Rect,
    /// From the world to the picture, the way world.hlsl takes it.
    pub eye: [[f32; 4]; 4],
    pub from: [f32; 3],
    /// The way to the sun; around where its shadows are drawn, and how far.
    pub light: [f32; 3],
    pub sun: ([f32; 3], f32),
    /// The colour of the distance, and how far away it is.
    pub fog: ([f32; 3], f32),
    /// In seconds, for the water.
    pub time: f32,
    pub blocks: Vec<Solid>,
    pub balls: Vec<Solid>,
    /// One over the other.
    pub flats: Vec<Solid>,
}

/// Size over line height, as in swarm/design.md.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Type {
    /// 12 / 16
    Cap,
    CapBold,
    /// 14 / 20
    Body,
    Bold,
    /// 24 / 32
    Big,
    /// 12 / 16, Cascadia Mono, else Consolas: errors and printed text.
    Mono,
}

/// Colours are 0xAARRGGBB.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Fill {
        r: Rect,
        round: f32,
        color: u32,
    },
    /// 2 wide, for the focus.
    Ring {
        r: Rect,
        round: f32,
        color: u32,
    },
    /// One line cut with "…", or with `wrap` as many as `r` has room for. `copy`: the mouse can select it.
    Text {
        r: Rect,
        text: String,
        font: Type,
        right: bool,
        wrap: bool,
        color: u32,
        copy: bool,
    },
    /// A line through these points. `dash`: so long and as long a gap, 0 for none.
    Line {
        points: Vec<(f32, f32)>,
        wide: f32,
        dash: f32,
        color: u32,
    },
    /// A filled shape.
    Shape {
        points: Vec<(f32, f32)>,
        color: u32,
    },
    Circle {
        at: (f32, f32),
        radius: f32,
        color: u32,
    },
    /// Fills its place, cut at the edges; `none` while it comes and when it cannot be read. `at`: when it was made, so that a new one with the same name is read again.
    Picture {
        r: Rect,
        round: f32,
        path: PathBuf,
        at: i64,
        none: u32,
        /// Nothing of it is cut: it lies in the middle of its place, as large as it can be.
        whole: bool,
        /// The program whose window it is of: while that is filmed, the film is seen here.
        film: u32,
    },
    /// The Town, drawn in 3D.
    World(Box<World>),
    Clip(Rect),
    Unclip,
    /// All up to `Unfade` this strong (0 to 1) and moved by so much.
    Fade {
        alpha: f32,
        dx: f32,
        dy: f32,
    },
    Unfade,
}

/// How long a text is, asked of whoever draws it.
pub trait Measure {
    fn wide(&self, text: &str, font: Type) -> f32;
    /// How high it gets in lines `w` wide.
    fn high(&self, text: &str, font: Type, w: f32) -> f32;
}

/// What a screen reader calls it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Role {
    #[default]
    Button,
    Tab,
    Row,
    /// Only read, never pressed: a heading, a line of facts.
    Text,
}

/// One place of the window: Tab goes through them in this order, except `Role::Text`.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot<H> {
    pub r: Rect,
    /// What a click has to hit when it is not all of `r`.
    pub shape: Vec<Body>,
    pub does: H,
    pub role: Role,
    /// What a screen reader says.
    pub name: String,
    pub on: bool,
    pub off: bool,
}
impl<H> Spot<H> {
    pub fn has(&self, at: (f32, f32)) -> bool {
        self.r.has(at) && (self.shape.is_empty() || self.shape.iter().any(|b| b.has(at)))
    }
}
