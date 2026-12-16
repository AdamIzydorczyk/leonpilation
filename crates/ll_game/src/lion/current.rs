//! THE CORRIDOR THAT CARRIES HIM: the water a level's own lane blocks
//! make, and the three asks it answers. The band is measured once, at
//! the load, from the level's placements (`level_build::corridor_current`)
//! and said to the body exactly as the medium, the mount and the level's
//! own ending are said (`Lion::set_swim_medium`, `Lion::set_his_mount`,
//! `Lion::set_his_levels_finish`); the pace is the run's resolved
//! property corridor_current_px_s, never a number this module holds.
//!
//! THE CORRIDOR'S WATER MOVES EAST ON ITS OWN (**ENGINE LAW**, the
//! owner's word at this stretch of 2026-12-16, docs/JOURNAL.md): while
//! a body stands between the corridor's mouth and its far wall, the
//! asked eastward velocity has a FLOOR at the corridor's pace. The
//! floor is not an offset — a held back key cannot pull a body west
//! through it — and it is not gated on the swim key, because the water
//! is not what his keys drive: the control order of the same sitting
//! gates HIS OWN thrust on that key (`lion::swim::gait_intent`) and
//! stands untouched. The ask is the body's, whichever state owns it:
//! the gait asks it of its targets (`lion::swim::gait_axis_targets`)
//! and the seabed walk of its own (`lion::step::step_walk`), because
//! standing on the floor of a corridor is the same case as swimming in
//! it, and one rule answers both.
//!
//! THE SAME BAND STEERS HIM WITH THE ARROWS ALONE (**ENGINE LAW**, the
//! same owner's word of 2026-12-16, docs/JOURNAL.md): where the current
//! holds him, the up and down keys ask their line WITHOUT the swim key
//! — in the carried water the water drives and the arrows aim
//! (`Lion::the_currents_answer_the_vertical`). The control order keeps
//! its whole law everywhere else; only the band the level's own lane
//! blocks measure answers its vertical asks un-driven.
//!
//! CITED, NOT DROPPED, three numbers and one reading. The swim states
//! author `T=10,10` and the gait's cap is `lion::SWIM_SPEED` (90 px/s);
//! the seabed under it walks at `lion::RUN_SPEED`; the mount this level
//! places carries at `lion::MOUNT_RIDE_SPEED`. The corridor's pace
//! stands above all three by the owner's asking — the second stage runs
//! faster than the first — and the magnitude is an engine number,
//! measured against the passage and named as a property, because no
//! record states a current (§The water that IS the level: the records
//! state how a body moves itself, never water that moves it). The
//! reading this replaces is older than the word: since 2026-12-16 the
//! gait has answered nothing at all without the swim key, and a corridor
//! whose every metre waits for a held key is the walk-the-player-called-slow.
//!
//! THE SAME BAND ANSWERS THE VIEW PAST ITS FAR WALL. East of the
//! corridor the view gives no ground back — the ask
//! `FollowCam::keep_his_ground` and the face
//! `FollowCam::his_pictures_west_face` already carry for RAN.01's lava
//! band (`lib`'s frame loop), and `Lion::stands_past_his_levels_corridor`
//! is this level's answer to that same ask: the way back closes at the
//! corridor's far wall (the owner's word of the same sitting). Nothing
//! is added to the camera for it, and no level name is said anywhere:
//! the band is the level's lane blocks, and a level that places none
//! answers `false` and is followed both ways as it always was.

use super::Lion;

/// The corridor's water as the body is told it: the two columns it is
/// carried between — its mouth (the first lane block's own column,
/// `level_build::corridor_current` says which) and its far wall. The
/// pace is not carried here: it is the run's resolved property, so
/// `--tune corridor_current_px_s=` and a level's own section reach it
/// like every other named number.
#[derive(Clone, Copy, Debug)]
pub struct CorridorCurrent {
    west: f32,
    east: f32,
}

impl CorridorCurrent {
    pub(crate) fn between(west: f32, east: f32) -> Self {
        Self { west, east }
    }

    /// The mouth: the column the carrying starts at.
    pub(crate) fn mouth(&self) -> f32 {
        self.west
    }

    /// The far wall: the last lane block's own column.
    pub(crate) fn far_wall(&self) -> f32 {
        self.east
    }
}

impl Lion {
    /// Install the corridor this level measured. Said at the load with
    /// the medium, like every other law of this level's water.
    pub(crate) fn set_his_levels_current(&mut self, current: CorridorCurrent) {
        self.levels_current = Some(current);
    }

    /// Whether his body stands in the corridor's water right now — the
    /// case the carry answers, asked of his centre as every other body
    /// ask here is asked.
    pub(crate) fn stands_in_his_levels_corridor(&self) -> bool {
        self.levels_current.is_some_and(|band| self.centre >= band.west && self.centre <= band.east)
    }

    /// Whether he has crossed the corridor's far wall and the way back is
    /// closed behind him — the ask that closes it (`FollowCam::keep_his_ground`,
    /// the same shape `lion::ride::queries` answers for another level's lava
    /// band). LATCHED, one-way: the first centre east of the wall arms it and
    /// only a place the level names west of it — a life sent back to its own
    /// mark, `Lion::respawn` — lets it go. Asking his centre afresh every
    /// frame would be a loop, not a law: the face this ask puts on the
    /// picture's left edge holds the body west of the line it just armed,
    /// and the way back would open again the moment it did.
    pub(crate) fn stands_past_his_levels_corridor(&mut self) -> bool {
        if self.levels_current.is_some_and(|band| self.centre > band.far_wall()) {
            self.left_his_levels_corridor = true;
        }
        self.left_his_levels_corridor
    }

    /// THE CORRIDOR'S FLOOR ON AN ASKED VELOCITY: what the body is
    /// asked toward east, at least the corridor's pace wherever the
    /// corridor holds him. The gait's targets and the seabed walk both
    /// come through here, so one floor answers every state that meets
    /// it; outside the band, or in a level that authored no corridor,
    /// the asked velocity stands untouched.
    pub(crate) fn the_currents_ask(&self, asked_east_px_s: f32) -> f32 {
        if !self.stands_in_his_levels_corridor() {
            return asked_east_px_s;
        }
        asked_east_px_s.max(self.props.corridor_current_px_s)
    }

    /// THE CORRIDOR ANSWERS THE VERTICAL KEYS WITHOUT HIS THRUST: where
    /// the water has taken his side, the up and down keys steer it on
    /// their own — no swim key asked. THE LAW OF THE BAND IN ONE
    /// SENTENCE: the water drives him, his arrows aim him. CITED, NOT
    /// DROPPED: the control order of 2026-12-16 gates the vertical ask
    /// on the swim key (`lion::swim::gait_intent`) and that order
    /// stands in every water the level does not carry him through —
    /// outside this band his own thrust is still what moves him. The
    /// same sitting's word asked the second stage to run of itself and
    /// to be steered; a stage where no key answers the height is a
    /// tube slid through, not a lane aimed at its gaps.
    pub(crate) fn the_currents_answer_the_vertical(&self) -> bool {
        self.stands_in_his_levels_corridor()
    }
}
