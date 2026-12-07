//! Parser for the level's object-placement lists (the `animacje=`,
//! `zwierzaki=`, `ani_plat=` records from the level DES).
//!
//! Line grammar observed in ZARIA/KADMAR level data:
//!
//! - First non-empty line: entry count (ignored; we parse what is there).
//! - `<TYPE>,dummy|<art>.ani,<script>.mov,x,y[,extra]` — a movable object
//!   (creature/mechanism); its states live in `<script>.mov`. One
//!   exception, same shape as the `.SEQ` one below: such a line written
//!   at (0,0) directly after a bounded walker's own property lines is a
//!   body that walker CARRIES — ZARIA.01 ends both its bird records with
//!   `POCISK,jajo.ani,jajo.mov,0,0`, the egg-throw of the class the level
//!   also hangs on its trees. Its numbers are an offset from the animal.
//! - `<TYPE>,<art>.seq,x,y` — a static picture placed at x,y: `PICT`
//!   (backdrop planes `plan4..6`, foliage `lisc*`, …) and the members
//!   of an expanded group (`GRABOBJ,kijek.seq,0,0`) use this form.
//!   One exception, read from the shape of the list: such a line written
//!   directly after another entry's OWN property lines, that entry being
//!   a bounded walker (`bounds=`/`scope=`), is that entry's picture at an
//!   OFFSET from it — ZARIA.01 ends the rhino's record
//!   `…scope=40,150 energy=60` and then writes `PICT,panc.seq,20,29`.
//!   Read as a placement it sits at the map's top-left corner. See
//!   [`Placement::attached_to`].
//! - `<TOKEN>,x,y,<stem>.grp` — a GROUP HEADER: the `.grp` record (the
//!   ANIMACJE leaf table named by TOKEN) is itself a placement list
//!   whose entries are offsets from the header position. Any token can
//!   head a group (the reference build counts GRUPA, GRABG, SKOCZNIE,
//!   ZWODOSPD, GRUPA2 in the shipped levels). This is how the original
//!   places the pickables (ZARIA.01: the stick at 190,210, the
//!   pickaxe at 2113,350) and its three waterfalls
//!   (`ZWODOSPD,992,610,wodospad.grp`: a painted column, the flowing
//!   strip over it, and the splash at its foot). The cooker expands
//!   them.
//! - A lone identifier token on its own line — `GEN_RAN` in RAN.01's
//!   `ptaki.des`, `TRASA`/`KTRASA`/`TUNTRAS` in ENA2/KARA.07/TUNGA.11
//!   — heads a generated GROUP BLOCK: its `key=value` and path lines
//!   run to the one entry line below them and belong to THAT entry,
//!   never to whatever sits above the header. The block's
//!   `x_start`/`x_end` are that entry's patrol strip, stated as its
//!   `bounds` property, unless the entry authored its own. RAN.01
//!   (census answer 4, 2026-12-06) is the record that put this here.
//! - Property lines (`damage=20`), movement-parameter lines (`1 33,-3`)
//!   and blank lines are not placements and are skipped.
//! - `<TOKEN>,x1,y1;x2,y2` — a REGION: an axis-aligned box in world
//!   pixels, standing on its own between the placements. Read by
//!   [`parse_regions`] instead; 25 of them exist in the shipped set and
//!   every one is inside an `ANI*.DES` list: ZARIA.01 carries
//!   `DRECT,988,645;1340,750` (the water), `RECT,…` and `KILOF_PL,…`,
//!   other levels carry `DRECT2` (8), `DRAB` (7, with 7 ladder
//!   placements in the same level), `ZONE`, `KRY`, `BICZRECT`. The
//!   cooker reads none of them: what a box means belongs to its token.
//! - One exception: a line of the form `<flag> x1,y1;x2,y2[ …]` right
//!   below a placement is its AUTHORED collision polyline, offsets from
//!   the placement position (PALMA crowns, KATAPULT bases …). It is
//!   attached to the placement as the `collide` property, verbatim.

