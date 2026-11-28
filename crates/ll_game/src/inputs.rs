//! Scripted input scenarios (`--script`): a tiny DSL that feeds the
//! same [`StepInput`] the keyboard would, so live behaviour — the
//! catapult chain, creature pacing, pit falls — is reproducible from
//! the command line instead of only by hand.
//!
//! Grammar: comma-separated `action[seconds]` steps.
//!
//! ```text
//! w<s>  walk right   a<s>  walk left   i<s>  idle
//! j<s>  jump: press once, hold the key <s> (a short <s> taps a
//!       low hop; the step itself lasts <s> too)
//! e<s>  cycle equipment: one press at the step's start
//! x<s>  use the held tool: one press at the step's start
//! ```
//!
//! Durations default to 1 s for movement/idle, 0.4 s for a jump.
//! Example — ride the opening catapult and get thrown to the ladder:
//! `w0.4,i0.2,j0.55,i2.5,w1.5` (approach the plant, stop, hop onto
//! it, stand through the catch and release, walk left).

use crate::lion::{StepInput, PHYS_DT};

struct Segment {
    dir: i32,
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
            if !matches!(cmd, "w" | "a" | "i" | "j" | "u" | "d" | "e" | "x") {
                return Err(format!("unknown action '{cmd}' in '{tok}'"));
            }
            let secs: f32 = if rest.trim().is_empty() {
                match cmd {
                    "j" => 0.4,
                    "e" | "x" => 0.2,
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
            let (dir, jump, up, down, equip, use_tool) = match cmd {
                "w" => (1, false, false, false, false, false),
                "a" => (-1, false, false, false, false, false),
                "u" => (0, false, true, false, false, false),
                "d" => (0, false, false, true, false, false),
                "i" => (0, false, false, false, false, false),
                "e" => (0, false, false, false, true, false),
                "x" => (0, false, false, false, false, true),
                _ => (0, true, false, false, false, false), // "j"
            };
            segments.push(Segment {
                ticks,
                dir,
                jump,
                hold_ticks: ticks,
                up,
                down,
                equip,
                use_tool,
            });
        }
        // A jump inherits the running direction of the previous step:
        // jumps are taken while moving, like a player does (and a
        // scenario can then land onto things by walking into them).
        for i in 1..segments.len() {
            if segments[i].jump && segments[i].dir == 0 {
                segments[i].dir = segments[i - 1].dir;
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
                    jump_pressed: seg.jump && t == 0,
                    jump_held: seg.jump && t < seg.hold_ticks,
                    up: seg.up,
                    down: seg.down,
                    equip_pressed: seg.equip && t == 0, use_pressed: seg.use_tool && t == 0,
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
