//! Fixed-timestep Lion physics loop: movement, climbing, jumping, fighting, and gestures.

use ll_format::manifest::StateTimeline;

use crate::lion::types::{COLUMN_CARRY_PX_PER_S, FightVariant, Walkman, asked_to_go};
use crate::lion::{
    BODY_HALF, BODY_TOP, Facing, FinishLeg, LevelFinish, Lion, NEVER, NO_WALL, PHYS_DT, StepInput, approach,
};
use crate::rows::Tempo;
use crate::terrain::Terrain;

impl Lion {
    /// One fixed physics tick. Order follows the `platformer` skill's
    /// feel core: stamps → climb/jump → release cut → gravity → move.
    pub fn step(&mut self, input: &StepInput, terrain: &Terrain, world_width: f32) {
        self.tick += 1;
        // What the direction keys actually say, kept before the
        // fighting and stone-work states replace `input` with their
        // planted shadow. The FC carry asks THIS, not the shadow — the
        // player holding a direction is what the carry answers to.
        let raw_dir = input.push;
        // The tool key's state likewise (see `StepInput::use_held`):
        // the chain junctions below ask the live key, exactly as the
        // records' raisers are written at EVERY row of the running
        // state and the reference build matches them against it.
        let raw_use_held = input.use_held;

        // The tool states end the way their records end. The `_PR`
        // pair on the live key — `A_KAMIEN_PR(1)=!K_FIRE` and
        // `A_KILOF_PR(1)=!K_FIRE`, the moment the tool key is let go he
        // is standing normally again; its other named exit, the tool
        // out of his hand (`!K_F3`/`!K_F4`), is the caller's
        // (`end_wind`). `A_KONEWKA` names only `AC_BREAK_NEXT`: it runs
        // its rows once and ends there, whoever still holds the key —
        // which is why the pour counts its own ticks. Losing the
        // ground ends either: all three are raised out of `[A_DRAP]`,
        // standing still, and none names an air form.
        if self.wind_tool.is_some() {
            if self.wind_ticks > 0 {
                self.wind_ticks -= 1;
                if self.wind_ticks == 0 || !self.grounded() {
                    self.wind_tool = None;
                }
            } else if !raw_use_held || !self.grounded() {
                self.wind_tool = None;
            }
        }

        // One verb answers one tick: the first state that owns the tick
        // answers it alone, in the order the records raise them. The
        // clock and the rows stay out here — every step below counts
        // only the caller's ticks, and none of them converts a row
        // count itself (the feed-scale law of `docs/engine-conventions.md`
        // keeps every `rows::` call naming its scale, and every such
        // call is the caller's).
        if self.step_finish() {
            return;
        }
        if self.step_departure() {
            return;
        }
        if self.step_deflation() {
            return;
        }
        if self.step_departed() {
            return;
        }
        if self.step_swim(terrain) {
            return;
        }
        if self.step_chisel() {
            return;
        }
        if self.step_walkman(input) {
            return;
        }
        if self.step_ride(input, terrain, world_width) {
            return;
        }
        // The medium, when this level has one. It starts itself —
        // the press that leaves a floor, or the absence of a floor
        // under a body — and owns every tick it runs; see
        // `Lion::step_swimming`.
        if self.step_swimming(input, terrain, world_width) {
            return;
        }

        self.step_hit();
        // The stand his feet were met with, if it is still running: a
        // picture over the body the ground laws own, and nothing else.
        self.step_stand();

        // A weapon pose this level's states author, over the body the
        // ground states run: a picture and an ask, never a body law
        // (see `lion/fire.rs`, and its citation of the raiser lists —
        // the walk and the stand raise poses, the air and the other
        // verbs raise none). For every level whose lion writes none,
        // `fire_family` is `None` and this asks nothing.
        self.step_firing(input);

        self.step_fight_hand(input, raw_use_held);

        let input = self.step_gestures(input);

        if self.step_climb(&input, terrain) {
            return;
        }

        self.step_jump(&input);

        self.step_walk(&input);

        // The one motion a state asks for out of the pose itself: the
        // `FC` rows of the blow. Asked after the keys have had their
        // say and immediately before the body moves — the pose is
        // planted, this is the only thing that carries him, and only
        // for the rows that write the word. The RAW key state goes in:
        // by this point `input` is the planted shadow, and whether the
        // player still holds a direction toward the blow is the only
        // thing that decides whether the carry runs (see
        // `apply_fight_pull`).
        self.apply_fight_pull(raw_dir);

        self.step_move(terrain, world_width);

        self.step_dive();
    }

    /// The end this level's rows wrote, told to the body at the load
    /// (`world/level_records::read_the_levels_finish` — the same
    /// one-load telling as the medium, the mount and the weapon).
    pub(crate) fn set_his_levels_finish(&mut self, walk: LevelFinish) {
        self.his_finish = Some(walk);
    }

    /// Whether the finish walk has run its rows: the level's own
    /// word, said. The ending flow the other endings already use
    /// raises the door from here (`combat::answer_the_levels_endings`
    /// → `world.level_change_asked` → `walk_level_end`).
    #[must_use]
    pub(crate) fn level_finished(&self) -> bool {
        self.level_finished
    }

    /// The picture of the finish walk: the running leg's state, at
    /// the one clock its own rows gave it — the departure's reading
    /// (`present`'s `Action::Departure` arm), and after the change's
    /// rows, its last frame held while the ending takes the run.
    pub(crate) fn finish_playback(&self) -> Option<(&StateTimeline, Tempo)> {
        let walk = self.his_finish.as_ref()?;
        match self.finishing? {
            // The pair's OWN sheet is one figure for both the sitting-on
            // and the riding, so it is played in two beats: the getting-
            // on frames run ONCE, on the way in, and only the compact
            // seated cycle comes round again while the mount carries him
            // (`Tempo::LegacyLoopFrom`, the window `ride_cycle_start`
            // measures off the sheet's own art). CITED, NOT DROPPED:
            // this leg looped the whole row list at the walk's even pace
            // — the pair visibly got back on once a cycle — until the
            // owner asked the sit and the move be separated (2026-12-16).
            FinishLeg::Finish(_) => Some((&walk.finish, Tempo::LegacyLoopFrom(walk.ride_cycle_start))),
            FinishLeg::Change(0) => Some((&walk.change, Tempo::LegacyHold)),
            FinishLeg::Change(_) => Some((&walk.change, Tempo::Cycle(walk.change_seconds()))),
        }
    }

