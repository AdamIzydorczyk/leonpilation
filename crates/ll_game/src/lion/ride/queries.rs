//! Read-only state queries and external triggers for balloon rides, mount
//! rides, and level-finish sequences.

use super::super::{BODY_HALF, Bored, Facing, Lion, PHYS_DT, StepInput};
use super::{Arena, BalloonRide, FinishLeg, MountRide, Ride, RideSteer};
use crate::items::ItemKind;
use crate::playback::Animator;
use crate::rows::{self, Tempo};
use crate::terrain::Terrain;
use ll_format::manifest::StateTimeline;

// ── The ride's answers to the rest of the game ────────────────────
// What the ride tells the others — the balloon asked for, the ride
// driven or owned by the level, the arena and free-flight tells, the
// playback and the signals taken up. Moved verbatim by the ride-
// accessors split (2026-12-12), same visibility as before; method
// names resolve through `Lion` itself, so no caller or path changed.
impl Lion {
    /// The turned crown asking HIS record: `call_balloon` opens the ride
    /// the level's lion states author (the RAN.01 census answer 5/6), and
    /// takes the kit the load read whole — a level whose lion writes no
    /// such chain has no kit, and no ride is invented. The ask comes from
    /// `combat::answer_the_crowns`: the same meet signal, asked of
    /// whoever's record listens. The chain may be called standing on the
    /// ground and never in the middle of another state — its first link
    /// is the STAND answering `K_GEN1`, so every state that is not the
    /// stand refuses it, exactly as `start_walkman` refuses; unlike the
    /// radio it does not ask him to be still, because the crown is
    /// reached mid-walk and the records raise it there.
    ///
    /// And it may be called AGAIN. The ride is a cycle, not a run: the
    /// stand `[A_STAY]` answers `A_MA_KORONE(1)=K_GEN1` with no gate and
    /// no counter, so it answers the meet every time the meet stands, and
    /// the chain it opens ends at that same stand — `[A_LADOW]`'s one
    /// transition is `A_STAY(1)=AC_BREAK_NEXT`. Nothing in `LEW.RAN`
    /// spends a balloon or the chain, and the recordings show the cycle
    /// the way the states write it: land, walk, fly again (the film
    /// reading, docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01, Q2,
    /// 2026-12-07). What this engine read before — a `ride_used` flag,
    /// "the record places it once" — was its own, and no record was
    /// cited, because none says it.
    pub fn call_balloon(
        &mut self,
        kit: &BalloonRide,
        mount_box: (f32, f32, f32, f32),
        roof: &[(f32, f32, f32)],
    ) -> bool {
        if self.ride.is_some()
            || self.death_ticks > 0
            || self.departure_ticks > 0
            || self.departed
            || self.dive_ticks > 0
            || self.diving_out()
            || self.chisel_ticks > 0
            || self.hit_ticks > 0
            || self.fight_phase != 0
            || self.pry_ticks > 0
            || self.throwing()
            || self.climbing
            || self.wind_tool.is_some()
            || self.walkman.is_some()
            || !self.grounded()
        {
            return false;
        }
        let toward_left = (mount_box.0 + mount_box.2) * 0.5 < self.centre;
        self.ride_records = Some(kit.clone());
        self.ride_mount = Some(mount_box);
        self.ride_moor = kit.moor;
        self.ride_roof = roof.to_vec();
        self.landing_asked = false;
        self.ride_steer = None;
        self.ride_boarded = false;
        self.ride_auto = false;
        self.ride_of_the_level = false;
        self.ride_idle_for = 0.0;
        self.ride_bored = None;
        self.ride_bored_shown = 0;
        self.ride_owed = false;
        self.ride = Some(Ride::Wearing { left: rows::row_clock_ticks(&kit.wear).max(1), toward_left });
        // Standing still when the state opens, as every `_PR`-less
        // one-shot here is: the walk's own `G` puts the speed back.
        self.speed_across = 0.0;
        log::info!(
            "the turned crown asks his own record: {} puts it on and calls the balloon {}",
            kit.wear.state,
            if toward_left { "on his left" } else { "on his right" }
        );
        true
    }

