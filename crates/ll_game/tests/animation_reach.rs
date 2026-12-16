#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! The animation audit — the owner's last bullet of 2026-12-14: “veryfication
//! that every animation is used especialy in context of creatures”.
//!
//! This is reachability, not a grep. For every `(kind, state)` pair a level the
//! catalog lists writes in its `manifest.ron`, the audit asks whether a machine
//! of this engine can stand on that state at all:
//!
//!   * **rest** — the state an object's script puts first, or names `A_RUN`, is
//!     the one the load draws it at (`creatures::run_anim_index`,
//!     `creatures::rest_frame`);
//!   * **role** — a machine asks the state by the role name the record's own
//!     name grammar states (`A_ATAK`, `A_DOSTAL`, `A_DEAD`: “A name names its
//!     role, not its letter”, `docs/engine-conventions.md`);
//!   * **chain** — a machine that walks a script follows one of its
//!     `transitions:` lines, or releases a `gate:`, on a word that machine
//!     raises — and only out of a state it could already stand on;
//!   * **shape** — a record that names no end is read for one: the state that
//!     only the wound word enters, writes no way out, and ends on a blank row
//!     IS that animal's end, and the felled body wears it
//!     (`creatures/classify::the_death_a_wound_line_drew`, 2026-12-16 — the
//!     mirror below is `the_end_a_wound_line_drew_at_the_record`, and
//!     `the_shape_read_of_an_unnamed_end_fires_on_the_records_that_drew_one`
//!     pins its census).
//!
//! What is left is UNASKED, and every unasked state stands in `REGISTER`
//! below with its reason: a law, a record that makes it meaningless here, or
//! “no path in this engine reaches it” — the tone the load already uses (“this
//! level's lion has no attack states”). A state a later change reaches has to
//! come out of the register, or this test says so; that is how the register
//! stays the truth and not a list. Nothing here is *reached* to make the count
//! green — the owner's own words in that bullet are the order: reaching a state
//! needs a reason at the controls, and every item of this list carries one.
//!
//! The machine table is the honest part, so it is the table
//! `docs/gameplay-mechanics.md` §Who raises a condition prints, and the record
//! side is `docs/asset-pipeline.md` §Every state a level writes is read or
//! named. `the_audit_table_names_words_the_cited_code_still_raises` checks the
//! table against the engine's own source, so a machine row cannot quietly
//! outlive the code it describes.
//!
//! What this does NOT claim: that a reached state's PICTURE is on screen. A
//! state can be entered by a machine and drawn from another state's art — the
//! water gait's `[A_UP]`/`[A_DOWN]` are states the gait runs whose picture was
//! the forward pose until the owner asked otherwise. The register names each
//! case like that on its own line.

use ll_format::manifest::{Manifest, NO_ART_FRAME, PlacedObject};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// One state of one script, flattened to what the audit asks about: the pair,
/// whether the record puts it first or names its role, its own `gate:`, and the
/// lines it writes as `(to, condition)` exactly as the bundle states them.
struct Written {
    kind: String,
    state: String,
    rest: bool,
    gate: Option<String>,
    transitions: Vec<(String, String)>,
}

/// What one machine of this engine may enter, from where, and on which words.
/// Every row is the code as it stands at this commit and names the reading it
/// mirrors; a machine that never follows a line raises no word, and that is why
/// some records' states stay unasked.
struct Machine {
    name: &'static str,
    /// The condition words it follows a transition or releases a gate on.
    raises: &'static [&'static str],
    /// A transition counts only out of one of these states; empty means any
    /// state of the family it owns.
    walks_from: &'static [&'static str],
    /// The role names it asks a state by, verbatim.
    asks: &'static [&'static str],
    /// The role grammar it asks by, tested as the code tests it (`starts_with`).
    asks_by_prefix: &'static [&'static str],
    /// The module this row mirrors, checked by the citation test below.
    cited_in: &'static str,
    /// Words the code spells by construction rather than as a literal, checked
    /// by their prefix.
    built_by: &'static [(&'static str, &'static str)],
}

const ANIMAL: Machine = Machine {
    // `creatures::from_placed` reads the play out of the states it names: the
    // walk (`run_anim_index`), the vertical hunt (`A_RUN_UP`/`A_RUN_DN`,
    // read at the load and worn by `creatures/step.rs`'s hunt branch for a
    // swimming animal whose record writes both), the strike (`A_ATAK`, whose
    // `contact:` row arms
    // the window), the wound (`A_DOSTAL` and the two named reactions), the
    // death (`A_DEAD`) — and, for a record that writes no `A_DEAD` at all,
    // the end its own wound line drew, read from the shape of its rows and
    // its lines (`classify::the_death_a_wound_line_drew`, 2026-12-16; the
    // audit's mirror is `the_end_a_wound_line_drew_at_the_record` and its
    // census is pinned by a test below). It does not walk the animal's
    // script: it asks these.
    name: "the animal's own play",
    raises: &["AC_ENEMY", "AC_XCHG_LEVEL", "K_NEVER"],
    walks_from: &[],
    asks: &[
        "A_RUN",
        "A_RUN1",
        "A_RUN_UP",
        "A_RUN_DN",
        "A_ATAK",
        "A_DEAD",
        "A_DOSTAL",
        "A_DOSTAL_MIECZEM",
        "A_DOSTAL_KOKOSEM",
    ],
    // `creatures::its_script_speaks_flight` is a `starts_with("A_FLY")` test.
    asks_by_prefix: &["A_FLY"],
    cited_in: "creatures.rs",
    built_by: &[("A_FLY", "its_script_speaks_flight")],
};

const FLIGHT: Machine = Machine {
    // `creatures::fight` walks a flying animal's chain: the fight signal on
    // `K_GEN1`/`K_GEN2`, then the `AC_BREAK_NEXT` hand-offs of its flight.
    name: "a flying animal's chain",
    raises: &["K_GEN1", "K_GEN2", "AC_BREAK_NEXT"],
    walks_from: &[],
    asks: &["A_START_FLY", "A_ODLOT"],
    asks_by_prefix: &[],
    cited_in: "creatures/fight.rs",
    built_by: &[],
};

