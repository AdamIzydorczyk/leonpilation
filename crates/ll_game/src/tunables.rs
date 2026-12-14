//! The game's properties, in one table (the user's decision of
//! 2026-12-02, which reverses the old "the feel constants are law,
//! not config" rule: the reversal, its why and its trigger are the
//! dated JOURNAL entry; `docs/engine-conventions.md` states the law
//! as it is now).
//!
//! Every engine constant that IS a property has its name here — not
//! its value. The constant stays in the module that owns it and IS
//! the default, exactly as `config::Audio::default` reads `sound`'s
//! constants; this table is an override, never a re-authoring, and
//! the goldens and the accept routes are byte-identical only at
//! those defaults — a file tunes the game, it never re-authors it.
//! A run resolves in ONE order, `config::merge`'s order extended one
//! layer: the code default first, then the global properties file
//! (`config/game.ron`), then the section of `config/levels.ron` for
//! the level the run actually loaded (keyed by its slug — what
//! `--level` picks by, the catalog's own key), then the command line
//! (`--tune key=value`, repeatable — a flag always wins). A level
//! with no section runs exactly as it does today.
//!
//! What a per-level section may NOT reach: a value the level's own
//! cooked `manifest.ron` states (its `death_line`, its `water_line`,
//! its climb band). That stays the cooked bundle's — one authored
//! source per number (the user, 2026-12-02); this table tunes the
//! engine's constants for a level, never the level's authored law.
//!
//! Anything frame-counted is an integer number of TICKS, never a
//! float of seconds — the physics tick is the only clock
//! (`docs/engine-conventions.md`).
//!
//! The exception list below is the debt register, the way the
//! `too_many_lines` allow list is the length debt: every
//! engine constant the table does not name appears in it by name,
//! one sentence each. `table_covers_every_engine_constant` walks
//! `src/` and fails when a constant carries neither a name nor an
//! exception, or when an exception no longer names a constant — the
//! register cannot rot, in either direction.

use std::collections::BTreeMap;

use crate::config::Launch;
use crate::{
    combat, creatures, entities, follow, gadgets, harpoon, level_build, lion, mechanics, playback, powerups, present,
    sound, thrown,
};

/// A property value as a file or a flag states it: a float, or a
/// whole number (tick-counted windows and counts are whole ticks).
/// Which kind a name takes is the table's, not the file's; a value
/// of the other kind is refused, never converted quietly.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(untagged)]
pub enum PropValue {
    F(f64),
    I(i64),
}

impl PropValue {
    fn as_f32(&self) -> f32 {
        match self {
            PropValue::F(value) => *value as f32,
            PropValue::I(value) => *value as f32,
        }
    }

    fn as_i64(&self) -> Result<i64, String> {
        match self {
            PropValue::I(value) => Ok(*value),
            PropValue::F(value) if value.fract() == 0.0 => Ok(*value as i64),
            PropValue::F(value) => Err(format!("{value} is not a whole number of ticks")),
        }
    }
}

/// Every property, at its resolved value. `Default` is the code's
/// numbers — the engine's own constants, read where they live; the
/// layers above override fields, they never move a value out of its
/// module.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tunables {
    // The jump-feel family and the lion's motion (lion.rs).
    pub jump_velocity: f32,
    pub gravity_rise: f32,
    pub gravity_fall: f32,
    pub apex_hang: f32,
    pub apex_threshold: f32,
    pub max_fall: f32,
    pub jump_cut: f32,
    pub climb_mount_clear: f32,
    pub climb_mount_reach: f32,
    pub climb_pace_fallback_px_per_s: f32,
    pub coyote_ticks: i64,
    pub buffer_ticks: i64,
    pub fight_buffer_ticks: i64,
    pub walk_eps: f32,
    pub run_speed: f32,
    pub ground_accel: f32,
    pub air_accel: f32,
    pub air_intent: f32,
    pub step_tol: f32,
    pub exit_ground_reach: f32,
    // Energy and damage (lion.rs, entities.rs).
    pub energy_at_start: f32,
    pub lion_contact_damage: f32,
    pub water_dive_damage: f32,
    pub hit_impulse_across: f32,
    pub hit_impulse_up: f32,
    pub hit_grace_ticks: i64,
    pub balloon_energy: f32,
    /// What the level's records price their bodies at stays theirs, in the
    /// bundle; what a blow costs the one health is that price at this
    /// scale, to the whole point. `1.0` is the code's own number and every
    /// level's; the law, the one level that asks otherwise, and the
    /// measurement are at `combat::DAMAGE_PRICE_SCALE`.
    pub damage_price_scale: f32,
    // Lives and effects (powerups.rs).
    pub start_lives: u32,
    pub max_lives: u32,
    pub effect_seconds: f32,
    /// Whether this level's question-mark boxes hand over only the
    /// effects the player can see working: `0` is the code's own number
    /// and the book's whole list, `1` refuses invisibility and turned
    /// controls (the law, `powerups::BOX_EFFECTS_ARE_VISIBLE`).
    pub box_effects_are_visible: i64,
    // Sound attenuation (sound.rs).
    pub heard_at: f32,
    pub heard_past: f32,
    // The camera's feel (follow.rs).
    pub dead_zone_view: f32,
    pub lead_view: f32,
    pub smooth_rate: f32,
    pub look_view: f32,
    pub lead_full_v: f32,
    pub lead_follow_rate: f32,
    pub ride_carry_view: f32,
    pub ride_back_edge_view: f32,
    // The level's machinery (mechanics.rs): `follow` is the cliff-
    // head follow distance, `reach`/`side` the pry-stick's length
    // and stance window — the names the module's constants carry.
    pub roll_speed: f32,
    pub follow: f32,
    pub rest_tol: f32,
    pub reach: f32,
    pub side: f32,
    // The gadgets (gadgets.rs).
    pub fling_velocity: f32,
    pub fling_drift_across: f32,
    pub fling_moment: f32,
    /// How much faster a climbable's let-down runs than its record's
    /// rows (the law, `gadgets::LETDOWN_SPEEDUP`).
    pub letdown_speedup: f32,
    pub plant_spring: f32,
    pub pour_reach: f32,
    pub pour_up: f32,
    /// Where along a spring's own line its throw begins and ends, as a
    /// fraction of the line's length (the law, `gadgets::SPRING_START`
    /// and `SPRING_STOP`, measured off the picture's knots).
    pub spring_start: f32,
    pub spring_stop: f32,
    /// How hard a roped spring throws, px/s (the law, `gadgets::ROPE_BOUNCE`).
    pub rope_bounce: f32,
    /// How long a touched branch holds before its record's `AC_TIME` break,
    /// in physics ticks (the law, `gadgets::BRANCH_HOLD_TICKS`).
    pub branch_hold_ticks: i64,
    // The animals (creatures.rs).
    pub melee_reach: f32,
    pub attack_cooldown: f32,
    pub animal_call_gap_seconds: f32,
    pub animal_call_gap_rand_seconds: f32,
    pub animal_call_voices: f32,
    pub throw_range: f32,
    pub fallback_state_seconds: f32,
    pub strike_start: f32,
    pub strike_end: f32,
    pub rhino_notice_px: f32,
    pub pit_respawn_margin: f32,
    // The sky's flock stream (creatures.rs, the user 2026-12-07).
    pub flock_bird_speed: f32,
    pub flock_line_spread: f32,
    pub flock_notice_px: f32,
    pub flock_return_seconds: f32,
    pub flock_return_rand_seconds: f32,
    pub flock_stream_size: f32,
    pub flock_edge_buffer_px: f32,
    // The storm the sky runs between its bolts (level_build.rs, the user,
    // 2026-12-10: "lighting should appears randomly, between 10-20s"). The
    // gap is drawn between the first number and the sum of the two.
    pub storm_gap_seconds: f32,
    pub storm_gap_rand_seconds: f32,
    // The boss fight the level's own bird writes (creatures.rs, the
    // eleventh word on RAN.01 — two stated answers to gaps his record
    // leaves, the arena line his crown stands inside, and how far below
    // the balloon the ride asks for the ground of that arena).
    pub boss_fight_seconds: f32,
    pub boss_bomb_seconds: f32,
    pub boss_arena_px: f32,
    pub boss_stop_px: f32,
    pub boss_flight_lift_px: f32,
    pub ride_ground_reach_px: f32,
    pub ride_forward_boost_px: f32,
    pub ride_vertical_boost_px: f32,
    // The swim gait of a level whose water IS the medium (lion/swim.rs).
    // The records give the shape — `A_SWIM`'s `cap: (10.0, 10.0)`, equal
    // on both axes, `G=0,0` on every row — and no px/s: the magnitudes
    // are the engine's own, cited as such at the constants.
    pub swim_speed: f32,
    pub swim_accel: f32,
    pub swim_drag: f32,
    // The mount ride's drive (lion/ride.rs): the animal's record
    // writes no speed at all — no `physics=` pair anywhere — so this
    // is the engine's number, cited as such at the constant.
    pub mount_ride_speed: f32,
    // The bolt of a fire pose in a level that places no bullet
    // (harpoon.rs): no record states the flight, so these are the
    // engine's numbers, cited as such at the constants.
    pub harpoon_speed: f32,
    pub harpoon_guard_seconds: f32,
    // What the lion throws (thrown.rs).
    pub flight_guard: f32,
    pub throw_arm: f32,
    pub throw_seconds: f32,
    // The picture's own tuned motion (present.rs) and the tuned
    // tempos (playback.rs, entities.rs).
    pub swimmer_leap_stretch: f32,
    pub deflation_carry_view_per_s: f32,
    pub deflation_carry_view: f32,
    pub walk_cycle_seconds: f32,
    pub offered_climb_floor_px_per_s: f32,
    pub kilof_row_ms_scale: f32,
}