    /// Open the level's ride IN THE AIR: the level itself puts him on
    /// his balloon at the spot its descriptor names, and the flight runs
    /// driven — STAGE ONE OF THE SKY (the user, 2026-12-07, at RAN.01:
    /// "balloon should go forward without pressing button, only possible
    /// is controlling up and down"). The record it overrules, cited and
    /// never dropped: RAN's own chain opens the ride at a turned crown,
    /// walked to at `A_GO_TO_BALON` (`G=400,0`), and §ON FILM Q1 first
    /// kept that opening at the spawn the descriptor states; the both
    /// recordings' first frames show the balloon aloft, and the user's
    /// word is the product law (playability over the literal reading,
    /// AGENTS.md invariants). Nothing here invents motion: the drive is
    /// `[A_RIGHT_WUL]`'s own `F=1000,0` under its own `T=90`, asked by
    /// the engine instead of `K_FWD`, and the roof, the corridor and the
    /// way down are the records' exactly as `call_balloon` runs them.
    /// The mount goes out of the world's picture on the first tick, as
    /// at a boarding (`take_ride_boarded`).
    pub fn open_ride_in_air(
        &mut self,
        kit: &BalloonRide,
        mount_box: Option<(f32, f32, f32, f32)>,
        roof: &[(f32, f32, f32)],
    ) {
        self.ride_records = Some(kit.clone());
        self.ride_mount = mount_box;
        self.ride_moor = kit.moor;
        self.ride_roof = roof.to_vec();
        self.landing_asked = false;
        self.ride_steer = None;
        self.ride_auto = true;
        self.ride_of_the_level = true;
        self.ride_idle_for = 0.0;
        self.ride_bored = None;
        self.ride_bored_shown = 0;
        self.ride_owed = false;
        // His balloon is drawn by HIS art from the first tick, exactly
        // as it is from the arrival hitch of a walked chain.
        self.ride_boarded = true;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        self.grounding = None;
        self.ride = Some(Ride::Flying);
        log::info!(
            "the level opens on his own balloon: {} runs driven, {} up and down steer him, and his one health stands at {}",
            kit.fly.state,
            kit.steer_up.state,
            self.energy as i64
        );
    }

    /// Whether the balloon ride is what carries him: the meet law of the
    /// balloons asks this (while riding, a balloon he reaches pops
    /// whatever his energy — a ride that cannot end is unplayable), and
    /// so does every reader that must not ask a riding lion to jump.
    pub fn riding(&self) -> bool {
        self.ride.is_some()
    }

    /// Whether the ride carrying him is one the LEVEL opened and drives —
    /// stage one of the sky (see `open_ride_in_air`). What that changes
    /// is who asks the forward word and what may end the ride: a driven
    /// ride ends at a spent life or the level's edge, never at a pickup it
    /// flies past.
    pub fn ride_driven(&self) -> bool {
        self.ride.is_some() && self.ride_auto
    }

    /// Whether the ride carrying him is the one the LEVEL opened in its own
    /// sky (`open_ride_in_air`) rather than a balloon he called at a turned
    /// crown — WHICH ride it is, for its whole life. Asked by the arena's
    /// claim, which is on that ride and not on any other, and named by the
    /// balloon meet when it refuses that meet's landing word, so the log
    /// says which ride the record is being refused at. (The meet used to
    /// branch on this and end only the called ride, on its record's
    /// `A_DEAD` word; the word of 2026-12-10 — "Never end the ride at a
    /// balloon" — made the meet one rule for both, and what ends either
    /// chain is the level's own: the plate, the crowns, the far face.) It
    /// is NOT [`Lion::ride_driven`]: since the volcano band
    /// hands the level's own ride to the player's keys
    /// (`whose_hands_his_ride_is_in`), that ride is not being driven inside
    /// the band, and the meet that read itself off the driving set a health
    /// balloon's ride down in the middle of the erupting volcanoes (the user,
    /// 2026-12-09: "i pressing key down to fly in direction of healt restore
    /// baloon, and after that lion go out") — the first of the two readings
    /// that word refused, and the second refused the rest of it. Pinned by
    /// `combat::tests::a_health_balloon_in_the_levels_free_sky_fills_and_the_ride_goes_on`.
    pub(crate) fn ride_is_the_levels_own(&self) -> bool {
        self.ride.is_some() && self.ride_of_the_level
    }

