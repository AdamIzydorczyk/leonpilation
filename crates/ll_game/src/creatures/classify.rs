//! Creature classification, species traits, reaction parsing, and spawn helpers.

use ll_format::manifest::{NO_ART_FRAME, PlacedObject};

use crate::creatures::{Creature, anim_seconds, ask_at, strike_rows};
use crate::terrain::Terrain;
use crate::tunables::Tunables;

/// Whether a placement is a walking creature (vs a prop or static):
/// authored bounds plus a BY_X state with authored locomotion — or
/// an armed strike window, which is the still animal (see below).
/// Authored water life: the fish scripts carry F/T/G and a DANGER
/// flag but no `bounds=` — the pond owns them. The art (surfacing
/// ripple, leap, turn, dive — bottom-anchored frames) shows they
/// are spot loops, not side-swimmers: they hold their position and
/// their loop stages the leap itself.
pub fn is_swimmer(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("RYBA") && !object.raw && object.physics.is_some() && !object.anims.is_empty()
}

// Swimmer art has no single consistent anchor: each frame packs the
// surface ring wherever its leap needs it. The cook bakes that ring
// row into `water_line`, and the game pins it to the body line at
// the placed position (see `main.rs::swimmer_sprite`) — so a
// swimmer's body IS the placed position, and the whole loop reads
// as one fish leaping out of a single fixed hole in the water.

/// What kind of blow the lion landed. His own fight states distinguish
/// them — a swing of the blade against the fruit he throws — and some
/// animals answer the two differently (`CROCODIL.MOV` names a reaction
/// for each, see `Creature::named_reactions`), so the kind is carried
/// to `hit_by_lion` with the blow.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LionBlow {
    /// A thrown body — the coconut/fruit of `thrown.rs`.
    Thrown,
    /// The blade, and the armour that ends a life on touch (`combat.rs`).
    Blade,
}

/// How the lion's body is committed this tick, as the animals see it.
/// The three cases are not one case to an animal: an animal's records
/// were written along the ground it shares with a lion who STANDS; a
/// lion in his jump arc is a body a bite can still meet, which is the
/// settled law of `throw_reach_covers` and the strike window; and a lion
/// whose HAND is on a rung — a ladder or a rope he is gripping — holds
/// himself off that ground entirely, which is what no animal has a word
/// for (`gesture_is_asked`, the user, 2026-12-04: "sep attacking when
/// lion is on ladder but shouldnt"). Carried as one value rather than a
/// `grounded` flag because the two unsupported cases must not be
/// confused by the caller.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LionStance {
    /// His foot stands on the level's ground.
    Standing,
    /// His hand is on a rung (`Lion::gripping`): no footing of his own.
    Hanging,
    /// A jump, a fall, a fling: his arc.
    Airborne,
}

/// A reaction a record names for one kind of blow, read the same way
/// the plain one is: its state index, its seconds at the object row
/// clock, and the sound its own row asks.
#[derive(Clone, Copy)]
pub(super) struct NamedReaction {
    pub(super) blow: LionBlow,
    pub(super) anim: usize,
    pub(super) duration: f32,
    pub(super) ask: Option<(u32, f32)>,
}

/// The reactions a record names BY THE BLOW, keyed by the kind of
/// blow each one's name says. A record naming neither builds nothing,
/// and its plain `A_DOSTAL` answers every blow as it always did.
pub(super) fn named_reactions(object: &PlacedObject, props: &Tunables) -> Vec<NamedReaction> {
    let name_reaction = |blow: LionBlow, state: &str| -> Option<NamedReaction> {
        let anim_index = object.anims.iter().position(|anim| anim.state == state)?;
        Some(NamedReaction {
            blow,
            anim: anim_index,
            duration: anim_seconds(&object.anims[anim_index], props.fallback_state_seconds),
            ask: ask_at(Some(&object.anims[anim_index])),
        })
    };
    [name_reaction(LionBlow::Thrown, "A_DOSTAL_KOKOSEM"), name_reaction(LionBlow::Blade, "A_DOSTAL_MIECZEM")]
        .into_iter()
        .flatten()
        .collect()
}