    /// Whether the sheet being drawn IS the pair-riding art of this
    /// level's own ending (`A_FINISH_LEVEL`/`A_CHANGE_LEVEL`). Unlike
    /// every other sheet of his — which `present::lion_mirrored` treats
    /// as authored RIGHT-facing — these two cells are authored
    /// LEFT-facing: the seahorse's snout reads left in every frame of
    /// ENA.03's baked `0021`/`0022` (measured at the sheet, 2026-12-16).
    /// The mount ride runs east and only east, so those two states are
    /// drawn turned to his facing rather than sliding against it; the
    /// ask is scoped to exactly the sheets the level's own finish names,
    /// so no other lion or state meets the exception.
    pub(crate) fn running_his_levels_end_on(&self, sheet: &str) -> bool {
        self.finishing.is_some()
            && self.his_finish.as_ref().is_some_and(|walk| walk.finish.sheet == sheet || walk.change.sheet == sheet)
    }

    /// THE LEVEL'S OWN ENDING WALK. Its raiser is the mount ride: the meet
    /// seats him and starts its first leg (`ride::step_ride`), and the mark
    /// the level stands at its own corridor mouth asks its one exit — the
    /// east face of the region the level places there
    /// (`ride::step_mount`, `MountRide::corridor_face`; CITED AS REPLACED,
    /// the two readings of 2026-12-16 this follows, in order — the arrival
    /// the level placed in its own corridor (cited as replaced),
    /// `ride::MountRide::arrival`, the owner's word of 2026-12-13, and that same day's
    /// word for the level's own edge, the face its `world_size` states —
    /// his word at the window after that, a line drawn from the meet, is the
    /// corridor's mouth, cited at docs/JOURNAL.md);
    /// no key of his and no animal raises it, as with the departure; each leg
    /// runs exactly the ticks its own rows gave it at face value
    /// (`ride::load_level_finish`, the pure-art clock of every authored
    /// one-shot here), and while it runs no part of the platformer is asked —
    /// his body is in the level's last rows, carried while they run.
    /// When the change's rows are out the word stands (`level_finished`),
    /// and the walk's last frame holds while the flow that already
    /// ends levels takes the run.
    fn step_finish(&mut self) -> bool {
        let Some(walk) = self.his_finish.as_ref() else {
            return false;
        };
        let carried = self.mounted.is_some();
        let next = match self.finishing {
            None => return false,
            Some(FinishLeg::Finish(left)) if left > 1 => Some(FinishLeg::Finish(left - 1)),
            // A MOUNT STILL CARRIES HIM: the seated pair's rows run once
            // and hold their last frame while the drive carries the pair —
            // the walk's one exit belongs to the mark the level stands at its
            // own corridor mouth (`step_mount`, `MountRide::corridor_face`;
            // CITED AS REPLACED, the readings of 2026-12-16 this follows —
            // for part of that day the raiser was the arrival the level placed
            // in its own corridor, `ride::MountRide::arrival` cited as replaced,
            // and for one sitting its own edge, the face its `world_size`
            // states); not this clock. While
            // it is carried this leg does not own the tick: the ride drives.
            Some(FinishLeg::Finish(_)) if carried => Some(FinishLeg::Finish(1)),
            // Only for a body these rows hold with no mount under it: no
            // shipped level reaches it — a level that states these rows
            // seats the pair at its mark — and nothing is invented here.
            Some(FinishLeg::Finish(_)) => Some(FinishLeg::Change(walk.change_ticks)),
            Some(FinishLeg::Change(left)) if left > 0 => Some(FinishLeg::Change(left - 1)),
            Some(FinishLeg::Change(_)) => {
                self.level_finished = true;
                Some(FinishLeg::Change(0))
            }
        };
        self.finishing = next;
        if carried && matches!(next, Some(FinishLeg::Finish(_))) {
            return false;
        }
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        true
    }

    /// The departure (`A_ODLOT`, `seq=end`) — the level's ending, and
    /// the only state of his that no key of his own raises. Its rows
    /// say what it is: `lock` on every row until the `unlock` at row
    /// 20, `G=0,0` and `T=30,30`, so no part of the platformer is
    /// running — the body here is being carried, and it has one way
    /// out, its own length (`A_DEAD(32)=AC_BREAK_NEXT`).
    fn step_departure(&mut self) -> bool {
        if self.departure_ticks > 0 {
            self.departure_ticks -= 1;
            self.speed_across = 0.0;
            self.speed_down = 0.0;
            if self.departure_ticks == 0 {
                self.departed = true;
            }
            return true;
        }
        false
    }

    /// His state ends in `A_DEAD`, which in the shipped script is where
    /// the level stops asking about him. ENGINE LAW: this engine has no
    /// end-of-level to hand him to (the framing:
    /// `docs/roadmap/v0.2.md`), so the answer is that nothing is
    /// asked of him any more — no input, no gravity, no
    /// grip. What stays on screen is the last frame of the `end`
    /// sheet: the two of them, gone.
    fn step_departed(&mut self) -> bool {
        self.departed
    }

