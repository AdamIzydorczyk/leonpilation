//! Per-tick creature physics, aggro notice, attack gesture, and locomotion.

use crate::creatures::{Creature, EAGLE_LEVEL_AT, EAGLE_SWOOP_SLOPE, LionStance, Phase, lion_aim};
use crate::lion::{Facing, MAX_FALL, STEP_TOL, approach};
use crate::terrain::Terrain;

impl Creature {
    /// One fixed physics tick, same cadence and terrain laws as the
    /// lion (`physics-tuning`: only ever called with the fixed dt).
    /// `stance` says how the lion's body is committed this tick — on his
    /// feet, off the ground with a hand on a rung, or in his arc. What
    /// each case is worth to an animal is the law in `gesture_is_asked`.
    // One animal's physics tick: aggro, walk, strike window, bite,
    // immunity and the end, all on the same clock and the same terrain
    // laws as the lion (docs/gameplay-mechanics.md, "Animals — the strike
    // window, the bite, the immunity, the aggro, the end"). The tick is
    // the parts in that order; each part is the law it names.
    pub fn step(&mut self, dt: f32, terrain: &Terrain, lion: (f32, f32), stance: LionStance, world_height: f32) {
        self.return_to_post(world_height);
        self.run_clocks(dt);

        // The bird whose own record writes a fight runs that machine
        // and nothing else — the record's states carry his body, his
        // physics and his endings, so there is no patrol, no notice and
        // no gesture of the walking class to run beside him.
        if self.step_fight(dt, lion) {
            return;
        }

        // Notice: the authored `scope=` box — and, for an animal the
        // level gave a thrown body to, the lion on the far side of a
        // clear line (see `noticed_the_lion`, ENGINE LAW).
        let noticed = self.noticed_the_lion(lion, terrain);
        self.run_attack_gesture(dt, terrain, lion, stance, noticed);

        // What the animal SOUNDS like is its state's own word, asked at
        // the state's own row, on the clock that state's art plays at
        // (see `sound_of_the_running_state`).
        self.sound_of_the_running_state();

        // The corridor pass that never wears its `A_ATAK` still has the
        // sound that state records, and the owner asked to hear it
        // (`sound_of_the_pass`, the owner's word of 2026-12-16).
        self.sound_of_the_pass(lion);

        // And the words the SAME rows write to the game — the level
        // signalling from inside the animation (see
        // `words_of_the_running_state`); the caller answers them by name.
        self.words_of_the_running_state();

        // Intent and travel along the authored bounds (see
        // `walk_the_authored_path`), then the fall the script's `G`
        // asks for (see `fall_or_stand`).
        self.walk_the_authored_path(dt, lion, noticed);
        self.fall_or_stand(dt, terrain);
    }

    /// A creature that fell into a pit returns to its post — a body
    /// that is already dying has no post, and is left to fall away
    /// (`left_the_level`).
    fn return_to_post(&mut self, world_height: f32) {
        if self.phase == Phase::Alive && self.foot_line > world_height + self.props.pit_respawn_margin {
            self.centre = self.spawn.0;
            self.foot_line = self.spawn.1;
            self.speed_across = 0.0;
            self.speed_down = 0.0;
            self.grounding = None;
        }
    }

    /// The creature's own clocks, all on the tick. The window a landed
    /// blow armed falls on the same wall clock the reaction's art plays
    /// at: the blink and the immunity are one window and end with the
    /// animation (see `blinking`). Hit and dying are the creature's own
    /// authored states, run on the same row clock their art plays at;
    /// they own the body for their length — no patrol, no notice, no
    /// new attack.
    fn run_clocks(&mut self, dt: f32) {
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.hit_cd = (self.hit_cd - dt).max(0.0);
        if self.phase != Phase::Alive {
            self.phase_seconds -= dt;
            if self.phase == Phase::Hit && self.phase_seconds <= 0.0 {
                self.phase = Phase::Alive;
            }
        }
    }

    /// Does this animal notice the lion: the authored `scope=` box —
    /// and, for an animal the level gave a thrown body to, the lion on
    /// the far side of a clear line. ENGINE LAW, and the level is why:
    /// both its birds stand on a ledge that runs OVER the path below
    /// them, so a lion walking that path under the ledge is something a
    /// bird on the ledge has no way to answer — not with its body, not
    /// with what it carries — and an animal that can only watch him walk
    /// by is not aggro, it is scenery. The line is asked of a thrower
    /// only: `scope=` remains the whole answer for an animal whose
    /// weapon is its body, which is what the authored rows are for.
    /// What the box decides is BOTH things the level's animals do with
    /// what they see — walking toward it (`walk_the_authored_path`) and
    /// committing to the gesture (`run_attack_gesture`, the notice-range
    /// ask): one answer for one box, so an animal never watches at a
    /// range it will not answer.
    pub(super) fn noticed_the_lion(&self, lion: (f32, f32), terrain: &Terrain) -> bool {
        self.scope.0 > 0.0
            && (lion.0 - self.centre).abs() < self.scope.0
            && (lion.1 - self.foot_line).abs() < self.scope.1
            && (!self.ammo || !terrain.line_crosses_ground(self.throwing_hand(), lion_aim(lion)))
    }

