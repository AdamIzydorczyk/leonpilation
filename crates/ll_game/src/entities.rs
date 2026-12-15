//! The level's own living things, in one place (moved out of `main.rs` intact,
//! docs/archive/REFACTOR-PLAN.md P1): the balloon, the question-mark box, the
//! crown, the tool wind-up and the pickaxe's chisel pass — each read from its
//! placement's authored record, each keeping its own small clock. The physics
//! of the lion and the animals lives elsewhere; these are the things the level
//! PLACES that answer a touch.

use std::collections::BTreeMap;

use ll_cook::manifest::{PlacedObject, Region, StateTimeline};

use crate::creatures;
use crate::items::{Inventory, ItemKind};
use crate::level_build::is_crown;
use crate::lion::{ChiselZone, Lion, PHYS_DT};
use crate::playback::find_timeline;
use crate::rows::{self, TIME_FEED_SCALE, state_ticks};
use crate::tunables::Tunables;

/// One of the tool states the level writes for its tool key at
/// nothing: the wind-ups (`A_KAMIEN_PR` / `A_KILOF_PR`) and, on the
/// levels that name one, the single pour of `A_KONEWKA`. The state's
/// own rows and the wall-clock length they run at, read the same way as
/// every other authored one-shot here (`rows::state_ticks`). The `_PR`
/// rows end back at their first frame, so playing the list once and
/// holding its last entry IS the pose: the tool out, waiting — and the
/// record says so, its only exits are the key releases (`!K_FIRE`).
/// `A_KONEWKA` is the other kind: its rows do not come back and its
/// only exit is `AC_BREAK_NEXT` — the state IS its rows, run once.
/// `runs_out` carries that difference straight off the record.
#[derive(Clone, Debug)]
pub(crate) struct WindUp {
    pub(crate) state: &'static str,
    pub(crate) timeline: StateTimeline,
    pub(crate) seconds: f32,
    pub(crate) ticks: i64,
    pub(crate) runs_out: bool,
}

/// Read the tool states out of the level's own lion script, keyed by the
/// tool each one's raiser asks for: `A_KAMIEN_PR(1)=K_FIRE,K_F3` is the
/// stick's and `A_KILOF_PR(1)=K_FIRE,K_F4` the pickaxe's; ZARIA.02
/// writes `A_KONEWKA(1)=K_FIRE,K_F3` for its watering can — the same
/// third belt slot as the stick, and that level's own belt art paints
/// the can in it (`items::ItemKind`, compared 2026-12-03). A level
/// whose script has none of these has no wind-up, and this engine
/// invents no pose for it — the key stays silent, as it was before.
pub(crate) fn load_wind_ups(anims: &[StateTimeline]) -> BTreeMap<ItemKind, WindUp> {
    let mut out = BTreeMap::new();
    for (state, sheet, tool) in [
        ("A_KAMIEN_PR", "stone", ItemKind::Stick),
        ("A_KILOF_PR", "use", ItemKind::Pickaxe),
        ("A_KONEWKA", "water", ItemKind::WateringCan),
    ] {
        if let Some(tl) = find_timeline(anims, state, sheet) {
            let ticks = state_ticks(tl, TIME_FEED_SCALE);
            out.insert(
                tool,
                WindUp {
                    state,
                    timeline: tl.clone(),
                    seconds: ticks as f32 * PHYS_DT,
                    ticks,
                    // The record's own end: a state naming
                    // `AC_BREAK_NEXT` toward standing IS its rows; one
                    // naming key releases is a held pose.
                    runs_out: tl
                        .transitions
                        .iter()
                        .any(|(to, _, cond)| to == "A_DRAP" && cond.contains("AC_BREAK_NEXT")),
                },
            );
        }
    }
    out
}

/// What a balloon gives: the number the reference build read out of
/// the original's own pickup path, +32 and never past the full 100
/// (PR-536).
pub(crate) const BALLOON_ENERGY: f32 = 32.0;

/// A balloon: the level's `BAL` placement, and whether it has popped.
/// Popping is the reference build's shipped pickup rule (PR-536, read
/// out of the original's own pickup path): the balloon is taken only
/// when the lion's energy is not already full, and it gives +32, never
/// past 100 — and its authored `A_DEAD` (`bal_dym`) is the pop.
#[derive(Clone, Debug)]
pub(crate) struct Balloon {
    pub(crate) src_index: usize,
    pub(crate) centre: f32,
    pub(crate) foot_line: f32,
    /// Whether it has popped, and the ticks of the pop state left to
    /// draw. The balloon's own hit point is its `pos` + (10,10), the
    /// offset the original's pickup code puts on it.
    pub(crate) popped: Option<f32>,
    /// The words its own `A_DEAD` writes on its rows — RAN.01's is
    /// `6,100,GEN K_GEN2`, the very word the lion's flight asks for a
    /// landing — armed as delays from the pop's first row, at the clock
    /// its art plays at, so each lands on the tick its row draws.
    pub(crate) pop_signals: Vec<(f32, String)>,
}

impl Balloon {
    /// Which of its own authored states it is showing: the `A_DEAD`
    /// burst while its rows run, the hanging balloon otherwise. The
    /// same test the step uses when it starts the pop, so the rows
    /// drawn are the rows the animator holds.
    pub(crate) fn showing(&self, object: &PlacedObject) -> usize {
        if self.popped.is_none() {
            return 0;
        }
        object.anims.iter().position(|anim| anim.state == "A_DEAD").unwrap_or(0)
    }
}

/// The pop state's wall-clock length, read from its own rows at the
/// same clock the level's object art plays at: the art and the state
/// end together.
pub(crate) fn balloon_pop_seconds(objects: &[PlacedObject], object_index: usize, fallback: f32) -> f32 {
    objects[object_index]
        .anims
        .iter()
        .find(|anim| anim.state == "A_DEAD")
        .map_or(1.0, |anim| creatures::anim_seconds(anim, fallback))
}

/// The words a popped balloon's own `A_DEAD` writes, as delays from the
/// pop: `GEN <command>` rows reach the world on the clock that state's
/// art plays at (`object_row_start_seconds`), which is the clock its
/// rows are drawn at — so the word lands on the same tick its row is
/// on screen. RAN.01's is row 6, `K_GEN2`, the word its flight reads as a
/// landing (the RAN.01 census answer 5 read the popped balloon as what lands
/// a riding lion); WHETHER it is raised at all is the meet's law, not this
/// reader's — `combat::answer_the_balloons` raises it at a lion on foot and
/// at no lion who is riding, since the word of 2026-12-10.
pub(crate) fn pop_signal_delays(objects: &[PlacedObject], object_index: usize) -> Vec<(f32, String)> {
    let Some(dead) = objects[object_index].anims.iter().find(|anim| anim.state == "A_DEAD") else {
        return Vec::new();
    };
    dead.signals
        .iter()
        .map(|(row, word)| (rows::object_row_start_seconds(dead, *row, rows::TIME_FEED_SCALE), word.clone()))
        .collect()
}

/// A question-mark box: the level's `SURPRISE` placement, the picks it
/// was authored with, and whether one is being used up right now.
///
/// The MEET is pinned by the original — the whole pickup verb (0x3db90
/// `GRABOBJ`/`KORONA`/`GWIAZDKI`) reaches these boxes through the same
/// `rect_class_answer` test as the fruit and the tools, and the level
/// places a `GWIAZDKI` sparkle set at each box, which is what its art
/// shows. So is the CYCLE: the class's own script answers the meet
/// signal `K_GEN1` from `A_IDLE` with `A_WAIT`, and `A_WAIT` ends at the
/// level's own `time=350` and goes back to `A_IDLE` — a box that still
/// has a pick in it is ready again 350 ms later. And so is the COUNT:
/// `0x3e6b6: cmp [obj+0xf2],0` makes a box with none do nothing, and
/// `0x3e733: mov [obj+0xf2],edi; dec edi; mov [obj+0xf2],edi` spends
/// one per pick, and on the last one `0x3e742: movl $-1,[obj+0xad]` —
/// a `-1` written into the object's own energy field, the same field
/// the animals' authored `energy=` puts a number into. That is how the
/// box ends: by the same law any object with no energy ends by.
///
/// The REWARD is not in the box's own class: its property reader
/// (`0x3e5e0`) takes `sample=`, `effects=`, `count=` and `div=`
/// (`PlacedObject::power`), and what the letters of `effects=` mean is
/// not readable (see `powerups`). What the boxes give is written in the
/// game's instruction book, and this engine draws from it: see
/// `powerups`, and `power_effects` for which of those effects a given
/// level can honour.
#[derive(Clone, Debug)]
pub(crate) struct SurpriseBox {
    pub(crate) src_index: usize,
    pub(crate) centre: f32,
    pub(crate) foot_line: f32,
    /// Picks left in this box, exactly as authored (`count=`), doubled
    /// when the game's difficulty word is set (`0x3e657: add ebx,ebx`).
    pub(crate) charges: u32,
    /// Whether the lion's body is in the box right now — kept every tick,
    /// because a MEET is the event a pick answers, and a meet is a
    /// crossing, not a duration (see [`Self::arrives`]).
    in_contact: bool,
    /// Seconds of the box's own `A_WAIT` left. ENGINE LAW in one part
    /// only: that state's single row is the pacing hold `0,100`, which
    /// on this engine's rules keeps the picture it was standing on, so a
    /// box mid-pop is drawn holding still (`NO_ART_FRAME` has no picture
    /// of its own to draw). The 350 ms and the state are the level's.
    pub(crate) waiting: Option<f32>,
}