const SET_PIECE: Machine = Machine {
    // `gadgets`: `park` holds a state behind `K_NEVER`, `answer_at_rest` and
    // `answer_shot` ask the next state with `K_GEN1`, `step` follows the state's
    // own `AC_BREAK_NEXT` hand-off, `branch_cycle` a branch's `AC_START`/
    // `AC_OFF`. It walks whatever state it already stands on.
    name: "a set piece's machine",
    raises: &["AC_BREAK_NEXT", "K_GEN1", "K_GEN2", "AC_START", "AC_OFF", "K_NEVER"],
    walks_from: &[],
    asks: &["A_RUN", "A_IDLE", "A_WAIT", "A_GROW", "A_BREAK", "A_SHAKE", "A_DROP", "A_JUMP"],
    asks_by_prefix: &[],
    cited_in: "gadgets.rs",
    // `deflection_ask` matches a `K_GEN` prefix, `from_placed` a `K_` prefix.
    built_by: &[("K_GEN", "deflection_ask"), ("K_", "from_placed")],
};

const WATER: Machine = Machine {
    // `mechanics`: the flow (`A_RUN`) and the pool a switch feeds — the held
    // `A_STOP`, its `AC_BREAK_NEXT` out, then `A_GO`, then `A_STAND`. The
    // switch's own word is read off the record, not spelled here
    // (`Boulder::waits_for`), so this machine releases a gate on the word the
    // level states but follows no line on a switch word of its own.
    name: "the water and its boulders",
    raises: &["AC_BREAK_NEXT"],
    walks_from: &[],
    asks: &["A_RUN", "A_STOP", "A_GO", "A_STAND"],
    asks_by_prefix: &[],
    cited_in: "mechanics.rs",
    built_by: &[],
};

const GROWER: Machine = Machine {
    // `plant_art`: the can's ask (`K_GEN2`) opens the grow; the grow's own
    // `AC_BREAK_NEXT` hands on, or `[A_WAIT]` waits.
    name: "the plant that grows",
    raises: &["K_GEN2", "AC_BREAK_NEXT"],
    walks_from: &[],
    asks: &["A_GROW", "A_WAIT"],
    asks_by_prefix: &[],
    cited_in: "plant_art.rs",
    built_by: &[],
};

const CROWN_BOX: Machine = Machine {
    // `entities`: a crown's standing state answers the meet with its own
    // `AC_BREAK_NEXT` hand-off; a box waits on `A_WAIT`; a popped thing is its
    // `A_DEAD`. The walk is the state the record puts first, and no line of a
    // crown's or a box's script is followed on any other word than its
    // hand-off.
    name: "the crown, the box, the pickable",
    raises: &["AC_BREAK_NEXT"],
    walks_from: &[],
    asks: &["A_DEAD", "A_DRAP", "A_KAMIEN_PR", "A_KILOF_PR", "A_KONEWKA", "A_TWIST", "A_WAIT"],
    asks_by_prefix: &[],
    cited_in: "entities.rs",
    built_by: &[],
};

const THROWN: Machine = Machine {
    // `thrown`: the body the level's own `POCISK` class carries. The flight is
    // asked by name, the end it turns into is asked by name, and the fruit
    // waiting to be taken is `A_RZUT` held by its own `K_GEN1` line — the
    // fight signal the meet raises is the word that ends it (`K_GEN2`).
    name: "the body the level throws",
    raises: &["K_GEN2"],
    walks_from: &[],
    asks: &["A_RZUT", "A_RZUT_UP", "A_DEAD"],
    asks_by_prefix: &[],
    cited_in: "thrown.rs",
    built_by: &[],
};

const CEILING_DRIP: Machine = Machine {
    // `combat::answer_the_dripping_ceiling` runs the generator's own chain on
    // `combat::advance_the_placements_chain`: the swell (`A_IDLE`) hands the
    // release (`A_GEN`) when its clock runs out, and the release hands back on
    // `AC_BREAK_NEXT`. The release is the one state this machine asks by name —
    // the moment its chain reaches it is the moment a drop is born. It asks no
    // end: nothing this engine does ends a generator.
    name: "the dripping ceiling",
    raises: &["AC_TIME", "AC_BREAK_NEXT"],
    walks_from: &[],
    asks: &["A_GEN"],
    asks_by_prefix: &[],
    cited_in: "combat.rs",
    built_by: &[],
};

const RELEASED_DROP: Machine = Machine {
    // The body the dripping ceiling releases. It walks no line of its record —
    // its one state is a still frame held by the `physics=` that falls it — and
    // the engine asks its `A_DEAD` by role where the level's ground ends that
    // fall (`Terrain::surface_below`, `level_build::CeilingDrip`).
    name: "a released drop",
    raises: &[],
    walks_from: &[],
    asks: &["A_DEAD"],
    asks_by_prefix: &[],
    cited_in: "combat.rs",
    built_by: &[],
};

/// The lion's own machines. His script is one list, so which machine may walk a
/// line is decided by the state the line starts from.
const LION_GROUND: Machine = Machine {
    // `world::level_records` reads his states by name into actions; `combat`
    // the blows, `thrown` the throw, `lion::ride` the ride and the level's end.
    // The one line it follows is the standing state's own clock: `[A_DRAP]`'s
    // `AC_TIME` raises the Walkman (`lib::tick_sit_trigger`, and the law is on
    // `lion::Lion::start_walkman`).
    name: "the lion on the ground",
    raises: &["AC_TIME"],
    walks_from: &["A_DRAP", "A_STAND"],
    asks: &[
        "A_WALK",
        "A_DRAP",
        "A_JUMP",
        "A_LOOKUP",
        "A_LOOKDOWN",
        "A_KAMIEN",
        "A_KILOF",
        "A_RZUT",
        "A_RZUT_UP",
        "A_TO_BOR",
        "A_BORRING",
        "A_BOR_END",
        "A_WSP",
        "A_WSP_LIN",
        "A_WYJSCIE",
        "A_WPAD",
        "A_ODLOT",
        "A_DEAD",
    ],
    asks_by_prefix: &[],
    cited_in: "world/level_records.rs",
    built_by: &[],
};