    /// What asks this animal's attack gesture, its three ranges in one
    /// named part: its own body, its throw, or the notice range its own
    /// record writes along the ground it shares with the lion.
    ///
    /// THE NOTICE-RANGE ASK is the third of those (the user,
    /// 2026-12-04: "sep should attack when lion is on same platform,
    /// like on zaria 1"; "snake not attacking lion on ground").
    /// `scope=` is what an animal CHASES (see the note on
    /// `noticed_the_lion`), and the animals whose records write
    /// `F=0,0 T=0,0` — the still sentries, SNAKE.MOV among them — can
    /// never close a distance themselves, so read as only a head-turn
    /// that box leaves a sentry which claims to see 100 px biting
    /// nothing but what walks into its body. Playability outranks the
    /// literal reading: the notice box asks the gesture, for an animal
    /// whose weapon is its body and along the ground it shares with him
    /// — `notice_range_covers` keeps the ask inside the heights where a
    /// blow of its own could land. WHAT THE BLOW REACHES is untouched:
    /// the box it is measured in is still `attack_box`, so a gesture
    /// begun at the edge of the notice range is a wind-up the player can
    /// walk out of, and the bite lands where he walks in. A thrower
    /// keeps its own wider law (a clear line and a lion who STANDS at
    /// the end of it, `throw_reach_covers`), which already reaches
    /// further than any `scope=` in this game.
    ///
    /// And a lion HANGING FROM A RUNG is nothing to attack (the user,
    /// 2026-12-04: "sep attacking when lion is on ladder but
    /// shouldnt"). `Lion` keeps no `grounding` and no footing while a
    /// hand is on a rung: he holds himself off the level's ground, out
    /// of the band its walkers and sentries were written for, and no
    /// record gives an animal a word for striking a body up there. So
    /// the stance ask refuses this one case and ONLY this one: a lion on
    /// his feet and a lion in his jump arc are answered exactly as they
    /// have been since the strike window was written — `throw_reach_
    /// covers` keeps its own standing law and a bite still answers a
    /// body in the air, both of which are this engine's settled play
    /// (docs/gameplay-mechanics.md, and the 2026-11-30 word on the
    /// throw). Widening it further would quietly make a jump an escape
    /// from every animal in the game, and no report asked for that.
    ///
    /// The ask is what is refused, never a blow already under way: a
    /// running gesture is still measured in its own strike window
    /// against the lion's picture box, so an animal that began before he
    /// reached for the rung still lands it.
    fn gesture_is_asked(&self, terrain: &Terrain, lion: (f32, f32), stance: LionStance, noticed: bool) -> bool {
        !matches!(stance, LionStance::Hanging)
            && (self.reach_covers(lion)
                || self.throw_reach_covers(terrain, lion, stance)
                || (noticed && !self.ammo && self.notice_range_covers(lion)))
    }

