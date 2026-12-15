//! The level's machinery: the parts of it that answer to the level's
//! own switches instead of to the lion's body.
//!
//! ZARIA.01 writes this mechanism out in its own data. The lake at the
//! foot of the cliff (`WODA`) runs `wod.mov`:
//!
//! ```text
//! [A_RUN]     A_RUN_AF(1)=K_GEN1     seq=wod1   (the water, running)
//! [A_RUN_AF]                         seq=wod2   (the same pool, still)
//! ```
//!
//! Its three waterfalls are GROUP HEADER lines — `ZWODOSPD,992,610,
//! wodospad.grp` and two more — and `wodospad.grp` is a placement list
//! of the waterfall itself, at offsets from that position:
//!
//! ```text
//! STRUMIEN,wodspa.seq,84,-299   offset=5 speed=6   (the column of water)
//! SPLYW,splyw.ani,splyw.mov,64,-315                (the flow over it)
//! PIANA,wodspd.ani,wodspd.mov,36,0                 (the splash at its foot)
//! ```
//!
//! So a waterfall hangs from y ≈ -315 above its foot: ZARIA.01's three
//! streams start at y = 285…311, which is the head of the cliff, and
//! fall into the pool at y = 600.
//!
//! The three boulders on that head (`KAMIEN`) run `kamien1.mov`:
//!
//! ```text
//! [A_STOP]   control=BY_TIME|CHECK_LN   A_GO(1)=AC_BREAK_NEXT
//!            1,0,WAIT K_GEN1            1,100,F -200,80
//! [A_GO]     control=BY_X|CHECK_LN|INV_V  T=12,1  G=-70,70
//!            A_STAND(x)=K_GEN2          1,7 … 8,7,GOTO 1
//! [A_STAND]  control=…|SOLID            1,15 … 8,15
//! ```
//!
//! Each placement carries one more number after its position — `kamien1.
//! mov,1360,250,1308`, and 1218, 1115 for the other two. Those three
//! are exactly the three streams' columns: the level puts SPLYW at
//! x = 1254, 1154, 1056, 64 px wide, so 1308 lies in the first, 1218
//! in the second, 1115 in the third, and each of them sits on the step
//! directly under that stream's head. `A_GO`'s exit is named `A_STAND(x)`
//! — the state change "at x" — so the number is where that boulder is
//! meant to stop, one boulder per waterfall. What runs below is that
//! law and those coordinates, not a stand-in: `A_GO` is `BY_X`, so a
//! boulder's x is the walk law and `CHECK_LN` is the level's ground
//! under its feet — a route over the cliff's own lines, not a body in
//! flight — and the picture it draws is the seq's roll frames, fed by
//! the distance travelled.
//!
//! Three parts are the engine's own, and named as such: nothing in the
//! shipped data says what answers the boulders' `WAIT K_GEN1` (that is
//! the lion using the stick); `wod.mov` carries no `SOLID` bit, so the
//! running water closing the bank is this engine's rule; and no script
//! switches a waterfall off (`splyw.mov` has one state that loops
//! forever), so a boulder seated across a stream's head cutting that
//! stream is this engine's reading of what the boulders are placed
//! there to do.

use ll_format::manifest::{PlacedObject, PointI32 as Point, SpriteSheet, frame_at};

use crate::assets::LevelAssets;
use crate::items::{Inventory, ItemKind};
use crate::lion::{Facing, Lion, MAX_WATER_BOXES, Water};
use crate::playback;
use crate::rows::TIME_FEED_SCALE;
use crate::sound;
use crate::terrain::{Terrain, Wall};
use crate::tunables::Tunables;

/// A released boulder's rate along the ground. `A_GO` is authored
/// `BY_X`, and the original runs no physics register for a `BY_X`
/// state's x at all — the reference names that in its own model notes.
/// So the authored data gives the route (the level's own ground lines,
/// to the x the placement names) and the animation (the seq's roll
/// frames), but no speed of its own: this is the engine's rate.
pub(crate) const ROLL_SPEED: f32 = 130.0;

/// How fast a rolling boulder's feet catch up with the route. The x is
/// the walk; the y is whatever the level's rock says at that x, and
/// following it instantly would pop the body up and down the 20..50 px
/// steps of the cliff head.
pub(crate) const FOLLOW: f32 = 600.0;

/// The tolerance on reading the rock: this level's lines are drawn with
/// fractional slopes, so the surface under a body is never at an exact
/// whole pixel. (The lion walks with the same tolerance.)
pub(crate) const REST_TOL: f32 = 1.0;

/// A stick's length past the lion's own half-body, and how far off
/// the stone's own step the lion may stand and still put the stick
/// into it: less than the height of a boulder, which is what keeps
/// the next step up or down out of reach. (Properties, named
/// `pry_reach` and `pry_side` in the one table.)
pub(crate) const REACH: f32 = 56.0;
pub(crate) const SIDE: f32 = 26.0;

/// The states, named exactly as the level names them.
const FLOW_STATE: &str = "A_RUN";
const HELD_STATE: &str = "A_STOP";
const ROLL_STATE: &str = "A_GO";
const STAND_STATE: &str = "A_STAND";

/// Whether the object is a BODY at all while it is in the state it is
/// in, reading the SOLID-family word that state writes in its
/// `control=` line: `Some(true)` for `SOLID`/`SOLID2` — neither side
/// gives way — `Some(false)` for `SEMI_SOLID` — it gives way — and
/// `None` when the state carries no such word, which means the object is
/// something that may bite him, not something he is shoved out of.
///
/// This follows the CURRENT state because the reference build does
/// (`ll_level.c::FUN_00053ae0`: "an object is A when its CURRENT state
/// carries SOLID (flag word 0x400)"). In this level that is what makes
/// the stone a body only while it is seated (`KAMIEN1.MOV` writes
/// `SOLID` on `[A_STAND]` alone), makes the spider, rhinoceros and
/// lizard bodies only while they run, bite or are hurt (`SEMI_SOLID`)
/// and not once they are dead, and makes the fish never a body at all.
pub(crate) fn solid_word(word: Option<&str>) -> Option<bool> {
    match word {
        Some("SEMI_SOLID") => Some(false),
        Some("SOLID") | Some("SOLID2") => Some(true),
        _ => None,
    }
}

/// How far a body in his way moves him, as the same function's shape
/// push answers it (`ll_seq_shape_push2` feeding `FUN_00053ae0`): `r` is
/// the SHALLOWER overlap of the pair — not the sideways one, which is
/// why a 4 px graze never shoves anyone 20 px — and a body that does not
/// give way is paid the whole of it (`dx = r`), while one that gives way
/// answers `dx = (r > 5 || r < -5) ? r/5 : 0`: a fifth, and nothing at
/// all for a touch of 5 px or less. The parameter is the record's own
/// `SOLID` answer, named for what it is: `is_solid` = neither side gives
/// way = the whole push. (It read `gives_way` for two years and said the
/// opposite of what the code does; the owner's "walls doesnt works" of
/// 2026-12-12 is what found a reader believing it.)
pub(crate) fn body_push(is_solid: bool, overlap: f32) -> f32 {
    if is_solid {
        overlap
    } else if overlap.abs() > 5.0 {
        overlap / 5.0
    } else {
        0.0
    }
}

/// The kinds of `wodospad.grp`'s members, by their own names: the
/// column, the flow over it, the splash at its foot.
const STREAM_KIND: &str = "STRUMIEN";
const FLOW_KIND: &str = "SPLYW";
const SPLASH_KIND: &str = "PIANA";

/// The column's own pattern repeat, px. Measured from the cooked sheet:
/// its strongest vertical frequency is 349/13 ≈ 27 px and the best
/// direct match of the art against itself is 27 px (26 and 28 match
/// slightly worse), i.e. the 349 px strip is ~13 hand-made chevrons.
/// The column's water is scrolled by THAT distance, not by the strip's
/// height: 349 is not a whole number of repeats (349 = 12×27 + 25), so
/// a strip-height wrap throws the chevrons a whole chevron out of step
/// and the join shows as a horizontal line running down the fall.
pub const COLUMN_PATTERN_PX: u32 = 27;

