//! RON manifest schema produced by `ll-cook` and consumed by `ll-game`.
//!
//! Keep this schema lean: it describes what the renderer needs to draw the
//! scene, not the legacy pipeline that produced it. Palettes are baked into
//! the RGBA PNGs at cook time, so the runtime never handles palettes.

use serde::{Deserialize, Serialize};

/// Current manifest schema version; bump on incompatible layout changes.
/// 21: object states carry the SOLID-family word their `control=` writes
/// (`ObjectAnim::solid`), which is what says whether the object is a
/// body while it is in that state.
/// 25: the level's own sound list (`manifest.sounds`, positional, with
/// the authored playback rate) and its music track name.
/// 26: each placement keeps the `sample=` it wrote (`PlacedObject::sound`)
/// — an index into that list, authored on ZARIA.01's crown and its two boxes.
/// 27: the level's own catch line (`LevelInfo::death_line`), which is its
/// `main_back` layer's height plus the engine's 500 px below the picture.
/// 28: every script state carries the sound its own header names and the
/// rows that ask for it (`StateTimeline::sound`, `ObjectAnim::sound`) —
/// `sample=N` with `smpauto` on a row, the level's word for WHEN a sound
/// belongs. ZARIA.01 writes it for the lion's verbs, every animal's
/// attack, hurt and death, the waterfall, the catapult and the ladder;
/// seven of its sound rows could not be heard at all without it.
/// 29: the lion's states carry the art-switch rows their script writes
/// (`StateTimeline::art`) — `s <stem> <frame>,<dur>`, "this row draws that
/// sheet". ZARIA.01 writes them twice: `[A_TO_BOR]` takes up his radio on
/// `borring` over the last five rows of a state that opened on `idle`, and
/// `[A_FALL_DOWN]` opens on `idle` before its falling art. Their frames
/// were being checked, and so drawn, against the wrong sheet.
/// 30: the level's music becomes a real asset (`manifest.music` is a
/// [`MusicTrack`], not just a name): the `muzyka=` module's bytes are
/// copied verbatim into `music/`, and the game renders them at load
/// with the module player in `ll_format::modmusic` — checked
/// bit-for-bit against the shipped game's own player on ZARIA.MOD.
/// 31: the cutscene films ride the bundle too (`manifest.films`): the
/// boot chain and the chapter's own film, named the way the shipped
/// game names them — the chapter film carries the chapter descriptor's
/// own name with an `.IS` tail (`ZARIA1.DES` ↔ `ZARIA1.IS`). Bytes
/// verbatim into `films/`, same law as the samples and the module;
/// the game decodes them with `ll_format::is` when it plays them.
/// 32: the film roles are corrected to what the decoded frames and the
/// user's eye at the original say (2026-11-30) — a level's own `.IS` is
/// its ENDING flight, not its opening (`level_end`), `KONIEC` is the
/// GAME's end (`game_end`); and the green title card a level carries as
/// `<stem>.PCX` is cooked to `manifest.title` so the game can open the
/// level the way the original does — with the level's name, not a film.
/// 33: `manifest.death_music` — the tune a LOST LIFE plays, which no
/// level descriptor names and no state row asks (see
/// [`Manifest::death_music`]).
/// 35: `manifest.gameplay` — the per-level law the engine used to answer from
/// its own constants (docs/archive/REFACTOR-PLAN.md P4): the life a level
/// starts with, how fast the water of its falls runs, whether its props start
/// let down and its falls already cut, whether the easy setting's doubling is
/// this level's own law, the pace band its climbs answer at, and the catch row
/// below the picture. Every field carries the engine's shipped default, so a
/// level that says nothing runs exactly as it always did — and a run's numbers
/// are data either way.
/// 36: `manifest.unclaimed` — the pictures the level's own `ETAPY` and
/// `ANIMACJE` blocks carry that NOTHING in the level names (see
/// [`Manifest::unclaimed`]). Found by measuring every record in every
/// block on 2026-12-03, at the user's ask to cook what the game holds
/// whether it uses it or not: the pause/help/yes-no/cursor art every
/// level block repeats, and the art of animals and states the shipped
/// levels never place. Baked the same way as every other sheet, listed
/// separately, and looked up by nothing today. The same version adds the
/// second kind of bundle — the game's own screens (`screens.rs`): the
/// `ANIMACJE/MENU` map art, the `ETAPY/CHEATS` portraits, the two tunes
/// no level names (`manifest.tunes`), and the boot and credits films —
/// and `manifest.authored`, the pictures this repository drew itself and
/// now carries inside the bundle that uses them instead of beside the
/// sources.
/// 37: `manifest.screens` — the SCREENS the block's `.MNU` records define
/// (see [`Manifest::screens`], `ll_format::mnu`): the map, the option
/// form, the restart and continue asks, the calibration screen, and per
/// level its pause plate, its back-to-menu ask and its help pages. A
/// record of places, keys and named pictures, copied line for line. The
/// `.MNU` records exist only in the HD twins (`data/original/hd/`), and
/// 66 of them are there; none was read before this version.
/// 38: `manifest.screens_art` + the `screens/` directory — the split the
/// screens themselves made of `unclaimed`. Measured over every shipped
/// block on 2026-12-03 (asked: "unclaimed now seems be misleading name
/// for dir"): of 390 carried pictures, 321 are named by a block's own
/// `.MNU` lines — the plate, the ask's words, the help pages, the
/// pointer — and only 69 are named by nothing. A picture the level's
/// screens name is CLAIMED by the level, by its screen records; the
/// honest split is theirs, not ours: the screen-named art now stands in
/// the bundle's `screens/` and is listed under [`Manifest::screens_art`],
/// and `unclaimed` keeps only what no record names at all. Same bakers,
/// same PNGs, one carried fact sorted by who asks for it.
/// 39: `ObjectAnim::signals` — the `GEN <command>` words object states write
/// on their rows, kept beside those rows. `CROCODIL.MOV` of ZARIA.02
/// (the census, docs/roadmap/v0.3-0.9.md, 2026-12-03) writes
/// `GEN AC_SHOW_CROWN` on the first row of its `[A_DEAD]` and
/// `GEN AC_XCHG_LEVEL` on its last: the level telling the engine, from
/// an animal's own death, to show its crown and to change the level.
/// The words were already parsed — the parser keeps every row's
/// directives verbatim — but the object cook read none of them, so no
/// bundle carried them and no level could end this way.
/// 40: `level.world_size` is the extent the level's OWN records state,
/// no longer the size of its `main_back` picture
/// (`pipeline.rs::the_levels_own_extent`; the RAN.01 census answer 2
/// opening the answer the ENA.03 census answer 1 confirmed,
/// 2026-12-06): `back_rect=` is the statement, and where a level states
/// one its `platformy` polylines and its `blokady` FACES extend it — a
/// wall's face answers how far, its length runs under the floor and
/// answers nothing about depth (`RAN.BLK` authors a 450-deep face on a
/// 400-tall level; `ENA1.BLK` a 1000-deep one on a 574-tall one). A
/// level that states no extent keeps the backdrop it was painted on.
/// Measured over the thirteen targets, exactly two worlds move — RAN.01
/// 3200×400 → 28880×400 and ENA.03 960×574 → 7500×574 — because only
/// those two paint less than their own records reach; the other eleven
/// are byte-identical here, their geometry standing inside what they
/// paint or stating nothing (both ZARIA levels, SADES.06 and TUNGA2.12
/// write `back_rect=` empty). `level.death_line` is that height plus the
/// authored catch row, so it moves with the height and nowhere else. A
/// CHANGED value, not an addition: no `#[serde(default)]`, and the gate
/// stays exact — a bundle the old cook wrote is refused out loud and
/// re-cooked.
/// 41: `ceilings` — the records of the level's `sufity=` file, carried
/// verbatim like the walls (`ll_format::suf`; the RAN.01 census
/// answers 4 and 5, 2026-12-06). A level that wrote a sky wrote it in
/// a record: `ran.suf` (`1` then `20,100,28800`) is the first this
/// repository was handed, and its third number reads ACROSS, not down —
/// 28 800 down from y=100 on a level 400 tall says nothing, while
/// `ran.blk` puts the world's faces at -1 and 28880 and a span
/// 20..28820 is the sky-line those records agree on. Six levels name
/// `none.des`, which is the real record `0`: parseable, silent, no new
/// warn (measured over the thirteen-target loop, whose warn count
/// stays three). Measured: six bundles carry records — RAN.01 1,
/// ENA.03 1, SADES.06 6, TUNGA2.12 4, KARA.07 3, KADMAR.07 1 — and
/// the other seven carry none.
/// 42: `lions_own` on a placement — true when the level's LION
/// descriptor (the fourth `lew=` field) placed it (the RAN.01 census
/// answer 5, 2026-12-06). RAN.01's `lewran.des` places his balloon,
/// `BAL_RAN,dummy,balon.mov,14520,210`; the engine must know that one
/// is the balloon his chain walks to, and a backdrop's still balloon
/// answers the same shape and is not his. An addition:
/// `#[serde(default)]`, so only the marked placements carry the word.
/// 43: `physics` on a lion state timeline — the `F`/`T`/`G` the state's
/// own header commands, carried like an object script's (the RAN.01
/// census answer 5, 2026-12-06: the balloon ride runs by `A_UP_WUL
/// F=0,1000 T=11,90` and `A_FLY_WUL T=90,90 G=0,0` — "no gait is
/// invented, `A_*_WUL` are ordinary states with `F`/`T`/`G`"). The
/// lion's states the engine already runs keep their tuned numbers;
/// the word is carried, read by the ride.
pub const FORMAT_VERSION: u32 = 44;

