//! ENA.03's animals in the water that IS the level: the sea the
//! level owns, its barriers become their strip, the sawfish that
//! answers no end, the fauna to the bolt, the clam school's
//! four phases, and the end a fish's own record drew without naming it.

use super::*;

/// ENA.03 the way the game reads it — the water chapter: its own
/// lion rows speak the medium, and the cast this test cares about is
/// the unboxed one (46 `PILARYB`, 44 `RBLOK`).
fn ena03() -> Manifest {
    crate::level::cached_manifest("ena-03")
}

/// THE WATER THAT IS THE LEVEL OWNS ITS ANIMALS, AND THE LEVEL'S OWN
/// BARRIERS ARE THEIR STRIP: ENA.03's sea is the span between the two
/// `blokady` walls it stands at the world's whole height (x=0,
/// x=5 170); its unboxed swimming animals — `A_RUN` rows with a
/// commanded gait and an armed `A_ATAK`, no `bounds=` — take that
/// span, the medium answering exactly as the pond owns a swimmer and
/// the ceiling's span owns a flyer. Nothing else in the staged tree
/// can read this way: no other bundle's animations answer the swim
/// family, so no other level authors a sea at all.
#[test]
fn the_water_that_is_the_level_owns_its_animals_and_its_barriers_are_their_strip() {
    let manifest = ena03();
    let sea = level_build::the_water_the_level_authors(&manifest);
    assert_eq!(
        sea,
        Some([0, 5170]),
        "the level wrote `ena.blk` as its two walls at the world's full height — the sea is the span between them, and nothing is invented"
    );
    for (slug, other) in [("zaria-01", zaria()), ("zaria-02", zaria02()), ("ran-01", ran())] {
        assert_eq!(
            level_build::the_water_the_level_authors(&other),
            None,
            "{slug}'s lion names no swim family: no sea is authored, so no unboxed animal can belong to one"
        );
    }
    // The animal half: the sawfish and the swimming `RBLOK` answer
    // the water arm and NOTHING else — the air this level also
    // authored (a `sufity` at y=20) does not claim them, since no
    // row of theirs speaks flight.
    let air = level_build::the_air_the_level_authors(&manifest);
    assert!(air.is_some(), "ENA.03 does author a ceiling — and it still claims none of these");
    let unboxed: Vec<&PlacedObject> =
        manifest.objects.iter().filter(|object| object.kind == "PILARYB" || object.kind == "RBLOK").collect();
    assert_eq!(unboxed.len(), 90, "46 sawfish and 44 `RBLOK`, none with a box of its own");
    for object in &unboxed {
        assert!(
            !is_actor(object, air, None),
            "no sea, no animal: the ceiling's span and a walk-state gait alone are not a medium for this pair"
        );
        assert!(
            is_actor(object, air, sea),
            "with the authored sea, the mover/striker test is this engine's whole animal law"
        );
    }
    // And the strip is the level's, to the pixel: build one of each
    // and read what bounds the bodies got.
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let build = |kind: &str| -> Creature {
        let (index, object) =
            manifest.objects.iter().enumerate().find(|(_, object)| object.kind == kind).expect("the level places it");
        let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
        let rest = &sheet.frames[creatures::rest_frame(object)];
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, sea)
            .expect("the medium's animal is built")
    };
    for kind in ["PILARYB", "RBLOK"] {
        let animal = build(kind);
        assert_eq!(
            animal.bounds,
            (0.0, 5170.0),
            "the {kind}'s strip is the level's own barriers, not an invented patrol"
        );
    }
    // And what their own rows command, their bodies do — the one
    // physics law every animal here already runs (`approach` at the
    // state's `accel+gravity` under its cap): the `RBLOK` rows write
    // `F=0,0 G=0,0` with a `T=25` cap and armed `ATC_ON/ATC_OFF` —
    // that is the still sentry the ZARIA.02 snake already is: it
    // holds the place the level placed it at, the authored column
    // stays the authored column, and it strikes what comes into the
    // window its rows armed. The sawfish rows write `G=300` — the
    // one force on that body is its own, and it sinks under it to
    // the ground this level authored, at the wall its record placed
    // it against, and no lower and no further than its rows say.
    let mut puffer = build("RBLOK");
    creatures::catch_in_the_ground(&mut puffer, &terrain);
    let (born_centre, born_line) = (puffer.centre, puffer.foot_line);
    let far = (world_height * 10.0, world_height * 10.0);
    for _ in 0..600 {
        puffer.step(PHYS_DT, &terrain, far, LionStance::Standing, world_height);
        assert!(
            (puffer.foot_line - born_line).abs() < 0.01 && (puffer.centre - born_centre).abs() < 0.01,
            "an `F=0,0 G=0,0` gait is a sentry at its post — the record's `T=25` caps what a blow may move it, it does not drive it"
        );
        assert!(
            puffer.centre >= puffer.bounds.0 - 0.01 && puffer.centre <= puffer.bounds.1 + 0.01,
            "the sea's ends are its walls, and the body holds inside them"
        );
    }
    // The sawfish's rows are the other half of the reading, read
    // exactly as written: `G=300` sits in the vector's FIRST slot —
    // the force is by_x, not down. Measured at this sitting and it
    // shows in the body: the fish holds the depth the level placed
    // it at (`G`'s second slot is 0) and drives along the sea at its
    // authored 20 px/s cap, turning at the level's own walls — the
    // patrolling sawfish of the ride's chase, its patrol made of its
    // record's words and the level's barriers, nothing invented.
    let mut sawfish = build("PILARYB");
    creatures::catch_in_the_ground(&mut sawfish, &terrain);
    let born_line = sawfish.foot_line;
    let mut farthest = sawfish.centre;
    for _ in 0..2400 {
        sawfish.step(PHYS_DT, &terrain, far, LionStance::Standing, world_height);
        assert!(
            (sawfish.foot_line - born_line).abs() < 0.01,
            "a by_x `G` is not a fall: the fish keeps its authored depth"
        );
        assert!(
            sawfish.centre >= sawfish.bounds.0 - 0.01 && sawfish.centre <= sawfish.bounds.1 + 0.01,
            "the fish turns at the level's walls, as every bounded animal already does"
        );
        farthest = farthest.max(sawfish.centre);
    }
    assert!(
        farthest > 380.0,
        "20 s of its own by_x force at its authored 20 px/s cap carries it the whole ~400 px off its post: reached x={farthest:.0}"
    );
    assert!(
        farthest < 2_000.0,
        "at its own cap — the whole 5 170 px span is minutes of swimming, and what the chase looks like in the window is the acceptance's to weigh, cited not invented"
    );
}