const LION_FIGHT: Machine = Machine {
    // `combat`: his blows and the weapon's aim states — the strike that owns
    // the picture (`A_FIGHT*`, the packa's three poses), the wound, the death,
    // and the two signals his own rows write (`AC_SHOW_CROWN` on the meet with
    // a crown, `AC_XCHG_LEVEL` on the level's end). It walks only out of the
    // states this module names.
    name: "the lion's blows and aim",
    raises: &["AC_BREAK_NEXT", "AC_TIME", "AC_SHOW_CROWN", "AC_XCHG_LEVEL", "K_FIRE", "K_GEN1"],
    walks_from: &["A_DEAD", "A_DOSTAL", "A_FIGHT", "A_FIGHT_UP", "A_FIGHT_DOWN", "A_FIGHT_END", "A_TWIST"],
    asks: &[
        "A_DEAD",
        "A_DOSTAL",
        "A_TWIST",
        "A_FIGHT",
        "A_FIGHT_UP",
        "A_FIGHT_DOWN",
        "A_FIGHT_END",
        "A_FG_PACKA",
        "A_FG_PACKA_UP",
        "A_FG_PACKA_DN",
    ],
    asks_by_prefix: &["A_DOSTAL", "A_FIGHT", "A_FG_PACKA"],
    cited_in: "combat.rs",
    built_by: &[],
};

const LION_PROPS: Machine = Machine {
    // `entities`: the props his hands answer — the pickaxe and the axe at the
    // rock and the knot, the newka, the crown's twist. Asked by name, and this
    // machine follows no line of the lion's script.
    name: "the props in his hands",
    raises: &[],
    walks_from: &[],
    asks: &["A_KAMIEN_PR", "A_KILOF_PR", "A_KONEWKA", "A_TWIST", "A_WAIT"],
    asks_by_prefix: &[],
    cited_in: "entities.rs",
    built_by: &[],
};

const LION_WATER: Machine = Machine {
    // `lion::swim::load_swim_medium` reads the family out of the words its
    // states write — the gait is the state with two vertical steers that each
    // release back to it, its art pair on `AC_BREAK_NEXT`, its stand on
    // `AC_DUP`, its reaction on `AC_ENEMY_ATC`, the way in on
    // `|K_JUMP,K_UP`. `step_swimming` then walks that family on those words.
    name: "the lion's water gait",
    raises: &["K_UP", "K_DOWN", "AC_BREAK_NEXT", "AC_DUP", "AC_ENEMY_ATC"],
    walks_from: &[],
    asks: &[],
    asks_by_prefix: &[],
    cited_in: "lion/swim.rs",
    // `asks_a_key` matches any word that starts with `K`, `!K` or `|K`.
    built_by: &[("K", "asks_a_key")],
};

const LION_BORED: Machine = Machine {
    // `lion::ladder::load_bored_ladder` reads the chain the gait's own
    // `AC_TIME` word opens — the root that word names, and the stages
    // behind its `K_GEN*` words — and `step_bored_ladder` walks it. The
    // states' key words and `AC_BREAK_NEXT` returns stay the gait's
    // machine's; this one raises only the chain's own lines.
    name: "the idle chain his gait opens",
    raises: &["AC_TIME", "K_GEN1", "K_GEN2", "K_GEN3", "K_GEN4"],
    walks_from: &["A_SWIM", "A_SWIM_WB", "A_BORING"],
    asks: &[],
    asks_by_prefix: &["A_BORING"],
    cited_in: "lion/ladder.rs",
    built_by: &[],
};

const LION_FIRE: Machine = Machine {
    // `lion::fire::load_fire_family` reads the poses their ask words name and
    // measures each one's muzzle; `water_pose` then asks the gait the forward
    // pose on the tool key alone and the vertical pair with the matching steer
    // key held — the law is “THE STEERERS AIM THE WEAPON WHEN THE TOOL KEY IS
    // DOWN” (docs/gameplay-mechanics.md, 2026-12-14, reversing the law of
    // 2026-12-13 its text cites). The vertical key-words themselves are still
    // raised by the gait's machine, which is where the code spells them.
    name: "the lion's aim on the water",
    raises: &["K_FIRE", "K_F1", "AC_BREAK_NEXT", "AC_ENEMY_ATC"],
    walks_from: &["A_SWIM", "A_SWIM_WB", "A_UP", "A_DOWN"],
    asks: &[],
    asks_by_prefix: &[],
    cited_in: "lion/fire.rs",
    built_by: &[("K_F", "FIRE_KEYS")],
};

const LION_RIDE: Machine = Machine {
    // `lion::ride`: `is_flight` reads the flight states by their direction
    // words, `boarding` opens the chain on `K_GEN3`, `bored` follows the
    // flight's own `AC_TIME` edge into the wait, its two branch words
    // `K_GEN1`/`K_GEN2`, and each branch's `AC_BREAK_NEXT` chain.
    name: "the lion's balloon ride",
    raises: &["AC_TIME", "K_GEN1", "K_GEN2", "K_GEN3", "AC_BREAK_NEXT", "K_FWD", "K_BKWD", "K_UP", "K_DOWN"],
    walks_from: &[],
    asks: &["A_CHANGE_LEVEL", "A_FINISH_LEVEL", "A_RUN"],
    asks_by_prefix: &["A_FLY", "A_GO_BALON", "A_START_LAD"],
    cited_in: "lion/ride.rs",
    built_by: &[],
};

/// Every machine, in the order the citation test walks them.
const ALL_MACHINES: &[&Machine] = &[
    &ANIMAL,
    &FLIGHT,
    &SET_PIECE,
    &WATER,
    &GROWER,
    &CROWN_BOX,
    &THROWN,
    &CEILING_DRIP,
    &RELEASED_DROP,
    &LION_GROUND,
    &LION_FIGHT,
    &LION_PROPS,
    &LION_WATER,
    &LION_BORED,
    &LION_FIRE,
    &LION_RIDE,
];