    /// What the level's own drive asks the VIEW to run at, while a drive
    /// the level opened is flying: the pace the ride's OWN record caps
    /// its forward state at — `[A_RIGHT_WUL]`'s `F=1000,0` under its
    /// `T=90` — and, when the level is HOLDING the ride, where that ride
    /// stands in the picture: a share of the view's width. A drive that
    /// is asked and answers with no forward speed is a drive against a
    /// face of the level's ground, and the view stops with it instead of
    /// pushing the ride through the rock — at the balloon's carry share
    /// ([`follow::RIDE_CARRY_VIEW`]). A ride a crown called has no pace
    /// of its own — the player's keys run it and the view follows him
    /// there as it does on foot.
    pub fn ride_drive(&self) -> Option<(f32, Option<f32>)> {
        // THE MOUNT RIDE IS A DRIVE THE LEVEL HOLDS: it runs at the
        // engine's pace (`MOUNT_RIDE_SPEED`, its header carries the
        // citation) and never lets go. It stands in the MIDDLE of the
        // picture, not at the balloon's carry line: the owner's word at
        // the seahorse of 2026-12-16, cited at
        // `follow::MOUNT_RIDE_CARRY_VIEW` — the view is to be centred
        // on the pair through the mounting rows and the run alike, and
        // the smoothing every camera move already runs with is what
        // makes that coming fluent (`follow::FollowCam::
        // set_levels_drive`, asked every frame at `lib`'s one call).
        if self.mounted.is_some() {
            return Some((self.props.mount_ride_speed, Some(self.props.mount_ride_carry_view)));
        }
        if !self.ride_auto || !matches!(self.ride, Some(Ride::Flying)) {
            return None;
        }
        // THE DRIVE ENDS WHERE THE LEVEL'S ARENA BEGINS. The level's own
        // bird waits on authored ground; the line that ground begins at is
        // the level's, and from there the picture has one thing to look at
        // — the balloon the player is steering (the user, 2026-12-08:
        // "since achive stage with volcanos throving lava auto camera move
        // should be stopped and camera should follow controled baloon").
        // CITED, NOT DROPPED: the drive is `[A_RIGHT_WUL]`'s own record,
        // and its rows run for a ride the arena has not taken; the arena
        // answers its `K_FWD` with nothing.
        if self.arena.is_some() {
            return None;
        }
        // …AND THE DRIVE ENDS AT THE CROWN THE LEVEL HANGS BEFORE ITS
        // VOLCANOES, one stage earlier than its arena, and starts again at
        // the crown it hangs past them: `whose_hands_his_ride_is_in` puts the
        // ride in the player's
        // hands between those two lines and back in the level's past them,
        // so `ride_auto` — and this answer — follow the band. The user asked
        // for exactly that picture (2026-12-08: "before volcanos with lava
        // segment autoscroll level should stop", and after a first reading
        // that stopped only at the arena: "camera still autoscroll on
        // vulcanos with lava segment"; and the same day for the far end:
        // "next auto camera move should back after end of vulcanos with
        // lava"). The lines are the level's own record —
        // `world::level_records::the_lava_bands_two_lines` reads them as the
        // crowns it hangs at the ends of that ground: RAN.01's `KORONA` at
        // x=12 760, 170 px before its first volcano machine, and its
        // `KORONA` at x=16 100, 165 px past its last (the user's next words
        // of the same sitting named those landmarks: "precisly after first
        // crown checkpoint after vulcans auto scroll should back", and "it
        // works in wrong place, to late, camera scroling now stop near to
        // baloon during vulcano eruption, should earlier, before checkpoint
        // crown").
        // CITED, NOT DROPPED: `[A_RIGHT_WUL]`'s rows run to the level's
        // own edge and are not touched here; what is taken is who ASKS
        // them. A held forward key is worth the drive again
        // (`RIDE_FORWARD_BOOST_PX`, this repository's fifteenth word), so
        // the band is crossed at the same pace — by the player.
        let pace = self.ride_records.as_ref()?.steer_right.physics.as_ref()?.cap[0].abs();
        // The balloon's own carry line, and only while the level holds
        // it — a drive answered with no forward speed is the ride
        // standing on a face of the level's ground.
        Some((pace, (self.speed_across == 0.0).then_some(self.props.ride_carry_view)))
    }

    /// What the level's own bird's arena asks of this tick — said by the
    /// caller every tick, which is the only party that can know it: it is
    /// which animal of the level waits on which ground. `None` takes the
    /// ask back. See [`Arena`].
    pub(crate) fn tell_of_the_arena(&mut self, arena: Option<Arena>) {
        self.arena = arena;
    }