/// THE SAWFISH ANSWERS NO END, AND THE FAUNA THAT NAME THEIR LIFE
/// ANSWER THEIR OWN NUMBERS (the owner, 2026-12-12: "Sawfish
/// unkillable" and "the harpoon does fell fauna after several shots
/// (their authored energy answers, not a new rule)"). Read at the
/// shipped records: the sawfish writes no `energy=` and no `K_NEVER`
/// — its life is stated by the engine as unspendable, cited at the
/// silence — while the puffer's 60 and the clam's 40 come down over
/// several of the engine's own throws (35 each, `lion_contact_damage`)
/// exactly as they were before any of this, and the `RBLOK` that
/// names nothing keeps this engine's default 20.
#[test]
fn the_sawfish_answers_no_end_and_the_fauna_answer_their_own_energies_to_the_bolt() {
    let manifest = ena03();
    let (air, sea) =
        (level_build::the_air_the_level_authors(&manifest), level_build::the_water_the_level_authors(&manifest));
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let far = (world_height * 10.0, world_height * 10.0);
    let build = |kind: &str| -> Creature {
        let (index, object) =
            manifest.objects.iter().enumerate().find(|(_, object)| object.kind == kind).expect("the level places it");
        let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
        let rest = &sheet.frames[creatures::rest_frame(object)];
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, sea)
            .expect("the animal is built")
    };
    let settle = |animal: &mut Creature| {
        for _ in 0..240 {
            animal.step(PHYS_DT, &terrain, far, LionStance::Standing, world_height);
        }
    };
    // The puffer: `PIRANIA` names `energy=60` — one bolt's 35 only
    // wounds it, a second, after the reel has run its rows, ends it.
    let mut puffer = build("PIRANIA");
    let hit = |animal: &mut Creature, id: u32| animal.hit_by_lion(id, LION_CONTACT_DAMAGE, LionBlow::Thrown);
    assert!(hit(&mut puffer, 1), "the first bolt lands");
    assert_ne!(
        puffer.phase(),
        Phase::Dying,
        "60 of authored life does not end at 35 — the puffer takes its reel, not its end"
    );
    settle(&mut puffer);
    assert!(hit(&mut puffer, 2), "the second bolt lands, after the first one's window ran its rows");
    assert_eq!(puffer.phase(), Phase::Dying, "and its own number ends it — the harpoon fells the fauna, no new law");
    // The `RBLOK` names nothing: the stated default (20) stands, and
    // one bolt is more than it.
    let mut unnumbered = build("RBLOK");
    settle(&mut unnumbered);
    assert!(hit(&mut unnumbered, 3), "the bolt lands");
    assert_eq!(
        unnumbered.phase(),
        Phase::Dying,
        "the unnamed keeps the engine's stated default — cited at the read, not raised to a new number"
    );
    // The sawfish: every bolt lands and is answered; only ENDING is
    // refused. Twelve throws, each after its window, and the fish
    // stays alive on an unspendable life.
    let mut sawfish = build("PILARYB");
    for id in 10..22 {
        settle(&mut sawfish);
        assert!(hit(&mut sawfish, id), "blow {id} lands — the blow is spent and answered like anywhere");
        assert_ne!(
            sawfish.phase(),
            Phase::Dying,
            "and no blow ends it: the life is unspendable, the record's silence cited"
        );
    }
    assert_eq!(sawfish.hp(), f32::INFINITY, "the unspendable life is the named engine answer, not a big number");
}