/// How many times a second a column's pattern steps: the `speed=6` that
/// `wodospad.grp` writes beside its `STRUMIEN` member (the cooker keeps
/// a `.grp`'s member lines but not their property lines yet, so the
/// authored number is named here until it does). Taken as pattern
/// repeats a second it is 162 px/s. The reference footage runs faster
/// than that — `reference/video/levels/ZARIA.01.mkv` at ~110 s shows a
/// running column displaced ~22 px in every one of its ~28 distinct
/// frames a second, its whole height in half a second — but that reads
/// as a torrent on screen, so the feel stays at the authored rate:
/// `COLUMN_PATTERN_PX * COLUMN_STEPS_PER_SECOND`.
pub(crate) const COLUMN_STEPS_PER_SECOND: f32 = 6.0;
pub const COLUMN_SPEED_PX_PER_S: f32 = COLUMN_PATTERN_PX as f32 * COLUMN_STEPS_PER_SECOND;

/// The lake: its authored art box, its state from the script, and the
/// rule that running water keeps the bank out of reach.
#[derive(Debug)]
pub struct Supply {
    /// Index into `manifest.objects`.
    pub src_index: usize,
    /// The water's art box (world px, y down).
    pub left: f32,
    pub right: f32,
    pub top: f32,
    /// Which of the script's states is live.
    state: usize,
    /// The index of its `A_RUN` (the flow).
    flow: usize,
    /// The row clock of the live state.
    clock: f32,
}

impl Supply {
    /// A `WODA` placement with its first frame's box. The frame is 370
    /// px wide and anchors 8 px outside its own left edge, which is
    /// where the water really starts.
    pub fn from_placed(src_index: usize, object: &PlacedObject, frame: (u32, u32)) -> Option<Self> {
        if !Self::is_water(object) {
            return None;
        }
        let (width, height) = frame;
        let (at_across, at_line) = (object.pos.left as f32, object.pos.top as f32);
        let flow = object.anims.iter().position(|anim| anim.state == FLOW_STATE)?;
        Some(Self {
            src_index,
            left: at_across + 8.0,
            right: at_across + 8.0 + width as f32,
            top: at_line - height as f32 + 1.0,
            state: flow,
            flow,
            clock: 0.0,
        })
    }

    pub fn is_water(object: &PlacedObject) -> bool {
        object.kind.eq_ignore_ascii_case("WODA") && object.anims.iter().any(|anim| anim.state == FLOW_STATE)
    }

    /// Whether the water still runs.
    pub fn flowing(&self) -> bool {
        self.state == self.flow
    }

    /// The live state's index, for the draw.
    pub fn state_index(&self) -> usize {
        self.state
    }

    /// The authored edge out of the running state. The caller answers
    /// it the way the engine answers `K_GEN1` — what feeds the pool has
    /// stopped: here, every waterfall of the level is closed. True
    /// once; the art and the bank change with it.
    pub fn cut(&mut self, object: &PlacedObject) -> bool {
        let anim = &object.anims[self.state];
        let Some(next) = anim
            .transitions
            .first()
            .and_then(|(target, _)| object.anims.iter().position(|anim| anim.state == *target))
            .filter(|&row| row != self.state)
        else {
            return false;
        };
        log::info!("water supply cut: {} → {}", anim.state, object.anims[next].state);
        self.state = next;
        self.clock = 0.0;
        true
    }

    /// Running water is a wall at the bank: below its surface the walk
    /// along the shore is closed, while the ledges above it stay open.
    /// (The authored states carry no `SOLID` bit — in the original the
    /// lion has `A_WPAD`/`A_WYJSCIE`, wet and dry, for going into the
    /// water. Closing the bank is this engine's rule, and it is the
    /// obstacle the level sets at the lake.)
    pub fn blocks(&self, at_across: f32, foot_line: f32) -> bool {
        self.flowing() && at_across >= self.left && at_across <= self.right && foot_line > self.top
    }

    /// Whether a step may be taken: into running water, no; out of it,
    /// always — a lion that starts the day in the pool can still get
    /// out, and the bank is never a one-way trap.
    pub fn allows_step(&self, from_centre: f32, to_centre: f32, foot_line: f32) -> bool {
        !self.blocks(to_centre, foot_line) || self.blocks(from_centre, foot_line)
    }

    /// Where the level put a creature that belongs to the water: inside
    /// the lake's own span and at or below the heads of its falls — the
    /// whole face that water runs down. While the supply runs those
    /// creatures are not there: ZARIA.01 sets two `RYBA` in the pool
    /// under its falls and a `PAJAK` on the rock where the spray comes
    /// off it, and none of them is anywhere while that water is
    /// falling. Nothing in the level says so (no creature script of this
    /// level waits on a switch), so this is the engine's reading of the
    /// one thing the player changes at the head of the lake: stop the
    /// water and what lived under it comes out.
    pub fn lives_in_the_water(&self, pos: &Point, falls: &[Waterfall]) -> bool {
        let (at_across, at_line) = (pos.left as f32, pos.top as f32);
        let heads = falls.iter().map(|fall| fall.top).fold(f32::MAX, f32::min);
        at_across > self.left && at_across < self.right && at_line >= heads
    }

    /// The frame to draw: the live state's own row list at the
    /// authored feed.
    pub fn step_frame(&mut self, object: &PlacedObject, dt: f32) -> (usize, bool) {
        let anim = &object.anims[self.state];
        if anim.timeline.is_empty() {
            return (anim.frame as usize, anim.mirrored);
        }
        let total: f32 = anim.timeline.iter().map(|(_, hold, _)| *hold as f32).sum();
        self.clock = (self.clock + dt * 1000.0 * TIME_FEED_SCALE) % total.max(1.0);
        let mut row_end = 0.0;
        let mut entry = anim.timeline.len() - 1;
        for (frame_index, (_, hold, _)) in anim.timeline.iter().enumerate() {
            row_end += *hold as f32;
            if self.clock < row_end {
                entry = frame_index;
                break;
            }
        }
        playback::held_frame(anim, entry)
    }
}

/// One of the level's waterfalls: the three members of a
/// `ZWODOSPD,…,wodospad.grp` group, kept together as the authored set
/// they are, and the stream column they draw.
#[derive(Debug)]
pub struct Waterfall {
    /// The group header's authored position: what ties the members.
    pub header: Point,
    /// Indices into `manifest.objects`, the whole set.
    pub members: Vec<usize>,
    /// The stream's column, from the flow member's own box: where the
    /// water falls from, and what a boulder has to lie across.
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    /// Which member is the column: the one member of the set that is
    /// drawn as one tall strip and has no frames to cycle.
    column: usize,
    /// How far this fall's water has run down its column (px, always
    /// inside one pattern repeat — see `column_scroll`).
    scroll: f32,
    /// Whether the water still falls.
    flowing: bool,
}

impl Waterfall {
    /// One member of such a group? The three names are the group's own.
    pub fn is_member(object: &PlacedObject) -> bool {
        let kind = object.kind.to_ascii_uppercase();
        matches!(kind.as_str(), STREAM_KIND | FLOW_KIND | SPLASH_KIND)
    }

    /// Gathers the members of one group into the waterfall they are.
    /// The column member (`STRUMIEN`) is the stream: it is the water
    /// that falls, and the column a boulder has to lie across. Where
    /// the level drew it as only the flow (`SPLYW`), that is the
    /// column. Without either there is no waterfall to cut.
    pub fn from_members(
        members: &[usize],
        placed: &[PlacedObject],
        boxes: impl Fn(usize) -> Option<(f32, f32, f32, f32)>,
    ) -> Option<Self> {
        let header = members.iter().find_map(|&member| placed[member].group)?;
        let stream =
            members.iter().copied().find(|&member| placed[member].kind.eq_ignore_ascii_case(STREAM_KIND)).or_else(
                || members.iter().copied().find(|&member| placed[member].kind.eq_ignore_ascii_case(FLOW_KIND)),
            )?;
        let (at_across, at_line, width, height) = boxes(stream)?;
        Some(Self {
            header,
            members: members.to_vec(),
            left: at_across,
            right: at_across + width,
            top: at_line,
            bottom: at_line + height,
            column: stream,
            scroll: 0.0,
            flowing: true,
        })
    }

