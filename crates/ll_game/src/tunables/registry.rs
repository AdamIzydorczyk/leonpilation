//! THE TABLE ITSELF: one row per named property, in this file and
//! nowhere else (docs/engine-conventions.md §the game's properties).
//! It sits beside its owner in a named part, the same convention as
//! `lion/ride.rs` and `world/level_records.rs`: the row IS a
//! declaration, so it is kept whole in one file — the spec type, the
//! row macro, the rows and the one lookup that reads them. Everything
//! that walks the table (`apply`, `--list-tunables`, `parse_properties`
//! and the `dump_game_file` re-baseline) stays in `tunables.rs`, where
//! the resolution order lives, and reaches it through this module, so
//! the four can never drift apart. `table_covers_every_engine_constant`
//! in `tunables`'s own tests reconciles these rows against every
//! engine constant in `src/`; the register of constants that are NOT
//! properties stands beside that test, not here.

use super::Tunables;

/// One registered tunable property: its RON/`--tune` name, kind (`'f'` float
/// or `'i'` whole number), setter, and default formatter. Generated from a
/// single declarative table so `apply`, `--list-tunables`, `parse_properties`,
/// and `dump_game_file` can never drift apart.
pub(crate) struct TunableSpec {
    pub(crate) name: &'static str,
    pub(crate) kind: char,
    pub(crate) apply: fn(&mut Tunables, super::PropValue) -> Result<(), String>,
    #[cfg(test)]
    pub(crate) format: fn(&Tunables) -> String,
}

macro_rules! tunable_entry {
    // THE KIND IS SPELLED IN FULL WORDS. The one-letter spellings below
    // are the table's standing rows — recorded debt under the wording
    // law (AGENTS.md, 2026-12-15), lowered one row at a time as a row
    // is rewritten — and they answer to this arm, so the row body is
    // written once.
    (float $field:ident) => {
        TunableSpec {
            name: stringify!($field),
            kind: 'f',
            apply: |props, value| {
                props.$field = value.as_f32();
                Ok(())
            },
            #[cfg(test)]
            format: |props| format!("{}", props.$field),
        }
    };
    (f $field:ident) => {
        tunable_entry!(float $field)
    };
    (i $field:ident) => {
        TunableSpec {
            name: stringify!($field),
            kind: 'i',
            apply: |props, value| {
                props.$field = value.as_i64()?;
                Ok(())
            },
            #[cfg(test)]
            format: |props| props.$field.to_string(),
        }
    };
    (u $field:ident, $label:expr) => {
        TunableSpec {
            name: stringify!($field),
            kind: 'i',
            apply: |props, value| {
                props.$field = crate::tunables::whole($label, value.as_i64()?)?;
                Ok(())
            },
            #[cfg(test)]
            format: |props| props.$field.to_string(),
        }
    };
}

