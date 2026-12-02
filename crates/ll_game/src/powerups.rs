//! Power-ups: what a question-mark box hands over.
//!
//! THE SOURCE, AND WHERE IT STOPS. A `SURPRISE` placement DOES say what
//! it holds: the level's roster text writes four property lines under
//! the placement (`sample=19`, `effects=CCA`, `count=1`, and on the RAN
//! level `div=`), and `ll_cook` carries them as `PlacedObject::power`.
//! What they MEAN is not readable. `effects=` is a string of letters,
//! the pick indexes one of them at random, and the player object is
//! sent `letter - 'A'` with `div=` (signal `0xb`, which this class alone
//! in the whole EXE ever sends); the player's answer to that signal is
//! not traced. Across the shipped rosters the letters are A(54) C(51)
//! F(14) G(14) E(9) H(1) — six, which is the same number of effects the
//! game's own instruction book lists (the user quoted it): health
//! restoration, an additional life, invisibility, invincibility
//! ("Predator's armor"), flying and control inversion. Six counts is not
//! a reading, so this engine keeps the book's list as the pool and
//! carries the letters without interpreting them — `Effect::pool` is
//! what a box draws from, and the test
//! `the_authored_letters_are_carried_and_not_yet_believed` says so out
//! loud. The pick and the durations are the engine's.
//!
//! WHAT THE CODE DOES PIN — the "second box on easy" the book
//! describes is literally in the original: the same property reader
//! doubles the authored count when the difficulty word is set
//! (`0x3e64e: mov eax,ds:0xa9ab4; test eax,eax; 0x3e657: mov
//! ebx,[obj+0xf2]; add ebx,ebx; mov [obj+0xf2],ebx`), and that word
//! comes from the game's settings (`0x5e75b: mov eax,[eax+0x30]; mov
//! [0xa9ab4],eax`). Counted over the shipped rosters, 50 boxes carry
//! `count=`: 44 of them `count=1`, five `count=2` — all five are the
//! RAN running level's `run*.mov` boxes, and those five are also the
//! only boxes in the game that write `div=` — and one `count=3`
//! (KADMAR.07's `kad3.mov` box). The pick verb itself (`0x3e682`) asks
//! that count, spends one per pick, and hands the level's letter to the
//! player (`0x3e71a: call 0x52b10`, signal `0xb`, `letter - 'A'`,
//! `div=`); it holds no reward of its own, which is why the pool lives
//! here rather than in the box.
//!
//! A LEVEL HONOURS THE EFFECTS ITS OWN DATA SUPPORTS (`Effect::pool`).
//! Flying comes from a prop the level must place: `SMIGLO` appears in
//! the shipped rosters of the KADMAR levels only, which is the book's
//! "this effect is only accessible in KADMAR I". ZARIA.01 places no
//! power-up prop at all, so the effects it can honour are the ones
//! that change the lion himself.
//!
//! NOT YET HERE, and named as such: flight, which needs the `SMIGLO`
//! prop and the KADMAR level that places it; and the meaning of the
//! `effects=` letters, with which the pool stops being this engine's
//! reading of the book and becomes the per-box list the levels wrote
//! (`docs/roadmap/v0.1.md`). The `count=` word and the difficulty
//! doubling ARE here —
//! the box spends them (`SurpriseBox`).
//!
//! THE NUMBERS ARE FROM THE BOOK, NOT THE DATA (ENGINE LAW). Nothing
//! readable carries a duration for these: they are not classes and no
//! timer word exists in a level, so the book's "approximately 7
//! seconds" is the number this engine would run. The book also says
//! the same effect is shorter on the RAN level — a per-level duration
//! needs a level to say it, and none does.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::entities::BALLOON_ENERGY;
use crate::lion::{Lion, StepInput, PHYS_DT};
use ll_cook::manifest::PlacedObject;
use ll_render::SpriteMode;

