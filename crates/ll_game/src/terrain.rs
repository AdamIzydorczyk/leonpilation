//! Collision terrain built from the cooked ground polylines.
//!
//! The polylines are treated as one-way surfaces (you land on them from
//! above and pass through from below — the standard model for this
//! silhouette-style 1996 terrain, and it makes tunnelling impossible via
//! swept queries). Segments entirely below the world bottom are the
//! death-pit floor and are dropped: falling past the world is death, not
//! landing.

use ll_cook::manifest::PointI32 as Point;

/// One collision surface between two ground points.
#[derive(Debug, Clone, Copy)]
pub struct Segment {
    /// The surface’s two endpoints — across and line — in the record’s own
    /// order.
    pub from_across: f32,
    pub from_line: f32,
    pub to_across: f32,
    pub to_line: f32,
    /// Whether this surface was put down DURING play rather than written
    /// by the level at load: a boulder's top, a grown plant's authored
    /// `collide` line. The distinction is asked once, by
    /// [`Terrain::claims_at`], inside [`Terrain::support`] — the walking
    /// query. A falling body is still answered by [`Terrain::surface_below`].
    pub laid: bool,
}

impl Segment {
    /// Surface height at `x` (y grows down); `None` outside the span.
    fn y_at(&self, x: f32) -> Option<f32> {
        let (lo, hi) = if self.from_across <= self.to_across {
            (self.from_across, self.to_across)
        } else {
            (self.to_across, self.from_across)
        };
        if !(lo..=hi).contains(&x) {
            return None;
        }
        if (self.to_across - self.from_across).abs() < f32::EPSILON {
            return None; // vertical: not a walkable surface
        }
        let t = (x - self.from_across) / (self.to_across - self.from_across);
        Some(self.from_line + (self.to_line - self.from_line) * t)
    }
}

/// A standing wall: the one thing in a level that is in a body's way
/// rather than under it — one of the records of the file the level's
/// `blokady=` entry names (`zar.blk` for ZARIA.01). `face` is the wall’s
/// x, `top`/`bottom` the band it covers: a body whose own band overlaps
/// that band is stopped at the face, and one above it walks across,
/// which is how the top of a waterfall is crossed.
#[derive(Debug, Clone, Copy)]
pub struct Wall {
    pub face: f32,
    pub top: f32,
    pub bottom: f32,
}

pub struct Terrain {
    segs: Vec<Segment>,
    walls: Vec<Wall>,
}

impl Terrain {
    pub fn from_polylines(polys: &[Vec<Point>], world_h: f32) -> Self {
        let mut segs = Vec::new();
        for poly in polys {
            for w in poly.windows(2) {
                let (from_across, from_line) = (w[0].left as f32, w[0].top as f32);
                let (to_across, to_line) = (w[1].left as f32, w[1].top as f32);
                if from_across == to_across {
                    continue;
                }
                // Below-world floor: falling there means death, not landing.
                if from_line > world_h && to_line > world_h {
                    continue;
                }
                segs.push(Segment { from_across, from_line, to_across, to_line, laid: false });
            }
        }
        Self { segs, walls: Vec::new() }
    }

    /// Ground that appears during play: the top of a boulder that has
    /// come to rest is a real platform (its `A_STAND` state is
    /// authored `SOLID`), the same one-way surface as an authored
    /// palm crown, and a grown plant lays its own authored `collide`
    /// line. Such a surface CLAIMS the place it stands in — see
    /// [`Terrain::claimed_at`].
    pub fn add_platforms(&mut self, polys: &[Vec<Point>]) {
        for poly in polys {
            for w in poly.windows(2) {
                let (from_across, from_line) = (w[0].left as f32, w[0].top as f32);
                let (to_across, to_line) = (w[1].left as f32, w[1].top as f32);
                if from_across != to_across {
                    self.segs.push(Segment { from_across, from_line, to_across, to_line, laid: true });
                }
            }
        }
    }