    /// The attack gesture on the tick: a running one holds the aim it
    /// began with and spends itself, and a new one opens on the animal's
    /// own reach or on the range its own record says it watches (see the
    /// notice-law clause below). WHERE an animal's attack IS its bite: the
    /// first tick of the `ATC_ON`…`ATC_OFF` window its own record arms,
    /// opened no earlier than the row its art reaches on — and not the
    /// wind-up that leads to it. This is the window damage is spent
    /// inside, and the lion's blade is taken at the same point
    /// (`Lion::fight_hit_open`).
    fn run_attack_gesture(&mut self, dt: f32, terrain: &Terrain, lion: (f32, f32), stance: LionStance, noticed: bool) {
        if self.attacking {
            // The aim a gesture was begun with is the aim it is let go
            // with — a throw included. It was the law for a bite (the
            // rows of a BITE hold the aim they started with: a body
            // cannot turn mid-swing) and it is the law for a throw now,
            // because a player who saw the wind-up begin is playing that
            // gesture, not one whose target is chosen when the hand
            // opens: the aim is taken when the attack STARTS, and the
            // lion's chance is the flight (the user, 2026-11-30:
            // "targeting for distance attack should be done on begining
            // of animation, not same way like mlee attacks"). Nothing
            // here re-aims: while the state runs `dir` is 0, so no other
            // law turns this animal either.
            self.attack_timer -= dt;
            if self.attack_timer <= 0.0 {
                // (The orzel's hunt re-asked these rows down its dive
                // until the twenty-fifth word's sheets settled the
                // picture: its animation is TWO PHASES of `A_RUN` and
                // `A_RUN1`, never `A_ATAK`. No cycle clause here now —
                // a gesture ends at its rows, for every animal.)
                self.attacking = false;
                self.cooldown = self.props.attack_cooldown;
                // A blow that landed DURING this gesture was paid for when
                // it landed and left its reaction waiting (`hit_by_lion`,
                // 2026-12-05). The gesture is done: now the animal plays
                // the reaction its record named, at the rows it wrote.
                if let Some(blow) = self.pending_hit.take() {
                    self.begin_reel(blow);
                }
            }
        } else if self.phase == Phase::Alive
            && self.atk_anim.is_some()
            && self.cooldown <= 0.0
            // THE EAGLE'S ANIMATION IS ITS PASS, not a body ask: the
            // twenty-fifth word's two phases — the angled `A_RUN` of
            // the diagonal, the straight `A_RUN1` of the level — wear
            // no `A_ATAK`. The notice ask below would open one mid-air
            // — the 150 px `attack_dist=` every member of `ptaki.des`
            // writes reaches the balloon long before the levelled pass
            // crosses it — and that mid-air stand WAS the strange
            // behaviour the twenty-first word reported.
            && !(self.eagle_hunt || self.corridor_patrol)
            && self.gesture_is_asked(terrain, lion, stance, noticed)
        {
            // An attack is aimed at the creature it attacks. ENGINE LAW:
            // the ask and the blow are two ranges — `scope=` can open a
            // gesture at a body the blow cannot touch, and a body inside
            // the blow may be outside the notice box, so an animal can
            // strike at
            // a lion it has not noticed, and then it would play its rows
            // the way it happened to be walking, away from the blow it is
            // landing. So the first row of its own attack state turns it
            // to face the lion, and the rows hold that aim: while the
            // state runs `dir` is 0, so nothing else turns it again. This
            // is the same answer the engine already gives the catapult:
            // `Lion::launch` turns him toward what throws him.
            self.facing = if lion.0 < self.centre { Facing::Left } else { Facing::Right };
            // What the gesture is aimed with: its own body when the lion
            // stands where the body reaches, the thing it carries when he
            // does not. One throw per gesture, and the throw is asked of
            // only an attack aimed away from the body — the animal a lion
            // is standing next to bites him, it does not throw at him.
            let (from, to) = self.strike_bounds();
            // THE BLOW HAS TO REACH HIM: was there anything to reach? The
            // same two points the reach ask uses, against the picture the
            // blow is asked in. Where his body already stands in that
            // picture, the meeting is a body — and in his water every
            // living animal's body already holds him, so the rows this
            // animal goes on to play are the warning and not a second
            // payment (`docs/gameplay-mechanics.md` §Animals; `combat`'s
            // bite loop is what refuses the price, and it refuses it only
            // where the hold runs).
            self.bite_is_a_reach = !self.picture_holds_him(lion);
            self.attacking = true;
            // A new attack may ask its call once — at its own strike, which
            // this second opens fresh ([`Creature::call_to_ask`]).
            self.call_asked_this_attack = false;
            // A new attack is a new blow asked: whatever the last one
            // did to the lion is spent with it, and this gesture's
            // budget starts open because its count is new (see
            // `lion_bitten`).
            self.gesture += 1;
            self.attack_timer = self.attack_len;
            self.throwing = self.ammo && !self.reach_covers(lion);
            self.threw = false;
            self.aim_at = lion_aim(lion);
            log::debug!(
                "actor {} starts its attack at the lion {} px to its {}: \
                 {:.2} s of rows, its bite out at {:.2}..{:.2} ({}){}{}",
                self.src_index,
                (lion.0 - self.centre).abs().round() as i32,
                if self.facing == Facing::Left { "left" } else { "right" },
                self.attack_len,
                from,
                to,
                if self.strike_at.is_some() {
                    "its own ATC_ON…ATC_OFF rows, opened on the row its \
                     art reaches on"
                } else {
                    "no rows armed: this engine's shape of a strike"
                },
                if self.throwing { ", and the body it carries goes with it" } else { "" },
                if self.bite_is_a_reach {
                    ""
                } else {
                    ", and his body already stands in its picture: this gesture has nothing to reach"
                }
            );
        }
    }