/// How a level runs the engine's generic machines — the law a level authors
/// about ITSELF (docs/archive/REFACTOR-PLAN.md P4). Until now these were engine
/// constants and command-line flags; they are the level's: `ll-game` reads them
/// as the defaults for a run of THIS bundle, and a command-line flag overrides
/// one run only. The defaults are the numbers every shipped level has always
/// run by — recording them here changes nothing, it says them out loud.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Gameplay {
    /// The life the lion starts this level's FIRST life with,
    /// 0..=100. The original's level-start verb lands energy 100
    /// (reference PR-550); `--energy` asks for less for one
    /// scenario. This is the start law only: a NEW life inside a
    /// level refills to full (`lion::ENERGY_AT_START`, the
    /// original's same level-start verb re-read on respawn) — that
    /// refill is engine law, not a level's word.
    pub energy_at_start: f32,
    /// How fast the water of a running fall scrolls down its column,
    /// px per second. The shipped number is the art's own pattern
    /// (27 px of column per pattern repeat) at 6 repeats a second:
    /// 162 px/s, exactly `ll_game`'s `COLUMN_PATTERN_PX ×
    /// COLUMN_STEPS_PER_SECOND` — the picture's scroll, not a tuned
    /// value (the prose "161" was a rounding slip; the P4 pin test
    /// is what keeps the two numbers one number).
    /// `--water-speed` overrides one run.
    pub water_speed: f32,
    /// The level starts with its waterfalls already closed — the state
    /// after its boulders are worked and seated, which a scenario
    /// otherwise reaches only by playing (`--dry-falls` is the same
    /// ask for one run).
    pub dry_falls: bool,
    /// The level starts with its ladders and ropes already let down,
    /// in the state their own trigger parks them in (`--climbs-down`
    /// for one run).
    pub climbs_down: bool,
    /// The easy setting is this level's law: a question-mark box
    /// gives a second time (`0x3e64e`, the original's difficulty
    /// word; `--easy` asks for one run).
    pub easy: bool,
    /// The band a measured climbing pace has to fall in to be a
    /// climb, px/s. The band's law (why these edges): the level's
    /// own pickaxe climb — 40 px/s, its `m 9,-40` at a pass a
    /// second — sits in the middle of it, and both edges are a long
    /// way from anything this level's art measures (its ladder pose
    /// draws 31 px/s, its rope pose 59). Below the floor a climb is
    /// an errand the player cannot finish; above the ceiling the
    /// arms stop being the picture's motion, which is the very thing
    /// this measures against.
    pub climb_pace_min: f32,
    /// The ceiling of that band (see [`Gameplay::climb_pace_min`]).
    pub climb_pace_max: f32,
    /// The catch row below the picture's bottom edge: a lion that
    /// falls this far below it is out of the world (the absolute line
    /// is cooked into [`LevelInfo::death_line`]). The original's
    /// number, not this engine's: the reference reads the shipped law
    /// as the `main_back` layer's height plus `0x1f4`, and its
    /// per-level census prints 1 200 for ZARIA.01 — whose
    /// `main_back=2` is `plan1.pcm`, 2 240×700. Every level in the
    /// shipped set measures the same way; nothing in a `.DES` writes
    /// a line of its own.
    pub death_line_below: u32,
}

impl Default for Gameplay {
    fn default() -> Self {
        Self {
            energy_at_start: 100.0,
            water_speed: 162.0,
            dry_falls: false,
            climbs_down: false,
            easy: false,
            climb_pace_min: 20.0,
            climb_pace_max: 80.0,
            death_line_below: 500,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SizeU32 {
    #[serde(rename = "w")]
    pub width: u32,
    #[serde(rename = "h")]
    pub height: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PointI32 {
    #[serde(rename = "x")]
    pub left: i32,
    #[serde(rename = "y")]
    pub top: i32,
}

/// Where and how the engine starts the level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelInfo {
    pub name: String,
    /// Playfield extent in pixels (the main backdrop's size).
    pub world_size: SizeU32,
    /// Protagonist start position in world pixels, y down.
    pub spawn: PointI32,
    /// The line a body has to fall past to be OUT of this level, y down.
    /// It is NOT the bottom of the picture: the original measures it from
    /// its own backdrop and 500 px below it, so a body leaves the drawn
    /// world and keeps falling for half a screen before the level answers.
    /// On ZARIA.01 `main_back=2` is `plan1.pcm` at 2 240×700 and the line
    /// is 1 200 — the number the reference's per-level census prints for
    /// this level, from its read of the shipped law (`+ 0x1f4`).
    pub death_line: u32,
}

/// A baked background layer, already RGBA.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BakedLayer {
    pub name: String,
    /// Relative draw order; higher draws on top. Backdrop is below props.
    #[serde(rename = "z")]
    pub depth: i32,
    /// Path relative to the manifest file.
    pub png: String,
    pub size: SizeU32,
    /// Authored scroll speed in percent per axis, from the level's
    /// `speed=` line (`39,40;85,66;100,100` — one entry per `tlo`
    /// layer): 100 draws at the world's own pace, 39 crawls past at
    /// 39% of it. The two axes are separate numbers in the original,
    /// which is what makes the backdrop drift in all four directions,
    /// not only sideways.
    pub scroll: [u32; 2],
}

/// One sprite of a baked prop layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropRect {
    /// Rectangle inside the props PNG.
    #[serde(rename = "x")]
    pub left: u32,
    #[serde(rename = "y")]
    pub top: u32,
    #[serde(rename = "w")]
    pub width: u32,
    #[serde(rename = "h")]
    pub height: u32,
    /// World position of the sprite's top-left corner, y down.
    pub pos: PointI32,
}

/// A props sheet: one PNG, sprite placement baked from the level DES.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropsSheet {
    pub name: String,
    #[serde(rename = "z")]
    pub depth: i32,
    pub png: String,
    pub size: SizeU32,
    pub props: Vec<PropRect>,
}

/// The pixels a frame actually paints, inside its own cell. A `.SEQ`
/// element is baked at its declared canvas (`pipeline::bake_sheet`), and
/// the canvas is not always the art: RAN.01's `GPTAK_RA` members carry a
/// 45×30 bird inside the full 200×151 element canvas, while the same
/// bird's other members are baked tight. This is the difference the
/// engine cannot guess — a cell is a rectangle of the PNG, an art is a
/// creature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameInk {
    /// Rectangle inside the frame's own cell.
    #[serde(rename = "x")]
    pub left: u32,
    #[serde(rename = "y")]
    pub top: u32,
    #[serde(rename = "w")]
    pub width: u32,
    #[serde(rename = "h")]
    pub height: u32,
}

