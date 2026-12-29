//! What the mouse and Tab find in a scene, and the text that can be selected in it: plain Rust, for win.rs.
use crate::op::*;
use crate::view::{Hit, Scene};

/// A text as it is set.
#[derive(Clone, Copy)]
pub struct Piece<'a> {
    pub r: Rect,
    /// What the clips leave of its place.
    pub seen: Rect,
    pub text: &'a str,
    pub font: Type,
    pub right: bool,
    pub wrap: bool,
}

/// A place in the text that can be selected: which piece, and how many UTF-16 units into it.
pub type Mark = (usize, usize);

fn both(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (w, h) = ((a.x + a.w).min(b.x + b.w) - x, (a.y + a.h).min(b.y + b.h) - y);
    rect(x, y, w.max(0.0), h.max(0.0))
}

/// The texts that can be selected, where they stand in the window.
pub fn pieces(s: &Scene) -> Vec<Piece<'_>> {
    let (mut all, mut by) = (Vec::new(), (0.0, 0.0));
    let (mut clips, mut moves) = (vec![rect(0.0, 0.0, s.size.0, s.size.1)], Vec::new());
    let moved = |r: Rect, by: (f32, f32)| rect(r.x + by.0, r.y + by.1, r.w, r.h);
    for op in &s.ops {
        match op {
            Op::Clip(r) => clips.push(both(moved(*r, by), clips[clips.len() - 1])),
            Op::Unclip if clips.len() > 1 => drop(clips.pop()),
            Op::Fade { dx, dy, .. } => {
                moves.push(by);
                by = (by.0 + dx, by.1 + dy);
            }
            Op::Unfade => by = moves.pop().unwrap_or_default(),
            Op::Text { r, text, font, right, wrap, copy: true, .. } => {
                let r = moved(*r, by);
                let seen = both(r, clips[clips.len() - 1]);
                all.push(Piece { r, seen, text, font: *font, right: *right, wrap: *wrap });
            }
            _ => {}
        }
    }
    all
}

/// The piece that is nearest to the mouse: first by its line, then along it.
pub fn nearest(all: &[Piece], (x, y): (f32, f32)) -> Option<usize> {
    let far = |v: f32, a: f32, long: f32| (a - v).max(v - a - long).max(0.0);
    let key = |p: &Piece| far(y, p.r.y, p.r.h) * 10_000.0 + far(x, p.r.x, p.r.w);
    let seen = all.iter().enumerate().filter(|(_, p)| p.seen.h > 0.0 && p.seen.w > 0.0);
    seen.min_by(|a, b| key(a.1).total_cmp(&key(b.1))).map(|(i, _)| i)
}

/// The selected text: a new line for each line, a space inside one.
pub fn copied(pieces: &[Piece], a: Mark, b: Mark) -> String {
    let (mut all, mut line) = (String::new(), f32::NAN);
    for (i, p) in pieces.iter().enumerate().skip(a.0).take((b.0 + 1).saturating_sub(a.0)) {
        let units: Vec<u16> = p.text.encode_utf16().collect();
        let to = if i == b.0 { b.1.min(units.len()) } else { units.len() };
        let from = if i == a.0 { a.1.min(to) } else { 0 };
        if i > a.0 {
            all.push(if p.r.y == line { ' ' } else { '\n' });
        }
        all += &String::from_utf16_lossy(&units[from..to]);
        line = p.r.y;
    }
    // As Windows' programs want it, also inside of a text that has lines of its own.
    all.replace("\r\n", "\n").replace('\n', "\r\n")
}

/// The word around a place, for the double click.
pub fn word_at(text: &str, at: usize) -> (usize, usize) {
    let units: Vec<u16> = text.encode_utf16().collect();
    let letter = |i: &usize| char::from_u32(units[*i] as u32).is_none_or(char::is_alphanumeric);
    let at = at.min(units.len());
    let from = (0..at).rev().take_while(letter).last().unwrap_or(at);
    let to = (at..units.len()).take_while(letter).last().map_or(at, |i| i + 1);
    (from, to)
}

/// The spot under the mouse: the last one lies on top. Only a pane's cross lies on its picture and is met by Tab before it.
pub fn hit(s: &Scene, at: (f32, f32)) -> Option<&Spot<Hit>> {
    let under = s.spots.iter().filter(|s| s.role != Role::Text && s.has(at));
    under.max_by_key(|s| s.does == Hit::Close)
}

