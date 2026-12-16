//! Collision terrain built from the cooked ground polylines.
//!
//! The polylines are treated as one-way surfaces (you land on them from
//! above and pass through from below — the standard model for this
//! silhouette-style 1996 terrain, and it makes tunnelling impossible via
//! swept queries). Segments entirely below the world bottom are the
//! death-pit floor and are dropped: falling past the world is death, not
//! landing.

use ll_format::manifest::PointI32 as Point;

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
    /// Surface height at `across` (the line grows down); `None` outside the span.
    fn y_at(&self, across: f32) -> Option<f32> {
        let (lo, hi) = if self.from_across <= self.to_across {
            (self.from_across, self.to_across)
        } else {
            (self.to_across, self.from_across)
        };
        if !(lo..=hi).contains(&across) {
            return None;
        }
        if (self.to_across - self.from_across).abs() < f32::EPSILON {
            return None; // vertical: not a walkable surface
        }
        let fraction = (across - self.from_across) / (self.to_across - self.from_across);
        Some(self.from_line + (self.to_line - self.from_line) * fraction)
    }
}

/// A standing wall: the one thing in a level that is in a body's way
/// rather than under it — one of the records of the file the level's
/// `blokady=` entry names (`zar.blk` for ZARIA.01). `face` is the wall’s
/// across, `top`/`bottom` the band it covers: a body whose own band overlaps
/// that band is stopped at the face, and one above it walks across,
/// which is how the top of a waterfall is crossed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    pub face: f32,
    pub top: f32,
    pub bottom: f32,
}

pub struct Terrain {
    segs: Vec<Segment>,
    walls: Vec<Wall>,
    /// The bottom of the frame this level states (`world_size.h`), kept
    /// from the height the terrain was built at. The segments fully below
    /// it were dropped at the read — under the world a fall is death and
    /// not a landing — and the line itself is asked by the one body of
    /// this level that is never allowed to leave the frame it is drawn
    /// in (`lion::Lion::hold_his_ride_on_his_levels_ground`).
    world_bottom: f32,
}

impl Terrain {
    pub fn from_polylines(polylines: &[Vec<Point>], world_height: f32) -> Self {
        let mut segs = Vec::new();
        for polyline in polylines {
            for edge in polyline.windows(2) {
                let (from_across, from_line) = (edge[0].left as f32, edge[0].top as f32);
                let (to_across, to_line) = (edge[1].left as f32, edge[1].top as f32);
                if from_across == to_across {
                    continue;
                }
                // Below-world floor: falling there means death, not landing.
                if from_line > world_height && to_line > world_height {
                    continue;
                }
                segs.push(Segment { from_across, from_line, to_across, to_line, laid: false });
            }
        }
        Self { segs, walls: Vec::new(), world_bottom: world_height }
    }

    /// The bottom of the picture this level frames, the `world_size.h` its
    /// own descriptor states. No frame is stated by a terrain built for
    /// nothing, which answers the height it was given.
    pub fn world_bottom(&self) -> f32 {
        self.world_bottom
    }