/// One frame inside a sprite-sheet PNG.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpriteFrame {
    #[serde(rename = "x")]
    pub left: u32,
    #[serde(rename = "y")]
    pub top: u32,
    #[serde(rename = "w")]
    pub width: u32,
    #[serde(rename = "h")]
    pub height: u32,
    /// Anchor inside the frame: the body's reference point. x is the
    /// source body origin (flipped frames mirror it across the frame
    /// width); y is normalized at cook time to the art's foot line (last
    /// opaque row + 1), which is what the ground collision places
    /// against the terrain.
    pub anchor: PointI32,
    /// The source anchor verbatim (0,0 when the frame had none). The
    /// level's object placements were authored against THIS point — the
    /// game draws an element at `pos - (f0, f2)` — so placed objects
    /// must not use the normalized foot anchor.
    #[serde(default)]
    pub source_anchor: PointI32,
    /// The art inside this frame, walked off the mask at bake time —
    /// `None` says the cell IS the art (a whole bitmap, a frame that
    /// paints nothing, or a bake that never saw a mask). An engine that
    /// stands a creature on its picture stands it on THIS rectangle: the
    /// body it fights with and the picture it shows are one shape, and a
    /// frame whose canvas is bigger than its creature stops being a body
    /// four times the size of the animal drawn in it (`FrameInk`; the
    /// law: `docs/engine-conventions.md`, "A body is its ink, not its
    /// canvas"). A frame baked tight — every lion, boss and animal of
    /// this game except four `.SEQ` records of RAN.01 — answers the whole
    /// cell, and nothing about it moves.
    #[serde(default)]
    pub ink: Option<FrameInk>,
    /// Water-life frames only: the row of the bright-teal surface ring
    /// the art carries at the pond line (topmost row of the ring,
    /// detected at cook time). A frame packed around a leap keeps its
    /// ring wherever the art put it, so no global anchor rule aligns
    /// such a loop — the game pins THIS row to the water line instead.
    /// None for frames without a ring (fall back to the foot line).
    #[serde(default)]
    pub water_line: Option<i32>,
}

/// A baked sprite sheet: one PNG plus the frames packed into it.
/// Art is shared; per-state playback lives in `StateTimeline`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpriteSheet {
    /// Engine-facing name (the `.MOV` `seq=` stem, e.g. "walk").
    pub name: String,
    pub png: String,
    pub size: SizeU32,
    pub frames: Vec<SpriteFrame>,
}

/// Playback of one animation state: frames of a shared sheet with durations.
/// The physics the state's OWN script commands — the same `F`/`T`/`G`
/// words an object script writes — when the state writes them. The
/// lion's physics stay this engine's tuned numbers for the states it
/// already runs; the word is carried so the states it does not run yet
/// are in the bundle when they arrive: RAN.01's balloon ride is steered
/// by `A_UP_WUL F=0,1000 T=11,90` and `A_FLY_WUL T=90,90 G=0,0`, and
/// the RAN.01 census answer 5 is explicit that no gait is invented —
/// `A_*_WUL` are ordinary states with `F`/`T`/`G`. (`FORMAT_VERSION`
/// 43; the RAN.01 census, 2026-12-06.)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateTimeline {
    /// Legacy state name, e.g. "A_WALK" (engine maps inputs to these).
    pub state: String,
    /// Sheet this state plays from.
    pub sheet: String,
    /// (frame index into the sheet, display duration ms).
    /// Durations come from the legacy `.MOV`; gameplay timings are tunable.
    pub timeline: Vec<(usize, u32)>,
    /// Rows that draw a DIFFERENT sheet than the state's own: an authored
    /// `s <stem> <frame>,<duration>[,directives]` line names the art for
    /// its own row. Carried as `(row, sheet name)`, the row being an index
    /// into [`StateTimeline::timeline`]. The frame such a line names counts
    /// the frames of the sheet IT names, so it is checked against that one
    /// — an index into one sheet is not an index into another.
    ///
    /// ENGINE READING (scope): the line says which art a ROW draws and the
    /// rows around it say nothing, so it is read as that row's own. The
    /// wider reading — "from here on, always" — cannot be right:
    /// `[A_FALL_DOWN]` opens with `s idle 1,300` and then writes two plain
    /// rows, and under the wider reading its `seq=fall_dn`, the art the
    /// whole state exists to draw, would never be used.
    ///
    /// ZARIA.01 writes these in 12 rows of 2 of its scripts — both of them
    /// the lion (`LEW.MOV`, `LEWPL.MOV`), both eloquent: `[A_TO_BOR]` sits
    /// down on `seq=idle` and takes up his radio over its last five rows
    /// (`s borring 1,400` … `s borring 5,400`, which walk `VOL_MUSIC` down
    /// 170→40 as he settles), and `[A_FALL_DOWN]` starts on his standing
    /// pose before the falling art. Census: `cargo run -p ll_cook
    /// --example art_switches`; no object script of this level writes one,
    /// which is why `ObjectAnim` has no such field. The numbers happen to
    /// sit inside both sheets today, so no row moves — what was missing was
    /// the word about WHICH art to draw, and nothing drew it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub art: Vec<(usize, String)>,
    /// The state's COMMAND rows, verbatim, in document order: lines that
    /// write a directive and draw no art (`0,0,lock`, `0,0,ldir`,
    /// `0,0,pos 1020,692`). Everything else in a state is art or timing
    /// and is already in `timeline`; these are instructions the script
    /// gives the object itself. The cooker executes none of them.
    ///
    /// In the shipped lion script exactly one state has them:
    /// `A_WYJSCIE`, the way out of the water, whose four commands are
    /// `lock`, `ldir`, `pos 1020,692`, `wait AC_TIME`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<String>,
    /// The motion a row of art commands the body: `(row, dx, dy)`, rows
    /// indexing into `timeline`, in document order. This is an `m dx,dy`
    /// word written on a frame line — the script moving the object while
    /// its art runs, not physics.
    ///
    /// In the shipped lion script exactly two states write it: `A_KILOF`,
    /// the pickaxe climb, whose `10,300,m 9,-40` rows are the lion cutting
    /// holds and pulling himself up an arm's length at a time, and
    /// `A_SCIAG`, the rope slide, whose `m 0,1` rows let him down a
    /// handbreadth at a time. No object state in any shipped level writes
    /// one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moves: Vec<(usize, i32, i32)>,
    /// The row loops the script writes: `(row that jumps, row it jumps
    /// back to)`, both indexing into `timeline`, in document order. A
    /// `GOTO n` / `GOTO_REL n` word on a frame row is the state saying
    /// "these rows again" — the cycle of a chop, a swing, a fish at the
    /// surface. ENGINE READING of the two spellings: both name a row of
    /// this state's own row list, so both are read as that row; the
    /// shipped scripts never disagree about which row is meant.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loops: Vec<(usize, usize)>,
    /// The velocity a row of art asks the body to hold: `(row, dx, dy)`,
    /// rows indexing into `timeline`, in document order. This is an
    /// `FC dx,dy` word written on a frame line. Where `m` moves the body
    /// outright, `FC` is the engine's PULL channel: the reference build's
    /// PR-250 traced it to the block the velocity integrator reads, and
    /// to the soft form of a pull — the body is carried toward the pair
    /// and no further, never pushed past it.
    ///
    /// In the shipped lion script three states write it: `A_FIGHT`, the
    /// machete blow, whose `9,300,FC 100,0` … `19,200,FC 120,0` rows
    /// carry him into the swing, and `A_JUMP`/`A_JUMP_S`, whose `FC 30,0`
    /// and `FC 80,0` rows are the jump's own forward drift. No object
    /// state in any shipped level writes one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pull: Vec<(usize, f32, f32)>,
    /// The hand-offs the state's own lines name: `(the state it hands to,
    /// the row OF THAT STATE the line names, the condition words)`, in
    /// document order and verbatim — `A_FIGHT_END(1)=AC_BREAK_NEXT` is
    /// the machete's way into its sheathe, `A_FG_PACKA(x)=K_FIRE` keeps
    /// the packa's thrust running while the key is held, and the
    /// sheathe's own `A_FIGHT(6)=K_FIRE,K_F1` re-arms a new swing from
    /// the sheathe at the guard row, not from the wind-up. Only lines naming another
    /// state of the same record are kept: `time=350` is a property of the
    /// state, not a hand-off, and the parser cannot tell them apart.
    /// The lion's fight family is the reason these are kept: which state
    /// an attack ENDS in is the record's business, and the packa's answer
    /// is not the machete's. No object script needs them — those hand-offs
    /// are read at the object level (`ObjState::transitions`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<(String, Option<String>, String)>,
    /// The windows a state arms its own attack: `(row that writes ATC_ON,
    /// row that writes ATC_OFF)`, both inclusive, indexing into
    /// `timeline`. This is the original's own law of hurting things —
    /// `PR-549/PR-553`'s pinned rule is that damage flows ONLY through
    /// these authored windows, never through a bare touch. The lion's
    /// `A_FIGHT` rows are the ones that need them: his machete lands at
    /// the rows between `8,300,ATC_ON` and `13,100,ATC_OFF`, and the
    /// packa states are the same pattern on their own rows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub atc: Vec<(usize, usize)>,
    /// The sound this state asks for: `(N, rows)` where `sample=N` on the
    /// state's header names row N of the level's `sounds` list, and
    /// `rows` are the rows of `timeline` carrying `smpauto` — the rows
    /// where the script says to ask it. PR-432 read the row verb and
    /// PR-551 the placement property: `smpauto` on a row and `sample=`
    /// under a placement (`PlacedObject::sound`, which this engine
    /// already plays for the crown and the grabbable fruit) reach the
    /// same routine, so one number means one row of the level's list
    /// either way. ZARIA.01 writes it for the lion's own states —
    /// `[A_FIGHT] sample=0` asked from `9,100,smpauto` and again from
    /// `15,100,smpauto`, two swings of one state, `[A_KILOF] sample=8`
    /// asked once at `5,300,smpauto` and reached again by the state's own
    /// loop — so WHEN a sound belongs is the level's word, beside the
    /// attack windows above. A state that names a sample and writes no
    /// such row asks at its first row (`A_PRE_JUMP` of `LEW.MOV` is the
    /// only one here, and its sample is the jump's own): ENGINE READING,
    /// the only alternative being silence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound: Option<(u32, Vec<usize>)>,
    /// The `time=N` word the state's header holds for itself, verbatim:
    /// the countdown one of its `TARGET(ROW)=AC_TIME` lines acts on. Its
    /// unit is not readable from the shipped data. ZARIA.01 writes
    /// `time=350` on `[A_WAIT]` of its question-mark boxes — where the
    /// game's own reading of the number, 350 ms of open box, is what the
    /// box does on screen — and `time=350` again on `[A_DRAP]`, the
    /// lion's rest, where the same number would sit him down inside his
    /// own first standing row. Carried, not interpreted; the wait his
    /// `A_TO_BOR(1)=AC_TIME` states is one pass of `[A_DRAP]`'s own rows,
    /// which the game reads from the row list (`rows::row_clock_seconds`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<u32>,
    /// The `F`/`T`/`G` this state's header commands, carried like an
    /// object script's (`ObjectPhysics`: accel, cap, gravity — the same
    /// words, the same order). The lion's states this engine already
    /// runs keep their tuned numbers; this word is carried for the ones
    /// it runs by their records — RAN.01's ride: `A_UP_WUL F=0,1000
    /// T=11,90`, `A_FLY_WUL T=90,90 G=0,0` (the RAN.01 census answer
    /// 5: no gait is invented). `FORMAT_VERSION` 43, 2026-12-06.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physics: Option<ObjectPhysics>,
}

