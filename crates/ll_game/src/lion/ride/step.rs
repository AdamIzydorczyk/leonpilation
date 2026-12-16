//! Runtime stepping for balloon rides, mount rides, and level-finish sequences.

use super::super::{BODY_HALF, BODY_TOP, Bored, Facing, Lion, PHYS_DT, StepInput, asked_to_go, keys_verb};
use super::{BalloonRide, BoredWait, FinishLeg, RIDE_IDLE_WAIT_SECONDS, Ride, RideSteer};
use crate::items::ItemKind;
use crate::rows;
use crate::terrain::Terrain;
use ll_format::manifest::StateTimeline;

// ── The ride at runtime: the phases as the `Lion` runs them ─────────
// The machinery that runs the model above, in the one order the chain
// states; `Lion` owns every field they touch, so these are the model's
// own methods seen from the lion's side — moved verbatim by the
// ride-machinery split (2026-12-12): no value, no arithmetic, no control
// flow changed, visibility widened only where `lion.rs` or its tests still
// ask a name. Same file-and-directory convention as the model above.
impl Lion {
    /// The balloon ride, run as the chain of states the level's lion
    /// wrote: one phase per state, each with the numbers THAT state's
    /// record carries (`F`/`T`/`G` in `StateTimeline::physics`) and every
    /// row count the caller's, as everywhere else
    /// (docs/engine-conventions.md, the feed-scale law). While the ride
    /// runs his own ride states ARE the physics and the picture: the hit
    /// counters tick (a blow still spends his energy — `combat` answers
    /// that — and the balloon carries him through the pose), the
    /// platformer's keys reach only the flight, whose steering the
    /// flight's own transitions decide, and death is the one thing that
    /// outranks the chain: the deflation runs above this in the step
    /// order and the respawn drops the ride with everything else.
    pub(crate) fn step_ride(&mut self, input: &StepInput, terrain: &Terrain, world_width: f32) -> bool {
        // THE MOUNT ANSWERS THE REINS IN HIS HAND, ASKED WITH THE TOOL
        // KEY. Asked here, in the ride's own door, because this IS the
        // ride law: a body at the arrival the level authored, with the
        // reins in his hand, pressing the tool key, starts the level's
        // only mount ride (the law, docs/engine-conventions.md §THE
        // MOUNT ANSWERS THE REINS ITS LEVEL MARKS). Two halves, each
        // asked of its own owner: the mark is the level's (`MountRide`),
        // the slot in hand and its key are the player's (`Inventory` and
        // `KeyAction::Use`). THE OWNER'S WORD OF 2026-12-14, asked what
        // the second belt slot is for: *"if is selected reins x on
        // seahorse should start animation"* — and on whether arriving
        // with them still rides: only with the key. CITED, the reading
        // this replaces: the meet used to open on the carry alone,
        // because the belt was read as holding no icon for the reins;
        // the level's own `hud/tools.png` says otherwise (the note at
        // `ItemKind::tools_frame`), so the reins are a slot like a tool
        // is a slot, and their gesture is the key.
        let at_his_mark = self.his_mount.as_ref().is_some_and(|mount| {
            // THE MARK'S OWN EXTENT, WIDENED BY THE ENGINE'S REACH for
            // what counts as being at the mount (`lion::MOUNT_MEET_-
            // REACH_PX`, the owner's word of 2026-12-16 that the
            // interaction area for the reins must be larger — and the
            // measurement it answers: this level's water floats a
            // swimming lion at foot 443, one px above the mark's own
            // top, so the exact-extent ask could never be met at the
            // surface at all).
            let reach = self.props.mount_meet_reach_px;
            self.centre + BODY_HALF >= mount.zone.0 - reach
                && self.centre - BODY_HALF <= mount.zone.2 + reach
                && self.foot_line >= mount.zone.1 - reach
                && self.foot_line - BODY_TOP <= mount.zone.3 + reach
        });
        // The key AND the slot: the tool key of a different frame is a
        // spent press here, not this one's ask (the pose gate in
        // `fire::step_firing` refuses it the same way). `mounted` is in
        // the test because the ride asks once: a body already seated on
        // the mount is not meeting it.
        if let Some(mount) = &self.his_mount
            && self.mounted.is_none()
            && at_his_mark
            && input.use_pressed
            && self.held_tool == Some(ItemKind::Reins)
        {
            self.mounted = Some(mount.object);
            self.mount_boarded = true;
            self.boarded_at = Some((self.centre, self.foot_line));
            log::info!(
                "the mount answers the reins at ({:.0},{:.0}) — the ride runs east",
                self.centre,
                self.foot_line
            );
            // THE SEATED PAIR RIDES FROM THE MEET — his last rows start
            // HERE, not at the far face (the owner's law, stated whole
            // at `seat_the_pair_at_the_meet`).
            self.seat_the_pair_at_the_meet();
        }
        if self.mounted.is_some() {
            return self.step_mount(input, terrain, world_width);
        }
        let Some(phase) = self.ride else {
            return false;
        };
        let Some(records) = self.ride_records.take() else {
            self.ride = None;
            return false;
        };
        // Anything but the flight ends the wait (`ends_the_bored_wait`).
        self.ends_the_bored_wait(phase);
        // The hit counters tick while the ride runs — i-frames and the
        // blink keep their clocks — but no hit pose interrupts the
        // balloon: his own ride states are the only art that carries him.
        // The blow itself, and what it costs, `combat` answers.
        self.step_hit();
        // IN HIS BALLOON HIS MODEL IS TURNED THE WAY ITS PICTURE IS
        // DRAWN: right, whatever way he is going. His ride's states name
        // ONE sheet for the hover and for both horizontal steers — at
        // RAN.01 `A_FLY_WUL`, `A_LEFT_WUL` and `A_RIGHT_WUL` all read
        // `uj01` (manifest.ron:12685,12949,12986) — the record carries no
        // turned art of a balloon, and its picture has one reading: the
        // direction of travel is carried by the motion, which the flight's
        // own `F`/`G` rows state, and the engine's mirror would only flip
        // a picture that was drawn to be read one way (the user, at
        // RAN.01, the forty-third word, first "direction of model is wrong
        // after back to air, lion is turn left" and then the law itself:
        // "lion on air should always be turned right"). Asked of every
        // phase whose art IS the balloon — the boarding, the flight, the
        // landing and the set-down — because that is one picture and not
        // four. The walk to it is on the level's ground and faces the way
        // it walks (`ride_walk`), the crown he puts on to call it stands
        // him as he came, and once his feet are back on the ground his own
        // states turn him as anywhere else (`step_walk`): this is the ride
        // and nothing else.
        if matches!(phase, Ride::Boarding { .. } | Ride::Flying | Ride::Landing | Ride::GettingOff { .. }) {
            self.facing = Facing::Right;
        }
        match phase {
            Ride::Wearing { left, toward_left } => {
                if left > 1 {
                    self.ride = Some(Ride::Wearing { left: left - 1, toward_left });
                } else {
                    // The wear state's side words — `A_MA_KORONE(1)=
                    // K_GEN1,K_GEN2`, which side of him the balloon stands
                    // on — raised by the engine asking which side it is on.
                    self.ride = Some(Ride::Walking { toward_left });
                }
            }
            Ride::Walking { toward_left } => self.ride_walk(&records, toward_left, terrain, world_width),
            Ride::Boarding { from_left, index, left } => {
                self.ride_board(&records, from_left, index, left, world_width);
            }
            Ride::Flying => self.ride_fly(&records, input, terrain, world_width),
            Ride::Landing => self.ride_land(&records, input, terrain, world_width),
            Ride::GettingOff { left, held } => {
                self.speed_across = 0.0;
                // HIS KEYS OUTRANK THE SETTLING ART (the user, 2026-12-08:
                // "lion before boss to slow going out of balloon so boss
                // start to throw pocisk before lion is on ground").
                // `[A_LADOW]` writes 46 rows of 400 ms, and RAN.01's bird is
                // raised by his FEET on the plate, not by the end of those
                // rows (`crate::bird_plate::answer_the_ground_the_levels_bird_waits_on`,
                // the thirteenth word), so the fight was already throwing at
                // him while he could still do nothing. CITED, NOT DROPPED:
                // those rows still run, at their own clock, for anyone who
                // lets them; what answers here is the player. The first
                // verb he asks ends the set-down and the stand runs him
                // from that tick — the same end the rows reach on their
                // own, one law, one end state.
                //
                // A VERB HE ASKS, not a key he happens to be holding: the
                // ride is brought to this arena under a held forward key
                // (`ran-01-sky`'s own last leg is that key), so a key that
                // was already down when the word was raised asks nothing
                // new — the forty-first word's ladder would never be seen
                // in play. `held` is the mask as of the tick before this
                // one; a bit that was not in it is a key going down now.
                let now = keys_verb(input);
                let asked = now & !held != 0;
                if left > 1 && !asked {
                    self.ride = Some(Ride::GettingOff { left: left - 1, held: now });
                } else {
                    if asked && left > 1 {
                        log::info!(
                            "his own keys answer before {} has run its rows: he stands at ({:.0},{:.0})",
                            records.set_down.state,
                            self.centre,
                            self.foot_line
                        );
                    }
                    // The chain closes on the state that opened it: the
                    // stand runs him from here, his balloon goes back to
                    // the world's picture, and nothing of the ride stays
                    // on him — so the stand can answer the meet again and
                    // open the same chain (`call_balloon`). A ride the
                    // level drove is set down like any other: from the
                    // ground up, the chain the records write answers the
                    // next crown, keys and all (stage two's control is
                    // the next work; nothing here reaches past this set-
                    // down).
                    self.ride = None;
                    self.ride_auto = false;
                    self.ride_parked = true;
                    // …and his feet are on the level's ground from that
                    // tick, at the foot of the ladder his own rows drew
                    // (`stand_at_the_ground_his_ladder_feet_reach`). The
                    // bird's stage is raised by his feet on this plate,
                    // so this is the tick his fight begins on.
                    self.stand_at_the_ground_his_ladder_feet_reach(terrain);
                }
            }
        }
        // The arena's claim is on the whole ride the level drove, not on
        // its flying phase only — see `hold_his_ride_at_the_arena`. The
        // claim on its LINE belongs to the set-down alone (`ride_land`,
        // `hold_his_ride_at_the_mooring`): while the level's four keys are
        // the player's, his dive down below that line is his own.
        if self.ride.is_some() {
            self.hold_his_ride_at_the_arena();
        }
        if self.ride.is_some() {
            self.ride_records = Some(records);
        } else {
            self.ride_mount = None;
            self.ride_roof.clear();
            self.ride_steer = None;
        }
        true
    }