impl SurpriseBox {
    /// Whether a pick is being used up: the box neither chooses again
    /// nor changes picture while its own `A_WAIT` runs.
    pub(crate) fn popping(&self) -> bool {
        self.waiting.is_some()
    }

    /// ONE MEET, ONE PICK. Asks whether this tick is the START of a meet:
    /// true once, when the lion's body comes into the box, and not again
    /// until it has left and come back. Asked every tick, popping or not,
    /// because the meet is what a pick answers and a meet is a crossing,
    /// not a duration.
    ///
    /// WHY: the class's own script re-arms the box at its `time=` (350 ms)
    /// and the original pays the next touch it finds — so a lion who
    /// touches the box and stays in it, which is what a balloon does to a
    /// 40 px box at 90 px/s, spends two picks in one pass and the user
    /// reads that as the box giving its reward twice (2026-12-07:
    /// "surprise boxes seems give rewards twice"). Measured on RAN.01's
    /// own keys, that is exactly what happened: each of the three boxes on
    /// the sky route opened twice, at x=4 680, 7 680 and 10 680, and each
    /// then went out of existence because its authored `count=1` doubled to
    /// 2 by the level's own easy word. One meet, one pick, is the same law
    /// this engine already runs for the balloon's shell (`answer_blow`'s
    /// window) and for the volcano class (the per-eruption `burned` word):
    /// the event is the crossing, and one crossing is paid once. The
    /// doubled count still stands, and is still reachable — two passes of
    /// the same box, or a second player's pass, draw the second pick.
    pub(crate) fn arrives(&mut self, touching: bool) -> bool {
        let arrived = touching && !self.in_contact;
        self.in_contact = touching;
        arrived
    }

    /// Use a pick up: the box spends what it has and starts its own
    /// `A_WAIT`, which is the level's `time=` long; when that pop has
    /// played out, [`Self::tick`] ends the box.
    ///
    /// THE COLLECTED BOX IS A SPENT BOX. RAN.01 writes `count=2` on all
    /// five of its boxes, so read literally each one stands ready for a
    /// second meet 350 ms after the first — and the sixteenth word was
    /// at exactly what that looks like on screen: "question marks/suprise
    /// boxes should disappeard after collect" (2026-12-08). CITED, NOT
    /// DROPPED: that `count=`, and the original's
    /// `0x3e742: movl $-1,[obj+0xad]` — the box writing its own end when
    /// its picks are out. What this engine moves is which pick is the
    /// last one: the one the lion actually took. The second pick was
    /// never reachable in play — one meet, one pick is already the law
    /// ([`Self::arrives`], and the same word's earlier half) and a
    /// level's route passes a box once — while the standing, still
    /// turning box was reachable, and the player reads it as a box that
    /// was never collected. The authored count is still read, still
    /// logged at the load, and still what the difficulty word doubles: it
    /// is the box's capacity, not a debt the level holds the player to.
    pub(crate) fn spend(&mut self, pop_seconds: f32) {
        self.charges = 0;
        self.waiting = Some(pop_seconds);
    }

    /// One physics tick of the pop. True when the box has just finished
    /// its last one with nothing left in it — the point at which the
    /// original's `-1` in the box's own energy field makes it gone.
    pub(crate) fn tick(&mut self, dt: f32) -> bool {
        let Some(left) = &mut self.waiting else {
            return false;
        };
        *left -= dt;
        if *left > 0.0 {
            return false;
        }
        self.waiting = None;
        self.charges == 0
    }
}

/// The level's question-mark boxes (`SURPRISE`). Their `A_IDLE` rows are
/// the turning of the box; what a box holds and spends is `SurpriseBox`.
pub(crate) fn is_surprise_box(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("SURPRISE")
}

/// How long a box's pop holds it, read off the level's own record: the
/// `time=` word written on the box's `A_WAIT` state (ZARIA.01's two
/// boxes both write 350 ms). A box whose state says no time pops for no
/// time — this engine invents no pacing.
pub(crate) fn box_pop_seconds(objects: &[PlacedObject], object_index: usize) -> f32 {
    objects[object_index].anims.iter().find(|anim| anim.state == "A_WAIT").and_then(|anim| anim.time).unwrap_or(0)
        as f32
        / 1000.0
}

/// The level's balloons, read off its `BAL` placements. ZARIA.01 places
/// six; a level that places none has none.
pub(crate) fn level_balloons(objects: &[PlacedObject]) -> Vec<Balloon> {
    objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.kind.eq_ignore_ascii_case("BAL"))
        .map(|(object_index, object)| Balloon {
            src_index: object_index,
            centre: object.pos.left as f32,
            foot_line: object.pos.top as f32,
            popped: None,
            pop_signals: Vec::new(),
        })
        .collect()
}

/// The question-mark boxes, read off the level's `SURPRISE` placements
/// and the counts those same placements authored. `easy` is the game's
/// difficulty word: the original doubles every box's authored `count=`
/// when it is set — `0x3e64e: mov eax,ds:0xa9ab4; test eax,eax; 0x3e657:
/// mov ebx,[obj+0xf2]; add ebx,ebx; mov [obj+0xf2],ebx` — which is the
/// instruction book's "a second time on the easy setting". A box that
/// authored no `count=` has no picks: the engine gives it none.
pub(crate) fn level_surprises(objects: &[PlacedObject], easy: bool) -> Vec<SurpriseBox> {
    objects
        .iter()
        .enumerate()
        .filter(|(_, object)| is_surprise_box(object))
        .map(|(object_index, object)| {
            let authored = object.power.as_ref().map_or(0, |power| power.count.max(0) as u32);
            SurpriseBox {
                src_index: object_index,
                centre: object.pos.left as f32,
                foot_line: object.pos.top as f32,
                charges: if easy { authored * 2 } else { authored },
                in_contact: false,
                waiting: None,
            }
        })
        .collect()
}

/// A crown: the level's `KORONA` placement. What it does is written in
/// its own state record — `A_IDLE` is ONE standing frame behind a
/// `K_NEVER` gate, and its only transition is `A_TWIST` raised by
/// `K_GEN1`, the signal the original raises when the lion's box meets
/// the object's (the reference build grounds exactly these four classes
/// on it: BALONIK, DRABINKA, KATAPULT, KORONA). `A_TWIST` is 31 rows of
/// 200 ms and — read again for the picture, because the player asked
/// where its turning had gone — it writes NO gate and NO transition of
/// its own: the state has no way out, so those rows are simply what a
/// reached crown does, over and over, at the row clock. `A_DEAD` names no
/// frame at all, so the crown is never taken and never removed: it hangs
/// where it hangs, stands until he reaches it, and turns afterwards.
///
/// ENGINE LAW: what that marks is a checkpoint. The touch writes the
/// crown's spot into the game's respawn point, and that is where a
/// spent life comes back instead of the level start. Nothing in the
/// crown's data says "checkpoint" — it says the crown answers the touch
/// with an animation that has no way back out of it, and takes nothing
/// else, which is what a thing in a level does when its job is to be
/// reached — and the player's word for it is the one this engine runs
/// with.
#[derive(Clone, Debug)]
pub(crate) struct Crown {
    pub(crate) src_index: usize,
    pub(crate) centre: f32,
    pub(crate) foot_line: f32,
    /// Whether he has reached it. The record makes `A_TWIST` a state
    /// with NO way out — no gate, no transition line of its own — so
    /// once the meet has raised it, the crown's rows are what it is
    /// doing, and they run on: 31 frames of 200 at the row clock, over
    /// and over. A reached crown turns; an unreached one stands.
    pub(crate) turned: bool,
    /// The animal whose stage this crown belongs to, by its placement
    /// index: `Some` for a crown that stands in the arena of a bird
    /// whose own record writes a fight (`level_crowns`, and the words
    /// it answers). Since the thirty-first word (2026-12-08) this names
    /// TWO things, and nothing hides the crown: the place the level's
    /// ride is set down at is this crown's own place
    /// (`lib::the_plate_the_levels_bird_waits_on` — "before boss fight
    /// lion should land exacly in place where is crown check point"),
    /// and the stage's END — the bird flown out of his own leaving
    /// states — is what restores a part of the level's crown, which is
    /// what the interface then stands at the middle of the view
    /// ("when boss fly out should appears crown but hud element, it
    /// should appears after boss fight", with the cooked `hud/korona.png`
    /// pasted). CITED, NOT DROPPED: the eleventh word's reading —
    /// "after a while, it should stop, and a crown animation should
    /// appear" — hid this crown until its stage ended and paid the part
    /// on the meet of the appeared crown; the thirty-first word settled
    /// that the checkpoint stands where it stands from the first frame
    /// and the reward is the interface's, asked by the stage's end.
    /// Until that stage ends the meet marks the checkpoint and turns the
    /// crown as any other crown's does, and asks nothing else: the
    /// fight holds the ground.
    pub(crate) waits_for: Option<usize>,
    /// The wall this crown waits behind, by its placement index — a
    /// DIFFERENT thing from `waits_for` above, and named apart because the
    /// two rulings are apart. Set when the level's own records place a
    /// wall set piece (`gadgets::is_wall_rock`): such a crown is not
    /// drawn and marks no checkpoint until that wall's chain has reached
    /// the state it never leaves (`gadgets::wall_is_down`), and the
    /// moment it has, the crown stands where the level placed it. His
    /// words of 2026-12-15, of the wall at ENA.03's passage: "eventually
    /// the entire structure should collapse, unlocking the passage. In its
    /// place, a crown with a checkpoint should appear (currently the
    /// object is transparent, and the crown is visible at all times)".
    /// CITED AS THE BOUNDARY of the thirty-first word below
    /// `waits_for`: that word refuses to hide an ARENA crown, and it
    /// stands untouched — this is not a stage's end but a set piece's
    /// fall, which the owner names himself. Reached by one placement in
    /// this repository: `SKALA` is placed by ENA.03 alone (the census
    /// `gadgets::is_wall_rock` cites), so every other staged level's
    /// crowns — RAN.01's three, ZARIA.01's, ZARIA.02's — are drawn and
    /// marked from the first frame exactly as before.
    pub(crate) waits_for_wall: Option<usize>,
    /// Whether this stage's end has already paid its part of the
    /// level's crown. One stage, one part: the payment is edge-less as
    /// a question but paid once, like every other won thing here.
    pub(crate) prize_paid: bool,
}