    /// Ground taken away during play: the mirror of [`Terrain::add_platforms`].
    /// It removes a segment only when the caller names that exact segment —
    /// both endpoints equal — so the level's own ground, a line of its own,
    /// is never displaced by a machine taking back its own. ZARIA.02's
    /// `BRANCH` at (1532,279) is why this exists: its record breaks the
    /// branch off after a while of being stood on (`[A_WAIT] A_BREAK(1)=
    /// AC_TIME`) and its art draws it falling; the surface it was is ground
    /// again only when the record's own regrowth reaches its rest state
    /// (`gadgets::tend_branch`). The level's hill line ends at (1538,268),
    /// 1 px from that branch's (1532,269) — a different segment, and it holds
    /// the lion through the break (pinned by `touched_branch_breaks_off_and_
    /// grows_back_taking_its_ground_with_it`).
    pub fn remove_platforms(&mut self, polys: &[Vec<Point>]) {
        for poly in polys {
            for w in poly.windows(2) {
                let (x1, y1) = (w[0].left as f32, w[0].top as f32);
                let (x2, y2) = (w[1].left as f32, w[1].top as f32);
                self.segs
                    .retain(|s| !(s.from_across == x1 && s.from_line == y1 && s.to_across == x2 && s.to_line == y2));
            }
        }
    }

    /// A surface put down during play is the ground a body STANDS ON at
    /// its own place: where it crosses the level's authored ground
    /// within one walking step of it, the laid line answers the walking
    /// query, not the older one. A FALLING body still lands on the
    /// first surface it meets — [`Terrain::surface_below`] is untouched,
    /// one-way surfaces stay passable from above.
    ///
    /// ENGINE LAW, and the tolerance is the engine's own step
    /// (`lion::STEP_TOL` — the same 12 px that keeps feet attached
    /// while walking, so no new height is invented). The records read
    /// and overruled are both the level's: ZARIA.02 lays its first
    /// `JBRANCH` at (1308,575) UNDER the walkway the level draws at
    /// `(1294,569)-(1361,569)`, 6 px below it, and its third at
    /// (1138,275) 3-8 px below the top path `(859,283)…(1145,269)` the
    /// rope chain lands a lion on. Asked as authored-only, the player
    /// pours those two plants and still walks the level's ground over
    /// them, so they hold nothing and spring nothing — "only second
    /// branch is solid after grown and keep lion" (the user,
    /// 2026-12-05: the second branch hangs over open air, the only one
    /// whose ground he could ever reach). The ground the player grew IS
    /// the ground at that place, which is what the pour is for.
    const CLAIM_TOL: f32 = 12.0;

    fn claims_at(&self, x: f32, y: f32) -> Option<(usize, f32)> {
        self.segs
            .iter()
            .enumerate()
            .filter(|(_, s)| s.laid)
            .filter_map(|(i, s)| s.y_at(x).filter(|ly| (ly - y).abs() <= Self::CLAIM_TOL).map(|ly| (i, ly)))
            .min_by(|a, b| (a.1 - y).total_cmp(&(b.1 - y)))
    }

    /// The walls that stand in a body's way: the level's own records,
    /// put down at load, plus the faces a stone presents when it comes to
    /// rest in the level (`Boulder::side_walls`). The count is returned
    /// so a caller can see how many it added.
    pub fn add_walls(&mut self, walls: &[Wall]) -> usize {
        self.walls.extend_from_slice(walls);
        self.walls.len()
    }

    /// The wall the body's LEADING edge crosses moving from `from_x` to
    /// `to_x` — `half_width` each side of the anchor, its height the band
    /// `head..feet` (y down). `None` when the path is clear, which
    /// includes standing on top of the wall, below its bottom, or
    /// walking away from one it touches.
    pub fn wall_ahead(&self, from_x: f32, to_x: f32, half_w: f32, head: f32, feet: f32) -> Option<f32> {
        let d = to_x - from_x;
        if d.abs() < f32::EPSILON {
            return None;
        }
        let (near, far) = if d > 0.0 { (from_x + half_w, to_x + half_w) } else { (from_x - half_w, to_x - half_w) };
        let (lo, hi) = (near.min(far), near.max(far));
        self.walls
            .iter()
            .filter(|w| w.top < feet && w.bottom > head)
            .filter(|w| if d > 0.0 { w.face > lo - 0.01 && w.face <= hi } else { w.face >= lo && w.face < hi + 0.01 })
            .map(|w| w.face)
            .min_by(|a, b| (a - near).abs().total_cmp(&(b - near).abs()))
    }