    /// Ask the running state's own sound row, once. The word is the
    /// state's own, asked at the state's own row, on the clock that
    /// state's art plays at — with ONE exception: an ATTACK word written
    /// before its own `ATC_ON` is caught up to that row
    /// (`ask_at_strike`), so the hiss rides the blow, not the wind-up.
    /// That is the ear's ruling of 2026-11-30 — `PAJAKZ.MOV`'s word on
    /// its first row with the bite armed at row 6 reads as a desync,
    /// and playability outranks the record. Hurt and death are
    /// reactions, and they are heard exactly where written: `NOS.MOV`'s
    /// bellows on the first row of `[A_DOSTAL]` IS the tick the blow
    /// lands.
    fn sound_of_the_running_state(&mut self) {
        let state = self.owned_state_running();
        if state != self.asked_state {
            self.asked_state = state;
            self.asked_done = false;
        }
        if !self.asked_done {
            let ask = match state {
                2 => self.ask_death,
                1 => self.ask_hurt,
                0 => self.ask_attack,
                _ => None,
            };
            // Where in the running state this tick is: the state's length
            // less the time it has left, the same clock `current_anim`
            // draws these rows on.
            let elapsed = self.elapsed_in_state(state);
            if let Some((row, _)) = ask.filter(|(_, at)| elapsed >= *at) {
                self.asked = Some(row);
                self.asked_done = true;
            }
        }
    }

    /// THE SOUND OF A PASS THAT WEARS NO ATTACK STATE. A corridor
    /// sawfish's crossing is never interrupted by a gesture — nothing
    /// turns it aside, the lion included (`walk_the_authored_path`) —
    /// so the `A_ATAK` rows that carry its record's attack sound never
    /// run, and the crossing that meets the lion (and prices him, the
    /// school law of 2026-12-14) is silent. CITED, NOT DROPPED: the
    /// sound stands at the record's `A_ATAK` row, and the row's clock
    /// belongs to an art this pass never plays; the owner asked for
    /// exactly this sound at the attack (2026-12-16, docs/JOURNAL.md),
    /// so the sound is asked at the crossing's own strike — the first
    /// tick its reach covers the lion, the same ask `run_attack_-
    /// gesture` would make — once per pass, re-armed when the pass
    /// lets him go. What does NOT change:
    /// the pass keeps running, and the state's rows, art and any
    /// GEN words stay unplayed.
    fn sound_of_the_pass(&mut self, lion: (f32, f32)) {
        if !self.corridor_patrol || self.phase != Phase::Alive {
            return;
        }
        if !self.reach_covers(lion) {
            self.pass_sound_asked = false;
            return;
        }
        if !self.pass_sound_asked {
            if let Some((row, _)) = self.ask_attack {
                self.asked = Some(row);
            }
            self.pass_sound_asked = true;
        }
    }

    /// Which of the states this engine owns a clock for is running: 0 =
    /// its attack, 1 = its hurt, 2 = its dying, nothing else. Both asks
    /// of a running state — the sound it says it makes and the `GEN`
    /// words its rows write — are read on this one slot and its clock, so
    /// the two can never fall out of step with each other or with the art.
    pub(super) fn owned_state_running(&self) -> u8 {
        match self.phase {
            Phase::Dying => 2,
            Phase::Hit => 1,
            _ if self.attacking => 0,
            _ => u8::MAX,
        }
    }

    /// Seconds into the state on that slot, counted the same way
    /// `current_anim` draws these rows: the state's length less the time
    /// it has left.
    pub(super) fn elapsed_in_state(&self, state: u8) -> f32 {
        match state {
            2 => self.dead_len - self.phase_seconds,
            1 => self.hit_len - self.phase_seconds,
            0 => self.attack_len - self.attack_timer,
            _ => 0.0,
        }
    }

    /// The `GEN …` words of the running state, asked at the rows their
    /// record writes them on: the level signalling the game from inside an
    /// animal's animation. ZARIA.02's crocodile is the record that names
    /// them — `[A_DEAD]` writes `GEN AC_SHOW_CROWN` on its FIRST row and
    /// `GEN AC_XCHG_LEVEL` on its last — which is why the crown is asked
    /// for before its dying art has run a row and the level's ending after
    /// the long hold that follows it (asked 2026-12-05: "after defeat
    /// crocodile should appears crown on the screen with first recovered
    /// part before start animation"). ENGINE LAW, and the one rule is the
    /// row: a word is asked where its record puts it, and what the word
    /// MEANS belongs to the caller, which answers each by name
    /// (`combat::step_fight`). `death_asks_level_change` stays the fact
    /// that this animal's death carries the level-ending word, which the
    /// path that takes a body out of the level still asks.
    fn words_of_the_running_state(&mut self) {
        let state = self.owned_state_running();
        if state != self.asked_words_state {
            self.asked_words_state = state;
            self.asked_words_count = 0;
        }
        let asks: &[(f32, String)] = match state {
            2 => &self.words_death,
            1 => &self.words_hurt,
            0 => &self.words_attack,
            _ => &[],
        };
        let elapsed = self.elapsed_in_state(state);
        // Row order, and each row exactly once: the count only moves
        // forward, so a state that was skipped (a key-skipped cut) or a
        // clock that went back never asks a word twice.
        while let Some((at, word)) = asks.get(self.asked_words_count) {
            if elapsed < *at {
                break;
            }
            self.asked_words.push(word.clone());
            self.asked_words_count += 1;
        }
    }

