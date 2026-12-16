//! Water's rows: the dive track between rings, its edges, the fish
//! leap's stretch and the surface frames it does not touch, the
//! splash that stays at the water while the body rises, and a
//! column of water tiled from its own repeat at any scroll.

use super::*;

/// A water-line track's test frame: a ring row (`water_line=Some`) or a
/// frame with no ring (`None`), `frame_height` tall, its art filling its
/// cell — the shape `build_water_tracks` reads off a swimmer's sheet.
fn wf(water_line: Option<i32>, frame_height: u32) -> ll_format::manifest::SpriteFrame {
    ll_format::manifest::SpriteFrame {
        left: 0,
        top: 0,
        width: 10,
        height: frame_height,
        ink: None,
        anchor: ll_format::manifest::PointI32 { left: 5, top: frame_height as i32 },
        source_anchor: ll_format::manifest::PointI32 { left: 5, top: 5 },
        water_line,
    }
}

#[test]
fn water_track_interpolates_the_dive_between_rings() {
    // Ring at 93, a ring-less dive segment (the art has no water
    // there), then a ring at 15: the dive gets a virtual water
    // line that steps smoothly from one real ring to the next.
    let frames = vec![wf(Some(93), 100), wf(None, 16), wf(None, 20), wf(Some(15), 22)];
    assert_eq!(water_track(&frames), vec![93, 67, 41, 15]);
}

#[test]
fn water_track_holds_edges_and_falls_back_to_feet() {
    let frames = vec![wf(None, 10), wf(Some(20), 22), wf(None, 12)];
    assert_eq!(water_track(&frames), vec![20, 20, 20], "no interpolation past the ends");
    let dry = vec![wf(None, 13), wf(None, 20)];
    assert_eq!(water_track(&dry), vec![12, 19], "no rings at all: foot lines");
}

/// The taller leap the player asked for (2026-12-01: "fishes should
/// jumb bit higher") is a stretch of the art's OWN rise, not a new
/// animation: the lift is a fraction of the frame's ring row, so the
/// top of each of the level's two leaps gains over twenty px while the
/// frames that hold the fish at the surface — most of its loop — are
/// not moved at all.
#[test]
fn the_fish_leap_is_stretched_and_the_frames_at_the_surface_are_not() {
    let manifest = zaria();
    let mut sheets = 0;
    for object in manifest.objects.iter().filter(|object| creatures::is_swimmer(object)) {
        for anim in &object.anims {
            let Some(sheet) = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet) else {
                continue;
            };
            let track = water_track(&sheet.frames);
            let rest = *track.iter().min().expect("a swimmer sits at the surface");
            let apex = *track.iter().max().expect("a swimmer leaps");
            assert!(
                swimmer_lift_px(rest, Tunables::default().swimmer_leap_stretch) <= 2.5,
                "{}: the fish at its own surface (ring {rest}) must not move",
                sheet.name
            );
            assert!(
                (swimmer_lift_px(apex, Tunables::default().swimmer_leap_stretch) - apex as f32 * SWIMMER_LEAP_STRETCH)
                    .abs()
                    < 0.01,
                "{}: the top of its leap (ring {apex}) is stretched by the constant",
                sheet.name
            );
            assert!(
                swimmer_lift_px(apex, Tunables::default().swimmer_leap_stretch) >= 20.0,
                "{}: a {} px leap must visibly gain height, not {:.1}",
                sheet.name,
                apex,
                swimmer_lift_px(apex, Tunables::default().swimmer_leap_stretch)
            );
            sheets += 1;
        }
    }
    assert!(sheets >= 2, "both of the level's fish are checked");
    assert_eq!(
        swimmer_lift_px(0, Tunables::default().swimmer_leap_stretch),
        0.0,
        "a frame with no rise above the line lifts nothing"
    );
    assert_eq!(
        swimmer_lift_px(-4, Tunables::default().swimmer_leap_stretch),
        0.0,
        "and one drawn below it lifts nothing"
    );
}