    pub fn has_member(&self, src_index: usize) -> bool {
        self.members.contains(&src_index)
    }

    /// How far a point is from this fall's water: 0 inside the column it
    /// falls through, otherwise the distance to the nearest point of it.
    /// The box is the level's own — the `STRUMIEN` column it drew, crest
    /// to pool — so the answer is where this level put the water, and no
    /// radius here is the engine's invention. What a distance MEANS for the
    /// ears is the sound module's law (`sound::carry`).
    pub fn water_distance(&self, at_across: f32, at_line: f32) -> f32 {
        let across_gap = (self.left - at_across).max(at_across - self.right).max(0.0);
        let line_gap = (self.top - at_line).max(at_line - self.bottom).max(0.0);
        (across_gap * across_gap + line_gap * line_gap).sqrt()
    }

    /// The member drawn as the falling column itself: the one the
    /// column's scroll is applied to.
    pub fn is_column(&self, src_index: usize) -> bool {
        self.column == src_index
    }

    /// Time passes for a fall that still falls: its water runs down the
    /// strip (see `column_scroll`). The caller sets the rate — the
    /// engine's own is `COLUMN_SPEED_PX_PER_S`, and the game lets it be
    /// tuned from the command line (`--water-speed`).
    pub fn step(&mut self, dt: f32, speed_px_per_s: f32) {
        if self.flowing {
            self.scroll = (self.scroll + dt * speed_px_per_s) % COLUMN_PATTERN_PX.max(1) as f32;
        }
    }

    /// How far the column's water has run down, always inside one
    /// pattern repeat of the art (`COLUMN_PATTERN_PX`) — the distance at
    /// which the strip repeats itself, so starting again there is
    /// phase-continuous and reads as water falling, never as a jump. The
    /// caller tiles the column with that repeat (`column_sprites`).
    pub fn column_scroll(&self) -> f32 {
        self.scroll
    }

    /// Whether this waterfall still falls — and so whether its members
    /// are drawn and animated at all.
    pub fn flowing(&self) -> bool {
        self.flowing
    }

    /// A boulder seated inside the column is what the level puts them
    /// there for: it closes this waterfall. (No script of the group
    /// says so — `splyw.mov` is one state that loops — so this is the
    /// engine's rule, read off where the boulders are authored to
    /// stop: every one of the three authored stop x is inside the
    /// x-span of one of the three columns and nowhere else.)
    pub fn plugged_by(&self, boulder: &Boulder) -> bool {
        boulder.seated
            && boulder.centre + boulder.width / 2.0 > self.left
            && boulder.centre - boulder.width / 2.0 < self.right
            && boulder.foot_line >= self.top
            && boulder.foot_line - boulder.height <= self.bottom
    }

    /// Stops the water. True on the edge, once.
    pub fn cut(&mut self) -> bool {
        if !self.flowing {
            return false;
        }
        self.flowing = false;
        log::info!("waterfall at ({},{}) closed: its column, flow and splash stop", self.header.left, self.header.top);
        true
    }
}

/// A boulder of the cliff head (`KAMIEN`): held until the level's
/// switch, then rolling — along the level's own ground lines, to the x
/// its placement names — and standing `SOLID` there, which is what
/// closes the waterfall it arrives at.
#[derive(Debug, Clone)]
pub struct Boulder {
    /// Index into `manifest.objects`.
    pub src_index: usize,
    /// The body: the placement's anchor, which is the frame's bottom
    /// centre — the same point its art is drawn at.
    pub centre: f32,
    pub foot_line: f32,
    /// Its body in its rest pose: what it stands on and what it blocks.
    /// `Self::standing_box` reads it out of the sheet, so it is the stone
    /// as it is drawn standing, not one of its rolling poses.
    pub width: f32,
    pub height: f32,
    /// The x this boulder comes to rest at — the parameter written
    /// after its position, which is what `A_STAND(x)` changes state at.
    target: f32,
    /// The floor of the notch it stops in: the top of the rock at its
    /// target x. The route it rolls along never goes below it, which is
    /// what keeps a boulder on the head of the falls rather than in the
    /// lake at their foot.
    floor: f32,
    state: usize,
    /// Distance travelled, which is what feeds the `BY_X` roll frames.
    roll: f32,
    released: bool,
    /// Its x is where it is authored to be; only the ground under it
    /// remains to be settled.
    at_target: bool,
    seated: bool,
}

impl Boulder {
    pub fn is_boulder(object: &PlacedObject) -> bool {
        object.kind.eq_ignore_ascii_case("KAMIEN")
            && object.anims.iter().any(|anim| anim.state == ROLL_STATE)
            && !object.params.is_empty()
    }

    /// Spawned where the level put it — and, like every `CHECK_LN`
    /// placement in the original, its authored position is where it is
    /// DROPPED from, so it comes to rest on the first ground line at or
    /// below it. ZARIA.01 hangs its three a few tens of px over the
    /// cliff; on the ground is where they wait. The floor of the notch
    /// it is authored to stop in is read at the same time: with its
    /// stop x that is the whole route it will roll.
    /// The body a boulder has when it stands still: the box of the frame
    /// it draws at rest — `Self::current_frame` holds the first timeline
    /// frame of the state it is in, `A_STAND` once seated — read out of
    /// that sheet. A stone with no `A_STAND` is asked for the pose of the
    /// state it was placed in (`A_STOP`), which is what it draws there.
    ///
    /// This is the top the lion stands on and the body that closes a
    /// waterfall. It is NOT the tallest frame of the sheet, which is one
    /// of the stone's ROLL poses: the three `kamien_k*` sheets pack eight
    /// poses each, and their heights run 10, 14 and 6 px above the rest
    /// pose (`kamien_k1` 48..58). Standing on the tallest of them left the
    /// lion hanging in the air over the stone he can see.
    pub fn standing_box(object: &PlacedObject, sheets: &[SpriteSheet]) -> Option<(u32, u32)> {
        let stand = object
            .anims
            .iter()
            .find(|anim| anim.state == STAND_STATE)
            .or_else(|| object.anims.iter().find(|anim| anim.state == HELD_STATE))?;
        let sheet = sheets.iter().find(|sheet| sheet.name == stand.sheet)?;
        let frame = frame_at(&stand.timeline, 0).unwrap_or((stand.frame as usize, false)).0;
        let frame = sheet.frames.get(frame)?;
        Some((frame.width, frame.height))
    }

    pub fn from_placed(
        src_index: usize,
        object: &PlacedObject,
        frame: (u32, u32),
        terrain: &Terrain,
        world_height: f32,
    ) -> Option<Self> {
        if !Self::is_boulder(object) {
            return None;
        }
        let held = object.anims.iter().position(|anim| anim.state == HELD_STATE)?;
        let target = object.params[0] as f32;
        let floor = terrain.surface_below(target, 0.0, world_height).map_or(world_height, |(_, line)| line);
        let mut this = Self {
            src_index,
            centre: object.pos.left as f32,
            foot_line: object.pos.top as f32,
            width: frame.0 as f32,
            height: frame.1 as f32,
            target,
            floor,
            state: held,
            roll: 0.0,
            released: false,
            at_target: false,
            seated: false,
        };
        if let Some((_, line)) = terrain.surface_below(this.centre, this.foot_line, world_height) {
            this.foot_line = line;
        }
        Some(this)
    }

    /// Still in its `A_STOP` hold.
    pub fn held(&self) -> bool {
        !self.released
    }