/// The kinds that are not animals and not the lion, and the machine the load
/// gave them. Each mirrors that classifier by name.
fn machine_for_kind(kind: &str, manifest: &Manifest) -> Option<&'static Machine> {
    // `level_build::is_crown`, `entities::is_surprise_box`, `items`: the
    // crowns, the boxes and the pickables answer the meet, not a script.
    if matches!(kind, "KORONA" | "SURPRISE" | "BERLO" | "GWIAZDKI" | "ZARROW") {
        return Some(&CROWN_BOX);
    }
    // `thrown::Thrown`: the fruit and bodies the level throws.
    if matches!(kind, "POCISK") {
        return Some(&THROWN);
    }
    // `mechanics::Water::is_water` and `Boulder::is_boulder`.
    if matches!(kind, "WODA" | "PIANA" | "SPLYW" | "KAMIEN" | "GLAZ" | "KOTWICA") {
        return Some(&WATER);
    }
    // `level_build::is_a_ceiling_drip_generator`/`is_a_ceiling_drip`: the
    // dripping ceiling walks its own swell-and-release chain, and the drop it
    // releases has its end asked where the level's ground ends its fall
    // (`combat::answer_the_dripping_ceiling`).
    if matches!(kind, "KROPLA") {
        return Some(&CEILING_DRIP);
    }
    if matches!(kind, "KROPLAS") {
        return Some(&RELEASED_DROP);
    }
    // `plant_art` owns the can-watered growers.
    if matches!(kind, "PLANT") {
        return Some(&GROWER);
    }
    // `gadgets::is_painted_atmosphere`: the painted atmosphere and the oil film
    // are drawn at the picture their record puts first and asked by nothing —
    // no machine of this engine walks their states.
    if matches!(kind, "ANIBACK" | "OLEJ") {
        return None;
    }
    // `gadgets::is_sign`/`is_branch`/`is_mount`/`is_wall_rock`/`is_wall_target`
    // and the rope, ladder and catapult families: the load names these set
    // pieces, and their machine walks whatever state it already stands on.
    if matches!(
        kind,
        "ZTABL"
            | "JROPE"
            | "BRANCH"
            | "JBRANCH"
            | "TREE"
            | "SKALA"
            | "SKALA_A"
            | "KONIK"
            | "KATAPULT"
            | "DRABINKA"
            | "LINA"
            | "PALMA"
    ) {
        return Some(&SET_PIECE);
    }
    // `creatures::is_actor` asks for the authored play — an armed strike
    // window, or locomotion — before anything else. Measured over the four
    // staged bundles, no kind the load calls a set piece or a prop writes an
    // `A_ATAK` state, which is the strongest word the play speaks.
    let states: Vec<&str> = manifest
        .objects
        .iter()
        .filter(|object| object.kind == kind)
        .flat_map(|object| object.anims.iter().map(|anim| anim.state.as_str()))
        .collect();
    if states.contains(&"A_ATAK") || states.contains(&"A_RUN") || states.iter().any(|state| state.starts_with("A_FLY"))
    {
        return Some(&ANIMAL);
    }
    // Any other script the level wrote is walked by the set piece's machine if
    // it holds a state behind a `gate:` — the idiom `gadgets::park` reads.
    let gated = manifest.objects.iter().any(|object| {
        object.kind == kind && object.anims.iter().any(|anim| anim.gate.as_deref().is_some_and(|word| !word.is_empty()))
    });
    if gated {
        return Some(&SET_PIECE);
    }
    None
}

/// True when a kind's own script speaks flight the way
/// `creatures::its_script_speaks_flight` tests it: the flight chain is walked
/// by `creatures::fight`, which is a second machine over the same script.
fn script_speaks_flight(kind: &str, manifest: &Manifest) -> bool {
    manifest
        .objects
        .iter()
        .filter(|object| object.kind == kind)
        .flat_map(|object| object.anims.iter().map(|anim| anim.state.as_str()))
        .any(|state| state.starts_with("A_FLY") || state == "A_START_FLY" || state == "A_ODLOT")
}

/// The words one condition rests on. The record's own grammar: `,` is AND, a
/// leading `|` is OR, `!` is the word's release — which this engine reads as
/// the same machine's answer, so the word is what counts.
fn condition_words(condition: &str) -> (Vec<String>, bool) {
    let any_of = condition.starts_with('|');
    let body = condition.trim_start_matches('|');
    (
        body.split(',')
            .map(|word| word.trim().trim_start_matches('!').to_string())
            .filter(|word| !word.is_empty())
            .collect(),
        any_of,
    )
}

/// True when a machine that raises `raises` can answer this condition at all.
fn machine_raises(machine: &Machine, condition: &str) -> bool {
    let (words, any_of) = condition_words(condition);
    if words.is_empty() {
        return true;
    }
    let answers = |word: &str| {
        machine.raises.contains(&word) || machine.built_by.iter().any(|(prefix, _)| word.starts_with(prefix))
    };
    if any_of { words.iter().any(|word| answers(word)) } else { words.iter().all(|word| answers(word)) }
}

/// Every `(kind, state)` pair the bundle writes, with the lines it writes.
fn states_the_bundle_writes(manifest: &Manifest) -> Vec<Written> {
    let mut written = Vec::new();
    for anim in &manifest.animations {
        written.push(Written {
            kind: "LION".to_string(),
            state: anim.state.clone(),
            // The lion has no record-side rest state: his picture is his
            // action's (`present::lion_playback`), so nothing roots his script.
            rest: false,
            gate: None,
            transitions: anim.transitions.iter().map(|(to, _row, condition)| (to.clone(), condition.clone())).collect(),
        });
    }
    for object in &manifest.objects {
        // `creatures::run_anim_index`: an actor's own script puts its `A_RUN`
        // first for the load, whatever order the record lists it in.
        let rest_state =
            object.anims.iter().find(|anim| anim.state == "A_RUN").map(|anim| anim.state.as_str()).unwrap_or("");
        for (index, anim) in object.anims.iter().enumerate() {
            written.push(Written {
                kind: object.kind.clone(),
                state: anim.state.clone(),
                rest: index == 0 || anim.state == rest_state,
                gate: anim.gate.clone(),
                transitions: anim.transitions.iter().map(|(to, condition)| (to.clone(), condition.clone())).collect(),
            });
        }
    }
    written
}