    /// In the water: `A_WPAD`, then the `A_WYJSCIE` it hands to. Both
    /// are `F=0,0 G=0,0` with their rows under `lock`, so the laws of
    /// the platformer are simply not running — no gravity, no walk, no
    /// jump, no grip; the body stays where the trigger found it and
    /// the art plays its rows. Neither state has any way out but its
    /// own length (`AC_BREAK_NEXT`), and the one that ends hands to
    /// `A_DRAP` — which is what this engine's ordinary ground state
    /// already draws. The caller applies the exit state's commands.
    fn step_swim(&mut self, terrain: &Terrain) -> bool {
        if self.dive_ticks > 0 {
            self.dive_ticks -= 1;
            self.dive_done += 1;
            // Taken in by one of the engine's columns, the body goes down
            // with that column's water until it reaches the pool; taken in
            // by the level's own region it holds, exactly as the states'
            // `lock` rows and their `G=0,0` say. See `Water::carries_to`.
            if let Some(to) = self.dive_carry_to {
                self.foot_line = if self.foot_line < to {
                    (self.foot_line + COLUMN_CARRY_PX_PER_S * PHYS_DT).min(to)
                } else {
                    self.foot_line
                };
            }
            if self.dive_ticks == 0 {
                self.dive_done = 0;
                self.dive_carry_to = None;
                self.exit_ticks = self.exit_len;
                // The state's own first rows are commands, not art, and
                // they run before its first frame: `pos 1020,692` puts the
                // lion back at the near bank of its pool. Nothing in the
                // engine chose that place.
                if let Some((exit_across, exit_line)) = self.water.and_then(|water| water.exit_pos) {
                    // The authored point is at the left edge of the pool,
                    // over water: the level's own ground lines do not reach
                    // there — the bank's polyline ends at (984,686), 36 exit_across
                    // to the left — and the state's frames are the lion
                    // hauling himself out. ENGINE READING: stand him on the
                    // nearest authored ground; if the level's ground is not
                    // that close, `pos` is applied exactly as written and
                    // physics answers the rest.
                    let (start_across, start_line) = match terrain.nearest_surface(
                        exit_across,
                        exit_line,
                        self.props.exit_ground_reach,
                    ) {
                        Some((bank_across, bank_line))
                            if (bank_across - exit_across, bank_line - exit_line) != (0.0, 0.0) =>
                        {
                            log::info!(
                                "A_WYJSCIE's exit ({exit_across:.0},{exit_line:.0}) has no ground at its own x: standing on the authored bank at ({bank_across:.0},{bank_line:.0})"
                            );
                            (bank_across, bank_line)
                        }
                        _ => {
                            log::info!(
                                "A_WYJSCIE puts the lion at its authored exit ({exit_across:.0},{exit_line:.0})"
                            );
                            (exit_across, exit_line)
                        }
                    };
                    self.centre = start_across;
                    self.foot_line = start_line;
                }
                // That state's other command is the turn: `A_WYJSCIE`
                // writes `ldir`, and the way out always leaves him facing
                // left — the level's near bank is the only ground its own
                // lines reach from that point. `A_WPAD`, the fall in,
                // writes no direction at all and keeps whichever way he was
                // going: see `Water::exit_left`.
                if self.water.is_some_and(|water| water.exit_left) {
                    self.facing = Facing::Left;
                }
            }
            return true;
        }
        if self.exit_ticks > 0 {
            self.exit_ticks -= 1;
            self.dive_done += 1;
            if self.exit_ticks == 0 {
                // Both water states are over: the next body of water he
                // is taken into asks for its own cost. See `dive_paid`.
                self.dive_paid = false;
            }
            return true;
        }
        false
    }

    /// Cutting holds in the rock (`A_KILOF`). Like the water states this
    /// one runs `F=0,0 G=0,0`: the platformer's laws are not running,
    /// and the motion is entirely in the rows — `10,300,m 9,-40`, which
    /// the caller carries from the manifest as `ChiselZone::step`. The
    /// state's own rows loop (`1,300,GOTO_REL 3`) and its last row
    /// reads `AC_RECT,K_GEN1` against the `RECT` band the level places
    /// at the top of the rock; what follows that exit in the script is
    /// `A_JUMP_S(2)=AC_BREAK_NEXT`, the hop out. ENGINE READING: the
    /// loop runs until his feet reach that band — that is the level's
    /// own test, at this engine's clock for the rows, and the
    /// displacement of one pass spread across the pass instead of in
    /// one jump at its row. Nothing here chooses the height, the step
    /// or the exit.
    fn step_chisel(&mut self) -> bool {
        if self.chisel_ticks > 0 {
            let Some(zone) = self.chisel else {
                // The place was withdrawn mid-climb; a `CHECK_ALL` state
                // with nothing to answer it ends, like every other.
                self.chisel_ticks = 0;
                return true;
            };
            let pass = zone.pass_ticks as f32;
            self.centre += zone.step.0 / pass;
            self.foot_line += zone.step.1 / pass;
            self.chisel_ticks -= 1;
            // The blow of this pass: the tick at which the animator is on
            // the row the state's `m` word commands the lift — fully
            // extended into the rock, which is what the player sees hit.
            // The clamp only keeps an out-of-range zone honest; the
            // loader clamps `chop` inside the pass.
            let into_pass = zone.pass_ticks - 1 - self.chisel_ticks;
            if into_pass == zone.chop_ticks.clamp(0, zone.pass_ticks - 1) {
                self.chisel_chop = true;
            }
            if self.foot_line <= zone.end_line {
                self.chisel_ticks = 0;
                // `A_JUMP_S`: his own jump, and the only way out the
                // state has at the top. Physics resumes; the ledge the
                // level draws there answers the landing.
                self.grounding = None;
                self.speed_down = -self.props.jump_velocity;
                self.in_jump = true;
                log::info!(
                    "the lion cuts his way up the rock to ({:.0},{:.0}) and jumps out",
                    self.centre,
                    self.foot_line
                );
            } else if self.chisel_ticks == 0 {
                // One pass of the rows done: `GOTO_REL 3`, again — and
                // another pull at the rock, whose blow the next pass will
                // arm at its own `m` word.
                self.chisel_ticks = zone.pass_ticks;
            }
            return true;
        }
        false
    }