    /// The point of any surface closest to `(x, y)`, if it is within
    /// `reach`. The other queries ask "what is under this foot"; this one
    /// asks "where is the ground at all", which is what a level needs when
    /// it sets a body down somewhere no polyline crosses at its own x —
    /// ZARIA.01's water state puts the lion at the left edge of its pool,
    /// and the bank's ground line ends 36 px to the left of that point.
    pub fn nearest_surface(&self, x: f32, y: f32, reach: f32) -> Option<(f32, f32)> {
        let mut best: Option<(f32, f32, f32)> = None; // (distance, x, y)
        for s in &self.segs {
            let (dx, dy) = (s.to_across - s.from_across, s.to_line - s.from_line);
            let len2 = (dx * dx + dy * dy).max(f32::EPSILON);
            let t = (((x - s.from_across) * dx + (y - s.from_line) * dy) / len2).clamp(0.0, 1.0);
            let (px, py) = (s.from_across + t * dx, s.from_line + t * dy);
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            if d <= reach && best.is_none_or(|(bd, _, _)| d < bd) {
                best = Some((d, px, py));
            }
        }
        best.map(|(_, px, py)| (px, py))
    }

    /// The topmost surface crossing `x` with y in the band `[from, to]`
    /// (y down, `to > from`). This is the swept-leg landing query: while
    /// falling from `from` to `to`, this is what the feet hit first.
    pub fn surface_below(&self, x: f32, from: f32, to: f32) -> Option<(usize, f32)> {
        self.surface_below_ignoring(x, from, to, None)
    }