/// ENA.03's `PERLOPL` school answers the four phases its own record
/// writes, end to end: the patrol, the standing tell, the reel that
/// stops hurting and walks back, and the end. Read from the staged
/// bundle and cross-checked against the running game 2026-12-14: the
/// record writes `damage=60 energy=40`, `scope=20`, and four states —
/// `[A_RUN]` (a BY_X list, one art step per 4 px travelled, 62 px a
/// cycle), `[A_ATAK]` (18 rows, 15 200 ms, `ATC_ON…ATC_OFF` at rows
/// 1…16 opened on row 11, the row its shells reach open), `[A_DOSTAL]`
/// (47 rows, 20 000 ms, its last ten cycles frames 7…10 — the flag
/// held), `[A_DEAD]` (eight 200 ms rows, the burst). What its
/// transitions name is a wound with ONE way out — `[A_RUN]` and
/// `[A_ATAK]` key `AC_ENEMY_ATC` to `A_DOSTAL`, and `[A_DOSTAL]` keys
/// `AC_BREAK_NEXT` back to `[A_RUN]` — and at this engine's row tempo
/// (÷4, the same reading every animal's rows get) that is a 3.80 s
/// tell with its bite out at 2.40…3.40, and a 5.00 s reel. The
/// authored 40 against this engine's one throw price (35) is what
/// makes the first bolt a wound and never an end.
#[test]
fn the_clam_school_answers_the_four_phases_its_own_record_writes() {
    let manifest = ena03();
    let sea = level_build::the_water_the_level_authors(&manifest).expect("the level authors its sea");
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let far = (world_height * 10.0, world_height * 10.0);
    let (index, object) =
        manifest.objects.iter().enumerate().find(|(_, object)| object.kind == "PERLOPL").expect("the level places it");
    let run_state =
        object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run_state].sheet).expect("its art is baked");
    let rest = &sheet.frames[creatures::rest_frame(object)];
    let mut clam = Creature::from_placed(
        index,
        object,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        Some(sea),
    )
    .expect("the animal is built");
    let state = |animal: &Creature| object.anims[animal.active_anim()].state.as_str();
    let step = |animal: &mut Creature, lion: (f32, f32), ticks: usize| {
        for _ in 0..ticks {
            animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
        }
    };
    // PHASE ONE — the patrol. The animal walks its sea and its art is
    // the swim list.
    assert_eq!(clam.hp(), 40.0, "the authored `energy=40`, not the engine's default and not the shark's 100");
    step(&mut clam, far, 240);
    assert!(!clam.attacking, "with the lion out of its ask the clam only swims");
    assert_eq!(state(&clam), "A_RUN", "the patrol wears `[A_RUN]`");
    // PHASE TWO — the tell. A lion inside the ask starts the gesture,
    // and the animal STANDS through its own rows (the engine's one
    // law for every animal). What its rows no longer arm is a REACH:
    // the owner's order of 2026-12-14 is that "touching should be only
    // way to get demage from that enemy", so the price is asked at the
    // meeting of the two models — `bites_on_contact`, at `body_box` —
    // and never past its picture.
    let beside = (clam.centre + 30.0, clam.foot_line);
    step(&mut clam, beside, 1);
    assert!(clam.attacking, "inside the ask: the gesture starts, so the school is not inert");
    assert_eq!(state(&clam), "A_ATAK", "the tell wears `[A_ATAK]`");
    let coasted_to = {
        step(&mut clam, beside, 60);
        clam.centre
    };
    step(&mut clam, beside, 120);
    assert!(
        (clam.centre - coasted_to).abs() < 1.0,
        "the record caps its `A_ATAK` below its run — and the engine's law stands it through its own rows: the coast-out is its authored drive braking (8 px measured), then it holds — the easy shot the owner asked for"
    );
    assert!(clam.bites_on_contact(), "the meeting of the two models is what its `damage=60` is asked at");
    step(&mut clam, beside, 180);
    assert!(clam.attacking, "the tell runs to the rows its record wrote (2.50 s of its 3.80 s)");
    assert!(
        !clam.striking(),
        "and its `ATC_ON…ATC_OFF` rows 1…16 arm no bite past its picture — the reach that record wrote is overridden, cited at `is_a_giving_up_school`"
    );
    // The gesture runs to the end its record wrote and the animal is
    // back to its patrol before the bolt is asked (a blow that lands
    // mid-gesture is the other branch, and the crocodile's test owns it).
    step(&mut clam, far, 480);
    assert!(!clam.attacking, "the tell ends at its own rows — 3.80 s — and the patrol takes over");
    // PHASE THREE — the reel. The first bolt (35) meets 40 of authored
    // life: it wounds, it does not end. The record keys `AC_ENEMY_ATC`
    // to `A_DOSTAL` from BOTH of its live states, and this engine
    // plays that reel: the flag art, no blow out of it at all (the
    // give-up hurts nobody), nothing flickering over it, and its rows
    // back to the patrol.
    let before_reel = clam.hp();
    assert!(clam.hit_by_lion(1, LION_CONTACT_DAMAGE, LionBlow::Thrown), "the bolt lands");
    assert!(clam.hp() > 0.0, "40 of authored life does not end at 35 — {before_reel} − 35 leaves it standing");
    assert_eq!(clam.phase(), Phase::Hit, "the wound's only way out is the reel the record keys");
    assert_eq!(state(&clam), "A_DOSTAL", "the reel wears the flag rows — frames 0…10 then 7…10 held");
    assert!(
        !clam.blinking(),
        "and nothing flickers over it: the give-up is not a wound (the owner, 2026-12-14: it shouldnt blink on give up animation)"
    );
    assert!(!clam.striking(), "a flagged clam hurts no one");
    assert!(
        !clam.may_bite_now(),
        "…nor does its body: the level's bite loop asks `may_bite_now`, and a body in its give-up answers nothing to a lion pressed on it"
    );
    // …and it cannot start a new gesture while the flag runs, even
    // with the lion still beside it: `can_attack` asks for `Alive`.
    step(&mut clam, beside, 300);
    assert!(!clam.attacking, "the flag holds the bite off, not just the art");
    assert!(!clam.may_bite_now(), "…and the flag, mid-window, still asks him nothing");
    // The reel is 20 000 source ms at the engine's ÷4 row tempo —
    // 5.00 s — and `AC_BREAK_NEXT → A_RUN` is its last word.
    step(&mut clam, far, 60 * 120);
    assert_eq!(clam.phase(), Phase::Alive, "not finished, the flag ends at its own rows and walks back to the patrol");
    assert_eq!(state(&clam), "A_RUN", "the return is `[A_RUN]`, as its transition states");
    // PHASE FOUR — the end. A bolt after the reel takes the animal
    // below zero: the burst its `[A_DEAD]` draws, eight 200 ms rows
    // at the engine's tempo = 0.40 s, and then the level takes it out.
    assert!(clam.hit_by_lion(2, LION_CONTACT_DAMAGE, LionBlow::Thrown), "the finishing bolt lands");
    assert_eq!(clam.phase(), Phase::Dying, "40 of authored life has met two throws of 35");
    assert_eq!(state(&clam), "A_DEAD", "the end wears the burst rows, and its sound row, as written");
    step(&mut clam, far, 100);
    assert!(clam.dying_finished(), "the burst runs its rows out and the level takes the body out");
}