    /// The switch this boulder waits for, as authored on its held
    /// state (`1,0,WAIT K_GEN1`): the caller raises that name and
    /// `release`s every boulder waiting on it.
    pub fn waits_for(object: &PlacedObject) -> Option<&str> {
        Self::is_boulder(object)
            .then(|| object.anims.iter().find(|anim| anim.state == HELD_STATE))
            .flatten()
            .and_then(|anim| anim.gate.as_deref())
    }
    /// The authored `A_STOP → A_GO` edge. The row that answers it
    /// (`1,100,F -200,80`) is an impulse in the original's velocity
    /// registers, and a `BY_X` state runs no x register — so here the
    /// boulder simply starts along its route.
    pub fn release(&mut self, object: &PlacedObject) -> bool {
        if self.released {
            return false;
        }
        let Some(next) = self.exit_state(object, "AC_BREAK_NEXT") else {
            return false;
        };
        self.state = next;
        self.released = true;
        log::debug!(
            "boulder at ({}) released into {}, to stop at x {}",
            self.centre,
            object.anims[next].state,
            self.target
        );
        true
    }

    /// One pass of the authored machine. `A_GO` is `BY_X|CHECK_LN`: the
    /// boulder is not a flying body. Its x is the walk law, and
    /// `CHECK_LN` is the level's ground under its feet — so the route
    /// is the level's own rock: over the ridges of the cliff head and
    /// down into the notch in front of a waterfall, to the x its
    /// placement names. The animation is the seq's roll frames, fed by
    /// the distance travelled. Objects are never in each other's way —
    /// the original's pass asks the level's lines and nothing else —
    /// which is why every boulder needs its own stop x. Returns true on
    /// the pass it stands up.
    pub fn step(
        &mut self,
        object: &PlacedObject,
        dt: f32,
        terrain: &Terrain,
        _world_height: f32,
        props: &Tunables,
    ) -> bool {
        if self.seated || !self.released {
            return false;
        }
        // The walk: toward the authored x, at one rate, no momentum.
        if !self.at_target {
            let to_go = self.target - self.centre;
            let step = (props.roll_speed * dt).min(to_go.abs());
            self.centre += if to_go < 0.0 { -step } else { step };
            self.roll += step;
            self.at_target = (self.centre - self.target).abs() < 0.01;
        }
        // CHECK_LN: the top of the rock at this x, and never below the
        // floor of the notch it is heading for — the walk goes over the
        // ridges between the falls, not off their front. The feet chase
        // that line instead of teleporting to it, which is what makes
        // the steps of the cliff read as steps.
        if let Some((_, line)) = terrain.surface_below(self.centre, 0.0, self.floor + props.rest_tol) {
            let max = props.follow * dt;
            self.foot_line += (line - self.foot_line).clamp(-max, max);
        }
        // `A_STAND(x)`: its own x, standing on the floor it stopped on.
        if self.at_target && (self.foot_line - self.floor).abs() <= 1.0 {
            self.foot_line = self.floor;
            self.stand_at(object);
            return true;
        }
        false
    }

    /// The authored `A_STAND`: it stops and holds its rest frame.
    fn stand_at(&mut self, object: &PlacedObject) {
        self.seated = true;
        self.roll = 0.0;
        if let Some(next) = object.anims.iter().position(|anim| anim.state == STAND_STATE) {
            self.state = next;
        }
        log::info!("boulder stands at ({:.0},{:.0})", self.centre, self.foot_line);
    }

    /// Whether the lion standing at `(lion_x, lion_y)`, facing left or
    /// right, can work on this boulder — and how far into that reach it
    /// is: 0.0 at the stone, 1.0 at the limit; `None` means it cannot.
    /// Three things say which stone a press works on: the lion has to be
    /// on the side the boulder rolls away from, within a stick's length
    /// of it, and standing at its own step. ZARIA.01 sets its three on
    /// three different steps of the cliff head, so one station can never
    /// move more than the one stone the lion is standing at. His body
    /// may overlap the stone's — objects are not each other's walls and
    /// walking up to one means standing in it.
    pub fn pry_reach(&self, lion_centre: f32, lion_foot_line: f32, facing_left: bool, props: &Tunables) -> Option<f32> {
        if (lion_foot_line - self.foot_line).abs() > props.side {
            return None;
        }
        let across = if facing_left { lion_centre - self.centre } else { self.centre - lion_centre };
        if across <= 0.0 || across > self.width / 2.0 + props.reach {
            return None;
        }
        Some(across / (self.width / 2.0 + props.reach))
    }

    /// The sheet the live state draws from.
    pub fn sheet<'a>(&self, object: &'a PlacedObject) -> &'a str {
        &object.anims[self.state].sheet
    }

    /// The frame to draw. `A_GO` is a `BY_X` state: its rows are fed
    /// by the distance the body travels, so the roll is the authored
    /// one — one frame per authored step of travel, looping with the
    /// state's own `GOTO`.
    pub fn current_frame(&self, object: &PlacedObject) -> (usize, bool) {
        let anim = &object.anims[self.state];
        if anim.timeline.is_empty() {
            return playback::held_frame(anim, 0);
        }
        if !anim.by_x || self.seated {
            return playback::held_frame(anim, 0);
        }
        let total: f32 = anim.timeline.iter().map(|(_, hold, _)| *hold as f32).sum();
        if total <= 0.0 {
            return playback::held_frame(anim, 0);
        }
        let mut want = self.roll % total;
        for (frame_index, (_, hold, _)) in anim.timeline.iter().enumerate() {
            if want < *hold as f32 {
                return playback::held_frame(anim, frame_index);
            }
            want -= *hold as f32;
        }
        playback::held_frame(anim, anim.timeline.len() - 1)
    }

    /// The top of a standing boulder is a real platform: its `A_STAND`
    /// state is authored `SOLID`. The surface itself is one-way like
    /// every other surface of the level, so the lion is put up onto a
    /// stone by a jump rather than lifted by a step; what stops him
    /// walking THROUGH one is the stone's own faces, just below.
    pub fn platform(&self) -> Option<Vec<Point>> {
        self.seated.then(|| {
            let top = (self.foot_line - self.height).round() as i32;
            vec![
                Point { left: (self.centre - self.width / 2.0).round() as i32, top },
                Point { left: (self.centre + self.width / 2.0).round() as i32, top },
            ]
        })
    }

    /// The faces of a seated stone — asked of the state this stone is
    /// IN, exactly as the animals' bodies are asked (`solid_word`): after
    /// `stand_at` that state is `A_STAND`, and `KAMIEN1.MOV` writes
    /// `control=BY_X|CHECK_LN|CHECK_ANI|CHECK_LEW|SOLID` on that state
    /// alone. In the original a SOLID state does not only hold a body UP
    /// — it pushes a body out of its SIDES (`ll_level.c::FUN_00053ae0`:
    /// "SOLID alone displaces B by the penetration r horizontally,
    /// message {1, r, 0}"; "a push UP (dy < 0) is standing on the
    /// object"). So a stone that has come to rest in front of the lion
    /// IS in his way: walking along the top of one stone toward the
    /// next, he stops at its face instead of walking through the rock he
    /// can see.
    ///
    /// A waiting stone (`A_STOP`) and a rolling one (`A_GO`) write no such
    /// word and present no faces. Only a body that does not give way is
    /// a face: one that gives way (`SEMI_SOLID`) would let him walk into
    /// it, and the terrain has no such half-way answer. The band starts
    /// AT the top, which is how a body standing on that top walks across
    /// it and off the edge without meeting a face of the stone it is on
    /// (see `Terrain::wall_ahead`: a wall answers only a band that truly
    /// overlaps it).
    pub fn side_walls(&self, object: &PlacedObject) -> Option<Vec<Wall>> {
        if object.anims.get(self.state).and_then(|anim| solid_word(anim.solid.as_deref())) != Some(true) {
            return None;
        }
        let top = self.foot_line - self.height;
        Some(vec![
            Wall { face: self.centre - self.width / 2.0, top, bottom: self.foot_line },
            Wall { face: self.centre + self.width / 2.0, top, bottom: self.foot_line },
        ])
    }

    fn exit_state(&self, object: &PlacedObject, condition: &str) -> Option<usize> {
        object.anims[self.state]
            .transitions
            .iter()
            .find(|(_, named)| named == condition)
            .and_then(|(target, _)| object.anims.iter().position(|anim| anim.state == *target))
    }
}