    /// The same swept landing query with one surface asked to keep out:
    /// a body that was standing on a ledge and was let go of it must not
    /// be caught by that same ledge on its way past.
    pub fn surface_below_ignoring(&self, x: f32, from: f32, to: f32, ignore: Option<usize>) -> Option<(usize, f32)> {
        self.segs
            .iter()
            .enumerate()
            .filter(|(i, _)| Some(*i) != ignore)
            .filter_map(|(i, s)| s.y_at(x).filter(|y| *y >= from && *y <= to).map(|y| (i, y)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The ground ABOVE `foot_y` in the column at `x` that stands nearest
    /// to it, no higher above than `depth`: the mirror of
    /// [`Terrain::surface_below`], asked by a body the level's own
    /// placement buried UNDER the ground — it has no surface to land on
    /// below its feet, and the surface it belongs on is the one its feet
    /// broke.
    pub fn surface_above(&self, x: f32, foot_y: f32, depth: f32) -> Option<(usize, f32)> {
        self.segs
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.y_at(x).filter(|y| *y <= foot_y && *y >= foot_y - depth).map(|y| (i, y)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Whether the level's ground stands ACROSS the straight line from
    /// `from` to `to` — not under its ends, across it. This is the
    /// question a body that sees, or aims, asks: an animal on a ledge
    /// has the path below it well inside its `scope=` box, and its own
    /// ground lies between it and every lion walking that path.
    pub fn line_crosses_ground(&self, from: (f32, f32), to: (f32, f32)) -> bool {
        self.segs.iter().any(|s| segments_cross(from, to, (s.from_across, s.from_line), (s.to_across, s.to_line)))
    }

    /// The surface closest to `foot_y` within `tol` of it, crossing `x`.
    /// This is the walking query: while walking, the feet stay attached to
    /// a surface within step tolerance (slope follow + small ledges).
    pub fn support(&self, x: f32, foot_y: f32, tol: f32) -> Option<(usize, f32)> {
        let authored = self
            .segs
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.y_at(x).filter(|y| (y - foot_y).abs() <= tol).map(|y| (i, y)))
            .min_by(|a, b| (a.1 - foot_y).abs().total_cmp(&(b.1 - foot_y).abs()));
        match authored {
            // A surface laid during play claims the place it stands in
            // (§`claims_at`): the walking query is asked by a body that
            // is standing, and where the player's grown plant crosses
            // the level's ground within a step, his is the ground.
            Some((_, y)) => self.claims_at(x, y).or(authored),
            None => None,
        }
    }
}

/// Whether the segment `a→b` crosses `c→d`, endpoints touching counted.
/// The orientation test, with the collinear cases folded in by asking
/// whether an endpoint lies on the other segment.
fn segments_cross(a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) -> bool {
    let side = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    let on = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| {
        let (lo, hi) = (p.0.min(q.0), p.0.max(q.0));
        let (y0, y1) = (p.1.min(q.1), p.1.max(q.1));
        r.0 >= lo && r.0 <= hi && r.1 >= y0 && r.1 <= y1
    };
    let (o1, o2) = (side(a, b, c), side(a, b, d));
    let (o3, o4) = (side(c, d, a), side(c, d, b));
    if o1 == 0.0 && on(a, b, c) {
        return true;
    }
    if o2 == 0.0 && on(a, b, d) {
        return true;
    }
    if o3 == 0.0 && on(c, d, a) {
        return true;
    }
    if o4 == 0.0 && on(c, d, b) {
        return true;
    }
    (o1 > 0.0) != (o2 > 0.0) && (o3 > 0.0) != (o4 > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(x: i32, y: i32) -> Point {
        Point { left: x, top: y }
    }

    fn ground() -> Terrain {
        // flat floor y=100 over [0..100], rising [100..150] to y=80,
        // a separate higher terrace over [120..140] at y=40,
        // and a below-world death floor at y=800.
        Terrain::from_polylines(
            &[
                vec![pt(0, 100), pt(100, 100), pt(150, 80)],
                vec![pt(120, 40), pt(140, 40)],
                vec![pt(0, 800), pt(150, 800)],
            ],
            700.0,
        )
    }

    #[test]
    fn the_ground_between_two_points_is_the_line_that_asks_for_it() {
        let t = ground(); // floor y=100 [0..100], slope to y=80, terrace y=40 [120..140]
        // Along one surface: nothing stands between two bodies walking it.
        assert!(!t.line_crosses_ground((20.0, 80.0), (90.0, 78.0)), "a line above the floor is clear");
        // Straight down through it.
        assert!(t.line_crosses_ground((50.0, 20.0), (50.0, 120.0)), "a line down through the floor is cut by it");
        // The terrace over the floor: what a body standing ON it sees of
        // the ground under it — the bird on a ledge over a path.
        assert!(
            t.line_crosses_ground((130.0, 30.0), (130.0, 60.0)),
            "its own ground stands between a body on a platform and the ground under it"
        );
        assert!(!t.line_crosses_ground((160.0, 30.0), (160.0, 60.0)), "past its edge the view is open again");
        // Touching counts: a line ending on the surface met it.
        assert!(t.line_crosses_ground((20.0, 60.0), (60.0, 100.0)), "a line that ends on the ground has crossed it");
    }

    #[test]
    fn a_wall_stops_the_body_at_its_face_from_either_side() {
        let mut t = ground();
        // One wall down the face of it: x=120 from the top to the floor.
        assert_eq!(t.add_walls(&[Wall { face: 120.0, top: 0.0, bottom: 100.0 }]), 1);
        // Walking right into it, and walking back left into it.
        assert_eq!(t.wall_ahead(80.0, 105.0, 16.0, 60.0, 100.0), Some(120.0));
        assert_eq!(t.wall_ahead(140.0, 129.0, 16.0, 60.0, 100.0), Some(120.0));
        // Walking away from it is free, and so is the body of the world
        // under the wall, where the wall does not reach — and so is a body
        // ABOVE its top, which is how the head of a waterfall, and a leap
        // over a wall, are crossed.
        assert_eq!(t.wall_ahead(140.0, 160.0, 16.0, 60.0, 100.0), None);
        assert_eq!(t.wall_ahead(100.0, 140.0, 16.0, 110.0, 140.0), None);
        assert_eq!(t.wall_ahead(100.0, 150.0, 16.0, -20.0, -2.0), None);
    }

    #[test]
    fn nearest_surface_finds_the_ground_beside_a_point() {
        let t = ground();
        // Straight below the flat floor: the nearest ground is the floor
        // itself, 20 px down, so a reach of 25 finds it and 10 does not.
        assert_eq!(t.nearest_surface(50.0, 120.0, 25.0), Some((50.0, 100.0)));
        assert_eq!(t.nearest_surface(50.0, 120.0, 10.0), None);
        // A slope is measured to the line, not to its endpoints.
        let (px, py) = t.nearest_surface(130.0, 78.0, 20.0).unwrap();
        assert!((py - 86.0).abs() < 2.0, "nearest point on the slope: ({px:.1},{py:.1})");
    }

    #[test]
    fn support_follows_the_floor() {
        let t = ground();
        let (_, y) = t.support(50.0, 100.0, 12.0).unwrap();
        assert_eq!(y, 100.0);
        let (_, y) = t.support(125.0, 92.0, 12.0).unwrap(); // slope
        assert!((y - 90.0).abs() < 0.01);
        assert!(t.support(50.0, 300.0, 12.0).is_none(), "far below support");
    }

    #[test]
    fn sweep_lands_on_the_first_surface_hit() {
        let t = ground();
        // falling through the terrace band 30..110: first hit is y=40.
        let (_, y) = t.surface_below(130.0, 30.0, 110.0).unwrap();
        assert_eq!(y, 40.0);
        // starting below the terrace: the slope is hit instead.
        // (100,100)->(150,80) at x=130: y = 100 - 20*(30/50) = 88.
        let (_, y) = t.surface_below(130.0, 60.0, 110.0).unwrap();
        assert!((y - 88.0).abs() < 0.01, "slope at x=130 is y=88, got {y}");
    }

    #[test]
    fn below_world_floor_is_not_landable() {
        let t = ground();
        // below the main floor at y=100: the y=800 floor must have been
        // dropped, so a long fall finds nothing to land on.
        assert!(t.surface_below(50.0, 101.0, 850.0).is_none());
    }

    #[test]
    fn vertical_segments_are_skipped() {
        let t = Terrain::from_polylines(&[vec![pt(10, 10), pt(10, 100)]], 700.0);
        assert!(t.support(10.0, 50.0, 100.0).is_none());
    }

    /// ZARIA.02's shape of the ask: the level's walkway at y=569 and a
    /// `JBRANCH` line laid 6 px below it. A standing body is answered by
    /// the ground the player grew (that is what the pour is for); a
    /// falling body still meets the level's own surface first, because
    /// one-way surfaces pass a fall through — the landing law is the
    /// plant's own `A_JUMP` ask, not a hidden floor under the walkway.
    #[test]
    fn a_laid_surface_claims_the_place_it_stands_in_for_a_walking_body() {
        let mut t = Terrain::from_polylines(&[vec![pt(1294, 569), pt(1361, 569)]], 700.0);
        t.add_platforms(&[vec![pt(1308, 575), pt(1353, 574), pt(1413, 605)]]);
        let (_, y) = t.support(1330.0, 569.0, crate::lion::STEP_TOL).expect("the walkway answers");
        assert!((y - 574.51).abs() < 0.05, "walking there, his line is the ground");
        let (id, _) = t.surface_below(1330.0, 500.0, 600.0).expect("a fall is caught");
        assert!(!t.segs[id].laid, "a fall still meets the level's own surface first");
        // Beyond the walkway's end only the laid line crosses the column.
        // Beyond the walkway's end only the laid line crosses the column:
        // its slope, (1353,574)→(1413,605), at x=1380 is y=587.95.
        let got = t.support(1380.0, 585.0, crate::lion::STEP_TOL).expect("his line continues");
        assert!((got.1 - 587.95).abs() < 0.05, "the laid slope at x=1380 is y=587.95, got {got:?}");
        // A laid surface farther than a step below asks nothing: the
        // claim is the step, not a general preference for new ground.
        let mut far = Terrain::from_polylines(&[vec![pt(1294, 569), pt(1361, 569)]], 700.0);
        far.add_platforms(&[vec![pt(1308, 590), pt(1413, 590)]]);
        let (_, y) = far.support(1330.0, 569.0, crate::lion::STEP_TOL).expect("the walkway answers");
        assert_eq!(y, 569.0, "21 px below is not its place");
    }
}