/// Whether a placement is a walking creature (vs a prop or static):
/// authored bounds plus a script that moves it — or an armed strike
/// window, which is the still animal (see below). Authored water
/// life: the fish scripts carry F/T/G and a DANGER flag but no
/// `bounds=` — the pond owns them. The art (surfacing ripple, leap,
/// turn, dive — bottom-anchored frames) shows they are spot loops,
/// not side-swimmers: they hold their position and their loop stages
/// the leap itself.
///
/// The air is the same answer for the sky: `air` is the span the
/// level's `sufity=` ceilings cover, or `None` when the level wrote no
/// ceiling (see `level_build::the_air_the_level_authors`). A flying
/// body with no authored box belongs to that air exactly as the pond
/// owns a swimmer — the medium is its bounds, and the engine invents
/// no patrol a record never wrote (the RAN.01 census answer 4,
/// 2026-12-06: RAN.01's vulture sits at (14800,230) under a
/// `ran.suf` of 20..28820 and its script says it flies).
///
/// THE WATER THAT IS THE LEVEL OWNS ITS ANIMALS (the v0.4 order's
/// C5, 2026-12-12). `water` is the sea between the barriers a level
/// authored for it (its `walls` record, the `blokady=` word), and it
/// exists ONLY when the level's own lion rows speak swimming — the
/// whole-or-not medium reading `lion::load_swim_medium` answers, the
/// same reading the C1 law keeps. Such a level has no dry ground an
/// animal could stand a box on: its unboxed animals belong to that
/// water exactly as the pond owns a swimmer and the ceiling's span
/// owns a flyer. No swim-word is asked of the body, and that is
/// stated, not hidden: measured over the bundle, ENA.03's 46
/// `PILARYB` (sawfish) and 44 `RBLOK` rows write no swim state —
/// only `A_RUN` with a commanded gait and an armed `A_ATAK` — while
/// the level's own lion rows (`A_TO_SWIM`, `A_SWIM`, `A_UP`,
/// `A_DOWN`) are what speak the medium. The half asked of the body
/// is the half this law has always asked — locomotion or an armed
/// strike window — and the medium half is the level's word, never a
/// kind letter. Measured at the C1 sitting and re-run at this one:
/// of every staged bundle only ENA.03's animations answer
/// `load_swim_medium`, so ZARIA's and RAN's loads cannot move here.
pub fn is_actor(object: &PlacedObject, air: Option<[i32; 2]>, water: Option<[i32; 2]>) -> bool {
    if object.raw || object.anims.is_empty() {
        return false;
    }
    let moves = object.physics.is_some_and(|physics| physics.accel[0] > 0.0 || physics.cap[0] > 0.0);
    // The still sentry, and the law this crosses is cited (the ZARIA.02
    // census, docs/roadmap/v0.3-0.9.md §CENSUS, ZARIA.02): `SNAKE.MOV`
    // writes `[A_RUN] BY_TIME F=0,0 T=0,0` — a coil, not a walk — and
    // the same record notices at `scope=100`, arms `ATC_ON` at row 4
    // and `ATC_OFF` at row 8 of its `[A_ATAK]`, answers `A_DOSTAL`, and
    // dies under `A_DEAD`. Asked for locomotion, this engine made those
    // two props, and a prop that cannot bite what steps into the window
    // its own record armed contradicts that record — on film the animal
    // is exactly that: coiled, still, striking what comes to it. What
    // makes an animal here is the authored play, not the legs: an armed
    // strike window says it, as clearly as locomotion does.
    let strikes = object.anims.iter().any(|anim| anim.state == "A_ATAK" && strike_rows(anim).is_some());
    // Ground/air actors need authored bounds; swimmers own a default,
    // a body whose own script speaks flight owns the air its level
    // spans, and on a level whose rows speak the water that IS the
    // level (the `water` span below, `None` anywhere else) an
    // unboxed animal belongs to that water — in every case the
    // medium answers, never an invented patrol.
    (moves || strikes)
        && (object.bounds.is_some()
            || is_swimmer(object)
            || (air.is_some() && its_script_speaks_flight(object))
            || water.is_some())
}

/// True when the body's own script speaks flight: it carries a state
/// named in the script's flight word (`A_FLY_*`) — the same shared
/// state-name grammar this engine already reads for running (`A_RUN`),
/// striking (`A_ATAK`) and dying (`A_DEAD`). A role word, not a kind
/// letter: which kind token placed it is never asked
/// (docs/engine-conventions.md §A name names its role, not its letter).
pub(super) fn its_script_speaks_flight(object: &PlacedObject) -> bool {
    object.anims.iter().any(|anim| anim.state.starts_with("A_FLY"))
}