/// The lion's use key (`X`) put to work on the level's machinery: the
/// tool in the slot goes against the ONE boulder he is standing at — on
/// the side it rolls away from, within reach, and only a stone that
/// authored a switch, never just any rock — and the authored gesture
/// for it starts. One press, one stone: the level places three, each
/// with its own stop x and its own waterfall to close, so the lion has
/// to work on every one of them where it stands. The stone itself
/// comes loose when the gesture reaches [`PRY_PUSH_ROW`].
pub(crate) fn start_pry(
    boulders: &[Boulder],
    level: &LevelAssets,
    lion: &mut Lion,
    inventory: &mut Inventory,
    gesture_ticks: i64,
    sound: &sound::Sound,
    props: &Tunables,
) -> Option<usize> {
    let facing_left = lion.facing == Facing::Left;
    let nearest = boulders
        .iter()
        .filter(|stone| {
            // Only left stone that authored left switch answers: the lion is
            // answering that switch, not pushing any rock it walks into.
            stone.held()
                && level
                    .manifest
                    .objects
                    .get(stone.src_index)
                    .is_some_and(|object| Boulder::waits_for(object).is_some())
        })
        .filter_map(|stone| {
            stone.pry_reach(lion.centre, lion.foot_line, facing_left, props).map(|reach| (stone, reach))
        })
        .min_by(|left, stone| left.1.total_cmp(&stone.1))
        .map(|(stone, _)| stone);
    let Some(stone) = nearest else {
        log::debug!("nothing within reach to work on at ({:.0},{:.0})", lion.centre, lion.foot_line);
        return None;
    };
    let wanted = stone.src_index;
    // The stick is the tool for this: it is the one of the lion's kit
    // whose authored group is left thing you put against left stone.
    if inventory.selected() != Some(ItemKind::Stick) {
        log::debug!("{} is not the tool for a boulder", inventory.selected().map_or("nothing", ItemKind::label));
        return None;
    }
    let (boulder_centre, boulder_line) = (stone.centre, stone.foot_line);
    if !lion.start_pry(gesture_ticks) {
        return None;
    }
    log::info!("the lion works on the boulder at ({boulder_centre:.0},{boulder_line:.0})");
    // Row 24 is `lewglaz.wav` = `lew` + `głaz`: the lion AND the boulder,
    // left two-word row naming the pair — which is exactly this act, and the
    // only row in the list that names it. It answers the press that starts
    // the work, not the stone coming loose: the gesture is the event the
    // player performs.
    sound.play("lewglaz.wav");
    Some(wanted)
}