    /// The words this animal's running state asked for on this tick —
    /// taken once by the caller, exactly as `just_asked` takes its sound.
    pub fn just_asked_words(&mut self) -> Vec<String> {
        std::mem::take(&mut self.asked_words)
    }

    /// The walk law for the tick. Intent: stand while attacking, chase
    /// the lion once noticed (authored `scope=`), otherwise patrol the
    /// authored bounds. Spot-loop swimmers hold their post: the leap
    /// lives in the frames, not in travel. An animal whose script
    /// writes no sideways `F=`/`T=` has no intent to reach — it stands
    /// at its post and answers only what comes into its window (the
    /// still sentry: SNAKE.MOV, `F=0,0 T=0,0`).
    fn walk_the_authored_path(&mut self, dt: f32, lion: (f32, f32), noticed: bool) {
        // The still animal has no intent to reach: no edge rules, no
        // patrol, nothing that turns it while it stands — only the
        // head-turn the notice law already gives it, and the aim the
        // gesture takes when it opens. A bird the level set on its
        // stone answers this same way: it sits, and it answers only
        // what comes into its window (the tenth word, 2026-12-07: the
        // boss "should sit on stone"; see `sit_his_stone`).
        let still = self.cap == 0.0 || self.perched_on_stone;
        let mut dir = if self.swimmer || still { 0.0 } else { self.dir };
        if self.eagle_hunt {
            // THE ORZEL'S HUNT. It never turns: like every bird of this
            // sky it comes west at the oncoming balloon, and what makes it
            // the eagle is the LINE it flies — in at the picture's
            // BOTTOM-right corner (always, the twenty-fifth word), UP a
            // diagonal to the balloon's line, and level from there
            // ("should attack at an angle and then fly horizontally to
            // the left", the user, 2026-12-07). The stream places the
            // bird at its corner when its wait runs out (the twenty-second
            // word — never a bird standing at the edge while it waits);
            // the diagonal is walked here, on the
            // bird's own capped drive split across both axes; the level-
            // off opens as the pass CROSSES the balloon's line, and the
            // picture turns with it — angled art on the diagonal,
            // straight art from the level (the twenty-fifth word's two
            // phases, above the hunt branch).
            dir = -1.0;
        } else if self.oneway_west || self.corridor_patrol {
            // STAGE ONE OF THE SKY (the user, 2026-12-07): the
            // generator's birds do not turn at the ends of their strip —
            // they cross it, west into the oncoming balloon, and out of
            // the picture's left edge. Where the next pass starts is the
            // stream's, not the walk's (`keep_the_flock_in_the_view`).
            // The strip itself is the player's view, not the authored
            // `x_start`/`x_end` box: the flow re-points it every tick.
            // A CORRIDOR SAWFISH CROSSES THE SAME WAY (the owner's
            // ruling of 2026-12-15, docs/JOURNAL.md): it runs the
            // corridor's line west at its
            // stream's speed, and where and when the next pass starts is
            // the stream's too — nothing turns it aside, the lion
            // included, because the fast pass across the picture is
            // itself the asked picture.
            dir = -1.0;
        } else if !self.swimmer && !still && self.centre <= self.bounds.0 {
            dir = 1.0;
        } else if !self.swimmer && !still && self.centre >= self.bounds.1 {
            dir = -1.0;
        }
        if self.attacking || self.phase != Phase::Alive {
            // Every animal stands through its own attack rows. The
            // orzel's hunt wears no attack rows at all — its picture
            // is the two locomotion phases (the twenty-fifth word),
            // and no bird on it is ever mid-gesture — so there is no
            // diving bird to exempt here any more.
            dir = 0.0;
        } else if noticed && !self.oneway_west {
            // Notice turns a patrol toward the lion. It does NOT turn a
            // generator's bird: its flow is the point of the sky stage —
            // it comes at the balloon from ahead, and turning east the
            // moment the balloon came into its scope would send it away
            // (the user, 2026-12-07: birds fly against the player).
            dir = (lion.0 - self.centre).signum();
        }
        if dir != 0.0 {
            self.dir = dir;
            self.facing = if dir < 0.0 { Facing::Left } else { Facing::Right };
        }
        // Authored acceleration toward the capped intent speed.
        let prev_centre = self.centre;
        // A REVERSAL IS A REVERSAL, NOT A BRAKE (the user, 2026-12-05,
        // at the ZARIA.02 parrot: "parrot when rotating left and right
        // stuck for moment"). The bounds rule above flips the intent;
        // `approach` then spent the animal's whole speed going back
        // through zero — at the parrot's `F=120 T=40` that is 0.33 s of
        // near-zero travel at each end of its strip, and because a
        // flying `A_RUN` is a BY_X state its wings are fed by distance
        // travelled, the picture holds still with the body: the stall
        // that was reported. No record brakes a patrol: `F=` is what
        // starts a body from its rest, and the flip at `bounds=` is the
        // walk, not a stop. So an intent that points the other way than
        // the body is going mirrors the speed instead of braking it, and
        // the authored `F=` still governs from there. One rule for every
        // walker and flyer that turns — the rhino at `F=180` gets the
        // same 0.22 s of hang removed.
        if dir != 0.0 && dir * self.speed_across < 0.0 {
            self.speed_across = -self.speed_across;
        }
        self.speed_across = approach(self.speed_across, dir * self.cap, self.accel * dt);
        if self.eagle_hunt {
            // The other half of the swoop: the same capped drive UP,
            // until the pass is level at the balloon's line. A flying
            // script states no vertical drive at all (`G=20,0`), so
            // nothing else in the engine would move this bird up or
            // down — the hunt's slope is asked here and nowhere else.
            // And the PICTURE wears the two phases the record's own
            // sheets name (the twenty-fifth word, 2026-12-08, its
            // sheets pasted: "The animation should have two phases:
            // first, a flight at an angle [gptak_ra_orzel2], then a
            // straight flight [gptak_ra_orzel1]"): the diagonal is
            // flown in `A_RUN` — the cook bakes that state onto
            // `gptak_ra_orzel2`, the angled-flight sheet — and the
            // walk turns the bird to its `A_RUN1` (`gptak_ra_orzel1`
            // frames 0..3, the straight flight) at the level-off. No
            // `A_ATAK` is asked on the pass: every hunt starts at the
            // picture's bottom (same word), so the slope never runs
            // down, and the beak-down rows draw on no part of it —
            // the twenty-first/twenty-third words' dive coupling is
            // superseded, and cited where the pass is drawn. The
            // level-off holds for the rest of the pass: one angle and
            // one exit per pass, not a chase of the balloon.
            if self.eagle_swooping && self.eagle_target_line.is_none() {
                // THE AIM IS TAKEN AT THE APPEARANCE, ONCE. This is the
                // first step of a pass whose bird has just shown at the
                // picture's corner (`keep_the_flock_in_the_view` cleared
                // the aim there), and the line it levels out at is the
                // balloon's line AT THAT FRAME — the hunt is a line
                // flown at what the player was shown, not a chase of the
                // balloon across the rest of the pass.
                self.eagle_target_line = Some(lion.1);
            }
            let to_line = self.eagle_target_line.unwrap_or(lion.1) - self.foot_line;
            if !self.eagle_swooping {
                self.speed_down = 0.0;
            } else if to_line.abs() <= EAGLE_LEVEL_AT {
                self.eagle_swooping = false;
                self.eagle_levelled = true;
                self.speed_down = 0.0;
            } else {
                let down = to_line.signum();
                self.speed_down = down * self.cap * EAGLE_SWOOP_SLOPE;
            }
            self.foot_line += self.speed_down * dt;
        }
        let next = self.centre + self.speed_across * dt;
        // The one-way bird holds its course to the strip's west end and
        // stops there for the one tick until the flow answers it — the
        // west end is off the picture's left edge by construction, and
        // the NEXT pass is the stream's to place (`keep_the_flock_in_the_
        // view`: wait, re-entry behind the right edge). No re-arm here:
        // a walk that re-armed its own next pass was a placement looping
        // on a beat, which is what the user's eighth word refused.
        self.centre = next.clamp(self.bounds.0, self.bounds.1);
        self.moved += (self.centre - prev_centre).abs();
        self.swim_after_the_lion(dt, lion, noticed);
    }

