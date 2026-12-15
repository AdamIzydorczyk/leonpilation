//! Core Lion state enums, input snapshot, combat specs, and interactive zone records.

use ll_format::manifest::StateTimeline;

use crate::lion::{BODY_TOP, MAX_WATER_BOXES, PHYS_DT};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Right,
    Left,
}

/// One physics tick of player intent, latched by the event loop between
/// frames (winit delivers presses as events; the fixed step consumes
/// them — `platformer` skill: record in Update, consume in the tick).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StepInput {
    /// -1, 0, +1 horizontal intent.
    pub dir: i32,
    /// What the direction keys SAY, walking or not: normally `dir`,
    /// and a key held without any intent to move still says it. The
    /// fight's `FC` carry answers this, not `dir` (see
    /// `Lion::apply_fight_pull`); every other law of the body asks
    /// `dir`.
    pub push: i32,
    /// A fresh press this tick (true on exactly one tick per press).
    pub jump_pressed: bool,
    /// Jump key currently down.
    pub jump_held: bool,
    /// Up/Down currently held (ladder & rope climbing intent).
    pub up: bool,
    pub down: bool,
    /// A fresh equipment-cycle press this tick (handled by the HUD,
    /// not by the lion).
    pub equip_pressed: bool,
    /// A fresh "use the held tool" press this tick (the level's
    /// machinery answers it, not the lion's movement).
    pub use_pressed: bool,
    /// A fresh "let go with what I am carrying" press this tick
    /// (`K_ALT` of his records; the caller answers it with `A_RZUT`,
    /// exactly as it answers `use_pressed` with the attack states).
    pub throw_pressed: bool,
    /// The tool key currently down. The records raise their attack
    /// states at EVERY row of the running one on `K_FIRE`, and the
    /// reference build evaluates those conditions against the live
    /// key, not an edge (`ll_play.c::live_bits_with`) — so a held
    /// tool key keeps asking, and the chain of a state that chains
    /// runs on for as long as it is held (see `Lion::step`).
    pub use_held: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Idle,
    /// A life spent: the deflation (`A_DEAD`, `seq=death`). The state
    /// is asked for by nothing the lion does — it is what losing a life
    /// LOOKS like now (see `start_deflating`) — and its rows answer no
    /// key and no world until they have run: `A_DEAD(33)=AC_TIME` is
    /// the state's own end, its `|K_ANY` a skip the caller may honour
    /// sooner. Nothing of the platformer runs through it.
    Death,
    Walk,
    Air,
    Climb,
    /// Going into the water: the authored `A_WPAD` (`seq=wet`), entered
    /// only where the level says the water is. The body holds and keeps
    /// the direction he was going; the art runs. See `start_dive`.
    Dive,
    /// `A_WYJSCIE`, the way out — the state that carries the level's own
    /// exit point (`pos 1020,692`) and turns the body left (`ldir`).
    DiveOut,
    /// The authored look-up gesture (`A_LOOKUP`) while the up key is
    /// held on the ground away from a climbable — watching the heights,
    /// never a jump.
    LookUp,
    /// The authored crouch (`A_LOOKDOWN`, `seq=look_dn`) while the down
    /// key is held on the ground away from a climbable. Its own rows say
    /// what it is: `1,200 2,200 3,200 4,200 5,300,WAIT !K_DOWN 4,200
    /// 3,200 2,200 1,200` — he squats, holds while the key is held
    /// (`WAIT !K_DOWN`), and stands back up. This is also the stance his
    /// Down-held blow rises from (`A_LOOKDOWN(4)=K_FIRE,K_F1` starts
    /// `A_FIGHT_DOWN` from row 4 of exactly these rows), so the crouch is
    /// not decoration: it is the guard he attacks from.
    LookDown,
    /// The tool wind-up with nothing to work on (`A_KAMIEN_PR` with the
    /// stick, `A_KILOF_PR` with the pickaxe, `seq=stone` / `seq=use`):
    /// the tool key is held, the tool is in his hand, and neither the
    /// level's stone nor its rock answers here. His script raises these
    /// two states for exactly that case — `A_KAMIEN_PR(1)=K_FIRE,K_F3`
    /// and `A_KILOF_PR(1)=K_FIRE,K_F4`, with no target word in either
    /// condition — and both end the same two ways, `!K_FIRE` (the key
    /// let go) and `!K_F3`/`!K_F4` (the tool out of his hand). The art
    /// is the same sheet as the real gesture, wound up and back down
    /// again and nothing else: `0,300 1,300 2,300 3,300 2,300 1,300
    /// 0,300` — he lifts the tool, holds it there while the key is
    /// held, and lowers it.
    Wind,
    /// The Walkman: `[A_TO_BOR]`, sitting down with the radio. `[A_DRAP]`
    /// raises it on `AC_TIME` — his own standing state's clock running out
    /// (see `start_walkman`) — and the sitting is nothing but its rows:
    /// six of `idle` walking backwards settle him, and over its last five
    /// he takes the radio out, those rows naming the `borring` sheet frame
    /// by frame (`StateTimeline::art`) while `VOL_MUSIC` walks 170→40.
    /// `seq=idle` is the state's own word; the art of its last five rows
    /// is not, and that is the one case on this level where the two
    /// differ (`art_switches`).
    Walkman,
    /// `[A_BORRING]` — the level's own word for the wait, and the sheet
    /// his art comes from now. `sample=2` names `metal.wav`, the radio
    /// itself, and `smpauto` on its second row says WHERE in the state to
    /// ask it. Its rows loop (`12,0` back to row 4) and write no end.
    /// ENGINE READING (README): the wait holds until the player asks to
    /// go — a key of any kind, which is what the state's own `|K_ANY`
    /// raises, and the only reading that cannot trap the player in a pose
    /// the level gave no length to.
    Boring,
    /// `[A_BOR_END]`: putting it away. Three `borring` rows back down
    /// (frames 3, 2, 1) with `VOL_MUSIC` climbing 60→190, and its own
    /// `AC_BREAK_NEXT` straight back to `[A_DRAP]` — standing.
    BoringEnd,
    /// The authored stone gesture (`A_KAMIEN`, `seq=stone`): the lion
    /// works on something with the tool in hand. Feet planted, the
    /// gesture played once.
    Pry,
    /// The authored throw (`A_RZUT`, `seq=throw`): eight 300 ms rows,
    /// `F=0,0` (no push) under a `T=10,10` cap — he stands and lets go.
    /// His own raiser is `A_RZUT(1)=K_ALT`, and the record never says at
    /// which row the fruit leaves his hand: the picture answers that, and
    /// the caller releases it at the LAST row, the first one whose art has
    /// no fruit in it (see `start_throw`). The `_UP` variant
    /// no fruit in it (see `start_throw`). The `_UP` variant
    /// (`A_RZUT_UP`, `seq=i`) is the same ask on air, and `Action::ThrowUp`
    /// runs it.
    Throw,
    /// The same ask on air: `A_RZUT_UP` (`seq=i`), the record his
    /// script keeps for a throw asked between jumps. Nothing about
    /// the ask changes — the same press, the same bag, the release
    /// off the same last-row-of-the-art law — only the record run.
    ThrowUp,
    /// The authored pickaxe climb (`A_KILOF`, `seq=use`): he cuts holds
    /// in the rock and the state's own rows pull him up them. Only the
    /// level's `KILOF_PL` box starts it; only its `RECT` band ends it.
    Chisel,
    /// The authored attack on the ground — `A_FIGHT` (`seq=fight`) with
    /// the machete, `A_FG_PACKA` (`seq=fight2`) with the packa. His
    /// rows arm and disarm the hit (`ATC_ON`/`ATC_OFF`); the caller
    /// tests its strikes only while the window is open.
    Fight,
    /// The Down-held variant: `A_FIGHT_DOWN` (`seq=fight_dn`) /
    /// `A_FG_PACKA_DN` (`seq=fight2_dn`).
    FightDown,
    /// The airborne variant: `A_FIGHT_UP` (`seq=fight_up`) /
    /// `A_FG_PACKA_UP` (`seq=fight2_up`) — `F=180,0 G=0,55`, a slow
    /// hang while the strike runs. ENGINE READING: this engine keeps
    /// its own gravity law running through it rather than the state's
    /// own force pair.
    FightUp,
    /// `A_FIGHT_END` (`seq=fight`): the recovery the script hands to
    /// after the attack — the raised pose held (the authored 1800 ms
    /// row) and the way back down.
    FightEnd,
    /// `A_DOSTAL` (`seq=hit`): the hit reaction every one of his
    /// states raises (`A_DOSTAL(1)=AC_ENEMY_ATC`) — thrown back from
    /// what struck him (`I -320,-250`) and holding it until the strike
    /// lets go. See `hit_from`.
    Hit,
    /// `A_ODLOT` (`seq=end`): the departure. The level's last animal
    /// takes him and carries him off; his own record is the whole
    /// description — rows 1..19 under `lock` (`unlock` only at row 20),
    /// `G=0,0` so the body is not his to hold up, `T=30,30`, and one
    /// way out, its own length (`A_DEAD(32)=AC_BREAK_NEXT`). Nothing of
    /// the platformer runs while it plays. See `start_departure`.
    Departure,
    /// `[A_FINISH_LEVEL]` — the level's own finish walk, first leg:
    /// the walk off his mount and to the door, its rows at their face
    /// value (`lion::load_level_finish`, ENA.03, the v0.4 order C6).
    /// The mount ride reaching the mark the level places is its only
    /// raiser (`ride::step_mount`); nothing else runs while it does.
    FinishLevel,
    /// `[A_CHANGE_LEVEL]` — the second leg, the state whose name IS
    /// its role: the change of the level. The finish state's one exit
    /// walks it (`A_CHANGE_LEVEL(1)=AC_BREAK_NEXT` in its record);
    /// when its rows are out the level's word is said and the ending
    /// flow the other endings already use takes the run.
    ChangeLevel,
    /// The balloon ride his own states author, read whole by
    /// `load_balloon_ride` and run by `step_ride` (the RAN.01 census
    /// answers 5 and 6). `[A_MA_KORONE]`: he wears the crown that was
    /// turned — the meet signal answered by HIS record, which is what
    /// opens the chain — and the state answers its side words for the
    /// walk to his balloon.
    BalloonWear,
    /// `[A_GO_TO_BALON_L/R]` (`G=400,0`, `T=90,90`): the walk to the
    /// balloon his own descriptor placed, toward the side it stands on.
    BalloonToBalloon,
    /// `[A_GO_BALON1 →] A_GO_BALON` (`uj11` rows 46→1, `LOCK`): the
    /// arrival's one-row hitch and the inflation, his records' length.
    BalloonBoard,
    /// `[A_FLY_WUL]` (`G=0,0`, `T=90,90`): the ride itself, steered by
    /// the four control keys through `A_UP_WUL`/`A_DOWN_WUL`/
    /// `A_LEFT_WUL`/`A_RIGHT_WUL` (`F=1000` thrust, per-axis caps),
    /// under the roof the level's own `sufity=` line draws.
    BalloonFly,
    /// `[A_START_LAD1]` (`G=0,200`): the descent the landing word asks
    /// for — `K_GEN2`, raised by a popped balloon's own `A_DEAD` row 6.
    BalloonLand,
    /// `[A_LADOW]` (`uj11` 1→46, ending `unlock,ldir`): set down, and
    /// the stand he called the balloon from.
    BalloonSetDown,
    /// A level's whole world is water (docs/engine-conventions.md,
    /// §The water that IS the level): the way in from a floor,
    /// `[A_TO_SWIM]` — ENA.03's own, raised from the stand/walk by
    /// `|K_JUMP,K_UP`, ended by its rows (`AC_BREAK_NEXT →A_SWIM`).
    /// Run by `Lion::step_swimming`; the family is read whole by
    /// `load_swim_medium` or not at all.
    ToSwim,
    /// `[A_SWIM]` — the gait itself, `G=0,0` on every row: no gravity
    /// in this medium. Steered by all four direction keys, 8-way, at
    /// the engine's numbers with the record's `cap (10,10)` equal-axis
    /// shape kept (`lion/swim.rs` names what it cited and what it
    /// authored).
    Swim,
    /// `[A_SWIM_WB]` — the gait's second art cycle: the two states
    /// hand `AC_BREAK_NEXT` to each other forever, and their physics
    /// pairs are identical, so this is one picture alternating, not a
    /// second body law.
    SwimTurnBack,
    /// `[A_UP]` while the up key is held and `[A_DOWN]` while the
    /// down key is held; each answers its own release (`!K_UP`,
    /// `!K_DOWN`) back to the gait, exactly as written.
    SwimUp,
    /// …the down-held half of that pair.
    SwimDown,
    /// `[A_FIRE_FWD]` — the water pose the tool key alone raises, the
    /// shot going the way he faces. A pose is a picture and an ask
    /// only: the gait's own step moves the body every tick a pose
    /// runs, and the pose's rows end it (`AC_BREAK_NEXT` back to the
    /// gait) or chain to its twins on the vertical keys. Run by
    /// `Lion::step_firing`; the family is read whole by
    /// `load_fire_family` or not at all (`lion/fire.rs`).
    FireFwd,
    /// `[A_FIRE_UP]` / `[A_FIRE_DN]` — the vertical poses the tool
    /// key with the up/down key picks; the shot goes straight up or
    /// down.
    FireUp,
    /// …the down-held half of that pair.
    FireDown,
    /// `[A_FIRE_WALK1]` / `[A_FIRE_WALK2]` — the ground pair the
    /// walk and the stand raise on the tool key, each handing back to
    /// its raiser after its rows. ENA's lion writes them, and they
    /// carry the walk class's own physics pair — the pose is again
    /// only a picture over the state the body runs.
    FireWalk,
    /// …the stand-raised half of that pair.
    FireStand,
}