/// THE END THE RECORD DREW WITHOUT NAMING IT, AT THE SEAM (the owner, at
/// the controls, 2026-12-16: none of this level's fish ever shows its
/// end). Read at the shipped bundle: all sixteen `RYBKA` placements write
/// TWO states — `[A_RUN]`, four rows of the swim, and `[A_ESCAPE]`, which
/// `[A_RUN]` keys to `AC_ENEMY_ATC` and nothing else keys anywhere — and
/// no `A_DEAD` anywhere. Those eight rows (200, 200, 500, 200, 200, 200,
/// 200, 100 source ms) are 0.45 s at this engine's ÷4 row clock, and the
/// frames they name — 0, 3, 4, 5, 6, 7, 8 and the blank — are the fish
/// tipping over and coming apart into a thread of bubbles. The law is on
/// the classifier (`classify::the_death_a_wound_line_drew`); this is the
/// seam: the felled body wears that state, draws its rows in the
/// record's order, and leaves the level at its blank row.
#[test]
fn a_felled_rybka_plays_the_end_its_own_record_drew_and_goes_out_at_its_blank_row() {
    let manifest = ena03();
    let (air, sea) =
        (level_build::the_air_the_level_authors(&manifest), level_build::the_water_the_level_authors(&manifest));
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let far = (world_height * 10.0, world_height * 10.0);
    let (index, object) =
        manifest.objects.iter().enumerate().find(|(_, object)| object.kind == "RYBKA").expect("the level places it");
    // THE RECORD, CITED: it names no end. That is the reading this law
    // overrides, and the reach audit's 2026-12-14 register line said the
    // same thing out loud before the owner's report took it back.
    assert!(
        object.anims.iter().all(|anim| anim.state != "A_DEAD"),
        "no `A_DEAD` in this record, at the shipped bundle"
    );
    let swim = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the fish has its swim");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[swim].sheet).expect("its art is baked");
    let rest = &sheet.frames[creatures::rest_frame(object)];
    let mut fish =
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, sea)
            .expect("the animal is built");
    let state = |animal: &Creature| object.anims[animal.active_anim()].state.as_str();
    assert_eq!(
        fish.hp(),
        5.0,
        "the class's authored `energy=5`, read at the record like every other animal's number — far under one throw of 35, which is why this is the one animal of the level a single bolt ends"
    );
    assert_eq!(state(&fish), "A_RUN", "alive, the fish wears its swim — frames 0…2, and nothing of its end");
    assert!(fish.hit_by_lion(1, LION_CONTACT_DAMAGE, LionBlow::Thrown), "the bolt lands");
    assert_eq!(fish.phase(), Phase::Dying, "…and ends it");
    assert_eq!(
        state(&fish),
        "A_ESCAPE",
        "the end it wears is the state its own wound line drew: the record writes no other, and the shape is an end — only the wound word enters, nothing leads out, the last row names no picture"
    );
    // THE ART IT DRAWS, IN THE RECORD'S ORDER, AND THE CLOCK IT RUNS
    // ON. The rows are 1 800 source ms at this engine's ÷4 row clock —
    // 0.45 s — and no fallback length stands in for that. A blank row
    // holds the last drawn picture (the engine's reading of one), so the
    // thread of bubbles is the last thing the level draws.
    let step = |animal: &mut Creature, ticks: usize| {
        for _ in 0..ticks {
            animal.step(PHYS_DT, &terrain, far, LionStance::Standing, world_height);
            animal.advance_playback(object, PHYS_DT);
        }
    };
    let mut drawn: Vec<usize> = Vec::new();
    for _ in 0..52 {
        fish.step(PHYS_DT, &terrain, far, LionStance::Standing, world_height);
        fish.advance_playback(object, PHYS_DT);
        let frame = fish.current_frame(object).1;
        if drawn.last() != Some(&frame) {
            drawn.push(frame);
        }
    }
    assert_eq!(
        drawn,
        vec![0, 3, 4, 5, 6, 7, 8],
        "the whole fish, the tip, the long break at frame 4, the bubbles — and none of the frames 1…2 its swim draws"
    );
    assert!(!fish.dying_finished(), "0.43 s of its own 0.45 s: the clock is the record's rows, to the row");
    step(&mut fish, 8);
    assert!(
        fish.dying_finished(),
        "its last blank row is the record's word that there is no picture any more: that is where the level takes the body out"
    );
}