/// THE DEATHLESS CAST — the one animal family of the medium whose
/// life no blow ends: ENA.03's `PILARYB`, the sawfish of the ride's
/// chase (the owner, 2026-12-12: "Sawfish unkillable"). Named by
/// family because the record names no life to spend and no gated
/// death to hold — the silence is cited at the `from_placed` life
/// read, where the engine's answer stands. This is the same grammar
/// that names `KONIK` a mount (C4) and `grabobj_lejce` the reins
/// (C3): a family the records cannot speak of, stated by name with
/// the record's silence cited beside it.
pub(crate) fn is_deathless(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("PILARYB")
}

/// THE SCHOOL THAT GIVES UP RATHER THAN BLEEDS — ENA.03's `PERLOPL`,
/// thirteen clams over the level's opening (the owner, 2026-12-14, at the
/// four phases this family had just been walked through: "in context of
/// that enemy, it shouldnt blink on give up animation, and lion not
/// getting demage on touch (phicical contact between lion and enemy model),
/// touching should be only way to get demage from that enemy"). Five laws
/// follow, each with the record it answers or overrides named on it.
///
/// THE GIVE-UP IS NOT A WOUND, SO NOTHING FLICKERS OVER IT. The reel this
/// family plays is its own `[A_DOSTAL]` — 47 rows whose last ten cycles
/// hold frames 7…10, a flag held out — and the struck look this engine
/// puts over a reaction is the same blink it puts over the lion's own hurt
/// (`present` asks `Creature::blinking`). Over a flag that reads as
/// invulnerability, not as giving up, and the owner refused it by name.
///
/// WHILE THE GIVE-UP RUNS IT HURTS NOBODY. That half needed no new law:
/// `may_bite_now` asks an animal for its `Alive` phase, so a flagged clam
/// puts out no blow, and no state of this family writes a `SOLID`-family
/// word, so its body holds nobody either (`combat::push_lion_off_bodies`).
/// Pinned now, because the owner asked for it in words.
///
/// WHAT IT COSTS, IT COSTS AT THE MEETING OF THE TWO MODELS. Its price is
/// asked through `bites_on_contact`, at its own `body_box`, and the touch is
/// what arms the blow again (`open_touch_window`, the fish law) with the
/// lion's own grace keeping one press to one hit. THE ROWS THIS OVERRIDES,
/// CITED: `[A_ATAK]` writes `ATC_ON…ATC_OFF` at rows 1…16 of eighteen,
/// opened on its `contact` row 11, which this engine read as a bite reaching
/// past its picture at 2.40…3.40 s of its 3.80 s tell. The gesture itself is
/// kept — the art, the standing, the rows — because that tell is what the
/// owner asked to be able to read; what its rows no longer arm is the REACH,
/// and `striking()` says so. Named by family because no record word says it:
/// this is the same grammar that names `PILARYB` deathless and `RBLOK` a
/// priced lane. The census over the staged bundles is this: `PERLOPL` is
/// placed in ENA.03 alone, so no other accepted level's animals are reached
/// by any of it.
///
/// AND WHAT IT COSTS IS THIS ENGINE'S NUMBER, NOT THE RECORD'S. Measured at
/// the shipped bundle the same day the ask was given: the ask the order
/// names is a 26×16 px model (the rest cell's 43×20 ink less the standing
/// 16 px of side and 4 px of line), and the thirteen placements lay those
/// models as a ladder across the level's only opening — rungs at y=34, 64,
/// 94 … 410, 30 px apart with 16-px bodies and 13-px gaps, never moving in
/// line, each walking 100…200 px across its own strip. The level's one way
/// out of its opening is UP that ladder: the `ANIBACK` plant's faces stand
/// from its top ink at y=206 down to the world's own floor with no gap in
/// the run of bands (their edges are the plant's own drawing since
/// 2026-12-14 — `wall_art::measure`; the box reading this replaced,
/// x=209…375 to the floor at 574, is cited at `is_a_solid_plant`), and the
/// tool the
/// level hides sits in the cavity inside them. So the accepted dive to the
/// reins (`u3.3,w2.2,d3.3`) meets landed touches on its way down — four at
/// the stem's neck, six where the wall was the box — and the authored 60
/// each is
/// 360 against the 100 he
/// starts a life with — he is out of energy at the second touch and never
/// reaches the tool at any price, because the throw-back a hit gives him
/// moves the line off its marks. Asked what the school should cost on that
/// reading, the owner chose the lower price (2026-12-14): the record's
/// `damage=60` is cited here, not quietly dropped, and the family is priced
/// at `GIVE_UP_SCHOOL_PRICE`. That is a cost, not a wall — the same climb
/// spends a fifth of what he carries today, a third of it at the wall the
/// box made, a lion who presses on the school or
/// stands in it pays again at the grace, and the bolts still open the lane,
/// since a flagged clam asks nothing for its whole 5.00 s reel.
///
/// AND THE TOUCH DOES NOT THROW HIM. Measured with the price lowered: the
/// level's accepted dive met six touches in its first 1.5 s — at the
/// opening line the box faces made, the six this level's records now print
/// are four, at the stem — and each one
/// set his speed to the reaction's impulse (`hit_impulse_across`, the same
/// for every body in the game — the amount priced is nothing to it), so he
/// was hurried from x=177 to x=76 and then as far east as x=600, never
/// reaching the tool the route exists to carry. The same order the ride
/// keeps — its drive holds its line through every blow of RAN.01's flock,
/// `Lion::hit_in_the_air` — is what the family is given: the health, the
/// window and the blink are paid, the reaction's rows are shown, and
/// nothing moves him (`Lion::price_without_throw`, asked at
/// `combat::answer_blow`). Cited against the record: no state of this
/// family writes an `I` impulse of its own, so the throw this engine drops
/// was never the clam's word — it is this engine's general hit reaction,
/// and what is being refused is its application to a body that gives up.
pub(crate) fn is_a_giving_up_school(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("PERLOPL")
}