/// Which of the Walkman's three states is running. The two that end by
/// themselves carry the rows they have left; the wait carries the ticks it
/// has been running instead, because its rows are a loop with no end in
/// them and its `smpauto` row is asked at a tick of that count.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Walkman {
    /// `[A_TO_BOR]`, sitting down: rows of it left to run.
    Sitting(i64),
    /// `[A_BORRING]`, the radio playing: ticks since it began.
    Playing(i64),
    /// `[A_BOR_END]`, putting it away: rows of it left to run.
    Ending(i64),
}

/// Which state of the flight's own wait is running (`BoredWait`,
/// `Lion::start_bored_wait`, `Lion::step_bored_wait`). Like the
/// Walkman's, the one-shot states are counted in their own rows and
/// hand on when those rows end, and the wait knows no end but the
/// player's key and its own rows. The BODY keeps flying while this runs
/// — `ride_fly` asks nothing of the keys for these ticks — and only the
/// picture changes, to the states' own `uj01`/`uj06`/`uj07` art.
#[derive(Clone, Copy, Debug)]
pub(super) enum Bored {
    /// `[A_BORING]`: rows of it left to run; the two branch words the
    /// entry writes are raised by the engine when they end.
    Entering { left: i64 },
    /// One of the two waits: the branch, the position within it, and the
    /// rows of the current state left to run.
    Waiting { branch: usize, at: usize, left: i64 },
}