    /// The Walkman. All three of its states run `F=0,0 G=0,0`, like the
    /// water and the rock: the platformer's laws are not running and
    /// the motion is entirely in the rows, so nothing here moves him.
    /// Two things end the wait, and both are the player's — a key of
    /// any kind stands him up (the reading of the state's own `|K_ANY`,
    /// and the only one that cannot trap him in a pose the level gave
    /// no length to), and being hit hands him to `A_DOSTAL`, the
    /// reaction every one of his states raises. Canceling into the
    /// stand-up rather than out of the pose is his art's doing: the
    /// frames he is on have him sitting, and the only ones that put him
    /// back up are `[A_BOR_END]`'s.
    fn step_walkman(&mut self, input: &StepInput) -> bool {
        if let Some(phase) = self.walkman {
            let asked = asked_to_go(input);
            self.walkman = if self.hit_ticks > 0 || !self.grounded() {
                None
            } else {
                match phase {
                    Walkman::Sitting(_) if asked => Some(Walkman::Ending(self.walkman_end_rows)),
                    Walkman::Sitting(1) => Some(Walkman::Playing(0)),
                    Walkman::Sitting(tick) => Some(Walkman::Sitting(tick - 1)),
                    Walkman::Playing(_) if asked => {
                        log::debug!("the radio is put away because he asked");
                        Some(Walkman::Ending(self.walkman_end_rows))
                    }
                    Walkman::Playing(tick) => Some(Walkman::Playing(tick + 1)),
                    Walkman::Ending(1) => None,
                    Walkman::Ending(tick) => Some(Walkman::Ending(tick - 1)),
                }
            };
            return true;
        }
        false
    }

    /// WHICH SKY HE STANDS IN: `Some(true)` is the stretch the level hands
    /// to him — from the last crown it hangs before its volcanoes to the
    /// first one past them — `Some(false)` is the level's own sky, and
    /// `None` is a level that throws no burning lava at
    /// all, a sky the level drives end to
    /// end (`World::free_flight_from`, `World::driven_again_from`,
    /// both read by `level_records::the_lava_bands_two_lines`).
    /// [`Lion::whose_hands_his_ride_is_in`] asks it for the ride and the
    /// frame loop (`lib::follow_camera`) asks it for the view that follows
    /// him: ONE reading, so the two can never disagree about where the
    /// band is.
    /// THOSE LINES ARE READ ONE-WAY, which is the same order as the view
    /// they arm: the picture inside that stretch never gives ground back
    /// (`follow::FollowCam::keep_his_ground`), so the player CAN back up to
    /// the picture's left edge — and west of the west line again. Backing
    /// there must not hand the ride back to the level, because the level's
    /// drive would start running the picture again while the balloon sat
    /// pinned at that edge (the user, 2026-12-09: "when baloon touch left
    /// edge of screen autoscrolling seems be enabled as long as long it
    /// touching it"). Only the east crown — the landmark that same user
    /// named for the hand-back ("precisly after first crown checkpoint after
    /// vulcans auto scroll should back") — takes the sky back. CITED, NOT
    /// DROPPED: the west line still ends the drive where the level hangs it,
    /// and a sky west of it that was never crossed is the level's, exactly
    /// as before; what is one-way is the HANDING BACK, because the picture
    /// of that stretch is one-way.
    pub(crate) fn stands_in_his_levels_lava(&mut self) -> Option<bool> {
        let from = self.free_flight_from?;
        let past_his_own_flight = self.centre >= from;
        let at_his_east_line = self.driven_again_from.is_some_and(|until| self.centre >= until);
        if past_his_own_flight && !at_his_east_line {
            self.ride_his_own_sky = true;
        } else if at_his_east_line {
            self.ride_his_own_sky = false;
        }
        Some(self.ride_his_own_sky)
    }

    /// Horizontal move, then surface follow or fall.
    pub(super) fn step_move(&mut self, terrain: &Terrain, world_width: f32) {
        let prev_foot_line = self.foot_line;
        let next_centre = (self.centre + self.speed_across * PHYS_DT).clamp(BODY_HALF, world_width - BODY_HALF);
        // A standing wall stops the body at its face instead of letting it
        // through. Every wall here is the level's own: the records of the
        // file its `blokady=` entry names (ZARIA.01: the world's faces,
        // one wall inside the third waterfall's column, three at the
        // cliff top behind the boulders). The original asks them the same
        // way every step, of every mover's box, and moves the body out to
        // the face of the first one that answers — flush at `x -/+ 1`,
        // never a refusal of a 1 px move — then raises `AC_BLOK`, which
        // the lion's `A_WALK` answers with `A_ZABLOK(x)`: walk against it,
        // no force, until a key turns him or the ground goes. Stopping at
        // the face is that same settled end state; the walk-in-place pose
        // of `A_ZABLOK` is not implemented yet. (The original's box is the
        // frame being DRAWN; this engine asks its own body band, which is
        // what its ground and its sprite use.)
        match terrain.wall_ahead(self.centre, next_centre, BODY_HALF, self.foot_line - BODY_TOP, self.foot_line) {
            Some(wx) if next_centre > self.centre => {
                self.centre = wx - BODY_HALF;
                self.speed_across = 0.0;
                self.met_a_wall(wx);
            }
            Some(wx) => {
                self.centre = wx + BODY_HALF;
                self.speed_across = 0.0;
                self.met_a_wall(wx);
            }
            None => {
                self.centre = next_centre;
                self.walled_at = NO_WALL;
            }
        }
        self.held_to_his_arena();

        if self.grounding.is_some() {
            match terrain.support(self.centre, prev_foot_line, self.props.step_tol) {
                // Slope follow / small steps: snap the feet onto the
                // surface within tolerance and stay grounded.
                Some((surface, surface_line)) => {
                    self.grounding = Some(surface);
                    self.foot_line = surface_line;
                    self.speed_down = 0.0;
                    self.in_jump = false;
                }
                // Walked off a ledge: coyote time now owns the grace.
                None => self.grounding = None,
            }
        }

        // Vertical integration with a swept one-way landing: a segment is
        // hit if it lies between the previous and new feet position. The
        // band starts a hair above the feet so a body resting exactly on
        // a surface (or sinking onto it by an epsilon) still lands.
        if !self.grounded() {
            self.foot_line += self.speed_down * PHYS_DT;
            if self.speed_down > 0.0
                && let Some((surface, surface_line)) =
                    terrain.surface_below(self.centre, prev_foot_line - 0.01, self.foot_line)
            {
                self.foot_line = surface_line;
                self.speed_down = 0.0;
                self.grounding = Some(surface);
                self.launched = false;
                self.launch_vx = 0.0;
                self.in_jump = false;
            }
        }
    }

