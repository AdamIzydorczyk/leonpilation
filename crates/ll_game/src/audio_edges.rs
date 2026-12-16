//! The sounds the simulation asks for: what a step's edges — a body
//! met, a machine loosened, a mount answered — turn into sound, the
//! death cue the records name on the way down, and the level's radio
//! on its own clock. These three `Game` methods left `lib.rs` with
//! the root's size payment (2026-12-16, docs/JOURNAL.md); they answer
//! only the level's sound, which `sound.rs` owns, and stand here at
//! the same module distance the other named parts keep.

use crate::combat::{FightState, step_fight};
use crate::level_build::{death_line, world_size};
use crate::lion::PHYS_DT;
use crate::lose_a_life;
use crate::machinery::answer_the_mounts_picture;
use crate::state::Game;
use crate::{rows, stretch_deflation};

impl Game {
    /// The level heard and answered where it stands: the falls by
    /// distance, the power-ups' clocks, the fight's blow, the blade's
    /// row, and a life spent at the bottom of the map.
    pub(crate) fn tick_audio_edges(&mut self) {
        let (Some(level), Some(lion)) = (&self.world.level, &mut self.world.lion) else {
            return;
        };
        // The level's water, heard WHERE IT IS. There is ONE row for it
        // — `wodospad`, "waterfall", and `ZWODOSPD` is the class this
        // level places — for three authored columns, so it is one
        // standing sound, aimed at the nearest column that still flows
        // and turned down by how far off that water is (`sound::carry`:
        // full at 150 px, silence past 450, a slope between). At the
        // lion's own start the nearest water is 1 040 px away and the
        // falls are not heard at all; walking down to the pool is a
        // rise. Asking from the state every tick is the shape:
        // `stand`/`stand_off` are idempotent, so nothing here hunts the
        // tick a column was plugged and the sound cannot drift out of
        // step with the water. The lake has no row of its own in this
        // level's list, so the pool stays silent, and that is the
        // level's silence, not a gap here.
        let nearest = self
            .world
            .falls
            .iter()
            .filter(|water| water.flowing())
            .map(|water| water.water_distance(lion.centre, lion.foot_line))
            .min_by(f32::total_cmp);
        match nearest {
            Some(px) => self.world.sound.stand("wodospad.wav", crate::sound::carry(px, &self.world.tunables)),
            None => self.world.sound.stand_off("wodospad.wav"),
        }
        // The fight, then the balloons, the question-mark boxes and
        // the crowns, answered once both bodies have moved this tick.
        // The clocks of what the boxes handed over run on the same
        // fixed step, and a power-up that has run out is reported:
        // the player is meant to see it go.
        for gone in self.world.powers.tick() {
            log::info!("the lion is no longer under {}", gone.label());
        }
        step_fight(
            lion,
            &mut FightState {
                props: &self.world.tunables,
                creatures: &mut self.world.creatures,
                volcanoes: &mut self.world.volcanoes,
                lava: &mut self.world.lava,
                // How far the level has been reached: the one question a
                // level's own end-guard bird asks before it is in its
                // picture at all (`Creature::in_the_picture`).
                view_left: self.world.camera.as_ref().map_or(0.0, |camera| camera.left),
                // …and its eastern edge. A run with no camera has no picture
                // to be inside, so the level's own width is the picture and
                // everything the level placed is in it.
                view_right: self
                    .world
                    .camera
                    .as_ref()
                    .map_or_else(|| world_size(level).0, |camera| camera.left + camera.view_width),
                lightning: &mut self.world.lightning,
                anchors: &mut self.world.anchors,
                drips: &mut self.world.drips,
                terrain: self.world.terrain.as_ref(),
                camera: self.world.camera.as_ref(),
                storm: &mut self.world.storm,
                painted_walls: &self.world.ride_faces,
                fight: self.world.fight.as_ref(),
                active: &mut self.world.active_fight,
                balloons: &mut self.world.balloons,
                surprises: &mut self.world.surprises,
                draw: &mut self.world.draw,
                powers: &mut self.world.powers,
                crowns: &mut self.world.crowns,
                inventory: &mut self.world.inventory,
                object_anims: &mut self.world.object_anims,
                hidden: &mut self.world.hidden_objects,
                left_behind: &mut self.world.left_behind,
                level_change_asked: &mut self.world.level_change_asked,
                call_draw: &mut self.world.call_draw,
                crown_parts: &mut self.world.crown_parts,
                crown_won_at: &mut self.world.crown_won_at,
                phys_steps: self.phys_steps,
                lives: &mut self.world.lives,
                checkpoint: &mut self.world.checkpoint,
                departure_ticks: self.world.departure_ticks,
                death_ticks: self.world.death_ticks,
                sound: &self.world.sound,
                level,
                ride: self.world.balloon_ride.as_ref(),
                mount: self.world.balloon_mount,
                roof: &self.world.balloon_roof,
                states_its_own_end: self.world.states_its_own_end,
            },
        );
        // A balloon he stepped into is drawn by HIS art now, and his
        // balloon is the level's own placement: the picture goes out of
        // the world at the boarding and comes back when the chain ends.
        answer_the_mounts_picture(lion, self.world.balloon_mount, &mut self.world.hidden_objects);
        // The swing, at the row the state armed item. `Lion::fight_hit_open`
        // is the window the original's one law of damage opens
        // (`ATC_ON`…`ATC_OFF`), so its first tick IS the blow landing,
        // not a drawing detail — and row 0 of the level's list is
        // `miecz.wav`: `miecz`, sword. ENGINE READING: ZARIA.01's list
        // carries one row for a blade and no row for the machete or the
        // packa by name, and those are the two blades this level puts in
        // his hand, so the blade row answers the blade's blow. The other
        // blade-adjacent row, `metal` (1.64 s, a flat envelope), stays
        // unbound: nothing in the level or the code says what rings like
        // that, and guessing would be the engine's sound, not the level's.
        if !self.world.prev_hit_open && lion.fight_hit_open() {
            self.world.sound.play("miecz.wav");
        }
        self.world.prev_hit_open = lion.fight_hit_open();
        // Falling out of the bottom of the map is answered on the
        // tick it happens, like every other part of the world here.
        // It used to sit below the loop — once per FRAME — so the
        // lion kept falling for a few more steps on a slow frame
        // than on a fast one, and two runs of one `--steps`
        // scenario ended on different states with the same step
        // count (measured: the same `--script w6` from (300,650)
        // fell below the map at step 700 in both runs, was answered
        // at step 149 in one and 150 in the other, and their lion
        // ended 0.2 px apart at step 1100).
        if lion.fell_out_of_the_world(death_line(level)) {
            let (saved_centre, saved_line) = self.world.checkpoint;
            if self.world.powers.is_god_mode() {
                lion.respawn(saved_centre, saved_line);
                lion.restore_energy();
                log::info!("--god: pit fall returned lion to checkpoint without spending a life");
            } else {
                // Out of the world is not a free trip back: it costs the
                // life, exactly as running out of energy does, and the
                // reference is plain that this is the shipped law — its
                // own self-test on THIS level walks five falls and prints
                // `4,3,2,1,0` and then ends the run.
                lose_a_life(
                    &mut self.world.lives,
                    lion,
                    &mut self.world.creatures,
                    (saved_centre, saved_line),
                    "down out of the level",
                    self.world.death_ticks,
                );
            }
        }
    }