/// WHAT A GIVE-UP SCHOOL COSTS THE LION — see `is_a_giving_up_school` for
/// the order and the measurement, and note the record it overrides: ENA.03
/// writes `damage=60` on all thirteen `PERLOPL`. Five is this engine's number
/// because the level's own geometry decides what a price means there: its only
/// opening is crossed through a 13-rung ladder of these models, and the
/// accepted line up it lands six touches — 360 at the authored number, 60 at
/// ten, against the 100 a life starts with and on top of the fields the level
/// itself prices at 30 each. Measured over all four of the level's accepted
/// routes the same day the number was asked (2026-12-14): at ten the long
/// routes run out of energy mid-level and never reach their marks; at five
/// every one of them walks its line and pays 30 for the crossing. Like
/// `UNPRICED_HAZARD_PRICE`, it is stated at the family and paid at
/// the LEVEL's price scale (`Tunables::price_of`), so a level that asks
/// another scale pays its own; ENA.03 asks 1.0.
pub(crate) const GIVE_UP_SCHOOL_PRICE: i32 = 5;

/// What being MET does to this animal, read off its own states. Most
/// animals key a reel to the enemy-hit words (`A_DOSTAL`, asked by
/// `AC_ENEMY`/`AC_ENEMY_ATC`) and this engine plays that reel. RAN's
/// members write no reel at all and key the SAME word to their death:
/// `[A_ATAK] … AC_ENEMY → A_DEAD`, the burst of feathers the
/// `gptak_ra_uj03`/`uj014`/`nowy03`/`drugi04` sheets draw in four or five
/// rows. So a balloon that meets a bird ends it because the bird's record
/// says a bird that is met dies (the user, 2026-12-07: "birds shouldnt
/// block ballon, they have animation of death after hit"); and the wall of
/// `chmury.des` is NOT ended, because all 184 cloud records write
/// `transitions: []` — the level states nothing happens to a cloud, and it
/// is the level that says so.
pub(super) fn the_death_a_meeting_ends(object: &PlacedObject) -> bool {
    object
        .anims
        .iter()
        .any(|anim| anim.transitions.iter().any(|(to, word)| word.starts_with("AC_ENEMY") && to == "A_DEAD"))
}

/// Whether every word this line rests on names the landing of a blow — the
/// records' condition grammar splits AND-words on `,` and OR-words on a
/// leading `|`, and this engine reads a `!` release word as the same
/// machine's answer, as the reach audit reads them too.
fn every_word_names_a_wound(condition: &str) -> bool {
    let words: Vec<&str> = condition.split(['|', ',']).map(str::trim).filter(|word| !word.is_empty()).collect();
    !words.is_empty() && words.iter().all(|word| word.trim_start_matches('!').starts_with("AC_ENEMY"))
}