impl Default for Tunables {
    // One arm per property the table names: this body's length IS the
    // table's, and shortening it would mean a property with no default.
    #[allow(clippy::too_many_lines)]
    fn default() -> Self {
        Self {
            jump_velocity: lion::JUMP_VELOCITY,
            gravity_rise: lion::GRAVITY_RISE,
            gravity_fall: lion::GRAVITY_FALL,
            apex_hang: lion::APEX_HANG,
            apex_threshold: lion::APEX_THRESHOLD,
            max_fall: lion::MAX_FALL,
            jump_cut: lion::JUMP_CUT,
            climb_mount_clear: lion::CLIMB_MOUNT_CLEAR,
            climb_mount_reach: lion::CLIMB_MOUNT_REACH,
            climb_pace_fallback_px_per_s: lion::CLIMB_PACE_FALLBACK_PX_PER_S,
            coyote_ticks: lion::COYOTE_TICKS,
            buffer_ticks: lion::BUFFER_TICKS,
            fight_buffer_ticks: lion::FIGHT_BUFFER_TICKS,
            walk_eps: lion::WALK_EPS,
            run_speed: lion::RUN_SPEED,
            ground_accel: lion::GROUND_ACCEL,
            air_accel: lion::AIR_ACCEL,
            air_intent: lion::AIR_INTENT,
            step_tol: lion::STEP_TOL,
            exit_ground_reach: lion::EXIT_GROUND_REACH,
            energy_at_start: lion::ENERGY_AT_START,
            lion_contact_damage: lion::LION_CONTACT_DAMAGE,
            water_dive_damage: lion::WATER_DIVE_DAMAGE,
            hit_impulse_across: lion::HIT_IMPULSE_ACROSS,
            hit_impulse_up: lion::HIT_IMPULSE_UP,
            hit_grace_ticks: lion::HIT_GRACE_TICKS,
            balloon_energy: entities::BALLOON_ENERGY,
            damage_price_scale: combat::DAMAGE_PRICE_SCALE,
            start_lives: powerups::START_LIVES,
            max_lives: powerups::MAX_LIVES,
            effect_seconds: powerups::EFFECT_SECONDS,
            box_effects_are_visible: powerups::BOX_EFFECTS_ARE_VISIBLE,
            heard_at: sound::HEARD_AT,
            heard_past: sound::HEARD_PAST,
            dead_zone_view: follow::DEAD_ZONE_VIEW,
            lead_view: follow::LEAD_VIEW,
            smooth_rate: follow::SMOOTH_RATE,
            look_view: follow::LOOK_VIEW,
            lead_full_v: follow::LEAD_FULL_V,
            lead_follow_rate: follow::LEAD_FOLLOW_RATE,
            ride_carry_view: follow::RIDE_CARRY_VIEW,
            ride_back_edge_view: follow::RIDE_BACK_EDGE_VIEW,
            roll_speed: mechanics::ROLL_SPEED,
            follow: mechanics::FOLLOW,
            rest_tol: mechanics::REST_TOL,
            reach: mechanics::REACH,
            side: mechanics::SIDE,
            fling_velocity: gadgets::FLING_VELOCITY,
            fling_drift_across: gadgets::FLING_DRIFT_ACROSS,
            fling_moment: gadgets::FLING_MOMENT,
            letdown_speedup: gadgets::LETDOWN_SPEEDUP,
            plant_spring: gadgets::PLANT_SPRING,
            pour_reach: gadgets::POUR_REACH,
            pour_up: gadgets::POUR_UP,
            spring_start: gadgets::SPRING_START,
            spring_stop: gadgets::SPRING_STOP,
            rope_bounce: gadgets::ROPE_BOUNCE,
            branch_hold_ticks: gadgets::BRANCH_HOLD_TICKS,
            melee_reach: creatures::MELEE_REACH,
            attack_cooldown: creatures::ATTACK_COOLDOWN,
            animal_call_gap_seconds: creatures::ANIMAL_CALL_GAP_SECONDS,
            animal_call_gap_rand_seconds: creatures::ANIMAL_CALL_GAP_RAND_SECONDS,
            animal_call_voices: sound::ANIMAL_CALL_VOICES,
            throw_range: creatures::THROW_RANGE,
            fallback_state_seconds: creatures::FALLBACK_STATE_SECONDS,
            strike_start: creatures::STRIKE_START,
            strike_end: creatures::STRIKE_END,
            rhino_notice_px: creatures::RHINO_NOTICE_PX,
            pit_respawn_margin: creatures::PIT_RESPAWN_MARGIN,
            flock_bird_speed: creatures::FLOCK_BIRD_SPEED,
            flock_line_spread: creatures::FLOCK_LINE_SPREAD,
            flock_notice_px: creatures::FLOCK_NOTICE_PX,
            flock_return_seconds: creatures::FLOCK_RETURN_SECONDS,
            flock_stream_size: creatures::FLOCK_STREAM_SIZE,
            flock_return_rand_seconds: creatures::FLOCK_RETURN_RAND_SECONDS,
            flock_edge_buffer_px: creatures::FLOCK_EDGE_BUFFER_PX,
            storm_gap_seconds: level_build::STORM_GAP_SECONDS,
            storm_gap_rand_seconds: level_build::STORM_GAP_RAND_SECONDS,
            boss_fight_seconds: creatures::BOSS_FIGHT_SECONDS,
            boss_bomb_seconds: creatures::BOSS_BOMB_SECONDS,
            boss_arena_px: creatures::BOSS_ARENA_PX,
            boss_stop_px: creatures::BOSS_STOP_PX,
            boss_flight_lift_px: creatures::BOSS_FLIGHT_LIFT_PX,
            ride_ground_reach_px: lion::RIDE_GROUND_REACH_PX,
            ride_forward_boost_px: lion::RIDE_FORWARD_BOOST_PX,
            ride_vertical_boost_px: lion::RIDE_VERTICAL_BOOST_PX,
            swim_speed: lion::SWIM_SPEED,
            swim_accel: lion::SWIM_ACCEL,
            swim_drag: lion::SWIM_DRAG,
            mount_ride_speed: lion::MOUNT_RIDE_SPEED,
            harpoon_speed: harpoon::HARPOON_SPEED,
            harpoon_guard_seconds: harpoon::HARPOON_GUARD_SECONDS,
            flight_guard: thrown::FLIGHT_GUARD,
            throw_arm: thrown::THROW_ARM,
            throw_seconds: thrown::THROW_SECONDS,
            swimmer_leap_stretch: present::SWIMMER_LEAP_STRETCH,
            deflation_carry_view_per_s: present::DEFLATION_CARRY_VIEW_PER_S,
            deflation_carry_view: present::DEFLATION_CARRY_VIEW,
            walk_cycle_seconds: playback::Animator::WALK_CYCLE_SECONDS,
            offered_climb_floor_px_per_s: playback::OFFERED_CLIMB_FLOOR_PX_PER_S,
            kilof_row_ms_scale: entities::KILOF_ROW_MS_SCALE,
        }
    }
}

impl Tunables {
    /// WHAT A BLOW COSTS THE ONE HEALTH: the price the level's records
    /// wrote, at this level's scale, to the whole point. Rounding is part
    /// of the law and not a display choice: the belt's head is a ten-frame
    /// sheet, one frame a tenth of the bar, so a half point asks the
    /// picture for nothing; a tie goes to the even whole, which is what
    /// keeps this level's `damage=15` at 8 and its `damage=33` at 16 —
    /// the two numbers the word of 2026-12-11 named. The law, the scale
    /// and the measurement are at `combat::DAMAGE_PRICE_SCALE`; every
    /// level's default of `1.0` leaves the record's number standing.
    pub(crate) fn price_of(&self, authored: f32) -> f32 {
        (authored * self.damage_price_scale).round_ties_even()
    }
}

#[cfg(test)]
impl Tunables {
    /// A test's way of asking what a level's OWN run resolves: the code's
    /// defaults with that slug's shipped section of `config/levels.ron`
    /// applied, read from the repository root (a unit test runs at the
    /// crate's own directory, where the property files are not). Nothing a
    /// test writes a scale by hand again.
    pub(crate) fn the_level_asks(slug: &str) -> Self {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = std::fs::read_to_string(root.join(LEVELS_FILE)).expect("the repo carries config/levels.ron");
        let layers: BTreeMap<String, BTreeMap<String, PropValue>> =
            ron::from_str(&text).expect("the shipped level file reads");
        let empty = BTreeMap::new();
        let mut props = Tunables::default();
        apply_layer(&mut props, layers.get(slug).unwrap_or(&empty))
            .expect("the shipped section names only properties the table names");
        props
    }
}