/// THE CORRIDOR PASS SOUNDS ITS ATTACK, ONCE PER PASS (the owner asked
/// at this school, 2026-12-16, for the sound its attack makes — the
/// pass had none). The pass wears no `A_ATAK` — nothing turns it aside,
/// the lion included — so the sound its record writes on that state's
/// row never ran; `sound_of_the_pass` asks the same number at the
/// crossing's own strike instead, and this test pins that ask at the
/// shipped record's own value: this `PILARYB`'s `[A_ATAK]` writes
/// `sound=(8, …)`, so the tick its reach covers the lion must ask
/// index 8, the next tick standing in the same place must ask nothing,
/// and the next crossing must ask again.
#[test]
fn the_corridor_sawfish_sounds_its_pass_once_and_its_record_sounds_it() {
    let manifest = ena03();
    let (air, sea) =
        (level_build::the_air_the_level_authors(&manifest), level_build::the_water_the_level_authors(&manifest));
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (index, object) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "PILARYB")
        .expect("the level places the school");
    let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
    let rest = &sheet.frames[creatures::rest_frame(object)];
    let mut sawfish =
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, sea)
            .expect("the animal is built");
    sawfish.seat_in_corridor(3_000.0, 400.0, (0.0, 5_170.0), Facing::Left, 200.0);
    // The record's own word: index 8, the row-number its `[A_ATAK]`
    // carries in `sound=`.
    assert_eq!(
        object.anims.iter().find(|anim| anim.state == "A_ATAK").and_then(|anim| anim.sound.as_ref()).map(|ask| ask.0),
        Some(8),
        "the shipped record is what this test cites: `sound=(8, …)` on `[A_ATAK]`"
    );
    let far = (9_000.0, 9_000.0);
    for _ in 0..10 {
        sawfish.step(PHYS_DT, &terrain, far, LionStance::Standing, world_height);
        assert_eq!(sawfish.just_asked(), None, "with nothing in its way the pass asks no sound");
    }
    // The crossing meets him: the reach its own blow is measured in
    // covers the lion, and the record's attack sound is asked, once.
    let in_his_lane = (sawfish.centre - 20.0, sawfish.foot_line);
    sawfish.step(PHYS_DT, &terrain, in_his_lane, LionStance::Standing, world_height);
    assert_eq!(
        sawfish.just_asked(),
        Some(8),
        "the tick the pass meets the lion asks its record's attack sound — the owner's word of 2026-12-16"
    );
    sawfish.step(PHYS_DT, &terrain, in_his_lane, LionStance::Standing, world_height);
    assert_eq!(sawfish.just_asked(), None, "one crossing is one sound; the same crossing says it once");
    // The pass lets him go and the next crossing sounds again.
    for _ in 0..10 {
        sawfish.step(PHYS_DT, &terrain, far, LionStance::Standing, world_height);
    }
    sawfish.step(PHYS_DT, &terrain, in_his_lane, LionStance::Standing, world_height);
    assert_eq!(sawfish.just_asked(), Some(8), "a new crossing asks its sound again");
    // And the pass never wore the state: no `A_ATAK` art, no bite
    // window, the run unchanged — only the sound was asked.
    assert!(!sawfish.attacking, "the crossing keeps running — the gesture law still refuses this animal");
}