impl Crown {
    /// Whether this crown still stands behind a wall that has not come
    /// down: hidden, unturnable, marking nothing (`waits_for_wall`,
    /// `open_the_fallen_walls_crowns`). Every crown of every level that
    /// places no wall set piece answers `false` from the first frame.
    pub(crate) fn waits_behind_a_wall(&self) -> bool {
        self.waits_for_wall.is_some()
    }

    /// Which of its own authored states it is showing: the `A_TWIST`
    /// its record raises for the meet, once that meet has happened, and
    /// the one standing frame it is otherwise. This is the same test the
    /// step uses to start that state, so the rows drawn and the rows
    /// the animator holds are always the same rows.
    pub(crate) fn showing(&self, object: &PlacedObject) -> usize {
        if !self.turned {
            return 0;
        }
        object.anims.iter().position(|anim| anim.state == "A_TWIST").unwrap_or(0)
    }
}

/// The crowns, read off the level's `KORONA` placements. ZARIA.01
/// places one, at (1510,620), hanging in the leaves above the path at
/// the foot of the rock.
pub(crate) fn level_crowns(objects: &[PlacedObject], props: &Tunables) -> Vec<Crown> {
    objects
        .iter()
        .enumerate()
        .filter(|(_, object)| is_crown(object))
        .map(|(object_index, object)| {
            let waits_for = stage_the_bird_waits_on(objects, object, props);
            Crown {
                src_index: object_index,
                centre: object.pos.left as f32,
                foot_line: object.pos.top as f32,
                turned: false,
                waits_for,
                waits_for_wall: the_wall_it_waits_behind(objects, object),
                prize_paid: false,
            }
        })
        .collect()
}

/// THE WALL A CROWN STANDS BEHIND: the placement index of the level's own
/// wall set piece — the machine whose states write the `SOLID` words at a
/// passage (`gadgets::is_wall_rock`) — when the level places one, of that
/// level's crowns. Nothing is asked of the crown's own record, which names
/// no such wait: `KORONA` writes a parked `A_IDLE` behind `K_NEVER` and
/// keys `A_TWIST` to the meet, the same in every level. The ask is the
/// owner's, at the wall, and the condition is his set piece being there.
/// Measured over every cooked manifest (2026-12-15): `SKALA` is placed by
/// ENA.03 alone, and that level places exactly one crown at (1 500,350) —
/// so this names one pair, and no other staged level's crown is touched.
/// Where a level ever placed two walls the nearest to the crown is the one
/// named, by the authored x only; no distance of ours bounds the claim,
/// because none was asked for and none is measured here.
fn the_wall_it_waits_behind(objects: &[PlacedObject], crown: &PlacedObject) -> Option<usize> {
    objects
        .iter()
        .enumerate()
        .filter(|(_, object)| crate::gadgets::is_wall_rock(&object.kind))
        .min_by_key(|(_, wall)| (wall.pos.left - crown.pos.left).abs())
        .map(|(index, _)| index)
}

/// THE WALL'S FALL OPENS ITS CROWN. Asked every tick, beside the walk of
/// the machines themselves (`gadgets::tick_gadgets` — the same tick that
/// swaps the wall's faces at its state boundary in `reface_wall`): while
/// the wall's chain has not reached the state it never leaves, the crown
/// is hidden and unmarked (`present::placement_sprites` draws nothing for
/// it, `combat::answer_the_crowns` answers no meet); the tick it does, the
/// crown stands where the level placed it, on the wall's own clock and
/// with no delay of ours. The edge is said once, at info, because it is
/// the level's spine and its accepted logs should carry it.
pub(crate) fn open_the_fallen_walls_crowns(
    crowns: &mut [Crown],
    gadgets: &[crate::gadgets::Gadget],
    objects: &[PlacedObject],
) {
    for crown in crowns.iter_mut().filter(|crown| crown.waits_behind_a_wall()) {
        let Some(wall) = crown.waits_for_wall else { continue };
        let Some(gadget) = gadgets.iter().find(|gadget| gadget.src_index == wall) else { continue };
        let Some(object) = objects.get(gadget.src_index) else { continue };
        if !crate::gadgets::wall_is_down(object, gadget.state_index()) {
            continue;
        }
        crown.waits_for_wall = None;
        log::info!(
            "the wall at ({:.0},{:.0}) is down: the crown at ({:.0},{:.0}) stands where the level placed it, and a life lost from here comes back there",
            objects[wall].pos.left as f32,
            objects[wall].pos.top as f32,
            crown.centre,
            crown.foot_line
        );
    }
}

/// The animal whose stage this crown ends, by its placement index: the
/// one animal of this level whose OWN leaf writes a fight (RAN.01's
/// `SEP_RAN`) AND stands within the arena line of this crown — which is
/// how the centre crown of that level belongs to its bird while the sky
/// checkpoint 2 040 px west and the east crown 1 300 px east do not (the
/// measurement is `BOSS_ARENA_PX`'s). `None` says the crown stands as it
/// always did: it is in no such arena, which is every crown of every
/// other level this repository carries.
pub(crate) fn stage_the_bird_waits_on(
    objects: &[PlacedObject],
    crown: &PlacedObject,
    props: &Tunables,
) -> Option<usize> {
    objects
        .iter()
        .enumerate()
        .filter(|(_, object)| creatures::writes_its_own_fight(&object.anims, props.fallback_state_seconds))
        .find(|(_, bird)| (bird.pos.left as f32 - crown.pos.left as f32).abs() <= props.boss_arena_px)
        .map(|(index, _)| index)
}

/// THE PLACE THE RIDE IS SET DOWN AT IN A STAGE'S OWN ARENA: the x of the
/// crown that stands on that plate, when the level stood one there. The
/// user, 2026-12-08, at RAN.01: "before boss fight lion should land
/// exacly in place where is crown check point". The level's own placement
/// IS the checkpoint, so the set-down takes its place from it and not
/// from an arithmetic of the plate's end. Asked between the plate's west
/// end and the bird the arena belongs to, which is the same ground the
/// set-down may stand on at all (`lib::the_plate_the_levels_bird_waits_on`
/// keeps that guard for every reading of `begin`); `None` says the level
/// wrote no crown there, and the plate's own beginning is the answer, as
/// it is on every other level this repository carries.
pub(crate) fn stage_crown_across(
    objects: &[PlacedObject],
    bird: usize,
    plate_west: f32,
    before: f32,
    props: &Tunables,
) -> Option<f32> {
    objects
        .iter()
        .filter(|object| is_crown(object))
        .find(|crown| {
            stage_the_bird_waits_on(objects, crown, props) == Some(bird)
                && (crown.pos.left as f32) > plate_west
                && (crown.pos.left as f32) < before
        })
        .map(|crown| crown.pos.left as f32)
}