impl StateTimeline {
    /// The art one of this state's ROWS asks for: which sheet to draw and
    /// which frame of it. A row's `f,d` is that row's own art, and an
    /// `s <stem>` line names the art of the ONE row it is written on —
    /// `[A_FALL_DOWN]` opens on `s idle 1,300` and its very next row is
    /// `seq=fall_dn` again, which is why the line is not read as "from
    /// here on, always". A row that names nothing draws the state's own
    /// `sheet`. A pacing row (`0,d`, [`NO_ART_FRAME`]) draws nothing: it
    /// holds the picture of the last row that did, exactly as [`frame_at`]
    /// resolves it for a placed object's timeline. A row number past the
    /// end of the list is not this state's art at all.
    pub fn row_art(&self, row: usize) -> Option<(&str, usize)> {
        let named = |row: usize| {
            self.art.iter().find(|(at, _)| *at == row).map_or(self.sheet.as_str(), |(_, name)| name.as_str())
        };
        for back in (0..=row).rev() {
            let (frame, _) = *self.timeline.get(back)?;
            if frame != NO_ART_FRAME {
                return Some((named(back), frame));
            }
        }
        None
    }
}

/// Frame index for an authored `0,duration` pacing row: it advances no
/// art — the current picture simply holds for that duration. Shipped
/// scripts use these heavily (360+ rows; every object loop ends with
/// one, e.g. the fish parks at its surface-ring frames between leaps:
/// `0,4400,GOTO 2`). Resolve draw frames through [`frame_at`].
pub const NO_ART_FRAME: usize = usize::MAX;

/// The frame to draw for a timeline `entry`: a real frame resolves
/// itself; an [`NO_ART_FRAME`] row holds the last real entry before it
/// (the picture on screen), or the next real entry if it precedes all
/// art. `None` only when the timeline carries no real frame at all —
/// callers fall back to the state's own `frame`.
pub fn frame_at(timeline: &[(usize, u32, bool)], entry: usize) -> Option<(usize, bool)> {
    let real = |index: usize| {
        (index < timeline.len() && timeline[index].0 != NO_ART_FRAME).then(|| (timeline[index].0, timeline[index].2))
    };
    let entry = entry.min(timeline.len().saturating_sub(1));
    real(entry).or_else(|| (0..entry).rev().find_map(real)).or_else(|| (entry + 1..timeline.len()).find_map(real))
}

/// Static ground polylines in world pixels, y down (cooked from `.PLT`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ground {
    pub polylines: Vec<Vec<PointI32>>,
}