/// Every tunable property in one declarative registry. The coverage test
/// reconciles it against every engine constant in `src/`.
pub(crate) static REGISTRY: &[TunableSpec] = &[
    tunable_entry!(f air_accel),
    tunable_entry!(f air_intent),
    tunable_entry!(f animal_call_gap_rand_seconds),
    tunable_entry!(f animal_call_gap_seconds),
    tunable_entry!(f animal_call_voices),
    tunable_entry!(f apex_hang),
    tunable_entry!(f apex_threshold),
    tunable_entry!(f attack_cooldown),
    tunable_entry!(f balloon_energy),
    tunable_entry!(f damage_price_scale),
    tunable_entry!(f boss_arena_px),
    tunable_entry!(f boss_stop_px),
    tunable_entry!(f boss_flight_lift_px),
    tunable_entry!(f boss_bomb_seconds),
    tunable_entry!(f boss_fight_seconds),
    tunable_entry!(i box_effects_are_visible),
    tunable_entry!(f ride_carry_view),
    tunable_entry!(float mount_ride_carry_view),
    tunable_entry!(f ride_back_edge_view),
    tunable_entry!(f ride_ground_reach_px),
    tunable_entry!(f ride_forward_boost_px),
    tunable_entry!(f ride_vertical_boost_px),
    tunable_entry!(f swim_speed),
    tunable_entry!(f swim_accel),
    tunable_entry!(f swim_drag),
    tunable_entry!(f swim_gait_cycle_seconds),
    tunable_entry!(f mount_ride_speed),
    tunable_entry!(f mount_meet_reach_px),
    tunable_entry!(f harpoon_speed),
    tunable_entry!(f harpoon_range_px),
    tunable_entry!(i wall_crumble_shots),
    tunable_entry!(f predator_notice_px),
    tunable_entry!(f predator_swim_px_s),
    tunable_entry!(f predator_vertical_px),
    tunable_entry!(f lane_block_notice_px),
    tunable_entry!(float lane_block_pumped_half_px),
    tunable_entry!(f corridor_sawfish_speed_px_s),
    tunable_entry!(f corridor_sawfish_gap_s),
    tunable_entry!(f corridor_sawfish_gap_rand_s),
    tunable_entry!(f corridor_current_px_s),
    tunable_entry!(i branch_hold_ticks),
    tunable_entry!(i buffer_ticks),
    tunable_entry!(f climb_mount_clear),
    tunable_entry!(f climb_mount_reach),
    tunable_entry!(f climb_pace_fallback_px_per_s),
    tunable_entry!(i coyote_ticks),
    tunable_entry!(f dead_zone_view),
    tunable_entry!(f deflation_carry_view),
    tunable_entry!(f deflation_carry_view_per_s),
    tunable_entry!(f effect_seconds),
    tunable_entry!(f energy_at_start),
    tunable_entry!(f exit_ground_reach),
    tunable_entry!(f fallback_state_seconds),
    tunable_entry!(i fight_buffer_ticks),
    tunable_entry!(f flock_bird_speed),
    tunable_entry!(f flock_line_spread),
    tunable_entry!(f flock_notice_px),
    tunable_entry!(f flock_return_rand_seconds),
    tunable_entry!(f flock_edge_buffer_px),
    tunable_entry!(f flock_return_seconds),
    tunable_entry!(f flock_stream_size),
    tunable_entry!(f storm_gap_seconds),
    tunable_entry!(f storm_gap_rand_seconds),
    tunable_entry!(f fling_drift_across),
    tunable_entry!(f fling_moment),
    tunable_entry!(f fling_velocity),
    tunable_entry!(f flight_guard),
    tunable_entry!(f follow),
    tunable_entry!(f ground_accel),
    tunable_entry!(f gravity_fall),
    tunable_entry!(f gravity_rise),
    tunable_entry!(f heard_at),
    tunable_entry!(f heard_past),
    tunable_entry!(i hit_grace_ticks),
    tunable_entry!(f hit_impulse_up),
    tunable_entry!(f hit_impulse_across),
    tunable_entry!(f jump_cut),
    tunable_entry!(f jump_velocity),
    tunable_entry!(f kilof_row_ms_scale),
    tunable_entry!(f lead_follow_rate),
    tunable_entry!(f lead_full_v),
    tunable_entry!(f lead_view),
    tunable_entry!(f letdown_speedup),
    tunable_entry!(f mark_line_speedup),
    tunable_entry!(f lion_contact_damage),
    tunable_entry!(f look_view),
    tunable_entry!(f max_fall),
    tunable_entry!(u max_lives, "the life ceiling"),
    tunable_entry!(f melee_reach),
    tunable_entry!(f offered_climb_floor_px_per_s),
    tunable_entry!(f pit_respawn_margin),
    tunable_entry!(f plant_spring),
    tunable_entry!(f pour_reach),
    tunable_entry!(f pour_up),
    tunable_entry!(f reach),
    tunable_entry!(f rest_tol),
    tunable_entry!(f rhino_notice_px),
    tunable_entry!(f roll_speed),
    tunable_entry!(f rope_bounce),
    tunable_entry!(f run_speed),
    tunable_entry!(f side),
    tunable_entry!(f smooth_rate),
    tunable_entry!(f spring_start),
    tunable_entry!(f spring_stop),
    tunable_entry!(u start_lives, "the starting life count"),
    tunable_entry!(f step_tol),
    tunable_entry!(f strike_end),
    tunable_entry!(f swimmer_leap_stretch),
    tunable_entry!(f swimmer_row_px_s),
    tunable_entry!(f strike_start),
    tunable_entry!(f throw_arm),
    tunable_entry!(f throw_range),
    tunable_entry!(f throw_seconds),
    tunable_entry!(f walk_cycle_seconds),
    tunable_entry!(f walk_eps),
    tunable_entry!(f water_dive_damage),
];

pub(crate) fn lookup_spec(name: &str) -> Option<&'static TunableSpec> {
    REGISTRY.iter().find(|spec| spec.name == name)
}
