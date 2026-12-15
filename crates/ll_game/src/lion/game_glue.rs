//! Engine-side `Game` glue driving the lion from keyboard/script inputs.

use crate::combat::start_fight;
use crate::config::spawn_point;
use crate::entities::{start_chisel, start_wind};
use crate::gadgets::climb_zone;
use crate::items::ItemKind;
use crate::keymap::KeyAction;
use crate::level_build::world_size;
use crate::lion::{Action, ShotAxis, StepInput};
use crate::mechanics::{start_pry, water_this_tick};
use crate::playback::offered_climb_pace;
use crate::state::Game;
use crate::thrown::{Thrown, start_throw, throw_hand};

/// The lion's half of the fixed step, as `Game` methods:
/// the verbs the input asks him for, his body through the level, and
/// the fresh pose a spent life starts in. They sit at `Lion`'s side so
/// the feel laws above and the steps that obey them are read together.
impl Game {
    /// The window's key as the lion hears it: the walk keys' STATE,
    /// the jump's press-and-hold, and the three edge keys — the
    /// latches and held states the fixed step reads. What these
    /// intents DO lives here, at the verbs that consume them
    /// (here since 2026-12-01); the dispatch that routes a `KeyAction`
    /// stays with the state that owns the window, and `keymap` stays
    /// the table of what a key can mean. `down` is the key's live
    /// STATE, `fresh` the root's press edge (`down && !event.repeat`,
    /// auto-repeat is not a press — see `on_key`).
    // The arms keep the exact shape every `on_key` map dispatch gave
    // them: the STATE arms act on `down`, the edge arms on `fresh`.
    // The guard form would fold the two laws into one arm header.
    #[allow(clippy::collapsible_match)]
    pub(crate) fn lion_key(&mut self, action: KeyAction, down: bool, fresh: bool) {
        match action {
            // Walk and climb keys: the key's STATE is everything the
            // fixed step reads.
            KeyAction::MoveLeft => self.left_held = down,
            KeyAction::MoveRight => self.right_held = down,
            KeyAction::MoveUp => self.up_held = down,
            KeyAction::MoveDown => self.down_held = down,
            KeyAction::Jump => {
                self.jump_held = down;
                // Latch the press for the fixed step to consume: winit
                // delivers events between frames, physics runs in ticks
                // (`platformer` skill: record in Update, consume on tick).
                if down {
                    self.jump_latch = true;
                }
            }
            // The equipment cycle is an edge action (see
            // `KeyAction::Equip`): one switch per press.
            KeyAction::Equip => {
                if fresh {
                    self.equip_latch = true;
                }
            }
            // The tool key: a press edge, and the hand stays on the
            // key (see `KeyAction::Use` — the `K_FIRE` law).
            KeyAction::Use => {
                self.use_held = down;
                if fresh {
                    self.use_latch = true;
                }
            }
            // The throw key: a press only (see `KeyAction::Throw`).
            KeyAction::Throw => {
                if fresh {
                    self.throw_latch = true;
                }
            }
            _ => {}
        }
    }

    pub(crate) fn reset_lion(&mut self) {
        let (Some(lion), Some(level)) = (&mut self.world.lion, &self.world.level) else { return };
        let (spawn_centre, spawn_line) = spawn_point(&self.app.args, level);
        lion.respawn(spawn_centre, spawn_line);
    }

