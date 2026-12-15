//! The level's own ground records: the point, rect and scroll text
//! the DES carries, the level's extent, placement lists, regions,
//! walls and ceilings — parsed and baked exactly as written.

use crate::cook::{CookError, decode_text, find_record, payload};
use crate::manifest::{Blockade, Ceiling, PointI32, Region, SizeU32};
use crate::objects;
use ll_format::llrs::Container;
use ll_format::{blk, des, suf};

use super::locate::fmt_err;

pub(super) fn parse_point(text: &str) -> Option<PointI32> {
    let (left, top) = text.trim().split_once(',')?;
    Some(PointI32 { left: left.trim().parse().ok()?, top: top.trim().parse().ok()? })
}

/// How far the world goes — the extent the level's OWN records state.
/// ENGINE LAW (2026-12-06, the RAN.01 census answer 2, opening the
/// answer the ENA.03 census answer 1 confirmed): a painted backdrop is
/// what the view draws, never how far the level is. `back_rect=` IS the
/// statement — the rectangle the backdrop covers in world coordinates —
/// and RAN.01 states `back_rect=0,0,28800,400` over a `plan1.pcm`
/// picture 3200 wide: one tile of a nine-tile level. Where a level
/// states one, its walkable records extend it (the `platformy`
/// polylines and the `blokady` faces are the farthest things it says
/// you can stand against); where it states none, the backdrop it was
/// painted on stays the extent — the law ZARIA.01 and ZARIA.02 were
/// accepted under, and the reading that keeps their out-of-world catch
/// lines (`ZARIA_A.PLT` line 46, a floor at y=1500 to x=3000, and
/// `ZARIA_B.PLT` line 25, ending 49 px past a 2240-wide backdrop)
/// outside their worlds, because nothing there states them. The
/// farthest coordinate any of those records name wins, and the
/// `main_back` picture is always a floor: no record cuts a world below
/// what is drawn on it. A `back_rect=` that is present and unreadable
/// is said out loud and treated as no statement — the same safe reading
/// `speed=` takes.
///
/// A wall answers its FACE only, never its length: the depth of a world
/// is what it paints and where its ground line runs, and the catch row
/// (`level.death_line`) is what lives below that. Measured over the
/// twelve staged level trees the same day — the lengths run under the
/// floor everywhere (`RAN.BLK`'s left face is authored `0,450` over a
/// 400-tall level, ENA.03's two faces run 1000 deep under a 574 one,
/// KADMAR.07's to 770 and KARA.07's to 1005), so taking them would
/// silently deepen four accepted worlds and move the row that catches
/// what falls.
pub(super) fn the_levels_own_extent(
    level_des: &des::LevelDes,
    painted: SizeU32,
    ground: &[Vec<PointI32>],
    walls: &[Blockade],
) -> SizeU32 {
    let Some(rect) = level_des.get("back_rect").filter(|rect| !rect.trim().is_empty()) else {
        return painted;
    };
    let Some((right, bottom)) = parse_rect(rect) else {
        log::warn!("{rect} states no readable extent: the level keeps the backdrop it was painted on");
        return painted;
    };
    let mut width = painted.width.max(right);
    let mut height = painted.height.max(bottom);
    for point in ground.iter().flatten() {
        width = width.max(point.left.max(0) as u32);
        height = height.max(point.top.max(0) as u32);
    }
    for wall in walls {
        width = width.max(wall.left.max(0) as u32);
    }
    SizeU32 { width, height }
}

/// A descriptor rectangle `left,top,right,bottom` — `back_rect=` and the
/// other `.DES` boxes are written this way — as the far coordinates it
/// states. Negative ones hold no edge, so they read as 0.
pub(super) fn parse_rect(text: &str) -> Option<(u32, u32)> {
    let mut numbers = text.split(',').map(|value| value.trim().parse::<i64>());
    let (Some(_left), Some(_top), Some(right), Some(bottom)) =
        (numbers.next()?.ok(), numbers.next()?.ok(), numbers.next()?.ok(), numbers.next()?.ok())
    else {
        return None;
    };
    Some((right.max(0) as u32, bottom.max(0) as u32))
}

/// The level's authored backdrop scroll speeds: LEVELDES `speed=` holds
/// one `x,y` percent per `tlo` layer, `;`-separated and in the same
/// order (`39,40;85,66;100,100` for ZARIA.01 — the far layer creeps,
/// the middle layer drifts sideways faster than up, and the main
/// backdrop moves with the world). Percent of the world's own pace;
/// a missing or broken entry scrolls at 100, the safe reading.
pub(super) fn parse_scroll(text: &str) -> Vec<[u32; 2]> {
    text.split(';')
        .map(|pair| pair.trim())
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let nums: Vec<u32> = pair.split(',').map(|value| value.trim().parse::<u32>().unwrap_or(100)).collect();
            match nums.as_slice() {
                // One number means both axes; none means the world's pace.
                [x] => [*x, *x],
                [x, y, ..] => [*x, *y],
                _ => [100, 100],
            }
        })
        .collect()
}