    /// THE SEATED PAIR RIDES FROM THE MEET. The owner's law of
    /// 2026-12-13: *"after use reins lion should sit on seahorse … and
    /// slowly swim to the edge of map and should start ending movie,
    /// short sequence"* — and the level's own rows say the same picture:
    /// `A_FINISH_LEVEL` runs sheet `0021`, lion and seahorse drawn as
    /// ONE seated figure at a 200 ms pace, and `A_CHANGE_LEVEL` runs
    /// `0022`, the short leap at the edge (both read off the baked
    /// frames, 2026-12-13). So the meet puts his body into his last
    /// rows: the finish walk starts HERE, its art carries him east —
    /// `Lion::step_finish` holds the walk's last row against the clock
    /// while a mount carries him, and the arrival the level built still
    /// owns the rows' ONE exit — and the pose chain ends: a body in the
    /// level's last rows raises no weapon pose (`lion/fire.rs::poseable_
    /// state`). CITED, NOT DROPPED: the earlier law began the walk only
    /// at the far face, and the fire cycle a meet caught running outlived
    /// it, the rider posing and throwing along the ride line
    /// (`ena-03-gaps` recorded that at (5 172,548)…(6 162,568) on
    /// 2026-12-13); this law is what ends that. A level whose lion
    /// writes no such pair seats nothing and keeps riding to the clamp.
    fn seat_the_pair_at_the_meet(&mut self) {
        let Some(walk) = &self.his_finish else {
            return;
        };
        let ticks = walk.finish_ticks;
        self.firing = None;
        self.finishing = Some(FinishLeg::Finish(ticks));
        log::info!("the seated pair runs his own finish rows from the meet");
    }

    /// `[A_GO_TO_BALON_L/R]`: walked at the state's own `G` — the record
    /// writes `G=400,0` on BOTH walks, so the direction is which side the
    /// balloon is on (the `_L`/`_R` pair the wear state answers, and the
    /// names agree) — capped at its own `T`, and ended standing in the
    /// balloon's column: that is the walk's only named exit (`K_GEN3`
    /// asks at the balloon it walked to), and the walk's losing the
    /// ground un-authorizes the chain, because no air form of it exists.
    fn ride_walk(&mut self, records: &BalloonRide, toward_left: bool, terrain: &Terrain, world_width: f32) {
        let walk = if toward_left { &records.walk_left } else { &records.walk_right };
        let (push, cap) = walk
            .physics
            .as_ref()
            .map_or((0.0, 0.0), |ph| (ph.gravity[0].abs().max(ph.accel[0].abs()), ph.cap[0].max(0.0)));
        let target = if toward_left { -cap } else { cap };
        if self.speed_across < target {
            self.speed_across = (self.speed_across + push * PHYS_DT).min(target);
        } else if self.speed_across > target {
            self.speed_across = (self.speed_across - push * PHYS_DT).max(target);
        }
        self.facing = if toward_left { Facing::Left } else { Facing::Right };
        self.step_move(terrain, world_width);
        if !self.grounded() {
            log::info!("the walk to his balloon lost the ground: the chain opens again from the stand");
            self.ride = None;
            return;
        }
        if let Some((left, _, right, _)) = self.ride_mount
            && self.centre + BODY_HALF >= left
            && self.centre - BODY_HALF <= right
        {
            // Reached. The still picture of his balloon goes with this
            // word: from the arrival hitch on, the balloon is drawn by
            // HIS art, and it comes back when the chain ends
            // (`take_ride_ended`). The record places it once and this
            // engine takes it at its word: one mount, walked to as many
            // times as the stand is asked.
            self.ride_boarded = true;
            self.speed_across = 0.0;
            // AND HE STEPS INTO IT AT ITS MOORING, from the first row of
            // the boarding chain — not at the end. His inflation states
            // draw the balloon WITH his body (`uj11`'s rows are the same
            // 62 × 107…206 balloon, ladder included, hung below him), so a
            // body left on the plate for 46 rows brings his level's balloon
            // DOWN to the bushes and then hands it back 129 px higher when
            // the state ends — the forty-second word's "anchor back still
            // seems bring baloon down", seen from the other side of the
            // same picture. The mooring is one line for the whole cycle:
            // the set-down holds the ride at it, the parked balloon is
            // drawn to it (`present::parked_balloon_sprite`) and the
            // boarding stands him at it. Where no mooring is told nothing
            // moves here, and the chain ends at the picture's foot as it
            // always did.
            self.stay_in_his_balloon_at_its_mooring();
            let chain = if toward_left { &records.board_from_left } else { &records.board_from_right };
            // The boarding chain is stated at the state-feed clock, the
            // same one its other half runs at — `ride_board` carries the
            // forty-second word.
            self.ride = Some(Ride::Boarding {
                from_left: toward_left,
                index: 0,
                left: chain.first().map_or(1, rows::feed_clock_ticks).max(1),
            });
        }
    }