    /// Say where this level stops driving the ride and where it starts
    /// again: the two crowns it hangs at the ends of the ground its own
    /// volcano class stands on (`world::level_records`, which reads the
    /// level's placements). Said by the caller, like the arena, because a
    /// level's placements are not a thing this body carries.
    pub(crate) fn tell_of_his_free_flight(&mut self, from: Option<f32>, until: Option<f32>) {
        self.free_flight_from = from;
        self.driven_again_from = until;
    }

    /// The arena's claim on the balloon's x while it holds one:
    /// `(the place it is taken to and set down at, the line it does not
    /// cross back over)`. Asked by the ride itself — `hold_his_ride_at_the_arena`,
    /// which is the only thing that speaks about the x the arena owns, and
    /// `ride_fly`, which asks how far its own forward state may run.
    pub(crate) fn arena_claims_his_ride(&self) -> Option<(f32, f32)> {
        self.arena.map(|arena| (arena.begin, arena.west))
    }

    /// Whether the ride the level drove has reached the place the arena
    /// set it down at — the only place the engine then asks its landing
    /// word (`ask_to_be_set_down`, and the caller that raises it).
    pub(crate) fn ride_at_the_arena_beginning(&self) -> bool {
        self.arena.is_some_and(|arena| self.centre >= arena.begin)
    }

    /// Whether the lion's feet stand on the ground of the level's own
    /// bird's arena. There the stage is fought on foot — walk, strike and
    /// throw — and no jump and no look (the user, 2026-12-08: "lion
    /// shouldnt jump on the ground", and 2026-12-10: "lion during boss
    /// fight shouldnt have possibility of jump and looking up and down";
    /// read where they were said, at the volcano stage — the hop refuses
    /// at `step_bodies`, the look keys at `step_climb`).
    pub(crate) fn stands_on_the_levels_arena(&self) -> bool {
        self.arena.is_some_and(|arena| arena.under_him)
    }

    /// Whether the picture running right now IS his balloon's own drawing
    /// — the one the ride chain runs the balloon through: `[A_LADOW]`,
    /// the set-down, and `[A_GO_BALON]`, the boarding state whose 46 rows
    /// are the same drawing run backwards (`ride_playback`, and the forty-
    /// second word's law at `present::parked_balloon_sprite`: "the ladder
    /// is not part of a parked balloon: it is the thing that goes DOWN
    /// when he leaves and comes back up when he boards, and both of those
    /// are HIS states"). The two states name ONE sheet in the
    /// level's own record (`RAN.01: uj11`), so the sheet the running state
    /// carries answers it and no state name is written here. His own body
    /// art — the flight's `A_FLY_WUL`, the crown, the walks to the
    /// balloon — is not the balloon's picture and keeps the foot line.
    pub(crate) fn runs_his_balloons_picture(&self, sheet: &str) -> bool {
        self.ride.is_some()
            && self
                .ride_records
                .as_ref()
                .is_some_and(|records| !records.set_down.sheet.is_empty() && records.set_down.sheet == sheet)
    }

    /// Whether he is standing OUTSIDE his balloon while its picture runs.
    /// The boarding chain — `[A_GO_BALON1]`, then `[A_GO_BALON]` — is the
    /// half he walks to it on foot: its rows are counted while his feet are
    /// still the level's plate, and the lift to the mooring either runs at
    /// the ride's own pace or answers nothing at all, because the arena that
    /// states the mooring stops being stated once the level's bird is down
    /// (`crate::bird_plate`, its plate reading asks the bird's own stage,
    /// measured: the boarding after his fight runs with no arena at all). The
    /// balloon is not with him in those rows: it stands where the level
    /// moored it — `Arena::moor_line` says that to the physics,
    /// `Lion::his_balloons_moor` to the picture. So the balloon's
    /// picture hangs at its mooring here, and hung at his feet instead it
    /// drew the ladder and the rope's anchor inside the rock under him (the
    /// forty-third word, 2026-12-09: "second animation is below map").
    pub(crate) fn stands_outside_his_balloon(&self) -> bool {
        matches!(self.ride, Some(Ride::Boarding { .. }))
    }

