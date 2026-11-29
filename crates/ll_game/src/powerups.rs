//! Power-ups: what a question-mark box hands over.
//!
//! THE SOURCE. The cooked data never says what is inside a `SURPRISE`
//! placement — its record (`zaria01.MOV`) is the box's own art and its
//! pop, and the class's property reader in `LEO.EXE` (`0x3e5e0`) reads
//! exactly three authored words for it: `sample=`, `effects=` and
//! `count=`. What these boxes give IS written down, in the game's own
//! instruction book (the user quoted it to me): a random effect out of
//! health restoration, an additional life, invisibility, invincibility
//! ("Predator's armor"), flying and control inversion. So the pool is
//! authored knowledge; the pick and the durations are the engine's.
//!
//! WHAT THE CODE DOES PIN — the "second box on easy" the book
//! describes is literally in the original: that same property reader
//! doubles the authored count when the difficulty word is set
//! (`0x3e657: mov ebx,[obj+0xf2]; add ebx,ebx; mov [obj+0xf2],ebx`,
//! gated on `ds:0xa9ab4` — the config's `_difficulty_select`, read at
//! `0x5e75b`, and the first word of the save file). 26 of the game's
//! 27 boxes are `count=1`; `KADMAR.07` has one `count=3`. The pick
//! verb itself (`0x3e680`) spends that count and plays the `effects=`
//! sound sequence — it holds no reward of its own, which is why the
//! pool lives here rather than in the box.
//!
//! A LEVEL HONOURS THE EFFECTS ITS OWN DATA SUPPORTS (`Effect::pool`).
//! Flying comes from a prop the level must place: `SMIGLO` appears in
//! the shipped rosters of the KADMAR levels only, which is the book's
//! "this effect is only accessible in KADMAR I". ZARIA.01 places no
//! power-up prop at all, so the effects it can honour are the ones
//! that change the lion himself.
//!
//! NOT YET HERE, and named as such: invisibility, the armor, inverted
//! controls and flight — their behaviour is the next step, and the
//! `count=` word with the difficulty doubling is after that (ROADMAP).
//!
//! THE NUMBERS ARE FROM THE BOOK, NOT THE DATA (ENGINE LAW). Nothing
//! readable carries a duration for these: they are not classes and no
//! timer word exists in a level, so the book's "approximately 7
//! seconds" is the number this engine would run. The book also says
//! the same effect is shorter on the RAN level — a per-level duration
//! needs a level to say it, and none does.

use std::time::{SystemTime, UNIX_EPOCH};

/// An effect a question-mark box can hand over. This round: the two
/// that change a number the engine already keeps. The rest of the
/// book's list — invisibility, the armor, inverted controls, flight —
/// are not implemented yet and so are not in the pool.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    /// "Health restoration (similarly to a balloon)": the level's
    /// own balloon law, +32 and never past full.
    Health,
    /// "Additional live": one more of the lives the interface counts.
    ExtraLife,
}

impl Effect {
    pub fn label(self) -> &'static str {
        match self {
            Effect::Health => "health",
            Effect::ExtraLife => "an extra life",
        }
    }

    /// The effects a level can honour. A level that places the flying
    /// prop asks for flight; every level that places a question-mark
    /// box gets the effects that change the lion rather than the world.
    /// No level asks yet: the prop is KADMAR I's, and that level is a
    /// later milestone.
    pub fn pool(flights: bool) -> Vec<Effect> {
        debug_assert!(!flights, "flight joins the pool with the prop itself");
        vec![Effect::Health, Effect::ExtraLife]
    }

    /// Parse `--power` so a scenario names the effect it expects
    /// instead of waiting on the draw.
    pub fn parse(s: &str) -> Result<Effect, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "health" => Ok(Effect::Health),
            "life" => Ok(Effect::ExtraLife),
            _ => Err(format!("this level cannot give {s}")),
        }
    }
}

/// The draw. Every box on a level draws from the same pool; the
/// sequence is reproducible from one command, like everything else
/// here — `--power` forces one effect, `--seed` fixes the order.
#[derive(Clone, Debug)]
pub struct Draw {
    state: u64,
    forced: Option<Effect>,
}

impl Draw {
    pub fn new(forced: Option<Effect>, seed: Option<u64>) -> Self {
        Self {
            state: seed.unwrap_or_else(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0x2d65, |d| d.as_nanos() as u64)
            }),
            forced,
        }
    }

    /// The next effect, asked of the pool in random order until one of
    /// them can take hold: `give` says no to what the lion cannot take
    /// now, the way the level's balloons are left hanging at full
    /// energy. `None` means the box met him and had nothing to give —
    /// the box is still spent, and the log says so.
    pub fn give<F>(&mut self, pool: &[Effect], mut give: F) -> Option<Effect>
    where
        F: FnMut(Effect) -> bool,
    {
        if let Some(effect) = self.forced {
            return give(effect).then_some(effect);
        }
        let mut order: Vec<usize> = (0..pool.len()).collect();
        for i in 1..order.len() {
            let j = (self.next() as usize) % (i + 1);
            order.swap(i, j);
        }
        for i in order {
            if give(pool[i]) {
                return Some(pool[i]);
            }
        }
        None
    }

    /// xorshift64: a deterministic stream, so a scripted scenario draws
    /// the same effects in every run.
    fn next(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_draws_the_same_effects() {
        let mut a = Draw::new(None, Some(7));
        let mut b = Draw::new(None, Some(7));
        let pool = Effect::pool(false);
        let mut took_a = Vec::new();
        let mut took_b = Vec::new();
        for _ in 0..12 {
            took_a.push(a.give(&pool, |_| true).unwrap());
            took_b.push(b.give(&pool, |_| true).unwrap());
        }
        assert_eq!(took_a, took_b, "the order comes from the seed");
        assert!(
            took_a.windows(2).any(|w| w[0] != w[1]),
            "and it is a draw, not one effect every time: {took_a:?}"
        );
    }

    #[test]
    fn a_box_that_cannot_give_one_effect_asks_after_the_other() {
        // Refused at full energy, the way the level's balloons are left
        // hanging, the box still finds the effect the lion can take.
        let mut draw = Draw::new(None, Some(11));
        let pool = Effect::pool(false);
        let got = draw.give(&pool, |e| e == Effect::ExtraLife);
        assert_eq!(got, Some(Effect::ExtraLife), "it does not stop at a no");
        let none = draw.give(&pool, |_| false);
        assert_eq!(none, None, "and a box with nothing to give says so");
    }

    #[test]
    fn a_forced_effect_is_the_one_that_lands() {
        let mut draw = Draw::new(Some(Effect::Health), Some(3));
        let pool = Effect::pool(false);
        assert_eq!(
            draw.give(&pool, |_| true),
            Some(Effect::Health),
            "--power names what the box hands over"
        );
        assert_eq!(
            draw.give(&pool, |_| false),
            None,
            "and even a forced effect is refused when the lion cannot take it"
        );
    }

    #[test]
    fn a_box_offers_only_the_effects_that_level_supports() {
        assert_eq!(
            Effect::pool(false)
                .iter()
                .map(|e| e.label())
                .collect::<Vec<_>>(),
            vec!["health", "an extra life"],
            "ZARIA.01 places no prop, so it offers no flight"
        );
    }

    #[test]
    #[should_panic(expected = "flight joins the pool with the prop itself")]
    fn a_level_cannot_ask_for_flight_until_the_prop_exists() {
        Effect::pool(true);
    }
}