/// THE STANDING PUFFER TURNS AND WINDS UP AT A LION IN ITS WATER
/// (the owner, 2026-12-16: the red puffer reacted late and at too
/// short a range, and trading blows with one was hard; see the dated
/// record in docs/JOURNAL.md). The `RBLOK` record
/// writes no `scope=`, so read literally it never notices, never turns
/// and never wears its `A_ATAK` — the puffer met the lion only by
/// standing in his way. The engine notice (`LANE_BLOCK_NOTICE_PX`)
/// asks the turn and the wind-up at the water's own 120 px; what the
/// record owns is unchanged: the puffer holds its post (`F=0,0 G=0,0`
/// — the sentry law above this file), and the bite stays the record's
/// `ATC_ON…ATC_OFF` window.
#[test]
fn the_standing_puffer_turns_and_winds_up_at_a_lion_in_its_water() {
    let manifest = ena03();
    let (air, sea) =
        (level_build::the_air_the_level_authors(&manifest), level_build::the_water_the_level_authors(&manifest));
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (index, object) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "RBLOK")
        .expect("the level places its puffers");
    let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
    let rest = &sheet.frames[creatures::rest_frame(object)];
    let mut puffer =
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, sea)
            .expect("the animal is built");
    assert_eq!(object.scope, Vec::new(), "the record writes no `scope=` at all — the notice below is the engine's");
    let born = (puffer.centre, puffer.foot_line);
    // Far outside the notice: nothing. This is the same sentry the
    // tests above hold at its post.
    let far = (born.0 + 400.0, born.1);
    for _ in 0..60 {
        puffer.step(PHYS_DT, &terrain, far, LionStance::Standing, world_height);
        assert!(!puffer.attacking, "a lion 400 px away is nothing to a puffer of this water");
    }
    // Inside it, at the same height: the turn, then the wind-up. The
    // turn first (the walk's notice branch), then the gesture asked by
    // the notice-range clause the rhinos and the water's predators
    // already stand on.
    let near = (born.0 + 100.0, born.1);
    let mut wound_up = false;
    for _ in 0..120 {
        puffer.step(PHYS_DT, &terrain, near, LionStance::Standing, world_height);
        if puffer.attacking {
            wound_up = true;
            break;
        }
    }
    assert!(wound_up, "a lion 100 px along the lane is answered with the record's own wind-up");
    assert_eq!(puffer.facing, Facing::Right, "…and the puffer turned to face him first");
    // The record still owns the post: the wind-up moves it no further
    // than its own `T=25` cap lets a meeting move it at all.
    assert!(
        (puffer.centre - born.0).abs() < 40.0 && (puffer.foot_line - born.1).abs() < 0.01,
        "the puffer holds its post — `F=0,0 G=0,0` still says where it lives"
    );
}