/// And the taller leap must not lift the water with it (the user,
/// same day, on the first version of this: "with fish high water
/// discharge point is above water"). The ring row IS the surface —
/// the splash the artist painted at it, the very ellipse the cook read
/// as `water_line` — so the frame is split there: everything above the
/// row rises with the leap, the row and what it paints stay exactly
/// where the placement put them.
#[test]
fn the_fish_s_own_splash_stays_at_the_water_while_its_body_rises() {
    let frame = wf(Some(94), 100);
    let parts = swimmer_parts(&frame, 94, 10.0, 680.0, Tunables::default().swimmer_leap_stretch);
    assert_eq!(parts.len(), 2, "the body and the surface are drawn apart");
    assert_eq!(parts[0].src, [0, 0, 10, 94], "the body is the rows above the ring");
    assert!(
        (parts[0].foot_line - (680.0 - 94.0 * SWIMMER_LEAP_STRETCH)).abs() < 0.01,
        "and it is lifted with the leap: {}",
        parts[0].foot_line
    );
    assert_eq!(parts[1].src, [0, 94, 10, 6], "the surface is the ring row and below it");
    assert_eq!(parts[1].anchor, [5, 0], "placed by its own top row, the ring itself");
    assert_eq!(parts[1].foot_line, 680.0, "and that row never moves");

    // A frame at the surface has nothing above the line to lift, and
    // a frame whose ring is at its foot is all body: the split keeps
    // every one of its rows exactly once.
    let flat = swimmer_parts(&wf(Some(0), 13), 0, 0.0, 680.0, Tunables::default().swimmer_leap_stretch);
    assert_eq!(flat.len(), 1, "nothing above the line to lift");
    assert_eq!(flat[0].src, [0, 0, 10, 13], "the whole frame at the line");
    assert_eq!(flat[0].foot_line, 680.0, "and the surface never moves");
    let deep = swimmer_parts(&wf(None, 13), 20, 0.0, 680.0, Tunables::default().swimmer_leap_stretch);
    assert_eq!(deep.len(), 1, "a ring past the foot: no surface slice to leave");
    assert_eq!(deep[0].src, [0, 0, 10, 13], "such a frame is drawn as one piece");
    assert_eq!(deep[0].anchor, [5, 20], "pinned by the virtual ring, as it always was");
    assert!(
        (deep[0].foot_line - (680.0 - 20.0 * SWIMMER_LEAP_STRETCH)).abs() < 0.01,
        "and lifted by the rise that ring stands at, not by its own height: {}",
        deep[0].foot_line
    );

    // Over the level's own fish: every row of every frame is still
    // drawn exactly once, and the row that paints the surface stays
    // on the water in every one of its frames.
    let manifest = zaria();
    let mut ringed = 0;
    for object in manifest.objects.iter().filter(|object| creatures::is_swimmer(object)) {
        for anim in &object.anims {
            let Some(sheet) = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet) else {
                continue;
            };
            let track = water_track(&sheet.frames);
            for (frame_index, frame) in sheet.frames.iter().enumerate() {
                let parts =
                    swimmer_parts(frame, track[frame_index], 0.0, 680.0, Tunables::default().swimmer_leap_stretch);
                let mut rows: Vec<(u32, u32)> = parts.iter().map(|part| (part.src[1], part.src[3])).collect();
                rows.sort();
                let mut at = frame.top;
                for (start, len) in rows {
                    assert_eq!(start, at, "{} frame {frame_index}: rows tiled once, no gap", sheet.name);
                    at += len;
                }
                assert_eq!(at, frame.top + frame.height, "{} frame {frame_index}: every row drawn once", sheet.name);
                if frame.water_line == Some(track[frame_index]) && track[frame_index] < frame.height as i32 {
                    assert!(
                        parts.iter().any(|part| part.src[1] == frame.top + frame.water_line.unwrap() as u32
                            && part.anchor[1] == 0
                            && part.foot_line == 680.0),
                        "{} frame {frame_index}: its own surface row must not move",
                        sheet.name
                    );
                    ringed += 1;
                }
            }
        }
    }
    assert!(ringed >= 20, "the frames that paint the surface are checked: {ringed}");
}

#[test]
fn a_column_of_water_is_tiled_from_its_own_repeat_at_any_scroll() {
    // The authored STRUMIEN strip and the repeat its art actually
    // repeats at (measured from the sheet; mechanics names it).
    const STRIP_HEIGHT: u32 = 349;
    const REPEAT_PX: u32 = 27;
    assert_eq!(mechanics::COLUMN_PATTERN_PX, REPEAT_PX);
    assert_eq!(mechanics::COLUMN_SPEED_PX_PER_S, REPEAT_PX as f32 * 6.0);

    for scroll in [0.0f32, 0.4, 1.0, 37.7, 348.9, 349.0, 1_000.3, -25.0] {
        let mut pieces = column_pieces(STRIP_HEIGHT, REPEAT_PX, scroll);
        pieces.sort_by(|first_piece, second_piece| first_piece.2.total_cmp(&second_piece.2));
        let mut at = 0.0f32;
        for (row, rows, dy) in pieces {
            assert!((dy - at).abs() < 0.001, "scroll {scroll}: the column is left open at y={at}..{dy}");
            assert!(
                row + rows <= REPEAT_PX,
                "scroll {scroll}: source rows {row}..{} leave the strip's repeat",
                row + rows
            );
            at = dy + rows as f32;
        }
        assert!(
            (at - STRIP_HEIGHT as f32).abs() < 0.001,
            "scroll {scroll}: the column is not covered (stopped at {at})"
        );
    }

    // A whole repeat of scroll is the same picture: the wrap happens
    // at the distance the art repeats at, so it cannot show.
    assert_eq!(column_pieces(STRIP_HEIGHT, REPEAT_PX, REPEAT_PX as f32), column_pieces(STRIP_HEIGHT, REPEAT_PX, 0.0));
    assert_eq!(
        column_pieces(STRIP_HEIGHT, REPEAT_PX, 1_000.3),
        column_pieces(STRIP_HEIGHT, REPEAT_PX, 1_000.3 - 37.0 * REPEAT_PX as f32)
    );
    // The water runs DOWN the column: one more pixel of scroll
    // shows, at every height, the row of the repeat that was one
    // pixel ABOVE that height before.
    let at0 = column_pieces(STRIP_HEIGHT, REPEAT_PX, 0.0);
    assert_eq!(column_row_at(&at0, 0), 0, "no scroll draws the repeat from its top");
    for height in [1u32, 7, 26, 27, 100, STRIP_HEIGHT - 1] {
        let scrolled = column_pieces(STRIP_HEIGHT, REPEAT_PX, 1.0);
        assert_eq!(
            column_row_at(&scrolled, height),
            column_row_at(&at0, height - 1),
            "scroll +1 must carry the pattern down to y={height}, not up"
        );
    }
    // A frame shorter than the repeat still draws its whole box.
    let short = column_pieces(4, REPEAT_PX, 13.0);
    assert_eq!(short.iter().map(|piece| piece.1).sum::<u32>(), 4);
}

/// Which row of the strip's repeat a column tiling shows at height
/// `height` inside the column's box.
fn column_row_at(pieces: &[(u32, u32, f32)], height: u32) -> u32 {
    pieces
        .iter()
        .find(|(_, rows, top)| *top as u32 <= height && height < *top as u32 + *rows)
        .map(|(row, ..)| *row)
        .expect("the column is drawn at every height")
}