    /// Into the water. The lion's own states carry this, not the
    /// level: seven of them (`A_WALK`, `A_JUMP`, `A_JUMP_S`,
    /// `A_PRE_JUMP`, `A_FALL_DOWN`, `A_TURN`, `A_DRAP`) all declare
    /// `A_WPAD(1)=AC_ONAIR,AC_DRECT` — the ground query FAILING and
    /// the body inside the level's `DRECT` — and the reference build's
    /// reading of that raiser adds the second half of the gate,
    /// `[asker+0xc6] > 0`: moving DOWN. In ZARIA.01 the pool is roofed
    /// by its own bank shelf and floored by the stones the lion hops
    /// across, so what puts a body through that test at the authored
    /// box is a HOP THAT MISSES a stone — near side x 985..1114, past
    /// the stones x 1184..1340. The caller also offers the columns of
    /// the falls that still run (see `Water::extra`), which is what
    /// puts the same test at the top of them. The water itself never
    /// does anything.
    fn step_dive(&mut self) {
        if let Some(water) = self.water {
            // The level's box keeps its states' gate: the ground query
            // failing and the body moving down.
            let in_the_pool = !self.grounded() && self.speed_down > 0.0 && water.region_at(self.centre, self.foot_line);
            // A fall's column does not: it is water, not a surface, so it
            // takes a body that lands in it and one that stands in it —
            // which is what stops him standing on the head of a fall that
            // runs. A body in the arc of a jump is the exception, and the
            // level's route along the tops of its falls is why.
            let in_a_column = water.column_at(self.centre, self.foot_line, self.in_jump);
            if in_the_pool || in_a_column {
                self.start_dive();
            }
        }
    }

    /// Being hit (`A_DOSTAL`) is counted here; the laws below keep
    /// running through it — the state writes its own gravity pair
    /// (`G=-50,55`), which this engine's laws approximate — and the
    /// throw-back (`I -320,-250`) was already applied by `hit_from`.
    pub(super) fn step_hit(&mut self) {
        if self.hit_ticks > 0 {
            self.hit_ticks -= 1;
        }
        // A blow that landed AT THE ROCK OR THE BOULDER is answered by no
        // reaction, so its window is the act itself: it does not run out
        // while that pose is still playing — the pickaxe's climb re-arms
        // a pass at its own `AC_RECT,K_GEN1` row, and the player asked
        // for the whole animation to be the i-frame window (the user,
        // 2026-12-01: "for whole animation character should have
        // i-frame(be immortal)"). Only a blow arms it: a tool held out
        // at nothing has no window to hold (`hit_from`).
        let at_the_tool = self.chisel_ticks > 0 || self.pry_ticks > 0;
        let armed = self.hurt_cd > 0.0;
        self.hurt_cd = (self.hurt_cd - PHYS_DT).max(0.0);
        if armed && at_the_tool {
            self.hurt_cd = PHYS_DT;
        }
        self.blink_cd = (self.blink_cd - PHYS_DT).max(0.0);
    }

    /// THE STAND HIS FEET ARE MET WITH is counted here: while this runs,
    /// `[A_STAND]`'s rows are his picture (`Lion::stand_playback`, and the
    /// field that carries the count). Counted on the water's path too —
    /// the performance belongs to the arrival, and a body that pushed off
    /// again in the middle of it has no half-played stand to come back to.
    /// Nothing of the body is counted here: the hand-off leaves him to the
    /// ground laws on the tick the word fires (`lion/swim.rs`).
    pub(super) fn step_stand(&mut self) {
        self.stand_ticks = (self.stand_ticks - 1).max(0);
    }