/// Which of the player's verbs this input is asking, as a bit mask: the
/// forward/back push, the jump, the two vertical keys. `Ride::GettingOff`
/// carries the mask from the tick before, so "his own keys answer" means a
/// key going DOWN now — not one that was already down and carried him to
/// this arena. Nothing else asks it.
pub(super) fn keys_verb(input: &StepInput) -> u8 {
    u8::from(input.push != 0)
        | (u8::from(input.jump_held) << 1)
        | (u8::from(input.up) << 2)
        | (u8::from(input.down) << 3)
}

/// Whether THIS input is a key at all — the reading of a state's
/// `|K_ANY`, "any key this engine has", in one place: the Walkman's
/// wait ends on it (`step_walkman`), and so does a ride's (`step_bored_-
/// wait`) — and what a pilot asking nothing is NOT, which is what starts
/// that ride's wait (`ride_fly`, the word of 2026-12-11).
pub(super) fn asked_to_go(input: &StepInput) -> bool {
    input.push != 0
        || input.up
        || input.down
        || input.jump_pressed
        || input.use_pressed
        || input.use_held
        || input.throw_pressed
        || input.equip_pressed
}

/// Which of the lion's authored attack poses a fight runs as.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FightVariant {
    Ground,
    Down,
    Up,
}