/// One playable state of an object's script, baked: which (leaf-scoped)
/// sheet it draws and its authored timeline (frame index, per-frame
/// step, mirror flag from negative frame numbers).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObjectAnim {
    /// Script state name: A_RUN (rest/locomotion), A_ATAK, A_DOSTAL, ...
    pub state: String,
    pub sheet: String,
    /// Frame this state opens with (its rest pose).
    #[serde(default)]
    pub frame: u32,
    /// The opening frame's authored mirror flag.
    #[serde(default)]
    pub mirrored: bool,
    /// Empty = static hold of `frame`. The middle value is per-frame
    /// duration in ms for time-fed states — or, when `by_x` is set,
    /// the distance threshold in px travelled before that frame
    /// advances (measured `obj_walk` law: BY_X states are fed by
    /// distance, and their authored steps are 2..10 px, not ms).
    /// A frame index of [`NO_ART_FRAME`] is an authored pacing row:
    /// no new art, the current picture holds for that duration.
    #[serde(default)]
    pub timeline: Vec<(usize, u32, bool)>,
    /// The windows this state arms its own attack: `(row that writes
    /// ATC_ON, row that writes ATC_OFF)`, inclusive, exactly as the lion's
    /// [`StateTimeline::atc`] reads the same words. These are the rows a
    /// hit may land on — `PAJAKZ.MOV` writes `-7,400,ATC_ON` and lets go
    /// only at `-12,400,ATC_OFF`, the last row its spider draws, so the
    /// bite is out at the END of that state, at the same moment the art
    /// has its fangs out. A state that writes neither arms nothing and
    /// the game falls back to its own shape of an attack.
    #[serde(default)]
    pub atc: Vec<(usize, usize)>,
    /// The row inside its own armed window where this state's ART is out
    /// furthest — the row a blow belongs on. Measured at bake time off the
    /// packed frames: each row's ink is placed by its own anchor (the foot
    /// line, which every frame of a state shares by construction) and
    /// compared with the pose the object rests in, its standing state's
    /// rest frame; the row whose pose is furthest from that rest pose is
    /// the one that reaches. `None` when the state arms no window, when
    /// its art does not move at all, or when it draws a state that is not
    /// the object's own art.
    ///
    /// This is not decoration: the window's FIRST row is a lowered head on
    /// its way down and its deepest reach is the next one, so a blow spent
    /// at the opening lands before the animal has finished its swing. The
    /// row is carried rather than measured in the engine because the ink is
    /// here at bake time and not at run time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<usize>,
    /// The row loops this state writes for itself: `(the row that jumps,
    /// the row it jumps back to)`, in the same row numbers
    /// [`ObjectAnim::atc`] uses. A `GOTO n` names one of the state's own
    /// rows from 1; `GOTO_REL`/`GOTOREL` with a NEGATIVE number counts
    /// rows back from the row that wrote it. `[A_DEAD]` of `SEP.MOV` ends
    /// `-12,400,GOTO_REL -3`, and that word is the whole of what the
    /// dying bird does next: the four rows of it hanging under its
    /// parachute, again, and never the standing rows before them. Kept
    /// apart from the state's lengths because a loop point is not a
    /// duration — see the game's `Tempo::LegacyLoopFrom`.
    #[serde(default)]
    pub loops: Vec<(usize, usize)>,
    /// The sound this state asks for, `(N, rows)` — the same two words
    /// and the same meaning as [`StateTimeline::sound`], read off this
    /// level's object scripts: `[A_DOSTAL] sample=11` of `NOS.MOV` asked
    /// from its first row, `[A_ATAK] sample=20` of `LICHA3.MOV` asked
    /// from the same row that writes `ATC_ON`, `[A_DROP] sample=6` of
    /// `DRAB.MOV` asked as the ladder starts down. This is how the level
    /// says what its animals and machines SOUND like when they are hit,
    /// bite and move, and it is not derivable from any name: `LICHA` — a
    /// louse — is answered by `liszka.wav`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound: Option<(u32, Vec<usize>)>,
    /// The `time=N` word this state's header holds for itself, verbatim
    /// and uninterpreted, as [`StateTimeline::time`] describes it.
    /// ZARIA.01 writes `time=350` on `[A_WAIT]` of its two question-mark
    /// boxes, and that is how long the box stays open: a property of the
    /// state, and NOT a hand-off — which is what this engine's first
    /// reading of this parser had it as.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<u32>,
    /// The `GEN <command>` words this state's rows write, as `(row that
    /// wrote it, the command verbatim)`, in the same row numbers
    /// [`ObjectAnim::atc`] uses. These are the level sending the engine
    /// a signal from inside an animation — nothing here is derivable
    /// from the art or the movement. `CROCODIL.MOV` of ZARIA.02 is the
    /// record that put this here: its `[A_DEAD]` writes `GEN
    /// AC_SHOW_CROWN` on its first row (the level's word to draw its
    /// crown) and `GEN AC_XCHG_LEVEL` on its last — the level's own
    /// word that beating this animal finishes the level. A state that
    /// writes no such word carries none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub signals: Vec<(usize, String)>,
    /// `control=BY_X`: locomotion state, animation fed by distance.
    #[serde(default)]
    pub by_x: bool,
    /// The SOLID-family word this state writes in its `control=`, kept
    /// verbatim (`SOLID`, `SEMI_SOLID`, `SOLID2`), and `None` when the
    /// state writes none. This is what says whether the object is a BODY
    /// at all while it is in this state: ZARIA.01 writes `SOLID` on
    /// `[A_STAND]` of the three boulders and nowhere else, `SEMI_SOLID`
    /// on `[A_RUN]`/`[A_ATAK]`/`[A_DOSTAL]` of the spider, rhinoceros
    /// and lizard (NOT on their `[A_DEAD]`), and no such word at all for
    /// the fish, the boar and the fruit. The reference build asks the
    /// CURRENT state for it (`ll_level.c::FUN_00053ae0`: "an object is A
    /// when its CURRENT state carries SOLID (flag word 0x400)").
    #[serde(default)]
    pub solid: Option<String>,
    /// Present when this state carries its own `F`/`T`/`G` words: the
    /// physics the object obeys WHILE IN THIS STATE. Every moving object
    /// in the shipped data states them per state — a held stone
    /// (`A_STOP … T=30,30 G=0,130`) falls without being driven
    /// sideways, the same stone rolling (`A_GO … T=12,1 G=-70,70`) is
    /// driven down the cliff. `PlacedObject::physics` is the mover's
    /// state, kept for whoever has no state of its own.
    #[serde(default)]
    pub physics: Option<ObjectPhysics>,
    /// The first frame line's `WAIT <cond>` directive, kept verbatim:
    /// the state HOLDS its rest frame until the engine condition fires.
    /// In the shipped data: `K_GEN1` = contact with the lion (catapult
    /// / palm / ladder trigger), `K_NEVER` = hold forever (the ladder's
    /// final extended state).
    #[serde(default)]
    pub gate: Option<String>,
    /// Authored transition lines `(target state, condition)` verbatim;
    /// the engine maps `K_GEN1` to contact and `AC_BREAK_NEXT` to
    /// "this one-shot finished" and never fires `K_NEVER`.
    #[serde(default)]
    pub transitions: Vec<(String, String)>,
    /// The `F dx,dy` a frame row writes: the velocity the body takes at
    /// that row, kept with the row that wrote it (index into
    /// `timeline`, like [`ObjectAnim::atc`]). This is the throw word:
    /// `[A_RZUT]` of both `KOKOS.MOV` and `JAJO.MOV` opens with
    /// `1,1,F 1200,-300` while the state's own `T=0,0` says the body has
    /// no locomotion of its own — so that one word IS the fling, and
    /// nothing else in the record gives the thrown object a speed.
    #[serde(default)]
    pub launch: Vec<(usize, f32, f32)>,
}

/// Locomotion parameters authored in the walk state, kept verbatim:
/// F (acceleration px/s^2), T (speed cap px/s), G (gravity px/s^2).
/// The originals are authored in world px and s — they ARE the feel.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ObjectPhysics {
    pub accel: [f32; 2],
    pub cap: [f32; 2],
    pub gravity: [f32; 2],
}

/// The level's music: the `.MOD` its descriptor names via `muzyka=`
/// (ZARIA.01: `zaria.mod`), copied VERBATIM into the bundle under the
/// lowercase name. A module is not a sound row — it is a program the
/// engine runs: the bytes are carried exactly as shipped and rendered
/// at load by `ll_format::modmusic`, the module player this engine
/// verified bit-for-bit against the shipped game's own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicTrack {
    pub name: String,
    pub file: String,
}

/// Where a `.IS` cutscene belongs. ENGINE LAW, not a record: nothing in
/// the data says when a film is shown — the shipped game's own naming,
/// the decoded frames, and the user's asked scope (2026-11-30) are what
/// these roles read. A level names its OWN film by carrying its
/// descriptor's name with an `.IS` tail (ZARIA.01 → ZARIA1.IS), and its
/// decoded frames are the level's ENDING: the SEP carrying the lion over
/// the jungle. So that film plays once after the level is won, NOT at
/// its start — a first pass read the name as "chapter opening" and put
/// it at the start; the user's eye at the original (2026-11-30) settled
/// it: "at begginig should be green titles … like in original", the
/// flight belongs at the end. KONIEC ("the end") is the GAME's end, not
/// any single level's; it rides the bundle for the run's end, which this
/// build does not reach.
pub const FILM_LEVEL_END: &str = "level_end";
pub const FILM_GAME_END: &str = "game_end";
/// The launch's own screens, in the order a boot walks them: the company
/// logo, the rights screen, the intro (`LOGO.IS`, `PRAWA.IS`,
/// `INTRO_P.IS`). The user set that order for this engine on 2026-12-02,
/// and it is the order the original boots in (`menu::chain`). They belong
/// to the game, not to a level, so they ride the screens bundle and no
/// other.
pub const FILM_BOOT: &str = "boot";
/// The credits film the map's `autorzy` corner asks for (`AUTORZY.IS`) —
/// the authored scroll of names, played as a film (2026-12-02).
pub const FILM_CREDITS: &str = "credits";