/// THE PUMPED PUFFER PRICES THE LANE TO ITS NEIGHBOUR. THE MEASUREMENT
/// IS THE LEVEL'S: its 44 `RBLOK` steps stand 100 px apart in line —
/// the shipped columns read (1 600,80),(1 620,180),(1 640,280)…, every
/// neighbouring pair of a chain 100 px along y (census of the bundle,
/// 2026-12-16). The owner's word at two of these with a lion between
/// them: the pumped pair should leave no space without damage between
/// them, one puffed puffer carrying half the place between in its
/// hitbox (2026-12-16, docs/JOURNAL.md) — `LANE_BLOCK_PUMPED_HALF_PX`
/// is that half. AT REST the ask stays exactly the picture: the law of
/// 2026-12-13 (docs/gameplay-mechanics.md §Walls and SOLID) stands for
/// a resting puffer and for every other animal; only the `A_ATAK`
/// state's ask is widened, and that state's art is the 76×76 spiked
/// ball that already crowds the lane.
#[test]
fn the_pumped_puffer_prices_the_lane_to_its_neighbour() {
    let manifest = ena03();
    let (air, sea) =
        (level_build::the_air_the_level_authors(&manifest), level_build::the_water_the_level_authors(&manifest));
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (index, object) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "RBLOK")
        .expect("the level places its puffers");
    let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
    let rest = &sheet.frames[creatures::rest_frame(object)];
    let mut puffer =
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, sea)
            .expect("the animal is built");
    let born = (puffer.centre, puffer.foot_line);

    // AT REST: the ask IS the picture, exactly as the 2026-12-13 law
    // writes it, and the 69 px of open water between two of these
    // blocks is a lane, not a price.
    assert_eq!(puffer.blow_box(), puffer.picture_box(), "a resting puffer asks exactly its picture");

    // PUMP IT: the same walk the test above uses, then ask the box.
    let near = (born.0 + 100.0, born.1);
    for _ in 0..120 {
        puffer.step(PHYS_DT, &terrain, near, LionStance::Standing, world_height);
        if puffer.attacking {
            break;
        }
    }
    assert!(puffer.attacking, "the lion 100 px along the lane winds the puffer up");
    let (left, top, right, bottom) = puffer.blow_box();
    let (rest_left, rest_top, rest_right, rest_bottom) = puffer.picture_box();
    let middle_y = (rest_top + rest_bottom) / 2.0;
    let half_step = LANE_BLOCK_PUMPED_HALF_PX;
    assert_eq!(half_step, 50.0, "half of the level's own 100 px `RBLOK` step");
    assert_eq!(
        (left, right),
        (rest_left, rest_right),
        "the ask grows ALONG the lane and nowhere else — its side faces stay exactly the picture's"
    );
    // The block the level drew next in this chain stands with its
    // middle 100 px along y and 20 px across (the shipped columns'
    // step). The mid-point of the lane before it must fall inside
    // THIS ask — and inside nothing the resting picture owns.
    let (neighbour_middle_x, neighbour_middle_y) = (puffer.centre + 20.0, middle_y + 100.0);
    let (lane_midpoint_x, lane_midpoint_y) =
        ((puffer.centre + neighbour_middle_x) / 2.0, (middle_y + neighbour_middle_y) / 2.0);
    assert!(
        left <= lane_midpoint_x && lane_midpoint_x <= right && top <= lane_midpoint_y && lane_midpoint_y <= bottom,
        "the pumped ask reaches the mid-point of the lane, where its neighbour's ask begins: ask \
         ({left:.0},{top:.0},{right:.0},{bottom:.0}), midpoint ({lane_midpoint_x:.0},{lane_midpoint_y:.0})"
    );
    assert!(
        rest_bottom < lane_midpoint_y,
        "and the rest picture never reached it — the widening belongs to the pumped state alone"
    );
    assert!(
        (top - (middle_y - half_step)).abs() < 0.01 && (bottom - (middle_y + half_step)).abs() < 0.01,
        "the ask is measured from the picture's middle, the middle its own art paints, to exactly \
         the half-step: top {top:.0}, middle {middle_y:.0}, bottom {bottom:.0}"
    );
    assert!(
        top <= rest_top && rest_bottom <= bottom,
        "the resting picture stands whole inside the pumped ask — the pumped state asks all it \
         asked before, and the lane ends too"
    );
}