    /// A signal word from an object's own state — the popped balloon's
    /// `A_DEAD` writes `GEN K_GEN2` at its row 6 on RAN.01. It reaches
    /// only a chain whose flight names that word as the way to the
    /// landing, and it LATCHES: the flight asks `(1)=K_GEN2`, the
    /// landing asks `(1)=K_GEN2` again, and nothing but `[A_LADOW]`
    /// clears it — the key-map law these conditions have always run by.
    pub(crate) fn balloon_signal(&mut self, word: &str) {
        if let Some(records) = &self.ride_records
            && records.fly.transitions.iter().any(|(target, _, cond)| cond == word && *target == records.land.state)
        {
            self.landing_asked = true;
        }
    }

    /// The level's own walking ground rises under a ride that is carrying
    /// him, and the level's own bird — the one whose leaf writes a fight
    /// of its own — waits ahead on it: the engine asks the flight's OWN
    /// landing word, and the chain lands him and lets him out. RAN.01's
    /// stage is what this is for (the user, 2026-12-07: "The camera
    /// should also stop before the boss fight; in the middle of the lava
    /// volcanoes, the character should get out of the balloon").
    ///
    /// CITED, NOT DROPPED: that flight's record leads `[A_FLY_WUL]` to
    /// `[A_START_LAD1]` on `K_GEN2`, a word the shipped records raise from
    /// the popped balloon's `A_DEAD` row 6 — a raiser this engine now refuses
    /// for any lion who is riding, since the word of 2026-12-10 ("Never end
    /// the ride at a balloon", §A HEALTH BALLOON ENDS NO RIDE in
    /// docs/engine-conventions.md); the balloon's pop keeps its rows, its art
    /// and its spend, and raises the word only at a lion on foot. So while a
    /// ride carries him this is the word's raiser. The word, the landing
    /// state and the
    /// set-down stay the record's to the row; what is this engine's is
    /// raising it, exactly as `ride_fly` already raises the flight's own
    /// `[A_RIGHT_WUL]` when nothing is held. Nothing here reads the
    /// ground: the caller asks this when the level's own ground and its
    /// own bird answer together, and `[A_START_LAD1]`'s own `G=0,200`
    /// is what brings him down to it. Answers `true` the once it raises
    /// the word — the caller says its piece on that, not every tick it
    /// asks again while the descent runs.
    pub(crate) fn ask_to_be_set_down(&mut self) -> bool {
        let Some(records) = &self.ride_records else { return false };
        if !matches!(self.ride, Some(Ride::Flying)) || self.landing_asked {
            return false;
        }
        let Some((_, _, word)) = records.fly.transitions.iter().find(|(target, _, _)| *target == records.land.state)
        else {
            return false;
        };
        log::info!(
            "the level's own ground and its own bird are under the ride at ({:.0},{:.0}): the flight's own \
             word {word} lands him",
            self.centre,
            self.foot_line
        );
        self.landing_asked = true;
        true
    }

    /// Take the word that his balloon is now drawn by HIS art, not the
    /// placement's still picture: set at the boarding, read once by the
    /// caller, which takes the placement out of the world.
    pub(crate) fn take_ride_boarded(&mut self) -> bool {
        std::mem::take(&mut self.ride_boarded)
    }

    /// Take the word that his balloon is the world's picture again: set
    /// when the chain ends — the set-down's rows running out, or the fall
    /// that ends a ride for good — read once by the caller, which puts
    /// the placement back. The cycle needs it: the next ride is walked to
    /// the same balloon (`call_balloon`).
    pub(crate) fn take_ride_ended(&mut self) -> bool {
        std::mem::take(&mut self.ride_parked)
    }

    // ── The mount ride: the second ride, run on the gait ─────────────
    // Nothing here is the balloon's chain: the phases the mount has are
    // met and driven. The picture is the mount's own machine, the body
    // is the level's own gait, and what this engine adds is the drive
    // and the wall it passes through — every one of those named at its
    // record in `docs/engine-conventions.md`.

    /// The mount this level placed, if it placed one whole
    /// (`load_mount_ride`), handed over at the load like the swim
    /// medium (`world::World`).
    pub(crate) fn set_his_mount(&mut self, mount: MountRide) {
        self.his_mount = Some(mount);
    }

    /// WHAT THE BELT'S CORNER SLOT HOLDS, SAID EVERY TICK: the kind is
    /// the world's (`items::Inventory::selected`), what its key asks is
    /// the level's and the body's. The one word stands beside the
    /// mount's mark for the same reason a placement and a kit are not a
    /// thing the body model carries. Two laws answer it: the pose gate
    /// (`fire::FireFamily::asks_with_the_slot_in_hand`) and the meet at
    /// the top of this file.
    pub fn tell_of_his_tool(&mut self, held: Option<ItemKind>) {
        self.held_tool = held;
    }