/// One placed object instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    /// Source kind token: KAMIEN, PALMA, PICT, LICHA, ... Also names the
    /// ANIMACJE leaf table holding the object's art.
    pub kind: String,
    /// Direct SEQ art (static PICT entries).
    pub seq_stem: Option<String>,
    /// Script whose first state selects the art (movable objects).
    pub mov: Option<String>,
    pub left: i32,
    pub top: i32,
    /// Per-entry property lines attached to this placement (bounds=,
    /// scope=, damage=, energy=), key and raw value verbatim.
    pub props: Vec<(String, String)>,
    /// For a group header: the `.grp` record naming its members
    /// (verbatim, e.g. "kij.grp", "wodospad.grp"). None for every
    /// other line.
    pub group: Option<String>,
    /// Parameters written after the coordinates, kept verbatim. 4 of
    /// the 2188 shipped entries carry any: ZARIA.01's three `KAMIEN`
    /// lines each name one number (`kamien1.mov,1360,250,1308`),
    /// KADMAR.07's palm five. What they mean is per kind; the cooker
    /// reads none of them.
    pub params: Vec<i32>,
    /// Set by the cooker on the members of an expanded group: the
    /// header's position. Members sharing it are one authored set.
    pub from_group: Option<(i32, i32)>,
    /// The picture this line was authored INSIDE: a `.SEQ` image written
    /// in another entry's own property block — ZARIA.01's rhino ends
    /// `…scope=40,150 energy=60` and then `PICT,panc.seq,20,29`. Its
    /// numbers are then an offset from that entry, not a world position:
    /// read as one, the rhino's armour sits at the map corner (20,29).
    /// The same holds for a scripted object line the block gives (0,0):
    /// ZARIA.01's two birds each end with `POCISK,jajo.ani,jajo.mov,0,0`,
    /// a body of the fruit class they carry rather than a fruit at the
    /// world corner. The value is the parent entry's own position; the
    /// reference build reads the first of these the same way ("the mat
    /// belongs under the rhino, not at the world corner", PR-95).
    pub attached_to: Option<(i32, i32)>,
    /// Set by the cooker on lines read from the level's LION descriptor
    /// — the fourth `lew=` field (RAN.01's `lewran.des`, the balloon he
    /// rides; the RAN.01 census answer 5). Nothing in a placement line
    /// says where its line came from; only the cook knows, and the
    /// engine asks who placed the balloon rather than guessing it from
    /// a shape a backdrop's balloon would answer too.
    pub lions_own: bool,
}