/// The property names and their kinds ('f' a float, 'i' a whole
/// number of ticks or counts), in one list — the field list every
/// door refuses against, exactly as `ConfigFile`'s fields are the
/// launch file's. The coverage test reconciles it against the
/// constants actually in `src/`.
static TABLE: &[(&str, char)] = &[
    ("air_accel", 'f'),
    ("air_intent", 'f'),
    ("animal_call_gap_rand_seconds", 'f'),
    ("animal_call_gap_seconds", 'f'),
    ("animal_call_voices", 'f'),
    ("apex_hang", 'f'),
    ("apex_threshold", 'f'),
    ("attack_cooldown", 'f'),
    ("balloon_energy", 'f'),
    ("damage_price_scale", 'f'),
    ("boss_arena_px", 'f'),
    ("boss_stop_px", 'f'),
    ("boss_flight_lift_px", 'f'),
    ("boss_bomb_seconds", 'f'),
    ("boss_fight_seconds", 'f'),
    ("box_effects_are_visible", 'i'),
    ("ride_carry_view", 'f'),
    ("ride_back_edge_view", 'f'),
    ("ride_ground_reach_px", 'f'),
    ("ride_forward_boost_px", 'f'),
    ("ride_vertical_boost_px", 'f'),
    ("swim_speed", 'f'),
    ("swim_accel", 'f'),
    ("swim_drag", 'f'),
    ("mount_ride_speed", 'f'),
    ("harpoon_speed", 'f'),
    ("harpoon_guard_seconds", 'f'),
    ("branch_hold_ticks", 'i'),
    ("buffer_ticks", 'i'),
    ("climb_mount_clear", 'f'),
    ("climb_mount_reach", 'f'),
    ("climb_pace_fallback_px_per_s", 'f'),
    ("coyote_ticks", 'i'),
    ("dead_zone_view", 'f'),
    ("deflation_carry_view", 'f'),
    ("deflation_carry_view_per_s", 'f'),
    ("effect_seconds", 'f'),
    ("energy_at_start", 'f'),
    ("exit_ground_reach", 'f'),
    ("fallback_state_seconds", 'f'),
    ("fight_buffer_ticks", 'i'),
    ("flock_bird_speed", 'f'),
    ("flock_line_spread", 'f'),
    ("flock_notice_px", 'f'),
    ("flock_return_rand_seconds", 'f'),
    ("flock_edge_buffer_px", 'f'),
    ("flock_return_seconds", 'f'),
    ("flock_stream_size", 'f'),
    ("storm_gap_seconds", 'f'),
    ("storm_gap_rand_seconds", 'f'),
    ("fling_drift_across", 'f'),
    ("fling_moment", 'f'),
    ("fling_velocity", 'f'),
    ("flight_guard", 'f'),
    ("follow", 'f'),
    ("ground_accel", 'f'),
    ("gravity_fall", 'f'),
    ("gravity_rise", 'f'),
    ("heard_at", 'f'),
    ("heard_past", 'f'),
    ("hit_grace_ticks", 'i'),
    ("hit_impulse_up", 'f'),
    ("hit_impulse_across", 'f'),
    ("jump_cut", 'f'),
    ("jump_velocity", 'f'),
    ("kilof_row_ms_scale", 'f'),
    ("lead_follow_rate", 'f'),
    ("lead_full_v", 'f'),
    ("lead_view", 'f'),
    ("letdown_speedup", 'f'),
    ("lion_contact_damage", 'f'),
    ("look_view", 'f'),
    ("max_fall", 'f'),
    ("max_lives", 'i'),
    ("melee_reach", 'f'),
    ("offered_climb_floor_px_per_s", 'f'),
    ("pit_respawn_margin", 'f'),
    ("plant_spring", 'f'),
    ("pour_reach", 'f'),
    ("pour_up", 'f'),
    ("reach", 'f'),
    ("rest_tol", 'f'),
    ("rhino_notice_px", 'f'),
    ("roll_speed", 'f'),
    ("rope_bounce", 'f'),
    ("run_speed", 'f'),
    ("side", 'f'),
    ("smooth_rate", 'f'),
    ("spring_start", 'f'),
    ("spring_stop", 'f'),
    ("start_lives", 'i'),
    ("step_tol", 'f'),
    ("strike_end", 'f'),
    ("swimmer_leap_stretch", 'f'),
    ("strike_start", 'f'),
    ("throw_arm", 'f'),
    ("throw_range", 'f'),
    ("throw_seconds", 'f'),
    ("walk_cycle_seconds", 'f'),
    ("walk_eps", 'f'),
    ("water_dive_damage", 'f'),
];