    /// THE LINE HIS FEET STAND AT WHILE HE IS IN HIS BALLOON: the line his
    /// level moors that balloon at — its own `y`, the feet point of its own
    /// art. Asked of the arena while the level's bird holds his stage
    /// (`Arena::moor_line`), and of the chain's own balloon (`ride_moor`,
    /// carried from `BalloonRide::moor` when the ride opens), which is the
    /// half the arena never sees: the walk back to his balloon is after the
    /// bird has flown out. Asked at the boarding's first row and at its last,
    /// so the body, its own art and the level's picture are the same
    /// balloon at the same place for the whole state. Answers `None` where
    /// no mooring is told — there the picture's foot answers, at the
    /// chain's end only, exactly as before.
    fn stay_in_his_balloon_at_its_mooring(&mut self) -> Option<f32> {
        let line = self.balloon_mooring_line().or_else(|| self.his_balloons_moor().map(|(_, line)| line))?;
        self.foot_line = line;
        self.speed_down = 0.0;
        self.grounding = None;
        Some(line)
    }

    /// The boarding states, one after the other, each for its own rows
    /// (`A_GO_BALON1`'s one-row arrival hitch is the left walk's only
    /// difference from the right one — the chain runs it as written),
    /// and at the last one's end he is in the balloon: the body reaches
    /// the picture his own record placed there. The inflation writes no
    /// motion — its `M` rows are not carried, its ART is the balloon
    /// going up — so the state's end is where he is aboard.
    ///
    /// BOTH HALVES OF THE CYCLE ON ONE CLOCK, the forty-second word,
    /// 2026-12-09: "[…]animation of back to ballon after fight is too
    /// slow". `[A_GO_BALON]` writes 46 rows of 400 ms — the same row list
    /// `[A_LADOW]` writes, run backwards, and 2 208 ticks of the lion
    /// standing at his balloon at their face value. The set-down half was
    /// stated at `rows::TIME_FEED_SCALE` forty-first word ago; this is the
    /// same cycle's other half, so it is stated at that same one and its
    /// picture plays at it too (`ride_playback`). CITED, NOT DROPPED: the
    /// 46 rows still run, in order, once, and the level's own sky is not
    /// waiting on either half — a run that opens on the balloon is opened
    /// ABOARD it (`open_ride_in_air`), so no ride's own inflation was ever
    /// the pace its accepted routes carried, and nothing queues behind this
    /// state but the lion.
    fn ride_board(&mut self, records: &BalloonRide, from_left: bool, index: usize, left: i64, world_width: f32) {
        let chain = if from_left { &records.board_from_left } else { &records.board_from_right };
        if left > 1 {
            self.ride = Some(Ride::Boarding { from_left, index, left: left - 1 });
            return;
        }
        if index + 1 < chain.len() {
            self.ride = Some(Ride::Boarding {
                from_left,
                index: index + 1,
                left: rows::state_ticks(&chain[index + 1], rows::TIME_FEED_SCALE).max(1),
            });
            return;
        }
        if let Some((left, _top, right, bottom)) = self.ride_mount {
            self.centre = ((left + right) * 0.5).clamp(BODY_HALF, world_width - BODY_HALF);
            // …AND HE IS ABOARD AT THE LINE HIS LEVEL MOORS THAT BALLOON
            // AT, not at the foot of the picture: the placement's `y` IS
            // that line, and since the forty-second word the parked
            // balloon is DRAWN down to its own join (`present::parked_-
            // balloon_sprite`), so its body's foot and the ride's feet are
            // one line — the same line the set-down holds the balloon at
            // and the same line the boarding stood him at a state ago.
            // With no mooring told the picture's foot answers, as it did.
            // …and the foot of the picture answers ONLY where no mooring is
            // told at all: the forty-third word, 2026-12-09, measured this
            // engine standing him there at its own moored balloon, because
            // the arena had stopped answering and the lift above had
            // therefore done nothing. Where the lift answered, its line IS
            // the answer — the line his level's placement states and the
            // same rows his last frame draws the balloon at.
            if self.stay_in_his_balloon_at_its_mooring().is_none() {
                self.foot_line = bottom;
            }
        }
        self.grounding = None;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        log::info!("the inflation runs out and he is aboard: {}", records.fly.state);
        self.ride = Some(Ride::Flying);
    }

    /// WHOSE HANDS THIS RIDE IS IN, asked at the top of every flight tick,
    /// and said back as the answer for the tick: `true` is the player's own
    /// four keys, `false` the level's `[A_RIGHT_WUL]` driving it. THE TWO
    /// LINES ARE THE LEVEL'S OWN CROWNS, one at each end of the ground its
    /// volcano class stands on (`world::level_records::the_lava_bands_two_lines`;
    /// RAN.01 hangs a `KORONA` at x=12 760, 170 px before its first volcano
    /// machine, and another at x=16 100, 165 px past its last — the first is
    /// some 1 690 px west of the arena plate, the second east of that plate
    /// and of the bird it stands on). One
    /// answer for every ride of such a level — a ride the level opened and a
    /// ride the lion's own chain called are placed by the same lines, since
    /// the lines are about the level's ground, not about who boarded.
    ///
    /// FROM THE WEST END THE RIDE IS THE PLAYER'S: the picture has one
    /// thing to look at, this balloon (the user, 2026-12-08: "before
    /// volcanos with lava segment autoscroll level should stop", and "camera
    /// still autoscroll on vulcanos with lava segment", the second of those
    /// refusing a first reading that ended only the VIEW's pace and left the
    /// balloon driven). PAST THE EAST END THE LEVEL DRIVES AGAIN (the same
    /// day's next word: "next auto camera move should back after end of
    /// vulcanos with lava (vulcanos after boss fight)"). CITED, NOT DROPPED
    /// in both directions: the word that ended the drive at the arena
    /// ("since achive stage with volcanos throving lava auto camera move
    /// should be stopped and camera should follow controled baloon") stands
    /// for the band it describes, and `ride_drive` answers its arena half
    /// whatever this says — while the level's bird waits on his plate the
    /// view keeps the picture on the balloon. `[A_RIGHT_WUL]` and its
    /// `T=90` are the level's record and run unchanged for every key the
    /// player holds; what moves is who ASKS them.
    pub(super) fn whose_hands_his_ride_is_in(&mut self) -> bool {
        // THE ASK BELONGS TO A LEVEL THAT STATES THE BAND at all: a level
        // that places no lava-throwing volcano drives its whole sky, and
        // then nothing here changes what is held. Inside the band the ride
        // is the player's — whether the level opened it or his own chain
        // did, which is the same answer the band has always given.
        let Some(his_own_flight) = self.stands_in_his_levels_lava() else {
            return !self.ride_auto;
        };
        // THE CHANGE, not the state, is what the level says about: the flag
        // holds whose hands the ride is in, so a line is written once, at
        // the crossing.
        let driven_by_the_level = !his_own_flight;
        if driven_by_the_level != self.ride_auto {
            if his_own_flight {
                log::info!(
                    "the crown before the level's own volcanoes stands at x={:.0}: its drive ends here — the \
                     picture stays on this balloon and its four keys are the player's",
                    self.free_flight_from.unwrap_or_default()
                );
            } else {
                log::info!(
                    "the crown past the level's own lava stands at x={:.0}: its drive takes this balloon again — \
                     the view runs at its pace",
                    self.driven_again_from.unwrap_or_default()
                );
            }
        }
        self.ride_auto = driven_by_the_level;
        his_own_flight
    }