// One placement record, one pass, including the two offsets the
// record's own property block carries (docs/asset-pipeline.md, "Level
// descriptor reference"): a scoped object's numbers are an offset
// from its parent, and reading them apart from the fields that say so
// is the bug that put the rhino's armour at the map corner.
#[allow(clippy::too_many_lines)]
pub fn parse_placements(text: &str) -> Vec<Placement> {
    let mut out: Vec<Placement> = Vec::new();
    // Whether the line before this one was a property of the placement
    // above — the shape that says a `.SEQ` image below it belongs to
    // that object rather than to the world. See `Placement::attached_to`.
    let mut after_props = false;
    // An open generated-group block: the lone-token header opened it, and
    // its `x_start`/`x_end` answer for the ONE entry line below — that is
    // where RAN.01 authored its birds' patrol strips (the RAN.01 census,
    // answer 4). The block's other numbers (`time_no_move/time_relax/
    // time_rand/offset/direction`) are the generator's own words about
    // when its animals start moving, not the animal's walk law, and the
    // path lines of `TRASA`/`KTRASA` blocks stay polylines; only a stated
    // strip travels with the member.
    let mut open_group: Option<(Option<i32>, Option<i32>)> = None;
    // Where each group's strip must land: (member index, x_start, x_end).
    let mut group_strips: Vec<(usize, i32, i32)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.bytes().all(|byte| byte.is_ascii_digit()) {
            continue; // blank or the leading count line
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        // Inside an open block, property-shaped lines answer to the block.
        if let Some(block) = open_group.as_mut()
            && read_group_parameter(line, block)
        {
            continue;
        }
        // Property lines belong to the placement above them.
        if let Some((key, value)) = line.split_once('=')
            && is_ident(key)
            && let Some(last) = out.last_mut()
        {
            last.props.push((key.trim().to_lowercase(), value.trim().to_owned()));
            after_props = true;
            continue;
        }
        // Authored collision polylines belong to the placement above:
        // `1 18,40;80,40` (flag, then ≥2 `x,y` points joined by `;`).
        // A trailing space-separated group (`-6300,-1350`) is other
        // movement data, not part of the polyline — only the first
        // group is kept.
        if let Some(rest) = line.split_whitespace().nth(1)
            && line.bytes().next().is_some_and(|byte| byte.is_ascii_digit())
            && rest.contains(';')
            && points_ok(rest)
            && let Some(last) = out.last_mut()
        {
            last.props.push(("collide".to_owned(), rest.to_owned()));
            after_props = true;
            continue;
        }
        // Parameter/rect lines are not placements.
        if line.contains('=')
            || fields.first().is_some_and(|field| field.as_bytes().first().is_some_and(u8::is_ascii_digit))
        {
            continue;
        }
        let before = out.len();
        match fields.as_slice() {
            // <KIND>,<art>.seq,x,y — a static picture or a group member
            // (PICT planes, GRABOBJ tools…): art given directly, no script.
            [kind, art, across_field, line_field] if art.ends_with(".seq") => {
                if let (Ok(left), Ok(top)) = (across_field.parse(), line_field.parse()) {
                    // A `.SEQ` image authored inside a patrol actor's own
                    // record belongs to that actor: its two numbers are an
                    // OFFSET from it, not a world position. ZARIA.01 writes
                    // `NOSOROG,…,1700,600 / bounds=1680,1950 / scope=40,150
                    // / energy=60` and then `PICT,panc.seq,20,29` — read as
                    // a placement that picture sits at the map's top-left
                    // corner, which is why the rhino "stands on nothing"
                    // 1700 px away. An image that merely follows some other
                    // object's property line, that object not being a
                    // bounded walker, keeps its own authored position.
                    let (left, top, attached_to) = match (after_props, out.last()) {
                        (true, Some(previous)) if is_patrol_actor(previous) => {
                            (previous.left + left, previous.top + top, Some((previous.left, previous.top)))
                        }
                        _ => (left, top, None),
                    };
                    after_props = false;
                    out.push(Placement {
                        kind: (*kind).to_owned(),
                        seq_stem: Some(art[..art.len() - 4].to_lowercase()),
                        mov: None,
                        left,
                        top,
                        props: Vec::new(),
                        group: None,
                        params: Vec::new(),
                        from_group: None,
                        attached_to,
                        lions_own: false,
                    });
                }
            }
            // <TOKEN>,x,y,<stem>.grp — group header; expanded by the
            // cooker. Any token may head one.
            [kind, across_field, line_field, group_name] if group_name.ends_with(".grp") => {
                if let (Ok(left), Ok(top)) = (across_field.parse(), line_field.parse()) {
                    after_props = false;
                    out.push(Placement {
                        kind: (*kind).to_owned(),
                        seq_stem: None,
                        mov: None,
                        left,
                        top,
                        props: Vec::new(),
                        group: Some(group_name.to_lowercase()),
                        params: Vec::new(),
                        from_group: None,
                        attached_to: None,
                        lions_own: false,
                    });
                }
            }
            // TYPE,art.ani|dummy,script.mov,x,y[,extra...]
            [kind, _art, script, across_field, line_field, rest @ ..] if script.len() > 4 => {
                // Coordinates first, whatever follows them is kept as
                // written (KADMAR.07 writes `640,640  -37,-7 -1 100 0`:
                // the y field carries the first parameter after a space).
                let coord = |text: &str| text.split_whitespace().next().and_then(|number| number.parse().ok());
                if let (Some(left), Some(top)) = (coord(across_field), coord(line_field)) {
                    // The same ownership law one step further: an object
                    // line written at (0,0) INSIDE a bounded walker's own
                    // property block is not an object at the world corner
                    // — it is the thing that walker carries. ZARIA.01 ends
                    // both its bird records (`SEP,dummy,sep.mov,300,450 /
                    // damage=10 / bounds=290,440 / scope=40 / energy=40`)
                    // with `POCISK,jajo.ani,jajo.mov,0,0`: a body of the
                    // fruit class hanging on the animal, in the same shape
                    // the rhino's `PICT` line has below its own
                    // properties. The reference build counts these as a
                    // separate thing from the fruit its level places ("the
                    // 0,0 POCISK children", PR-544/OI-134); its two
                    // numbers are an offset from the animal, and here that
                    // offset is nothing: the animal carries it.
                    let (left, top, attached_to) = match (after_props, left, top, out.last()) {
                        (true, 0, 0, Some(previous)) if is_patrol_actor(previous) => {
                            (previous.left, previous.top, Some((previous.left, previous.top)))
                        }
                        _ => (left, top, None),
                    };
                    let mut after_line = line_field.split_whitespace();
                    after_line.next(); // the coordinate itself
                    let params = after_line
                        .chain(
                            rest.iter()
                                .flat_map(|field| field.split(|letter: char| letter == ',' || letter.is_whitespace())),
                        )
                        .filter_map(|part| part.trim().parse().ok())
                        .collect();
                    after_props = false;
                    out.push(Placement {
                        kind: (*kind).to_owned(),
                        seq_stem: None,
                        mov: Some(script.to_lowercase()),
                        left,
                        top,
                        props: Vec::new(),
                        group: None,
                        params,
                        from_group: None,
                        attached_to,
                        lions_own: false,
                    });
                }
            }
            // A lone identifier token is a generated-group header (see
            // the module's line grammar): what follows it runs to the
            // entry below, and answers for THAT entry.
            [token] if is_ident(token) => {
                open_group = Some((None, None));
                after_props = false;
            }
            _ => {}
        }
        // The entry line consumes the open block.
        if out.len() > before
            && let Some((Some(x_start), Some(x_end))) = open_group.take()
        {
            group_strips.push((out.len() - 1, x_start, x_end));
        }
    }
    place_the_patrols_the_groups_authored(&mut out, &group_strips);
    out
}

