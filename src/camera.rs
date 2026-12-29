//! Where the Town is seen from, and how he moves it: drag to move, drag with the right button to turn, the wheel to
//! come nearer, keys for all of it.
use crate::op::{Rect, rect};

pub type P3 = [f32; 3];

fn dot(a: P3, b: P3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The first look: from a corner, as a map is drawn.
const YAW: f32 = std::f32::consts::FRAC_PI_4;
const PITCH: f32 = 0.6;
/// Not under the sea, not over the top.
const TILT: (f32, f32) = (0.16, 1.5);
/// Half of what it sees from top to bottom is so many times as high as it is far: a long lens, little is bent.
const LENS: f32 = 0.25;
const NEAREST: f32 = 16.0;
/// It stays above most roofs.
const LOWEST: f32 = 4.0;

/// x and y of what it looks at, how far round, how high up, how far away.
type Look = [f32; 5];

/// One look, ready to count with.
#[derive(Clone, Copy)]
pub struct Eye {
    pub room: Rect,
    pub from: P3,
    right: P3,
    up: P3,
    ahead: P3,
    /// Points from the middle for 1 to the side, 1 ahead.
    k: f32,
    pub far: f32,
}
impl Eye {
    fn new(room: Rect, [x, y, yaw, pitch, far]: Look) -> Eye {
        let ((sy, cy), (sp, cp)) = (yaw.sin_cos(), pitch.sin_cos());
        Eye {
            room,
            from: [x + far * cp * cy, y + far * cp * sy, far * sp],
            right: [sy, -cy, 0.0],
            up: [-sp * cy, -sp * sy, cp],
            ahead: [-cp * cy, -cp * sy, -sp],
            k: room.h / 2.0 / LENS,
            far,
        }
    }
    /// Where a point is on the screen, and how many points a unit has there. `None`: not before the camera.
    pub fn see(&self, p: P3) -> Option<((f32, f32), f32)> {
        let p = [p[0] - self.from[0], p[1] - self.from[1], p[2] - self.from[2]];
        let deep = dot(p, self.ahead);
        let (r, k) = (self.room, self.k / deep);
        let (x, y) =
            (r.x + r.w / 2.0 + dot(p, self.right) * k, r.y + r.h / 2.0 - dot(p, self.up) * k);
        (deep > self.far * 0.05).then_some(((x, y), k))
    }
    /// The place on the ground that is seen there. Towards the sky: far away.
    pub fn ground(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let (a, b) = (
            (x - self.room.x - self.room.w / 2.0) / self.k,
            (self.room.y + self.room.h / 2.0 - y) / self.k,
        );
        let way = |i: usize| self.ahead[i] + self.right[i] * a + self.up[i] * b;
        let t = self.from[2] / (-way(2)).max(0.04);
        (self.from[0] + way(0) * t, self.from[1] + way(1) * t)
    }
    /// For world.hlsl.
    pub fn matrix(&self) -> [[f32; 4]; 4] {
        let (near, end) = (self.far * 0.05, self.far * 30.0);
        let a = end / (end - near);
        let (sx, sy) = (2.0 * self.k / self.room.w, 2.0 * self.k / self.room.h);
        let row = |r: f32, u: f32, f: f32, last: f32| [r * sx, u * sy, f * a - last * near * a, f];
        let way = |i: usize| row(self.right[i], self.up[i], self.ahead[i], 0.0);
        let back = |v: P3| -dot(self.from, v);
        [way(0), way(1), way(2), row(back(self.right), back(self.up), back(self.ahead), 1.0)]
    }
}

/// What a held key does: along the screen, up the screen, round, nearer.
fn does(key: u16) -> Option<[f32; 4]> {
    Some(match key {
        0x44 | 0x27 => [1.0, 0.0, 0.0, 0.0],  // D, right
        0x41 | 0x25 => [-1.0, 0.0, 0.0, 0.0], // A, left
        0x57 | 0x26 => [0.0, 1.0, 0.0, 0.0],  // W, up
        0x53 | 0x28 => [0.0, -1.0, 0.0, 0.0], // S, down
        0x45 => [0.0, 0.0, 1.0, 0.0],         // E
        0x51 => [0.0, 0.0, -1.0, 0.0],        // Q
        0xBB | 0x6B => [0.0, 0.0, 0.0, 1.0],  // +
        0xBD | 0x6D => [0.0, 0.0, 0.0, -1.0], // -
        _ => return None,
    })
}

/// The mouse holds the map.
struct Grip {
    turns: bool,
    from: (f32, f32),
    last: (f32, f32),
    /// The place on the ground it holds.
    ground: (f32, f32),
    moved: bool,
    /// Where the map was a moment ago, for its swing.
    trail: Vec<(i64, f32, f32)>,
}

#[derive(Default)]
pub struct Camera {
    now: Look,
    to: Look,
    speed: Look,
    /// Seconds until it is about there.
    slow: f32,
    when: i64,
    pub room: Rect,
    /// The look at everything, and how far the world goes.
    all: Look,
    /// He has moved it: it no longer goes along with the islands.
    pub own: bool,
    /// He knows how: he has done it once.
    pub known: bool,
    /// It is on its way.
    pub moves: bool,
    /// It is there but for the last bit.
    pub calm: bool,
    grip: Option<Grip>,
    held: Vec<u16>,
    seen: bool,
}
impl Camera {
    pub fn eye(&self) -> Eye {
        Eye::new(self.room, self.now)
    }
    /// The look that has all these points in the room, `edge` away from its left and right, top, bottom.
    fn fit(
        room: Rect,
        all: &[P3],
        (side, top, low): (f32, f32, f32),
        least: f32,
        [_, _, yaw, pitch, _]: Look,
    ) -> Look {
        let n = all.len().max(1) as f32;
        let sum = |i: usize| all.iter().map(|p| p[i]).sum::<f32>() / n;
        let mut look = [sum(0), sum(1), yaw, pitch, 400.0];
        let free = rect(
            room.x + side,
            room.y + top,
            (room.w - 2.0 * side).max(40.0),
            (room.h - top - low).max(40.0),
        );
        for _ in 0..12 {
            let eye = Eye::new(room, look);
            let seen = all.iter().filter_map(|&p| eye.see(p)).map(|s| s.0);
            let (mut a, mut b) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
            for (x, y) in seen {
                (a, b) = ((a.0.min(x), a.1.min(y)), (b.0.max(x), b.1.max(y)));
            }
            if a.0 > b.0 {
                break;
            }
            // What is in the middle of them comes to the middle of the free place.
            let is = eye.ground(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0));
            let shall = eye.ground((free.x + free.w / 2.0, free.y + free.h / 2.0));
            (look[0], look[1]) = (look[0] + is.0 - shall.0, look[1] + is.1 - shall.1);
            let k = ((b.0 - a.0) / free.w).max((b.1 - a.1) / free.h);
            look[4] = (look[4] * k).clamp(least, 4000.0);
        }
        look
    }
    /// The next picture: everything there is, and the room it is seen in. True while it still moves. `still`: it is there at once.
    pub fn go(&mut self, room: Rect, all: &[P3], still: bool, now: i64) -> bool {
        // What was laid out for this room and these islands stays: else a hair of rounding would never rest.
        let look = Camera::fit(room, all, (28.0, 60.0, 64.0), 46.0, [0.0, 0.0, YAW, PITCH, 0.0]);
        self.all = look;
        if !self.own {
            self.to = look;
            // The nearest way round.
            let round =
                ((self.now[2] - YAW) / std::f32::consts::TAU).round() * std::f32::consts::TAU;
            self.to[2] += round;
        }
        let dt = ((now - self.when) as f32 / 1000.0).clamp(0.0, 0.05);
        (self.when, self.room) = (now, room);
        if !self.seen || still {
            (self.now, self.speed, self.seen) = (self.to, [0.0; 5], true);
        }
        let keys = self.held.iter().filter_map(|&k| does(k));
        let k = keys.fold([0.0; 4], |a: [f32; 4], b| std::array::from_fn(|i| a[i] + b[i]));
        if k != [0.0; 4] {
            let (s, c) = self.to[2].sin_cos();
            let far = self.to[4] * 0.55 * dt;
            self.to[0] += (s * k[0] - c * k[1]) * far;
            self.to[1] += (-c * k[0] - s * k[1]) * far;
            self.to[2] += k[2] * 1.5 * dt;
            self.to[4] *= (-1.3 * k[3] * dt).exp();
            self.touch(0.12);
        }
        // A spring that never swings over.
        let w = 2.0 / self.slow.max(0.05);
        let e = 1.0 / (1.0 + w * dt + 0.48 * (w * dt).powi(2) + 0.235 * (w * dt).powi(3));
        for i in 0..5 {
            let off = self.now[i] - self.to[i];
            let push = (self.speed[i] + w * off) * dt;
            self.speed[i] = (self.speed[i] - w * push) * e;
            self.now[i] = self.to[i] + (off + push) * e;
        }
        // In shares of what it sees: 3e-4 is less than a dot.
        let near = |by: f32| {
            let off = |i: usize| (self.now[i] - self.to[i]).abs();
            (0..5).all(|i| off(i) < if i == 2 || i == 3 { by } else { self.now[4] * by })
        };
        self.calm = near(0.02) && k == [0.0; 4] && !self.drags();
        if near(3e-4) && k == [0.0; 4] {
            (self.now, self.speed) = (self.to, [0.0; 5]);
        }
        self.moves = self.now != self.to || k != [0.0; 4];
        self.moves
    }
    /// He has the camera now; what he asks for stays within the world.
    fn touch(&mut self, slow: f32) {
        (self.own, self.known, self.slow) = (true, true, slow);
        let reach = self.all[4] * 0.6;
        for i in 0..2 {
            self.to[i] = self.to[i].clamp(self.all[i] - reach, self.all[i] + reach);
        }
        self.to[4] = self.to[4].clamp(NEAREST, (self.all[4] * 2.0).max(NEAREST));
        self.to[3] = self.to[3].clamp((LOWEST / self.to[4]).asin().max(TILT.0), TILT.1);
    }

    pub fn grab(&mut self, at: (f32, f32), turns: bool) {
        let ground = self.eye().ground(at);
        self.grip = Some(Grip { turns, from: at, last: at, ground, moved: false, trail: vec![] });
    }
    /// The mouse moved. True once that is no click any more.
    pub fn drag(&mut self, at: (f32, f32), now: i64) -> bool {
        let Some(mut g) = self.grip.take() else { return false };
        if !g.moved {
            if (at.0 - g.from.0).hypot(at.1 - g.from.1) < 4.0 {
                self.grip = Some(g);
                return false;
            }
            // From here it follows the mouse at once, from where it is seen just now.
            (g.moved, self.to, self.speed) = (true, self.now, [0.0; 5]);
            g.ground = self.eye().ground(g.from);
        }
        if g.turns {
            self.to[2] += (at.0 - g.last.0) * 0.0062;
            self.to[3] += (at.1 - g.last.1) * 0.005;
        } else {
            let is = self.eye().ground(at);
            // Towards the horizon a dot is a mile.
            let most = self.now[4] * 0.4;
            self.to[0] += (g.ground.0 - is.0).clamp(-most, most);
            self.to[1] += (g.ground.1 - is.1).clamp(-most, most);
        }
        self.touch(0.12);
        self.now = self.to;
        g.last = at;
        g.trail.retain(|t| now - t.0 < 80);
        g.trail.push((now, self.to[0], self.to[1]));
        self.grip = Some(g);
        true
    }
    /// Let go: it runs out softly. True when he has moved it.
    pub fn free(&mut self, now: i64) -> bool {
        let Some(g) = self.grip.take() else { return false };
        if let (false, Some(first)) = (g.turns, g.trail.first())
            && now - first.0 < 120
            && now > first.0
        {
            const SLOW: f32 = 0.25;
            // As fast as it was, to where a spring that begins so fast comes to rest.
            let k = SLOW / 2.0 / ((now - first.0).max(16) as f32 / 1000.0);
            (self.to[0], self.to[1]) =
                (self.to[0] + (self.to[0] - first.1) * k, self.to[1] + (self.to[1] - first.2) * k);
            self.touch(SLOW);
            for i in 0..2 {
                self.speed[i] = (self.to[i] - self.now[i]) * 2.0 / SLOW;
            }
        }
        g.moved
    }
    /// He looks from so far away that the islands are small.
    pub fn away(&self) -> bool {
        self.now[4] > 1.3 * self.all[4]
    }
    /// If the mouse moves the map just now.
    pub fn drags(&self) -> bool {
        self.grip.as_ref().is_some_and(|g| g.moved)
    }
    /// Nearer or further away; what is under the mouse stays there.
    pub fn zoom(&mut self, at: (f32, f32), by: f32) {
        let g = Eye::new(self.room, self.to).ground(at);
        let was = self.to[4];
        let most = (self.all[4] * 2.0).max(NEAREST);
        let far = (was * (by * 0.0016).exp()).clamp(NEAREST, most);
        let k = far / was;
        self.to[0] = g.0 + (self.to[0] - g.0) * k;
        self.to[1] = g.1 + (self.to[1] - g.1) * k;
        self.to[4] = far;
        self.touch(0.13);
    }
    /// A key goes down or up. False: not one of the camera's.
    pub fn key(&mut self, key: u16, down: bool) -> bool {
        self.held.retain(|k| *k != key);
        if down && does(key).is_some() {
            self.held.push(key);
        }
        does(key).is_some()
    }
    pub fn let_go(&mut self) {
        self.held.clear();
        self.grip = None;
    }
    /// Over to these.
    pub fn fly(&mut self, all: &[P3]) {
        self.to = Camera::fit(self.room, all, (40.0, 90.0, 90.0), 24.0, self.to);
        self.touch(0.42);
    }
    /// Back to the look at everything.
    pub fn whole(&mut self) {
        (self.own, self.slow) = (false, 0.42);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Rect = Rect { x: 0.0, y: 48.0, w: 1180.0, h: 716.0 };
    fn world() -> Vec<P3> {
        [(-30.0, -20.0), (34.0, -18.0), (-28.0, 22.0), (31.0, 25.0)]
            .map(|(x, y)| [x, y, 3.0])
            .to_vec()
    }
    fn ready() -> Camera {
        let mut c = Camera::default();
        c.go(ROOM, &world(), false, 1000);
        c
    }
    /// Lets it run until it rests.
    fn rest(c: &mut Camera, mut now: i64) -> i64 {
        for _ in 0..400 {
            now += 16;
            if !c.go(ROOM, &world(), false, now) {
                return now;
            }
        }
        panic!("it never rests");
    }
    fn close(a: (f32, f32), b: (f32, f32), by: f32) -> bool {
        (a.0 - b.0).abs() < by && (a.1 - b.1).abs() < by
    }

    #[test]
    fn at_first_everything_is_in_the_room() {
        for (w, h) in [(1180.0, 716.0), (480.0, 380.0), (2560.0, 1300.0), (760.0, 716.0)] {
            let room = rect(0.0, 48.0, w, h);
            let mut c = Camera::default();
            assert!(!c.go(room, &world(), false, 1000), "it stands there at once");
            for p in world() {
                let ((x, y), _) = c.eye().see(p).unwrap();
                assert!(
                    x > 20.0 && x < w - 20.0 && y > 100.0 && y < 48.0 + h - 50.0,
                    "{x} {y} in {w} x {h}"
                );
            }
        }
    }
    #[test]
    fn the_ground_and_the_screen_agree() {
        let c = ready();
        for at in [(100.0, 200.0), (590.0, 400.0), (1100.0, 700.0)] {
            let (x, y) = c.eye().ground(at);
            assert!(close(c.eye().see([x, y, 0.0]).unwrap().0, at, 0.05));
        }
        // The graphics card gets the same place.
        let (p, m) = ([12.0, -7.0, 2.0, 1.0], c.eye().matrix());
        let clip: [f32; 4] = std::array::from_fn(|j| (0..4).map(|i| p[i] * m[i][j]).sum());
        let x = ROOM.x + (clip[0] / clip[3] + 1.0) / 2.0 * ROOM.w;
        let y = ROOM.y + (1.0 - clip[1] / clip[3]) / 2.0 * ROOM.h;
        assert!(close(c.eye().see([12.0, -7.0, 2.0]).unwrap().0, (x, y), 0.05));
        assert!(clip[2] > 0.0 && clip[2] < clip[3]);
    }
    #[test]
    fn what_he_holds_stays_under_the_mouse() {
        let mut c = ready();
        let held = c.eye().ground((400.0, 400.0));
        c.grab((400.0, 400.0), false);
        assert!(!c.drag((402.0, 401.0), 1010), "a click may tremble");
        for i in 1..30 {
            assert!(c.drag((400.0 + 6.0 * i as f32, 400.0 + 2.0 * i as f32), 1010 + 16 * i));
            c.go(ROOM, &world(), false, 1010 + 16 * i);
        }
        assert!(close(c.eye().ground((574.0, 458.0)), held, 0.1));
        assert!(c.free(1500) && c.own);
        // However fast he throws it, it stays within the world, and rests soon.
        let mut c = ready();
        c.grab((400.0, 400.0), false);
        c.drag((410.0, 400.0), 1010);
        c.drag((900.0, 600.0), 1014);
        c.free(1015);
        let mut now = 1015;
        while c.go(ROOM, &world(), false, now) {
            let reach = 0.61 * c.all[4];
            assert!((0..2).all(|i| (c.now[i] - c.all[i]).abs() < reach) && now < 2300, "{now}");
            now += 16;
        }
        // The wheel: the same.
        let mut c = ready();
        let held = c.eye().ground((900.0, 300.0));
        c.zoom((900.0, 300.0), -300.0);
        let mut now = 1000;
        while c.go(ROOM, &world(), false, now) {
            assert!(close(c.eye().ground((900.0, 300.0)), held, 0.05));
            now += 16;
        }
        assert!(c.eye().far < 0.7 * c.all[4]);
    }
    #[test]
    fn it_turns_and_comes_back() {
        let mut c = ready();
        let first = c.now;
        c.grab((400.0, 400.0), true);
        c.drag((400.0, 420.0), 1010);
        c.drag((900.0, 900.0), 1020);
        assert!(!c.free(1030) || c.now[2] != first[2]);
        assert!(c.now[3] <= TILT.1 && c.now[2] != first[2]);
        c.fly(&world()[..1]);
        let now = rest(&mut c, 1030);
        assert!(close((c.now[0], c.now[1]), (-30.0, -20.0), 8.0));
        c.whole();
        rest(&mut c, now);
        let look = c.now;
        assert!((0..5).all(|i| i == 2 || (look[i] - first[i]).abs() < 0.01), "{look:?} {first:?}");
        assert!(((look[2] - YAW) / std::f32::consts::TAU).fract().abs() < 0.001);
    }
    #[test]
    fn keys_move_it_while_they_are_held() {
        let mut c = ready();
        assert!(c.key(0x57, true) && !c.key(0x4B, true));
        for i in 1..20 {
            assert!(c.go(ROOM, &world(), false, 1000 + 16 * i));
        }
        // W goes up the screen: away from the camera.
        assert!(c.now[0] < c.all[0] && c.now[1] < c.all[1]);
        c.key(0x57, false);
        rest(&mut c, 1400);
        // Never out of the world, however long.
        c.key(0x44, true);
        for i in 1..2000 {
            c.go(ROOM, &world(), false, 5000 + 16 * i);
        }
        assert!(c.now[0] <= c.all[0] + 0.61 * c.all[4]);
    }
}