fn asked_by_role(machine: &Machine, state: &str) -> bool {
    machine.asks.contains(&state) || machine.asks_by_prefix.iter().any(|prefix| state.starts_with(prefix))
}

/// Every word one of a record's lines rests on names the landing of a blow.
/// The record's own grammar: `,` is AND, `|` is OR, `!` is the same word's
/// release — and `AC_ENEMY`/`AC_ENEMY_ATC` are the words the records key
/// their wound reels with. Mirrored from the classifier, which splits the
/// same way.
fn every_word_names_a_wound(condition: &str) -> bool {
    let words: Vec<&str> = condition.split(['|', ',']).map(str::trim).filter(|word| !word.is_empty()).collect();
    !words.is_empty() && words.iter().all(|word| word.trim_start_matches('!').starts_with("AC_ENEMY"))
}

/// THE FOURTH WAY, mirrored from the code: THE END A RECORD DREW WITHOUT
/// NAMING IT. `creatures/classify.rs` reads this shape — a record with no
/// `A_DEAD`, and a state that only the wound words enter, writes no way out
/// of itself, and whose last row names no picture — and stands the felled
/// body on it. The law, the record it cites and the census it states are the
/// classifier's; this mirror only lets the audit count what the engine
/// already plays, and `the_shape_read_of_an_unnamed_end_fires_on_the_records_
/// that_drew_one` keeps its answer pinned to that census.
fn the_end_a_wound_line_drew_at_the_record(object: &PlacedObject) -> Option<String> {
    if object.anims.iter().any(|anim| anim.state == "A_DEAD") {
        return None;
    }
    object
        .anims
        .iter()
        .find(|end_state| {
            !end_state.timeline.is_empty()
                && end_state.transitions.is_empty()
                && end_state.timeline.last().is_some_and(|(frame, _, _)| *frame == NO_ART_FRAME)
                && object.anims.iter().any(|other_state| {
                    other_state
                        .transitions
                        .iter()
                        .any(|(to, condition)| to == &end_state.state && every_word_names_a_wound(condition))
                })
        })
        .map(|end_state| end_state.state.clone())
}

/// The machines that own one kind's script. The lion's script belongs to his
/// several machines at once; every other kind has the one the load gave it.
fn machines_for(kind: &str, manifest: &Manifest) -> Vec<&'static Machine> {
    if kind == "LION" {
        return vec![&LION_GROUND, &LION_FIGHT, &LION_PROPS, &LION_WATER, &LION_BORED, &LION_FIRE, &LION_RIDE];
    }
    let owner = machine_for_kind(kind, manifest);
    let mut machines: Vec<&'static Machine> = owner.into_iter().collect();
    // The flight chain is a second machine over the same script
    // (`creatures::its_script_speaks_flight` is what routes it there).
    if owner.is_some() && script_speaks_flight(kind, manifest) {
        machines.push(&FLIGHT);
    }
    machines
}

/// The states the walk can start from for one machine: a machine walks out of
/// its own family, and `walks_from` narrows that where the code does.
fn walks_out_of(machine: &Machine, from: &str) -> bool {
    if machine.walks_from.is_empty() {
        return true;
    }
    machine.walks_from.contains(&from) || (!machine.asks.is_empty() && asked_by_role(machine, from))
}

/// Which states of this bundle a machine can stand on, and how it got there.
fn the_states_this_engine_reaches(manifest: &Manifest) -> BTreeMap<String, String> {
    let written = states_the_bundle_writes(manifest);
    let mut reached: BTreeMap<String, String> = BTreeMap::new();
    let key_of = |state: &Written| format!("{}\t{}", state.kind, state.state);
    for state in &written {
        let key = key_of(state);
        if state.rest && !reached.contains_key(&key) {
            reached.insert(key, "the state the record puts first".to_string());
        }
    }
    for state in &written {
        let key = key_of(state);
        if reached.contains_key(&key) {
            continue;
        }
        for machine in machines_for(&state.kind, manifest) {
            if asked_by_role(machine, &state.state) {
                reached.insert(key, format!("asked by role in {}", machine.cited_in));
                break;
            }
        }
    }
    // THE FOURTH WAY — the end a record drew without naming it, read off the
    // shape and not the name. Only the animal's own machine reads a record
    // this way (`creatures::from_placed` → `classify::the_death_a_wound_line_
    // drew`), so only the kinds that machine owns are asked.
    for object in &manifest.objects {
        if !machines_for(&object.kind, manifest).iter().any(|machine| std::ptr::eq(*machine, &ANIMAL)) {
            continue;
        }
        if let Some(end) = the_end_a_wound_line_drew_at_the_record(object) {
            let key = format!("{}\t{}", object.kind, end);
            reached.entry(key).or_insert_with(|| {
                "the end its own wound line drew, read by shape in creatures/classify.rs".to_string()
            });
        }
    }
    // A chain, walked to its end: a machine that reaches a state can walk on
    // from it. Nothing here is a single hop.
    for _ in 0..written.len() {
        let mut grew = false;
        for state in &written {
            let key = key_of(state);
            if reached.contains_key(&key) {
                continue;
            }
            if let Some(gate) = &state.gate {
                for machine in machines_for(&state.kind, manifest) {
                    if machine_raises(machine, gate) {
                        reached.insert(key.clone(), format!("its own gate `{gate}` released by {}", machine.cited_in));
                        grew = true;
                        break;
                    }
                }
                if reached.contains_key(&key) {
                    continue;
                }
            }
            for from in &written {
                if from.kind != state.kind || from.state == state.state {
                    continue;
                }
                let from_key = key_of(from);
                if !reached.contains_key(&from_key) {
                    continue;
                }
                for (to, condition) in &from.transitions {
                    if to != &state.state {
                        continue;
                    }
                    for machine in machines_for(&state.kind, manifest) {
                        if walks_out_of(machine, &from.state) && machine_raises(machine, condition) {
                            reached.insert(
                                key.clone(),
                                format!("`{}` = {condition} followed by {}", from.state, machine.cited_in),
                            );
                            grew = true;
                            break;
                        }
                    }
                    if reached.contains_key(&key) {
                        break;
                    }
                }
                if reached.contains_key(&key) {
                    break;
                }
            }
        }
        if !grew {
            break;
        }
    }
    reached
}