/// An effect a question-mark box can hand over. Four of the book's six
/// are implemented and in the pool below; flight is not, and a level
/// that places no flying prop (`SMIGLO`) cannot offer it anyway.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    /// "Health restoration (similarly to a balloon)": the level's
    /// own balloon law, +32 and never past full.
    Health,
    /// "Additional live": one more of the lives the interface counts.
    ExtraLife,
    /// "Leon is completely invisible except for the character's
    /// outline. Enemies don't damage us with their attacks or on
    /// contact. Leon can still die however from some other hazards
    /// (most common being falling into a bottomless pit)."
    Invisibility,
    /// "Predator's armor": "When invincible Leon defeats enemies just
    /// by touching them once (bosses may still require few hits
    /// though)." It also keeps their blows off him: the effect is named
    /// for a armour, and the user confirmed both halves.
    Invincibility,
    /// The book's "control inversion": the directions he steers with go
    /// the other way for a while. ENGINE LAW in its extent — nothing
    /// readable says what the effect covers, and the only power-up
    /// props in the shipped rosters (KARA.07's mask, KADMAR.07's prop)
    /// carry no words either. This engine answers for steering: left and
    /// right along the ground, and the aim that comes with them. What it
    /// does NOT reach: the verbs — a jump, a swing and a throw still go
    /// where he presses them — and the level's own ladders and ropes,
    /// which are places in the world and not directions.
    InvertedControls,
}

/// One hit per animal, ever, for the armor's touch. It is not a swing,
/// so there is no next swing to answer: the id is what stops the same
/// body from being ended twice, and the budget it spends against
/// (`combat::BlowBudget`) remembers it. `Lion::fight_id` counts up
/// from 0 and never reaches a `u32` edge in a run, so a value up
/// there is an id no real gesture can carry. ENGINE LAW, and the
/// book's "bosses may still require few hits" is the open half of
/// it — a boss needs a class that says it is one, and no readable
/// data does.
pub const ARMOR_TOUCH: u32 = u32::MAX - 1;

impl Effect {
    pub fn label(self) -> &'static str {
        match self {
            Effect::Health => "health",
            Effect::ExtraLife => "an extra life",
            Effect::Invisibility => "invisibility",
            Effect::Invincibility => "the predator's armor",
            Effect::InvertedControls => "inverted controls",
        }
    }

    /// How long this engine keeps an effect, in seconds; `None` is a
    /// gain that is kept rather than a clock. ENGINE LAW: the game's
    /// instruction book says "approximately 7 seconds", and NOTHING
    /// readable carries a duration — these effects are not classes and
    /// no level writes a timer word. The book adds that the same effect
    /// is shorter on the RAN level, which no level says in data
    /// (`docs/roadmap/v0.1.md`: the closest the data comes is the
    /// boxes' own `div=`).
    pub fn duration(self) -> Option<f32> {
        match self {
            Effect::Invisibility
            | Effect::Invincibility
            | Effect::InvertedControls => Some(EFFECT_SECONDS),
            Effect::Health | Effect::ExtraLife => None,
        }
    }

    /// The effects a level can honour. A level that places the flying
    /// prop asks for flight; every level that places a question-mark
    /// box gets the effects that change the lion rather than the world —
    /// his body, what reaches him, and which way his own keys point.
    /// No level asks for the prop yet: `SMIGLO` is KADMAR I's, and that
    /// level is a later milestone.
    pub fn pool(flights: bool) -> Vec<Effect> {
        debug_assert!(!flights, "flight joins the pool with the prop itself");
        vec![
            Effect::Health,
            Effect::ExtraLife,
            Effect::Invisibility,
            Effect::Invincibility,
            Effect::InvertedControls,
        ]
    }

    /// Parse `--power` so a scenario names the effect it expects
    /// instead of waiting on the draw.
    pub fn parse(s: &str) -> Result<Effect, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "health" => Ok(Effect::Health),
            "life" => Ok(Effect::ExtraLife),
            "invisibility" | "invisible" => Ok(Effect::Invisibility),
            "armor" | "invincibility" => Ok(Effect::Invincibility),
            "inverted" | "invert" | "controls" | "inversion"
            | "control inversion" | "control-inversion" => Ok(Effect::InvertedControls),
            _ => Err(format!("this level cannot give {s}")),
        }
    }
}

/// The book's "approximately 7 seconds", in seconds. ENGINE LAW: the
/// number has no authored home (see `Effect::duration`).
pub const EFFECT_SECONDS: f32 = 7.0;

/// The effects the lion is under right now. Health and a life are not
/// here: they are spent the moment they arrive, into his energy and the
/// level's lives count, and nothing runs out.
#[derive(Clone, Debug, Default)]
pub struct Powers {
    on: Vec<(Effect, i64)>,
}