/// One blow of an attack: the rows that carry it.
///
/// A state's row list is not one blow, and its own rows say so.
/// `[A_FIGHT]` arms two strikes — `8,300,ATC_ON … 13,100,ATC_OFF`, then
/// a second wind-up and `17,100,ATC_ON` with the arm out again — and
/// `[A_FG_PACKA]` writes `15,200,GOTO 8`, its thrust run again. The
/// original asked ONE press to run the whole state and let the state
/// cycle itself; this engine answers one press per blow, because a player
/// who presses twice means two blows and a player who presses once means
/// one. `main.rs::state_blow_spans` reads that division off the rows at
/// load time; nothing here is invented.
#[derive(Clone, Debug)]
pub struct Blow {
    /// This blow's rows, as a list of their own: the caller plays and
    /// draws them exactly as it does a whole state's.
    pub timeline: StateTimeline,
    pub atk_ticks: i64,
    /// The strike windows of THIS blow, in ticks from its first row.
    pub windows: Vec<(i64, i64)>,
    /// Its `FC` rows, at the same clock and the same relative origin:
    /// the rows the state carries the body on, `(first tick, last tick,
    /// px/s)` in the state's own frame — positive is the way the pose
    /// faces (see `StateTimeline::pull`).
    pub pull: Vec<(i64, i64, f32)>,
}