    /// The belt frame the kind in his hand paints — `None` for a hand
    /// holding nothing with a frame (empty, the fruit, the scepter).
    pub(crate) fn slot_in_his_hand(&self) -> Option<usize> {
        self.held_tool.and_then(ItemKind::tools_frame)
    }

    /// The placement he is riding, if he is riding one — asked by the
    /// draw (the mount's picture rides at his feet) and by the
    /// machine's own law that keeps its rows running.
    pub fn mounted_on(&self) -> Option<usize> {
        self.mounted
    }

    /// Whether the ride's picture IS the lion's own finish rows — the
    /// seated pair, animal and rider drawn as one figure. A level that
    /// states this end seats him at the meet (2026-12-13) and its
    /// `A_FINISH_LEVEL` cells carry the animal (ENA.03's sheet `0021`,
    /// read at the baked frames); the bare mount's sprite must not
    /// stand at his feet under a picture that already contains it.
    pub(crate) fn ride_draws_his_own_pair(&self) -> bool {
        self.mounted.is_some() && self.finishing.is_some()
    }

    /// The one horizontal origin his level's end-sheet rows are all
    /// drawn at (`LevelFinish::pair_registration`) — asked only while
    /// those rows are the picture (`Lion::running_his_levels_end_on`).
    pub(crate) fn his_levels_end_registration(&self) -> Option<i32> {
        self.his_finish.as_ref()?.pair_registration
    }

    /// The mount placement goes out of the world at the meet, like
    /// the balloon at its boarding (`take_ride_boarded`): the picture
    /// now runs at his body, and the placed one drawn there too would
    // stand his mount in the water twice.
    pub(crate) fn take_mount_boarded(&mut self) -> Option<usize> {
        std::mem::take(&mut self.mount_boarded).then_some(self.mounted).flatten()
    }