/// The number of the spot that does this. Several may: then the one nearest to where it was.
pub fn find(s: &Scene, does: &Hit, last: usize) -> Option<usize> {
    let same = s.spots.iter().enumerate().filter(|(_, s)| s.role != Role::Text && s.does == *does);
    same.map(|(i, _)| i).min_by_key(|i| i.abs_diff(last))
}

/// Where Tab goes from `here`, or, when that spot is gone, from the place it had: who came after it has its number now.
pub fn next(s: &Scene, here: Option<usize>, last: usize, back: bool) -> Option<usize> {
    let spots = s.spots.iter().enumerate();
    let mut stops = spots.filter(|(_, s)| s.role != Role::Text && !s.off).map(|(i, _)| i);
    if back {
        let all: Vec<usize> = stops.collect();
        let before = all.iter().rev().find(|i| **i < here.unwrap_or(last));
        before.or(all.last()).copied()
    } else {
        let from = here.map_or(last, |i| i + 1);
        stops.clone().find(|i| *i >= from).or_else(|| stops.next())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(y: f32, text: &str) -> Op {
        let (r, color) = (rect(10.0, y, 100.0, 20.0), !0);
        let (text, font) = (text.into(), Type::Body);
        Op::Text { r, text, font, right: false, wrap: false, color, copy: true }
    }
    fn scene(ops: Vec<Op>, spots: Vec<Spot<Hit>>) -> Scene {
        Scene { size: (500.0, 500.0), ops, spots, ..Default::default() }
    }

    #[test]
    fn selects_over_lines() {
        let ops = vec![text(0.0, "Clicks “Buy”"), text(20.0, "a\nb"), text(20.0, "end")];
        let s = scene(ops, vec![]);
        let p = pieces(&s);
        assert_eq!(copied(&p, (0, 7), (2, 2)), "“Buy”\r\na\r\nb en");
        assert_eq!(nearest(&p, (400.0, 3.0)), Some(0));
        assert_eq!(
            (word_at("Clicks “Buy”", 9), word_at("", 3), word_at("ab", 2)),
            ((8, 11), (0, 0), (0, 2))
        );
    }

    #[test]
    fn a_text_moves_and_is_cut_with_its_part() {
        let ops = vec![
            Op::Fade { alpha: 1.0, dx: 5.0, dy: 0.0 },
            Op::Clip(rect(0.0, 0.0, 500.0, 30.0)),
            text(20.0, "half"),
            text(40.0, "gone"),
            Op::Unclip,
            Op::Unfade,
            text(60.0, "after"),
        ];
        let s = scene(ops, vec![]);
        let p = pieces(&s);
        assert_eq!((p[0].r.x, p[0].seen.h, p[1].seen.h), (15.0, 10.0, 0.0));
        assert_eq!((p[2].r.x, p[2].seen.h), (10.0, 20.0));
        // What is scrolled away is never the nearest.
        assert_eq!(nearest(&p, (20.0, 45.0)), Some(0));
    }

    #[test]
    fn tab_goes_round_and_leaves_out_what_cannot_be_pressed() {
        let spot = |id: u64, role, off| {
            let does = Hit::Job(id);
            Spot {
                r: rect(0.0, 0.0, 9.0, 9.0),
                shape: vec![],
                does,
                role,
                name: String::new(),
                on: false,
                off,
            }
        };
        let (b, t) = (Role::Button, Role::Text);
        // Two do the same: both are reached.
        let all = [(1, t), (2, b), (2, b), (3, b), (4, b)];
        let s = scene(vec![], all.map(|(id, role)| spot(id, role, id == 3)).into());
        assert_eq!(next(&s, None, 0, false), Some(1));
        assert_eq!(next(&s, Some(1), 1, false), Some(2));
        assert_eq!(find(&s, &Hit::Job(2), 2), Some(2));
        assert_eq!(next(&s, Some(2), 2, false), Some(4));
        assert_eq!(next(&s, Some(4), 4, false), Some(1));
        assert_eq!(next(&s, Some(1), 1, true), Some(4));
        assert_eq!(next(&s, None, 4, true), Some(2));
        assert_eq!(hit(&s, (1.0, 1.0)).map(|s| &s.does), Some(&Hit::Job(4)));
        assert_eq!(next(&scene(vec![], vec![]), None, 0, true), None);
    }
}