/// The level's green title card, shown before play as the original shows
/// it (the user, 2026-11-30: "at begginig should be green titles with
/// name of level like in orginal"). This is NOT a film — it is a still
/// image. The level's own `ETAPY` block carries it as `<chapter stem>.PCX`
/// (ZARIA.01 → ZARIA1.PCX: "ZARIA I pierwsze kroki", green on blue, the
/// original's 320×200 picture); the cook decodes it like any `.PCX` and
/// the game holds it full-screen for a short beat, any key shortening
/// it, then hands the window to the level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TitleCard {
    pub name: String,
    pub png: String,
}

/// A picture this repository drew itself — the one part of a bundle that
/// is not a cook's output. It lives in the bundle beside the art it joins
/// (`authored/`), is listed here with its SHA-256 so a change is visible
/// in the manifest rather than assumed, and the cook leaves the bytes
/// alone. This is how the repository's own drawings reach the player:
/// through the same bundle and the same contract as everything else.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuthoredArt {
    pub name: String,
    pub file: String,
    pub sha256: String,
}

/// One line of a `.MNU` screen definition, exactly as the record wrote
/// it (`ll_format::mnu`). The kind word names what the line places or
/// answers — `background`, `cursor`, `static`, `button`, `arrow`,
/// `anime`, `key`, a slider's `_name` — and the fields after it are the
/// record's own numbers and names: an x,y offset, a named record, a
/// trailing argument (a button's answer id, a slider's track, an
/// animation's pace). A form that carries no number leaves `x`/`y` at
/// zero because none was written; nothing here is inferred.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenEntry {
    pub kind: String,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(rename = "x")]
    pub left: i32,
    #[serde(rename = "y")]
    pub top: i32,
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub arg: Option<i32>,
}

/// A screen the block's own `.MNU` record defines: named by the
/// record's stem, lower-cased like every other name here, carrying its
/// lines in the record's order. A screen is not a picture and not a
/// sheet — it is the original's own description of a whole screen: what
/// stands behind it, which pictures live on it, and which key answers
/// which. The level bundles carry their `PAUZA`/`DOMENU`/`POMOC…`
/// pages; the screens bundle carries the map (`glowne`), the option
/// form (`opcje`), and the asks (`resetpl`, `potw`, `kalibruj`,
/// `kontyn`) and portraits (`cheat0n`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenDef {
    pub name: String,
    pub entries: Vec<ScreenEntry>,
}

/// One cutscene film carried by the bundle: the `.IS` bytes verbatim
/// (see the format changelog), decoded and played by the game
/// (`ll_format::is`). The name is the shipped file's stem, lower-case,
/// and the role says when it plays (see the `FILM_*` roles).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Film {
    pub name: String,
    pub file: String,
    pub role: String,
}

/// One entry of the level's positional sound list.
///
/// The list is the `sample.des` the level's descriptor names
/// (`ZARIA1.DES`: `sample=sample.des`), which the HD `ETAPY` block
/// carries under its own `SAMPLE.DES` key. The authored `sample=N` on a
/// placement indexes into it, which is how ZARIA.01's `KORONA`
/// placements carry `sample=18` → `korona.wav` and its two `SURPRISE`
/// boxes carry `sample=19` → `surprise.wav`. The second number on every
/// line is the rate to play the file AT, and it is NOT the file's own
/// rate: ZARIA.01 asks 16 400 Hz for all 26 of its sounds and
/// 13 400 Hz for the lion-in-water one, while the files behind them are
/// recorded at 11 025/16 000/16 726 Hz.
///
/// This is the map the reference project recorded as missing ("`.des
/// sample=sound.des` (logical-name → WAV map) is absent from the
/// shipped data", its PLAN §"SFX") — it is not absent: it is inside the
/// level's own `ETAPY` block, for every level that has sounds at all
/// (KADMAR.07 writes its variant as `SAMPLE.LST`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundEvent {
    /// The index an authored `sample=` value addresses. Row order in the
    /// level's list IS the index; nothing re-sorts it.
    pub index: u32,
    /// The logical name, exactly as authored, lowercase: `miecz.wav`,
    /// `jump.wav`, `metal.wav`, `katapult.wav`, `wpad.wav`, `sep.wav`,
    /// `drab.wav`, `rzut.wav`, `kilof.wav`, `kokos.wav`, `au.wav`,
    /// `liszka.wav`, `balon.wav`, `pajakat.wav`, `korona.wav`,
    /// `surprise.wav`, `wodospad.wav`, … ZARIA.01's 27 rows are the
    /// game's own verbs, which is why the engine plays THESE and does
    /// not invent a table.
    pub name: String,
    /// The bundle file holding the samples: path relative to the
    /// manifest file, as every other baked asset path here.
    pub file: String,
    /// The rate the level asks for, Hz — from the same line. Playback
    /// resamples the file to this; it is part of the authored sound.
    pub play_rate: u32,
    /// What the file actually is, read from its own `fmt ` chunk, so the
    /// engine never has to open it to know how to decode it.
    pub format: SoundFormat,
    /// Sample frames in the file, and its length at its OWN rate. The
    /// engine's loop gates (a waterfall runs while its column stands)
    /// are asked in seconds, so they are computed once here.
    pub frames: u32,
    pub duration_s: f32,
}

/// The `fmt ` of a cooked sound file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoundFormat {
    /// PCM samples: 8-bit UNSIGNED (`0x80` is silence) or 16-bit signed.
    /// 262 of the shipped 269 are the first, 7 the second; no shipped
    /// sound is anything else.
    pub bits: u16,
    pub channels: u16,
    /// The file's recorded rate, Hz.
    pub rate: u32,
}

/// What one `SURPRISE` placement was authored to hand out. These are
/// the ONLY four words the class's property reader reads (`LEO.EXE`
/// `0x3e5e0`: `' sample = %d '`@0x91471, `' effects = %s '`@0x9147f,
/// `' count = %d '`@0x9148e, `' div = %d '`@0x9149b), and they are
/// written per placement, in the level's own roster text — the HD
/// `ETAPY` record that also places the box
/// (`SURPRISE,dummy,zaria01.mov,680,450` + its four property lines).
/// No other class in any shipped level writes them: across all 50 boxes
/// in the shipped rosters, `count=1` ×44, `count=2` ×5 (every one of
/// them in the RAN running level, the only level that also writes
/// `div=`), `count=3` ×1 (KADMAR.07).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerUp {
    /// `sample=` → `[obj+0xf6]`. The pick plays it
    /// (`0x3e721: mov edx,[obj+0xf6]; call 0x52cc0`).
    pub sample: i32,
    /// `effects=` → `[obj+0xfe]`. A STRING OF LETTERS: each pick takes
    /// `strlen(effects) * rand / 0x7fff` and reads THAT letter out of
    /// the string (`0x3e6c3`…`0x3e6fc`), then sends it to the player as
    /// `letter - 'A'` (`0x3e711: sub bl,0x40`). So a box says what IT
    /// may give, per box. Letters in use across the shipped rosters:
    /// A(54) C(51) F(14) G(14) E(9) H(1) — six of them, and what each
    /// one IS is NOT readable yet: the player's answer to that signal
    /// (id `0xb`, which this class is the only sender of anywhere in the
    /// EXE) has not been traced. The game's instruction book lists six
    /// effects — health, an extra life, invisibility, invincibility,
    /// flight, inverted controls — and that is what the engine uses
    /// until the letters are read.
    pub effects: String,
    /// `count=` → `[obj+0xf2]`: how many picks this one box holds. The
    /// pick verb spends it (`0x3e6b6: cmp [obj+0xf2],0` → the box does
    /// nothing when it is gone; `0x3e733: dec [obj+0xf2]`, and reaching
    /// zero writes `-1` into `[obj+0xad]`). The level's difficulty word
    /// doubles it at load — `0x3e64e: mov eax,ds:0xa9ab4; test
    /// eax,eax; …0x3e657: mov ebx,[obj+0xf2]; add ebx,ebx` — which is
    /// the book's "on the easy setting a box gives a second time".
    pub count: i32,
    /// `div=` → `[obj+0xfa]`, which the reader forces to 1 when it is
    /// absent or ≤ 0 (`0x3e640: test edx,edx; jg …; mov [obj+0xfa],1`).
    /// It travels with the effect letter into the signal
    /// (`0x3e6ff: mov ecx,[obj+0xfa]`), and the only levels that write
    /// it are the RAN ones — the book's "the same effect is shorter on
    /// the RAN level". What it divides is part of what the letters mean,
    /// so it is carried and not used.
    pub div: i32,
}