/// The constants that are not properties, by name, one sentence
/// each — the debt register. Each entry is `<module>.<CONST>` (a
/// bare name only where the name is the same non-property
/// everywhere); `table_covers_every_engine_constant` refuses a line
/// whose constant is gone, as loudly as a constant with no line.
#[cfg(test)] // the register is read by the coverage test; the code
// itself tunes nothing it lists.
static EXCEPTIONS: &[(&str, &str)] = &[
    // The air two birds of one strip keep at the entry: arithmetic on
    // the bodies the game already states (their half-widths) and the
    // shared speed that holds the gap; the user asked the shape ("birds
    // shouldnt overlap", 2026-12-08), not a number (creatures.rs).
    ("creatures.FLOCK_ENTRY_CLEAR_PX", "entry air beyond the two bodies — the no-overlap shape, not a pace"),
    // The clock and what hangs off it: the physics tick is the only
    // clock and it is law, not a knob (docs/engine-conventions.md).
    ("lion.PHYS_DT", "the fixed physics step — the determinism law itself"),
    // The tool-key words the fire poses raise on are the RECORD's
    // condition strings (`"K_FIRE,K_F1"` of ENA's state lists), not
    // a magnitude anything could tune (lion/fire.rs).
    ("lion/fire.FIRE_KEYS", "a record condition word, not a number"),
    (
        "lib.MAX_STEPS_PER_FRAME",
        "the wall clock's catch-up bound on a played run: past it a hitch drops time — a bound on catching up, not a pace of the game",
    ),
    (
        "lib.MEASUREMENT_STEPS_PER_FRAME",
        "how fast a machine walks a step-bounded measurement run. Not the game's pace: the steps and their order are the same at any number of them — verified 2026-12-05 by running one `--steps 1200` scenario at 2, 4, 6, 10 and 20 and against the wall clock, five byte-identical logs",
    ),
    (
        "lion.JUMP_APEX_PX",
        "the measured height his own held jump carries his feet — a measurement of the jump's, not a knob; the ladder-reach gate reads it",
    ),
    ("lion.ENGINE_ITERATION", "the fixed engine beat the blink clocks are counted in"),
    (
        "gadgets.EXACT_PX",
        "how far ABOVE a surface his feet still read as standing on it — the sub-pixel exact-geometry reading the pins keep asking with, not a feel number",
    ),
    (
        "gadgets.SIGN_BRANCH_PX",
        "how far a ZTABL may stand from a plant and still be that plant's number: the record lays its three signs 30, 63 and 71 px beside one branch each and every next branch 125 px away or further — a bound on reading the record's own pairing, not a feel knob",
    ),
    (
        "lion/ride.MOUNT_ARRIVAL_REACH_PX",
        "how far from its mount a `ZONE` is still that mount's arrival ask: ENA.03 lays its mark 31 px east of the animal's box and the corridor's zone stands 157 px away at the wall — a bound on reading the level's own adjacency, not a feel knob (C4, docs/engine-conventions.md §THE MOUNT ANSWERS THE REINS ITS LEVEL MARKS)",
    ),
    (
        "lion/ride.RIDE_IDLE_WAIT_SECONDS",
        "the ride's own `[A_FLY_WUL]` writing `A_FLY_WUL(1)=AC_TIME` and `time=90,120` beside it, read as seconds with its unit cited as unreadable — a reading of the level's record, not a knob (docs/roadmap/v0.3-0.9.md, Pass XXIX)",
    ),
    (
        "lion/swim.GAIT_CLOCK_SECONDS",
        "this engine's own gait cycle, named where it is owned (`playback::Animator::WALK_CYCLE_SECONDS`, the property `walk_cycle_seconds` states): the swim family is counted at that SAME number and cites it, so a second property would be a second name for one knob — and it is not the level's row times, which are cited beside it (docs/engine-conventions.md §The water that IS the level)",
    ),
    (
        "lion/ladder.BORED_CHAIN_GAP_SECONDS",
        "the wait a bored chain holds its root for between two stages: ENA.03's idle rows are twelve of 5 ms, a gait cell and not a wait, so this engine keeps one — at ZARIA.01's scale, that level's `[A_DRAP]=AC_TIME→A_TO_BOR` one pass of its own rows, 14 504 ms, cited here and not shared because no state of ENA's carries it (docs/gameplay-mechanics.md §The idle chain his own gait opens)",
    ),
    (
        "lion/ladder.LAST_BORED_STAGE",
        "the stage a bored chain always ends on, `0012`: the owner's word (his pictures named it, 2026-12-14), not the record's — ENA.03 hangs its four `K_GEN*` words equal off the root and marks no last. A name, not a number",
    ),
    (
        "plant_throw.REACH_DROP_PX",
        "one body of the lion (`BODY_TOP` + `STEP_TOL`): below that a surface is the way DOWN, not a step — a bound on reading the level, not a feel knob",
    ),
    (
        "plant_throw.REACH_LIMIT_PX_PER_S",
        "where the search for a branch's next platform stops; no shipped level asks near it — a bound on the search, not a feel knob",
    ),
    (
        "plant_throw.CHAIN_STEP_BUFFER_PX",
        "half the lion's body (`BODY_TOP` / 2) of height over the bare minimum, asked only of steps that are themselves a spring plant's surface — the chain's middle steps are landed ON, not grazed; a bound on reading the level, not a feel knob",
    ),
    ("present.BLINK_TICKS", "the hurt-blink length derived from that fixed engine beat"),
    (
        "present.CROWN_BLINK_TICKS",
        "the won crown part's flash, counted in that same beat (4 of them): the belt's crown art carries no rows, so no record gives it a pace, and this engine keeps one blink clock",
    ),
    (
        "present.CROWN_SHOW_TICKS",
        "how long that flash is SHOWN, counted from the same clock it is built on: the crown art carries no rows and no record gives the show a length, so this engine keeps one, and it is one length for every ask",
    ),
    ("playback.HELD_MS", "a safety clamp on a stretched hold, not a pace"),
    // Units and derived scales: one number, one owner; a second
    // name would be a second source for one number.
    ("lion.FC_PX_PER_UNIT", "the flow-clock unit scale derived from RUN_SPEED"),
    ("lion.COLUMN_CARRY_PX_PER_S", "an alias of mechanics::COLUMN_SPEED_PX_PER_S, not a second knob"),
    ("mechanics.COLUMN_SPEED_PX_PER_S", "the flow's speed derived from the art's pattern and the step rate"),
    (
        "mechanics.COLUMN_STEPS_PER_SECOND",
        "the art-scroll rate behind that boot constant; the water's own pace is the level's word (`manifest.gameplay.water_speed`)",
    ),
    ("rows.TIME_FEED_SCALE", "the row-ms unit the cooked records are written in — a format law"),
    ("rows.ROW_MS_IN_S", "row-ms per second derived from that unit"),
    (
        "terrain.CLAIM_TOL",
        "an alias of `lion::STEP_TOL`: how close a surface laid during play must stand to the level's ground to claim that place — one step, not a second knob",
    ),
    ("config.DEFAULT_WINDOW", "already a launch knob (--window, the launch file)"),
    ("config.DEFAULT_ZOOM", "already a launch knob (--zoom, the launch file)"),
    ("config.DEFAULT_HUD_SCALE", "already a launch knob (the launch file)"),
    ("config.DEFAULT_TITLE_BEAT", "already a launch knob (the launch file)"),
    ("config.DEFAULT_ENDING_BEAT", "already a launch knob (the launch file)"),
    ("sound.MASTER", "already a launch knob (the launch file's audio)"),
    ("sound.MAX_VOICES", "already a launch knob (the launch file's audio)"),
    (
        "sound.STAGE_RATE",
        "the device rate of the tests' own sound desk: eight frames of its rows are one second of them, so a window asked in seconds lands on whole frames and the call law can be measured — a test rig, not a pace of a run",
    ),
    (
        "sound.STAGE_FRAMES",
        "how long a row of that same desk holds — four seconds of it, longer than the longest call window any shipped record asks (RAN.01's flock, 1.1375 s of its own blow), or a window could not be seen being cut: a test rig, not a length of the level's sound",
    ),
    ("tunables.GAME_FILE", "the properties file's path — an input root, not a magnitude"),
    ("tunables.LEVELS_FILE", "the per-level properties file's path — an input root, not a magnitude"),
    ("config.DEFAULT_SAVE", "the map's memory file's path — an output root, not a magnitude (`--save` is its knob)"),
    // Sentinels: values that mean "no value", never magnitudes.
    ("lion.NEVER", "the never-happened tick sentinel"),
    ("lion.NO_WALL", "the no-wall marker (f32::MAX)"),
    ("powerups.ARMOR_TOUCH", "the no-effect marker (u32::MAX-1)"),
    ("combat.OPEN", "the no-swing-pending constructor of FightState"),
    ("combat.BALLOON_MEET", "the balloon meet's one-swing id (u32::MAX) — an id, not a magnitude"),
    (
        "combat.THE_WHOLE_PICTURE",
        "a test's own ask (f32::MAX): the line the picture begins at, given to animals that are not a level's end guard — every view answers them, so the sentinel stands for the whole level and tunes nothing",
    ),
    // Tables, counts and record vocabulary: sizes and names, not
    // values a run would tune.
    ("lion.MAX_WATER_BOXES", "the water's box table size"),
    ("keymap.DEFAULT_BINDINGS", "the shipped key table"),
    ("keymap.PAD_BINDINGS", "the shipped gamepad table — verbs and parts, no magnitude"),
    ("lib.PAD_DEAD", "how far a stick is from its rest — the device's edge, not a pace of the run"),
    ("keymap.ALL_ACTIONS", "the whole-action list the key laws are checked against"),
    ("menu.BACK_W", "the island map's authored picture size — the record's own size, not a magnitude"),
    ("menu.BACK_H", "the island map's authored picture size — the record's own size, not a magnitude"),
    ("menu/entries.CORNERS", "the corners the map shows — a list of choices, not a magnitude"),
    ("menu/laws.FALLBACK_ARROW_SPOTS", "the places name labels fall back to when a chapter record is not"),
    ("menu/laws.FALLBACK_WORD_SPOTS", "the places corner words fall back to when their records are not"),
    ("menu/art.INVITATION", "the invitation word, exactly as the map writes it"),
    ("menu/art.MAX_CHAPTER_RECORDS", "the chapter-probe ceiling — a count of records, not a magnitude"),
    (
        "menu/art.PRESS_SHIFT",
        "a held arrow's press — a px move the engine authors; no colour of the record's is touched",
    ),
    ("menu/laws.OPTION_ITEMS", "the OPCJE screen's words — the switches the engine keeps, named"),
    ("menu/laws.OPTION_ON", "the on word, exactly as the sheet writes it"),
    ("menu/laws.OPTION_OFF", "the off word, exactly as the sheet writes it"),
    (
        "menu/laws.OPTION_ROWS",
        "the form's own label lines, measured from OPCJEBK.SEQ — and the fifth row, the engine's, in its bottom margin",
    ),
    ("menu/laws.OPTION_VALUE_X", "the middle of the form's value column, for a row no record spells"),
    (
        "menu/laws.OPTION_LABEL_EDGE",
        "the edge the form right-aligns its labels on — measured from OPCJEBK.SEQ, ink by ink",
    ),
    ("menu/art.AUTHORED_LABELS", "the one label the repository authors — a row, its word and file, not a magnitude"),
    ("menu/art.ENGINE_ROW", "which option row is the engine's own — an index, not a magnitude"),
    ("menu/laws.SCREEN_OK_ROW", "the screens' bottom word places — the form's own, measured from its record"),
    ("menu/laws.SCREEN_CANCEL_ROW", "the screens' bottom word places — the form's own, measured from its record"),
    ("menu/laws.SCREEN_OK", "the keeping word, exactly as the block spells it"),
    ("menu/laws.SCREEN_CANCEL", "the putting-back word, exactly as the block spells it"),
    ("menu/laws.OPTION_TRACKS", "the form's slider tracks, measured from OPCJEBK.SEQ"),
    ("menu/laws.OPTION_BAR_H", "the height of those bars — measured from OPCJEBK.SEQ, row by row"),
    ("menu/laws.SLIDER_STEPS", "the ladder a volume bar stands on — the engine's own: no record names one"),
    ("menu/art.AUTHORED_LABEL_ROOT", "the repository's own art root — the one label no record carries"),
    ("menu/laws.SCREEN_BUTTONS", "the two bottom words are rows of the screen's group"),
    ("menu/laws.CREDITS_LINES", "the credits' words — the facts the provenance names, not a magnitude"),
    ("menu/laws.CREDITS_ROWS", "the screens' row places — the engine's own layout on the plate"),
    ("menu/laws.CREDITS_CENTER_X", "the screens' row places — the engine's own layout on the plate"),
    ("menu/art.FONTS", "the map's letter sheet — the glyph grids themselves"),
    ("mechanics.FLOW_STATE", "the state name exactly as the level's records name it"),
    ("mechanics.HELD_STATE", "the state name exactly as the level's records name it"),
    ("mechanics.ROLL_STATE", "the state name exactly as the level's records name it"),
    ("mechanics.STAND_STATE", "the state name exactly as the level's records name it"),
    ("mechanics.STREAM_KIND", "the object kind exactly as the level's records name it"),
    ("mechanics.FLOW_KIND", "the object kind exactly as the level's records name it"),
    ("mechanics.SPLASH_KIND", "the object kind exactly as the level's records name it"),
    (
        "level_build.SOLID_VOLCANO_ELEMENTS",
        "the element words the level's own animation container names its eruption with — a name list read off `hd/ANIMACJE`, not a magnitude. Split by the element on 2026-12-07 (the user: geysers stand, colourful lava is flown through), which is a reading of the level's words, still not a magnitude",
    ),
    (
        "level_build.BURNING_VOLCANO_ELEMENTS",
        "the same name list, its lava half — a reading of the level's own element words, not a magnitude",
    ),
    (
        "level_build.SMOKE_ELEMENT",
        "the one word the level's own animation container names its gas with — the draw order asks it, and it is not a magnitude",
    ),
    ("inputs.WALK_R", "the input table's key encoding"),
    ("inputs.WALK_L", "the input table's key encoding"),
    ("inputs.HOLD_R", "the input table's key encoding"),
    ("inputs.HOLD_L", "the input table's key encoding"),
    ("inputs.NO_KEY", "the input table's key encoding"),
    ("levels.FILE", "the catalog's path — an input root, not a magnitude"),
    ("menu/records.SCREENS_BUNDLE", "the screens bundle's path — an input root, not a magnitude"),
    (
        "level_screens.DIGIT_STRIP",
        "the screens bundle's own name for its digit strip — a picture's name, not a magnitude; the continuation ask's number is drawn through it",
    ),
    ("menu/records.RAW_BOOT_FILMS", "the three raw fallback names — a name list, not a magnitude"),
    ("lib.PRY_PUSH_ROW", "the authored row index the prying push plays on"),
    ("films.BLOCKS_PER_SECOND", "the .IS film's wire rate — a format law"),
    ("harness.SCRIPT_SETTLE_TICKS", "the harness's own settling wait — a measurement, not a game value"),
    // Compile-time geometry: authored shapes measured off the art
    // and the records, not tunable without re-measuring the art
    // itself (the user's decision named this category).
    ("lion.BODY_HALF", "the lion's authored half-body — the collision box"),
    ("lion.BODY_TOP", "the lion's authored body height — the collision box"),
    ("mechanics.COLUMN_PATTERN_PX", "the flow strip's authored art repeat"),
    ("mechanics.STEPS", "the scroll window that keeps the chevrons inside one art repeat"),
    ("gadgets.LADDER", "ZARIA.01's authored ladder box"),
    ("gadgets.SEP_LADDER", "ZARIA.02's authored ladder box, stowed under the SEP's ledge"),
    ("gadgets.SEP_LADDER_DOWN", "that same ladder's authored box once its own rows have let it down"),
    ("gadgets.TERRACE_LADDER", "ZARIA.02's authored ladder box, stowed off the upper terrace"),
    (
        "gadgets.SNAKE_LADDER",
        "ZARIA.02's authored ladder box, hung off the ridge behind its second snake — over a fall, not over a platform",
    ),
    ("gadgets.ROPE", "ZARIA.01's authored rope box"),
    ("gadgets.PALMA_BOX", "ZARIA.01's authored palm box"),
    ("rope_art.INK", "the sheet's own ink cutoff — where a rope's picture stops being paper, read off the art"),
    (
        "rope_art.MIN_BEND",
        "the px a drawn row must hang below the rest pose to be a deflection at all — the art's line width, not a feel number",
    ),
    (
        "plant_art.INK",
        "the sheet's own ink cutoff — where a plant's picture stops being paper, read off the art; one cutoff with `rope_art.INK`",
    ),
    (
        "plant_art.SIMPLIFY_PX",
        "how far a drawn edge may move to become a polyline — a scale of the art's own step, kept under the engine's walking step",
    ),
    (
        "plant_art.MIN_SPAN",
        "the shortest drawn span that counts as a surface at all — a broken picture's stub, not a feel number",
    ),
    (
        "plant_art.MIN_BEND",
        "the px the throw's picture must move the resting surface to be a bend at all — above the sheet's own 1 px drawing noise; the real bends are 4-105 px",
    ),
    (
        "wall_art.INK",
        "the sheet's own ink cutoff — where a wall's picture stops being paper, read off the art; one cutoff with `rope_art.INK`, `plant_art.INK` and `layer_art.INK`",
    ),
    (
        "wall_art.EDGE_TOL",
        "the px a drawn side edge may move and stay the same face — the art's own jitter, measured 1-10 px row to row on ENA.03's coral where its fronds overlap the stem and 10-40 px where the silhouette narrows (2026-12-14); a face count, not a feel number",
    ),
    (
        "wall_art.MAX_SPAN",
        "the tallest run of rows one face may speak for — a body's own height (`lion::BODY_TOP`), so no face ever walls water a body of that size cannot meet; a face count, not a feel number",
    ),
    (
        "lion/fire.INK",
        "the sheet's own ink cutoff — where the lion's pose picture stops being paper, read off the art, and the point his bolt leaves from; one cutoff with `wall_art.INK`, `plant_art.INK`, `rope_art.INK` and `layer_art.INK`",
    ),
    (
        "layer_art.INK",
        "the layer's own ink cutoff — where its picture stops being sky, read off the art; one cutoff with `rope_art.INK` and `plant_art.INK`",
    ),
    (
        "layer_art.FLATTEN",
        "how far a layer's drawn top may move inside one wall — the art's own step, not a feel number; the wall is built from the lowest row of that band, so it never stands above the picture",
    ),
    (
        "layer_art.SEGMENT",
        "the widest span one wall may cover — a wall count, not a feel number; it keeps the per-tick question a few hundred faces instead of one per column",
    ),
    (
        "layer_art.INK",
        "the layer's own ink cutoff — where a backdrop's picture stops being sky, read off the art; one cutoff with `rope_art.INK` and `plant_art.INK`",
    ),
    (
        "layer_art.FLATTEN",
        "how far a layer's drawn top may move within one wall — the art's own step, kept well under the engine's walking step so a wall never leans more than the picture does",
    ),
    (
        "layer_art.SEGMENT",
        "the widest span one wall may cover — a wall count, not a feel number; it keeps the per-tick question a few hundred boxes instead of one per column",
    ),
    ("creatures.ATTACK_BOX", "the authored attack box"),
    (
        "creatures.UNPRICED_HAZARD_PRICE",
        "what a hazard the level placed costs him where its record writes no `damage=` — the owner's own number for it (30, the number ENA.03 authors for every hazard it put in the water, 2026-12-13), stated at the code as `from_placed` states the default life and answering every family the records leave unpriced — the `RBLOK` blocks it stands its passages with and the chain-hung `KOTWICA` anchors alike, one rule for every case that meets it (2026-12-13), and PAID at the level's scale through `Tunables::price_of`, so it is not a knob of this table; and never a `config/levels.ron` section, which may not reach what that level's own `manifest.ron` states (docs/gameplay-mechanics.md §Walls and SOLID)",
    ),
    (
        "creatures.GIVE_UP_SCHOOL_PRICE",
        "what ENA.03's clam school costs a touch — the owner's number over the record's: the thirteen `PERLOPL` write `damage=60`, and the level lays those bodies as a 13-rung ladder across its only opening (rungs 30 px apart, models 26×16, one way out and it is up), so the authored 60 spent a life in two touches and no line through the opening survived (measured at the shipped bundle 2026-12-14). Asked what the school should cost, the owner chose the lower price; the number was then measured, not named — at 10 the level's three long routes (its zigzag walls, its ride, its corridor) run out of energy mid-level and never reach their marks, because the level prices its own `RYBKA` and `RBLOK` fields at 30 each on top of the crossing, and at 5 every accepted route walks its line and pays 30. Stated at the family like `UNPRICED_HAZARD_PRICE` and paid at the level's scale through `Tunables::price_of`, so it is not a knob of this table and never a `config/levels.ron` section, which may not reach what that level's own `manifest.ron` states (creatures::is_a_giving_up_school)",
    ),
    (
        "creatures.EAGLE_CORNER_INSET",
        "how far inside the picture the orzel's pass opens: the corner of the screen the player watches, a bound on being SEEN, not a pace",
    ),
    (
        "creatures.EAGLE_SWOOP_SLOPE",
        "the orzel's own sheets draw its `A_ATAK` down a 45° diagonal (`gptak_ra_orzel1` frames 4…9) — the shape the art says, not a feel number",
    ),
    (
        "creatures.EAGLE_LEVEL_AT",
        "the crossing where the orzel's pass levels off — the strike point its own art draws, sub-body tolerance",
    ),
    ("creatures.LION_MID", "the lion's authored mid-body for a bite line"),
    ("thrown.THROW_HAND", "the authored hand offset a throw starts from"),
    (
        "thrown.THROW_ID_BASE",
        "a counting base, not a feel number: it keeps a throw's gesture id off the lion's swing ids",
    ),
    ("present.DEFLATION_STREAK_FRAME", "the authored deflation row's streak frame"),
    ("present.SCREEN_W", "the authored belt screen's width"),
    ("present.SCREEN_H", "the authored belt screen's height"),
    ("present.BELT_BOTTOM_ROW", "the authored belt's bottom row, read from the twelve belts' placements"),
    ("powerups.ARMOR_BEND_PX", "the belt art's authored bend"),
    ("powerups.ARMOR_BAND_PX", "the belt art's authored band"),
    ("view.VIEW_ASPECT_W", "the picture's authored 16:9 shape — the picture law"),
    ("view.VIEW_ASPECT_H", "the picture's authored 16:9 shape — the picture law"),
    ("view.VIEW_REF_W", "the picture's reference width — the picture law"),
    ("view.VIEW_REF_H", "the picture's reference height — the picture law"),
    // Test scaffolding: fixtures of a pin, never the game's values.
    ("DT", "a test's fixed physics step"),
    ("CLIMB_PACE", "a test's fixed climb pace"),
    ("FRAME", "a test's fixed authored frame pair"),
    ("ZOOM", "a test's fixed zoom"),
    ("STRIP_HEIGHT", "a test's measured strip height"),
    ("REPEAT_PX", "a test's measured art repeat"),
];