/// A bounded patrol actor: the entry carries the authored `bounds=` or
/// `scope=` of the enemy-placement grammar. This is what makes an image
/// below it the actor's own — see `Placement::attached_to`. Since the
/// eleventh word on RAN.01 (the boss stage, 2026-12-07) it also answers
/// for an entry that authored no bounds but an authored `time=` — a
/// duration its own script was meant to run: RAN.01's `SEP_RAN` ends
/// `…damage=20 time=50 / POCISK,jajo.ani,jajo.mov,0,0`, the same shape
/// the bounded birds above author, only scripted instead of bounded.
/// Measured across every record this repository carries: of the nine
/// classes that author such children, the six that author no bounds all
/// author `damage=`, and only `SEP_RAN` authors a `time=` — the other
/// `time=` holders (`KLODA`) author no child at all, so this widens the
/// attach for that one bird and no other.
fn is_patrol_actor(placement: &Placement) -> bool {
    placement.props.iter().any(|(key, _)| key == "bounds" || key == "scope" || key == "time")
}

/// True when the line is a property of the OPEN group block: its
/// `x_start`/`x_end` answer through to the member below, and what the
/// block says otherwise — the generator's start-up numbers
/// (`time_no_move/time_relax/time_rand/offset/direction`) and the path
/// words of an ENA2 `TRASA` block (`f=`) — is read and stays here.
fn read_group_parameter(line: &str, block: &mut (Option<i32>, Option<i32>)) -> bool {
    let Some((key, value)) = line.split_once('=') else {
        return false;
    };
    if !is_ident(key) {
        return false;
    }
    match key.trim() {
        "x_start" => block.0 = value.trim().parse().ok(),
        "x_end" => block.1 = value.trim().parse().ok(),
        _ => {}
    }
    true
}

/// Give each generated group's authored patrol strip to its member —
/// unless the member wrote a `bounds=` of its own, which outranks the
/// block's, as an entry's own words always do.
fn place_the_patrols_the_groups_authored(placements: &mut [Placement], strips: &[(usize, i32, i32)]) {
    for (member, x_start, x_end) in strips {
        let placed = &mut placements[*member];
        if !placed.props.iter().any(|(key, _)| key == "bounds") {
            placed.props.push(("bounds".to_owned(), format!("{x_start},{x_end}")));
        }
    }
}