impl Blow {
    /// The wall-clock length the caller plays these rows over: the same
    /// ÷4 clock the rows' own millisecond durations say, so the pose and
    /// the state's ticks end together.
    pub fn atk_seconds(&self) -> f32 {
        self.atk_ticks as f32 * PHYS_DT
    }
}

/// One attack as read off the state: the blows its rows write, in the
/// order they write them, and the authored end the state hands to. The
/// caller builds the kit once per level at load (see `combat::FightKit`)
/// and hands a spec to `Lion::start_fight`; press N answers blow N.
#[derive(Clone, Debug)]
pub struct FightSpec {
    pub variant: FightVariant,
    pub blows: Vec<Blow>,
    /// What the state does after its last blow, read from ITS OWN record:
    /// the rows it hides the weapon with, or the sheathe state its rows
    /// name. `None` — with `end_ticks` 0 — is the record saying the
    /// attack simply ends (the air poses hand back to the jump, the crouch
    /// poses stand back up). See `main.rs::fight_end`.
    pub end_timeline: Option<StateTimeline>,
    pub end_ticks: i64,
    /// Whether the state raises ITSELF on a fresh press, written into
    /// its own header at row `x` — `A_FIGHT(x)=K_FIRE` and the same
    /// line in the other three ground states. Where it is written, a
    /// press made inside the attack answers with one more blow, and
    /// the blows the state's own rows write are CYCLED through — its
    /// first animation, its second, its first again — as many times as
    /// pressed, and the hide comes only when the pressing stops. The
    /// air poses write no such line — `[A_FIGHT_UP]` ends at row 9
    /// into the jump — and so a press made inside an air swing is only
    /// a NEW attack, never a chained one. `main.rs::load_fight` reads
    /// the flag off the baked transitions; nothing here is invented.
    pub chain_on_press: bool,
    /// Whether the key being HELD — not a fresh press — keeps that chain
    /// going. ENGINE LAW, and the player's word: all four ground records
    /// write the same self-raiser (`A_FIGHT(x)=K_FIRE` as much as
    /// `A_FG_PACKA(x)=K_FIRE`) and the reference build matches it
    /// against the live key, so nothing in the data tells a key held
    /// down from presses in series. It is the feel of the two weapons
    /// that differs: the packa's rows are ONE thrust cycling back into
    /// the next (`15,200,GOTO 8`), so holding it swings on; the machete
    /// answers one press per blow, and a long press is one swing and the
    /// put-away. `chain_on_press` still decides whether presses chain.
    pub chain_on_hold: bool,
    /// What a cycle back to the FIRST blow plays instead of its full
    /// rows: the same strike cut to begin at the state's own first
    /// `ATC_ON` row, so the chain never replays the weapon being
    /// drawn out of the backpack (`main.rs::cycle_replay`). `None` —
    /// a state whose first blow begins at its strike already, or one
    /// that never chains at all. The FIRST press always plays the
    /// full rows: that attack IS the weapon coming out of the bag.
    pub cycle_replay: Option<Blow>,
}