/// How long ONE turn of the crown's twist is, read from its own rows at
/// the clock its art plays at — the same law as the balloon's pop. Its
/// state names no end, so this is the PERIOD it repeats at, not a
/// countdown: reached, the crown keeps turning.
pub(crate) fn crown_twist_seconds(objects: &[PlacedObject], object_index: usize, fallback: f32) -> f32 {
    objects[object_index]
        .anims
        .iter()
        .find(|anim| anim.state == "A_TWIST")
        .map_or(1.0, |anim| creatures::anim_seconds(anim, fallback))
}

/// The clock for one pass: the span's authored milliseconds at a THIRD
/// of their face value. This one clock runs both the art cycle and the
/// pull, and they must end together — that is what makes the chop read
/// as the cause of the rise. Where the number comes from: the ÷4
/// state-feed scale this engine uses for states whose rows HOLD a pose
/// gives 53 px/s and reads as a scramble; the face value gives 13 px/s
/// and reads as a crawl (the reference build's own row grid, 100
/// row-units per ~28 ms, sits near 48 px/s, but its recorded climb
/// also hung at the top between pulls, which a face-value-only reading
/// of the rows cannot show). The scale is passed to `rows::ms_to_ticks`
/// as this pass's feed, an argument and not a spelling (the feed-scale
/// law: `docs/engine-conventions.md`, §The row clock has two feeds). A
/// third of the authored ms — 1 s a pull,
/// 40 px/s, the authored rock in ~6 s — is the setting that reads in
/// the window as the lion pulling himself up hand over hand.
pub(crate) const KILOF_ROW_MS_SCALE: f32 = 3.0;

/// What one pass of `A_KILOF`'s rows is worth: the loop the state writes
/// and the `m dx,dy` words inside it. The rows loop (`1,300,GOTO_REL 3`)
/// and the pull is written on a row of that loop, so a pass IS that span
/// of rows — rows `from..=to` of the timeline, the cycle the state plays
/// and re-plays — and the step IS what they command; neither the reach
/// of a pull nor its place in the cycle is the engine's. The clock is
/// the one authored figure the engine rescales (see `KILOF_ROW_MS_SCALE`).
pub(crate) fn chisel_pass(timeline: &StateTimeline, props: &Tunables) -> Option<ChiselPass> {
    let (at, target) = *timeline.loops.iter().find(|(row, target)| {
        timeline.moves.iter().any(|(chisel_move, _, _)| *chisel_move >= *target && *chisel_move <= *row)
    })?;
    let (from, to) = (target.min(at), target.max(at));
    let inside = |chisel_move: &(usize, i32, i32)| chisel_move.0 >= from && chisel_move.0 <= to;
    let span_ms: f32 = timeline.timeline[from..=to].iter().map(|(_, duration)| *duration as f32).sum();
    let ticks = rows::ms_to_ticks(span_ms, props.kilof_row_ms_scale);
    let drift_across: f32 = timeline
        .moves
        .iter()
        .filter(|chisel_move| inside(chisel_move))
        .map(|(_, move_across, _)| *move_across as f32)
        .sum();
    let drift_down: f32 = timeline
        .moves
        .iter()
        .filter(|chisel_move| inside(chisel_move))
        .map(|(_, _, move_down)| *move_down as f32)
        .sum();
    // WHERE the blow is, in ticks from the pass opening. The state's `m`
    // word IS the blow: it is the row that commands the displacement into
    // the rock, and the row its art draws fully extended into it. The
    // pruned span is played at `Tempo::Cycle` — uniform steps over the
    // retained rows — so that row begins at its fraction of the pass.
    // The ear heard the chip before the picture's blow (2026-11-30); the
    // state says where the blow is, so it is asked there.
    let rows = (to - from + 1) as i64;
    let blow = timeline.moves.iter().filter(|chisel_move| inside(chisel_move)).map(|chisel_move| chisel_move.0).min();
    let chop = match blow {
        Some(blow_row) => (((blow_row - from) as f64 * ticks as f64) / rows as f64).round() as i64,
        None => 0, // no authored blow row: there is nothing to catch up to
    };
    (ticks > 0 && drift_down < 0.0).then_some(ChiselPass { from, to, ticks, chop, step: (drift_across, drift_down) })
}

/// One pass as read off the state: the span of rows the cycle runs, the
/// clock for that span, the tick of its blow, and the displacement its
/// `m` words command.
pub(crate) struct ChiselPass {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) ticks: i64,
    pub(crate) chop: i64,
    pub(crate) step: (f32, f32),
}

/// The level's place for the pickaxe: the `KILOF_PL` box its own ANI2
/// line authors, and the `RECT` band at the top of the rock whose top the
/// climb ends at — the two boxes `A_KILOF`'s own exits read. A level that
/// places them has no such place, and its pickaxe is only something to
/// carry. The step and the clock come from the state's rows, filled in by
/// the caller.
pub(crate) fn level_chisel(regions: &[Region]) -> Option<ChiselZone> {
    let place = regions.iter().find(|region| region.kind == "KILOF_PL")?;
    let top = regions.iter().find(|region| region.kind == "RECT")?;
    Some(ChiselZone {
        left: place.rect[0] as f32,
        top: place.rect[1] as f32,
        right: place.rect[2] as f32,
        bottom: place.rect[3] as f32,
        // `AC_RECT` is the state's own test at its last row: the climb
        // ends where that band begins.
        end_line: top.rect[1] as f32,
        step: (0.0, 0.0),
        pass_ticks: 0,
        chop_ticks: 0,
    })
}

/// The pickaxe into the rock: the level's box answers, the tool in his
/// hand is the one the state's raiser names (`K_F4`), and he is facing
/// the rock. False when nothing about it answers, which is when the same
/// key would have been the stone gesture instead.
pub(crate) fn start_chisel(lion: &mut Lion, inventory: &mut Inventory) -> bool {
    if !lion.chisel_here() {
        return false;
    }
    if inventory.selected() != Some(ItemKind::Pickaxe) {
        log::debug!("{} is not the tool for the rock", inventory.selected().map_or("nothing", ItemKind::label));
        return false;
    }
    if !lion.start_chisel() {
        return false;
    }
    // The sound is NOT here: it is on the BLOW of every pull at the rock,
    // at the row its own state commands the lift (`Lion::just_chopped`,
    // and `kilof.wav` below).
    log::info!("the lion puts the pickaxe into the rock at ({:.0},{:.0})", lion.centre, lion.foot_line);
    true
}