    /// Fighting: the state's own row list runs at the caller's
    /// clock (the windows it armed were converted at the same one),
    /// and its authored end follows the attack. The pose is planted
    /// — feet set, no walk, no look-up — except the `_UP` variants,
    /// which are the air poses and let the air body be. Three things
    /// answer out of it:
    ///
    /// * a press of the attack key made inside a swing is remembered
    ///   and answered at the row where one blow ends and its next
    ///   begins — by the NEXT blow the state's rows write, or, when
    ///   the state raises itself on a press (`FightSpec::
    ///   chain_on_press`), by one more blow cycling the state's own
    ///   blows in order; only a state that chains into nothing
    ///   further keeps the press for `FIGHT_BUFFER_TICKS` after the
    ///   chain, which is the same shape as the jump buffer below;
    /// * the jump key and a step back away from the pose are answered
    ///   by the player rather than the pose (`fight_gives_way`);
    /// * and nothing else: the keys do not steer him while the pose
    ///   runs, so a swing cannot be walked sideways.
    fn step_fight_hand(&mut self, input: &StepInput, raw_use_held: bool) {
        match self.fight_phase {
            1 => {
                if self.fight_gives_way(input) {
                    self.end_fight();
                    log::info!("the swing gives way: the key answers, not the pose");
                } else {
                    self.fight_elapsed += 1;
                    self.fight_atk -= 1;
                    if self.fight_atk <= 0 {
                        // The rows of THIS blow are done. A waiting
                        // press and a state that raises itself on one —
                        // `A_FIGHT(x)=K_FIRE`, written at row `x`, any
                        // row of the attack already running — answer
                        // each other here, at the row where one blow
                        // ends and its next begins: the pose goes on,
                        // there is no sheathe in between, and the
                        // picture is one animal swinging on and on
                        // rather than attacks stitched together past a
                        // bag. The chain cycles the blows the state's
                        // OWN list writes — first one, second one,
                        // first one again — because that pair IS its
                        // attack animation, and repeating only the
                        // last is one animal stuck on half its swing.
                        // Asking is a PRESS (`fight_press_tick`), and for
                        // the packa the key being DOWN as well: its
                        // raiser is written at EVERY row of the running
                        // state (`A_FG_PACKA(x)=K_FIRE`) and the
                        // reference build matches such conditions against
                        // the live key, not an edge (`ll_play.c::
                        // live_bits_with`). The machete's record writes
                        // the same line, so the data cannot tell a held
                        // key from presses in series, and there the
                        // player's word decides: one press per blow
                        // (`chain_asked`, `FightSpec::chain_on_hold`).
                        // ENGINE LAW is also the count: the record writes
                        // its loop jump once (`[A_FIGHT]`'s `19,100,
                        // GOTO 11` is followed by a plain `19,100`, so
                        // its rows cycle twice and stop), and this engine
                        // keeps cycling the authored blows as long as the
                        // asking goes on. The weapon goes back to the bag
                        // when it stops.
                        if self.chain_asked(raw_use_held) {
                            self.fight_blow = (self.fight_blow + 1) % self.fight_blows.len();
                            self.fight_blow_runs += 1;
                            self.fight_press_tick = NEVER;
                            self.arm_blow();
                            // A new blow may strike the same creature again;
                            // a new swing is exactly what that means.
                            self.fight_id += 1;
                            if self.fight_variant != FightVariant::Up {
                                self.speed_across = 0.0;
                            }
                        } else {
                            // An air pose ends at itself — its own state
                            // hands back to the jump — so no recovery
                            // follows it.
                            self.fight_phase = if self.fight_end > 0 { 2 } else { 0 };
                            self.fight_elapsed = 0;
                            if self.fight_phase == 0 && self.fight_press_tick != NEVER {
                                self.fight_press_tick = self.tick;
                            }
                        }
                    }
                }
            }
            2 => {
                if self.fight_gives_way(input) {
                    // The sheathe gives way too: a player who wants the
                    // machete back in the bag and his feet somewhere else
                    // gets both, instead of standing with the weapon
                    // raised while its rows run out.
                    self.end_fight();
                } else if self.chain_asked(raw_use_held) {
                    // The sheathe answers a PRESS as well, and says so
                    // itself: `[A_FIGHT_END]` raises `A_FIGHT(6)=
                    // K_FIRE,K_F1` — the weapon coming straight back
                    // out of the bag. Held-key or press-per-blow is the
                    // same rule as between two blows (`chain_asked`).
                    // The chain goes on — one more blow, next in the
                    // cycle of the ones its own rows write — and the
                    // hide that follows plays WHOLE (`fight_end_len`),
                    // not with the rows this interrupted one had left:
                    // the picture is another swing, not one half-sheathe
                    // stitched to another.
                    self.fight_phase = 1;
                    self.fight_end = self.fight_end_len;
                    self.fight_blow = (self.fight_blow + 1) % self.fight_blows.len();
                    self.fight_blow_runs += 1;
                    self.fight_press_tick = NEVER;
                    self.arm_blow();
                    self.fight_id += 1;
                    if self.fight_variant != FightVariant::Up {
                        self.speed_across = 0.0;
                    }
                } else {
                    self.fight_elapsed += 1;
                    self.fight_end -= 1;
                    if self.fight_end <= 0 {
                        self.fight_phase = 0;
                        if self.fight_press_tick != NEVER {
                            self.fight_press_tick = self.tick;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Working on something with a tool in hand (`A_KAMIEN`): the
    /// authored state is `BY_TIME` — the gesture runs its rows while
    /// the feet stay planted at the stone. No walk, no jump, no
    /// look-up; losing the ground ends it, as every `CHECK_ALL`
    /// state does. The caller watches `pry_done` for the moment the
    /// work is actually done.
    fn step_gestures(&mut self, input: &StepInput) -> StepInput {
        let planted = StepInput {
            dir: 0,

            push: 0,
            jump_pressed: false,
            jump_held: false,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
            throw_pressed: false,
            use_held: false,
        };
        if self.pry_ticks > 0 && self.grounded() && !self.climbing {
            self.pry_ticks -= 1;
            self.pry_done += 1;
            planted
        } else if self.throw_ticks > 0 && !self.climbing {
            // On the ground: his arm is out and his feet are planted,
            // the same neutrality as the stone gesture. On air the ask
            // runs the air record (`A_RZUT_UP`, `seq=i`), and the body
            // keeps flying under the keys — the row list only counts,
            // like every `Air` frame. Losing the ground mid-gesture ends
            // the planted pose (`CHECK_ALL`), and the fruit was never
            // let go.
            self.throw_ticks -= 1;
            self.throw_done += 1;
            if self.grounded() { planted } else { *input }
        } else if self.hit_ticks > 0 || self.fighting() {
            // The hit throws the body and the attack plants the feet:
            // while either runs, the keys do not steer the lion. His
            // script says the same — the reaction is raised over every
            // state, and a fight state has no walk or jump in it.
            if self.fight_phase == 1 && self.fight_variant != FightVariant::Up && self.grounded() {
                self.speed_across = 0.0;
            }
            planted
        } else if self.wind_tool.is_some() {
            // Standing there with the tool out: planted work, like the
            // gesture it stands in for — no walk, no jump, no look-up.
            // His records for these two states name no arrow key and no
            // jump among their exits at all, only the key let go and the
            // tool out of his hand, so the keys may not steer him here.
            planted
        } else {
            self.pry_ticks = 0;
            self.throw_ticks = 0;
            // A gesture that is over keeps no row count: the count is
            // the caller's way of watching a live one, and a stale value
            // must never look like a release row.
            self.throw_done = 0;
            *input
        }
    }

    /// Climb-pose bookkeeping: the pose advances only while the
    /// grip actually moves.
    fn step_climb(&mut self, input: &StepInput, terrain: &Terrain) -> bool {
        self.climbing_moving = false;
        // THE ARENA TAKES THE LOOK KEYS WITH THE HOP (the user,
        // 2026-12-10, at the same stage: "lion during boss fight
        // shouldnt have possibility of jump and looking up and down").
        // The hop already refuses on his plate — the twentieth word's
        // "lion shouldnt jump on the ground" (2026-12-08), cited at
        // `step_bodies`; the look was the half left open. On the level's
        // bird's ground up/down ask a pose and nothing else — no rope
        // grips that ground, the stage reads what his body DOES, not
        // which way he tilts it, and the camera there is the arena's,
        // held. One condition, one rule, with the hop's.
        let (up, down) = if self.stands_on_the_levels_arena() { (false, false) } else { (input.up, input.down) };
        self.up_intent = up;
        self.down_intent = down;

        // Ladder / rope climbing: the caller offers the rung column of
        // an extended gadget via `set_climb`. Grab it with up/down and
        // the ordinary laws swap for a steady hand-over-hand slide — one
        // pull per cycle of the pose that draws it, body gripped to the
        // column, no gravity — and holding still means hanging on. Let
        // go, walk off, or reach either end
        // and the platformer step resumes (the ladder ends sit ON the
        // floor/platform lines, so release there means standing).
        if let Some(zone) = self.climb {
            // Same generous window the game used to OFFER the climbable
            // (see `climb_zone`): the grip then draws the body onto the
            // rung column, so a slightly-off stance still catches.
            let inside_across = self.centre > zone.left - 18.0 && self.centre < zone.right + 18.0;
            let inside_line = self.foot_line > zone.top - 6.0 && self.foot_line - 56.0 < zone.bottom + 6.0;
            let at_top = self.foot_line <= zone.top + 0.5;
            let at_bottom = self.foot_line >= zone.bottom - 0.5;
            if input.jump_pressed && self.climbing {
                // Space lets go of the rung and he jumps, WHATEVER the
                // direction keys are doing. A player holding Up on a
                // ladder presses Space with the other hand and means it:
                // the record says the same, `[A_WSP]` row 1 raising
                // `A_PRE_JUMP(1)=K_JUMP` — the climb state's own jump exit.
                // Excluding Up/Down here used to swallow that press, which
                // is what "when lion catch ladder/rope i cant jump when is
                // pressed up or down button" reported (2026-11-30). What
                // the exclusion was really protecting against — Up held
                // re-grabbing the same rung on the very next tick — is
                // answered where the grip is asked for, below.
                self.climbing = false;
                self.speed_down = -self.props.jump_velocity * 0.7;
                self.grounding = None;
                self.jump_cut = false;
                self.in_jump = true;
                self.last_press_tick = NEVER;
            } else if self.climbing && at_top && input.up {
                // Reaching the TOP while still pushing up ends the
                // climb: the climb-out hop onto the level's floor
                // (`climb_out`). Physics resumes on the same tick: the
                // lion lands on the platform the ladder tops into, or
                // falls if there is nothing there.
                self.climb_out(terrain);
            } else if self.climbing && (at_top || at_bottom) && input.dir != 0 {
                // At either end, walking off steps onto that floor —
                // the ladder ends sit exactly on its floor line. At the
                // TOP the same climb-out answers: the player who walks
                // off a climb means the same platform as the one who
                // keeps pushing Up, and the direction key he is holding
                // is exactly what the hop's air control steers with.
                self.climbing = false;
                if at_top {
                    self.climb_out(terrain);
                }
            } else {
                // Grab intent — with two exceptions. Near the TOP of an
                // extended ladder, Up never (re)grabs: the climb-out hop
                // already got him there, and this keeps its fall back
                // past the top from re-gripping itself into a bounce.
                // And the grip does not take him back while a hop he
                // just left it for is still RISING: his Up key is still
                // down the whole way up, and without this he is back on
                // the rung the tick after he let go, which reads as a
                // jump that never happened.
                let rising_off = self.in_jump && self.speed_down < 0.0;
                let wants = (input.up || input.down)
                    && !rising_off
                    && !(input.up && self.foot_line <= zone.top + self.props.step_tol);
                if inside_across && inside_line && (wants || self.climbing) {
                    if !self.climbing {
                        // …and the pace it is taken at, because that is the
                        // one number of a climb a player can feel and the
                        // one this engine derives (from the prop's art and
                        // the record's own climb), so a report of a climb
                        // being too fast or slow has to be checkable.
                        log::info!(
                            "lion gripping the {} at ({:.0},{:.0}) at {:.0} px/s",
                            if zone.rope { "rope" } else { "ladder" },
                            self.centre,
                            self.foot_line,
                            self.climb_pace_px_per_second
                        );
                    }
                    self.climbing = true;
                    self.climbing_rope = zone.rope;
                    self.grounding = None;
                    self.launched = false;
                    self.launch_vx = 0.0;
                    self.in_jump = false;
                    self.speed_across = 0.0;
                    let center = (zone.left + zone.right) * 0.5;
                    self.centre = approach(self.centre, center, 400.0 * PHYS_DT);
                    let dir = if input.up {
                        -1.0
                    } else if input.down {
                        1.0
                    } else {
                        0.0
                    };
                    let y_before = self.foot_line;
                    self.foot_line = (self.foot_line + dir * self.climb_px_per_tick()).clamp(zone.top, zone.bottom);
                    self.climbing_moving = (self.foot_line - y_before).abs() > 0.001;
                    self.prev_jump_held = input.jump_held;
                    return true;
                } else {
                    self.climbing = false;
                }
            }
        } else {
            self.climbing = false;
        }
        false
    }

    /// THE CLIMB-OUT IS A HOP TO THE LEVEL'S FLOOR (2026-12-04, the
    /// user: "every ladder or other climbing scenario should works that
    /// after hands of lion touch platform it should be throwed up
    /// slightly to reach platform"). Every climb ends the same way: the
    /// moment his hands are at the top of the rung column he is thrown
    /// up. How far is read off the level, not typed — the engine asks
    /// the level's own ground for the floor nearest the top of the
    /// column (`Terrain::nearest_surface`, within `climb_mount_reach`)
    /// and makes the hop carry him `climb_mount_clear` CLEAR of it;
    /// where there is no such floor above him — a rope hung over open
    /// air, or the top whose line his feet already stand over, which is
    /// what every ladder in both levels cooked here does — the ask
    /// answers nothing and the hop is the clearance alone. A climbable
    /// carries no `collision` of its own in any record here, so the
    /// level's ground is the only word any of them gives for where a
    /// climb ends. The throw is `Lion::bounce`, the same one the
    /// level's springs use: his horizontal motion and air control stay
    /// his — the direction key he is holding steers him onto the ledge —
    /// and the height is capped at his own jump, because a mount is
    /// below a jump by definition and a floor higher than that is the
    /// level's question, not the climb's.
    fn climb_out(&mut self, terrain: &Terrain) {
        let gap = terrain
            .nearest_surface(self.centre, self.foot_line, self.props.climb_mount_reach)
            .map_or(0.0, |(_, fy)| (self.foot_line - fy).max(0.0));
        let up =
            (2.0 * self.props.gravity_rise * (gap + self.props.climb_mount_clear)).sqrt().min(self.props.jump_velocity);
        // The height the hop actually carries, so a report of a mount
        // being too low or too high has one number to check.
        let height = up * up / (2.0 * self.props.gravity_rise);
        log::info!(
            "the climb-out: {} px of floor above the top of the climb — thrown up at {up:.0} px/s, {height:.0} px up",
            gap.round()
        );
        self.climbing = false;
        self.bounce(up);
    }

    /// Grace-window bookkeeping: refresh coyote only while standing and
    /// not rising; latch the press stamp on the press tick.
    fn step_jump(&mut self, input: &StepInput) {
        if self.grounded() && self.speed_down >= 0.0 {
            self.last_ground_tick = self.tick;
        }
        if input.jump_pressed {
            self.last_press_tick = self.tick;
        }

        // Buffered/coyote jump: a press inside BUFFER_TICKS is honoured on
        // any tick we are back on (or still on) ground inside COYOTE_TICKS.
        // NOT ON THE ARENA'S GROUND (the user, 2026-12-08: "lion shouldnt
        // jump on the ground", said at the volcano stage): there the stage
        // is fought on foot — walk, strike, throw — and while his feet
        // stand on that plate the jump window is closed. ONE TICK OF IT IS
        // NOT: the arena is told after the figure is stepped
        // (`step_bodies` asks the ground after `lion.step`), so on the very
        // tick he lands on the plate the arena he is standing in is not
        // known yet and a press made outside it still earns its hop — the
        // coyote and buffer windows working as written, a key pressed before
        // the arena not swallowed by arriving in it. From the next tick the
        // plate refuses him, which is what
        // `lion::tests::the_arena_of_the_levels_own_bird_refuses_him_a_hop`
        // keeps.
        // CITED, NOT DROPPED: his own script authors the jump out of the
        // walk (`A_PRE_JUMP(1)=K_JUMP`, and `A_JUMP`'s rows), and every
        // other level here keeps that; the arena of the level's own bird
        // is the one place the player asked for it closed.
        if !self.stands_on_the_levels_arena()
            && self.tick - self.last_press_tick <= self.props.buffer_ticks
            && self.tick - self.last_ground_tick <= self.props.coyote_ticks
        {
            self.speed_down = -self.props.jump_velocity;
            self.grounding = None;
            self.jump_cut = false;
            self.in_jump = true;
            // Consume both windows: no double jump on the next tick.
            self.last_press_tick = NEVER;
            self.last_ground_tick = NEVER;
            if !input.jump_held {
                self.speed_down *= self.props.jump_cut;
                self.jump_cut = true;
            }
        }

        // Releasing early while rising cuts the jump (fixed minimum hop).
        if self.prev_jump_held && !input.jump_held && self.speed_down < 0.0 && !self.jump_cut {
            self.speed_down *= self.props.jump_cut;
            self.jump_cut = true;
        }
        self.prev_jump_held = input.jump_held;
    }

    /// Gravity: heavier on the fall, half near the apex while held.
    fn step_walk(&mut self, input: &StepInput) {
        let mut gravity = if self.speed_down > 0.0 { self.props.gravity_fall } else { self.props.gravity_rise };
        if input.jump_held && self.speed_down.abs() < self.props.apex_threshold {
            gravity *= self.props.apex_hang;
        }
        self.speed_down = (self.speed_down + gravity * PHYS_DT).min(self.props.max_fall);

        // Horizontal: accelerate toward the intent (crisper on ground).
        // Inside a launch arc the intent steers around the fling's
        // base speed, so a catapult throw still lands where aimed. A
        // rope's throw is the same air: `bounce` is the one law, and the
        // player's intent is his own (the user, 2026-12-04, at the rope:
        // "when lion is bumped up it should works similar like during
        // jump in air").
        let thrust = if self.grounded() { self.props.run_speed } else { self.props.air_intent };
        // A body stood on the floor of a corridor is in the same water as
        // a body swimming in it, so the corridor's floor on an asked
        // eastward velocity is asked here too — one rule, every case that
        // meets it (`lion::current`). Outside a corridor this line is the
        // line it was.
        let target_vx = self.the_currents_ask(self.launch_vx + input.dir as f32 * thrust);
        let accel = if self.grounded() { self.props.ground_accel } else { self.props.air_accel };
        self.speed_across = approach(self.speed_across, target_vx, accel * PHYS_DT);
        match input.dir {
            d if d < 0 => self.facing = Facing::Left,
            d if d > 0 => self.facing = Facing::Right,
            _ => {}
        }
    }
}
