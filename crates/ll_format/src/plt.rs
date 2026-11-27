//! `*.PLT` ground-walkability files: plain-text polylines in world
//! coordinates (x right, **y down**).
//!
//! Grammar (verified on the shipped level files):
//!
//! ```text
//! file    <blank lines> count-of-polylines line
//! line    <segment-count> x,y[;|!]x,y[;|!] ... ;
//! ```
//!
//! `;` and `!` occur as exact equivalents inside one polyline; the leading
//! per-line number declares the segment count — all coordinate pairs are
//! parsed regardless, and a mismatch is reported in `segments_declared` so
//! the caller can log it.

use crate::error::{FormatError, Result};

#[derive(Clone, Debug)]
pub struct GroundPolyline {
    /// World-coordinate vertices, in order.
    pub points: Vec<[i32; 2]>,
    /// Segment count declared by the line header (may differ from reality).
    pub segments_declared: u32,
}

#[derive(Clone, Debug, Default)]
pub struct GroundDoc {
    pub polylines: Vec<GroundPolyline>,
}

pub fn parse(text: &str) -> Result<GroundDoc> {
    let mut doc = GroundDoc::default();
    let mut lines = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty());
    let header = loop {
        let l = lines.next().ok_or(FormatError::Text {
            line: 0,
            reason: "no count header line".into(),
        })?;
        if !l.starts_with('#') {
            break l;
        }
    };
    let declared: u32 = header
        .trim_end_matches(';')
        .trim()
        .parse()
        .map_err(|_| FormatError::Text { line: 1, reason: format!("bad count line {header:?}") })?;
    let mut lineno = 1;
    for line in lines {
        lineno += 1;
        let line = line.trim_end_matches(';');
        let mut it = line.split_whitespace();
        let Some(count_str) = it.next() else { continue };
        let Ok(segments_declared) = count_str.parse::<u32>() else { continue };
        let body = it.collect::<Vec<_>>().join(" ");
        let mut points = Vec::new();
        for pair in body.split([';', '!']) {
            let pair = pair.trim();
            if pair.is_empty() {
                continue;
            }
            let (xs, ys) = pair
                .split_once(',')
                .ok_or(FormatError::Text { line: lineno, reason: format!("bad pair {pair:?}") })?;
            let x = xs
                .trim()
                .parse::<i32>()
                .map_err(|_| FormatError::Text { line: lineno, reason: format!("bad x {xs:?}") })?;
            let y = ys
                .trim()
                .parse::<i32>()
                .map_err(|_| FormatError::Text { line: lineno, reason: format!("bad y {ys:?}") })?;
            points.push([x, y]);
        }
        if points.len() >= 2 {
            if points.len() as u32 - 1 != segments_declared {
                log::warn!(
                    "plt line {lineno}: declares {segments_declared} segments, has {}",
                    points.len() - 1
                );
            }
            doc.polylines.push(GroundPolyline { points, segments_declared });
        }
    }
    if (doc.polylines.len() as u32) < declared {
        log::warn!("plt: header declares {declared} polylines, {} parsed", doc.polylines.len());
    }
    Ok(doc)
}

/// Interpolated surface y at x across all polylines, restricted to
/// segments whose y stays within `tol` of `want_y` (ground-following while
/// walking). Returns the nearest such surface.
pub fn surface_at(doc: &GroundDoc, x: i32, want_y: i32, tol: i32) -> Option<i32> {
    let mut best: Option<i32> = None;
    for pl in &doc.polylines {
        for w in pl.points.windows(2) {
            let [x0, y0] = w[0];
            let [x1, y1] = w[1];
            if x1 == x0 || x < x0.min(x1) || x > x0.max(x1) {
                continue;
            }
            let y = y0 + (y1 - y0) * (x - x0) / (x1 - x0);
            if (y - want_y).abs() <= tol {
                best = Some(best.map_or(y, |b: i32| b.min(y)));
            }
        }
    }
    best
}

/// First surface strictly at/below `from_y` under column `x` (falling);
/// returns the highest candidate reached first.
pub fn first_below(doc: &GroundDoc, x: i32, from_y: i32) -> Option<i32> {
    let mut best: Option<i32> = None;
    for pl in &doc.polylines {
        for w in pl.points.windows(2) {
            let [x0, y0] = w[0];
            let [x1, y1] = w[1];
            if x1 == x0 || x < x0.min(x1) || x > x0.max(x1) {
                continue;
            }
            let y = y0 + (y1 - y0) * (x - x0) / (x1 - x0);
            if y >= from_y {
                best = Some(best.map_or(y, |b: i32| b.min(y)));
            }
        }
    }
    best
}