/// The text of every object-placement list the level's DES names
/// (`animacje=`, `zwierzaki=`, `ani_plat=`), in the order the DES names
/// them, each with the CELL it is: its position in that key's comma
/// list, counting the `none` placeholders as cells. Both the placements
/// and the region lines live in these records.
///
/// The cell number is not cosmetic: it is what says which parallax
/// plane the cell's objects ride (`plane_for_cell`, the level's own
/// `plany=` line). A list that is one bare `none` is the game's own
/// "nothing here" keyword and has no cells at all.
pub(super) fn placement_list_texts(
    etapy_hd: &Container<'_>,
    level: &str,
    level_des: &des::LevelDes,
) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for key in ["animacje", "zwierzaki", "ani_plat"] {
        let list = level_des.get(key).unwrap_or("").trim().to_owned();
        if list.is_empty() || list.eq_ignore_ascii_case("none") {
            continue;
        }
        for (cell, list_name) in list.split(',').map(str::trim).enumerate() {
            if list_name.is_empty() || list_name.eq_ignore_ascii_case("none") {
                continue; // a cell the level leaves empty still counts
            }
            let Ok(rec) = find_record(etapy_hd, level, list_name) else {
                continue; // list not present for this level
            };
            match payload(etapy_hd, &rec) {
                Ok(payload) => out.push((cell, decode_text(payload))),
                Err(cause) => log::warn!("{key} cell {cell} ({list_name}) for {level}: {cause}"),
            }
        }
    }
    out
}

/// Which `tlo` layer a placement cell rides, from the level's
/// `plany=` line: one `|`-separated spec per layer, in `tlo` order,
/// read as a program where each `A` in order names the next cell of
/// every placement key. The cell rides the number of `|` before its
/// `A`; when the `A`s run out it rides the last layer. That is how the
/// level itself says the background snake in `ANI3.DES` (cell 0 of
/// ZARIA.01's `animacje=`) belongs to the mid plan, while the animals
/// in `ZWIERZ1.DES` belong to the world.
pub(super) fn plane_for_cell(plany: &str, cell: usize) -> usize {
    let mut pipes = 0usize;
    let mut seen = 0usize;
    for ch in plany.chars() {
        match ch {
            '|' => pipes += 1,
            'A' => {
                if seen == cell {
                    return pipes;
                }
                seen += 1;
            }
            _ => {}
        }
    }
    pipes
}

/// Carry the level's region lines (`DRECT,…`) into the manifest, token
/// and coordinates verbatim. ZARIA.01's is the box its lion scripts put
/// every state on — walk, jump, fall — as the entry condition
/// `AC_DRECT`, i.e. "the water": the authored dive starts when the
/// ground query FAILS inside it, so no water physics is involved.
pub(super) fn bake_regions(etapy_hd: &Container<'_>, level: &str, level_des: &des::LevelDes) -> Vec<Region> {
    let mut out = Vec::new();
    for (_, text) in placement_list_texts(etapy_hd, level, level_des) {
        for region in objects::parse_regions(&text) {
            out.push(Region { kind: region.kind, rect: region.rect });
        }
    }
    out
}

/// The walls of the file the level's `blokady=` entry names, records
/// verbatim. Resolved through the same level block as `platformy=`, which
/// is how the original resolves it too.
pub(super) fn bake_walls(
    etapy_hd: &Container<'_>,
    level: &str,
    level_des: &des::LevelDes,
) -> Result<Vec<Blockade>, CookError> {
    let Some(name) = level_des.get("blokady") else {
        return Ok(Vec::new());
    };
    let Ok(rec) = find_record(etapy_hd, level, name) else {
        log::warn!("blokady {name} not found for {level}: no authored walls");
        return Ok(Vec::new());
    };
    let text = decode_text(payload(etapy_hd, &rec)?);
    let walls = blk::parse(&text).map_err(fmt_err("blokady"))?;
    Ok(walls
        .into_iter()
        .map(|blockade| Blockade { left: blockade.face, top: blockade.top, length: blockade.length })
        .collect())
}

/// The ceilings of the file the level's `sufity=` entry names, records
/// verbatim. The levels that name `none.des` name a real record — the
/// number 0 — and carry nothing; only a name the block does not hold
/// says so at warn, as every record-not-found fallback does.
pub(super) fn bake_ceilings(
    etapy_hd: &Container<'_>,
    level: &str,
    level_des: &des::LevelDes,
) -> Result<Vec<Ceiling>, CookError> {
    let Some(name) = level_des.get("sufity") else {
        return Ok(Vec::new());
    };
    let Ok(rec) = find_record(etapy_hd, level, name) else {
        log::warn!("sufity {name} not found for {level}: no authored ceilings");
        return Ok(Vec::new());
    };
    let text = decode_text(payload(etapy_hd, &rec)?);
    let ceilings = suf::parse(&text).map_err(fmt_err("sufity"))?;
    Ok(ceilings.into_iter().map(|roof| Ceiling { left: roof.left, top: roof.top, width: roof.width }).collect())
}