    /// THE WATER'S HUNT IS VERTICAL TOO (the owner's ruling of
    /// 2026-12-15, docs/JOURNAL.md, at ENA.03: the first stretch's
    /// fish swim toward the lion including up and down over a short
    /// range and return to their standard patrol when the aggro is
    /// lost). Their records write the pictures — `A_RUN_UP` and
    /// `A_RUN_DN`, with row physics that cap the vertical at 30…40
    /// px/s — but no state that walks them: no row writes a `G` the
    /// walk's fall would read, and the fall's law stands every G=0
    /// script at its height (the flying shape, `fall_or_stand`). So
    /// the vertical drive belongs here, beside the horizontal one the
    /// notice branch already turns: aim the lion's line while he is
    /// noticed, aim the line the record placed the animal at when he
    /// is not, and the notice is recomputed every tick, so the walk
    /// back IS the return to standard patrol. The `A_RUN_UP`/
    /// `A_RUN_DN` caps are the records' own numbers (`PREDATOR_SWIM_-
    /// CAP`); the drive uses the animal's authored `F=` — the same
    /// push its patrol answers to; the short range is the line's
    /// own leash, `PREDATOR_VERTICAL_PX`. Closed (cap 0) to every
    /// animal whose record writes no vertical swim states.
    fn swim_after_the_lion(&mut self, dt: f32, lion: (f32, f32), noticed: bool) {
        if self.swim_cap <= 0.0 || self.phase != Phase::Alive || self.attacking {
            return;
        }
        let line = if noticed { lion.1 } else { self.spawn.1 };
        let off = line - self.foot_line;
        let want = if off.abs() <= 4.0 { 0.0 } else { off.signum() * self.swim_cap };
        self.speed_down = approach(self.speed_down, want, self.accel * dt);
        self.foot_line = (self.foot_line + self.speed_down * dt)
            .clamp(self.spawn.1 - self.swim_leash, self.spawn.1 + self.swim_leash);
    }

