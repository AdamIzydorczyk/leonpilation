//! The deflation of a spent life: what the let-down draws, the clock
//! it runs at, and the sky it pays back. A life ends by being lowered —
//! the ride set down, its view returned, its pictures run at their own
//! rows — and only then does the next life begin (`World` and `lib`
//! own that order; `lion.rs`'s `respawn` asks this part when the
//! lowering is over). Named part of the `Lion`, moved verbatim by the
//! deflation split (2026-12-12): no value, arithmetic or control flow
//! changed; method paths resolve through `Lion` itself, so no caller
//! or citation moved. Same file-and-directory convention as
//! `lion/ride.rs` (docs/architecture.md §Inside ll_game).
use super::{Lion, PHYS_DT, Ride};

impl Lion {
    /// Start a spent life's deflation: `ticks` is the length of the
    /// authored `A_DEAD` rows up to the state's own exit (the caller
    /// read them), which is what a life costs BEFORE the next one is
    /// asked to run. The lion arrives at it the way he arrives at the
    /// departure: whatever he was doing simply stops being what he
    /// does. His own script says the state answers no part of the
    /// platformer — `A_DEAD` raises no state of its own and ends on
    /// its own clock.
    pub fn start_deflating(&mut self, ticks: i64) {
        if self.departure_ticks > 0 || self.departed {
            // The level's own ending outranks a lost life — a zero-energy
            // win is won, and the departure holds the body (its rows say
            // `lock`).
            return;
        }
        if ticks <= 0 {
            // No rows: the life is simply spent, and the next life is
            // asked to run at once — the sky a driven ride was cut short
            // in included (`the_sky_is_paid_back`).
            self.the_sky_is_paid_back();
            return;
        }
        self.death_ticks = ticks;
        self.death_runs = 0;
        self.fight_phase = 0;
        self.hit_ticks = 0;
        self.pry_ticks = 0;
        self.throw_ticks = 0;
        self.chisel_ticks = 0;
        self.chisel_chop = false;
        self.dive_ticks = 0;
        // …and the stand his feet were met with: a life spent is not
        // standing up from one (`Lion::stand_playback`).
        self.stand_ticks = 0;
        self.walkman = None;
        self.climbing = false;
        self.wind_tool = None;
        self.wind_ticks = 0;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
    }

    /// Whether a spent life is still deflating.
    pub fn deflating(&self) -> bool {
        self.death_ticks > 0
    }

    /// `A_DEAD(33)=|K_ANY` — the state's own named way out is any key
    /// at all. A skip ends the deflation; the next life is asked to
    /// run right away — and the sky a driven ride was cut short in is
    /// paid back at this end of the cut exactly as at the other one
    /// (`the_sky_is_paid_back`).
    pub fn skip_deflation(&mut self) {
        self.death_ticks = 0;
        self.death_runs = 0;
        self.the_sky_is_paid_back();
    }

    /// THE CUT OF A SPENT LIFE ENDS TWO WAYS, AND THE SKY IS OWED BACK
    /// AT BOTH (the user, 2026-12-07, at stage one of the sky: "after
    /// death lion is not in baloon"). The state's own record writes both
    /// exits — its rows running out, and `A_DEAD(33)=|K_ANY` — so paying
    /// the ride at only the first was a law that held just for a run that
    /// touches no key. Measured: every scripted scenario re-opened the
    /// level's ride when the cut's rows ended, and a played run — a player
    /// who is still holding up or down, or who answers the black screen
    /// with a key, which is what the record invites — kept him on foot at
    /// the spot he marked. A level whose records carry no death rows at all
    /// (`start_deflating` with no ticks) owes it back at once, for the
    /// same reason.
    fn the_sky_is_paid_back(&mut self) {
        if !self.ride_owed {
            return;
        }
        // The level's driven ride re-opens at the spot he marked, and the
        // sky's cost goes on from the number the new life starts at — the
        // next life begins in the sky (what the recordings show of this
        // level, the film reading §Q2). The records, the roof and the
        // mount stayed with him through `respawn` for exactly this tick.
        self.ride_owed = false;
        self.ride_boarded = true;
        self.ride = Some(Ride::Flying);
        if let Some(kit) = &self.ride_records {
            log::info!("the cut of a life ends and the sky takes him again: {}", kit.fly.state);
        }
    }

    /// Seconds the deflation has been running: the fixed steps it has
    /// taken, which IS the clock its rows are played on. The cut's
    /// PICTURE is framed by this and never by the length of the cut,
    /// which belongs to the tune it is heard with
    /// (`present::hud::deflation_carry`).
    #[must_use]
    pub fn deflation_seconds(&self) -> f32 {
        self.death_runs as f32 * PHYS_DT
    }

    /// Whether the view still owes him the place the engine put him at —
    /// said once by `respawn`, asked by the game's camera block and spent on
    /// the first frame it is asked there, where the law of it is written
    /// (`FollowCam::his_pictures_west_face`).
    /// The deflation, at the same law as the departure: the rows run,
    /// the body does nothing, and the record's own exit (`AC_TIME` at
    /// the row the caller counted) is the tick the next life is asked
    /// to run. His picture during it is the black cut, not the world —
    /// what moves there is the cut's own framing
    /// (`present::death_screen_sprites`).
    pub(super) fn step_deflation(&mut self) -> bool {
        if self.death_ticks > 0 {
            self.death_ticks -= 1;
            self.death_runs += 1;
            self.speed_across = 0.0;
            self.speed_down = 0.0;
            if self.death_ticks == 0 {
                // The rows ran out: this is one of the two ends the cut's
                // own record writes, and the sky a driven ride was cut
                // short in is paid back here exactly as at the other one
                // (the user, 2026-12-07; what the recordings show of this
                // level, the film reading §Q2; the why in
                // `the_sky_is_paid_back`).
                self.the_sky_is_paid_back();
            }
            return true;
        }
        false
    }
}