    /// The lion into the level: the climbable, the water and the
    /// chisel box offered first, then his own step, then the level's
    /// word for each state the step opened, then the shore the flow
    /// keeps out of reach. The equip edge is answered here too, since
    /// that is where `lion` is borrowed to take the tool out of his
    /// hand. (Asking terrain here and not in `step_verbs` matches how
    /// the old loop body was nested; `init` sets level, lion, terrain
    /// and camera together or the run never draws a frame, so the two
    /// guards are one condition in practice.)
    pub(crate) fn step_lion(&mut self, input: &StepInput) {
        let (Some(level), Some(lion), Some(terrain)) =
            (&self.world.level, &mut self.world.lion, &mut self.world.terrain)
        else {
            return;
        };
        let (world_width, _) = world_size(level);
        if input.equip_pressed {
            let before = self.world.inventory.selected();
            self.world.inventory.cycle_selected();
            if before.is_some() && before != self.world.inventory.selected() {
                // The tool out of his hand: the wind-up's other named
                // exit, `A_KAMIEN_PR(1)=!K_F3` / `A_KILOF_PR(1)=!K_F4`.
                // Whatever was in his hand, this key takes it away, so
                // the pose that was holding it out stops with it.
                lion.end_wind();
            }
            log::info!("equipment: {}", self.world.inventory.selected().map_or("none", ItemKind::label));
        }
        let from_centre = lion.centre;
        // The climbable is offered WITH the clock of the pose that
        // draws it: the climb then rises one pull per cycle of
        // those rows, so a hand keeps the grip it took
        // (`Lion::set_climb`, `lion::CLIMB_PULL_PX`).
        let zone = climb_zone(&self.world.gadgets, level, lion);
        // The climbable is offered WITH the pace it is taken at:
        // what the prop's own pose draws, never below the speed
        // this level's own data asks of a climb — its ladder
        // pose draws 31 px/s and that was called too slow, its
        // rope draws 59 and is left exactly there. The poses
        // keep their authored clocks in both cases
        // (`climb_pace_px_per_s` + `offered_climb_pace` →
        // `Lion::set_climb`).
        let pose =
            if zone.is_some_and(|zone| zone.rope) { &self.world.rope_timeline } else { &self.world.ladder_timeline };
        let pace = pose.as_ref().map_or(0.0, |tl| offered_climb_pace(&level.manifest, tl, &self.world.tunables));
        lion.set_climb(zone, pace);
        // The level's water, offered like a climbable is: the
        // lion's own states decide when he goes into it. Every
        // fall that still runs is part of that water this tick.
        lion.set_water(water_this_tick(self.world.water_box, &self.world.water, &self.world.falls));
        // And the level's place for the pickaxe, offered the same
        // way: the box decides when the lion's own state answers.
        lion.set_chisel(self.world.chisel_zone);
        // His own verbs, and the level's water: read as edges of
        // states the simulation already runs, so nothing here
        // decides whether a verb happened. Captured before the
        // step because the step is what changes them.
        let was = (lion.in_jump(), lion.diving(), lion.diving_out());
        lion.step(input, terrain, world_width);
        // And answered with the level's OWN word for each, which
        // is the row its sound list names: row 1 is `jump.wav`;
        // row 4 is `wpad.wav` — "fall in", the same word the
        // authored `A_WPAD` this state is made of; and row 25 is
        // `lewzwody.wav` = `lew` + `wody`, the lion in the water,
        // which is the state `A_WYJSCIE` (the way out) actually
        // is. That last row is also the one row of the list asked
        // for a LOWER rate than the rest (13 400 against 16 400):
        // the sound of him in the water is pitched down, and the
        // asked-rate law in `sound` is what makes that audible
        // rather than a number in a manifest.
        if !was.0 && lion.in_jump() {
            self.world.sound.play("jump.wav");
        }
        if !was.1 && lion.diving() {
            self.world.sound.play("wpad.wav");
        }
        if !was.2 && lion.diving_out() {
            self.world.sound.play("lewzwody.wav");
        }
        // …and the bolt a fire pose asked at its own row zero: the
        // body goes where the pose's name says, at the engine's
        // numbers (no record states the flight — `harpoon.rs` cites
        // the absence), and the sound is the pose's OWN row's ask,
        // the level's sample list at the index its header named.
        // The guard and the meets are answered by `step_bolts` with
        // the rest of what is in the air.
        if let Some(ask) = lion.take_shot_ask() {
            let id = self.world.shot_id;
            self.world.shot_id += 1;
            let bolt = crate::harpoon::Bolt::launch(lion, ask.axis, ask.muzzle, id, &self.world.tunables);
            let (from, at_line, _) = bolt.pose();
            self.world.bolts.push(bolt);
            if let Some(sample) = ask.sound_sample {
                self.world.sound.play_index(sample);
            } else {
                log::debug!("the pose asked a shot with no sound named: the level writes none");
            }
            log::info!(
                "the {} pose sends a bolt from ({:.0},{:.0})",
                match ask.axis {
                    ShotAxis::Across(_) => "tool-key",
                    ShotAxis::Up(_) => "up",
                    ShotAxis::Down(_) => "down",
                },
                // Where the BOLT starts, not where the body stands: the
                // launch stands at the leading edge of the pose's own
                // picture, and a line naming the lion here would hide
                // the one number this law is about.
                from,
                at_line
            );
        }
        // …and a sample one of his OWN states asked at one of its rows:
        // the level's list at the index its header named. His swim cycle
        // that draws the bubble trail is the record that names the
        // bubbles (`Lion::ask_his_cycles_row`, `SwimMedium::cycle_asks`);
        // the ask arrives already scoped to the art that owns it, and an
        // EVENT ask keeps one voice, the law this same block already
        // follows for the bolt above.
        if let Some(sample) = lion.take_row_sound_ask() {
            self.world.sound.play_index(sample);
        }
        // The pickaxe at the rock: once per PULL, not once per
        // press. `A_KILOF`'s rows loop (`GOTO_REL 3`) and every
        // pass of them is one pull at the rock — the state's own
        // log says "N px a pull" — and row 8 of the level's list
        // is `kilof.wav`, named for the class this level puts that
        // tool under (`KILOF`), 108 ms long: one chip. Playing it
        // at the press and nowhere else is what made a five-pull
        // climb sound like one tap. And it is asked at the BLOW,
        // not the pass opening: the state's `m` word row is the
        // row that commands the lift and draws the pickaxe fully
        // into the rock, and its art cycles the retained rows at
        // uniform steps — so that row, `ChiselPass::chop`, IS the
        // visible blow. Asked at the opening, the chip rang 0.8 s
        // before the picture hit the wall (2026-11-30).
        if lion.just_chopped() {
            self.world.sound.play("kilof.wav");
        }
        // Both water states end only at their own length
        // (`AC_BREAK_NEXT`), and the last one hands to `A_DRAP` —
        // the pose this engine already runs as the lion's ordinary
        // ground state, so the hand-back is the platformer taking
        // him again. Said out loud because it is where the level's
        // authored chain stops being the only thing running.
        if self.world.prev_diving_out && !lion.diving() {
            log::info!(
                "A_WYJSCIE ends after its {} rows: the lion is at ({:.0},{:.0}), {} px above the ground it can find",
                lion.dive_done(),
                lion.centre,
                lion.foot_line,
                terrain
                    .support(lion.centre, lion.foot_line, 12.0)
                    .map_or(-1.0, |(_, ground_line)| ground_line - lion.foot_line)
            );
        }
        self.world.prev_diving_out = lion.diving_out();
        // Running water keeps the shore out of reach: a step
        // into the flow is refused (a step out of it never is).
        if let Some(water) = &self.world.water
            && !water.allows_step(from_centre, lion.centre, lion.foot_line)
        {
            lion.centre = from_centre;
            lion.speed_across = 0.0;
        }
    }