    /// Vertical: only for creatures the script grounds (a CHECK_LN
    /// walking state carries G>0; a G=0 script keeps its height — the
    /// flying shape, PARROT.MOV). A dying body obeys the `G` its own
    /// `A_DEAD` writes, not the one its walk does (`SEP.MOV`: `G=0,70`
    /// against the 100 of `A_RUN`).
    fn fall_or_stand(&mut self, dt: f32, terrain: &Terrain) {
        let gravity =
            if self.phase == Phase::Dying && self.dead_gravity > 0.0 { self.dead_gravity } else { self.gravity };
        if gravity > 0.0 {
            // No `T` limit here: the y side of a state's `T` belongs to
            // its hop, and a dying body's parachute is the ART
            // (`sep_death`'s frames ARE the bird hanging under one), not a
            // speed the engine invents for the fall.
            self.speed_down = (self.speed_down + gravity * dt).min(MAX_FALL);
            let prev_foot_line = self.foot_line;
            if self.grounding.is_some() {
                match terrain.support(self.centre, prev_foot_line, STEP_TOL) {
                    Some((surface, surface_line)) => {
                        self.grounding = Some(surface);
                        self.foot_line = surface_line;
                        self.speed_down = 0.0;
                    }
                    None => self.grounding = None,
                }
            }
            if self.grounding.is_none() {
                self.foot_line += self.speed_down * dt;
                let landed = if self.speed_down > 0.0 {
                    terrain.surface_below_ignoring(self.centre, prev_foot_line - 0.01, self.foot_line, self.left_ground)
                } else {
                    None
                };
                if let Some((surface, surface_line)) = landed {
                    self.foot_line = surface_line;
                    self.speed_down = 0.0;
                    self.grounding = Some(surface);
                }
            }
        }
    }

    /// The state it is IN right now — the one its picture comes from,
    /// and the one the body law asks its SOLID word of, because the
    /// original's solidity follows the CURRENT state of the object
    /// (`ll_level.c::FUN_00053ae0`).
    pub fn active_anim(&self) -> usize {
        match self.phase {
            Phase::Dying => self.dead_anim.unwrap_or(self.run_anim),
            Phase::Hit => self.hit_anim.unwrap_or(self.run_anim),
            // His own machine's state draws while the fight runs — the
            // picture and the physics are always the same rows.
            Phase::Alive if self.running_fight.is_some() => {
                self.running_fight.as_ref().map_or(self.run_anim, |fight| fight.state)
            }
            // THE LEVELLED PHASE OF THE ORZEL'S HUNT draws its SECOND
            // locomotion state — the straight flight `gptak_ra_orzel1`
            // of the twenty-fifth word's second phase. The diagonal
            // before it wears `A_RUN` (`gptak_ra_orzel2`, the angled
            // art), the arm below; no `A_ATAK` is asked on the pass.
            Phase::Alive if self.eagle_hunt && self.eagle_levelled => self.run1_anim.unwrap_or(self.run_anim),
            Phase::Alive if self.attacking => self.atk_anim.unwrap_or(self.run_anim),
            // THE HUNT WEARS THE RECORD'S OWN VERTICAL ROWS — a fish
            // closing on the lion or walking back to its line shows the
            // `A_RUN_UP`/`A_RUN_DN` sheets its record writes for that
            // (the owner's ruling of 2026-12-15, docs/JOURNAL.md); the
            // sign of its own vertical
            // speed is the whole test, and a levelled fish — every
            // animal that writes no such state — wears its walk as ever.
            Phase::Alive if self.speed_down < -2.0 => self.run_up_anim.unwrap_or(self.run_anim),
            Phase::Alive if self.speed_down > 2.0 => self.run_dn_anim.unwrap_or(self.run_anim),
            Phase::Alive => self.run_anim,
        }
    }
}

/// How the lion's body is committed this tick — on his feet, off the
/// ground with a hand on a rung, or in his arc — as ONE value, because
/// the two unsupported cases are different questions to an animal and a
/// bare `grounded` flag conflated them (`creatures::LionStance`,
/// `Creature::gesture_is_asked`). The order is the lion's own: a grip
/// owns the tick (`Lion::step_climb` returns before any footing is
/// read), so it is asked first.
use std::collections::BTreeMap;