impl Powers {
    /// Raise an effect. A second box of the same kind starts that effect
    /// again rather than building it up, which is how the book describes
    /// a fresh one.
    pub fn raise(&mut self, effect: Effect) {
        self.on.retain(|(e, _)| *e != effect);
        if let Some(secs) = effect.duration() {
            self.on.push((effect, (secs / PHYS_DT).round() as i64));
        }
    }

    /// Count the clocks down one physics step, and say what just ran
    /// out — the player is meant to see the effect go, and a scenario
    /// has to be able to ask for it.
    pub fn tick(&mut self) -> Vec<Effect> {
        for (_, left) in self.on.iter_mut() {
            *left -= 1;
        }
        let gone: Vec<Effect> = self
            .on
            .iter()
            .filter(|(_, left)| *left <= 0)
            .map(|(e, _)| *e)
            .collect();
        self.on.retain(|(_, left)| *left > 0);
        gone
    }

    pub fn active(&self, effect: Effect) -> bool {
        self.on.iter().any(|(e, _)| *e == effect)
    }

    /// Steps left on an effect, for the log that reports it starting.
    pub fn steps_left(&self, effect: Effect) -> i64 {
        self.on
            .iter()
            .find(|(e, _)| *e == effect)
            .map_or(0, |(_, left)| *left)
    }

    /// Whether what an animal does to him reaches him now. Both of the
    /// effects that are up keep their blows and their bodies off him —
    /// the book says it for invisibility ("Enemies don't damage us with
    /// their attacks or on contact"), and the user confirmed the same
    /// half for the armor. Hazards are not animals: the water, a fall
    /// and a pit still take him, which is why this answers only for
    /// animals.
    pub fn takes_damage(&self) -> bool {
        !self.active(Effect::Invisibility) && !self.active(Effect::Invincibility)
    }

    /// Which way the controls he is holding point. This is the whole of
    /// the inversion: one place, on the direction the player aims with,
    /// before anything else reads it — so his walk, his facing and the
    /// aim that comes with them all answer it, and a jump, a swing or a
    /// throw still goes where he pressed it. ENGINE LAW, as said on
    /// `Effect::InvertedControls`: the book names the effect and no
    /// readable word says what it covers.
    pub fn steer(&self, dir: i32) -> i32 {
        if self.active(Effect::InvertedControls) {
            -dir
        } else {
            dir
        }
    }