/// One authored region line: `<TOKEN>,x1,y1;x2,y2`, an axis-aligned box
/// in ABSOLUTE world pixels (unlike group members, these are not
/// offsets). Kept verbatim, token and all — the meaning is per token,
/// and the cooker claims none of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    /// Source token: DRECT, RECT, KILOF_PL, DRECT2, DRAB, ZONE, KRY,
    /// BICZRECT.
    pub kind: String,
    /// The two corners as written (x1, y1, x2, y2), y down.
    pub rect: [i32; 4],
}

/// Region lines of a placement list. Deliberately separate from
/// [`parse_placements`]: a region is not an object, and reading them
/// through the placement grammar would turn `DRECT` into a kind with a
/// coordinate in its art field.
pub fn parse_regions(text: &str) -> Vec<Region> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let Some((kind, rest)) = line.split_once(',') else {
            continue;
        };
        if !is_ident(kind) || !kind.as_bytes().first().is_some_and(|byte| byte.is_ascii_alphabetic()) {
            continue; // placements, polylines, parameter and count lines
        }
        let mut points = rest.split(';');
        let (Some(first_point), Some(second_point), None) = (points.next(), points.next(), points.next()) else {
            continue; // not exactly two points
        };
        let (Some((left, top)), Some((right, bottom))) = (split_point(first_point), split_point(second_point)) else {
            continue;
        };
        out.push(Region { kind: kind.to_owned(), rect: [left, top, right, bottom] });
    }
    out
}

fn is_ident(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '_')
}

/// True if `text` is two or more `x,y` integer points joined by `;`.
/// The authored records end the polyline with a trailing `;` as often
/// as not — `ANIPL2.DES` writes every plant's grow-shape that way,
/// `2 0,0;45,-1;105,30;` (found 2026-12-03, when ZARIA.02's JBRANCH
/// polylines read as no collision at all) — so one trailing empty
/// field is the line's own terminator, not a broken point.
fn points_ok(text: &str) -> bool {
    let body = text.strip_suffix(';').unwrap_or(text);
    let mut points = body.split(';');
    let first_ok = points.next().is_some_and(|point| split_point(point).is_some());
    first_ok && points.all(|point| split_point(point).is_some()) && body.contains(';')
}