use ll_format::manifest::{Manifest, PlacedObject};

use crate::attached_pictures;
use crate::creatures::classify::kind_of;
use crate::thrown::{ThrowRecord, Thrown};
use crate::tunables::Tunables;

pub(crate) fn lion_stance(lion: &crate::lion::Lion) -> crate::creatures::LionStance {
    if lion.gripping() {
        crate::creatures::LionStance::Hanging
    } else if lion.grounded() {
        crate::creatures::LionStance::Standing
    } else {
        crate::creatures::LionStance::Airborne
    }
}

/// One physics tick of everything in the air: the body flies under its
/// own record's launch, reaches an animal once (the same one-hit-per-id
/// law one machete blow uses, with the blow's force — it is his throw,
/// and it must reach what his arm reaches), and is spent by the meeting:
/// the reference's answer entry for `POCISK` ends by SPENDING the object.
/// Anything the air gives up is taken out here, smoke included.
/// What the animals that carry one let go of, at the row their own
/// reach opens on: the body is the record their own placement named —
/// its art, its smoke, its class — and what it costs the lion is the
/// animal's authored `damage=`, the same number its bite carries. The
/// animal's facing already answers which way: `Creature::step` turns it
/// toward the lion its attack is aimed at.
pub(crate) fn step_animal_throws(
    creatures: &mut [Creature],
    ammo: &BTreeMap<usize, ThrowRecord>,
    thrown: &mut Vec<Thrown>,
    next_id: &mut u32,
    objects: &[PlacedObject],
    view_left: f32,
    props: Tunables,
) {
    for creature in creatures.iter_mut() {
        if !creature.in_the_picture(view_left) {
            continue; // the level's own bird, before its end stage
        }
        // Two ways a body leaves an animal: the gesture its own reach
        // opens on, and — for the one animal whose leaf writes a fight
        // of its own — letting go of it while a flight state runs, at
        // the rhythm `BOSS_BOMB_SECONDS` states (RAN.01's vulture has
        // no `A_ATAK` and no throw line at all: his record carries the
        // body and states its fall, and the word of 2026-12-07 asks
        // that he drop it on the lion below him).
        let let_go = creature.fight_bomb_due();
        if !let_go && !creature.throw_due() {
            continue;
        }
        let Some(record) = ammo.get(&creature.src_index) else {
            continue;
        };
        let (hand_across, hand_line) = if let_go { creature.fight_drop_point() } else { creature.throwing_hand() };
        let id = *next_id;
        *next_id += 1;
        let spec = crate::thrown::ThrowSpec {
            record,
            start: (hand_across, hand_line),
            facing: creature.facing,
            id,
            thrower: Some(creature.src_index),
            damage: creature.attack_damage(),
            props,
        };
        if let_go {
            thrown.push(Thrown::dropped(spec));
            log::info!(
                "the {} at ({:.0},{:.0}) lets go of the body its own record carries: a {} falls from it at \
                 ({hand_across:.0},{hand_line:.0}) under the force its own flight states, {} off the lion",
                kind_of(objects, creature.src_index),
                creature.centre,
                creature.foot_line,
                kind_of(objects, record.src_index),
                creature.attack_damage(),
            );
            continue;
        }
        thrown.push(Thrown::aimed_at(spec, creature.throw_aim()));
        let (aim_across, aim_line) = creature.throw_aim();
        log::info!(
            "the {} at ({:.0},{:.0}) throws what its own record carries: a {} leaves it at \
             ({hand_across:.0},{hand_line:.0}), aimed at ({aim_across:.0},{aim_line:.0}), {:.0} off the lion",
            kind_of(objects, creature.src_index),
            creature.centre,
            creature.foot_line,
            kind_of(objects, record.src_index),
            creature.attack_damage(),
        );
    }
}

/// What an animal leaves behind when it is ended on the spot: the
/// picture the level wrote inside it, placed where the animal fell and
/// facing as its own art was facing — the frame the picture takes the
/// place of. Both venues that end an animal owe the level this answer.
pub(crate) fn animal_left_behind(
    manifest: &Manifest,
    objects: &[PlacedObject],
    creature: &Creature,
    left_behind: &mut Vec<(usize, f32, f32, Facing)>,
) {
    for (picture_index, _) in attached_pictures(manifest, &objects[creature.src_index]) {
        if !left_behind.iter().any(|(other_index, ..)| *other_index == picture_index) {
            left_behind.push((picture_index, creature.centre, creature.foot_line, creature.facing));
            log::info!(
                "the {} leaves its picture at ({:.0},{:.0}), facing {:?}",
                kind_of(objects, creature.src_index),
                creature.centre,
                creature.foot_line,
                creature.facing
            );
        }
    }
}