    /// How his own art is drawn. The invisible lion is his outline and
    /// nothing else — "Leon is completely invisible except for the
    /// character's outline" — and since no level places a picture for
    /// this effect, his own pixels are the art it is drawn from, with no
    /// outline colour invented because none is authored. The armor hides
    /// nothing: it is the animals that keep off him.
    ///
    /// This is the whole engine-side rule, in one place; what the pixels
    /// actually do is `ll_render::SpriteMode::Outline`.
    pub fn lion_mode(&self) -> SpriteMode {
        if self.active(Effect::Invisibility) {
            SpriteMode::Outline
        } else {
            SpriteMode::Normal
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

/// The most the interface can count. `hud_cyfryd` is the authored
/// `cyfryd` digit strip — ten frames, the ten digits — and the number
/// it is asked to draw is this one value, so it is a single glyph: the
/// same strip counts the fruit in the belt two glyphs wide
/// (`hud_cyfry_m`, `format!("{fruit:02}")`), and the life count is not
/// that field. So a reward stops at nine (the user, 2026-11-30: "verify
/// that counter of lifes is caped at 9, if not fix it"): at nine an
/// extra life is refused exactly as a balloon at full energy is refused,
/// and the box that offered it goes on to hand over something else.
/// The lives the HUD's bottom-left digits count. The original lands
/// this many at level start (reference PR-550 reads its level-start
/// verb: 5 lives, energy 100); what runs out at zero — the original
/// exits the level — is still open in this engine, so the number only
/// counts down.
pub(crate) const START_LIVES: u32 = 5;

pub(crate) const MAX_LIVES: u32 = 9;

/// What a box may hand over HERE, read off the level's own roster:
/// flight belongs to a propeller the level must place (`SMIGLO`, the
/// class the game's book draws as a prop on his head), and the shipped
/// rosters give that class to the KADMAR levels only — which is the
/// book's "this effect is only accessible in KADMAR I". ZARIA.01 places
/// no such prop, so its boxes change the lion and nothing else.
pub(crate) fn power_effects(objects: &[PlacedObject]) -> Vec<Effect> {
    let flights = objects.iter().any(|o| o.kind.eq_ignore_ascii_case("SMIGLO"));
    Effect::pool(flights)
}

/// Hand one effect over. `false` is the refusal the level's balloons
/// already meet at full energy — the lion cannot take it now — which is
/// what sends the draw on to the next effect rather than wasting the
/// box.
pub(crate) fn grant(effect: Effect, lion: &mut Lion, powers: &mut Powers, lives: &mut u32) -> bool {
    match effect {
        // "Health restoration (similarly to a balloon)": the level's own
        // balloon law, the same +32 and the same cap, on the same verb.
        Effect::Health => lion.heal(BALLOON_ENERGY),
        // "Additional live": one more of the lives the interface counts,
        // which is what a spent energy takes away again — until the
        // counter is full. At nine it is the balloon's refusal, not a
        // reward (see `MAX_LIVES`), and the box goes on to give what it
        // can give.
        Effect::ExtraLife => {
            if *lives >= MAX_LIVES {
                return false;
            }
            *lives += 1;
            true
        }
        // The three that run for a while and then leave him: raised on
        // the fixed step, so what the book calls ~7 s is exactly the
        // number of steps his own world moves on (`Effect::duration`
        // says where that number comes from).
        Effect::Invisibility | Effect::Invincibility | Effect::InvertedControls => {
            powers.raise(effect);
            true
        }
    }
}

/// The player's keys, as the world is allowed to answer them. The
/// inverted controls are handled HERE, once, before anything reads an
/// intent — the walk, the facing, and the aim and push that come with
/// them — so no other law has to know the effect exists, and the verbs
/// he presses (a jump, a swing, a throw) and the level's own ladders
/// and ropes are left exactly as they were pressed. ENGINE LAW in its
/// extent: the book names the effect and nothing readable says what it
/// covers (see `Effect::InvertedControls`).
pub(crate) fn steer_input(powers: &Powers, input: StepInput) -> StepInput {
    StepInput {
        dir: powers.steer(input.dir),
        push: powers.steer(input.push),
        ..input
    }
}

/// The effects the lion starts a level under. Only a test aid
/// (`--under`): what an effect DOES has to be verifiable from one
/// command like every other scenario here, and a box's draw is not a
/// reproducible way to be handed one.
pub(crate) fn start_powers(under: Option<Effect>) -> Powers {
    let mut powers = Powers::default();
    if let Some(effect) = under {
        powers.raise(effect);
        log::info!(
            "the lion starts the level under {} ({:.1} s)",
            effect.label(),
            effect.duration().unwrap_or(0.0)
        );
    }
    powers
}

/// How the armor bends the world: the lens pulls a background sample at
/// a silhouette edge this far, and the pull reaches this far in from the
/// edge, world px. ENGINE knobs — no level writes either, because no
/// level draws this effect. The numbers are this engine's, settled by
/// eye: the user compared the same frame at bends of 2, 4, 8, 12 and
/// 16 px and chose 4 — "4px seems looks best" (2026-11-30). A wider
/// band was kept so that even the small pull reads as a line along the
/// whole outline rather than a one-pixel nick. The middle of a figure
/// past the band always shows the world exactly itself.
pub(crate) const ARMOR_BEND_PX: f32 = 4.0;
pub(crate) const ARMOR_BAND_PX: f32 = 12.0;


#[cfg(test)]
mod tests {
    use super::*;

    use ll_cook::manifest::Manifest;
    use std::path::Path;
    use crate::entities::{box_pop_seconds, level_surprises};
    use crate::lion::ENERGY_AT_START;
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

    /// The third timed effect, and the only one that reaches the
    /// player's own hands: it turns his steer the other way, for the
    /// same ~7 s on the same step, and nothing else.
    #[test]
    fn inverted_controls_turn_his_steer_and_leave_him_on_the_same_clock() {
        let mut powers = Powers::default();
        let keys = |p: &Powers| (p.steer(1), p.steer(-1), p.steer(0));
        assert_eq!(
            keys(&powers),
            (1, -1, 0),
            "as normal, a key says what it says"
        );
        assert_eq!(
            Effect::InvertedControls.duration(),
            Some(EFFECT_SECONDS),
            "timed, like the other two"
        );
        powers.raise(Effect::InvertedControls);
        assert_eq!(keys(&powers), (-1, 1, 0), "turned, they point the other way");
        let steps = (f64::from(EFFECT_SECONDS) / f64::from(PHYS_DT)).round() as usize;
        for step in 0..steps {
            assert_eq!(
                powers.steps_left(Effect::InvertedControls),
                (steps - step) as i64,
                "and it counts down on the step the world moves on"
            );
            powers.tick();
        }
        assert!(
            !powers.active(Effect::InvertedControls),
            "it leaves him after the same number of steps as the other two"
        );
        assert_eq!(keys(&powers), (1, -1, 0), "and his keys are his own again");
    }

    #[test]
    fn a_box_offers_only_the_effects_that_level_supports() {        assert_eq!(
            Effect::pool(false)
                .iter()
                .map(|e| e.label())
                .collect::<Vec<_>>(),
            vec![
                "health",
                "an extra life",
                "invisibility",
                "the predator's armor",
                "inverted controls"
            ],
            "ZARIA.01 places no prop, so it offers no flight"
        );
    }

    #[test]
    fn a_power_up_runs_out_and_says_it_went() {
        let mut powers = Powers::default();
        powers.raise(Effect::Invincibility);
        assert!(powers.active(Effect::Invincibility), "raised, it holds");
        assert!(
            !powers.takes_damage(),
            "and the armor keeps the animals off him"
        );
        let steps = (EFFECT_SECONDS / PHYS_DT).round() as i64;
        let mut gone = Vec::new();
        for _ in 0..steps {
            gone.extend(powers.tick());
        }
        assert_eq!(gone, vec![Effect::Invincibility], "the book's ~7 s ran out");
        assert!(!powers.active(Effect::Invincibility), "and he is bare again");
        assert!(powers.takes_damage(), "so a bite lands again");
    }

    #[test]
    fn what_is_gained_is_kept_and_a_second_box_restarts_the_clock() {
        let mut powers = Powers::default();
        powers.raise(Effect::Health);
        powers.raise(Effect::ExtraLife);
        assert_eq!(powers.steps_left(Effect::Health), 0, "neither is a clock");
        for _ in 0..400 {
            assert!(powers.tick().is_empty(), "and nothing of them runs out");
        }

        powers.raise(Effect::Invisibility);
        let half = (EFFECT_SECONDS / PHYS_DT).round() as i64 / 2;
        for _ in 0..half {
            powers.tick();
        }
        powers.raise(Effect::Invisibility);
        assert!(
            powers.steps_left(Effect::Invisibility) > (EFFECT_SECONDS / PHYS_DT) as i64 / 2 + 10,
            "a second box starts that effect again rather than building it up"
        );
    }

    #[test]
    fn invisibility_answers_for_animals_and_not_for_hazards() {
        let mut powers = Powers::default();
        assert!(powers.takes_damage(), "with nothing on him, a bite is a bite");
        powers.raise(Effect::Invisibility);
        assert!(!powers.takes_damage(), "invisible, their blows and bodies take nothing");
        powers.raise(Effect::Invincibility);
        assert!(!powers.takes_damage(), "armored, the same");
        for _ in 0..(EFFECT_SECONDS / PHYS_DT).round() as i64 * 2 {
            powers.tick();
        }
        assert!(powers.takes_damage(), "and when it is over, a bite is a bite again");
    }

    #[test]
    fn the_invisible_lion_is_his_outline_and_the_armor_hides_nothing() {
        let mut powers = Powers::default();
        assert_eq!(powers.lion_mode(), SpriteMode::Normal, "as ordinary as ever");
        powers.raise(Effect::Invincibility);
        assert_eq!(powers.lion_mode(), SpriteMode::Normal, "the armor hides nothing");
        powers.raise(Effect::Invisibility);
        assert_eq!(
            powers.lion_mode(),
            SpriteMode::Outline,
            "invisible, only his outline stands"
        );
        for _ in 0..(EFFECT_SECONDS / PHYS_DT).round() as i64 {
            powers.tick();
        }
        assert_eq!(
            powers.lion_mode(),
            SpriteMode::Normal,
            "and the level's art is his again when the effect is over"
        );
    }

    #[test]
    #[should_panic(expected = "flight joins the pool with the prop itself")]
    fn a_level_cannot_ask_for_flight_until_the_prop_exists() {
        Effect::pool(true);
    }

    /// The cooked level, read the way the game reads it: a crown's
    /// contract is its own record, not this engine's invention, so the
    /// test reads that record off the shipped bundle.
    fn zaria() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron"))
            .expect("cooked ZARIA.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }
    /// What this level's question-mark boxes may hand over is what its
    /// own roster supports: the effects that change the lion, and no
    /// flight, because the flying prop is not a class this level places
    /// (`power_effects`). And what each effect costs the lion is the
    /// level's own law, not a new one — health is the balloon's +32 with
    /// the same refusal at full energy.
    #[test]
    fn a_question_mark_box_hands_over_an_effect_and_never_a_fruit() {
        let m = zaria();
        assert_eq!(
            level_surprises(&m.objects, false).len(),
            2,
            "the level places its two boxes at (680,450) and (1720,250)"
        );
        assert_eq!(
            power_effects(&m.objects)
                .iter()
                .map(|e| e.label())
                .collect::<Vec<_>>(),
            vec![
                "health",
                "an extra life",
                "invisibility",
                "the predator's armor",
                "inverted controls"
            ],
            "no SMIGLO prop on this level, so no flight"
        );

        let mut lives = START_LIVES;
        let mut powers = Powers::default();
        let mut lion = Lion::new(300.0, 500.0);
        assert!(
            !grant(Effect::Health, &mut lion, &mut powers, &mut lives),
            "at full energy this is the balloon's refusal, not a reward"
        );
        lion.set_energy(50.0);
        assert!(
            grant(Effect::Health, &mut lion, &mut powers, &mut lives),
            "below full, the box's health is the balloon's own number"
        );
        assert!(
            (lion.energy() - (50.0 + BALLOON_ENERGY)).abs() < 1e-3,
            "the +32, not a new amount: {:.0}",
            lion.energy()
        );
        lion.set_energy(ENERGY_AT_START - 10.0);
        assert!(
            grant(Effect::Health, &mut lion, &mut powers, &mut lives)
                && lion.energy() == ENERGY_AT_START,
            "and the same cap holds him at full"
        );

        let before = lives;
        assert!(
            grant(Effect::ExtraLife, &mut lion, &mut powers, &mut lives),
            "a life is his to take whenever the box offers one"
        );
        assert_eq!(lives, before + 1, "the interface counts one more");

        // …and the three that run for a while: raised, they hold, and
        // they are what keeps an animal's bite off him.
        assert!(
            grant(Effect::Invisibility, &mut lion, &mut powers, &mut lives),
            "the book's list is what the box offers"
        );
        assert!(powers.active(Effect::Invisibility), "raised, it is on him");
        assert!(!powers.takes_damage(), "invisible, an animal takes nothing");
        assert_eq!(
            powers.steps_left(Effect::Invisibility),
            (EFFECT_SECONDS / PHYS_DT).round() as i64,
            "and it runs on the step the world moves on"
        );
        assert!(
            grant(Effect::InvertedControls, &mut lion, &mut powers, &mut lives),
            "…including the one that reaches the player's own hands"
        );
        assert!(
            powers.active(Effect::InvertedControls),
            "the inversion is on him as well, and it changes nothing else"
        );
    }
    /// The life counter is one authored digit — `hud_cyfryd`, the
    /// `cyfryd` strip asked for one value — so a reward stops at nine.
    /// At nine it is refused exactly as a balloon at full energy is
    /// refused, which sends the box on to what it CAN give rather than
    /// wasting the box (the user, 2026-11-30: "verify that counter of
    /// lifes is caped at 9, if not fix it").
    #[test]
    fn the_lives_the_interface_counts_stop_at_nine() {
        let mut lives = START_LIVES;
        let mut powers = Powers::default();
        let mut lion = Lion::new(300.0, 500.0);
        for count in START_LIVES..MAX_LIVES {
            assert!(
                grant(Effect::ExtraLife, &mut lion, &mut powers, &mut lives),
                "a life is his to take while the digit can show it: {count}"
            );
        }
        assert_eq!(lives, MAX_LIVES, "the counter fills its one digit");
        assert!(
            !grant(Effect::ExtraLife, &mut lion, &mut powers, &mut lives),
            "at nine the offer is refused, not wasted"
        );
        assert_eq!(lives, MAX_LIVES, "it never reaches a second glyph");
        // The cap is on the counter, not on the reward: one spent and
        // the box's offer is good again.
        lives -= 1;
        assert!(
            grant(Effect::ExtraLife, &mut lion, &mut powers, &mut lives),
            "at eight a life is his to take again"
        );
        assert_eq!(lives, MAX_LIVES, "and it fills the digit back up");
    }
    /// The whole of the inversion is one answer, given once, to the
    /// question "which way are his keys pointing". Everything else the
    /// player asks with is left exactly as it was pressed: a jump, a
    /// swing, a throw, the tool key he holds, and the up and down that
    /// take him along the level's own ladders and ropes.
    #[test]
    fn the_inversion_turns_his_steer_and_leaves_his_verbs_alone() {
        let pressed = StepInput {
            dir: 1,
            push: 1,
            jump_pressed: true,
            jump_held: true,
            up: true,
            down: true,
            equip_pressed: true,
            use_pressed: true,
            throw_pressed: true,
            use_held: true,
        };
        let powers = Powers::default();
        let as_pressed = steer_input(&powers, pressed);
        assert_eq!(
            as_pressed, pressed,
            "as normal, the world takes the keys exactly as they were pressed"
        );

        let mut turned = Powers::default();
        turned.raise(Effect::InvertedControls);
        let turned = steer_input(&turned, pressed);
        assert_eq!(
            (turned.dir, turned.push),
            (-1, -1),
            "turned, he walks the other way and his aim turns with him"
        );
        assert_eq!(
            (
                turned.jump_pressed,
                turned.jump_held,
                turned.up,
                turned.down,
                turned.equip_pressed,
                turned.use_pressed,
                turned.throw_pressed,
                turned.use_held
            ),
            (true, true, true, true, true, true, true, true),
            "and every other key is answered where it was pressed: the verbs \
             he asks for and the ladders and ropes of the level itself"
        );
    }
    /// What a question-mark box holds is authored ON THE BOX: the four
    /// words the class's own property reader reads (`PowerUp`). ZARIA.01
    /// writes them under each of its two placements, in the same roster
    /// record that places the box at (680,450).
    #[test]
    fn the_two_boxes_carry_their_authored_powerup_records() {
        let m = zaria();
        let boxes = level_surprises(&m.objects, false);
        assert_eq!(boxes.len(), 2, "ZARIA.01 places two boxes");
        let authored: Vec<(i32, &str, i32, i32)> = boxes
            .iter()
            .map(|b| {
                let power = m.objects[b.src_index]
                    .power
                    .as_ref()
                    .expect("the level wrote its boxes");
                (power.sample, power.effects.as_str(), power.count, power.div)
            })
            .collect();
        assert_eq!(
            authored,
            vec![(19, "CCA", 1, 1), (19, "CAFG", 1, 1)],
            "one pick each, no divisor, and the letters the level chose"
        );
        assert_eq!(
            level_surprises(&m.objects, false)
                .iter()
                .map(|b| b.charges)
                .collect::<Vec<_>>(),
            vec![1, 1],
            "and the game gives a box exactly the picks its record authored"
        );
        // The difficulty word doubles them — `0x3e657: mov ebx,[obj+0xf2];
        // add ebx,ebx` — which is the instruction book's second box.
        assert_eq!(
            level_surprises(&m.objects, true)
                .iter()
                .map(|b| b.charges)
                .collect::<Vec<_>>(),
            vec![2, 2],
            "the word doubles every box, as the original's reader does"
        );
        // And the pop a pick costs the box is the level's own `time=`
        // word, written on the box's `A_WAIT` state.
        for b in level_surprises(&m.objects, false) {
            assert!(
                (box_pop_seconds(&m.objects, b.src_index) - 0.35).abs() < 1e-6,
                "the box at ({:.0},{:.0}) pops for its own 350 ms",
                b.x,
                b.y
            );
        }
    }
    /// The cooked data is only half of it: nothing in the shipped levels
    /// says what those letters ARE, so what a box may hand over stays
    /// the instruction book's list (`powerups`), read off what the
    /// level's roster supports and not off the letters.
    #[test]
    fn the_authored_letters_are_carried_and_not_yet_believed() {
        let m = zaria();
        let letters: Vec<&str> = level_surprises(&m.objects, false)
            .iter()
            .map(|b| {
                m.objects[b.src_index]
                    .power
                    .as_ref()
                    .expect("the level wrote its boxes")
                    .effects
                    .as_str()
            })
            .collect();
        assert_eq!(
            letters,
            vec!["CCA", "CAFG"],
            "what each box may pick, as the level wrote it"
        );
        assert_eq!(
            power_effects(&m.objects),
            Effect::pool(false),
            "and the pool a box here draws from is the book's list, which is \
             what this level's roster supports — those six letters are carried \
             and not interpreted"
        );
    }
}