/// The shipped files' in-repo defaults — an in-repo root for a new
/// input kind, the way `data/`, `data/original/` and
/// `assets_cooked/` have one (and read by the same working-directory
/// law the catalog's carries, `docs/roadmap/v0.2.md`).
pub const GAME_FILE: &str = "config/game.ron";
pub const LEVELS_FILE: &str = "config/levels.ron";

/// The one door every layer walks: a name the table does not carry,
/// or a value of the kind the name does not take, is an error out
/// loud — refused, never guessed past.
///
/// One match by choice: splitting a table this size into functions hides the
/// shape the `--tune` flag and both properties files see, and every name the
/// TABLE carries has an arm in both this function and the dump path below —
/// which panics on a name its arms do not carry, so a new property cannot be
/// added to one and missed in the other.
#[allow(clippy::too_many_lines)]
pub(crate) fn apply(props: &mut Tunables, name: &str, value: PropValue) -> Result<(), String> {
    let kind = TABLE
        .iter()
        .find(|(property, _)| *property == name)
        .map(|(_, kind)| *kind)
        .ok_or_else(|| format!("unknown property '{name}' — the table names it differently or not at all"))?;
    match (kind, name) {
        ('f', "air_accel") => props.air_accel = value.as_f32(),
        ('f', "air_intent") => props.air_intent = value.as_f32(),
        ('f', "animal_call_gap_rand_seconds") => props.animal_call_gap_rand_seconds = value.as_f32(),
        ('f', "animal_call_gap_seconds") => props.animal_call_gap_seconds = value.as_f32(),
        ('f', "animal_call_voices") => props.animal_call_voices = value.as_f32(),
        ('f', "apex_hang") => props.apex_hang = value.as_f32(),
        ('f', "apex_threshold") => props.apex_threshold = value.as_f32(),
        ('f', "attack_cooldown") => props.attack_cooldown = value.as_f32(),
        ('f', "balloon_energy") => props.balloon_energy = value.as_f32(),
        ('f', "damage_price_scale") => props.damage_price_scale = value.as_f32(),
        ('f', "boss_arena_px") => props.boss_arena_px = value.as_f32(),
        ('f', "boss_stop_px") => props.boss_stop_px = value.as_f32(),
        ('f', "boss_flight_lift_px") => props.boss_flight_lift_px = value.as_f32(),
        ('f', "ride_ground_reach_px") => props.ride_ground_reach_px = value.as_f32(),
        ('f', "ride_forward_boost_px") => props.ride_forward_boost_px = value.as_f32(),
        ('f', "ride_vertical_boost_px") => props.ride_vertical_boost_px = value.as_f32(),
        ('f', "swim_speed") => props.swim_speed = value.as_f32(),
        ('f', "swim_accel") => props.swim_accel = value.as_f32(),
        ('f', "swim_drag") => props.swim_drag = value.as_f32(),
        ('f', "mount_ride_speed") => props.mount_ride_speed = value.as_f32(),
        ('f', "harpoon_speed") => props.harpoon_speed = value.as_f32(),
        ('f', "harpoon_guard_seconds") => props.harpoon_guard_seconds = value.as_f32(),
        ('f', "boss_bomb_seconds") => props.boss_bomb_seconds = value.as_f32(),
        ('f', "boss_fight_seconds") => props.boss_fight_seconds = value.as_f32(),
        ('f', "ride_carry_view") => props.ride_carry_view = value.as_f32(),
        ('f', "ride_back_edge_view") => props.ride_back_edge_view = value.as_f32(),
        ('i', "branch_hold_ticks") => props.branch_hold_ticks = value.as_i64()?,
        ('i', "box_effects_are_visible") => props.box_effects_are_visible = value.as_i64()?,
        ('i', "buffer_ticks") => props.buffer_ticks = value.as_i64()?,
        ('f', "climb_mount_clear") => props.climb_mount_clear = value.as_f32(),
        ('f', "climb_mount_reach") => props.climb_mount_reach = value.as_f32(),
        ('f', "climb_pace_fallback_px_per_s") => props.climb_pace_fallback_px_per_s = value.as_f32(),
        ('i', "coyote_ticks") => props.coyote_ticks = value.as_i64()?,
        ('f', "dead_zone_view") => props.dead_zone_view = value.as_f32(),
        ('f', "deflation_carry_view") => props.deflation_carry_view = value.as_f32(),
        ('f', "deflation_carry_view_per_s") => props.deflation_carry_view_per_s = value.as_f32(),
        ('f', "effect_seconds") => props.effect_seconds = value.as_f32(),
        ('f', "energy_at_start") => props.energy_at_start = value.as_f32(),
        ('f', "exit_ground_reach") => props.exit_ground_reach = value.as_f32(),
        ('f', "fallback_state_seconds") => props.fallback_state_seconds = value.as_f32(),
        ('i', "fight_buffer_ticks") => props.fight_buffer_ticks = value.as_i64()?,
        ('f', "flock_bird_speed") => props.flock_bird_speed = value.as_f32(),
        ('f', "flock_line_spread") => props.flock_line_spread = value.as_f32(),
        ('f', "flock_notice_px") => props.flock_notice_px = value.as_f32(),
        ('f', "flock_return_rand_seconds") => props.flock_return_rand_seconds = value.as_f32(),
        ('f', "flock_edge_buffer_px") => props.flock_edge_buffer_px = value.as_f32(),
        ('f', "flock_return_seconds") => props.flock_return_seconds = value.as_f32(),
        ('f', "flock_stream_size") => props.flock_stream_size = value.as_f32(),
        ('f', "storm_gap_seconds") => props.storm_gap_seconds = value.as_f32(),
        ('f', "storm_gap_rand_seconds") => props.storm_gap_rand_seconds = value.as_f32(),
        ('f', "fling_drift_across") => props.fling_drift_across = value.as_f32(),
        ('f', "fling_moment") => props.fling_moment = value.as_f32(),
        ('f', "fling_velocity") => props.fling_velocity = value.as_f32(),
        ('f', "flight_guard") => props.flight_guard = value.as_f32(),
        ('f', "follow") => props.follow = value.as_f32(),
        ('f', "ground_accel") => props.ground_accel = value.as_f32(),
        ('f', "gravity_fall") => props.gravity_fall = value.as_f32(),
        ('f', "gravity_rise") => props.gravity_rise = value.as_f32(),
        ('f', "heard_at") => props.heard_at = value.as_f32(),
        ('f', "heard_past") => props.heard_past = value.as_f32(),
        ('i', "hit_grace_ticks") => props.hit_grace_ticks = value.as_i64()?,
        ('f', "hit_impulse_up") => props.hit_impulse_up = value.as_f32(),
        ('f', "hit_impulse_across") => props.hit_impulse_across = value.as_f32(),
        ('f', "jump_cut") => props.jump_cut = value.as_f32(),
        ('f', "jump_velocity") => props.jump_velocity = value.as_f32(),
        ('f', "kilof_row_ms_scale") => props.kilof_row_ms_scale = value.as_f32(),
        ('f', "lead_follow_rate") => props.lead_follow_rate = value.as_f32(),
        ('f', "lead_full_v") => props.lead_full_v = value.as_f32(),
        ('f', "lead_view") => props.lead_view = value.as_f32(),
        ('f', "letdown_speedup") => props.letdown_speedup = value.as_f32(),
        ('f', "lion_contact_damage") => props.lion_contact_damage = value.as_f32(),
        ('f', "look_view") => props.look_view = value.as_f32(),
        ('f', "max_fall") => props.max_fall = value.as_f32(),
        ('i', "max_lives") => props.max_lives = whole("the life ceiling", value.as_i64()?)?,
        ('f', "melee_reach") => props.melee_reach = value.as_f32(),
        ('f', "offered_climb_floor_px_per_s") => props.offered_climb_floor_px_per_s = value.as_f32(),
        ('f', "pit_respawn_margin") => props.pit_respawn_margin = value.as_f32(),
        ('f', "plant_spring") => props.plant_spring = value.as_f32(),
        ('f', "pour_reach") => props.pour_reach = value.as_f32(),
        ('f', "pour_up") => props.pour_up = value.as_f32(),
        ('f', "reach") => props.reach = value.as_f32(),
        ('f', "rest_tol") => props.rest_tol = value.as_f32(),
        ('f', "rhino_notice_px") => props.rhino_notice_px = value.as_f32(),
        ('f', "roll_speed") => props.roll_speed = value.as_f32(),
        ('f', "rope_bounce") => props.rope_bounce = value.as_f32(),
        ('f', "run_speed") => props.run_speed = value.as_f32(),
        ('f', "side") => props.side = value.as_f32(),
        ('f', "smooth_rate") => props.smooth_rate = value.as_f32(),
        ('f', "spring_start") => props.spring_start = value.as_f32(),
        ('f', "spring_stop") => props.spring_stop = value.as_f32(),
        ('i', "start_lives") => props.start_lives = whole("the starting life count", value.as_i64()?)?,
        ('f', "step_tol") => props.step_tol = value.as_f32(),
        ('f', "strike_end") => props.strike_end = value.as_f32(),
        ('f', "strike_start") => props.strike_start = value.as_f32(),
        ('f', "swimmer_leap_stretch") => props.swimmer_leap_stretch = value.as_f32(),
        ('f', "throw_arm") => props.throw_arm = value.as_f32(),
        ('f', "throw_range") => props.throw_range = value.as_f32(),
        ('f', "throw_seconds") => props.throw_seconds = value.as_f32(),
        ('f', "walk_cycle_seconds") => props.walk_cycle_seconds = value.as_f32(),
        ('f', "walk_eps") => props.walk_eps = value.as_f32(),
        ('f', "water_dive_damage") => props.water_dive_damage = value.as_f32(),
        _ => return Err(format!("the table and this match disagree about '{name}' — a defect in this file")),
    }
    Ok(())
}