    /// His verbs, answered in the level's own order: the use key
    /// (attack, then the rock, then a stone, then the tool held out),
    /// the throw key, and the boulder coming loose at its row.
    pub(crate) fn step_verbs(&mut self, input: &StepInput) {
        let (Some(level), Some(lion)) = (&self.world.level, &mut self.world.lion) else {
            return;
        };
        // The level's own machinery, last: it answers what the
        // lion did this tick. The use key starts the authored
        // stone gesture; the boulder comes loose at the row of
        // that gesture where its art has the stick bite.
        if input.use_pressed && self.world.pry_target.is_none() && !lion.chiselling() {
            // A weapon in hand answers first: his own attack state.
            // The pose is the one his script's raisers describe —
            // `A_FIGHT(1)=K_FIRE,K_F1` on the ground, `A_FIGHT_DOWN
            // (1)=…,K_DOWN,…` with Down held, `A_FIGHT_UP(1)=…,
            // K_GEN1,…` on air — and the hand is the weapon he holds.
            let fought =
                start_fight(lion, &self.world.fight, &self.world.inventory, input.down, &mut self.world.active_fight);
            if !fought {
                // The pickaxe into the rock is asked NEXT: where the
                // level's `KILOF_PL` box answers, that same key is
                // `A_KILOF` — his own state, raised by that box and
                // named for that tool (`A_KILOF(1)=K_FIRE,AC_KILOF,
                // K_F4`) — and not a gesture at a stone.
                if !start_chisel(lion, &mut self.world.inventory) {
                    let pry = self.world.pry_ticks;
                    self.world.pry_target = start_pry(
                        &self.world.boulders,
                        level,
                        lion,
                        &mut self.world.inventory,
                        pry,
                        &self.world.sound,
                        &self.world.tunables,
                    );
                    if self.world.pry_target.is_none() {
                        // Neither the rock nor a stone is here. His
                        // script's own second answer to this very
                        // press: the tool held out (`A_KAMIEN_PR`
                        // with the stick, `A_KILOF_PR` with the
                        // pickaxe) until the key is let go.
                        start_wind(lion, &self.world.wind_ups, &self.world.inventory);
                    }
                }
            }
        } else if lion.fight_queued()
            && start_fight(lion, &self.world.fight, &self.world.inventory, input.down, &mut self.world.active_fight)
        {
            // A press made in the middle of a swing, answered now
            // that the machete is back in the bag: the chain was
            // never cut, and the player who pressed twice gets two
            // swings (see `Lion::fight_queued`).
            lion.fight_press_spent();
            log::info!("the buffered press answers with the next swing");
        }
        // The throw key: his own `A_RZUT`, which his script
        // raises on `K_ALT` out of the standing states. What he
        // throws is the fruit in the bag, whatever his hand holds
        // — the record writes no tool condition and no
        // ammunition rule, so the bag is where "he has nothing to
        // throw" is answered. The fruit is NOT spent at the
        // press: it is spent at the row its own picture lets go,
        // so a throw cut short by a blow costs nothing.
        if input.throw_pressed {
            // The ground record runs on the ground, the air record
            // (`A_RZUT_UP`) between jumps — the same press, the same
            // bag, the release read off the record that actually runs.
            let (rows, release) = if lion.grounded() {
                (self.world.throw_rows, self.world.throw_release_rows)
            } else {
                (self.world.air_throw_rows, self.world.air_throw_release_rows)
            };
            if rows > 0 {
                start_throw(lion, &mut self.world.inventory, rows, release);
            }
        }
        if lion.throwing()
            && lion.throw_done() == lion.throw_release_at()
            && let Some(record) = &self.world.throw_record
        {
            if self.world.inventory.spend_fruit() {
                let (hand_across, hand_line) = throw_hand(lion);
                let id = self.world.throw_id;
                self.world.throw_id += 1;
                self.world.thrown.push(Thrown::new(
                    record,
                    (hand_across, hand_line),
                    lion.facing,
                    id,
                    self.world.tunables,
                ));
                // Row 7 is `rzut.wav` — `rzut`, "throw": the level's
                // word for the act, and the act is this row, the one
                // its own art has no fruit in.
                self.world.sound.play("rzut.wav");
                log::info!(
                    "the fruit leaves his hand at ({hand_across:.0},{hand_line:.0}): tick {} of the \
                             throw, the row its art has no fruit in it",
                    lion.throw_release_at()
                );
            } else {
                log::debug!(
                    "the hand opens on nothing at ({:.0},{:.0}): the bag is empty",
                    lion.centre,
                    lion.foot_line
                );
            }
        }
        if let Some(target) = self.world.pry_target {
            if lion.pry_done() >= self.world.pry_push_ticks
                && let Some(boulder) = self.world.boulders.iter_mut().find(|boulder| boulder.src_index == target)
                && let Some(object) = level.manifest.objects.get(target)
                && boulder.release(object)
            {
                log::info!("boulder at ({:.0},{:.0}) pried loose", boulder.centre, boulder.foot_line);
            }
            if !lion.prying() {
                self.world.pry_target = None;
            }
        }
    }