    /// `[A_FLY_WUL]` steered: which state the flight's OWN transitions
    /// open for the held keys is read off the flight's record in its own
    /// row order, and the state that opens runs with its `F` (the
    /// records write its magnitude unsigned — `A_UP_WUL F=0,1000` pushes
    /// UP, the direction is the key that opened it) under its per-axis
    /// caps (`T=11,90` is what holds the drift while he climbs). The
    /// flight itself has `G=0,0`: the balloon neither falls nor slows on
    /// its own; the landing word — raised at the level's own ground and bird
    /// under this balloon (`ask_to_be_set_down`), and never at a health
    /// balloon's pop since the word of 2026-12-10 — is the way out of the
    /// sky.
    pub(super) fn ride_fly(&mut self, records: &BalloonRide, input: &StepInput, terrain: &Terrain, world_width: f32) {
        // The arena's claim on this balloon's x, read once: `(the place it
        // is taken to and set down at, the line it does not cross back
        // over)`. It decides two things below — whether nothing-held is
        // `[A_RIGHT_WUL]`, and where the x ends up.
        let arena = self.arena_claims_his_ride();
        // WHOSE HANDS THE RIDE IS IN, asked at the top of every flight
        // tick: the level's `[A_RIGHT_WUL]` up to the west end of the
        // ground its own lava stands on, this balloon's own player between
        // those two ends, the level's again past its east end. The answer
        // is kept on the ride itself (`ride_auto`), which is what the
        // steering below and `ride_drive` both read.
        self.whose_hands_his_ride_is_in();
        // Short of the place the arena set down at, the ride is still
        // driven there by its own record's forward state; at it, the drive
        // answers `K_FWD` with nothing.
        let driven_to_the_arena = arena.is_some_and(|(begin, _)| self.centre < begin);
        if self.landing_asked {
            log::info!("the popped balloon's word lands him: {}", records.land.state);
            self.ride_steer = None;
            self.ride_bored = None;
            self.ride = Some(Ride::Landing);
            return;
        }
        // THE WAIT OF A PILOT WHO ANSWERS NOTHING, then the keys: while
        // the wait runs they belong to `step_bored_wait`, which knows
        // which of its states honour them (`ride_wait_clock`).
        self.ride_wait_clock(records, input);
        let mut asked: Option<(RideSteer, &StateTimeline)> = None;
        if self.ride_bored.is_none() {
            for (_, _, cond) in records.fly.transitions.iter() {
                let held = match cond.as_str() {
                    "K_UP" => input.up,
                    "K_DOWN" => input.down,
                    // THE BALLOON STEERS ALL FOUR WAYS (the user,
                    // 2026-12-07: "change make possible to move baloon in
                    // all direction during camera move … camera should move
                    // forward in own pace and meantime should be possible
                    // move baloon independly"). CITED, NOT DROPPED: this
                    // stage's first law closed these two gates — "balloon
                    // should go forward without pressing button, only
                    // possible is controlling up and down" (2026-12-07) —
                    // and the forward half of that still holds, unchanged:
                    // nothing held IS `[A_RIGHT_WUL]`, below. What moved is
                    // who carries the forward pace: it is the VIEW that runs
                    // at the ride record's own pace now
                    // (`follow::FollowCam::set_levels_drive`), so the ride's
                    // own horizontal keys are the player's again.
                    "K_FWD" => input.push > 0,
                    "K_BKWD" => input.push < 0,
                    _ => false,
                };
                if held {
                    asked = records.steer_for_word(cond);
                    if asked.is_some() {
                        break;
                    }
                }
            }
        }
        // While the wait runs, `asked` stays none: the keys were answered
        // by `step_bored_wait` above, and the flight below is flown with
        // nothing held — a ride the level drives keeps its drive, and a
        // ride the player holds nothing for keeps its standstill clamp.
        let (which, state) = match asked {
            Some((which, state)) => {
                self.ride_steer = Some(which);
                (Some(which), state)
            }
            // Nothing held on a driven ride IS `[A_RIGHT_WUL]`: the
            // engine asks the state the record reserves for `K_FWD`, so
            // the art, the `F=1000,0` and the cap all stay the
            // record's — only the raiser of the word is the engine
            // (`open_ride_in_air`, the user 2026-12-07: "balloon should
            // go forward without pressing button"). The arena is the one
            // place that word is bounded: the engine raises it only until
            // the balloon has reached the beginning of the ground the
            // level's own bird waits on, and not past it (see the hold
            // below and `ride_drive`).
            None if self.ride_auto && (!arena.is_some() || driven_to_the_arena) => {
                self.ride_steer = Some(RideSteer::Right);
                (Some(RideSteer::Right), &records.steer_right)
            }
            None => {
                self.ride_steer = None;
                (None, &records.fly)
            }
        };
        let (accel, cap, gravity) =
            state.physics.as_ref().map_or(([0.0; 2], [0.0; 2], [0.0; 2]), |ph| (ph.accel, ph.cap, ph.gravity));
        let push = accel[0].abs().max(accel[1].abs());
        let (mut push_x, push_y) = match which {
            Some(RideSteer::Up) => (0.0, -push),
            Some(RideSteer::Down) => (0.0, push),
            Some(RideSteer::Left) => (-push, 0.0),
            Some(RideSteer::Right) => (push, 0.0),
            None => (0.0, 0.0),
        };
        let (mut cap_x, mut cap_y) = self.caps_his_own_keys_ask(which, input, cap);
        // THE DRIVE IS KEPT IN TWO CASES AND ONLY TWO: the level's own sky,
        // where nothing the player asked of x answers it, and a ride the
        // ARENA is still bringing to the beginning of the ground its own
        // bird waits on — that one is what lands him at the place the level
        // stood its crown on, and it is the level's drive, not the balloon's
        // own drift, that carries him there (the twentieth and thirteenth
        // words, 2026-12-07/08; `hold_his_ride_at_the_arena` pins the balloon
        // at that beginning). At the beginning there is no drive to keep —
        // the hold below pins the balloon there, and a body the level holds
        // has no drive in it (the code above already answers `K_FWD` with
        // nothing; this is the same answer, not a second one). A ride in the
        // player's own hands between the ends of the level's lava band keeps
        // nothing of it.
        let driven_now = (arena.is_none() && self.ride_auto) || (arena.is_some() && driven_to_the_arena);
        if driven_now && !matches!(which, Some(RideSteer::Right) | Some(RideSteer::Left)) {
            // A driven climb or dive keeps its drive: the vertical
            // state's own `T` caps the rise, and the forward line stays
            // `[A_RIGHT_WUL]`'s `F` under its own `T` — the numbers are
            // the records' to the digit. CITED, NOT DROPPED: this is
            // where "the player has one axis, the level keeps the other"
            // lived (2026-12-07, the same word that opened the ride);
            // the level keeps its axis now, and it is the VIEW that
            // carries the pace (`follow::FollowCam::set_levels_drive`),
            // so a
            // player who takes the horizontal key takes it for real and
            // is not answered by the drive pushing back.
            if let Some(ph) = records.steer_right.physics.as_ref().copied() {
                push_x = ph.accel[0] + ph.gravity[0];
                cap_x = cap_x.max(ph.cap[0].abs());
            }
        }
        // NOTHING HELD IN A SKY THE LEVEL IS NOT DRIVING STANDS THE BALLOON.
        // His flight state carries `cap=(90,90)` under `F=(0,0)` and `G=0,0`
        // — the record's letter for a ride no key asks: no thrust, no fall,
        // and whatever forward speed it already had kept. So a ride the level
        // had been driving sailed on at the level's own 90 px/s after its
        // drive ended at the lava band, and the view that follows the balloon
        // ran at that pace with nothing touched at the controls: the picture
        // changed not at all at the line. The word at that picture outranks
        // the letter here (2026-12-08: "still camera auto scrolling after
        // reach vulcanos with lava", said after that drive was ended there) —
        // a ride the player holds nothing for, in a sky the level is not
        // driving and no arena is bringing, stands in the sky, and only his
        // own keys start it again. CITED, NOT DROPPED: `G=0,0` keeps the ride
        // the level drives, and keeps this balloon's vertical axis — no key
        // asked, no fall and no sink, the record's and untouched; what this
        // takes is the FORWARD drift of a ride that is the player's own, the
        // one thing in that sky that can move the picture. The record's cap
        // stays the cap of every state it is written for: a held key, a
        // driven ride, an arena's bringing — this is a clamp of 0 on the one
        // case above, asked at the same place the drive is answered.
        // AND THE SAME LAW AXIS BY AXIS (the user, 2026-12-09: "i meaning
        // when i stop pressing key baloon moves up and down after press"):
        // one press is not a held key, and a ride the player has let go of
        // stands on the axis he let go of — so the clamp is asked of each
        // axis by that axis's own keys, not of the whole ride by the state
        // one of them opened. A held forward key leaving a vertical speed
        // behind is the same hole as a held UP leaving a forward one, and it
        // is the same one-line answer.
        if !self.ride_auto && arena.is_none() {
            if input.push == 0 {
                cap_x = 0.0;
            }
            if !input.up && !input.down {
                cap_y = 0.0;
            }
        }
        self.speed_across = (-cap_x).max(self.speed_across + (push_x + gravity[0]) * PHYS_DT).min(cap_x);
        self.speed_down = (-cap_y).max(self.speed_down + (push_y + gravity[1]) * PHYS_DT).min(cap_y);
        self.centre = (self.centre + self.speed_across * PHYS_DT).clamp(BODY_HALF, world_width - BODY_HALF);
        self.foot_line += self.speed_down * PHYS_DT;
        self.hold_his_ride_under_the_sky();
        self.hold_his_ride_on_his_levels_ground(terrain);
    }