    pub(crate) fn death_music_audio(&mut self) {
        let Some(lion) = &mut self.world.lion else {
            return;
        };
        // THE EDGES OF A SPENT LIFE OWN THE SPEAKERS (the user,
        // 2026-11-30: the deflation "should mute all other and play
        // own"). The tune a lost life plays starts the frame a life is
        // spent and is taken away the frame the deflation ends — by its
        // own rows or by the key that skips it — and while it runs
        // nothing else is asked: the step loop above takes its
        // deflating branch and asks for no water, no animal and no tune,
        // and `play_death_music` takes away the standing voices that
        // were already running. What plays afterwards is what the game
        // states from the world's state on every frame anyway — the
        // level's tune if the player has it on, the water of the nearest
        // fall — so nothing here is restored, only stopped.
        let deflating = lion.deflating();
        if deflating != self.death_music {
            self.death_music = deflating;
            if deflating {
                // The cut is heard with a tune of its own, so its rows
                // are given as much of their own loop as that ONE PLAY
                // needs — the picture and the music end on the same
                // frame, every row keeps the duration it was written
                // with, and the jingle, which stands, is never left to
                // start again inside its own picture. Without a tune the
                // cut is the state's rows and nothing changes.
                if let Some(rows) = self.world.death_rows.clone() {
                    let tuned = stretch_deflation(&rows, self.world.sound.death_seconds().unwrap_or(0.0));
                    // Held LONGER than the record wrote it, in ms, not in
                    // rows: a state with a tail loop gains rows, and one
                    // that writes no loop of its own gains only the length
                    // of its last one (`playback::deflation_was_held`).
                    if crate::playback::deflation_was_held(&rows, &tuned) {
                        let rows_count = tuned.timeline.len();
                        self.world.death_ticks = rows::state_ticks(&tuned, rows::TIME_FEED_SCALE);
                        self.world.death_seconds = self.world.death_ticks as f32 * PHYS_DT;
                        self.world.death_timeline = Some(tuned);
                        lion.start_deflating(self.world.death_ticks);
                        log::debug!(
                            "the deflation is held to its own tune: {} rows over {:.1} s",
                            rows_count,
                            self.world.death_seconds
                        );
                    }
                }
                self.world.sound.play_death_music();
            } else {
                log::debug!(
                    "the deflation is over: {} rows in {:.1} s",
                    self.world.death_timeline.as_ref().map_or(0, |timeline| timeline.timeline.len()),
                    self.world.death_seconds
                );
                self.world.sound.stop_death_music();
                if self.music_on {
                    self.world.sound.play_music();
                }
            }
        }
    }