    /// The ride, run as the gait with the level's drive under it. The
    /// gait owns the vertical, the art and the hit-through law exactly
    /// as the level authored them (`step_swimming` — the medium law
    /// already keeps running under a reaction, which is this ride's
    /// hit rule too: no hit pose interrupts the ride, and the drive
    /// does not wait for one); the ride owns the way east, at the
    /// pace its header cites, and the gait's face law is set aside
    /// for the driven body inside `step_swimming` itself — the one
    /// wall this corridor has stands where the level put its own
    /// mount, and the ride is the only way through the level wrote.
    pub(crate) fn step_mount(&mut self, input: &StepInput, terrain: &Terrain, world_width: f32) -> bool {
        // THE RIDE RUNS EAST AND ONLY EAST: the level built its wall
        // across the whole world height (ENA.03's `blokady=` x=5 170,
        // y 0..1000, measured) and placed its mount on the near side
        // of it — the corridor has one way in, and the direction the
        // ride's art reads is its way out. CITED, NOT DROPPED: the
        // ride takes the direction keys' push back (`gait.push = 0`)
        // while keeping up/down — the same forward-key reading the
        // balloon's drive keeps (`open_ride_in_air` raises `[A_RIGHT_
        // WUL]` for the level), applied to a body the level carries.
        // THE PAIR FACES WHERE IT IS GOING — the level's right edge.
        // Its own `A_FINISH_LEVEL`/`A_CHANGE_LEVEL` cells are authored
        // left-facing (the snout reads left in every frame, measured at
        // the baked sheet 2026-12-16), so `present::lion_mirrored` turns
        // them by this facing to ride rightward; nothing else of the
        // lion's art is read that way and `running_his_levels_end_on`
        // scopes the exception to exactly those two states.
        self.facing = Facing::Right;
        // THE SIT AND THE MOVE ARE TWO BEATS: while the pair is still
        // climbing on (`still_boarding_the_mount` — the getting-on
        // frames the owner asked be kept apart from the riding) the mount
        // neither drives nor drifts: it stands at the meet, and the
        // pair's place is the animal's. Only the seated cycle moves the
        // body, east at the pace its header cites.
        let boarding = self.still_boarding_the_mount();
        let mut gait = *input;
        gait.push = 0;
        // THE RIDE IS THE DRIVE. The control order of 2026-12-16 gates
        // the gait's body on the swim key (`gait_intent`) — that is the
        // lion driving HIMSELF; a body the level carries is driven by
        // the mount at its constant, so the ride asks the gait's
        // vertical always, exactly as it did before that order, and
        // the direction keys keep their steer at it.
        gait.jump_held = true;
        let from = self.centre;
        self.step_swimming(&gait, terrain, world_width);
        // THE FACE THIS RIDE RUNS TO: the east face of the region the
        // level stands at its own corridor mouth (`MountRide::corridor_
        // face` — ENA.03's band at (5 170,0,5 300,1000), so the face is
        // x=5 300), or the world's own face where the level places no
        // such region. The body stops a half-width short of it.
        let ride_face =
            self.his_mount.as_ref().and_then(|mount| mount.corridor_face).unwrap_or(world_width).min(world_width);
        let ride_limit = (ride_face - BODY_HALF).max(BODY_HALF);
        if boarding {
            // THE MOUNT STANDS ITS GROUND WHILE THE PAIR CLIMBS ON. The
            // half-law of the same day only withheld the DRIVE, and the
            // water then carried the pair east at ~0.8 px a step — some
            // 300 px crossed while the getting-on frames still ran, so the
            // pair slid away from the animal's own place while its art
            // still showed it climbing on (the owner at the window,
            // 2026-12-16: the two read out of sync). The body holds at
            // the meet until those rows are out; only the seated cycle
            // moves it. The pair's place while climbing on IS the mount's.
            if let Some((held_centre, held_line)) = self.boarded_at {
                self.centre = held_centre;
                self.foot_line = held_line;
            }
            self.speed_across = 0.0;
        } else {
            let drive = self.props.mount_ride_speed;
            self.centre = (from + drive * PHYS_DT).clamp(BODY_HALF, ride_limit);
            self.speed_across = drive;
        }
        // THE RIDE ENDS AT THAT FACE, and that face owns the rows' one
        // exit. The pair swims east from the meet at the pace its header
        // cites, the map scrolling under it, and there the seated pair's
        // rows — started at the meet, `seat_the_pair_at_the_meet`, the
        // sit first and the riding cycle after it — walk their ONE
        // recorded exit: `[A_CHANGE_LEVEL]`, the change itself, whose
        // ending raises the level's word (`step_finish` →
        // `combat::answer_the_levels_endings`) and the same door the
        // departure and the death-word raise, the `level_end` film and
        // the chain included. CITED AS REPLACED, the reading of the same
        // day this follows: the level's own edge, its `world_size` face
        // (x=7 500 for ENA.03, some twenty seconds of riding) — the
        // owner's word at the window that day, drawn with his hand
        // across the picture at the meet, is the END OF THAT LINE: the
        // ride ends near where the reins were used, at the corridor's
        // own mouth (docs/JOURNAL.md, 2026-12-16). CITED AS REPLACED in
        // turn, the earlier mark this engine read: the question box the
        // level stood east of its mount (its `SURPRISE` at (6 515,160),
        // `MountRide::arrival` cited as replaced, the word of 2026-12-13
        // against a named recording). A level whose lion writes no
        // finish rows never hands off at all, exactly as C6 shipped it.
        let at_the_mark = self.centre >= ride_limit - 0.01;
        if !boarding
            && at_the_mark
            && let Some(walk) = self.his_finish.clone()
        {
            let seated_since_the_meet = self.finishing.is_some();
            self.mounted = None; // the ride hands him to his own rows
            self.boarded_at = None;
            self.finishing = Some(if seated_since_the_meet {
                FinishLeg::Change(walk.change_ticks)
            } else {
                // The fallback of the earlier law, kept for a level whose
                // rows state this end but whose meet did not seat him —
                // no shipped level does, and none is invented.
                FinishLeg::Finish(walk.finish_ticks)
            });
            log::info!(
                "the ride reaches the mark the level stands at its corridor mouth at ({:.0},{:.0}): {}",
                self.centre,
                self.foot_line,
                if seated_since_the_meet {
                    "the seated pair's rows walk their one exit"
                } else {
                    "the lion's own finish rows run"
                }
            );
        }
        // AND THE FACE ENDS NOTHING WITHOUT A STATED WALK — the half of
        // the old reading that stands untouched: a level whose lion
        // writes no finish rows rides on at the world's own clamp with
        // no end asked, because `answer_the_levels_endings` answers a
        // stated end only where the rows exist and its edge clause is
        // open there (`level_build::states_its_own_end`). Pinned at
        // `a_ride_in_a_level_that_states_no_end_walks_no_exit`.
        true
    }