/// Every state the audit cannot reach, and the reason it stays unasked. This is
/// the register the owner asked for: an outcome for every unread animation, in
/// the wording the load itself uses. A state this table lists that the engine
/// DOES reach is a stale line, and the test says which; a state the audit
/// cannot reach that this table does NOT list fails it. The reasons were read
/// off the bundles with the same questions the model asks: what names the
/// state, and what line leads to it.
const REGISTER: &[(&str, &str, &str, &str)] = &[
    // THE WALL AND ITS TARGET, THE MOUNT. Their own ends are not asked because
    // their records end them another way: the wall falls through `A_DESTROY`,
    // the target's chain stops at `A_RUN3`, the ride ends on its own rows.
    (
        "ena-03",
        "SKALA",
        "A_DEAD",
        "nothing names it and no line leads to it: the wall's end the record spells is its `A_DESTROY` chain, which the machine walks",
    ),
    (
        "ena-03",
        "SKALA_A",
        "A_DEAD",
        "nothing names it and no line leads to it: the target's chain ends at `A_RUN3` with no line out, and its script writes no gate to release",
    ),
    (
        "ena-03",
        "KONIK",
        "A_DEAD",
        "nothing names it and no line leads to it: the mount is never killed, the ride ends on its own rows",
    ),
    // THE PAINTED ATMOSPHERE (`gadgets::is_painted_atmosphere`): drawn at the
    // picture its record puts first, and no machine of this engine asks or
    // follows any of its other states.
    (
        "ena-03",
        "ANIBACK",
        "A_WAIT",
        "the painted atmosphere: `gadgets::is_painted_atmosphere` names this family to refuse it a face, and no machine asks its states — only the rest state the record puts first is drawn",
    ),
    // THE ANIMALS' OWN STAGES — the owner’s “especially in context of
    // creatures”. This engine asks an animal's play BY ROLE (walk, strike at
    // its `contact:` row, wound, death) and never walks its script, so the
    // stages its records chain with `AC_TIME`/`K_GEN2`/`AC_ENEMY_ATC` stay
    // unasked. Reached: their `A_RUN`, `A_ATAK`, `A_DOSTAL`, `A_DEAD`, the
    // vertical hunt variants `A_RUN_UP`/`A_RUN_DN` for every swimmer whose
    // record writes both (asked by role since the water hunt of 2026-12-15),
    // and — read by shape, not by name — the end a record that writes no
    // `A_DEAD` drew with its wound line (`RYBKA`'s `A_ESCAPE`, 2026-12-16).
    (
        "ena-03",
        "KRAB",
        "A_READY",
        "the alert stage before the strike, spelled `A_FOLLOW = AC_TIME → A_READY` and back on `K_GEN2`: no machine raises those words for an animal",
    ),
    (
        "ena-03",
        "KRAB",
        "A_FOLLOW",
        "the walk-to-his-post stage, spelled `A_READY = AC_TIME → A_FOLLOW` and `A_RUN = K_GEN2 → A_FOLLOW`: the engine asks one run state per animal",
    ),
    (
        "ena-03",
        "ROZGW",
        "A_READY",
        "the same alert stage as the crab's, for the starfish: spelled on `AC_TIME`/`K_GEN2`, and no machine raises those words for an animal",
    ),
    (
        "ena-03",
        "ROZGW",
        "A_FOLLOW",
        "the same walk-to-his-post stage: spelled on `AC_TIME`/`K_GEN2`; one run state per animal is asked",
    ),
    // `RYBKA`'s `A_ESCAPE` came out of this register on 2026-12-16 at the
    // owner's report that no fish of that level ever shows its end: the
    // engine now reads that record's own wound line as its end (the shape
    // read is `classify::the_death_a_wound_line_drew`, mirrored above).
    // THE DROP FAMILY, still partly unread after the 2026-12-15 working of the
    // owner's ask (*"should be implemented droped drops — dripping at designated
    // points, dealing damage on contact"*): the generators' release and the
    // drops' end are now asked by `combat::answer_the_dripping_ceiling` — cited
    // here as taken out — and what remains unasked is the DEATH of a generator.
    // Nothing ends one: the level's seven stand for the whole run, and their
    // `A_DEAD` is the record's unwritten end of a thing that does not end.
    (
        "ena-03",
        "KROPLA",
        "A_DEAD",
        "nothing names it and no line leads to it: nothing this engine does ends a generator",
    ),
    (
        "ena-03",
        "PILAGEN",
        "A_GEN",
        "the saw-generator's release, spelled `A_IDLE = AC_TIME(,K_GEN1) → A_GEN`: the drop family's shape of 2026-12-14 was worked for the drops; this generator keeps its release unasked, and its 46 sawfish are their own placements",
    ),
    (
        "ena-03",
        "PILAGEN",
        "A_DEAD",
        "nothing names it and no line leads to it: nothing this engine does ends a generator",
    ),
    // RAN.01 — the emitters' stage ladders and a second spelling of one state.
    (
        "ran-01",
        "DNGANI",
        "A_MIDDLE",
        "the first stage of the emitter's ladder, spelled `A_RUN = AC_TIME → A_MIDDLE`: the engine reads the emitter's rows for its `F=`/`T=` words and its children for the generator's own strip, and walks no stage chain",
    ),
    (
        "ran-01",
        "DNGANI",
        "A_MIDDLE1",
        "the ladder's second stage, spelled from `A_RUN = AC_TIME`: nothing walks an emitter's `AC_TIME` chain",
    ),
    (
        "ran-01",
        "DNGANI",
        "A_MIDDLE2",
        "the ladder's third stage, spelled from `A_RUN1 = AC_TIME`: nothing walks an emitter's `AC_TIME` chain",
    ),
    (
        "ran-01",
        "DNGANI",
        "A_RUN2",
        "the ladder's high stage, spelled from `A_MIDDLE2 = K_GEN1`: no machine raises `K_GEN1` for an emitter",
    ),
    (
        "ran-01",
        "DNGANI",
        "A_RUN3",
        "the ladder, spelled from `A_RUN2 = AC_TIME`: nothing walks an emitter's `AC_TIME` chain",
    ),
    (
        "ran-01",
        "DNGANI",
        "A_HIGH1",
        "the ladder, spelled from `A_RUN3 = AC_TIME`: nothing walks an emitter's `AC_TIME` chain",
    ),
    (
        "ran-01",
        "DNGANI",
        "A_HIGH2",
        "the ladder's last stage back to `A_RUN = AC_TIME`: nothing walks an emitter's `AC_TIME` chain",
    ),
    (
        "ran-01",
        "PIOR_RAN",
        "A_RUN2",
        "the flame jet's stage ladder, spelled `A_RUN1 = AC_TIME → A_RUN2`: nothing walks an emitter's `AC_TIME` chain",
    ),
    ("ran-01", "PIOR_RAN", "A_RUN3", "the same ladder back to its `A_RUN`: nothing walks an emitter's `AC_TIME` chain"),
    (
        "ran-01",
        "LION",
        "A_DEAD1",
        "RAN.01 spells its lion's death twice: the engine asks the death by the one name `A_DEAD` (`world::level_records`), and this second spelling chains only to itself",
    ),
    // ZARIA.01 AND ZARIA.02 — the lion's climb-edge, blocked-walk and air
    // chain. Their names are not in the engine's lion vocabulary (it reads the
    // climb by `A_WSP`/`A_WSP_LIN` and the air as its own `Action::Air`), and
    // the words those lines rest on — `AC_EDGE`, `AC_BLOK`, `AC_ONAIR` — are
    // raised by no machine here. This is the report's finding, not a bug to
    // reach for: the levels ask for nothing that their play needs.
    (
        "zaria-01",
        "WODA",
        "A_RUN_AF",
        "the flow's after-variant, spelled `A_RUN = K_GEN1 → A_RUN_AF` with no line out: the water machine asks the flow and the pool's four stages and follows only the `AC_BREAK_NEXT` edge its records write; a switch word releases a boulder's own gate (`Boulder::waits_for`), never a line like this",
    ),
    (
        "zaria-01",
        "LION",
        "A_JUMP_DOWN",
        "the script's first entry, but the lion has no record-side rest state, and nothing names this one or leads to it",
    ),
    (
        "zaria-01",
        "LION",
        "A_SCIAG",
        "the climb's entry down, spelled `A_DRAP`/`A_WALK = AC_EDGE,K_DOWN → A_SCIAG`: the climb is asked by state name and no machine raises `AC_EDGE`",
    ),
    (
        "zaria-01",
        "LION",
        "A_PODCIAG",
        "the climb's exit up, spelled `A_WSP`/`A_WSP_LIN = AC_EDGE,K_UP → A_PODCIAG`: no machine raises `AC_EDGE`",
    ),
    (
        "zaria-01",
        "LION",
        "A_ZABLOK",
        "the blocked-walk answer, spelled `A_WALK = AC_BLOK → A_ZABLOK`: a face holds him instead, and no machine raises `AC_BLOK`",
    ),
    (
        "zaria-02",
        "LION",
        "A_JUMP_DOWN",
        "the script's first entry, but the lion has no record-side rest state, and nothing names this one or leads to it",
    ),
    (
        "zaria-02",
        "LION",
        "A_SCIAG",
        "the climb's entry down, spelled on `AC_EDGE,K_DOWN`: the climb is asked by state name and no machine raises `AC_EDGE`",
    ),
    ("zaria-02", "LION", "A_PODCIAG", "the climb's exit up, spelled on `AC_EDGE,K_UP`: no machine raises `AC_EDGE`"),
    (
        "zaria-02",
        "LION",
        "A_ZABLOK",
        "the blocked-walk answer, spelled `A_WALK = AC_BLOK → A_ZABLOK`: a face holds him instead, and no machine raises `AC_BLOK`",
    ),
    (
        "zaria-02",
        "LION",
        "A_FALL_DOWN",
        "his fall is spelled on `AC_ONAIR` out of every ground state; the air is this engine's own state (`Action::Air`), and no machine raises `AC_ONAIR`",
    ),
    (
        "zaria-02",
        "BRANCH",
        "A_DEAD",
        "nothing names it and no line leads to it: the branch's own end is its `AC_START`/`AC_OFF` cycle",
    ),
    (
        "zaria-02",
        "JBRANCH",
        "A_DEAD",
        "nothing names it and no line leads to it: the hung branch's end is the meet that takes it",
    ),
    ("zaria-02", "JROPE", "A_DEAD", "nothing names it and no line leads to it: the rope's end is the climb leaving it"),
    ("zaria-02", "ZTABL", "A_DEAD", "nothing names it and no line leads to it: the sign has no end this engine plays"),
    (
        "zaria-02",
        "ANIBACK",
        "A_SHOW",
        "the painted atmosphere: `gadgets::is_painted_atmosphere` names the family to refuse it a face, and no machine asks its states — only the rest state the record puts first is drawn",
    ),
    (
        "zaria-02",
        "ANIBACK",
        "A_BLINK",
        "the same family's blink: the painting is drawn, never asked, and no line into it is followed",
    ),
];