/// Counts a run counts from (lives) are whole and not negative.
fn whole(what: &str, value: i64) -> Result<u32, String> {
    i32::try_from(value).map(|_| value as u32).map_err(|_| format!("{what} is a small whole number, not {value}"))
}

/// Apply a whole layer, in name order, refusing the whole layer if
/// any name in it is refused — the honoured-whole-or-refused-whole
/// law the launch file already holds.
pub(crate) fn apply_layer(props: &mut Tunables, layer: &BTreeMap<String, PropValue>) -> Result<(), String> {
    for (name, value) in layer {
        apply(props, name, *value)?;
    }
    Ok(())
}

/// Read the global properties file if one is there. An absent file
/// is the ordinary case, not an error: a run with no file runs the
/// code's defaults.
pub(crate) fn read_global_file() -> Result<BTreeMap<String, PropValue>, String> {
    match std::fs::read_to_string(GAME_FILE) {
        Ok(text) => parse_properties(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(format!("{GAME_FILE}: {error}")),
    }
}

/// Read the per-level file and answer the section for one slug. A
/// level with no section gets an empty layer — it runs as it does
/// today, and a section named for another slug can never reach it.
pub(crate) fn read_level_file(slug: &str) -> Result<BTreeMap<String, PropValue>, String> {
    match std::fs::read_to_string(LEVELS_FILE) {
        Ok(text) => {
            let all = parse_layers(&text)?;
            Ok(all.get(slug).cloned().unwrap_or_default())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(format!("{LEVELS_FILE}: {error}")),
    }
}

/// The global file's shape: a RON map of property names to numbers
/// (RON like every readable data file here; the table IS the field
/// list, and a name outside it is refused).
fn parse_properties(text: &str) -> Result<BTreeMap<String, PropValue>, String> {
    let raw: BTreeMap<String, PropValue> = ron::from_str(text).map_err(|cause| format!("properties: {cause}"))?;
    for name in raw.keys() {
        if !TABLE.iter().any(|(property, _)| property == name) {
            return Err(format!(
                "properties: unknown property '{name}' — the table names it differently or not at all"
            ));
        }
    }
    Ok(raw)
}

/// The per-level file's shape: a map of level slugs to property
/// maps, keyed by the slug and never by a path or a display name.
fn parse_layers(text: &str) -> Result<BTreeMap<String, BTreeMap<String, PropValue>>, String> {
    let raw: BTreeMap<String, BTreeMap<String, PropValue>> =
        ron::from_str(text).map_err(|cause| format!("levels: {cause}"))?;
    for layer in raw.values() {
        for name in layer.keys() {
            if !TABLE.iter().any(|(property, _)| property == name) {
                return Err(format!(
                    "levels: unknown property '{name}' — the table names it differently or not at all"
                ));
            }
        }
    }
    Ok(raw)
}

/// Parse one `--tune name=value` into a validated entry: the name
/// and the kind are checked against the table now, so a bad flag
/// stops the launch with its own words rather than the load's.
pub(crate) fn parse_flag(arg: &str) -> Result<(String, PropValue), String> {
    let (name, text) = arg.split_once('=').ok_or_else(|| format!("--tune wants name=value, got '{arg}'"))?;
    let value = if let Ok(ticks) = text.parse::<i64>() {
        PropValue::I(ticks)
    } else if let Ok(decimal) = text.parse::<f64>() {
        PropValue::F(decimal)
    } else {
        return Err(format!("--tune {name}: '{text}' is not a number"));
    };
    apply(&mut Tunables::default(), name, value)?;
    Ok((name.to_owned(), value))
}

/// Resolve one level's properties for a run: the launch's base
/// (code < global file), then this level's section, then the
/// command line — the flags sit above the per-level layer and are
/// replayed last. Called at the level's load, because the level is
/// what picks the section.
pub(crate) fn resolve_for(launch: &Launch, slug: &str) -> Result<Tunables, String> {
    let mut props = launch.tunables;
    apply_layer(&mut props, &read_level_file(slug)?)?;
    for (name, value) in &launch.tune_flags {
        apply(&mut props, name, *value)?;
    }
    Ok(props)
}

/// The slug a bundle runs as: the catalog's key — `--level`'s word,
/// and the bundle directory's own name by the path convention
/// `the_shipped_catalog_names_what_exists` pins.
pub(crate) fn slug_of(bundle: &std::path::Path) -> String {
    bundle.file_name().map(|file_name| file_name.to_string_lossy().into_owned()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A named override lands on the table, and a tick-counted name
    /// refuses a float of seconds.
    #[test]
    fn a_named_override_lands_on_the_table() {
        let mut props = Tunables::default();
        let layer = parse_properties(r#"{ "jump_velocity": 600.0, "coyote_ticks": 6 }"#).expect("named and honoured");
        apply_layer(&mut props, &layer).expect("named and honoured");
        assert_eq!(props.jump_velocity, 600.0);
        assert_eq!(props.coyote_ticks, 6);
        assert!(apply(&mut props, "coyote_ticks", PropValue::F(6.5)).is_err());
    }

    /// An unknown name is refused out loud, from either door.
    #[test]
    fn an_unknown_property_is_refused() {
        let mut props = Tunables::default();
        assert!(apply(&mut props, "jump_velocty", PropValue::F(1.0)).is_err());
        assert!(parse_properties(r#"{ "jumping_velocity": 600.0 }"#).is_err());
        assert!(parse_layers(r#"{ "zaria-01": { "gravity_rises": 900.0 } }"#).is_err());
    }

    /// The defaults are the engine's own constants — the table
    /// resolves to the numbers the game has always run by, exactly
    /// as `config`'s launch defaults are the shipped numbers.
    #[test]
    fn the_defaults_are_the_engines_own_constants() {
        let props = Tunables::default();
        assert_eq!(props.jump_velocity, lion::JUMP_VELOCITY);
        assert_eq!(props.coyote_ticks, lion::COYOTE_TICKS);
        assert_eq!(props.lead_view, follow::LEAD_VIEW);
        assert_eq!(props.walk_cycle_seconds, playback::Animator::WALK_CYCLE_SECONDS);
    }

    /// The shipped files are the code's own numbers — all of them and
    /// nothing else: `config/game.ron` names every property at its
    /// default, so the file is a complete starting point and any move
    /// in it is a decision someone can read; `config/levels.ron`
    /// carries no section until one is authored.
    #[test]
    fn the_shipped_files_are_the_codes_own_numbers() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = std::fs::read_to_string(root.join(GAME_FILE)).expect("the repo carries config/game.ron");
        let file = parse_properties(&text).expect("the shipped file reads");
        for (name, _) in TABLE {
            assert!(file.contains_key(*name), "config/game.ron must name {name} — it is the complete starting point");
        }
        let defaults = Tunables::default();
        let mut props = defaults;
        apply_layer(&mut props, &file).expect("the shipped file is all named kinds");
        assert_eq!(props, defaults, "the shipped file equals the code's constants");
        let text = std::fs::read_to_string(root.join(LEVELS_FILE)).expect("the repo carries config/levels.ron");
        let layers = parse_layers(&text).expect("the shipped level file reads");
        // Exactly the sections this repository has decided on, no more. One
        // exists, at three properties: RAN.01's boxes, which the player
        // asked to see working (the paragraph on that property below), and
        // the two the word of 2026-12-11 wrote — what its
        // bodies cost and what its balloons fill. A new section is a
        // decision, and this pin is where it has to be made.
        let sections: Vec<&str> = layers.keys().map(String::as_str).collect();
        assert_eq!(sections, ["ran-01"], "the shipped level file's sections are decisions, not drift");
        let sky = &layers["ran-01"];
        let names: Vec<&str> = sky.keys().map(String::as_str).collect();
        assert_eq!(
            names,
            ["balloon_energy", "box_effects_are_visible", "damage_price_scale"],
            "the `{}` section reaches three properties",
            "ran-01"
        );
        // WHAT THIS PIN USED TO HOLD, CITED AND NOT KEPT (2026-12-11). The
        // section carried a second property, `ride_shell_energy`, and it
        // moved three times while this engine kept a separate balloon's
        // health: 1 000 for the measured flight to the first crown, then
        // 2 400, then 1 357 — the accepted flight's measured price (42 blows
        // of the flock at the members' authored 20 = 840, then five burns of
        // the volcano's authored 33 = 165, `ran-01-sky --seed 0` with its
        // keys run out, the counting the eighteenth word made honest) plus
        // exactly what the level's own 11 `BAL` placements can hand back at
        // the pickup path's one amount (352). The word that ended it was
        // about the HUD ("on hud i dont see any demage when birds hit baloon
        // with lion"), and the measurement behind it is arithmetic on those
        // same numbers: a bird cost 1.47% of a full of 1 357, and the belt's
        // head is a ten-frame sheet, nine steps of 11.1%, so the first
        // notches came at blows 4, 12, 19, 27, 34 and 42 and no single hit
        // could be seen. Asked what the sky should cost against one pool of
        // 100, the first answer was the record's own prices ("Keep the
        // record's prices") — the flock's 20 and 15, the volcano's 33,
        // unchanged — and the second pool went: `Lion::hit_in_the_air` pays
        // the same energy `hit_from` does. Nothing there stands between the
        // player and the game now: 100 is the reference build's own
        // level-start number (`lion::ENERGY_AT_START`, PR-536/PR-550) and
        // the only health in the game. THEN THAT WORD WAS MEASURED, AND IT
        // IS WHY THIS SECTION NOW HOLDS TWO MORE NAMES: at the record's
        // prices the accepted flight pays 1 005, one run of 100 plus the six
        // balloons this level hangs west of its own arena at the reference
        // build's +32 is 292, and a lost life re-opens the ride at the spot
        // he marked — so `--tune ride_shell_energy=100` over that route
        // spent all five lives at x≈1 744, inside the first flock, and the
        // arena, the volcano band and the whole east half of the level were
        // out of reach. Playability outranks the literal reading (AGENTS.md
        // invariants), and the same word's other half — "demage should be
        // adjusted to it" — says what to do instead. The two names below
        // are that: what this level's bodies cost
        // (`combat::DAMAGE_PRICE_SCALE`, `Tunables::price_of`) and what its
        // balloons fill. Both are this level's own; no other level's number
        // moves.
        // THE SKY ASKS ITS BOXES FOR WHAT THE PLAYER CAN SEE (the user,
        // 2026-12-10: "in suprise question mark boxes shouldnt be
        // invisibility and reverse key direction in that level"). Asked
        // and answered at this level only: every other level holds the
        // code's own 0 and the book's whole list. The law, what the
        // level's own boxes wrote (`effects=ACC`, `CEF`, `AAC`, `ACFG`,
        // `CGG`) and why the letters are still not what answers this are
        // stated in the file itself, in `powerups::BOX_EFFECTS_ARE_VISIBLE`
        // and docs/gameplay-mechanics.md §Boxes and powers.
        assert_eq!(
            sky.get("box_effects_are_visible"),
            Some(&PropValue::F(1.0)),
            "and its boxes hand over no effect the player cannot see working"
        );
        // WHAT ITS BODIES COST AND WHAT ITS BALLOONS FILL — the two names
        // the word of 2026-12-11 wrote, stated here so the shipped file is
        // the readable decision and the behaviour pins below ask THESE
        // numbers, not hand-typed ones.
        assert_eq!(
            sky.get("damage_price_scale"),
            Some(&PropValue::F(0.5)),
            "half of what this level's records priced its bodies at"
        );
        assert_eq!(
            sky.get("balloon_energy"),
            Some(&PropValue::F(100.0)),
            "and one full run from one of the balloons it hung along its sky line"
        );
    }

    /// Re-baseline utility: prints the shipped `config/game.ron` body from the
    /// code's own defaults (shortest round-trip literals), run once
    /// with `--nocapture` when the file is re-baselined.
    // One arm per property name, because the file is one line per property
    // name: this function's length IS the table's, and shortening it would
    // mean the dump no longer covers every name.
    #[allow(clippy::too_many_lines)]
    #[test]
    fn dump_game_file() {
        let props = Tunables::default();
        // Name-sorted, the order the file states. The table itself is
        // grouped by owner module, so the round-trip sorts.
        let mut rows = TABLE.to_vec();
        rows.sort_by_key(|(name, _)| *name);
        for (name, kind) in rows {
            let current = match kind {
                'i' => match name {
                    "hit_grace_ticks" => props.hit_grace_ticks.to_string(),
                    "coyote_ticks" => props.coyote_ticks.to_string(),
                    "buffer_ticks" => props.buffer_ticks.to_string(),
                    "branch_hold_ticks" => props.branch_hold_ticks.to_string(),
                    "fight_buffer_ticks" => props.fight_buffer_ticks.to_string(),
                    "start_lives" => props.start_lives.to_string(),
                    "max_lives" => props.max_lives.to_string(),
                    "box_effects_are_visible" => props.box_effects_are_visible.to_string(),
                    _ => panic!("unhandled int {name}"),
                },
                _ => {
                    let current_value = match name {
                        "air_accel" => props.air_accel,
                        "air_intent" => props.air_intent,
                        "animal_call_gap_rand_seconds" => props.animal_call_gap_rand_seconds,
                        "animal_call_gap_seconds" => props.animal_call_gap_seconds,
                        "animal_call_voices" => props.animal_call_voices,
                        "apex_hang" => props.apex_hang,
                        "apex_threshold" => props.apex_threshold,
                        "attack_cooldown" => props.attack_cooldown,
                        "balloon_energy" => props.balloon_energy,
                        "boss_arena_px" => props.boss_arena_px,
                        "boss_stop_px" => props.boss_stop_px,
                        "boss_flight_lift_px" => props.boss_flight_lift_px,
                        "ride_ground_reach_px" => props.ride_ground_reach_px,
                        "ride_forward_boost_px" => props.ride_forward_boost_px,
                        "ride_vertical_boost_px" => props.ride_vertical_boost_px,
                        "swim_speed" => props.swim_speed,
                        "swim_accel" => props.swim_accel,
                        "swim_drag" => props.swim_drag,
                        "mount_ride_speed" => props.mount_ride_speed,
                        "harpoon_speed" => props.harpoon_speed,
                        "harpoon_guard_seconds" => props.harpoon_guard_seconds,
                        "boss_bomb_seconds" => props.boss_bomb_seconds,
                        "boss_fight_seconds" => props.boss_fight_seconds,
                        "ride_carry_view" => props.ride_carry_view,
                        "ride_back_edge_view" => props.ride_back_edge_view,
                        "climb_mount_clear" => props.climb_mount_clear,
                        "climb_mount_reach" => props.climb_mount_reach,
                        "climb_pace_fallback_px_per_s" => props.climb_pace_fallback_px_per_s,
                        "damage_price_scale" => props.damage_price_scale,
                        "dead_zone_view" => props.dead_zone_view,
                        "deflation_carry_view" => props.deflation_carry_view,
                        "deflation_carry_view_per_s" => props.deflation_carry_view_per_s,
                        "effect_seconds" => props.effect_seconds,
                        "energy_at_start" => props.energy_at_start,
                        "exit_ground_reach" => props.exit_ground_reach,
                        "fallback_state_seconds" => props.fallback_state_seconds,
                        "flock_bird_speed" => props.flock_bird_speed,
                        "flock_line_spread" => props.flock_line_spread,
                        "flock_notice_px" => props.flock_notice_px,
                        "flock_return_rand_seconds" => props.flock_return_rand_seconds,
                        "flock_edge_buffer_px" => props.flock_edge_buffer_px,
                        "flock_return_seconds" => props.flock_return_seconds,
                        "flock_stream_size" => props.flock_stream_size,
                        "storm_gap_seconds" => props.storm_gap_seconds,
                        "storm_gap_rand_seconds" => props.storm_gap_rand_seconds,
                        "fling_drift_across" => props.fling_drift_across,
                        "fling_moment" => props.fling_moment,
                        "fling_velocity" => props.fling_velocity,
                        "flight_guard" => props.flight_guard,
                        "follow" => props.follow,
                        "ground_accel" => props.ground_accel,
                        "gravity_fall" => props.gravity_fall,
                        "gravity_rise" => props.gravity_rise,
                        "heard_at" => props.heard_at,
                        "heard_past" => props.heard_past,
                        "hit_impulse_up" => props.hit_impulse_up,
                        "hit_impulse_across" => props.hit_impulse_across,
                        "jump_cut" => props.jump_cut,
                        "jump_velocity" => props.jump_velocity,
                        "kilof_row_ms_scale" => props.kilof_row_ms_scale,
                        "lead_follow_rate" => props.lead_follow_rate,
                        "lead_full_v" => props.lead_full_v,
                        "lead_view" => props.lead_view,
                        "letdown_speedup" => props.letdown_speedup,
                        "lion_contact_damage" => props.lion_contact_damage,
                        "look_view" => props.look_view,
                        "max_fall" => props.max_fall,
                        "melee_reach" => props.melee_reach,
                        "offered_climb_floor_px_per_s" => props.offered_climb_floor_px_per_s,
                        "pit_respawn_margin" => props.pit_respawn_margin,
                        "plant_spring" => props.plant_spring,
                        "pour_reach" => props.pour_reach,
                        "pour_up" => props.pour_up,
                        "reach" => props.reach,
                        "rest_tol" => props.rest_tol,
                        "rhino_notice_px" => props.rhino_notice_px,
                        "roll_speed" => props.roll_speed,
                        "rope_bounce" => props.rope_bounce,
                        "run_speed" => props.run_speed,
                        "side" => props.side,
                        "smooth_rate" => props.smooth_rate,
                        "spring_start" => props.spring_start,
                        "spring_stop" => props.spring_stop,
                        "step_tol" => props.step_tol,
                        "strike_end" => props.strike_end,
                        "strike_start" => props.strike_start,
                        "swimmer_leap_stretch" => props.swimmer_leap_stretch,
                        "throw_arm" => props.throw_arm,
                        "throw_range" => props.throw_range,
                        "throw_seconds" => props.throw_seconds,
                        "walk_cycle_seconds" => props.walk_cycle_seconds,
                        "walk_eps" => props.walk_eps,
                        "water_dive_damage" => props.water_dive_damage,
                        _ => panic!("unhandled float {name}"),
                    };
                    format!("{current_value}")
                }
            };
            println!("    \"{name}\": {current},");
        }
    }

    /// The layers order the way the law says, and a section cannot
    /// leak: a level whose slug the file does not name gets an empty
    /// layer and runs the code's numbers, and a flag still sits above
    /// whatever the named section says.
    #[test]
    fn a_section_reaches_only_the_level_it_names() {
        let layers =
            parse_layers(r#"{ "zaria-01": { "jump_velocity": 640.0 }, "other-01": { "gravity_rise": 100.0 } }"#)
                .expect("named and honoured");
        // The slug that is not there resolves to nothing it does not own.
        let mut untouched = Tunables::default();
        apply_layer(&mut untouched, &layers.get("kadar-02").cloned().unwrap_or_default()).expect("empty layer");
        assert_eq!(untouched, Tunables::default(), "a level with no section runs as it does today");
        // The slug that IS there gets exactly its own section.
        let mut zaria = Tunables::default();
        apply_layer(&mut zaria, &layers.get("zaria-01").cloned().unwrap_or_default()).expect("its own section");
        assert_eq!(zaria.jump_velocity, 640.0);
        assert_eq!(zaria.gravity_rise, lion::GRAVITY_RISE, "the OTHER level's section never reaches this one");
        // And the flag lands above the section, never below it.
        apply(&mut zaria, "jump_velocity", PropValue::F(700.0)).expect("a flag is the last word");
        assert_eq!(zaria.jump_velocity, 700.0);
    }

    /// Every `const` in this crate's `src/` carries a property name
    /// or an exception, and every exception names a constant still
    /// there — the register cannot rot in either direction.
    #[test]
    fn table_covers_every_engine_constant() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut decls: Vec<(String, String)> = Vec::new(); // (module, NAME)
        let mut stack = vec![src.clone()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("the crate's own src/ is readable") {
                let path = entry.expect("a directory entry").path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().is_none_or(|extension| extension != "rs") {
                    continue;
                }
                let rel = path.strip_prefix(&src).expect("a path under src/").to_string_lossy().replace('\\', "/");
                let module = rel.trim_end_matches(".rs").trim_end_matches("/mod").to_owned();
                for line in std::fs::read_to_string(&path).expect("readable").lines() {
                    let trimmed = line.trim_start();
                    let Some(rest) = trimmed
                        .strip_prefix("pub(crate) const ")
                        .or_else(|| trimmed.strip_prefix("pub const "))
                        .or_else(|| trimmed.strip_prefix("const "))
                    else {
                        continue;
                    };
                    let name: String =
                        rest.chars().take_while(|letter| letter.is_alphanumeric() || *letter == '_').collect();
                    if !name.is_empty() && rest[name.len()..].starts_with(':') {
                        decls.push((module.clone(), name));
                    }
                }
            }
        }
        let table: std::collections::HashSet<&str> = TABLE.iter().map(|(property, _)| *property).collect();
        let excepted: Vec<&str> = EXCEPTIONS.iter().map(|(property, _)| *property).collect();
        let mut named = 0;
        let mut matched = 0;
        for (module, name) in &decls {
            if table.contains(name.to_lowercase().as_str()) {
                named += 1;
                continue;
            }
            let home = module.trim_end_matches("/tests");
            if excepted.iter().any(|listed| {
                *listed == name.as_str() || *listed == format!("{module}.{name}") || *listed == format!("{home}.{name}")
            }) {
                matched += 1;
                continue;
            }
            panic!("engine constant {module}.{name} carries neither a property name nor an exception");
        }
        // And no exception outlives its constant.
        for entry in &excepted {
            let hit = decls.iter().any(|(module, name)| {
                let home = module.trim_end_matches("/tests");
                *entry == name.as_str() || *entry == format!("{module}.{name}") || *entry == format!("{home}.{name}")
            });
            assert!(hit, "the register names '{entry}', which is no longer a constant");
        }
        assert_eq!(named + matched, decls.len());
    }
}
