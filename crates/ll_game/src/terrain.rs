//! Collision terrain built from the cooked ground polylines.
//!
//! The polylines are treated as one-way surfaces (you land on them from
//! above and pass through from below — the standard model for this
//! silhouette-style 1997 terrain, and it makes tunnelling impossible via
//! swept queries). Segments entirely below the world bottom are the
//! death-pit floor and are dropped: falling past the world is death, not
//! landing.

use ll_cook::manifest::PointI32 as Point;

/// One collision surface between two ground points.
#[derive(Debug, Clone, Copy)]
pub struct Segment {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl Segment {
    /// Surface height at `x` (y grows down); `None` outside the span.
    fn y_at(&self, x: f32) -> Option<f32> {
        let (lo, hi) = if self.x1 <= self.x2 {
            (self.x1, self.x2)
        } else {
            (self.x2, self.x1)
        };
        if !(lo..=hi).contains(&x) {
            return None;
        }
        if (self.x2 - self.x1).abs() < f32::EPSILON {
            return None; // vertical: not a walkable surface
        }
        let t = (x - self.x1) / (self.x2 - self.x1);
        Some(self.y1 + (self.y2 - self.y1) * t)
    }
}

pub struct Terrain {
    segs: Vec<Segment>,
}

impl Terrain {
    pub fn from_polylines(polys: &[Vec<Point>], world_h: f32) -> Self {
        let mut segs = Vec::new();
        for poly in polys {
            for w in poly.windows(2) {
                let (x1, y1) = (w[0].x as f32, w[0].y as f32);
                let (x2, y2) = (w[1].x as f32, w[1].y as f32);
                if x1 == x2 {
                    continue;
                }
                // Below-world floor: falling there means death, not landing.
                if y1 > world_h && y2 > world_h {
                    continue;
                }
                segs.push(Segment { x1, y1, x2, y2 });
            }
        }
        Self { segs }
    }

    /// Ground that appears during play: the top of a boulder that has
    /// come to rest is a real platform (its `A_STAND` state is
    /// authored `SOLID`), the same one-way surface as an authored
    /// palm crown.
    pub fn add_platforms(&mut self, polys: &[Vec<Point>]) {
        for poly in polys {
            for w in poly.windows(2) {
                let (x1, y1) = (w[0].x as f32, w[0].y as f32);
                let (x2, y2) = (w[1].x as f32, w[1].y as f32);
                if x1 != x2 {
                    self.segs.push(Segment { x1, y1, x2, y2 });
                }
            }
        }
    }

    /// The topmost surface crossing `x` with y in the band `[from, to]`
    /// (y down, `to > from`). This is the swept-leg landing query: while
    /// falling from `from` to `to`, this is what the feet hit first.
    pub fn surface_below(&self, x: f32, from: f32, to: f32) -> Option<(usize, f32)> {
        self.segs
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.y_at(x).filter(|y| *y >= from && *y <= to).map(|y| (i, y)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The surface closest to `foot_y` within `tol` of it, crossing `x`.
    /// This is the walking query: while walking, the feet stay attached to
    /// a surface within step tolerance (slope follow + small ledges).
    pub fn support(&self, x: f32, foot_y: f32, tol: f32) -> Option<(usize, f32)> {
        self.segs
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.y_at(x).filter(|y| (y - foot_y).abs() <= tol).map(|y| (i, y)))
            .min_by(|a, b| (a.1 - foot_y).abs().total_cmp(&(b.1 - foot_y).abs()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(x: i32, y: i32) -> Point {
        Point { x, y }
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
}