fn bundle_dir(slug: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked").join(slug)
}

fn staged_levels() -> Vec<String> {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config/catalog.ron"))
        .expect("the catalog is carried here");
    let catalog: ll_game::levels::Catalog = ron::from_str(&text).expect("catalog.ron parses");
    catalog.levels.iter().map(|level| level.slug.clone()).collect()
}

fn manifest_at(slug: &str) -> Manifest {
    let path = bundle_dir(slug).join("manifest.ron");
    let text = std::fs::read_to_string(&path).expect("every listed level is cooked here");
    ron::from_str(&text).expect("manifest.ron parses")
}

#[test]
fn every_state_a_staged_level_writes_is_reached_or_registered() {
    let mut findings = Vec::new();
    for slug in staged_levels() {
        let manifest = manifest_at(&slug);
        let written = states_the_bundle_writes(&manifest);
        let reached = the_states_this_engine_reaches(&manifest);
        let keys: BTreeSet<String> = written.iter().map(|state| format!("{}\t{}", state.kind, state.state)).collect();
        let registered: BTreeSet<String> = REGISTER
            .iter()
            .filter(|(level, ..)| *level == slug)
            .map(|(_, kind, state, _)| format!("{kind}\t{state}"))
            .collect();
        for key in registered.intersection(&reached.keys().cloned().collect()) {
            findings
                .push(format!("{slug}: the register still lists {key}, which the engine reaches — the line must go"));
        }
        for key in keys.difference(&reached.keys().cloned().collect()) {
            if !registered.contains(key) {
                findings.push(format!("{slug}: {key} is reached by nothing here and is not registered — the audit table or the register must say which"));
            }
        }
        for key in &registered {
            if !keys.contains(key) {
                findings.push(format!("{slug}: the register lists {key}, which no bundle writes"));
            }
        }
    }
    assert!(findings.is_empty(), "{} findings:\n{}", findings.len(), findings.join("\n"));
}