impl FightSpec {
    pub fn end_seconds(&self) -> f32 {
        self.end_ticks as f32 * PHYS_DT
    }
}

/// The level's water, offered to the lion for one tick: the box its own
/// region line describes, plus the row lengths of the two states the
/// level's lion script runs inside it.
///
/// ZARIA.01 writes `DRECT,988,645;1340,750` in `ANI2.DES` — the only
/// `DRECT` in the shipped set — and it is the pool: its three falls pour
/// into that box. The water has no physics of its own (`WODA`'s contact
/// verb is a no-op, `ZWODOSPD` has no script); the box and the level's
/// own ground ARE the mechanism. The pool is roofed by its bank shelf
/// (y≈506, with a 30 px hole at x 1141..1171 for getting down) and
/// floored by the stones at x 1115..1183 the lion hops across, so a
/// falling body only reaches the box where there is no floor — the near
/// side, and past the stones.
#[derive(Debug, Clone, Copy)]
pub struct Water {
    /// The authored box, normalized: left<right and top<bottom, world
    /// pixels, y down.
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    /// Rows of `A_WPAD` / `A_WYJSCIE`, in fixed-step ticks, counted
    /// from the manifest by the caller.
    pub dive_ticks: i64,
    pub exit_ticks: i64,
    /// What the exit state commands the body, read by the caller from its
    /// own command rows: `pos 1020,692` (absolute world px) and `ldir`.
    /// Neither when the state writes neither.
    ///
    /// The two water states differ here, and the shipped records say so:
    /// `A_WPAD` writes no direction at all, so the fall in keeps whichever
    /// way the lion was going; `A_WYJSCIE` writes `ldir`, and the way out
    /// turns him left — the level's near bank, the only bank its own
    /// ground reaches from that point.
    pub exit_pos: Option<(f32, f32)>,
    pub exit_left: bool,
    /// Extra boxes on the same water, as `[left,top,right,bottom]` with `top < bottom`.
    ///
    /// ENGINE READING. ZARIA.01 puts a body of water at three heads and
    /// lets it fall: the three `wodospad` columns, from their crests at
    /// y≈302..312 down into the pool the authored box covers. Its lion
    /// script asks the same test for its dive everywhere — the ground
    /// query failing, moving down, the body in a region — and the level
    /// writes a region only at the pool's bottom, so a body that steps
    /// off one of those heads falls 300 px through falling water and is
    /// only taken into the water at the end of it. A running column is
    /// therefore offered as the same water, with its own authored x span
    /// and crest; a column whose stone has been planted is not, and then
    /// nothing is falling there. Nothing else is invented: the box changes
    /// only where the same authored trigger is asked. `push_column` says
    /// where such a box begins and ends.
    ///
    /// `Water` is `Copy` and carries them inline, so the count is capped;
    /// the shipped set needs 1 region + 3 columns.
    pub extra: [[f32; 4]; MAX_WATER_BOXES],
    pub n_extra: usize,
}

/// How fast a body taken into a running column goes down it: the rate
/// that column's own art scrolls at, from its `.grp`'s `speed=6`
/// (`mechanics::COLUMN_SPEED_PX_PER_S`). He travels with the water, not
/// with the platformer's gravity: the states that run say no force is on
/// the body at all.
pub(super) const COLUMN_CARRY_PX_PER_S: f32 = crate::mechanics::COLUMN_SPEED_PX_PER_S;