/// One `x,y` integer point, if `text` is exactly that.
fn split_point(text: &str) -> Option<(i32, i32)> {
    let (across, line) = text.split_once(',')?;
    Some((across.parse().ok()?, line.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RAN.01's `ptaki.des` shape (docs/roadmap/v0.3-0.9.md §CENSUS,
    /// RAN.01, answer 4): the level's five generated birds each sit
    /// under a lone-token group header — `GEN_RAN` — whose parameter
    /// block authors the patrol strip ONCE, before the entry line it
    /// belongs to. The block's `x_start`/`x_end` ARE the member's
    /// `bounds=`; what stays with the generator are its own spawn
    /// numbers (`time_no_move/time_relax/time_rand/offset/direction`:
    /// when and how the group's animals start moving, not the walk law
    /// of the one animal). An entry written after a block — this file's
    /// vulture — belongs to no group.
    #[test]
    fn the_patrol_a_group_authors_is_its_member_s_bounds() {
        let src = "2\n\
            GEN_RAN\n\
            x_start=16200\n\
            x_end=28600\n\
            time_no_move=8000000\n\
            time_relax=200\n\
            time_rand=10\n\
            offset=0\n\
            direction=1\n\
            GPTAK_RA,dummy,orzel.mov,200,200\n\
            damage=15\n\
            attack_dist=150\n\
            SEP_RAN,dummy,sep_old.mov,14800,230\n\
            damage=20\n\
            time=50\n";
        let placements = parse_placements(src);
        assert_eq!(placements.len(), 2, "{placements:?}");
        let bird = &placements[0];
        let bounds = bird.props.iter().filter(|(key, _)| key == "bounds").collect::<Vec<_>>();
        assert_eq!(bounds.len(), 1, "the strip the group authored, once");
        assert_eq!(bounds[0].1, "16200,28600", "the group's own numbers, as the member's bounds");
        for key in ["x_start", "x_end", "time_no_move", "time_relax", "time_rand", "offset", "direction"] {
            assert!(
                !bird.props.iter().any(|(k, _)| k == key),
                "{key} is the generator's word, not the animal's property"
            );
        }
        assert!(
            bird.props.iter().any(|(k, v)| k == "damage" && v == "15"),
            "what the entry writes itself stays its own"
        );
        assert_eq!(
            placements[1].props.iter().filter(|(key, _)| key == "bounds").count(),
            0,
            "an entry after the block belongs to no group — RAN.01's vulture authored no box at all"
        );
        assert_eq!(
            placements[1].props.iter().filter(|(key, _)| key == "time").count(),
            1,
            "and its own property lines are still its own"
        );
    }

    /// A group's numbers never answer for the entry ABOVE the header:
    /// ENA2's `TRASA` blocks and KARA.07's `KTRASA` ones sit between
    /// their members, and this parser used to attach what followed the
    /// header to the previous placement. A path block carries no patrol
    /// strip, so it bounds nothing.
    #[test]
    fn a_group_block_answers_its_member_and_never_the_entry_above() {
        let src = "2\n\
            EBECZKA,dummy,beczk_lf.mov,1332,553\n\
            damage=5\n\
            TRASA\n\
            f=0,-1800\n\
            7 678,722;697,720;709,714;\n\
            EBECZKA,dummy,beczk_rt.mov,0,0\n\
            damage=6\n";
        let placements = parse_placements(src);
        assert_eq!(placements.len(), 2, "{placements:?}");
        assert!(
            !placements[0].props.iter().any(|(key, _)| key == "f"),
            "the path word belongs to the block, not to the entry above it"
        );
        assert!(placements[0].props.iter().any(|(k, v)| k == "damage" && v == "5"), "its own properties stay");
        assert_eq!(
            placements[0].props.iter().filter(|(key, _)| key == "bounds").count(),
            0,
            "a path block authors no patrol strip"
        );
        assert!(placements[1].props.iter().any(|(k, v)| k == "damage" && v == "6"));
    }

    /// ZARIA.01's rhino record, and TUNGA's shape of the same accident:
    /// an image written below an object's properties is that object's own
    /// only when the object is a bounded walker. See `Placement::attached_to`.
    #[test]
    fn an_image_inside_a_walker_s_own_record_is_that_walker_s() {
        let src = "2\n\
            NOSOROG,dummy,nos.mov,1700,600\n\
            damage=10\n\
            bounds=1680,1950\n\
            scope=40,150\n\
            energy=60\n\
            PICT,panc.seq,20,29\n\
            \n\
            XCHG,dummy,xchg.mov,400,500\n\
            xchg=5,2\n\
            TABLICA,inna.seq,70,480\n";
        let placements = parse_placements(src);
        assert_eq!(placements.len(), 4, "{placements:?}");
        let armour = &placements[1];
        assert_eq!(armour.kind, "PICT");
        assert_eq!(armour.attached_to, Some((1700, 600)));
        assert_eq!((armour.left, armour.top), (1720, 629), "parent + authored offset");
        let sign = placements.last().expect("the sign is placed");
        assert_eq!(sign.kind, "TABLICA");
        assert_eq!(sign.attached_to, None, "its own object is not a walker");
        assert_eq!((sign.left, sign.top), (70, 480), "so its own authored place");
    }

    /// ZARIA.01's bird record from `ZWIERZ1.DES`, and the fruit lines
    /// from `ANI2.DES` next to it: an object line at (0,0) written inside
    /// a bounded walker's own property block belongs to that walker; a
    /// fruit the level places at a real position is placed there.
    #[test]
    fn an_object_line_at_the_origin_inside_a_walker_is_what_it_carries() {
        let src = "4\n\
            SEP2,dummy,sep2.mov,2120,200\n\
            damage=10\n\
            bounds=2060,2200\n\
            scope=200\n\
            energy=80\n\
            POCISK,jajo.ani,jajo.mov,0,0\n\
            \n\
            POCISK,dummy,kokos.mov,70,523\n\
            POCISK,kokos.ani,kokos.mov,85,532\n";
        let placements = parse_placements(src);
        assert_eq!(placements.len(), 4, "{placements:?}");
        let egg = &placements[1];
        assert_eq!(egg.kind, "POCISK");
        assert_eq!(egg.mov.as_deref(), Some("jajo.mov"), "the egg's own script");
        assert_eq!(egg.attached_to, Some((2120, 200)), "the SEP2's, not the world's");
        assert_eq!((egg.left, egg.top), (2120, 200), "carried at the animal that has it");
        for placed in &placements[2..] {
            assert_eq!(placed.attached_to, None, "a fruit the level places is placed");
        }
        assert_eq!((placements[2].left, placements[2].top), (70, 523));
        assert_eq!((placements[3].left, placements[3].top), (85, 532));
    }

    /// RAN.01's own bird record from the level's `ETAPY` block. It
    /// authors no `bounds=`/`scope=` — it authors `time=`, a duration
    /// its own script was meant to run — and ends with the same
    /// `POCISK,jajo.ani,jajo.mov,0,0` line the bounded birds do. That
    /// `time=` is enough to make the picture below it the actor's own
    /// (see `is_patrol_actor`): the egg is carried at the bird, not
    /// dropped at the world origin (the eleventh word on RAN.01, the
    /// boss stage, 2026-12-07 — "the vulture should take flight and drop
    /// bombs"). An entry that authors `time=` but no child (`KLODA`) is
    /// untouched: nothing is carried because nothing was written.
    #[test]
    fn a_scripted_actors_egg_is_carried_by_a_time_without_bounds() {
        let src = "1\n\
            SEP_RAN,dummy,sep_old.mov,14800,230\n\
            damage=20\n\
            time=50\n\
            POCISK,jajo.ani,jajo.mov,0,0\n";
        let placements = parse_placements(src);
        assert_eq!(placements.len(), 2, "{placements:?}");
        let egg = &placements[1];
        assert_eq!(egg.kind, "POCISK");
        assert_eq!(egg.attached_to, Some((14800, 230)), "the SEP_RAN's, authored time not bounds");
        assert_eq!((egg.left, egg.top), (14800, 230), "carried at the bird that has it");
    }

    #[test]
    fn parses_movables_picts_and_skips_noise() {
        let src = "10\n\
            KAMIEN,dummy,kamien1.mov,1360,250,1308\n\
            \n\
            LICHA,dummy,licha3.mov,120,650\n\
            damage=20\n\
            bounds=100,180\n\
            \n\
            2\n\
            ANIBACK,dummy,pajecz.mov,1280,390\n\
            PICT,lisc0.seq,140,660\n\
            DRABINKA,drab.ani,drab.mov,180,510\n\
            1 33,-3\n\
            23,30;53,160\n\
            DRECT,988,645;1340,750\n\
            JBRANCH,dummy,jbranchl.mov,1140,440\n\
            id=2\n\
            3 0,16;26,2;44,-2;62,-2;\n\
            PALMA,palm.ani,palm.mov,820,435\n\
            1 18,40;80,40\n\
            KATAPULT,kat.ani,kat.mov,300,588\n\
            1 7,45;40,45 -6300,-1350\n\
            ZWODOSPD,992,610,wodospad.grp\n";
        let placements = parse_placements(src);
        type Expected<'a> = (&'a str, Option<&'a str>, Option<&'a str>, i32, i32);
        let want: Vec<Expected> = vec![
            ("KAMIEN", None, Some("kamien1.mov"), 1360, 250),
            ("LICHA", None, Some("licha3.mov"), 120, 650),
            ("ANIBACK", None, Some("pajecz.mov"), 1280, 390),
            ("PICT", Some("lisc0"), None, 140, 660),
            ("DRABINKA", None, Some("drab.mov"), 180, 510),
            ("JBRANCH", None, Some("jbranchl.mov"), 1140, 440),
            ("PALMA", None, Some("palm.mov"), 820, 435),
            ("KATAPULT", None, Some("kat.mov"), 300, 588),
            // A group header is a placement too; the cooker expands it.
            ("ZWODOSPD", None, None, 992, 610),
        ];
        assert_eq!(placements.len(), want.len(), "{placements:?}");
        for (got, (kind, seq_stem, mov, left, top)) in placements.iter().zip(want) {
            assert_eq!(got.kind, kind);
            assert_eq!(got.seq_stem.as_deref(), seq_stem);
            assert_eq!(got.mov.as_deref(), mov);
            assert_eq!((got.left, got.top), (left, top));
        }
        // Authored collision polylines ride along as `collide`;
        // single-point movement parameters (`1 33,-3`) do not.
        let collide = |kind: &str| {
            placements
                .iter()
                .find(|object| object.kind == kind)
                .and_then(|object| object.props.iter().find(|(key, _)| key == "collide"))
                .map(|(_, value)| value.clone())
        };
        assert_eq!(collide("PALMA").as_deref(), Some("18,40;80,40"));
        assert_eq!(collide("KATAPULT").as_deref(), Some("7,45;40,45"));
        // The records' own trailing `;` is the polyline's terminator,
        // not a broken point — ZARIA.02 writes its plants that way.
        assert_eq!(collide("JBRANCH").as_deref(), Some("0,16;26,2;44,-2;62,-2;"));
        assert_eq!(collide("DRABINKA"), None);
        // The group header names the record holding its members, and
        // the parameter after the coordinates of the KAMIEN line is
        // kept verbatim (what it means is the engine's to read).
        assert_eq!(placements.last().unwrap().group.as_deref(), Some("wodospad.grp"));
        assert_eq!(placements[0].params, [1308]);
    }

    #[test]
    fn parses_region_lines_but_no_other_line() {
        // Lines 18..20 of ZARIA.01's real ANI2.DES, with the placement
        // and parameter lines around them.
        let regions = parse_regions(
            "35\r\nDRABINKA,drab.ani,drab.mov,180,510\r\n1 33,-3\r\n23,30;53,160\r\n30,50\r\n\
             DRECT,988,645;1340,750\r\nRECT,1820,380;1970,410\r\n\
             KILOF_PL,1760,590;1832,620\r\nGRABG,2113,350,kilof.grp\r\n",
        );
        assert_eq!(
            regions.iter().map(|region| (region.kind.as_str(), region.rect)).collect::<Vec<_>>(),
            vec![
                ("DRECT", [988, 645, 1340, 750]),
                ("RECT", [1820, 380, 1970, 410]),
                ("KILOF_PL", [1760, 590, 1832, 620]),
            ]
        );
        // A region is not a placement, and neither is read as the other.
        assert!(parse_regions("PICT,lisc0.seq,140,660\n").is_empty());
    }

    #[test]
    fn keeps_parameters_written_after_the_coordinates() {
        // KADMAR.07 writes them space-separated on the y field.
        let placements = parse_placements("1\nKPALMA,xxx,kpal.mov,640,640  -37,-7 -1 100 0\n");
        assert_eq!(placements.len(), 1);
        assert_eq!((placements[0].left, placements[0].top), (640, 640));
        assert_eq!(placements[0].params, [-37, -7, -1, 100, 0]);
    }

    #[test]
    fn parses_grabg_headers_and_group_members() {
        let placements = parse_placements("1\r\nGRABG,190,210,kij.grp\r\n");
        assert_eq!(placements.len(), 1);
        assert_eq!(placements[0].kind, "GRABG");
        assert_eq!(placements[0].group.as_deref(), Some("kij.grp"));
        assert_eq!((placements[0].left, placements[0].top), (190, 210));

        // The .grp body is the same grammar: members are placements at
        // offsets from the header, their props (FKey=) bind to the member.
        let members = parse_placements(
            "3\r\nGRABOBJ,kijek.seq,0,0\r\nsample=10\r\nFKey=3\r\n\
             GWIAZDKI,dummy,zaria01.mov,20,-10\r\n",
        );
        assert_eq!(members.len(), 2);
        assert_eq!(members[0].kind, "GRABOBJ");
        assert_eq!(members[0].seq_stem.as_deref(), Some("kijek"));
        assert!(members[0].props.contains(&("sample".to_owned(), "10".to_owned())));
        assert!(members[0].props.contains(&("fkey".to_owned(), "3".to_owned())));
        assert_eq!(members[1].kind, "GWIAZDKI");
    }

    #[test]
    fn ignores_an_all_digits_line_only_when_standalone() {
        // The `2` count line was skipped above, but a malformed object
        // line must not become a placement either.
        let placements = parse_placements("3\n12345\n");
        assert!(placements.is_empty());
    }
}