/// The tool key answered by NOTHING here: the wind-up the level wrote for
/// the tool in his hand (`A_KAMIEN_PR` for the stick, `A_KILOF_PR` for
/// the pickaxe), when his script has one. It is asked LAST — after the
/// attack, the rock and the stone have all refused — which is what the
/// record's own conditions amount to: those two raisers are written in
/// the same state as the real gestures, with the same key and the same
/// tool word, and no target word at all. A level whose lion has no such
/// state gets nothing here, as before: no invented shrug.
pub(crate) fn start_wind(lion: &mut Lion, wind: &BTreeMap<ItemKind, WindUp>, inventory: &Inventory) {
    let Some(tool) = inventory.selected() else { return };
    let Some(wind_up) = wind.get(&tool) else { return };
    if lion.start_wind(tool, if wind_up.runs_out { wind_up.ticks } else { 0 }) {
        log::info!(
            "{}",
            if wind_up.runs_out {
                format!(
                    "the lion lifts the {} and works it once ({state}: {n} rows over {s:.2} s, and the state ends where its rows do)",
                    tool.label(),
                    state = wind_up.state,
                    n = wind_up.timeline.timeline.len(),
                    s = wind_up.seconds
                )
            } else {
                format!(
                    "nothing here for the {} — the lion holds it out ({}: {} rows over {:.2} s)",
                    tool.label(),
                    wind_up.state,
                    wind_up.timeline.timeline.len(),
                    wind_up.seconds
                )
            }
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tunables::Tunables;

    use crate::level_build::{object_animator, owner_of};
    use crate::lion::Action;
    use crate::object_picture_box;
    use crate::playback::{Animator, object_state_timeline};
    use crate::present::lion_sheet_name;
    use crate::rows::Tempo;
    use ll_cook::manifest::Manifest;
    use std::collections::BTreeSet;
    use std::path::Path;
    /// The tool key at nothing is the record's OWN second answer, and the
    /// pose it answers with is this level's: ZARIA.01's lion script writes
    /// both wind-ups, on the real gestures' own sheets, and their only
    /// exits are the two key releases this engine obeys.
    #[test]
    fn the_level_writes_both_tool_wind_ups() {
        let manifest = zaria();
        let wind = load_wind_ups(&manifest.animations);
        assert_eq!(
            wind.keys().copied().collect::<Vec<_>>(),
            vec![ItemKind::Pickaxe, ItemKind::Stick],
            "the pickaxe's (`K_F4`) and the stick's (`K_F3`) — no other tool's"
        );
        for (tool, state, real_state, sheet, tool_key) in [
            (ItemKind::Stick, "A_KAMIEN_PR", "A_KAMIEN", "stone", "!K_F3"),
            (ItemKind::Pickaxe, "A_KILOF_PR", "A_KILOF", "use", "!K_F4"),
        ] {
            let wind_up = wind.get(&tool).expect("the wind-up this level writes");
            assert_eq!(
                (wind_up.state, wind_up.timeline.sheet.as_str()),
                (state, sheet),
                "{state} is drawn from the real gesture's own `seq={sheet}`"
            );
            let real = find_timeline(&manifest.animations, real_state, "").expect("the real gesture");
            let got: Vec<usize> = wind_up.timeline.timeline.iter().map(|(frame_number, _)| *frame_number).collect();
            assert_eq!(
                got,
                vec![0, 1, 2, 3, 2, 1, 0],
                "{state}: the tool raised toward the target and back down, the \
                 level's own rows verbatim — ending on the frame it began on, \
                 which is why holding its last row IS the pose"
            );
            let mut real_frames: Vec<usize> = real.timeline.iter().map(|(frame_number, _)| *frame_number).collect();
            real_frames.sort_unstable();
            real_frames.dedup();
            assert!(
                got.iter().all(|frame_number| real_frames.contains(frame_number)),
                "{state} draws ONLY frames {real_state} draws: it is that \
                 gesture begun and never reached, not a pose of this engine's"
            );
            let mut exits: Vec<(&str, &str)> =
                wind_up.timeline.transitions.iter().map(|(state, _, cond)| (state.as_str(), cond.as_str())).collect();
            let mut want = vec![("A_DRAP", "!K_FIRE"), ("A_DRAP", tool_key)];
            want.sort_unstable();
            exits.sort_unstable();
            assert_eq!(
                exits, want,
                "and the only way out of it is the tool out of his hand \
                 ({tool_key}, the same word its raiser asks for) or the key let \
                 go — the two ends this engine obeys, and no others"
            );
            let authored_ms: u32 = wind_up.timeline.timeline.iter().map(|(_, duration)| *duration).sum();
            assert_eq!(authored_ms, 2100, "seven rows of 300 ms as the level wrote them");
            assert!(
                (wind_up.seconds - 0.525).abs() < 1e-3,
                "played at the state-feed ÷4 clock, {:.3} s — the same \
                 pace the real gesture at these same row widths runs at, not the \
                 authored 2.1 s",
                wind_up.seconds
            );
        }
        // Which of the two is drawn follows the tool in his hand, exactly
        // as each state's `seq=` says.
        assert_eq!(lion_sheet_name(Action::Wind, false, Some(ItemKind::Stick)), "stone");
        assert_eq!(lion_sheet_name(Action::Wind, false, Some(ItemKind::Pickaxe)), "use");
    }

    /// The watering can is ZARIA.02's third tool: the same belt slot as
    /// ZARIA.01's stick — `K_F3` is the third slot, and this level's
    /// belt art paints a can where ZARIA.01's paints a stick — and its
    /// raiser `[A_DRAP] A_KONEWKA(1)=K_FIRE,K_F3` is read off this
    /// level's lion script. Its only exit toward `[A_DRAP]` is
    /// `AC_BREAK_NEXT`: the state IS its rows, run once — the opposite
    /// of the `_PR` pair, whose records name the key releases, and
    /// which ZARIA.01 still writes unchanged.
    #[test]
    fn zaria_02_writes_the_watering_can_and_it_runs_out_with_its_rows() {
        let manifest = zaria02();
        let wind = load_wind_ups(&manifest.animations);
        assert_eq!(
            wind.keys().copied().collect::<Vec<_>>(),
            vec![ItemKind::WateringCan],
            "this level writes the can's pour and no `_PR` wind — no stick or pickaxe is placed here"
        );
        let wind_up = wind.get(&ItemKind::WateringCan).expect("the raise this level wrote");
        assert_eq!(
            (wind_up.state, wind_up.timeline.sheet.as_str()),
            ("A_KONEWKA", "water"),
            "its own `seq=water` sheet: the can at the shoulder"
        );
        assert_eq!(wind_up.timeline.timeline.len(), 9, "the nine rows of its `[A_KONEWKA]`, verbatim");
        assert!(
            wind_up.runs_out,
            "its transitions name `AC_BREAK_NEXT` toward `[A_DRAP]` and no key release — \
             the state ends where its rows do"
        );
        assert!(
            (wind_up.seconds - 0.675).abs() < 1e-3,
            "9 rows at the state-feed ÷4 clock, like the `_PR` pair at the same row widths"
        );
        assert_eq!(wind_up.ticks as f32 * PHYS_DT, wind_up.seconds, "the physics and the picture count the same clock");
        assert_eq!(lion_sheet_name(Action::Wind, false, Some(ItemKind::WateringCan)), "water");

        // The pair stays what it was: records with key-release exits
        // are held poses, read from the level that writes them.
        let zaria_winds = load_wind_ups(&zaria().animations);
        assert!(
            zaria_winds.values().all(|wind_up| !wind_up.runs_out),
            "ZARIA.01's `_PR` records end on `!K_FIRE` — held poses, untouched"
        );
    }

    /// The cooked ZARIA.02 bundle, for the states only that level writes.
    fn zaria02() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.02 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }
    /// The cooked RAN.01 bundle — the only one whose balloons' `A_DEAD`
    /// writes a signal row.
    fn ran01() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }
    /// The popped balloon's word, at the clock of its own row: RAN.01's
    /// `A_DEAD` is rows 0..=5 of 200 ms and a sixth of 100, and
    /// `GEN K_GEN2` stands on row 6 — the delay is where that row
    /// begins at the ÷4 clock its art plays at, 1200 row-ms ÷ 4. The
    /// word is the very one his flight asks for a landing (the RAN.01
    /// census answer 5), and the ZARIA balloons write no word at all.
    #[test]
    fn the_popped_balloon_its_word_arrives_at_the_clock_of_its_own_row() {
        let manifest = ran01();
        let balloon = manifest
            .objects
            .iter()
            .position(|object| object.kind.eq_ignore_ascii_case("BAL"))
            .expect("RAN.01 places balloons");
        let signals = pop_signal_delays(&manifest.objects, balloon);
        assert_eq!(signals.len(), 1, "one word on one row");
        assert_eq!(signals[0].1, "K_GEN2", "the landing word itself");
        assert!((signals[0].0 - 1200.0 / 4000.0).abs() < 1e-3, "row 6 begins at its row clock: {}", signals[0].0);
        // And it is the CLASS, not the level: ZARIA.01's balloons carry
        // the same word on the same row — a word only reaches anything
        // where a chain asks it, and no ZARIA lion has one.
        let zaria = zaria();
        let zaria_balloon = zaria
            .objects
            .iter()
            .position(|object| object.kind.eq_ignore_ascii_case("BAL"))
            .expect("ZARIA.01 places balloons too");
        let zaria_words = pop_signal_delays(&zaria.objects, zaria_balloon);
        assert!(zaria_words.iter().any(|(_, word)| word == "K_GEN2"), "the class script, both levels");
    }
    /// The cooked level, read the way the game reads it: a crown's
    /// contract is its own record, not this engine's invention, so the
    /// test reads that record off the shipped bundle.
    fn zaria() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }
    /// The pickaxe pull read off the level's own record: `A_KILOF`'s
    /// loop is rows 2..=11 (`GOTO_REL 3` at row 11), and its two `m`
    /// words sit at rows 10 and 12 — the row that commands the lift is
    /// the row its art draws fully extended into the rock, so the state
    /// itself says where the blow is. The animator cycles the retained
    /// span at uniform steps, so the chip belongs at that row's
    /// fraction of the pass, not at its opening: asked at the opening,
    /// it rang 0.8 s before the picture hit the wall (2026-11-30).
    #[test]
    fn the_pickaxe_pull_reads_its_blow_from_its_own_rows() {
        let manifest = zaria();
        let tl = find_timeline(&manifest.animations, "A_KILOF", "use").expect("the level gives the pickaxe a state");
        let pull = chisel_pass(tl, &Tunables::default()).expect("and its rows describe a pull");
        assert_eq!((pull.from, pull.to), (2, 11), "the span its `GOTO_REL 3` keeps");
        assert_eq!(pull.ticks, 120, "its own ms at the one named scale");
        assert_eq!(pull.chop, 96, "the ninth row of ten: the `m 9,-40` row, at the uniform steps the art cycles at");
    }
    #[test]
    fn the_crown_answers_the_meet_with_its_own_twist() {
        let manifest = zaria();
        let crowns = level_crowns(&manifest.objects, &Tunables::default());
        assert_eq!(crowns.len(), 1, "ZARIA.01 places one crown");
        let crown = &crowns[0];
        let object = &manifest.objects[crown.src_index];

        // The record IS the law: the standing state is ONE frame held
        // behind `K_NEVER`, and its only way out is `A_TWIST` raised by
        // `K_GEN1` — contact with the lion, in the cook's own words for
        // that condition — so the touch is what answers it.
        let idle = &object.anims[crown.showing(object)];
        assert_eq!(idle.state, "A_IDLE", "untouched, it shows its standing frame");
        assert_eq!(idle.timeline.len(), 1, "which is one frame");
        assert_eq!(idle.gate.as_deref(), Some("K_NEVER"), "held until the engine says");
        assert_eq!(idle.transitions, vec![("A_TWIST".into(), "K_GEN1".into())]);

        // And it is never taken: its `A_DEAD` names no art at all, so
        // what it does when reached cannot be a pickup.
        let dead = object.anims.iter().find(|anim| anim.state == "A_DEAD").expect("authored A_DEAD");
        assert_eq!(dead.timeline[0].0, usize::MAX, "A_DEAD has no frame — the crown stays");

        // And the turning has no way out: `[A_TWIST]` writes no gate
        // and no transition line of its own. Reached, that IS the state
        // the crown is in, and its rows are what it does — which is why
        // it turns continuously after the touch, not once.
        let turning = object.anims.iter().find(|anim| anim.state == "A_TWIST").expect("authored A_TWIST");
        assert_eq!(turning.gate, None, "the turning state is not gated");
        assert!(turning.transitions.is_empty(), "…and it leads nowhere: no way back to A_IDLE");

        // One turn is the crown's own 31 rows of 200 ms, run at the row
        // clock the level's other time-fed states ride: that length is
        // when a turn ends, and the next one begins.
        let twist = object.anims.iter().find(|anim| anim.state == "A_TWIST").expect("authored A_TWIST");
        assert_eq!(twist.timeline.len(), 31);
        assert!(twist.timeline.iter().all(|(_, duration, _)| *duration == 200), "200-row ticks of its own");
        let seconds =
            crown_twist_seconds(&manifest.objects, crown.src_index, Tunables::default().fallback_state_seconds);
        let authored = 31.0 * 0.2 / rows::TIME_FEED_SCALE;
        assert!((seconds - authored).abs() < 1e-3, "the rows' own length, at the row clock");

        // Driven as the draw path drives it, the animator walks those
        // rows inside exactly that time: it is an animation, not a
        // freeze and not a picture that never comes back.
        let tl = object_state_timeline(object, "A_TWIST").expect("A_TWIST rows");
        let mut animator = Animator::new();
        animator.set_timeline(&tl, Tempo::Cycle(seconds));
        let frames: Vec<usize> = (0..(seconds / PHYS_DT) as usize)
            .map(|_| {
                let entry = animator.advance_entry(PHYS_DT).min(tl.timeline.len() - 1);
                tl.timeline[entry].0
            })
            .collect();
        assert!(frames.first().is_some_and(|frame_number| *frame_number <= 1), "it starts from the standing frame");
        assert_eq!(frames.last(), Some(&30), "its last row is where the turn ends");
        assert!(frames.windows(2).all(|pair| pair[1] >= pair[0]), "the rows run forwards");
        assert!(frames.iter().collect::<BTreeSet<_>>().len() >= 25, "and it really moves");

        // Past its last row it goes back to its first and turns again —
        // nothing in the record, and nothing here, stops it. Three more
        // turns, each the same authored length, are checked to be the
        // same 31 frames walked forward again.
        let more: Vec<usize> = (0..(3.0 * seconds / PHYS_DT) as usize)
            .map(|_| {
                let entry = animator.advance_entry(PHYS_DT).min(tl.timeline.len() - 1);
                tl.timeline[entry].0
            })
            .collect();
        assert_eq!(
            more.iter().collect::<BTreeSet<_>>().len(),
            31,
            "the same 31 frames, every turn, for as long as the level runs"
        );
        // Where a row number goes DOWN is one turn ending and the next
        // beginning: three restarts in three turns, and each whole turn
        // in between walks all 31 rows, forward.
        let restarts: Vec<usize> =
            (1..more.len()).filter(|&restart_index| more[restart_index] < more[restart_index - 1]).collect();
        assert_eq!(restarts.len(), 3, "one restart per turn — the turning repeats");
        for pair in restarts.windows(2) {
            let turn = &more[pair[0]..pair[1]];
            assert!(
                turn.windows(2).all(|pair| pair[1] >= pair[0]),
                "a turn walks its rows forward, not back and forth"
            );
            assert!(
                turn.iter().collect::<BTreeSet<_>>().len() >= 25,
                "and all the way round them, not a wobble on the first frames"
            );
        }

        // The meet is asked of the picture the player sees, which is
        // where the art is drawn: `pos` is the frame's `source_anchor`,
        // so the 26×22 crown covers (1498,600)-(1524,622) — the level
        // put it hanging above the path, and reaching it is a hop.
        assert_eq!(object_picture_box(&manifest, object), Some((1498.0, 600.0, 1524.0, 622.0)));
    }
    /// RAN.01 the way the game reads it: its sky, its volcanoes and the
    /// three crowns it hangs in them.
    fn ran() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }

    /// THE CROWN IN THE ARENA WAITS FOR THE ARENA (the user's eleventh
    /// word on RAN.01, 2026-12-07: "after a while, it should stop, and a
    /// crown animation should appear", and 2026-12-08 on how it reads:
    /// "meantime on center appears crown with blinking restored crown
    /// part and flying is continue"). RAN.01 hangs three crowns — 12 760
    /// on the west sky, 14 520 on the arena's rock, 16 100 on the east
    /// sky — and exactly one of them stands within `BOSS_ARENA_PX` of a
    /// bird whose OWN leaf writes a fight. Since the thirty-first word
    /// (2026-12-08) that pairing stages a PRIZE, it never hides the
    /// crown: all three are in the picture from the first frame and
    /// answer the meet as checkpoints; only the middle one's stage, when
    /// it ends, restores a part of the level's crown
    /// (`combat::tests::the_stage_of_the_levels_own_bird_pays_the_crown_
    /// the_interface_shows`). Nothing here is a named kind or a numbered
    /// level: the gate is the arena line and the bird's own record.
    #[test]
    fn the_crown_in_the_arena_of_the_levels_own_bird_stages_his_prize() {
        let manifest = ran();
        let crowns = level_crowns(&manifest.objects, &Tunables::default());
        assert_eq!(crowns.len(), 3, "RAN.01 places three crowns");
        let bird = manifest.objects.iter().position(|object| object.kind == "SEP_RAN").expect("its own bird");
        let gated: Vec<(i32, Option<usize>)> =
            crowns.iter().map(|crown| (manifest.objects[crown.src_index].pos.left, crown.waits_for)).collect();
        assert_eq!(
            gated,
            vec![(12_760, None), (14_520, Some(bird)), (16_100, None)],
            "only the middle crown stands in the arena of the bird that writes his own fight"
        );
        assert!(
            crate::creatures::writes_its_own_fight(
                &manifest.objects[bird].anims,
                Tunables::default().fallback_state_seconds
            ),
            "…because that leaf is a whole machine: a rest state whose K_GEN1 rises, flight states, and ways of leaving"
        );
        // The thirty-first word, cited: the eleventh's reading hid the
        // arena's crown until its stage ended ("after a while, it should
        // stop, and a crown animation should appear", 2026-12-07); the
        // word that settled the checkpoint's place settled the hiding too
        // — "checkpoint crown shouldnt appears at the end of fight should
        // be on beginig". There is no hiding left to ask for: no crown
        // carries a seen-or-not flag any more, and the field that once
        // held it is gone from the type.
        // The far side of the law: the line is what pairs, not the kind.
        // Move the centre crown 1 300 px east — out of the arena — and it
        // stages no prize.
        let mut moved = ran();
        let crown_index = crowns[1].src_index;
        moved.objects[crown_index].pos.left += 1_300;
        assert_eq!(level_crowns(&moved.objects, &Tunables::default())[1].waits_for, None);
    }

    /// THE SET-DOWN TAKES ITS PLACE FROM THE CROWN THE LEVEL STOOD ON THE
    /// PLATE (the user, 2026-12-08, at RAN.01: "before boss fight lion
    /// should land exacly in place where is crown check point"). Asked of
    /// the shipped records: in the arena of RAN.01's own bird the answer
    /// is that crown's own x, 14 520 — not the plate's west end plus a
    /// body's half, which is the arithmetic the thirteenth word had to
    /// reach with. And the far side, so this is a law about a stage's
    /// crown and not about one level: where no crown stands between the
    /// plate's end and the bird there is no answer, and the plate's own
    /// beginning is what the arena says; a bird whose leaf writes no
    /// stage of his own is never asked at all.
    #[test]
    fn the_ride_is_set_down_at_the_crown_the_level_stood_on_his_plate() {
        let manifest = ran();
        let props = Tunables::default();
        let bird = manifest.objects.iter().position(|object| object.kind == "SEP_RAN").expect("its own bird");
        assert_eq!(
            stage_crown_across(&manifest.objects, bird, 14_450.0, 14_800.0, &props),
            Some(14_520.0),
            "the crown stands 70 px inside the plate's west end and 280 px west of its bird"
        );
        // Nothing outside that ground answers: the sky crown 1 760 px west
        // of this one is in nobody's arena, and east the bird himself is
        // the limit the set-down may never cross.
        assert_eq!(stage_crown_across(&manifest.objects, bird, 12_700.0, 14_400.0, &props), None);
        assert_eq!(stage_crown_across(&manifest.objects, bird, 14_520.0, 14_800.0, &props), None);
        // A bird that writes no stage of his own is never asked.
        let flock = manifest.objects.iter().position(|object| object.kind == "GPTAK_RA").expect("its flocks");
        assert_eq!(stage_crown_across(&manifest.objects, flock, 14_450.0, 14_800.0, &props), None);
    }

    /// A balloon of this level, popped: the burst is the placement's
    /// own `A_DEAD` (`bal_dym`, seven rows of 200 at the row clock),
    /// and it is a different sheet from the balloon that hangs. Drawn
    /// through state 0 — as this path used to draw every placement —
    /// the pop's row numbers pick frames out of the balloon's own
    /// wobble loop, so the player saw a shaking balloon, no burst.
    #[test]
    fn a_balloon_pops_with_its_own_burst_rows() {
        let manifest = zaria();
        let balloons = level_balloons(&manifest.objects);
        assert_eq!(balloons.len(), 6, "ZARIA.01 places six");
        for balloon in &balloons {
            let object = &manifest.objects[balloon.src_index];
            assert_eq!(balloon.showing(object), 0, "untouched, it hangs there");
            let popped = Balloon {
                popped: Some(balloon_pop_seconds(
                    &manifest.objects,
                    balloon.src_index,
                    Tunables::default().fallback_state_seconds,
                )),
                ..balloon.clone()
            };
            let shown = popped.showing(object);
            assert_eq!(object.anims[shown].state, "A_DEAD", "popped, it is the burst");
            assert_eq!(object.anims[shown].sheet, "bal_dym", "on its own sheet");
            assert_ne!(object.anims[shown].sheet, object.anims[0].sheet, "…not the balloon's");
        }
        // The pop keeps the placement visible for exactly the rows it
        // plays: the art and the state end together.
        let first = &manifest.objects[balloons[0].src_index];
        let rows = first.anims.iter().find(|anim| anim.state == "A_DEAD").expect("authored A_DEAD");
        let seconds =
            balloon_pop_seconds(&manifest.objects, balloons[0].src_index, Tunables::default().fallback_state_seconds);
        let authored =
            rows.timeline.iter().map(|(_, duration, _)| *duration as f32).sum::<f32>() / 1000.0 / rows::TIME_FEED_SCALE;
        assert!((seconds - authored).abs() < 1e-3, "the rows' own length, at the row clock");
    }
    /// The level wrote its question-mark box and its crown the SAME turn:
    /// 31 rows of 200 apiece, the box's `A_IDLE`, the crown's `A_TWIST`.
    /// The engine ran the crown's rows at the state-feed clock
    /// (`entities::crown_twist_seconds`) and a prop's rest loop at the milliseconds
    /// exactly as written, so the box turned four times slower than the
    /// crown whose turning it is (the user, 2026-11-30: "increasing
    /// rotation of question mark suprise box, to pace like activated
    /// checkpoint crown"). One clock for both, and the test asks the two
    /// where they stand after the same half second: the same row of their
    /// own turn — and the box on the old clock is nowhere near it.
    #[test]
    fn the_question_mark_box_turns_at_the_crown_turn_clock() {
        let manifest = zaria();
        let boxed = manifest
            .objects
            .iter()
            .find(|object| is_surprise_box(object))
            .expect("the level places its question-mark boxes");
        let (ci, crowned) = manifest
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| is_crown(object))
            .expect("the level places its crown");
        // The level's own words first: both turn the same picture, so
        // asking them to turn at the same pace asks nothing invented.
        let box_rows = &boxed.anims.iter().find(|anim| anim.state == "A_IDLE").unwrap();
        let crown_rows = &crowned.anims.iter().find(|anim| anim.state == "A_TWIST").unwrap();
        assert_eq!(box_rows.timeline.len(), crown_rows.timeline.len(), "the same number of rows of turn");
        assert!(
            box_rows.timeline.iter().zip(&crown_rows.timeline).all(|(box_row, crown_row)| box_row.1 == crown_row.1),
            "each row of one as long as the same row of the other"
        );
        // The box as the game builds it now, the crown as `step_crowns`
        // builds it, and the box as this file built it before: the
        // milliseconds as written.
        let mut box_turns =
            object_animator(boxed, owner_of(boxed, None, None), Tunables::default().fallback_state_seconds)
                .expect("the game's own classification hands a box an animator");
        let box_tl = object_state_timeline(boxed, "A_IDLE").expect("a box writes its turn");
        let mut box_slow = Animator::new();
        box_slow.set_timeline(&box_tl, Tempo::LegacyLoop);
        let mut crown_turns = Animator::new();
        let crown_tl = object_state_timeline(crowned, "A_TWIST").expect("a crown writes its turn");
        crown_turns.set_timeline(
            &crown_tl,
            Tempo::Cycle(crown_twist_seconds(&manifest.objects, ci, Tunables::default().fallback_state_seconds)),
        );
        assert_eq!(box_turns.row(), 0, "all three begin at their first row");
        for _ in 0..60 {
            box_turns.advance(PHYS_DT);
            box_slow.advance(PHYS_DT);
            crown_turns.advance(PHYS_DT);
        }
        let rows = box_rows.timeline.len();
        assert!(
            box_turns.row() > 0 && box_turns.row() < rows,
            "the box is mid-turn, not held at one end: row {} of {rows}",
            box_turns.row()
        );
        assert_eq!(
            box_turns.row(),
            crown_turns.row(),
            "the same row of the same turn in the same time: box {}, crown {}",
            box_turns.row(),
            crown_turns.row()
        );
        assert!(
            box_slow.row() * 4 < box_turns.row(),
            "the clock this file used before is the slow one: row {} against {}",
            box_slow.row(),
            box_turns.row()
        );
    }
    /// The cycle the box's own record describes — `A_IDLE` answers the
    /// meet signal `K_GEN1` with `A_WAIT`, and `A_WAIT` runs for the
    /// level's own `time=350` — with the one part the sixteenth word
    /// moved: the pick the lion took is the box's last, and when its pop
    /// has played out the box is gone (`SurpriseBox::spend`; the user,
    /// 2026-12-08: "question marks/suprise boxes should disappeard after
    /// collect"). The record it cites is the same one the class writes:
    /// `-1` in the box's own energy at the end of its picks.
    #[test]
    fn a_collected_box_pops_for_its_authored_time_and_then_ends() {
        let pop = 0.35;
        let mut box_ =
            SurpriseBox { src_index: 0, centre: 680.0, foot_line: 450.0, charges: 2, in_contact: false, waiting: None };
        box_.spend(pop);
        assert!(box_.popping(), "the meet starts its `A_WAIT`");
        assert_eq!(box_.charges, 0, "…and the box is spent: what it hands over is one thing, not a queue");
        let mut steps = 0;
        let mut ended = false;
        while box_.popping() {
            ended |= box_.tick(PHYS_DT);
            steps += 1;
        }
        assert_eq!(
            steps,
            (pop / PHYS_DT).round() as u64,
            "…and the pop runs for the level's own 350 ms on the world's step"
        );
        assert!(ended, "and the pop's last tick is the one the box ends on");
        assert_eq!(box_.charges, 0, "with nothing left in it to give");
        assert!(!box_.tick(PHYS_DT), "the end is said once, and an ended box does nothing at all");
    }

    /// ONE MEET, ONE PICK (the user, 2026-12-07: "surprise boxes seems
    /// give rewards twice"). Measured on RAN.01's own sky keys before this
    /// law: every one of the three boxes on that route opened TWICE in one
    /// pass — x=4 680, 7 680, 10 680 — because the class re-arms the box
    /// at its own `time=350 ms` and the balloon sits inside a 40 px box
    /// for longer than that. Here: a body that comes in, stays through
    /// several pops, and leaves, is met once — and after that meet the box
    /// is gone, which is the other half of the same word's ask
    /// (`SurpriseBox::spend`).
    #[test]
    fn a_box_picks_once_per_meet_and_not_once_per_pop() {
        let mut box_ =
            SurpriseBox { src_index: 0, centre: 680.0, foot_line: 450.0, charges: 2, in_contact: false, waiting: None };
        let pop = 0.35;
        let steps_of_a_second = (1.0 / PHYS_DT).round() as u64;
        let mut picks = 0;
        let mut gone = false;
        fn spend_a_meet(touching: bool, box_: &mut SurpriseBox, pop: f32, picks: &mut u32, gone: &mut bool) {
            if box_.arrives(touching) && box_.charges > 0 {
                box_.spend(pop);
                *picks += 1;
            }
            while box_.popping() {
                *gone |= box_.tick(PHYS_DT);
            }
        }
        // In the box for two full seconds — longer than two of its own
        // 350 ms pops.
        for _ in 0..2 * steps_of_a_second {
            spend_a_meet(true, &mut box_, pop, &mut picks, &mut gone);
        }
        assert_eq!(picks, 1, "one crossing of the box is one pick, however long it lasts");
        assert!(gone, "…and that pick's pop is the box's last: it goes");
        assert_eq!(box_.charges, 0, "and nothing stands there to be collected again");
        // Out of it, and back in: a second meet would be a new crossing,
        // and it finds a spent box.
        for _ in 0..steps_of_a_second {
            spend_a_meet(false, &mut box_, pop, &mut picks, &mut gone);
        }
        assert_eq!(picks, 1, "leaving the box asks nothing of it");
        spend_a_meet(true, &mut box_, pop, &mut picks, &mut gone);
        assert_eq!(picks, 1, "and a box that was collected gives nothing again, whatever `count=` it carried");
    }

    /// The cooked ENA.03 bundle — the one level whose records place the
    /// wall set piece (`SKALA`) and a crown in the same corridor.
    fn ena03() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }

    /// A CROWN THE LEVEL STOOD BEHIND ITS WALL IS NOT THERE UNTIL THAT
    /// WALL IS DOWN (his list of 2026-12-15, at the wall at ENA.03's
    /// passage: *"eventually the entire structure should collapse,
    /// unlocking the passage. In its place, a crown with a checkpoint
    /// should appear (currently the object is transparent, and the crown
    /// is visible at all times)"*). Everything asked here is the level's:
    /// its `KORONA` at (1 500,350) — a parked `A_IDLE` behind `K_NEVER`,
    /// keyed `A_TWIST = K_GEN1`, the same record every level writes — and
    /// the wall's chain `A_RUN →(AC_BREAK_NEXT) A_DESTROY →(AC_BREAK_NEXT)
    /// A_IDLE`, of which only the last state names no way out.
    /// `wall_is_down` reads that STRUCTURE, not the letters of a state,
    /// and adds no count of bolts or seconds of ours.
    ///
    /// CITED AS THE BOUNDARY of the thirty-first word of 2026-12-08 at
    /// `Crown::waits_for` — *"checkpoint crown shouldnt appears at the end
    /// of fight should be on beginig"* refuses to hide an ARENA crown and
    /// stands untouched. This is not a stage's end: it is a set piece's
    /// fall, which the owner names himself, and the condition is his wall
    /// being in the level. The scope is measured, not assumed: of the four
    /// accepted bundles only ENA.03 places `SKALA`, and the other three
    /// keep every crown drawn and marked from the first frame — that half
    /// is `no_other_accepted_levels_crown_waits_behind_any_wall`.
    #[test]
    fn the_crown_behind_a_wall_stands_only_after_that_wall_has_fallen() {
        use crate::gadgets::Gadget;
        let manifest = ena03();
        let walls: Vec<usize> = manifest
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| crate::gadgets::is_wall_rock(&object.kind))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(walls.len(), 1, "ENA.03 places exactly one wall set piece");
        let mut crowns = level_crowns(&manifest.objects, &Tunables::default());
        assert_eq!(crowns.len(), 1, "…and exactly one crown, which is the one this level's spine ends on");
        assert_eq!(
            crowns[0].waits_for_wall,
            Some(walls[0]),
            "the crown belongs to that wall, by placement index — the level put them in one corridor"
        );
        assert!(crowns[0].waits_behind_a_wall(), "at the load it waits: nothing of it is drawn, nothing is marked");
        assert_eq!(crowns[0].waits_for, None, "and it is not the arena's crown — the two waits are different things");

        // WALKED THE WAY THE WORLD WALKS IT: the machine, its chain, and
        // the ask on every tick. The crown opens at the tick the wall's
        // chain ends, on the wall's clock, and never before.
        let wall = &manifest.objects[walls[0]];
        let mut gadgets =
            vec![Gadget::from_placed(walls[0], wall, Tunables::default()).expect("the wall is a machine")];
        open_the_fallen_walls_crowns(&mut crowns, &gadgets, &manifest.objects);
        assert!(crowns[0].waits_behind_a_wall(), "the load's own state opens nothing");
        assert!(gadgets[0].answer_shot(wall), "a met bolt is the wall's whole ask");
        let mut seen = Vec::new();
        let mut opened_at = None;
        for _ in 0..6_000 {
            gadgets[0].step(wall, PHYS_DT);
            let state = wall.anims[gadgets[0].state_index()].state.clone();
            open_the_fallen_walls_crowns(&mut crowns, &gadgets, &manifest.objects);
            if crowns[0].waits_behind_a_wall() {
                seen.push(state);
            } else if opened_at.is_none() {
                opened_at = Some(state);
                break;
            }
        }
        assert!(seen.iter().all(|state| state != "A_IDLE"), "while it cracked and crumbled the crown stayed hidden");
        assert_eq!(opened_at.as_deref(), Some("A_IDLE"), "the tick its rubble stands is the tick the crown appears");
        assert!(
            !crowns[0].waits_behind_a_wall(),
            "…and from there it is an ordinary crown: drawn, met, marking a checkpoint"
        );
    }

    /// THE CONDITION IS THE CHAIN'S SHAPE, NOT A STATE'S LETTERS. The same
    /// level's records carry TWO terminal rubble states: `A_IDLE`, which
    /// its chain reaches, and `A_DEAD`, which nothing leads to — the same
    /// sheet at the same frame 20, the same `SOLID2` word. Both mean the
    /// wall came down, and matching letters would have had to choose
    /// between them and get one wrong. The wall's own marked target
    /// `SKALA_A` ends in a state that names no way out either, and opens
    /// nothing: it is not a wall.
    #[test]
    fn a_wall_is_read_down_from_its_own_chain_and_not_from_a_states_letters() {
        use crate::gadgets::wall_is_down;
        let manifest = ena03();
        let wall_index =
            manifest.objects.iter().position(|object| crate::gadgets::is_wall_rock(&object.kind)).expect("one wall");
        let wall = &manifest.objects[wall_index];
        assert_eq!(
            wall.anims.iter().map(|anim| anim.state.as_str()).collect::<Vec<_>>(),
            vec!["A_RUN", "A_DESTROY", "A_DEAD", "A_IDLE"],
            "the chain the level wrote: crack, crumble, rubble — and a second terminal rubble state (`A_DEAD`, the same \
             sheet at the same frame 20, `SOLID2`, nothing leading to it) that the chain never reaches"
        );
        assert!(
            !(wall_is_down(wall, 0) || wall_is_down(wall, 1)),
            "standing and mid-crumb are not down: `A_RUN` is the first state and `A_DESTROY` names its own way out"
        );
        assert!(
            wall_is_down(wall, 2) && wall_is_down(wall, 3),
            "both terminal states are the rubble — same art, same `SOLID2` faces — and either one means the wall came down"
        );
        let mark = manifest
            .objects
            .iter()
            .position(|object| object.kind.eq_ignore_ascii_case("SKALA_A"))
            .expect("the level places the wall's marked target");
        assert!(
            !wall_is_down(&manifest.objects[mark], manifest.objects[mark].anims.len() - 1),
            "the target's last state names no way out either — and it is not a wall, so it opens nothing"
        );
    }

    /// NOTHING ELSE IS REACHED, MEASURED. The other three accepted bundles
    /// place no wall of this family, so none of their crowns — RAN.01's
    /// three and ZARIA.01's — waits behind anything: every one of them is
    /// read, drawn and marked from the first frame, exactly as before.
    #[test]
    fn no_other_accepted_levels_crown_waits_behind_any_wall() {
        for slug in ["ran-01", "zaria-01", "zaria-02"] {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets_cooked/{slug}"));
            let text = std::fs::read_to_string(dir.join("manifest.ron"))
                .unwrap_or_else(|_| panic!("the cooked {slug} bundle is an input this repository carries"));
            let other: Manifest = ron::from_str(&text).expect("the cooked manifest reads");
            let their_walls = other.objects.iter().filter(|object| crate::gadgets::is_wall_rock(&object.kind)).count();
            let their_crowns = level_crowns(&other.objects, &Tunables::default());
            assert_eq!(their_walls, 0, "{slug}: no wall of this family stands there");
            assert_eq!(
                their_crowns.len(),
                other.objects.iter().filter(|object| is_crown(object)).count(),
                "every crown the level places is read"
            );
            assert!(
                their_crowns.iter().all(|crown| !crown.waits_behind_a_wall()),
                "{slug}: and none of them waits behind anything — drawn and marked from the first frame, as they have always been"
            );
        }
    }
}