impl Water {
    /// The region line's two corners, in the order they were authored.
    pub fn from_rect(rect: [i32; 4], dive_ticks: i64, exit_ticks: i64) -> Self {
        let (left, right) = (rect[0].min(rect[2]) as f32, rect[0].max(rect[2]) as f32);
        let (top, bottom) = (rect[1].min(rect[3]) as f32, rect[1].max(rect[3]) as f32);
        Self {
            left,
            top,
            right,
            bottom,
            dive_ticks,
            exit_ticks,
            exit_pos: None,
            exit_left: false,
            extra: [[0.0; 4]; MAX_WATER_BOXES],
            n_extra: 0,
        }
    }

    /// Offer one more box of the same water: a waterfall's column, from
    /// the crest its own placement names down to the pool it falls into
    /// (see `Water::extra`). False when the level has more than
    /// `MAX_WATER_BOXES` to offer.
    ///
    /// The top is lifted by a WHOLE body band above the crest, and the
    /// reason is the level's own ground under its falls. The point a region
    /// is tested against is the middle of the body band (the probe of
    /// `region_at` below), so a box that begins at the crest can only be
    /// entered by a body whose middle has already passed the crest — and
    /// ZARIA.01 puts the ground its heads are made of AT the crest of the
    /// first fall (both y=312), 2..3 px under the second (312 / 314..315)
    /// and 11 px under the third (302 / 313). A half-band lift therefore
    /// took only the third: the other two catch his feet a whole step
    /// before his middle reaches the water line, which is why walking off
    /// their heads did nothing. A full band is the smallest lift that
    /// answers all three at once: no body can reach that ground without
    /// its middle having crossed into the water first. Said in the open
    /// because it is the engine's body, not the level's geometry, that
    /// says where its falling water begins.
    pub fn push_column(&mut self, left: f32, crest: f32, right: f32, pool: f32) -> bool {
        if self.n_extra >= MAX_WATER_BOXES {
            return false;
        }
        self.extra[self.n_extra] = [left.min(right), crest.min(pool) - BODY_TOP, left.max(right), crest.max(pool)];
        self.n_extra += 1;
        true
    }

    /// Whether the LEVEL's own box contains the body at `centre`, `foot_line`. The
    /// point a region is tested against is the middle of the engine's own
    /// body band (`BODY_TOP` above the feet), which is what "the lion is in
    /// the water" means — his body is under it.
    ///
    /// ENGINE READING, and the two others were tried: the FEET (the anchor
    /// the ground query and the sprite use) put the dive above the level's
    /// own route — ZARIA.01's box starts at y=645 while the mid-lake
    /// stones it must be possible to hop between are topped at 655..662,
    /// so every jump arc over the lake dips through the box's top band a
    /// few px before landing and the crossing stops working. The HEAD
    /// (`BODY_TOP` above the feet) is never low enough: the box top is at
    /// 645, so the feet would have to reach 701 — past the world's bottom
    /// at 700 — and `A_WPAD` could never run at all.
    pub(super) fn region_at(&self, centre: f32, foot_line: f32) -> bool {
        let (probe_across, probe_line) = (centre, foot_line - BODY_TOP / 2.0);
        probe_across >= self.left && probe_across <= self.right && probe_line >= self.top && probe_line <= self.bottom
    }