/// THE END THE RECORD DREW WITHOUT NAMING IT (**ENGINE LAW**, 2026-12-16).
/// Every other animal of these records spells its end by name: it writes an
/// `A_DEAD`, or a chain whose last state names the rubble. ENA.03's
/// `RYBKA` records do not: they write `[A_RUN]` — the swim — and
/// `[A_ESCAPE]`, which `[A_RUN]` keys to the wound word alone
/// (`A_ESCAPE(1)=AC_ENEMY_ATC`). What that state's rows draw is no flight:
/// the fish tips over, breaks apart, and comes apart into a thread of
/// bubbles (`rybka_0001…5001`, frames 0, 3, 4, 5, 6, 7 and 8 — frame 4
/// stands five times as long as its neighbours, the break); it writes no way
/// out of itself and its last row names no picture. So the end is read from
/// the shape the record wrote: a state entered ONLY by the wound word —
/// `AC_ENEMY_ATC`, the word this level's own animals key their `A_DOSTAL`
/// reels with — that names no way out and a blank as its own last row, IS
/// that animal's death, and
/// the felled body plays it: its rows at their own row clock, its row
/// sounds at their own rows, and its last blank row — the record's word
/// that there is no picture any more — is what ends the body. This reads
/// structure, never a state NAME, and asks nothing of a living body: the
/// meeting laws that family already answers stand untouched. CITED, NOT
/// DROPPED: these records write no `A_DEAD`, and the reach audit of
/// 2026-12-14 registered this state as asked by nothing, on the reading
/// that an animal's reactions are asked by name only — that register line
/// was taken back on 2026-12-16 at the owner's report, at the controls,
/// that no fish of that level ever shows its end, and the override is the
/// playability law: what the game does at the controls outranks a literal
/// reading of the records. THE CENSUS, measured over the staged bundles
/// that day: exactly ENA.03's sixteen `RYBKA` placements — all six
/// variants — carry this shape; no other record that writes no `A_DEAD`
/// holds a state entered only by a wound word, ended by a blank row, and
/// with no way out.
pub(super) fn the_death_a_wound_line_drew(object: &PlacedObject) -> Option<usize> {
    if object.anims.iter().any(|anim| anim.state == "A_DEAD") {
        return None;
    }
    object.anims.iter().position(|end_state| {
        !end_state.timeline.is_empty()
            && end_state.transitions.is_empty()
            && end_state.timeline.last().is_some_and(|(frame_number, _, _)| *frame_number == NO_ART_FRAME)
            && object.anims.iter().any(|other_state| {
                other_state
                    .transitions
                    .iter()
                    .any(|(to, condition)| to == &end_state.state && every_word_names_a_wound(condition))
            })
    })
}

/// THE NOTICE RANGE A FLOCK'S BIRD TAKES WHEN ITS RECORD NAMES NONE. The
/// range the record states is the range it acts at; a generator's bird —
/// one of `ptaki.des`'s `GPTAK` members, which fly one way and are
/// generated, not placed — writes no `scope=` at all but does write
/// `attack_dist=150`, the generator's word for how far off a bird acts.
/// That distance IS its notice range then, and it is the same number the
/// notice law and the opened `attack_box` already ask of a `scope=`: the
/// ask at 150 px, the blow measured in the rows' own window, a wind-up the
/// player can fly out of. §C2 quotes the block and names `attack_dist`
/// among the fields the cook drops, so the reading is here, cited, and not
/// invented; nothing else in the carried data writes the word, and nothing
/// that writes it also writes a `scope=`.
pub(super) fn the_notice_a_flock_without_a_range_names(
    authored: (f32, f32),
    flock_bird: bool,
    the_flocks_own_number: f32,
) -> (f32, f32) {
    if authored.0 == 0.0 && flock_bird { (the_flocks_own_number, the_flocks_own_number) } else { authored }
}