    /// The clock the flight's own `A_FLY_WUL(1)=AC_TIME` edge runs by,
    /// advanced one tick (the word of 2026-12-11: "uj06 animation should
    /// show up when lion is not pressing keys for a while"). Counted at
    /// the controls, not by what moves the picture: a pilot who answers
    /// nothing for `RIDE_IDLE_WAIT_SECONDS` opens the wait even on a ride
    /// the LEVEL drives — what the edge asks is whether the PLAYER
    /// answers. While a wait runs its ticks belong to `step_bored_wait`;
    /// `ride_fly` then flies the body exactly as a flight with no key
    /// held, and a ride the level drives keeps its drive.
    fn ride_wait_clock(&mut self, records: &BalloonRide, input: &StepInput) {
        if self.ride_bored.is_some() {
            self.step_bored_wait(records, input);
        } else if asked_to_go(input) {
            self.ride_idle_for = 0.0;
        } else {
            self.ride_idle_for += PHYS_DT;
            if self.ride_idle_for >= RIDE_IDLE_WAIT_SECONDS
                && let Some(bored) = records.bored.as_ref()
            {
                self.start_bored_wait(bored);
            }
        }
    }

    /// Open the flight's own wait: `[A_BORING]`, its rows, once. Said
    /// out loud at `info` because a wait that starts with nobody seeing
    /// it is indistinguishable from one that never was — and the accept
    /// anchors read these lines.
    pub(super) fn start_bored_wait(&mut self, bored: &BoredWait) {
        self.ride_bored_shown += 1;
        self.ride_bored = Some(Bored::Entering { left: rows::row_clock_ticks(&bored.entry).max(1) });
        self.ride_steer = None;
        log::info!(
            "the ride has answered no key for {:.0} s: his own wait opens on {}",
            RIDE_IDLE_WAIT_SECONDS,
            bored.entry.state
        );
    }

    /// ANYTHING BUT THE FLIGHT ENDS THE WAIT: the picture belongs to the
    /// new state from its first tick, and the wait's clock starts again
    /// at the next flight. Asked by the ride's step (its own phase read
    /// there), kept here beside the wait it answers.
    fn ends_the_bored_wait(&mut self, phase: Ride) {
        if !matches!(phase, Ride::Flying) {
            self.ride_bored = None;
            self.ride_idle_for = 0.0;
        }
    }

    /// Walk the wait one physics tick: rows counted at their own
    /// milliseconds, the hand-offs raised where the record puts them,
    /// and the player's key honoured exactly where the state writes an
    /// edge for it. THE WAIT ENDS WHEN THE PLAYER ASKS — the
    /// playability law the Walkman's `[A_BORRING]` already states for its
    /// `|K_ANY` — and this level's chain says where that word is written
    /// and where it is not: `[A_BORING1]` and `[A_BOR_HUS]` answer
    /// `|K_ANY`, `[A_BORING2]` answers the four direction words with the
    /// ride states they name, and `[A_BOR_1]` writes no key at all, so
    /// its four and a half seconds are not interruptible and the record
    /// is cited saying so. `[A_BOR_HUS]` writes its way on to
    /// `[A_BOR_END]` on `|K_ANY` and on no other word, and it writes no
    /// length after its rows: held forever at its last frame it would
    /// trap the pilot in a pose the level gave no end to, so its rows
    /// running out raises that same edge — the `AC_TIME` reading this
    /// engine keeps everywhere (§Row grammar: a state's own clock),
    /// cited at the edge rather than dropped.
    ///
    /// The two branch words the entry writes — `A_BORING1(1)=K_GEN1`,
    /// `A_BORING2(1)=K_GEN2` — name no raiser, so raising them is the
    /// engine's: it alternates. Both waits are the record's, neither is
    /// its favourite, and a fixed order is no coin at all — it also keeps
    /// one `--script` run identical to itself, which the first number
    /// drawn by chance would not. The first wait a ride opens is the
    /// `K_GEN2` one, `[A_BORING2]` on `uj06`: it is the animation the
    /// word of 2026-12-11 asked for, and it ends by its own rows, so a
    /// player who does nothing sees it and gets the balloon back.
    pub(super) fn step_bored_wait(&mut self, records: &BalloonRide, input: &StepInput) {
        let Some(bored) = records.bored.as_ref() else {
            self.ride_bored = None;
            return;
        };
        let Some(phase) = self.ride_bored else {
            return;
        };
        let current = match phase {
            Bored::Entering { .. } => &bored.entry,
            Bored::Waiting { branch, at, .. } => &bored.branches[branch][at],
        };
        // A key, at the state that is running: its OWN edges decide.
        if asked_to_go(input) {
            // A direction word named by this state leads to the ride
            // state it names: end the wait and the flight's own scan,
            // still this tick, opens that very state with that very key.
            let rides_key = (input.push > 0 && current.transitions.iter().any(|(_, _, word)| word == "K_FWD"))
                || (input.push < 0 && current.transitions.iter().any(|(_, _, word)| word == "K_BKWD"))
                || (input.up && current.transitions.iter().any(|(_, _, word)| word == "K_UP"))
                || (input.down && current.transitions.iter().any(|(_, _, word)| word == "K_DOWN"));
            if rides_key {
                self.end_bored_wait(&format!("his {} opens the ride state its record names", current.state));
                return;
            }
            // `|K_ANY`: the walkman's reading, any key this engine has.
            if let Some((to, _, _)) = current.transitions.iter().find(|(_, _, c)| c == "|K_ANY") {
                if to == &records.fly.state {
                    self.end_bored_wait(&format!("{} ends at any key", current.state));
                    return;
                }
                // The edge leads on inside the wait — `[A_BOR_HUS]` to
                // its `[A_BOR_END]`. Follow it now.
                if let Bored::Waiting { branch, .. } = phase
                    && let Some(at) = bored.branches[branch].iter().position(|s| &s.state == to)
                {
                    self.ride_bored = Some(Bored::Waiting {
                        branch,
                        at,
                        left: rows::row_clock_ticks(&bored.branches[branch][at]).max(1),
                    });
                    log::info!("any key hands his wait on: {}", to);
                    return;
                }
            }
            // This state writes no word for any key — `[A_BOR_1]` is the
            // one of this set. It runs on; the record says so.
        }
        match phase {
            Bored::Entering { left } => {
                if left > 1 {
                    self.ride_bored = Some(Bored::Entering { left: left - 1 });
                    return;
                }
                let branch = if self.ride_bored_shown % 2 == 1 { 1 } else { 0 };
                let head = &bored.branches[branch][0];
                self.ride_bored = Some(Bored::Waiting { branch, at: 0, left: rows::row_clock_ticks(head).max(1) });
                log::info!("his wait goes on: {}", head.state);
            }
            Bored::Waiting { branch, at, left } => {
                if left > 1 {
                    self.ride_bored = Some(Bored::Waiting { branch, at, left: left - 1 });
                    return;
                }
                let next = bored.branches[branch].get(at + 1);
                match next {
                    Some(next) => {
                        self.ride_bored =
                            Some(Bored::Waiting { branch, at: at + 1, left: rows::row_clock_ticks(next).max(1) });
                        log::info!("his wait hands on: {}", next.state);
                    }
                    None => {
                        self.end_bored_wait(&format!("{}.{} runs its rows out", current.state, "(1)=AC_BREAK_NEXT"))
                    }
                }
            }
        }
    }