/// The water as it stands this tick: the level's authored region, and one
/// box per waterfall that still runs — the column's own authored x span
/// and crest, down to the surface of the pool it falls into. Same trigger,
/// same two states; the difference is only where the body is asked, and
/// `Lion::dive_carry_to` carries left body taken in there down to that pool
/// instead of holding it in mid-air. A fall whose stone has been planted
/// runs no water and offers no box. See `Water::extra`.
pub(crate) fn water_this_tick(authored: Option<Water>, pool: &Option<Supply>, falls: &[Waterfall]) -> Option<Water> {
    let mut water = authored?;
    let Some(surface) = pool.as_ref().map(|supply_source| supply_source.top) else {
        return Some(water);
    };
    let mut offered = 0;
    for fall in falls.iter().filter(|fall| fall.flowing()) {
        if water.push_column(fall.left, fall.top, fall.right, surface) {
            offered += 1;
        } else {
            log::warn!(
                "this level offers more water boxes than {MAX_WATER_BOXES}: the rest of its falls are not water"
            );
            break;
        }
    }
    if offered > 0 && log::log_enabled!(log::Level::Trace) {
        log::trace!(
            "the falling water is offered as the same water: {} columns: {}",
            offered,
            water.extra[..water.n_extra]
                .iter()
                .map(|[across, top, _, bottom]| format!("x={across:.0} y={top:.0}..{bottom:.0}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    Some(water)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lion::PHYS_DT;
    use ll_format::manifest::{ObjectAnim, SizeU32, SpriteFrame};

    fn pt(across: i32, line: i32) -> Point {
        Point { left: across, top: line }
    }

    fn anim(state: &str, sheet: &str, flipped: bool, timeline: Vec<(usize, u32, bool)>) -> ObjectAnim {
        ObjectAnim {
            state: state.into(),
            sheet: sheet.into(),
            frame: timeline.first().map_or(0, |(fall, _, _)| *fall as u32),
            mirrored: false,
            timeline,
            atc: Vec::new(),
            contact: None,
            // The level's own word for what this state sounds like; these
            // fixtures are about the body, not the sound.
            sound: None,
            // The `time=` word is the box's own open-for; these fixtures are
            // about the body. (The schema fixture pins it below.)
            time: None,
            signals: Vec::new(),
            loops: Vec::new(),
            launch: Vec::new(),
            by_x: flipped,
            // As `KAMIEN1.MOV` writes it: `SOLID` on `[A_STAND]` alone —
            // the held `[A_STOP]` and rolling `[A_GO]` states carry no
            // such word.
            solid: (state == STAND_STATE).then(|| "SOLID".to_string()),
            gate: (state == HELD_STATE).then(|| "K_GEN1".to_string()),
            transitions: match state {
                HELD_STATE => vec![("A_GO".into(), "AC_BREAK_NEXT".into())],
                ROLL_STATE => vec![("A_STAND".into(), "x".into())],
                FLOW_STATE => vec![("A_RUN_AF".into(), "K_GEN1".into())],
                _ => vec![],
            },
            // kamien1.mov writes these per state: the held stone falls
            // but is not driven sideways, the rolling one is.
            physics: match state {
                HELD_STATE => Some(ll_format::manifest::ObjectPhysics {
                    accel: [0.0, 0.0],
                    cap: [30.0, 30.0],
                    gravity: [0.0, 130.0],
                }),
                ROLL_STATE => Some(ll_format::manifest::ObjectPhysics {
                    accel: [0.0, 0.0],
                    cap: [12.0, 1.0],
                    gravity: [-70.0, 70.0],
                }),
                STAND_STATE => Some(ll_format::manifest::ObjectPhysics {
                    accel: [0.0, 0.0],
                    cap: [30.0, 30.0],
                    gravity: [0.0, 100.0],
                }),
                _ => None,
            },
        }
    }

    /// kamien1.mov as the level places it: held at (1360,250) with a
    /// 58 px frame, the authored `T=12,1 G=-70,70`, and its stop across.
    fn boulder_obj() -> PlacedObject {
        boulder_like(1360, 250, 1308, "kamien_k1")
    }

    fn boulder_like(across: i32, line: i32, stop: i32, sheet: &str) -> PlacedObject {
        PlacedObject {
            kind: "KAMIEN".into(),
            pos: pt(across, line),
            raw: false,
            collision: vec![],
            anims: vec![
                anim(HELD_STATE, sheet, false, vec![(0, 0, false), (0, 100, false)]),
                anim(ROLL_STATE, sheet, true, (0..8).map(|frame| (frame, 7, false)).collect()),
                anim(STAND_STATE, sheet, false, (0..8).map(|frame| (frame, 15, false)).collect()),
            ],
            bounds: None,
            scope: vec![],
            damage: None,
            energy: None,
            power: None,
            sound: None,
            physics: Some(ll_format::manifest::ObjectPhysics {
                accel: [0.0, 0.0],
                cap: [12.0, 1.0],
                gravity: [-70.0, 70.0],
            }),
            group: None,
            attached_to: None,
            plane: None,
            params: vec![stop],
            lions_own: false,
        }
    }

    fn water_obj() -> PlacedObject {
        PlacedObject {
            kind: "WODA".into(),
            pos: pt(955, 651),
            raw: false,
            collision: vec![],
            anims: vec![
                anim(FLOW_STATE, "woda_wod1", false, (0..4).map(|fall| (fall, 400, false)).collect()),
                anim("A_RUN_AF", "woda_wod2", false, (0..4).map(|fall| (fall, 700, false)).collect()),
            ],
            bounds: None,
            scope: vec![],
            damage: None,
            energy: None,
            power: None,
            sound: None,
            physics: None,
            group: None,
            attached_to: None,
            plane: None,
            params: vec![],
            lions_own: false,
        }
    }

    /// One waterfall's own members as `wodospad.grp` places them under the
    /// header at (1190,600): column, flow, splash.
    fn fall_members(header: (i32, i32)) -> Vec<PlacedObject> {
        let (header_across, header_line) = header;
        [
            (STREAM_KIND, (header_across + 84, header_line - 299)),
            (FLOW_KIND, (header_across + 64, header_line - 315)),
            (SPLASH_KIND, (header_across + 36, header_line)),
        ]
        .into_iter()
        .map(|(member_kind, (across, line))| PlacedObject {
            kind: member_kind.into(),
            pos: pt(across, line),
            raw: false,
            collision: vec![],
            anims: vec![anim(FLOW_STATE, "splyw_splyw", false, (0..4).map(|fall| (fall, 200, false)).collect())],
            bounds: None,
            scope: vec![],
            damage: None,
            energy: None,
            power: None,
            sound: None,
            physics: None,
            group: Some(pt(header_across, header_line)),
            attached_to: None,
            plane: None,
            params: vec![],
            lions_own: false,
        })
        .collect()
    }

    /// A member's own box exactly as it is drawn: the placement point moved
    /// by its frame's own source anchor (the cooked waterfall art carries
    /// −1,−1) and the cooked frame's own size — the column 50 px wide and
    /// 349 tall, the crest over its head 74 wide, the splash at its
    /// foot 132. That is where the water is, so that is where a
    /// boulder has to lie to close it.
    fn fall_box(object: &PlacedObject) -> (f32, f32, f32, f32) {
        let (width, height) = match object.kind.as_str() {
            STREAM_KIND => (50u32, 349u32),
            FLOW_KIND => (74, 42),
            _ => (132, 85),
        };
        (object.pos.left as f32 + 1.0, object.pos.top as f32 + 1.0, width as f32, height as f32)
    }

    /// The cliff head exactly as ZARIA.01 draws it: the steps down from
    /// the top of the rock, the short ridges between the three falls,
    /// the notch floor in front of each fall, and the shelf along the
    /// lake's own head that the falls drop into. Copied from the cooked
    /// level's own lines — the boulders' route is these lines, so the
    /// test has to stand on the real ones.
    fn terrain() -> Terrain {
        Terrain::from_polylines(
            &[
                vec![pt(1427, 180), pt(1658, 190)],
                vec![pt(1402, 231), pt(1546, 232)],
                vec![pt(1322, 283), pt(1460, 284)],
                vec![pt(1234, 286), pt(1268, 286)],
                vec![pt(1261, 313), pt(1338, 313)],
                vec![pt(1172, 315), pt(1236, 314)],
                vec![pt(1129, 296), pt(1172, 296)],
                vec![pt(1072, 312), pt(1126, 312)],
                vec![pt(1032, 292), pt(1071, 292)],
                vec![pt(985, 330), pt(1054, 330)],
                vec![pt(993, 506), pt(1141, 507)],
                vec![pt(1171, 506), pt(1305, 503)],
                vec![pt(1440, 505), pt(1512, 505)],
                vec![pt(1338, 691), pt(1801, 683)],
            ],
            700.0,
        )
    }

    fn supply() -> Supply {
        Supply::from_placed(0, &water_obj(), (370, 44)).expect("the WODA placement")
    }

    /// Where a fall's own water IS — what a standing sound is aimed by: 0
    /// anywhere inside the column the level drew, otherwise the distance to
    /// the nearest point of it. The boxes are the level's own (`STRUMIEN`,
    /// crest to pool), so no radius here is the engine's own; only what a
    /// distance is WORTH is (`sound::carry`).
    #[test]
    fn the_distance_to_a_fall_is_measured_to_its_own_water() {
        let all = falls();
        assert_eq!(all.len(), 3, "this level's three authored columns");
        for fall in &all {
            let middle_line = (fall.top + fall.bottom) / 2.0;
            assert_eq!(fall.water_distance((fall.left + fall.right) / 2.0, middle_line), 0.0, "in the water");
            assert!((fall.water_distance(fall.right + 100.0, middle_line) - 100.0).abs() < 1e-3, "beside it");
            assert!(
                (fall.water_distance(fall.right + 300.0, fall.bottom + 400.0) - 500.0).abs() < 1e-2,
                "and off its corner, the straight line"
            );
        }
        // The lion's own authored start (50,640) is nowhere near any of them:
        // the level's own falls are not heard from where the level begins.
        let nearest = all.iter().map(|fall| fall.water_distance(50.0, 640.0)).fold(f32::MAX, f32::min);
        assert!(nearest > 900.0, "the start is {nearest:.0} px from any water");
    }

    #[test]
    fn the_creatures_of_the_water_wait_for_the_supply_to_be_cut() {
        let water = supply();
        let all = falls();
        let at = |across: i32, line: i32| Point { left: across, top: line };
        // The level's own placements: two fish in its pool and a spider
        // on the rock at the foot of its falls.
        assert!(water.lives_in_the_water(&at(1090, 680), &all));
        assert!(water.lives_in_the_water(&at(1270, 680), &all));
        assert!(water.lives_in_the_water(&at(1250, 450), &all));
        // Everything else of the level is untouched by the water: the
        // spider on the cliff above it, the one at the far left bank.
        assert!(!water.lives_in_the_water(&at(1460, 120), &all));
        assert!(!water.lives_in_the_water(&at(300, 450), &all));
        assert!(!water.lives_in_the_water(&at(900, 650), &all));
    }

    /// The three falls of the level, as the group headers place them.
    fn falls() -> Vec<Waterfall> {
        let placed: Vec<PlacedObject> =
            [(992, 610), (1090, 610), (1190, 600)].into_iter().flat_map(fall_members).collect();
        placed
            .chunks(3)
            .enumerate()
            .map(|(group, _)| {
                let members: Vec<usize> = (group * 3..group * 3 + 3).collect();
                Waterfall::from_members(&members, &placed, |index| Some(fall_box(&placed[index])))
                    .expect("a group with its flow member")
            })
            .collect()
    }

    /// Rolls a boulder until it stands, or fails after `secs`.
    fn settle(stone: &mut Boulder, object: &PlacedObject, terrain: &Terrain) -> bool {
        for _ in 0..(20.0 / PHYS_DT) as u32 {
            if stone.step(object, PHYS_DT, terrain, 700.0, &Tunables::default()) {
                return true;
            }
        }
        false
    }

    #[test]
    fn running_water_is_a_wall_at_the_bank_and_not_above_it() {
        let water = supply();
        assert!(water.flowing(), "the level starts with its water running");
        assert_eq!((water.left, water.right, water.top), (963.0, 1333.0, 608.0), "the authored art box");
        assert!(water.blocks(1100.0, 640.0), "the walk along the bank is closed");
        assert!(!water.blocks(900.0, 640.0), "only where the water is");
        assert!(!water.blocks(1100.0, 500.0), "the ledges above it stay open");
    }

    #[test]
    fn cutting_the_supply_opens_the_bank_and_changes_the_art() {
        let object = water_obj();
        let mut water = supply();
        assert_eq!(water.state_index(), 0, "wod1 while it runs");
        assert!(water.cut(&object));
        assert!(!water.cut(&object), "once only");
        assert!(!water.flowing());
        assert!(!water.blocks(1100.0, 640.0), "the bank is walkable after the cut");
        assert_eq!(water.state_index(), 1, "the still pool (wod2) draws instead");
    }

    #[test]
    fn running_water_refuses_a_step_into_it_and_allows_one_out() {
        let water = supply();
        assert!(water.allows_step(900.0, 940.0, 640.0), "the bank short of the water is walkable");
        assert!(!water.allows_step(940.0, 1000.0, 640.0), "stepping into the flow is not");
        assert!(water.allows_step(1000.0, 1400.0, 640.0), "stepping back out of it always is");
        assert!(water.allows_step(940.0, 1000.0, 500.0), "and the ledges above the flow are open");
    }

    #[test]
    fn a_held_boulder_waits_on_the_ground_for_the_switch_it_names() {
        // The level hangs its three a few tens of px over the cliff:
        // their authored position is where they are DROPPED from, so
        // they wait on the step under it. They do not float.
        let object = boulder_obj();
        let terrain = terrain();
        let mut stone = Boulder::from_placed(3, &object, (58, 58), &terrain, 700.0).unwrap();
        assert!(Boulder::is_boulder(&object));
        assert_eq!(Boulder::waits_for(&object), Some("K_GEN1"));
        assert_eq!(stone.target, 1308.0, "and it knows the x it is to stop at");
        assert!(
            stone.held() && terrain.support(stone.centre, stone.foot_line, 0.5).is_some(),
            "on the rock, not in the air at 250"
        );
        assert!(stone.foot_line > 250.0 && stone.foot_line < 320.0, "on the step under it, at {}", stone.foot_line);
        for _ in 0..(2.0 / PHYS_DT) as u32 {
            stone.step(&object, PHYS_DT, &terrain, 700.0, &Tunables::default());
        }
        assert!(
            stone.held() && terrain.support(stone.centre, stone.foot_line, 0.5).is_some(),
            "held means held: nothing moves it on its own"
        );
        assert!(!stone.seated, "waiting is not the same as standing up");
    }

    #[test]
    fn a_released_boulder_rolls_to_the_x_its_placement_names_and_stands() {
        let object = boulder_obj();
        let terrain = terrain();
        let mut stone = Boulder::from_placed(3, &object, (58, 58), &terrain, 700.0).unwrap();
        assert!(stone.release(&object));
        assert!(!stone.release(&object), "released once");

        // Its route is the level's own rock: off the step it waits on, down
        // into the notch in front of its waterfall, to its own across.
        assert!(settle(&mut stone, &object, &terrain), "it comes to rest");
        assert_eq!(stone.centre, 1308.0, "at the x of its own placement");
        assert_eq!(stone.foot_line, 313.0, "on the notch floor under its fall");
        assert!(stone.seated);
        assert_eq!(stone.current_frame(&object).0, 0, "standing holds its rest frame");
        let platform = stone.platform().expect("a standing boulder is solid (A_STAND)");
        assert_eq!(platform[0].top, (stone.foot_line - stone.height) as i32, "its top, not its foot, is the platform");
        assert_eq!(stone.state, object.anims.iter().position(|anim| anim.state == STAND_STATE).unwrap());
    }

    /// `kamien_k1` as the cook packed it: one stone in eight poses, each
    /// frame its own size — 62×48 at rest, up to 64×58 mid-roll.
    fn kamien_sheet() -> SpriteSheet {
        let boxes: [(u32, u32); 8] = [(62, 48), (58, 58), (60, 56), (64, 48), (58, 54), (54, 58), (60, 50), (62, 48)];
        SpriteSheet {
            name: "kamien_k1".into(),
            png: "sheets/kamien_k1.png".into(),
            size: SizeU32 { width: 478, height: 58 },
            frames: boxes
                .into_iter()
                .enumerate()
                .map(|(index, (water, height))| SpriteFrame {
                    left: (index as u32) * water,
                    top: 0,
                    width: water,
                    height,
                    ink: None,
                    anchor: Point { left: (water / 2) as i32, top: height as i32 - 1 },
                    source_anchor: Point { left: 0, top: 0 },
                    water_line: None,
                })
                .collect(),
        }
    }

    #[test]
    fn a_standing_stone_is_a_platform_at_the_top_it_is_drawn_at() {
        let object = boulder_obj();
        let sheets = [kamien_sheet()];
        let (water, height) = Boulder::standing_box(&object, &sheets).expect("its standing pose");
        assert_eq!((water, height), (62, 48), "the stone's rest pose, not the tallest of its rolling poses");

        // …and that is the body it presents: a lion standing on it is on
        // the stone he can see, not a few px of air above it.
        let terrain = terrain();
        let mut stone = Boulder::from_placed(3, &object, (water, height), &terrain, 700.0).unwrap();
        assert!(stone.release(&object));
        assert!(settle(&mut stone, &object, &terrain), "it comes to rest in its notch");
        let drawn = stone.current_frame(&object).0;
        assert_eq!(
            (stone.width, stone.height),
            (sheets[0].frames[drawn].width as f32, sheets[0].frames[drawn].height as f32),
            "as big as the frame it stands and draws"
        );
        let platform = stone.platform().expect("a standing boulder is solid (A_STAND)");
        assert_eq!(
            platform[0].top,
            (stone.foot_line - 48.0) as i32,
            "the top of the stone as it is drawn, not of a rolling pose 10 px taller"
        );
    }

    /// …and the same stone's own SIDES answer the same authored word rather
    /// than this module's own idea of what a stone is: held or rolling it
    /// presents nothing, seated it presents both of its faces, and
    /// taking the word out of its `A_STAND` takes the faces with it.
    #[test]
    fn a_stone_presents_its_faces_only_while_its_state_says_solid() {
        let mut object = boulder_obj();
        let terrain = terrain();
        let mut stone = Boulder::from_placed(3, &object, (62, 48), &terrain, 700.0).unwrap();
        assert!(stone.side_walls(&object).is_none(), "held: `A_STOP` writes no word");
        assert!(stone.release(&object));
        assert!(stone.side_walls(&object).is_none(), "rolling: `A_GO` writes none either");
        assert!(settle(&mut stone, &object, &terrain), "it comes to rest in its notch");
        let faces = stone.side_walls(&object).expect("seated: `A_STAND` writes SOLID");
        assert_eq!(faces.len(), 2, "both of its sides");
        assert!(
            faces.iter().all(|water| (water.bottom - stone.foot_line).abs() < 0.01),
            "each face runs down to its feet"
        );
        let stand = object.anims.iter().position(|anim| anim.state == STAND_STATE).unwrap();
        object.anims[stand].solid = None;
        assert!(stone.side_walls(&object).is_none(), "the word is the authority, not the shape");
    }

    /// Which objects are bodies at all is not a list this engine keeps:
    /// it is the SOLID-family word of the state each one is IN, carried
    /// verbatim through the cook as `ObjectAnim::solid` and read the way
    /// the reference build reads it — the stone is a body while it is
    /// seated and nothing while it is held or rolling, the animals are
    /// bodies while they run, bite or are hurt and nothing once they are
    /// dead, and the fish was never one at all.
    #[test]
    fn only_a_state_that_writes_a_solid_word_is_a_body() {
        assert_eq!(solid_word(Some("SOLID")), Some(true), "a seated stone");
        assert_eq!(solid_word(Some("SOLID2")), Some(true));
        assert_eq!(solid_word(Some("SEMI_SOLID")), Some(false), "a running animal");
        assert_eq!(solid_word(None), None, "no word, no body");
        assert_eq!(solid_word(Some("DANGER")), None, "the fish's flag is not a body");
    }

    /// What the meeting does, from that same function: a body that does
    /// not give way is paid the whole overlap, one that gives way a fifth
    /// of it, and a touch of 5 px or less moves nobody at all. This is
    /// the law that had closed the top boulder station: the spider
    /// hanging over that step overlapped the lion 32 px sideways while
    /// their boxes did not meet top to bottom at all, and the old engine
    /// shoved him the whole 32 px — off the step's own edge, and the stone
    /// gesture is planted-feet work.
    #[test]
    fn a_body_that_gives_way_gives_a_fifth_and_a_touch_nothing() {
        assert_eq!(body_push(true, 32.0), 32.0, "the stone he walks into");
        for (overlap, shove) in [(32.0, 6.4), (10.0, 2.0), (6.0, 1.2)] {
            assert!((body_push(false, overlap) - shove).abs() < 1e-4, "{overlap} px");
        }
        assert_eq!(body_push(false, 5.0), 0.0, "5 px is a brush, not a shove");
        assert_eq!(body_push(false, 4.0), 0.0, "as the spider's 4 px were");
    }

    #[test]
    fn the_roll_frames_are_fed_by_the_distance_travelled() {
        let object = boulder_obj();
        let terrain = terrain();
        let mut stone = Boulder::from_placed(3, &object, (58, 58), &terrain, 700.0).unwrap();
        stone.release(&object);
        let mut seen = Vec::new();
        for _ in 0..(6.0 / PHYS_DT) as u32 {
            if stone.step(&object, PHYS_DT, &terrain, 700.0, &Tunables::default()) {
                break; // standing: it holds its rest frame again
            }
            let (frame, _) = stone.current_frame(&object);
            if seen.last() != Some(&frame) {
                seen.push(frame);
            }
        }
        assert!(seen.len() > 2, "the BY_X cycle advances as it rolls: {seen:?}");
        assert!(seen.iter().all(|frame| *frame < 8), "and stays inside the authored cycle");
    }

    #[test]
    fn every_boulder_of_the_head_closes_one_waterfall() {
        // The three placements, their three stop across, the level's own three
        // falls: each boulder ends up lying across a different one.
        let terrain = terrain();
        let mut all = falls();
        assert_eq!(all.len(), 3, "the level's three waterfalls");
        let mut closed = Vec::new();
        for (index, (across, line, stop, sheet)) in
            [(1360, 250, 1308, "kamien_k1"), (1420, 200, 1218, "kamien_k2"), (1460, 150, 1115, "kamien_k3")]
                .into_iter()
                .enumerate()
        {
            let object = boulder_like(across, line, stop, sheet);
            let mut stone = Boulder::from_placed(index, &object, (58, 58), &terrain, 700.0).unwrap();
            assert!(stone.release(&object));
            assert!(settle(&mut stone, &object, &terrain), "boulder {index} comes to rest");
            assert_eq!(stone.centre, stop as f32, "boulder {index} stops at its own x");
            assert!(
                terrain.support(stone.centre, stone.foot_line, 0.5).is_some(),
                "boulder {index} stands on the rock at its stop x"
            );
            let closed_by: Vec<usize> = all
                .iter()
                .enumerate()
                .filter(|(_, fall)| fall.plugged_by(&stone))
                .map(|(other_index, _)| other_index)
                .collect();
            assert_eq!(closed_by.len(), 1, "boulder {index} closes exactly one waterfall");
            assert!(all[closed_by[0]].cut(), "and it is still running until then");
            closed.push(closed_by[0]);
        }
        closed.sort_unstable();
        assert_eq!(closed, [0, 1, 2], "the three boulders close the three falls");
        assert!(all.iter().all(|fall| !fall.flowing()));
    }

    #[test]
    fn one_station_works_only_on_the_stone_it_stands_at() {
        // The level's own three boulders, each on its own step of the cliff
        // head: standing at one must never put the other two in reach.
        let terrain = terrain();
        let stones: Vec<Boulder> =
            [(1360, 250, 1308, "kamien_k1"), (1420, 200, 1218, "kamien_k2"), (1460, 150, 1115, "kamien_k3")]
                .into_iter()
                .map(|(across, line, stop, sheet)| {
                    let object = boulder_like(across, line, stop, sheet);
                    Boulder::from_placed(0, &object, (58, 58), &terrain, 700.0).unwrap()
                })
                .collect();
        assert!(stones[0].foot_line > stones[1].foot_line && stones[1].foot_line > stones[2].foot_line);

        // Standing at one of them, facing it: that one, and only it.
        for (index, stone) in stones.iter().enumerate() {
            let (lion_centre, lion_foot_line) = (stone.centre + 40.0, stone.foot_line);
            let also: Vec<usize> = stones
                .iter()
                .enumerate()
                .filter(|(_, stone)| stone.pry_reach(lion_centre, lion_foot_line, true, &Tunables::default()).is_some())
                .map(|(other_index, _)| other_index)
                .collect();
            assert_eq!(also, [index], "the station at stone {index} reaches stone {index} and nothing else");
        }
        // A station above every step reaches nothing at all: the press
        // answers the stone the lion is at, not the nearest one anywhere.
        assert!(
            stones.iter().all(|stone| stone.pry_reach(1500.0, 120.0, true, &Tunables::default()).is_none()),
            "a press above the cliff head answers nothing"
        );
    }

    #[test]
    fn a_boulder_outside_the_columns_closes_nothing() {
        // The rule is the column, not "a stone came to rest anywhere":
        // one seated on the bank beside the falls leaves the water running.
        let terrain = Terrain::from_polylines(&[vec![pt(1000, 608), pt(1400, 608)]], 700.0);
        let all = falls();
        let object = boulder_like(1360, 600, 1400, "kamien_k1");
        let mut stone = Boulder::from_placed(0, &object, (58, 58), &terrain, 700.0).unwrap();
        stone.release(&object);
        assert!(settle(&mut stone, &object, &terrain));
        assert_eq!(stone.centre, 1400.0);
        assert!(all.iter().all(|fall| !fall.plugged_by(&stone)));
    }

    #[test]
    fn the_members_of_a_group_are_one_waterfall() {
        let placed = fall_members((1190, 600));
        let members: Vec<usize> = (0..3).collect();
        let mut fall = Waterfall::from_members(&members, &placed, |index| Some(fall_box(&placed[index])))
            .expect("the group's water member");
        assert_eq!(fall.header, pt(1190, 600));
        assert_eq!(
            (fall.left, fall.right, fall.top, fall.bottom),
            (1275.0, 1325.0, 302.0, 651.0),
            "the column the level draws for this header"
        );
        assert!(fall.has_member(1) && !fall.has_member(7));
        assert!(fall.flowing());
        assert!(fall.cut());
        assert!(!fall.cut(), "cut once, and its members stop being drawn");
        assert!(!fall.flowing());
    }

    #[test]
    fn the_water_of_a_running_column_wraps_at_the_art_s_own_repeat() {
        let placed = fall_members((1190, 600));
        let members: Vec<usize> = (0..3).collect();
        let mut fall = Waterfall::from_members(&members, &placed, |index| Some(fall_box(&placed[index])))
            .expect("the group's water member");
        let repeat = COLUMN_PATTERN_PX as f32;
        assert_eq!(fall.bottom - fall.top, 349.0, "the authored STRUMIEN strip is 349 px tall");

        // Half a second at 100 px/stone is 50 px of water: the scroll is
        // kept inside one repeat of the art, the only distance at which
        // starting again does not move the chevrons.
        const STEPS: u32 = 60;
        let want = (STEPS as f32 * PHYS_DT * 100.0) % repeat;
        for _ in 0..STEPS {
            fall.step(PHYS_DT, 100.0);
        }
        assert!(
            (fall.column_scroll() - want).abs() < 0.01,
            "half a second of water: {} (want {want})",
            fall.column_scroll()
        );
        // A minute later it is still inside that repeat: the column draw
        // never runs out of art and never jumps.
        for _ in 0..STEPS * 120 {
            fall.step(PHYS_DT, 100.0);
            assert!((0.0..repeat).contains(&fall.column_scroll()));
        }

        // The engine's own rate is the authored `speed=6` of the group
        // read as pattern repeats a second.
        assert_eq!(COLUMN_SPEED_PX_PER_S, repeat * 6.0);

        // A fall that was cut keeps its picture: the water does not run.
        let mut second_group = Waterfall::from_members(&members, &placed, |index| Some(fall_box(&placed[index])))
            .expect("the same group again");
        second_group.step(PHYS_DT, 100.0);
        let held = second_group.column_scroll();
        assert!(second_group.cut());
        for _ in 0..120 {
            second_group.step(PHYS_DT, 100.0);
        }
        assert_eq!(second_group.column_scroll(), held, "a closed fall's water stands still");
    }

    #[test]
    fn a_group_without_its_water_is_not_a_waterfall() {
        let mut placed = fall_members((1190, 600));
        placed.retain(|object| object.kind.eq_ignore_ascii_case(SPLASH_KIND));
        let members: Vec<usize> = (0..placed.len()).collect();
        assert!(Waterfall::from_members(&members, &placed, |index| Some(fall_box(&placed[index]))).is_none());
    }
}