    /// A fresh state — or a fresh blow of the same attack — replays
    /// its rows from row 0, and the ARMED blow is copied here so the
    /// animator plays exactly the rows the state is running.
    pub(crate) fn restart_fresh_pose(&mut self, action: Action) {
        let Some(lion) = &mut self.world.lion else {
            return;
        };
        // A fresh attack replays from row 0 even when it is the pose he
        // is already holding: two presses of X are two attacks, and his
        // own state — not the animator's clock — says when one ends.
        let fresh_strike = lion.fighting() && self.world.prev_fight_id != lion.fight_id();
        if fresh_strike && lion.fight_blow_runs() > 1 {
            let (blow_runs, written) = (lion.fight_blow_runs() as usize, lion.fight_blow_count());
            if blow_runs > written {
                log::info!(
                    "the key chains blow {blow_runs} — cycling the {written} its own \
                     rows write, from the first again"
                );
            } else {
                log::info!(
                    "the key answers with blow {blow_runs} of {written} of the same \
                     attack, not a new one"
                );
            }
        }
        if fresh_strike
            || matches!(
                action,
                Action::Air
                    | Action::Climb
                    | Action::LookUp
                    | Action::LookDown
                    | Action::Wind
                    | Action::Pry
                    | Action::Throw
                    | Action::ThrowUp
                    | Action::Chisel
                    | Action::Walkman
                    | Action::Boring
                    | Action::BoringEnd
                    | Action::Dive
                    | Action::DiveOut
                    | Action::Fight
                    | Action::FightDown
                    | Action::FightUp
                    | Action::FightEnd
                    | Action::Hit
                    | Action::Departure
                    | Action::FinishLevel
                    | Action::ChangeLevel
                    | Action::Death
            ) && self.world.prev_action != Some(action)
        {
            // Fresh jump or fresh grip: replay the state from frame 0
            // even if we held the previous state's last frame.
            lion.animator().restart();
        }
        self.world.prev_action = Some(action);
        self.world.prev_fight_id = lion.fight_id();
        // The picture follows the ARMED blow, not the spec's index:
        // whatever `arm_blow` picked — the full first blow with its
        // weapon-drawing opening on the first press, the cycle
        // version without it after — is copied here so the animator
        // plays exactly the rows the state is running.
        self.world.armed_blow = lion.fight_blow_rows().cloned();
    }
}