/// THE BLOCKS THE LEVEL LANES ITS PASSAGES WITH — ENA.03's `RBLOK`,
/// placed in four diagonal chains across its corridor (x=1 600…1 980,
/// 2 600…2 980, 3 600…3 980, 4 500…4 880), five steps and a foot stone
/// each, the shape the plan's second reading called "narrow passages,
/// moving hazards, and tight gaps frequently catch the hitbox". What the
/// name answers is ONE thing the record leaves unwritten: what one costs
/// him (`UNPRICED_HAZARD_PRICE`). It answers no face, no hold and no box — the
/// box its blow is asked in is its picture like every other body's
/// (`Creature::blow_box`), and what its gesture reaches past that picture
/// is what wakes and aims it (`attack_box`, unchanged for it).
/// CITED, BOTH OF THE OWNER'S WORDS, the later one governing: on
/// 2026-12-12 he said of these walls "Solid AND they hurt" and the
/// family was named a body that holds — the hard half of
/// `mechanics::body_push`, cited at the record that made it a swimmer
/// (`[A_RUN] physics cap=(25,0) accel=(0,0)`, an `A_ATAK` with
/// `AC_ENEMY` lines, no `SOLID` word in any state). The next day at the
/// same window he took the holding back — "for now nothing is solid
/// except that elements that i mentioned, i will tell what should be
/// solid step by step" — and the named list is the law at
/// docs/gameplay-mechanics.md §Walls and SOLID: in that level the wall
/// and its foot stand faces, and no animal's body does. What "and they
/// hurt" still owns is this price, and it is the whole of it.
/// THE PICTURES AGREE WITH THE PHYSICS WORDS, NOT WITH THE OLD NAME:
/// `rblok_0001` draws a red fish, and its `[A_ATAK]` sheet inflates it
/// into a spiked ball, 76×76 of picture out of the 54×31 it rests in —
/// what makes one hurt is what it does when he comes into it.
/// The census is re-read over every staged bundle and stands: 44
/// placements, all in ENA.03, no `damage=` on any of them — so no other
/// accepted level's animals change at all.
pub(crate) fn is_a_lane_block(object: &PlacedObject) -> bool {
    object.kind.eq_ignore_ascii_case("RBLOK")
}

/// THE SCHOOL THAT OPENS UNPLACED — a `PILARYB` the level left at
/// `(0, 0)`. ENA.03 stacks 46 such origin templates over its ride's
/// chase; the engine reads them as the members of one screen-crossing
/// school along the level's `RBLOK` corridor (`level_build::
/// seed_corridor_sawfish`, the owner's ruling of 2026-12-15).
pub(crate) fn is_a_corridor_sawfish(object: &PlacedObject) -> bool {
    is_deathless(object) && object.pos.left == 0 && object.pos.top == 0
}

/// WHAT A LEVEL-PLACED HAZARD COSTS WHEN ITS RECORD PRICES NOTHING — the
/// second half of the same owner's word ("Solid AND they hurt", 2026-12-12),
/// which the records do not carry. Measured over the bundle the next day:
/// ENA.03 authors a `damage=` of 30 for every hazard it put in the water —
/// `KOLC`, `REKIN`, `RYBKA`, `KRAB`, `RPILA`, `PIRANIA`, `RMLOT`, `ROZGW` —
/// and none for any of its 44 blocks, so a puffer that closed on him cost
/// nothing while an urchin a screen away cost 30. Asked directly, the owner
/// chose the level's own number: **30** (2026-12-13). It is stated at the
/// family, not in `config/levels.ron`, for two reasons that are this
/// repository's law: a per-level section may never reach what the level's own
/// `manifest.ron` states, and this number is not a level's — it is what the
/// family is, the shape of the default life `from_placed` states for an animal
/// that names none. It is paid at the LEVEL's price scale (`Tunables::price_-
/// of`), so a level that asks another scale pays its own; ENA.03 asks 1.0.
/// The chain-hung anchors answer here too (2026-12-13, `level_build::Anchor`):
/// the level priced none of the hazards it placed — one rule, one number.
pub(crate) const UNPRICED_HAZARD_PRICE: i32 = 30;

/// Which of an object's baked states is its locomotion state.
pub(crate) fn run_anim_index(object: &PlacedObject) -> usize {
    object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0)
}

/// The rest frame an actor draws with: the first real timeline entry of
/// its standing state — authored `0,duration` pacing rows hold no art,
/// so they are skipped (or `frame` when the state is a static hold).
pub fn rest_frame(object: &PlacedObject) -> usize {
    let anim = &object.anims[run_anim_index(object)];
    anim.timeline
        .iter()
        .find(|(frame_number, _, _)| *frame_number != NO_ART_FRAME)
        .map_or(anim.frame as usize, |(frame_number, _, _)| *frame_number)
}