    /// Ground that appears during play: the top of a boulder that has
    /// come to rest is a real platform (its `A_STAND` state is
    /// authored `SOLID`), the same one-way surface as an authored
    /// palm crown, and a grown plant lays its own authored `collide`
    /// line. Such a surface CLAIMS the place it stands in — see
    /// [`Terrain::claims_at`].
    pub fn add_platforms(&mut self, polylines: &[Vec<Point>]) {
        for polyline in polylines {
            for edge in polyline.windows(2) {
                let (from_across, from_line) = (edge[0].left as f32, edge[0].top as f32);
                let (to_across, to_line) = (edge[1].left as f32, edge[1].top as f32);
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
    pub fn remove_platforms(&mut self, polylines: &[Vec<Point>]) {
        for polyline in polylines {
            for edge in polyline.windows(2) {
                let (from_across, from_line) = (edge[0].left as f32, edge[0].top as f32);
                let (to_across, to_line) = (edge[1].left as f32, edge[1].top as f32);
                self.segs.retain(|segment| {
                    !(segment.from_across == from_across
                        && segment.from_line == from_line
                        && segment.to_across == to_across
                        && segment.to_line == to_line)
                });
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

    fn claims_at(&self, at_across: f32, at_line: f32) -> Option<(usize, f32)> {
        self.segs
            .iter()
            .enumerate()
            .filter(|(_, segment)| segment.laid)
            .filter_map(|(index, segment)| {
                segment
                    .y_at(at_across)
                    .filter(|line| (line - at_line).abs() <= Self::CLAIM_TOL)
                    .map(|line| (index, line))
            })
            .min_by(|left, right| (left.1 - at_line).total_cmp(&(right.1 - at_line)))
    }

    /// The walls that stand in a body's way: the level's own records,
    /// put down at load, plus the faces a stone presents when it comes to
    /// rest in the level (`Boulder::side_walls`). The count is returned
    /// so a caller can see how many it added.
    pub fn add_walls(&mut self, walls: &[Wall]) -> usize {
        self.walls.extend_from_slice(walls);
        self.walls.len()
    }

    /// The exact mirror of [`Terrain::add_walls`]: takes back out ONLY the
    /// records named — a face, a band, equal to the last digit — so the
    /// caller can put a boundary down and lift it again without touching
    /// any other. This is how a wall the level armed from a prop's states
    /// changes with the prop: `gadgets::reface_wall` takes the old
    /// state's faces back and puts the new state's down, and a
    /// near-miss — same face, different band, or the face another body
    /// stands — keeps its post. Returns how many it took.
    pub fn remove_walls(&mut self, walls: &[Wall]) -> usize {
        let before = self.walls.len();
        self.walls.retain(|standing| !walls.contains(standing));
        before - self.walls.len()
    }

    /// The wall the body's LEADING edge crosses moving from `from_centre`
    /// to `to_centre` — `half_width` each side of the anchor, its height the band
    /// `head..feet` (y down). `None` when the path is clear, which
    /// includes standing on top of the wall, below its bottom, or
    /// walking away from one it touches. A face the body has ALREADY been
    /// shoved past — the face stands inside the forward half of its span —
    /// answers the same way, so a push through a face is held back at it
    /// on the body's next step (2026-12-16, docs/JOURNAL.md).
    pub fn wall_ahead(
        &self,
        from_centre: f32,
        to_centre: f32,
        half_width: f32,
        head_line: f32,
        feet_line: f32,
    ) -> Option<f32> {
        let travel = to_centre - from_centre;
        if travel.abs() < f32::EPSILON {
            return None;
        }
        let (near, far) = if travel > 0.0 {
            (from_centre + half_width, to_centre + half_width)
        } else {
            (from_centre - half_width, to_centre - half_width)
        };
        let (lo, hi) = (near.min(far), near.max(far));
        self.walls
            .iter()
            .filter(|wall| wall.top < feet_line && wall.bottom > head_line)
            .filter(|wall| {
                // A face the body is moving INTO answers, and so does a
                // face already standing inside the forward half of its
                // span: a body shoved through a face by another body's
                // push (combat's `separate_from_body`, which asks no
                // terrain) meets this same ask on its next step and is
                // held back at the face, the same stop the walk gave it
                // before the shove (the owner, 2026-12-16, at ENA.03's
                // wall: an enemy's push moved the lion to the far side
                // of the standing wall). A face in the REAR half is not
                // asked — that body has the face behind it and is not
                // crossing it.
                if travel > 0.0 {
                    wall.face >= from_centre && wall.face <= hi
                } else {
                    wall.face >= lo && wall.face <= from_centre
                }
            })
            .map(|wall| wall.face)
            .min_by(|left, right| (left - near).abs().total_cmp(&(right - near).abs()))
    }

    /// The point of any surface closest to `(x, y)`, if it is within
    /// `reach`. The other queries ask "what is under this foot"; this one
    /// asks "where is the ground at all", which is what a level needs when
    /// it sets a body down somewhere no polyline crosses at its own x —
    /// ZARIA.01's water state puts the lion at the left edge of its pool,
    /// and the bank's ground line ends 36 px to the left of that point.
    pub fn nearest_surface(&self, at_across: f32, at_line: f32, reach: f32) -> Option<(f32, f32)> {
        let mut best: Option<(f32, f32, f32)> = None; // (distance, at_across, at_line)
        for segment in &self.segs {
            let (delta_across, delta_line) =
                (segment.to_across - segment.from_across, segment.to_line - segment.from_line);
            let length_sq = (delta_across * delta_across + delta_line * delta_line).max(f32::EPSILON);
            let along = (((at_across - segment.from_across) * delta_across
                + (at_line - segment.from_line) * delta_line)
                / length_sq)
                .clamp(0.0, 1.0);
            let (point_across, point_line) =
                (segment.from_across + along * delta_across, segment.from_line + along * delta_line);
            let distance = ((point_across - at_across).powi(2) + (point_line - at_line).powi(2)).sqrt();
            if distance <= reach && best.is_none_or(|(bd, _, _)| distance < bd) {
                best = Some((distance, point_across, point_line));
            }
        }
        best.map(|(_, point_across, point_line)| (point_across, point_line))
    }

    /// The topmost surface crossing `across` with the line in the band
    /// `[from_line, to_line]`
    /// (y down, `to > from`). This is the swept-leg landing query: while
    /// falling from `from` to `to`, this is what the feet hit first.
    pub fn surface_below(&self, across: f32, from_line: f32, to_line: f32) -> Option<(usize, f32)> {
        self.surface_below_ignoring(across, from_line, to_line, None)
    }

    /// The same swept landing query with one surface asked to keep out:
    /// a body that was standing on a ledge and was let go of it must not
    /// be caught by that same ledge on its way past.
    pub fn surface_below_ignoring(
        &self,
        across: f32,
        from_line: f32,
        to_line: f32,
        ignore: Option<usize>,
    ) -> Option<(usize, f32)> {
        self.segs
            .iter()
            .enumerate()
            .filter(|(index, _)| Some(*index) != ignore)
            .filter_map(|(index, segment)| {
                segment.y_at(across).filter(|line| *line >= from_line && *line <= to_line).map(|line| (index, line))
            })
            .min_by(|left, right| left.1.total_cmp(&right.1))
    }

    /// The surface a body lands on AND how far the level drew it: the same
    /// swept question as [`Terrain::surface_below`], answered with the two
    /// x-ends of the polyline that owns the segment. `None` when nothing is
    /// in the band.
    ///
    /// Asked by the arena of the level's own bird
    /// (`crate::bird_plate::answer_the_ground_the_levels_bird_waits_on`): the plate the
    /// level authored IS the platform its fight is fought on, and the line
    /// it begins at is in that record — a place to set a balloon down and a
    /// line no balloon crosses again, taken from the level instead of
    /// invented as a number here.
    pub fn ground_extent_below(&self, across: f32, from_line: f32, to_line: f32) -> Option<(f32, f32, f32)> {
        let (segment, line) = self
            .segs
            .iter()
            .filter_map(|segment| {
                segment.y_at(across).filter(|line| *line >= from_line && *line <= to_line).map(|line| (segment, line))
            })
            .min_by(|(_, left), (_, right)| left.total_cmp(right))?;
        Some((segment.from_across.min(segment.to_across), segment.from_across.max(segment.to_across), line))
    }

    /// The first wall standing at or beyond `from_across` whose height
    /// covers the band `head_line..feet_line`, however far it is:
    /// `wall_ahead` asks a body that
    /// is moving a step; this asks a place — where the level's own ground
    /// is free to stand a body on. Asked by the arena law
    /// (`crate::bird_plate::answer_the_ground_the_levels_bird_waits_on`) for the line its
    /// level's platform begins at.
    pub fn first_wall_from(&self, from_across: f32, head_line: f32, feet_line: f32) -> Option<f32> {
        self.walls
            .iter()
            .filter(|wall| wall.top < feet_line && wall.bottom > head_line && wall.face >= from_across)
            .map(|wall| wall.face)
            .min_by(|left, right| left.total_cmp(right))
    }

    /// THE ARENA'S OWN GROUND IS NOT FENCED BY THE PICTURE ON IT. Takes
    /// out of this terrain every wall that stands INSIDE the ground of one
    /// of the level's own stage arenas — strictly inside it, since the faces
    /// AT its two ends are the arena's limits, the columns the level drew
    /// its fight between (`world::level_records::free_the_ground_of_his_
    /// arena`, where the bird's own stage bounds are read from those very
    /// faces) — and returns what it took, in the order the level wrote
    /// them. The user's sixteenth word asked it twice over (2026-12-08):
    /// "bushes should be penetrable", at the lion stopped against a low
    /// bush in the boss's arena, and then the shape of the answer in their
    /// own words: "problem is only during boss fight, bush blocking lion,
    /// mayby during fight disable solid foregraund, and only limiting
    /// moving area".
    ///
    /// CITED, NOT DROPPED: RAN.01's `ran.blk` does write two barrier
    /// records standing ON its arena plate — `14500,280,100` and
    /// `14742,280,100`. Read as bushes they cut the 500 px the level drew
    /// into three walks of 50, 212 and 208 px and the lion set down between
    /// them never reached the bird the fight is against, which is what the
    /// sixteenth word refused; that is why this file took them out and the
    /// polyline's ends stood as the limits. What the same word asked for —
    /// "only limiting moving area" — is what they are: the level's own two
    /// faces are where it ends that ground on each side (the volcano's face
    /// and the rock its bird sits on), and the forty-third word (2026-12-09)
    /// named them as the arena: "moving area should be between vulcano on
    /// left and high rock on right". So they stand, as its ends; only a face
    /// strictly inside an arena's walking ground goes. Every other wall stands
    /// as it did — the world's faces at x=-1 and x=28 880, and any face
    /// outside an arena's ground.
    pub fn take_walls_inside_arenas(&mut self, arena_plates: &[(f32, f32)]) -> Vec<Wall> {
        let (kept, inside_his_arena) = self
            .walls
            .iter()
            .cloned()
            .partition(|wall| !arena_plates.iter().any(|(west, east)| wall.face > *west && wall.face < *east));
        self.walls = kept;
        inside_his_arena
    }

    /// The faces this terrain asks, in the order the level wrote them.
    /// Said for the pins and the test view: a wall's face is what a body
    /// is stopped at, so this is the question "what did the load build".
    pub fn wall_faces(&self) -> impl Iterator<Item = f32> + '_ {
        self.walls.iter().map(|wall| wall.face)
    }

    /// The ground ABOVE `foot_line` in the column at `across` that stands nearest
    /// to it, no higher above than `depth`: the mirror of
    /// [`Terrain::surface_below`], asked by a body the level's own
    /// placement buried UNDER the ground — it has no surface to land on
    /// below its feet, and the surface it belongs on is the one its feet
    /// broke.
    pub fn surface_above(&self, across: f32, foot_line: f32, depth: f32) -> Option<(usize, f32)> {
        self.segs
            .iter()
            .enumerate()
            .filter_map(|(index, segment)| {
                segment
                    .y_at(across)
                    .filter(|line| *line <= foot_line && *line >= foot_line - depth)
                    .map(|line| (index, line))
            })
            .max_by(|left, right| left.1.total_cmp(&right.1))
    }

    /// Whether the level's ground stands ACROSS the straight line from
    /// `from` to `to` — not under its ends, across it. This is the
    /// question a body that sees, or aims, asks: an animal on a ledge
    /// has the path below it well inside its `scope=` box, and its own
    /// ground lies between it and every lion walking that path.
    pub fn line_crosses_ground(&self, from: (f32, f32), to: (f32, f32)) -> bool {
        self.segs.iter().any(|segment| {
            segments_cross(from, to, (segment.from_across, segment.from_line), (segment.to_across, segment.to_line))
        })
    }

    /// The surface closest to `foot_line` within `tolerance` of it, crossing `across`.
    /// This is the walking query: while walking, the feet stay attached to
    /// a surface within step tolerance (slope follow + small ledges).
    pub fn support(&self, across: f32, foot_line: f32, tolerance: f32) -> Option<(usize, f32)> {
        let authored = self
            .segs
            .iter()
            .enumerate()
            .filter_map(|(index, segment)| {
                segment.y_at(across).filter(|line| (line - foot_line).abs() <= tolerance).map(|line| (index, line))
            })
            .min_by(|left, right| (left.1 - foot_line).abs().total_cmp(&(right.1 - foot_line).abs()));
        match authored {
            // A surface laid during play claims the place it stands in
            // (§`claims_at`): the walking query is asked by the body that
            // is standing, and where the player's own grown plant crosses
            // the level's own ground within a step, his is the ground.
            Some((_, line)) => self.claims_at(across, line).or(authored),
            None => None,
        }
    }
}

/// Whether one segment crosses another, endpoints touching counted.
/// The orientation test, with the collinear cases folded in by asking
/// whether an endpoint lies on the other segment.
fn segments_cross(
    first_from: (f32, f32),
    first_to: (f32, f32),
    second_from: (f32, f32),
    second_to: (f32, f32),
) -> bool {
    let side = |first_point: (f32, f32), second_point: (f32, f32), probe_point: (f32, f32)| {
        (second_point.0 - first_point.0) * (probe_point.1 - first_point.1)
            - (second_point.1 - first_point.1) * (probe_point.0 - first_point.0)
    };
    let on = |first_point: (f32, f32), second_point: (f32, f32), probe_point: (f32, f32)| {
        let (lo, hi) = (first_point.0.min(second_point.0), first_point.0.max(second_point.0));
        let (low_line, high_line) = (first_point.1.min(second_point.1), first_point.1.max(second_point.1));
        probe_point.0 >= lo && probe_point.0 <= hi && probe_point.1 >= low_line && probe_point.1 <= high_line
    };
    let (first_side, second_side) = (side(first_from, first_to, second_from), side(first_from, first_to, second_to));
    let (third_side, fourth_side) = (side(second_from, second_to, first_from), side(second_from, second_to, first_to));
    if first_side == 0.0 && on(first_from, first_to, second_from) {
        return true;
    }
    if second_side == 0.0 && on(first_from, first_to, second_to) {
        return true;
    }
    if third_side == 0.0 && on(second_from, second_to, first_from) {
        return true;
    }
    if fourth_side == 0.0 && on(second_from, second_to, first_to) {
        return true;
    }
    (first_side > 0.0) != (second_side > 0.0) && (third_side > 0.0) != (fourth_side > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(across: i32, line: i32) -> Point {
        Point { left: across, top: line }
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
        let terrain = ground(); // floor y=100 [0..100], slope to y=80, terrace y=40 [120..140]
        // Along one surface: nothing stands between two bodies walking it.
        assert!(!terrain.line_crosses_ground((20.0, 80.0), (90.0, 78.0)), "a line above the floor is clear");
        // Straight down through it.
        assert!(terrain.line_crosses_ground((50.0, 20.0), (50.0, 120.0)), "a line down through the floor is cut by it");
        // The terrace over the floor: what a body standing ON it sees of
        // the ground under it — the bird on a ledge over a path.
        assert!(
            terrain.line_crosses_ground((130.0, 30.0), (130.0, 60.0)),
            "its own ground stands between a body on a platform and the ground under it"
        );
        assert!(!terrain.line_crosses_ground((160.0, 30.0), (160.0, 60.0)), "past its edge the view is open again");
        // Touching counts: a line ending on the surface met it.
        assert!(
            terrain.line_crosses_ground((20.0, 60.0), (60.0, 100.0)),
            "a line that ends on the ground has crossed it"
        );
    }

    #[test]
    fn a_wall_stops_the_body_at_its_face_from_either_side() {
        let mut terrain = ground();
        // One wall down the face of it: x=120 from the top to the floor.
        assert_eq!(terrain.add_walls(&[Wall { face: 120.0, top: 0.0, bottom: 100.0 }]), 1);
        // Walking right into it, and walking back left into it.
        assert_eq!(terrain.wall_ahead(80.0, 105.0, 16.0, 60.0, 100.0), Some(120.0));
        assert_eq!(terrain.wall_ahead(140.0, 129.0, 16.0, 60.0, 100.0), Some(120.0));
        // A body already SHOVEN across the face by another body's push —
        // the face stands inside its forward half — meets the same stop
        // on its next step, and the face behind it stays free (the owner,
        // 2026-12-16, at ENA.03's wall: an enemy's push moved the lion to
        // the far side of the standing wall).
        assert_eq!(terrain.wall_ahead(108.0, 112.0, 16.0, 60.0, 100.0), Some(120.0));
        assert_eq!(
            terrain.wall_ahead(115.0, 108.0, 16.0, 60.0, 100.0),
            None,
            "the face behind the body's centre is not asked"
        );
        assert_eq!(
            terrain.wall_ahead(134.0, 138.0, 16.0, 60.0, 100.0),
            None,
            "a body clear east of the face and moving east is free"
        );
        // Walking away from it is free, and so is the body of the world
        // under the wall, where the wall does not reach — and so is a body
        // ABOVE its top, which is how the head of a waterfall, and a leap
        // over a wall, are crossed.
        assert_eq!(terrain.wall_ahead(140.0, 160.0, 16.0, 60.0, 100.0), None);
        assert_eq!(terrain.wall_ahead(100.0, 140.0, 16.0, 110.0, 140.0), None);
        assert_eq!(terrain.wall_ahead(100.0, 150.0, 16.0, -20.0, -2.0), None);
    }

    /// TAKING A FACE BACK TAKES BACK EXACTLY THE RECORD NAMED (the
    /// mirror of `add_walls`, asked by `gadgets::reface_wall` when a
    /// wall the level armed from a prop's states changes state): the
    /// same face under a different band is a different post and keeps
    /// it, and a second ask for the same record takes nothing more.
    #[test]
    fn removing_a_wall_takes_back_the_exact_record_and_no_other_post() {
        let mut terrain = ground();
        let tall = Wall { face: 120.0, top: 0.0, bottom: 100.0 };
        let short = Wall { face: 120.0, top: 0.0, bottom: 50.0 };
        let far = Wall { face: 300.0, top: 0.0, bottom: 100.0 };
        assert_eq!(terrain.add_walls(&[tall, far]), 2);
        // An un-stood record removes nothing; the exact one removes one.
        assert_eq!(terrain.remove_walls(&[short]), 0, "same face, different band — a different post");
        assert_eq!(terrain.remove_walls(&[tall]), 1);
        assert_eq!(terrain.remove_walls(&[tall]), 0, "one face, taken once");
        assert_eq!(terrain.wall_faces().collect::<Vec<_>>(), vec![300.0], "every other post stands");
        // The face that shares its across with the taken one is asked
        // only in its own band — where it stands is exactly its record.
        let mut terrain = ground();
        terrain.add_walls(&[tall, short]);
        assert_eq!(terrain.remove_walls(&[tall]), 1);
        assert_eq!(terrain.wall_ahead(80.0, 105.0, 16.0, 60.0, 100.0), None, "the tall band is gone");
        assert_eq!(terrain.wall_ahead(80.0, 105.0, 16.0, 20.0, 40.0), Some(120.0), "the short one still stands");
    }

    /// THE ARENA IS A PLACE THE LEVEL DREW, NOT A NUMBER THIS ENGINE
    /// KEEPS (the user, 2026-12-08, at RAN.01: "since achive stage with
    /// volcanos throving lava auto camera move should be stopped and
    /// camera should follow controled baloon (with no possibility of go
    /// back)" and "before boss fight when lion go out from baloon it doing
    /// it in wrong place should at begining of platfrom"). The numbers are
    /// the level's own: `ran.blk` lays the walking ground its bird waits on
    /// as one polyline from x=14 450 to x=14 950 at y=339, and its own
    /// walls stand on that plate at x=14 500 (the face of the `DNGANI`
    /// volcano at (14 459,281)) and at x=14 742, both y 280…380. The bird
    /// is painted at a seat of y=237 — a picture, not ground this engine
    /// asks — so the plate is the ground under it. Read the way the arena
    /// law reads it (`crate::bird_plate::answer_the_ground_the_levels_bird_waits_on`):
    /// the ride is set down at the plate's own beginning, and the line it
    /// may not cross back over is x=14 450. The two walls this file puts
    /// ON the plate are read here because this is the terrain as the
    /// records write it; what the load builds is one step less — those
    /// two faces are the arena's OWN ends, and a face that stands strictly
    /// inside an arena's ground is left out
    /// (`Terrain::take_walls_inside_arenas`), so the level's two faces are
    /// its limits. What this engine adds is only the reading.
    #[test]
    fn the_plate_the_levels_own_bird_waits_on_names_where_the_ride_is_set_down() {
        let mut arena = Terrain::from_polylines(&[vec![pt(14_450, 339), pt(14_950, 339)]], 400.0);
        arena.add_walls(&[
            Wall { face: 14_500.0, top: 280.0, bottom: 380.0 },
            Wall { face: 14_742.0, top: 280.0, bottom: 380.0 },
        ]);
        // Under the bird, within the reach a ride asks its ground at: the
        // plate, named by the two ends the level drew.
        assert_eq!(arena.ground_extent_below(14_800.0, 237.0, 587.0), Some((14_450.0, 14_950.0, 339.0)));
        // A plate is itself: another polyline at the same height is another
        // answer, which is how the arena never claims a level's ordinary
        // ground (the same line at the other end of RAN.01 would).
        let level = Terrain::from_polylines(
            &[vec![pt(14_450, 339), pt(14_950, 339)], vec![pt(20_000, 339), pt(20_500, 339)]],
            400.0,
        );
        assert_eq!(level.ground_extent_below(20_100.0, 300.0, 700.0), Some((20_000.0, 20_500.0, 339.0)));
        assert_eq!(level.ground_extent_below(15_000.0, 300.0, 700.0), None, "past its edge the level's plate is gone");
        // Its beginning: the first place its own walls leave free, asked as
        // a standing body's band — the same face `wall_ahead` stops a body
        // at, so a body set down there is not set down inside the rock.
        assert_eq!(arena.first_wall_from(14_450.0, 339.0 - 56.0, 339.0), Some(14_500.0));
        assert_eq!(arena.first_wall_from(14_501.0, 339.0 - 56.0, 339.0), Some(14_742.0), "the next face on the plate");
        assert_eq!(arena.first_wall_from(14_450.0, 200.0, 260.0), None, "a body above the walls passes over them");
    }

    /// WHAT AN ARENA KEEPS OUT IS ONLY THE PICTURE INSIDE IT — not the two
    /// faces its level stands at that ground's ends (the user, 2026-12-09,
    /// at RAN.01: "moving area should be between vulcano on left and high
    /// rock on right", "rock is a place when sitting sep before fight").
    /// The level's own numbers: its plate runs x=14 450…14 950 and it
    /// stands two faces on it, x=14 500 (its `DNGANI` volcano at
    /// (14 459,281)) and x=14 742 (the rock its bird's rest state sits on
    /// at (14 800,230)). Read as the bushes the sixteenth word named
    /// ("bushes should be penetrable"), those two faces are scenery in the
    /// middle of a walk; read as the arena's ends — which is where the
    /// level put them, one at each end of its 242 px of fight — they stand.
    /// So only a face STRICTLY inside an arena's ground goes; the ones at
    /// its ends are what bound it (`world::level_records::his_arena_bounds`
    /// reads those very faces as the bird's stage limits and the lion's
    /// ground limits). CITED, NOT DROPPED: this test's first reading asked
    /// with the plate's ends and took both faces out, because at that time
    /// nothing else bounded the fight and the lion could not reach his bird.
    #[test]
    fn an_arena_keeps_its_own_ends_and_lets_go_only_what_stands_inside_them() {
        let mut arena = Terrain::from_polylines(&[vec![pt(14_450, 339), pt(14_950, 339)]], 400.0);
        arena.add_walls(&[
            Wall { face: 14_500.0, top: 280.0, bottom: 380.0 },
            Wall { face: 14_600.0, top: 300.0, bottom: 340.0 },
            Wall { face: 14_742.0, top: 280.0, bottom: 380.0 },
        ]);
        // The arena as the level's faces draw it: its ends stand, the
        // picture between them goes.
        let inside_his_arena = arena.take_walls_inside_arenas(&[(14_500.0, 14_742.0)]);
        assert_eq!(inside_his_arena.iter().map(|wall| wall.face).collect::<Vec<_>>(), vec![14_600.0]);
        assert_eq!(
            arena.wall_ahead(14_540.0, 14_760.0, 16.0, 300.0, 340.0),
            Some(14_742.0),
            "the rock stops a body walking east"
        );
        assert_eq!(
            arena.wall_ahead(14_700.0, 14_480.0, 16.0, 300.0, 340.0),
            Some(14_500.0),
            "and the volcano stops him walking west"
        );
    }

    #[test]
    fn nearest_surface_finds_the_ground_beside_a_point() {
        let terrain = ground();
        // Straight below the flat floor: the nearest ground is the floor
        // itself, 20 px down, so a reach of 25 finds it and 10 does not.
        assert_eq!(terrain.nearest_surface(50.0, 120.0, 25.0), Some((50.0, 100.0)));
        assert_eq!(terrain.nearest_surface(50.0, 120.0, 10.0), None);
        // A slope is measured to the line, not to its endpoints.
        let (surface_across, surface_line) = terrain.nearest_surface(130.0, 78.0, 20.0).unwrap();
        assert!(
            (surface_line - 86.0).abs() < 2.0,
            "nearest point on the slope: ({surface_across:.1},{surface_line:.1})"
        );
    }

    #[test]
    fn support_follows_the_floor() {
        let terrain = ground();
        let (_, line) = terrain.support(50.0, 100.0, 12.0).unwrap();
        assert_eq!(line, 100.0);
        let (_, line) = terrain.support(125.0, 92.0, 12.0).unwrap(); // slope
        assert!((line - 90.0).abs() < 0.01);
        assert!(terrain.support(50.0, 300.0, 12.0).is_none(), "far below support");
    }

    #[test]
    fn sweep_lands_on_the_first_surface_hit() {
        let terrain = ground();
        // falling through the terrace band 30..110: first hit is y=40.
        let (_, line) = terrain.surface_below(130.0, 30.0, 110.0).unwrap();
        assert_eq!(line, 40.0);
        // starting below the terrace: the slope is hit instead.
        // (100,100)->(150,80) at x=130: y = 100 - 20*(30/50) = 88.
        let (_, line) = terrain.surface_below(130.0, 60.0, 110.0).unwrap();
        assert!((line - 88.0).abs() < 0.01, "slope at x=130 is y=88, got {line}");
    }

    #[test]
    fn below_world_floor_is_not_landable() {
        let terrain = ground();
        // below the main floor at y=100: the y=800 floor must have been
        // dropped, so a long fall finds nothing to land on.
        assert!(terrain.surface_below(50.0, 101.0, 850.0).is_none());
    }

    #[test]
    fn vertical_segments_are_skipped() {
        let terrain = Terrain::from_polylines(&[vec![pt(10, 10), pt(10, 100)]], 700.0);
        assert!(terrain.support(10.0, 50.0, 100.0).is_none());
    }

    /// ZARIA.02's shape of the ask: the level's walkway at y=569 and a
    /// `JBRANCH` line laid 6 px below it. A standing body is answered by
    /// the ground the player grew (that is what the pour is for); a
    /// falling body still meets the level's own surface first, because
    /// one-way surfaces pass a fall through — the landing law is the
    /// plant's own `A_JUMP` ask, not a hidden floor under the walkway.
    #[test]
    fn a_laid_surface_claims_the_place_it_stands_in_for_a_walking_body() {
        let mut terrain = Terrain::from_polylines(&[vec![pt(1294, 569), pt(1361, 569)]], 700.0);
        terrain.add_platforms(&[vec![pt(1308, 575), pt(1353, 574), pt(1413, 605)]]);
        let (_, line) = terrain.support(1330.0, 569.0, crate::lion::STEP_TOL).expect("the walkway answers");
        assert!((line - 574.51).abs() < 0.05, "walking there, his line is the ground");
        let (index, _) = terrain.surface_below(1330.0, 500.0, 600.0).expect("a fall is caught");
        assert!(!terrain.segs[index].laid, "a fall still meets the level's own surface first");
        // Beyond the walkway's end only the laid line crosses the column.
        // Beyond the walkway's end only the laid line crosses the column:
        // its slope, (1353,574)→(1413,605), at x=1380 is y=587.95.
        let got = terrain.support(1380.0, 585.0, crate::lion::STEP_TOL).expect("his line continues");
        assert!((got.1 - 587.95).abs() < 0.05, "the laid slope at x=1380 is y=587.95, got {got:?}");
        // A laid surface farther than a step below asks nothing: the
        // claim is the step, not a general preference for new ground.
        let mut far = Terrain::from_polylines(&[vec![pt(1294, 569), pt(1361, 569)]], 700.0);
        far.add_platforms(&[vec![pt(1308, 590), pt(1413, 590)]]);
        let (_, line) = far.support(1330.0, 569.0, crate::lion::STEP_TOL).expect("the walkway answers");
        assert_eq!(line, 569.0, "21 px below is not its place");
    }
}