    /// Whether one of the engine's fall columns takes the body at `centre`,
    /// `foot_line` — see `Self::push_column` for the box and why it is lifted.
    ///
    /// A column is not a surface to stand in: it takes a body at rest in it
    /// as well as one falling through it, which is what stops the lion
    /// standing on the head of a fall that runs — he is in falling water
    /// there, and the only thing that answers is the water.
    ///
    /// `leaping` is whether the body is in the arc of a jump the player
    /// asked for (`Lion::in_jump`). The level never asks for this split and
    /// never had to: its only water region is the pool at the foot, and the
    /// one wall it puts inside a fall's column (`1299,341,118`) begins 28
    /// px BELOW the third crest, so at the crest the original walks and
    /// jumps across dry water. A column box has to begin a whole body band
    /// above its crest to take anybody at all, and a box that generous
    /// would eat every leap across the falls too — making the top of a
    /// waterfall an impassable hole instead of a place the level's own
    /// route crosses. So: stepping off a fall's head, or resting on it,
    /// takes him in; a leap takes him over.
    pub(super) fn column_at(&self, centre: f32, foot_line: f32, leaping: bool) -> bool {
        if leaping {
            return false;
        }
        let (probe_across, probe_line) = (centre, foot_line - BODY_TOP / 2.0);
        self.extra[..self.n_extra].iter().any(|[left, top, right, bottom]| {
            probe_across >= *left && probe_across <= *right && probe_line >= *top && probe_line <= *bottom
        })
    }

    /// Whether the box the body is in is one of the engine's columns
    /// rather than the level's own region, and where such a body is
    /// carried to: the bottom of that column, which is the pool's own
    /// surface. The authored states put no force on the body (`F=0,0
    /// G=0,0`, their rows under `lock`) and the level never meant them
    /// to run in mid-air — its box is under the water line — so a body
    /// taken in at a fall's head goes DOWN with the water it just
    /// entered, at the rate that column's art scrolls, and the way out
    /// then runs where the level put it. ENGINE READING, named here and
    /// in `Lion::dive_carry_to`.
    pub(super) fn carries_to(&self, centre: f32, foot_line: f32) -> Option<f32> {
        let (probe_across, probe_line) = (centre, foot_line - BODY_TOP / 2.0);
        if probe_across >= self.left
            && probe_across <= self.right
            && probe_line >= self.top
            && probe_line <= self.bottom
        {
            return None;
        }
        self.extra[..self.n_extra]
            .iter()
            .find(|[left, top, right, bottom]| {
                probe_across >= *left && probe_across <= *right && probe_line >= *top && probe_line <= *bottom
            })
            .map(|&[_left, _top, _right, bottom]| bottom)
    }
}

/// A climbable prop offered to the lion for one tick: the column of
/// a fully-extended ladder/rope — horizontal span `left..right` and
/// the rung run `top..bottom`. `rope` selects the A_WSP_LIN pose.
#[derive(Debug, Clone, Copy)]
pub struct ClimbZone {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    pub rope: bool,
}

/// A place the level offers for the pickaxe, offered for one tick like
/// [`ClimbZone`]. ZARIA.01 authors one, and it authors all three of the
/// numbers in it:
///
/// - the `KILOF_PL,1760,590;1832,620` box — the only thing that raises
///   the lion's `AC_KILOF`, and the original asks it the same way as its
///   other region boxes, with the extra term its class verb writes: the
///   lion must be FACING RIGHT, at the rock (ported/ll_level.c `case 3`).
/// - the `RECT,1820,380;1970,410` band at the top — `A_KILOF`'s own last
///   row reads `AC_RECT`, and what follows it in the script is the way
///   out: `A_JUMP_S(2)=AC_BREAK_NEXT`, the hop onto the ledge the level
///   draws there at `(1838,371)-(1925,347)`.
/// - the step one pass of the state's rows moves the body, verbatim from
///   its `10,300,m 9,-40` rows: an arm's length up the rock and a hand's
///   width across it.
#[derive(Debug, Clone, Copy)]
pub struct ChiselZone {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub end_line: f32,
    pub step: (f32, f32),
    /// How long one pass of the rows takes on this engine's clock: the
    /// rows' authored millisecond figures at a scale named in the loader
    /// (`KILOF_ROW_MS_SCALE`) — the one state whose ms the engine takes
    /// as its own law, because its rows are the travel itself.
    pub pass_ticks: i64,
    /// Ticks from the opening of a pass to its BLOW: the row that carries
    /// the state's `m` word — the one commanding the lift, drawn fully
    /// extended into the rock — at the uniform steps the animator cycles
    /// the retained rows at. `ChiselPass::chop` reads it off the state;
    /// a zone with no such row asks its chip at the pass opening, as
    /// before.
    pub chop_ticks: i64,
}