    /// Back to the flight, with the wait's clock starting again. Said
    /// out loud, like its start: the pair of lines is what the anchors
    /// and the ear have to go on.
    fn end_bored_wait(&mut self, why: &str) {
        if self.ride_bored.take().is_some() {
            self.ride_idle_for = 0.0;
            self.ride_steer = None;
            log::info!("the wait ends: {why}");
        }
    }

    /// THE SKY HAS A FLOOR AS WELL AS ITS CEILING (the user, 2026-12-10:
    /// "it is possible to fly below map"). Measured on the shipped level
    /// before this word, with the probe
    /// `lion::tests::the_floor_under_a_ride_and_the_distance_a_held_down_
    /// key_gives_it`: a held DOWN key carried the balloon from its own
    /// line at y=210 to y=1 094 in ten seconds — through the bottom of the
    /// picture the level frames (y=400) at 2.2 s, and through the level's
    /// own ground (which stands at y=339…399 under every sampled column of
    /// this level but one) as if that ground were paint, until the level's
    /// own death line at y=900 answered it. THE FLOOR IS THE LEVEL'S, not
    /// a number of this engine's: it is the SURFACE OF ITS OWN COLUMN —
    /// the same `surface_below` query `Ride::Landing` and
    /// `[A_START_LAD1]`'s descent already ask, made from the top of the
    /// sky the ride is let into, so it answers the HIGHEST ground of that
    /// column and the balloon never flies inside a hill — AND the
    /// FRAME'S OWN BOTTOM (`world_size.h`, carried by the terrain built
    /// from it) less the bird-free edge band `creatures::FLOCK_EDGE_
    /// BUFFER_PX`: the
    /// exact sky every drawn flight line of this level is already clamped
    /// inside (`Creature::band_for_line`, the user's own "there should be
    /// some buffer on bottom and on top of level without birds 40px"). The
    /// second line is not decoration: this level's ground runs out for a
    /// few dozen px near x=4 530, where its plates step down, and a ride
    /// over a gap has no surface to stand on — the frame is what keeps it
    /// in the picture. Asked of the flight only: the descent, the set-down
    /// and the mooring keep their own lines, the arena's mooring at y=210
    /// above this level's ground at y=339 exactly as §THE ARENA IS THE
    /// PLATE THE LEVEL LAID UNDER HIS STONE states. CITED, NOT DROPPED:
    /// this clamps the rider's LINE, not the whole balloon — the birds are
    /// clamped whole-body and this body is not, because the level itself
    /// places its balloon with its ladder drawn down through the ground it
    /// moors it over, so art past the frame's bottom is the level's own
    /// picture and what must not leave the frame is the body the player
    /// steers. And every state keeps its own `F`/`T`: this is a clamp at
    /// the level's surface, not a slower descent.
    fn hold_his_ride_on_his_levels_ground(&mut self, terrain: &Terrain) {
        let mut floor = terrain.world_bottom() - self.props.flock_edge_buffer_px;
        if let Some((_, under)) = terrain.surface_below(self.centre, self.props.flock_edge_buffer_px, f32::MAX) {
            floor = floor.min(under);
        }
        if self.foot_line > floor {
            self.foot_line = floor;
            self.speed_down = self.speed_down.min(0.0);
        }
    }

    /// THE CAPS HIS OWN KEYS ASK FOR, on both axes. A HELD forward key is
    /// worth more than the drive: the record's own `T=90` caps the state —
    /// the drive's pace and the view's pace both stay that — and only a key
    /// the PLAYER holds rises above it, because otherwise pressing the key
    /// that opens the state the engine already runs for free is worth 0 px
    /// on screen (the user, 2026-12-08: "when i trying press button to move
    /// forward ballon not run forward, it is only 'pushed' by moving edge of
    /// screen"). THE SAME ASK ON THE OTHER AXIS (the twenty-seventh word,
    /// the same day: "should be possible to faster move up and down"): the
    /// steer states run `F=(0,1000)` under `T=(·,90)`, which reaches its cap
    /// in a tenth of a second, so the only thing a held Up or Down key owned
    /// was that 90 px/s wall. This engine's answer is its own forward law,
    /// mirrored — a key the PLAYER holds rises above its state's cap by the
    /// named `RIDE_VERTICAL_BOOST_PX`. CITED, NOT DROPPED: `T=90` stays the
    /// cap of the STATES themselves — a driven climb, a dive, anything the
    /// level asks of them — and an unheld ride keeps it; only the held key
    /// pays for more, and the pin
    /// `the_rides_keys_answer_with_the_records_own_thrust_and_caps` asks
    /// those numbers with both properties at 0.
    fn caps_his_own_keys_ask(&self, which: Option<RideSteer>, input: &StepInput, cap: [f32; 2]) -> (f32, f32) {
        let (mut cap_x, mut cap_y) = (cap[0].abs(), cap[1].abs());
        if matches!(which, Some(RideSteer::Right)) && input.push > 0 {
            cap_x += self.props.ride_forward_boost_px;
        }
        if matches!(which, Some(RideSteer::Up | RideSteer::Down)) {
            cap_y += self.props.ride_vertical_boost_px;
        }
        (cap_x, cap_y)
    }

    /// THE ROOF IS THE LEVEL'S OWN (`ran.suf` = `20,100,28800`, the
    /// RAN.01 census answer 5): the ride's top edge asks the BODY
    /// BAND against the ceiling line, as `wall_ahead` asks the band
    /// against a side wall. The side faces are the world's own; the
    /// interior walls are not asked here — the answer's roof is the
    /// one the level wrote for the air, and the ground below is the
    /// one the landing asks for.
    /// AND THE SKY HAS THIS ENGINE'S OWN CEILING (the twenty-eighth
    /// word, 2026-12-08: "mayby it is possible to fly higher and
    /// extend up spawn area of birds?"). The height is not invented:
    /// it is the sky the level already frames for its own birds — the
    /// whole picture less the bird-free edge band
    /// (`self.props.flock_edge_buffer_px`,
    /// the same band `Creature::band_for_line` clamps every drawn
    /// flight line into since the twentieth word, and for the same
    /// reason: the level frames a whole body). The flock's spawn area
    /// always reached this sky; only the rider could not, because a
    /// painted line held him below it. CITED, NOT DROPPED: RAN.01's
    /// `ran.suf` writes `20,100,28800`, a ceiling at y=100 — 60 px
    /// below that edge. It stays as paint, and it stays in the records
    /// the ride is handed; what this word refuses is a level's line
    /// holding the rider below the sky his own stream of birds flies,
    /// so the line is asked at no lower than the edge. A line ABOVE
    /// the edge is moot rather than respected — nothing this game
    /// frames, no bird and no rider, flies outside the band.
    fn hold_his_ride_under_the_sky(&mut self) {
        let sky_top = self.props.flock_edge_buffer_px;
        for &(left, right, top) in &self.ride_roof {
            let top = top.min(sky_top);
            if self.centre > left && self.centre < right && self.foot_line - BODY_TOP < top {
                self.foot_line = top + BODY_TOP;
                self.speed_down = self.speed_down.max(0.0);
            }
        }
        if self.foot_line - BODY_TOP < sky_top {
            self.foot_line = sky_top + BODY_TOP;
            self.speed_down = self.speed_down.max(0.0);
        }
    }