    /// THE PAIR IS STILL CLIMBING ON, not yet riding: the mount ride
    /// asks its own finish rows at the meet (`seat_the_pair_at_the_meet`),
    /// whose first beat is the getting-on and only then the seated
    /// cycle (`LevelFinish::ride_cycle_start` / `board_ticks`). The
    /// finish leg's countdown runs the whole row list, so the getting-
    /// on is exactly its first `board_ticks`; until the count has
    /// passed them the mount drives nothing. The owner's word of
    /// 2026-12-16 asked the sit and the move be two separate
    /// animations, not one merged loop — this is the half that holds
    /// the body still for the first.
    fn still_boarding_the_mount(&self) -> bool {
        let (Some(walk), Some(FinishLeg::Finish(left))) = (self.his_finish.as_ref(), self.finishing) else {
            return false;
        };
        left > walk.finish_ticks - walk.board_ticks
    }

    /// The state the ride is drawing right now, with the clock it draws
    /// at: the walk art cycles at the gait clock like every `walk` here,
    /// the one-shot states (the crown, the inflation, the way off) run
    /// their rows once across the ticks the phase gave them, and the
    /// steers loop their own rows while their key holds — no art is
    /// invented, and the sheet each state names is in its record.
    pub(crate) fn ride_playback(&self) -> Option<(&StateTimeline, Tempo)> {
        let phase = self.ride?;
        let records = self.ride_records.as_ref()?;
        Some(match phase {
            // One row of the crown going on: its row, held.
            Ride::Wearing { .. } => (&records.wear, Tempo::LegacyHold),
            Ride::Walking { toward_left } => {
                let walk = if toward_left { &records.walk_left } else { &records.walk_right };
                (walk, Tempo::Cycle(Animator::WALK_CYCLE_SECONDS))
            }
            Ride::Boarding { from_left, index, .. } => {
                let chain = if from_left { &records.board_from_left } else { &records.board_from_right };
                // The boarding rows play at the clock `ride_board` counts
                // the state at — the state feed, `rows::feed_clock_ticks` —
                // so the balloon going up and the lion being aboard end on
                // one tick, as the set-down's half does.
                (chain.get(index)?, rows::Tempo::StateFeedFrom(0))
            }
            Ride::Flying => match (self.ride_bored, records.bored.as_ref()) {
                // The wait's state IS the picture: its rows, once, at
                // their own milliseconds — the same one clock a state
                // whose rows are only art runs by everywhere else
                // (`rows::row_clock_ticks` counts the wear and the sit
                // the same way, §A state's rows are its clock, and the
                // word of 2026-12-11 adds this chain to it).
                (Some(b), Some(bored)) => match b {
                    Bored::Entering { .. } => (&bored.entry, rows::Tempo::LegacyHold),
                    Bored::Waiting { branch, at, .. } => {
                        (bored.branches.get(branch)?.get(at)?, rows::Tempo::LegacyHold)
                    }
                },
                _ => match self.ride_steer {
                    Some(which) => {
                        let steer = match which {
                            RideSteer::Up => &records.steer_up,
                            RideSteer::Down => &records.steer_down,
                            RideSteer::Left => &records.steer_left,
                            RideSteer::Right => &records.steer_right,
                        };
                        (steer, rows::loop_rows(steer))
                    }
                    None => (&records.fly, Tempo::LegacyHold),
                },
            },
            Ride::Landing => (&records.land, Tempo::LegacyHold),
            // The picture of the set-down plays at the clock its state's
            // ticks are counted at — the ÷4 `ride_land` explains for the
            // forty-first word — each row for the milliseconds the record
            // writes divided by that scale, which is what `Tempo::State-
            // FeedFrom` is: one clock for a state and its art, the law
            // §Row grammar: `.MOV` numbers, mirroring, and the row clock
            // keeps. The same reading `lion_sprite` already gives the
            // climb's own ladder rows (`Action::Climb`), and `look_tempo`
            // is the same clock again for the look gestures.
            Ride::GettingOff { .. } => (&records.set_down, rows::Tempo::StateFeedFrom(0)),
        })
    }
}