/// A world object placed by the level's `animacje=`/`zwierzaki=`/
/// `ani_plat=` lists, with everything baked that brings it to life:
/// its script states, authored patrol bounds / notice ranges, and
/// physics. Pure statics (PICT) carry one timeline-less anim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlacedObject {
    /// Source kind token: KAMIEN, PALMA, PICT, LICHA, ... (leaf name).
    pub kind: String,
    /// World position the level author assigned, y down. The engine
    /// draws each frame at `pos - frame.source_anchor`, exactly like
    /// the original (the anchor is per element, so it is read from the
    /// sheet frame being shown). Also the physics spawn point.
    pub pos: PointI32,
    /// True for `PICT` entries: raw bitmaps whose x,y is the top-left
    /// corner (their elements carry no anchor).
    #[serde(default)]
    pub raw: bool,
    /// AUTHORED collision polyline from the placement's `1 x,y;x,y`
    /// property line, offsets already resolved to world (absolute, y
    /// down): PALMA crowns and the like are real platforms in the
    /// original — this is their exact surface geometry.
    #[serde(default)]
    pub collision: Vec<PointI32>,
    /// The object script's art states in document order; index 0 is the
    /// rest/idle state (the game's own first art state).
    #[serde(default)]
    pub anims: Vec<ObjectAnim>,
    /// Authored patrol interval on x, `bounds=x0,x1` (creature only).
    #[serde(default)]
    pub bounds: Option<[i32; 2]>,
    /// Authored notice range `scope=` (one value, or x,y — as authored).
    #[serde(default)]
    pub scope: Vec<i32>,
    /// Authored contact damage / drop, kept for the combat pass.
    #[serde(default)]
    pub damage: Option<i32>,
    #[serde(default)]
    pub energy: Option<i32>,
    /// Present on a `SURPRISE` placement, whose own record writes the
    /// four power-up words (`count=`, `effects=`, `sample=`, `div=`).
    /// No other placement writes that GROUP of words (`PowerUp`); one
    /// writes `sample=` on its own — ZARIA.01's crown — and that one is
    /// a sound, not a box, so it is carried in `sound` instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<PowerUp>,
    /// The sound this placement was authored to make: its own `sample=`
    /// word, an index into this level's [`Manifest::sounds`] — not a
    /// global sound id, and never a file name. ZARIA.01 writes it on
    /// five placements: its two tools (`sample=10` → `przedm.wav`,
    /// "object"), the crown (`sample=18` → `korona.wav`) and the two
    /// question-mark boxes (`sample=19` → `surprise.wav`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound: Option<u32>,
    /// Present when the script has a walking (BY_X) state: this object
    /// is a physics actor (authored F/T/G, one-way terrain like the
    /// lion).
    #[serde(default)]
    pub physics: Option<ObjectPhysics>,
    /// For a member of an expanded group (the pickables and their
    /// GWIAZDKI sparkles, the members of a waterfall): the world
    /// position of the group header that placed it. Placements sharing
    /// a header are one authored set — collecting the member removes
    /// the whole set.
    #[serde(default)]
    pub group: Option<PointI32>,
    /// The placement this picture was authored INSIDE: the position of
    /// the entry whose own record carried it — ZARIA.01's rhino ends
    /// `bounds=1680,1950 scope=40,150 energy=60` and then writes
    /// `PICT,panc.seq,20,29`, which is the animal's armour laid at an
    /// offset from it, not a picture at the world corner (20,29). `pos`
    /// is therefore the parent's position plus that offset. The game
    /// draws such a placement with the parent's body and stops drawing
    /// it when the parent is gone; it is never a thing of its own.
    #[serde(default)]
    pub attached_to: Option<PointI32>,
    /// The parallax plane this placement rides: the index of the entry
    /// in `layers` (the level's `tlo=` list) that the object belongs
    /// to. The level states this itself, in `plany=` — one
    /// `|`-separated spec per `tlo` layer, whose k-th `A` names the
    /// k-th cell of each of the three placement keys, and the cell
    /// rides the number of `|` before that `A` (the reference build's
    /// PR-208/PR-212 reading of the same bytes; ZARIA.01 writes
    /// `plany=T|TA|TALAB` over `animacje=ani3.des,ani2.des,ani1.des`,
    /// which puts the two `ANI3.DES` animals — the background snake and
    /// the web — on layer 1, the mid plan, while every other placement
    /// rides layer 2, the 100,100 layer that IS the world). `None`
    /// means the level said nothing: the object rides the world.
    #[serde(default)]
    pub plane: Option<usize>,
    /// Parameters written after the coordinates in the placement line,
    /// kept verbatim (ZARIA.01's three `KAMIEN` lines each carry one
    /// number after their position). The cooker reads none of them;
    /// what they mean is per kind, and the engine says which.
    #[serde(default)]
    pub params: Vec<i32>,
    /// True when the level's LION descriptor placed this — the fourth
    /// `lew=` field (RAN.01's `lewran.des`: `BAL_RAN,dummy,balon.mov,
    /// 14520,210`, the balloon he rides; the RAN.01 census answer 5).
    /// The engine asks who placed a thing rather than guessing it from
    /// a shape: his chain walks to the balloon HIS record named, and a
    /// still balloon of the backdrop answers the same shape and is not
    /// his. Nothing else in the level is asked for it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lions_own: bool,
}

/// One authored interface element (the level's `belka.des` belt):
/// which baked sheet to draw at which top-left position of the
/// 320x200 game screen, in original art pixels. This is the
/// original's own HUD layout — the engine replicates it, it does
/// not design its own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HudItem {
    /// Sheet name in `sheets` (baked from the belt's SEQ art).
    pub sheet: String,
    #[serde(rename = "x")]
    pub left: i32,
    #[serde(rename = "y")]
    pub top: i32,
}

/// One authored region line from the level's object lists: an
/// axis-aligned box in world pixels, y down, kept exactly as written.
/// A region carries no art and is not an object — the original queries
/// whether something is inside one (the lion's `AC_DRECT` state
/// condition is the one this engine uses). Which tokens mean what is
/// per token; the manifest states only what the line says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Region {
    /// Source token verbatim: DRECT, RECT, KILOF_PL, DRECT2, DRAB,
    /// ZONE, KRY, BICZRECT.
    pub kind: String,
    /// The two corners as authored (x1, y1, x2, y2). Authored order,
    /// not normalized — the engine reads the extent, not the points.
    pub rect: [i32; 4],
}

/// One record of the level's `blokady=` file: a VERTICAL wall — the face
/// at `x`, its top `y`, and how far down it runs (`len`). Copied
/// verbatim from the file the level's `blokady=` entry names; the
/// original's physics step asks these against every mover's box, the lion
/// included (his own script answers with `A_ZABLOK(x)=AC_BLOK`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blockade {
    #[serde(rename = "x")]
    pub left: i32,
    #[serde(rename = "y")]
    pub top: i32,
    #[serde(rename = "len")]
    pub length: i32,
}