    /// THE ARENA TAKES THE RIDE TO THE BEGINNING OF ITS OWN GROUND AND
    /// KEEPS HIM THERE. Not a wall asked of his body: the arena's
    /// beginning is a place the level authored, and what it asks is where
    /// the lion is let out. A ride the LEVEL drove is carried there by its
    /// own forward state (`A_RIGHT_WUL`, in `ride_fly`), held at it when
    /// it arrives, and never let back past the ground the arena stands on
    /// — one line for "with no possibility of go back" and "should at
    /// begining of platfrom" (the user, 2026-12-08), because both name
    /// the same place. Asked of EVERY phase of the ride, the descent and
    /// the set-down included: `[A_RIGHT_WUL]`'s own `T=90` is still in
    /// `speed_across` when `[A_START_LAD1]` begins, and a body carried
    /// down at 90 px/s walks 178 px forward before it touches the ground —
    /// which is the lion coming out in the middle of the platform, not at
    /// its beginning. CITED, NOT DROPPED: his flight's states still move
    /// him on every axis the keys open and with their own `F`/`T`; the
    /// claim is on the x the arena owns, nothing else, and the descent
    /// stays `[A_START_LAD1]`'s own force (`ask_to_be_set_down`, then
    /// `ride_land`). A ride the lion called at a turned crown is not
    /// claimed: the arena's claim is on the ride the LEVEL opened into it —
    /// asked of that, not of who is driving it, because the level may have
    /// handed its own ride to the player on the way (`free_flight_from`,
    /// `ride_fly`) and the ground it belongs to does not change.
    fn hold_his_ride_at_the_arena(&mut self) {
        let (Some((begin, west)), true) = (self.arena_claims_his_ride(), self.ride_of_the_level) else {
            return;
        };
        if self.centre > begin {
            self.centre = begin;
            self.speed_across = 0.0;
        } else if self.centre < west {
            self.centre = west;
            self.speed_across = 0.0;
        }
    }

    /// The line this arena moors its own balloon at, when it moors one
    /// over its own plate AND this is the ride the LEVEL opened into that
    /// sky — the same pairing `hold_his_ride_at_the_arena` asks before it
    /// claims his place. A balloon the lion called at a turned crown
    /// answers nothing here: the chain it ends is the popped one's, on the
    /// ground it was called at.
    fn levels_moor_line(&self) -> Option<f32> {
        self.ride_of_the_level.then(|| self.arena.and_then(|arena| arena.moor_line)).flatten()
    }

    /// THE LINE THE LEVEL'S OWN BALLOON STANDS AT, whichever chain brought
    /// him to it. Where `levels_moor_line` asks which ride the level
    /// opened into its sky — the set-down's question, the fortieth word's
    /// flag — this asks only whether this level moors a balloon over the
    /// plate it fights its bird on, because a moored balloon is moored:
    /// the forty-second word (2026-12-09) asks him to BOARD the balloon
    /// that stands in the air, after his stage is over
    /// ("…baloon not parked in air during animation"), and the level states
    /// that air by the same `BAL` placement — `Arena::moor_line`, its own
    /// `y`. A level that moors nothing over its plate answers nothing, and
    /// the boarding keeps the picture box's foot exactly as it always did.
    fn balloon_mooring_line(&self) -> Option<f32> {
        self.arena.and_then(|arena| arena.moor_line)
    }

    /// THE PLACE HIS LEVEL MOORS THE BALLOON HIS OWN CHAIN WALKS TO —
    /// the `lions_own` placement's own anchor point, taken from the ride's
    /// records when the chain opens (`BalloonRide::moor`; the arena answers
    /// the same placement as `moor_line`). The arena
    /// answers it only while the level's bird holds his stage, because that
    /// is what an arena is; and his chain walks back to that balloon AFTER
    /// the stage, where the arena says nothing at all. Measured at RAN.01
    /// (the forty-third word, 2026-12-09): the boarding chain ran its 46 rows
    /// with no mooring told, and its last word stood him at the foot of the
    /// picture — y=314, 104 px below the line the same rows had just drawn
    /// his balloon at — "baloon with lion when controls back is on the
    /// ground, not in place where animation was finished".
    pub(crate) fn his_balloons_moor(&self) -> Option<(f32, f32)> {
        self.ride_moor
    }

    /// THE SAME CLAIM, ON THE LINE: when this arena moors its own balloon
    /// over its own plate (`Arena::moor_line`), the ride is brought to
    /// that line. LIFTING ONLY: bringing a descent down to the line is
    /// `[A_START_LAD1]`'s own `G=0,200` under its own `T=90,90`, which is
    /// the state the record wrote for exactly that (`ride_land`); this
    /// only ever raises a ride that came to its arena BELOW the line its
    /// own level stands its balloon at, and does it at that same stated
    /// pace — `[A_FLY_WUL]` and `[A_START_LAD1]` write the same `T=90,90`,
    /// read from the record, never a number this engine keeps. A level
    /// that moors nothing lifts nothing.
    ///
    /// WHY THE RIDE IS HELD AND NOT SETTLED (the user, 2026-12-09:
    /// "baloon should stay in air"): the level's own balloon picture at
    /// this plate is that placement, and his ride's set-down art is the
    /// same 62×206 sheet at the same anchor row — the engine hides the
    /// placement while he rides and hands it back at the end of his chain
    /// (`machinery::answer_the_mounts_picture`), so one line for both, or the
    /// balloon visibly moves at the hand-back. Holding it is also what the
    /// record's own set-down asks: `[A_LADOW]` writes `F=0,0 G=0,0`, no
    /// motion at all, and its frames carry the ladder down by themselves
    /// (`Ride::GettingOff`).
    fn hold_his_ride_at_the_mooring(&mut self, records: &BalloonRide) {
        let Some(line) = self.levels_moor_line() else { return };
        if self.foot_line <= line {
            return;
        }
        let pace = records.fly.physics.as_ref().map_or(0.0, |ph| ph.cap[1].max(0.0));
        let step = pace * PHYS_DT;
        self.foot_line = if self.foot_line - line <= step { line } else { self.foot_line - step };
        self.speed_down = 0.0;
    }

    /// Whether the ride is standing at its level's mooring this tick —
    /// the answer that ends `[A_START_LAD1]` where a mooring is told, in
    /// place of the ground (`ride_land`). Exact, because `ride_land`
    /// meets the line exactly.
    fn at_his_levels_mooring(&self) -> bool {
        self.levels_moor_line().is_some_and(|line| (self.foot_line - line).abs() < 0.001)
    }