/// THE TWO RECTANGLES ONE PLACEMENT'S ART SIZES, from one reading of one
/// picture: the PHYSICS body (`half_width`, `top_off`) and the PICTURE
/// the same art paints (`art_half`, `art_top` — the ink cell itself,
/// which is the box its blow is asked in, `Creature::blow_box`,
/// docs/gameplay-mechanics.md §Walls and SOLID). They are sized in one
/// place because they are the same rectangle read two ways: the physics
/// body is the picture less 16 px of side and 4 px of line — the inset
/// that keeps a picture's fringe from stopping a body or spending a
/// push — and its bottom line is the picture's own. CITED, NOT DROPPED:
/// the floor of 8 px on the half-width and of 8 px on the height is
/// what bodies smaller than a cell still answer (`KROPLA`'s 6×3 raindrop
/// is one), so for those the physics body is deliberately BIGGER than
/// the art, and the ask is the art.
pub(super) fn the_boxes_the_art_sizes(rest_frame: (i32, i32)) -> (f32, f32, f32, f32) {
    (
        ((rest_frame.0 - 16) / 2).max(8) as f32,
        (rest_frame.1 - 4).max(8) as f32,
        rest_frame.0 as f32 / 2.0,
        rest_frame.1 as f32,
    )
}

/// The actor spawn: the physics foot line at the rest frame's bottom line, so
/// the resting draw (`foot_line - frame.height`) lands exactly at the
/// authored `pos.top` — props and actors share one placement semantics.
pub fn spawn_pos(object: &PlacedObject, rest_height: i32) -> (f32, f32) {
    (object.pos.left as f32, object.pos.top as f32 + rest_height as f32)
}

/// The level's own ground catches an animal its placement buried: when
/// the record sets the foot line UNDER the surface of its own column
/// and nothing at all stands under the feet, the body is stood on that
/// surface. The ZARIA.02 census (docs/roadmap/v0.3-0.9.md §CENSUS,
/// ZARIA.02, 2026-12-03) is the record this answers: its `ZWIERZ2.DES`
/// gives the lizard, both snakes and the rhino one and the same `y`
/// (650; the crocodile 640) whatever their art's height — read as the
/// placement law above says (the sprite's top line), those feet come
/// 13..33 px UNDER that level's floor (690), and a body under every
/// surface in its column has nothing to land on: it only ever falls,
/// and the pit law hauls it back to a post under the map, forever —
/// the rhino walking below the world. That level's ground, and the
/// original's own playthrough with every animal on its floor, say the
/// records name the surface and not the depth; on this order the
/// record is cited, not quietly dropped. One rule for every case that
/// meets it — the same animals of other levels' records are caught the
/// same way. A body the ground already holds, or a body the ground is
/// under, is untouched: every ZARIA.01 animal stands exactly where its
/// record placed it, as ever. Water life is never touched: the pond is
/// its ground.
pub fn catch_in_the_ground(creature: &mut Creature, terrain: &Terrain) {
    if creature.swimmer {
        return;
    }
    // Anything at all at or under the feet: the body already stands.
    if terrain
        .surface_below(creature.centre, creature.foot_line - 1.0, creature.foot_line + crate::lion::STEP_TOL)
        .is_some()
    {
        return;
    }
    // Only the ground the body itself fits under — no surface higher
    // above the feet than the top of its own art.
    if let Some((surface, surface_line)) = terrain.surface_above(creature.centre, creature.foot_line, creature.top_off)
    {
        log::debug!(
            "the body at ({:.0},{:.0}) stands under the ground it was placed under: the surface at {:.0} catches it",
            creature.centre,
            creature.foot_line,
            surface_line
        );
        creature.foot_line = surface_line;
        creature.speed_down = 0.0;
        creature.grounding = Some(surface);
    }
}

/// One-line debug view of every live creature (kind @ x, foot y).
pub(crate) fn creature_states(creatures: &[Creature], objects: &[ll_format::manifest::PlacedObject]) -> String {
    creatures
        .iter()
        .map(|creature| {
            format!(
                "{}@({:.0},{:.0})",
                objects[creature.src_index].kind.to_lowercase(),
                creature.centre,
                creature.foot_line
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// What a placement is called, for the log.
pub(crate) fn kind_of(objects: &[PlacedObject], src_index: usize) -> String {
    objects.get(src_index).map_or_else(|| "creature".to_string(), |object| object.kind.to_lowercase())
}