    /// The radio: one ask at the row its own list names, then ONE
    /// standing voice while the sit runs, and the level's tune back up
    /// when it is put away.
    pub(crate) fn tick_radio(&mut self) {
        let Some(lion) = &self.world.lion else {
            return;
        };
        // on its SECOND row, which is row 2 of this level's list,
        // `metal.wav`. It is asked at the tick that row begins, on the
        // clock the state's art plays at, so the sound starts on the frame
        // that asks for it — the same pairing the animals' and machines'
        // rows get (see `creatures::ask_at`, `Gadget::just_asked`). The
        // ask is ONE ask; what it starts STANDS: the state's first row
        // writes `smp_loop 0`, so the song loops under the whole wait
        // (`Sound::stand_index`), and no other voice of it joins item.
        // While it runs the level's own tune is OFF — the level ducks
        // that tune for its radio in the numbers themselves (`VOL_MUSIC`
        // 170→120→80→40 down the sit, 60→110→190 back up the stand) and
        // the user asked the plain form of it (2026-11-30). The sit's
        // animation loops by its own rows (`12,0` back to its fourth),
        // so song and picture run the same loop until the player asks.
        if !lion.walkman_playing() {
            if let Some(song_index) = self.world.walkman_song.take() {
                // The radio is put away: its song goes with it, and the
                // tune comes back up — that is the level's `VOL_MUSIC`
                // walk, and it only comes back if the player has it on.
                if let Some(name) = self.world.sound.name_of(song_index) {
                    self.world.sound.stand_off(name);
                }
                if self.music_on {
                    self.world.sound.play_music();
                }
                log::debug!("sound: the radio is away and the level's tune plays again");
            }
            self.world.walkman_ask = None;
            self.world.walkman_asked = false;
        } else {
            if !self.world.walkman_asked && self.world.walkman_ask.is_none() {
                self.world.walkman_ask = self.world.walkman_play.as_ref().and_then(|timeline| {
                    let (song_index, rows) = timeline.sound.clone()?;
                    Some((song_index, rows::row_start_clock_ticks(timeline, *rows.first()?)))
                });
            }
            if let Some((song_index, at)) = self.world.walkman_ask
                && lion.walkman_elapsed() >= at
            {
                self.world.walkman_ask = None;
                self.world.walkman_asked = true;
                self.world.walkman_song = Some(song_index);
                self.world.sound.stop_music();
                self.world.sound.stand_index(song_index, 1.0);
                log::debug!("sound: the radio stands, looping, and the level's tune is off");
            }
            if let Some(song_index) = self.world.walkman_song {
                // Standing law: ask it every tick, hear one voice.
                self.world.sound.stand_index(song_index, 1.0);
            }
        }
    }
}