    /// THE CHAIN ENDS WITH HIM STANDING: `[A_LADOW]`'s last row draws him
    /// at the foot of his own ladder, so the body goes to the level's
    /// ground the ladder is reaching — the plate `ran.blk` lays at y=339.
    /// How far the ladder reaches is the level's own answer when one is
    /// told (`Arena::ground_line`); with no arena, it is the same reach
    /// that ends a ride at level ground anywhere else in this game
    /// (`props.ride_ground_reach_px`). The stand's own `[A_STAY]` writes
    /// `G=0,0`, no falling in it, so this is the one place the descent can
    /// be finished: a body left at the mooring would stand there in the
    /// air for the rest of the level. A body the ground already holds is
    /// left exactly where it is, and a body over no ground at all is left
    /// to fall the way the stand itself falls.
    fn stand_at_the_ground_his_ladder_feet_reach(&mut self, terrain: &Terrain) {
        if self.grounding.is_some() {
            return;
        }
        let down_to = self.arena.map_or(self.foot_line + self.props.ride_ground_reach_px, |arena| arena.ground_line);
        let Some((surface, line)) = terrain.surface_below(self.centre, self.foot_line - 0.01, down_to) else {
            return;
        };
        self.foot_line = line;
        self.speed_down = 0.0;
        self.grounding = Some(surface);
    }

    /// `[A_START_LAD1]`: `G=0,200` under its own cap, and its
    /// `(1)=K_GEN2` row asks the landing word again — the ask must
    /// still stand when the descent ends. The word goes at
    /// `[A_LADOW]`, which ends `unlock,ldir`: he is down and out.
    ///
    /// WHERE THE DESCENT ENDS IS WHERE HIS LEVEL MOORS THAT BALLOON (the
    /// user, 2026-12-09, at RAN.01's boss: "currently baloon first land
    /// on groud and when lion throw ladder baloon rises, baloon should
    /// stay in air and ladder should reach ground"). Measured before this
    /// law: the chain let `[A_START_LAD1]` carry the body to the plate at
    /// y=339, and `[A_LADOW]`'s frames are drawn at the body's anchor, so
    /// the balloon's own art stood ON the rock — its ladder rows drawn
    /// under the ground — and at the last row the level's OWN moored
    /// balloon (`BAL_RAN` at (14 520,210), which `lib::answer_the_mounts_-
    /// picture` has been hiding since he boarded) came back 129 px higher:
    /// the balloon landing, then rising, exactly as the word says. So the
    /// descent ends at `Arena::moor_line`, the line that placement states,
    /// and the set-down runs there: `[A_LADOW]`'s frames keep their anchor
    /// at row 105 while their height grows from 107 to 206 — the record's
    /// own picture is the ladder going down to the level's ground and the
    /// lion coming down it, the balloon never moving. CITED, NOT DROPPED:
    /// `G=0,200` still brings him down, its `T=90,90` still caps that
    /// descent, and `(1)=K_GEN2` still re-asks the word; a set-down with
    /// no mooring told — a balloon that popped anywhere else in the level,
    /// a level that moors nothing at its arena — ends at the ground as it
    /// always did, which is what the chain's own test pins. The level's
    /// own moored art reaches y=312 and its `ran.blk` plate stands at
    /// y=339, 27 px below its ladder's foot: that gap is the level's own
    /// drawing, and this engine keeps the level's line for the balloon and
    /// the level's ground for the body (`stand_at_the_ground_his_ladder_-
    /// feet_reach`), which is the reading that leaves neither of them in
    /// the wrong place.
    fn ride_land(&mut self, records: &BalloonRide, input: &StepInput, terrain: &Terrain, world_width: f32) {
        let (push, cap_x, cap_y) = records
            .land
            .physics
            .as_ref()
            .map_or((0.0, 0.0, 0.0), |ph| (ph.gravity[1].max(0.0), ph.cap[0].max(0.0), ph.cap[1].max(0.0)));
        self.speed_down = (self.speed_down + push * PHYS_DT).min(cap_y);
        self.speed_across = (-cap_x).max(self.speed_across).min(cap_x);
        let above = self.levels_moor_line().is_some_and(|line| self.foot_line < line);
        self.step_move(terrain, world_width);
        if let Some(line) = self.levels_moor_line() {
            if above && self.foot_line >= line {
                // THE LINE IS MET, NEVER PASSED: `[A_START_LAD1]`'s own
                // descent crossed it on this tick, so it is met exactly —
                // which is what answers the state here (`at_his_levels_
                // mooring`), in place of the ground.
                self.foot_line = line;
                self.speed_down = 0.0;
            } else {
                // …and a ride that came to its arena BELOW its level's
                // balloon is raised to its mooring at the ride's own pace
                // before the ladder is asked to go down.
                self.hold_his_ride_at_the_mooring(records);
            }
        }
        let moored = self.at_his_levels_mooring();
        // WHERE A MOORING IS TOLD, THE MOORING IS THE ANSWER — a ride that
        // was flown down onto its own deck is lifted back to it
        // (`hold_his_ride_at_the_mooring`) before its ladder is asked to go
        // down, so the balloon is never set on the rock at the plate its own
        // level stands it at. Everywhere else the ground answers, as it
        // always did.
        let answered = if self.levels_moor_line().is_some() { moored } else { self.grounded() };
        if answered && self.landing_asked {
            self.landing_asked = false;
            self.speed_across = 0.0;
            self.speed_down = 0.0;
            log::info!(
                "{}: {}",
                if moored {
                    "the level's own balloon stands over this plate: the ride is set down AT its mooring and its ladder goes down to the ground"
                } else {
                    "the ground answers and he steps out"
                },
                records.set_down.state
            );
            // ITS ROWS AT THE CLOCK EVERY OTHER AUTHORED STATE HERE RUNS
            // AT. `[A_LADOW]` writes 46 rows of 400 ms — 18.4 s at the
            // face value — and this engine runs them at `TIME_FEED_SCALE`,
            // the ÷4 the `.MOV` row grammar is written at (rows.rs §the
            // two feeds), the same reading `look_tempo` gives the look
            // gestures after the same complaint about the same feel. CITED,
            // NOT DROPPED: every row still runs, in order, once; the state
            // and its art still end on the same tick. The word is the
            // forty-first (2026-12-09): "at begining of boss fight
            // animation of lion that leaving baloon jest to slow".
            self.ride = Some(Ride::GettingOff {
                left: rows::state_ticks(&records.set_down, rows::TIME_FEED_SCALE).max(1),
                held: keys_verb(input),
            });
        }
    }

    /// THE ARENA HOLDS HIS WALK TO ITS TWO ENDS WHILE HIS STAGE RUNS
    /// (the thirtieth word, 2026-12-08: "movement area left and right
    /// should be limited during boss fight"). The arena's own law already
    /// says its limits are the two ends of the plate the level drew —
    /// the sixteenth word took the level's inner faces out and named
    /// exactly these ends instead, in the same words ("only limiting
    /// moving area"); the balloon has answered its claim since the
    /// thirteenth. What was missing was the lion's body on foot: while
    /// the stage waits or runs and his feet are on that plate, the ends
    /// answer his walk as standing faces answer any other — a body's
    /// half inside each end, speed to zero at the line, no pose asked
    /// (these are not the level's wall records; no `AC_BLOK` stands
    /// here). When the stage ends the arena is not told any more and
    /// the level's ground runs its own life again. A walk that meets one
    /// of these lines is at the line, exactly as a walk that meets a
    /// standing wall is at its face — never a refusal of the move.
    pub(crate) fn held_to_his_arena(&mut self) {
        if let Some(arena) = self.arena.filter(|arena| arena.under_him) {
            let (west, east) = (arena.west + BODY_HALF, arena.east - BODY_HALF);
            if self.centre < west || self.centre > east {
                self.centre = self.centre.clamp(west, east);
                self.speed_across = 0.0;
            }
        }
    }
}