#[test]
fn the_audit_table_names_words_the_cited_code_still_raises() {
    let source_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut findings = Vec::new();
    for machine in ALL_MACHINES {
        let file = source_root.join(machine.cited_in);
        let Ok(text) = std::fs::read_to_string(&file) else {
            findings.push(format!("{} cites {}, which is not in the crate", machine.name, machine.cited_in));
            continue;
        };
        let mut code = strip_comments_and_test_modules(&text);
        if let Some(stem) = machine.cited_in.strip_suffix(".rs") {
            let sub_dir = source_root.join(stem);
            if let Ok(entries) = std::fs::read_dir(&sub_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().is_some_and(|e| e == "rs")
                        && path.file_name().is_some_and(|n| n != "tests.rs")
                        && let Ok(sub) = std::fs::read_to_string(&path)
                    {
                        code.push('\n');
                        code.push_str(&strip_comments_and_test_modules(&sub));
                    }
                }
            }
        }
        for word in machine.raises {
            if !code.contains(&format!("\"{word}\"")) {
                findings.push(format!("{} raises {word}, but {} no longer spells it", machine.name, machine.cited_in));
            }
        }
        for name in machine.asks {
            if !code.contains(&format!("\"{name}\"")) {
                findings.push(format!("{} asks {name}, but {} no longer spells it", machine.name, machine.cited_in));
            }
        }
        for (prefix, reader) in machine.built_by {
            if !code.contains(&format!("\"{prefix}")) || !code.contains(reader) {
                findings.push(format!(
                    "{} builds words from \"{prefix}\" in {}, and {} no longer reads it that way",
                    machine.name, reader, machine.cited_in
                ));
            }
        }
    }
    assert!(findings.is_empty(), "{} findings:\n{}", findings.len(), findings.join("\n"));
}

/// The engine's own code, without the comments and test modules that quote
/// records this engine never reads.
fn strip_comments_and_test_modules(text: &str) -> String {
    let mut kept = String::new();
    let mut in_tests = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if !in_tests && trimmed.starts_with("mod tests") {
            in_tests = true;
        }
        if in_tests || trimmed.starts_with('/') || trimmed.starts_with('*') {
            continue;
        }
        kept.push_str(line);
        kept.push('\n');
    }
    kept
}

#[test]
fn the_census_of_states_each_staged_level_writes_is_the_one_this_audit_reads() {
    // The pair count per level is the census the audit is built on: a re-cook
    // that adds a state moves this line first, and the audit has to answer it.
    let mut counts = Vec::new();
    for slug in staged_levels() {
        let manifest = manifest_at(&slug);
        let keys: BTreeSet<String> = states_the_bundle_writes(&manifest)
            .into_iter()
            .map(|state| format!("{}\t{}", state.kind, state.state))
            .collect();
        let kinds: BTreeSet<&str> = keys.iter().map(|key| key.split('\t').next().unwrap_or("")).collect();
        let registered = REGISTER.iter().filter(|(level, ..)| *level == slug).count();
        let reached = the_states_this_engine_reaches(&manifest).len();
        assert_eq!(reached + registered, keys.len(), "{slug}: every pair is reached or registered, never both");
        counts.push(format!(
            "{slug}: {} pairs over {} kinds — {reached} reached, {registered} registered",
            keys.len(),
            kinds.len()
        ));
    }
    counts.sort();
    assert_eq!(
        counts.join("\n"),
        "ena-03: 117 pairs over 30 kinds — 106 reached, 11 registered\n\
         ran-01: 71 pairs over 11 kinds — 61 reached, 10 registered\n\
         zaria-01: 93 pairs over 26 kinds — 88 reached, 5 registered\n\
         zaria-02: 109 pairs over 24 kinds — 98 reached, 11 registered",
        "the audit reads the states the shipped bundles write"
    );
}

#[test]
fn the_shape_read_of_an_unnamed_end_fires_on_the_records_that_drew_one() {
    // The census the law on the classifier states, measured here over every
    // bundle the catalog stages: which records draw an end without naming it.
    let mut drawn: BTreeSet<String> = BTreeSet::new();
    let mut placements = 0_usize;
    for slug in staged_levels() {
        let manifest = manifest_at(&slug);
        for object in &manifest.objects {
            if let Some(end) = the_end_a_wound_line_drew_at_the_record(object) {
                drawn.insert(format!("{slug}: {} → {end}", object.kind));
                placements += 1;
            }
        }
    }
    assert_eq!(
        drawn.into_iter().collect::<Vec<_>>().join("\n"),
        "ena-03: RYBKA → A_ESCAPE",
        "no other record of any staged level draws an end its record never named"
    );
    assert_eq!(placements, 16, "and it is all sixteen of that level's fish, not one placement's quirk");
}