/// One record of the level's `sufity=` file: a HORIZONTAL ceiling — the
/// span from x `x` across `width`, at line `y`. Copied verbatim, as the
/// walls are. `ran.suf` (`1` then `20,100,28800`) is the record that
/// opened this field (the RAN.01 census answers 4 and 5, 2026-12-06):
/// the level's own sky-line — the roof of the balloon ride, and the
/// edge of the air the vulture's record leaves it without a box of its
/// own. The grammar is the wall file's and the third number means
/// across, not down — see `ll_format::suf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ceiling {
    #[serde(rename = "x")]
    pub left: i32,
    #[serde(rename = "y")]
    pub top: i32,
    /// How far across, from `x`.
    pub width: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub format_version: u32,
    pub level: LevelInfo,
    pub layers: Vec<BakedLayer>,
    pub props: Vec<PropsSheet>,
    pub sheets: Vec<SpriteSheet>,
    pub animations: Vec<StateTimeline>,
    pub objects: Vec<PlacedObject>,
    pub ground: Ground,
    /// Authored region lines from the object lists (the water box
    /// ZARIA.01 puts its `AC_DRECT` states on). Empty for levels whose
    /// lists carry none.
    #[serde(default)]
    pub regions: Vec<Region>,
    /// The level's `blokady=` walls, records verbatim (ZARIA.01 names
    /// `zar.blk`: the world's two faces, one wall inside the third
    /// waterfall's column, three at the cliff top). Empty for a level
    /// that names no file or names one it does not carry.
    #[serde(default)]
    pub walls: Vec<Blockade>,
    /// The level's `sufity=` ceilings, records verbatim (RAN.01 names
    /// `ran.suf`: one span at y=100 across the world — its sky-line).
    /// Empty for the levels that name `none.des`, which is the record
    /// `0`. See [`Ceiling`].
    #[serde(default)]
    pub ceilings: Vec<Ceiling>,
    /// Authored HUD (`belka=`); empty for levels whose belt the
    /// cook could not read.
    #[serde(default)]
    pub hud: Vec<HudItem>,
    /// The level's own sound list, positional (see [`SoundEvent`]):
    /// `sample=` on any placement indexes into THIS. Empty for a level
    /// whose descriptor names no `sample=` file.
    #[serde(default)]
    pub sounds: Vec<SoundEvent>,
    /// The level's music track, `muzyka=` in its descriptor —
    /// ZARIA.01 says `zaria.mod`. The bytes are in the bundle too
    /// (see [`MusicTrack`]); the game renders them at load.
    #[serde(default)]
    pub music: Option<MusicTrack>,
    /// The tune a LOST LIFE plays. No level descriptor names it and no
    /// state row asks it — the lion's `A_DEAD` writes no `sample=` in any
    /// shipped level, while every animal's `A_DEAD` does — but the SOUND
    /// archive carries one tune per chapter that NO level names
    /// (`SADESDEA`, `TUNGADEA`, `KARADE`, `LONADE`, `KADMDEAD`,
    /// `K2DEAD`, `ENA2ED`) plus one with no chapter in its name,
    /// `DEATD.MOD`, whose own header title is `deatd`. ZARIA has no tune
    /// of its own, in neither of its levels, so the SAME tune answers a
    /// deflation in ZARIA.01 and in ZARIA.02 — which is what the user
    /// hears, and said (2026-11-30: "that sound is shared for zaria 1
    /// and zaria 2 death"; "it is death music"). Cooked verbatim to
    /// `music/death.mod`, by role rather than by archive name for just
    /// this reason: nothing in the level data asks for it by name.
    #[serde(default)]
    pub death_music: Option<MusicTrack>,
    /// The cutscene films the game frames this level with (see
    /// [`Film`]): the level's own ending flight (its descriptor's name
    /// with an `.IS` tail) and the game's end (`KONIEC`), if the tree
    /// carries them. Verbatim bytes under `films/`; a level whose tree
    /// carries no films carries no rows.
    #[serde(default)]
    pub films: Vec<Film>,
    /// The green title card shown before play (see [`TitleCard`]): the
    /// still PNG cooked from the `<chapter stem>.PCX` the level's own
    /// block carries. A level that carries none is `None`.
    #[serde(default)]
    pub title: Option<TitleCard>,
    /// The pictures this level's own containers carry that NO RECORD of
    /// the level names — neither a placement nor a screen line. Measured
    /// record by record on 2026-12-03; since then the level's `.MNU`
    /// records have claimed most of what was here (the interface art,
    /// the pointer, the help plates), and that art now stands with the
    /// screens that name it — see [`Manifest::screens_art`]. What stays
    /// is the second kind: the art of animals, states and pickups the
    /// shipped levels never place and no screen names — `ANIMACJE` leaf
    /// records no `.MOV` and no placement list reaches, and pictures
    /// like KADMAR2's `M##.PCX`.
    ///
    /// They are baked by the same bakers into the same PNG form and
    /// listed here rather than in [`Manifest::sheets`] because a sheet
    /// named by a record and a sheet named by nothing are not the same
    /// fact, and the difference is what a later version reads.
    #[serde(default)]
    pub unclaimed: Vec<SpriteSheet>,
    /// The pictures the level's own SCREEN records name — the plate
    /// (`PAUZA.SEQ`), the ask's words (`TAK`/`NIE`/`POWROT`), the
    /// pointer (`MOUSE.SEQ`), the help words (`POMOC##`) and the plates
    /// behind them (`BACK.PCX`, the `ANIM0x` frames). Named by the
    /// `.MNU` lines copied under [`Manifest::screens`], so named by the
    /// level and not unclaimed at all; sorted out of what `unclaimed`
    /// used to carry when the screens were read (asked 2026-12-03:
    /// "unclaimed now seems be misleading name for dir"). Baked the same
    /// way, stood in the bundle's `screens/`, and read by
    /// `ll_game::level_screens` as the level's own screen art.
    #[serde(default)]
    pub screens_art: Vec<SpriteSheet>,
    /// Music this bundle carries that is neither a level's own track
    /// ([`Manifest::music`]) nor the lost-life tune ([`Manifest::death_music`]).
    /// Today: the two tunes the SOUND archive holds for the game's own
    /// screens and no level descriptor names — `MAPKA.MOD`, the tune the
    /// map plays, and `LOOSER.MOD`, the tune the loser screen plays
    /// (measured 2026-12-03: every other module in the archive is named
    /// by some level's `muzyka=` or by the `bake_laws` death-tune table).
    #[serde(default)]
    pub tunes: Vec<MusicTrack>,
    /// Art this repository authored rather than cooked — the one part of a
    /// bundle that is not the cook's output. The cook lists it, hashes it,
    /// and never rewrites it; the game reads it through this manifest like
    /// any other picture (see [`AuthoredArt`]).
    #[serde(default)]
    pub authored: Vec<AuthoredArt>,
    /// The screens this bundle's own records define, by their own names
    /// (see [`ScreenDef`]): copied line for line from the block's
    /// `.MNU` records, which exist only in the HD twins. A level bundle
    /// carries its pause plate, its back-to-menu ask and its help
    /// pages; the screens bundle carries the map, the option form, the
    /// asks and the portraits. `ll_game::level_screens` stands a level's
    /// three from this section, at the places and speeds the lines
    /// state.
    #[serde(default)]
    pub screens: Vec<ScreenDef>,
    /// How this level runs the engine's machines (see [`Gameplay`]): always
    /// cooked — a level that authors nothing still gets the engine's shipped
    /// defaults recorded, so what a run runs by is data, and the game's engine
    /// knobs are asks against the level, not answers of their own
    /// (docs/archive/REFACTOR-PLAN.md P4).
    #[serde(default)]
    pub gameplay: Gameplay,
}

impl Manifest {
    pub fn new(level_name: &str) -> Self {
        Manifest {
            format_version: FORMAT_VERSION,
            level: LevelInfo {
                name: level_name.to_owned(),
                world_size: SizeU32 { width: 0, height: 0 },
                spawn: PointI32 { left: 0, top: 0 },
                death_line: 0,
            },
            layers: Vec::new(),
            props: Vec::new(),
            sheets: Vec::new(),
            animations: Vec::new(),
            objects: Vec::new(),
            ground: Ground { polylines: Vec::new() },
            regions: Vec::new(),
            walls: Vec::new(),
            ceilings: Vec::new(),
            hud: Vec::new(),
            sounds: Vec::new(),
            music: None,
            death_music: None,
            films: Vec::new(),
            title: None,
            unclaimed: Vec::new(),
            screens_art: Vec::new(),
            tunes: Vec::new(),
            authored: Vec::new(),
            screens: Vec::new(),
            gameplay: Gameplay::default(),
        }
    }
}
