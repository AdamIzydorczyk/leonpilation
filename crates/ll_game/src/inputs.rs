//! Scripted input scenarios (`--script`): a tiny DSL that feeds the
//! same [`StepInput`] the keyboard would, so live behaviour — the
//! catapult chain, creature pacing, pit falls — is reproducible from
//! the command line instead of only by hand.
//!
//! Grammar: comma-separated `action[seconds]` steps.
//!
//! ```text
//! w<s>  walk right   a<s>  walk left   i<s>  idle
//! W<s>  walk right AND press the tool at the step's start
//! A<s>  walk left  AND press the tool at the step's start
//! j<s>  jump: press once, hold the key <s> (a short <s> taps a
//!       low hop; the step itself lasts <s> too). A jump carries the
//!       previous step's running direction and its climb keys: `u2,j0.5`
//!       is Space pressed while Up is still held, which is how a player
//!       hops off a ladder.
//! e<s>  cycle equipment: one press at the step's start
//! x<s>  hold the tool key <s>: one press at the step's start, the
//!       key kept down through the step (an attack chain keeps
//!       raising while it is held)
//! t<s>  press the throw key: one press at the step's start, nothing
//!       held — the gesture it raises has its own rows
//! ```
//!
//! Durations default to 1 s for movement/idle, 0.4 s for a jump.
//! Example — ride the opening catapult and get thrown to the ladder:
//! `w0.4,i0.2,j0.55,i2.5,w1.5` (approach the plant, stop, hop onto
//! it, stand through the catch and release, walk left).

use crate::lion::{StepInput, PHYS_DT};

/// The direction key's value while held: `dir` is what a segment WALKS
/// with, `push` is what the key SAYS — the same number, but a segment
/// built from a capital verb (`W`/`A`) only ever pushes: its key is
/// held to ask for the blow's carry, not to walk first.
struct Key {
    dir: i32,
    push: i32,
}

const WALK_R: Key = Key { dir: 1, push: 1 };
const WALK_L: Key = Key { dir: -1, push: -1 };
const HOLD_R: Key = Key { dir: 0, push: 1 };
const HOLD_L: Key = Key { dir: 0, push: -1 };
const NO_KEY: Key = Key { dir: 0, push: 0 };

struct Segment {
    dir: i32,
    /// The direction key's state for the whole segment, walking or not
    /// (the FC carry answers this — see `Lion::apply_fight_pull`).
    push: i32,
    /// Length of this step in physics ticks.
    ticks: u64,
    jump: bool,
    /// Ticks the jump key stays down (press is the segment's first).
    hold_ticks: u64,
    /// Climbing intent, held for the whole step.
    up: bool,
    down: bool,
    /// Equipment-cycle press: exactly the segment's first tick.
    equip: bool,
    /// "Use the held tool" press: exactly the segment's first tick.
    use_tool: bool,
    /// "Let go with the fruit" press: exactly the segment's first tick.
    throw: bool,
}

pub struct Script {
    segments: Vec<Segment>,
    total_ticks: u64,
}

impl Script {
    pub fn parse(dsl: &str) -> Result<Self, String> {
        let mut segments = Vec::new();
        for tok in dsl.split(',') {
            let tok = tok.trim();
            if tok.is_empty() {
                continue;
            }
            let (cmd, rest) = tok.split_at(1);
            if !matches!(cmd, "w" | "a" | "W" | "A" | "i" | "j" | "u" | "d" | "e" | "x" | "t") {
                return Err(format!("unknown action '{cmd}' in '{tok}'"));
            }
            let secs: f32 = if rest.trim().is_empty() {
                match cmd {
                    "j" => 0.4,
                    "e" | "x" | "t" => 0.2,
                    _ => 1.0,
                }
            } else {
                match rest.trim().parse() {
                    Ok(v) => v,
                    Err(_) => return Err(format!("bad duration in '{tok}'")),
                }
            };
            if !(0.01..=60.0).contains(&secs) {
                return Err(format!("duration out of range in '{tok}'"));
            }
            let ticks = (f64::from(secs) / f64::from(PHYS_DT)).round().max(1.0) as u64;
            let (key, jump, up, down, equip, use_tool, throw) = match cmd {
                "w" => (WALK_R, false, false, false, false, false, false),
                "a" => (WALK_L, false, false, false, false, false, false),
                // Capital verbs: the key is HELD, but no walking comes
                // first — a player stopping to set a blow keeps his
                // arrow down and the pose answers the key, not a step.
                "W" => (HOLD_R, false, false, false, false, true, false),
                "A" => (HOLD_L, false, false, false, false, true, false),
                "u" => (NO_KEY, false, true, false, false, false, false),
                "d" => (NO_KEY, false, false, true, false, false, false),
                "i" => (NO_KEY, false, false, false, false, false, false),
                "e" => (NO_KEY, false, false, false, true, false, false),
                "x" => (NO_KEY, false, false, false, false, true, false),
                "t" => (NO_KEY, false, false, false, false, false, true),
                _ => (NO_KEY, true, false, false, false, false, false), // "j"
            };
            segments.push(Segment {
                ticks,
                dir: key.dir,
                push: key.push,
                jump,
                hold_ticks: ticks,
                up,
                down,
                equip,
                use_tool,
                throw,
            });
        }
        // A jump inherits the running direction of the previous step:
        // jumps are taken while moving, like a player does (and a
        // scenario can then land onto things by walking into them). The
        // climb keys carry the same way — holding Up on a ladder and
        // pressing Space is one gesture a player makes with both hands,
        // and a scenario that cannot say it cannot test what happens
        // (2026-11-30, the user: "when lion catch ladder/rope i cant
        // jump when is pressed up or down button").
        for i in 1..segments.len() {
            if segments[i].jump {
                if segments[i].dir == 0 {
                    segments[i].dir = segments[i - 1].dir;
                }
                let (up, down) = (segments[i - 1].up, segments[i - 1].down);
                segments[i].up |= up;
                segments[i].down |= down;
            }
        }
        if segments.is_empty() {
            return Err("empty script".into());
        }
        let total_ticks = segments.iter().map(|s| s.ticks).sum();
        Ok(Self { segments, total_ticks })
    }

    /// The synthesized intent for one physics tick; idle once the
    /// scenario has finished.
    pub fn input_at(&self, tick: u64) -> StepInput {
        let mut t = tick;
        for seg in &self.segments {
            if t < seg.ticks {
                return StepInput {
                    dir: seg.dir,
                    push: seg.push,
                    jump_pressed: seg.jump && t == 0,
                    jump_held: seg.jump && t < seg.hold_ticks,
                    up: seg.up,
                    down: seg.down,
                    equip_pressed: seg.equip && t == 0,
                    // A `x` step is a hand ON the key for its whole
                    // length: one press edge at its start, the key
                    // held after — which is what an attack chain
                    // reads to keep going (see `StepInput::use_held`).
                    use_pressed: seg.use_tool && t == 0,
                    use_held: seg.use_tool,
                    throw_pressed: seg.throw && t == 0,
                };
            }
            t -= seg.ticks;
        }
        StepInput::default()
    }

    /// The tick the scenario finishes at.
    pub fn end_tick(&self) -> u64 {
        self.total_ticks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_durations_into_physics_ticks() {
        let sc = Script::parse("w1, i0.5, j").unwrap();
        // 1 s / 0.5 s / 0.4 s default hold at 120 Hz.
        assert_eq!(sc.total_ticks, 120 + 60 + 48);
        assert_eq!(sc.end_tick(), sc.total_ticks);
    }

    #[test]
    fn steps_map_to_exact_input_edges() {
        let sc = Script::parse("w0.5,j0.4,i0.1").unwrap();
        let walk = sc.input_at(30);
        assert_eq!(walk.dir, 1);
        assert!(!walk.jump_held);

        let press = sc.input_at(60); // first tick of the jump step
        assert!(press.jump_pressed && press.jump_held);
        let holding = sc.input_at(80);
        assert!(!holding.jump_pressed && holding.jump_held, "press lasts one tick");
        let settled = sc.input_at(108); // jump step is over: key up
        assert!(!settled.jump_held);

        let after = sc.input_at(sc.end_tick() + 10);
        assert_eq!(after, StepInput::default(), "finished scenario: idle");
    }

    #[test]
    fn the_tool_step_presses_once_and_holds_through() {
        // `x<s>` is a hand on the key: one press edge at its start,
        // the key DOWN for the step — what a chained attack state
        // reads to keep raising (see `StepInput::use_held`).
        let sc = Script::parse("x1").unwrap();
        let start = sc.input_at(0);
        assert!(start.use_pressed && start.use_held, "press at the start");
        let middle = sc.input_at(60);
        assert!(!middle.use_pressed, "one edge only");
        assert!(middle.use_held, "held for the whole step");
        assert!(!sc.input_at(120).use_held, "and up when the step is over");
    }

    #[test]
    fn capital_verbs_hold_the_key_and_press_the_tool() {
        // `W`/`A` are the key without the walk: the FC carry asks the
        // key (`StepInput::push`), and a player asking for a carry
        // must be standing for the blow to start at all.
        let sc = Script::parse("i0.5,W1").unwrap();
        let still = sc.input_at(10);
        assert_eq!(still.push, 0, "an idle step says no key");
        let held = sc.input_at(60); // first tick of the W step
        assert_eq!(held.dir, 0, "the capital verb does not walk");
        assert_eq!(held.push, 1, "and its key is held from its first tick");
        assert!(held.use_pressed, "the tool press rides the step's start");
        assert!(!sc.input_at(61).use_pressed, "one press, like plain `x`");
        assert_eq!(sc.input_at(62).push, 1, "the key stays held");
        let left = Script::parse("A0.5").unwrap();
        assert_eq!(left.input_at(5).push, -1, "`A` says left");
        assert_eq!(Script::parse("w0.5").unwrap().input_at(5).push, 1, "a walk says its way too");
    }

    #[test]
    fn climb_steps_hold_up_and_down() {
        let sc = Script::parse("u1.5,d0.5").unwrap();
        assert!(sc.input_at(10).up, "first step holds up");
        assert!(sc.input_at(180 + 60 - 10).down, "second step holds down");
    }

    #[test]
    fn equipment_press_lasts_one_tick() {
        let sc = Script::parse("i0.5,e,i0.5").unwrap();
        assert!(!sc.input_at(50).equip_pressed, "idle steps never cycle");
        // The e step starts at tick 60: exactly its first tick presses.
        assert!(sc.input_at(60).equip_pressed);
        assert!(!sc.input_at(61).equip_pressed);
    }

    #[test]
    fn rejects_garbage_early() {
        assert!(Script::parse("w1,q2").is_err());
        assert!(Script::parse("wabc").is_err());
        assert!(Script::parse("").is_err());
    }
}
