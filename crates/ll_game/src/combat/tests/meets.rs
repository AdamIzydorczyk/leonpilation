//! The meeting of two bodies: what stands a body but the word its own
//! state writes, the water that holds and prices, the picture each
//! blow is asked in, and the section that prices its records.

use super::*;

/// The rhinoceros's blow, on the level's own animal: its record arms
/// `ATC_ON` on row 3 of nine rows of 400 ms, and its art comes down
/// through rows 3…5 — the horn is at ground level, in the lion's
/// legs, at row 4. So the blow is out 0.40 s into its 0.90 s state,
/// not 0.30 s: a tenth of a second later, which is the difference
/// between the lion being hurt and then watching a horn arrive.
#[test]
fn the_rhino_s_blow_lands_where_its_horn_arrives() {
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, rhino) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "NOSOROG")
        .expect("ZARIA.01 places a rhinoceros");
    let run = rhino.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it walks");
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == rhino.anims[run].sheet).expect("its walk sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(rhino)];
    let mut creature = Creature::from_placed(
        object_index,
        rhino,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the rhinoceros is placed");

    // Stand the lion right in front of it: the reach that opens the
    // gesture is the rhino's own, and it is already covering him.
    let lion = (creature.centre + 30.0, creature.foot_line);
    let mut began = None;
    let mut bit = None;
    for tick in 0..200 {
        if creature.attacking {
            let began = *began.get_or_insert(tick);
            if creature.striking() && bit.is_none() {
                bit = Some(tick - began);
            }
        }
        creature.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
    }
    let began = began.expect("it attacks what stands in its reach");
    let bit = bit.expect("and its blow goes out inside its own window");
    let into = (began + bit) as f32 * PHYS_DT;
    assert!(
        (into - 0.40).abs() < 0.02,
        "the blow is out 0.40 s into the state — row 4, where the \
         horn is down at the lion'sheet legs — not the 0.30 sheet its \
         ATC_ON row alone would say: {into:.3} sheet"
    );
}
/// The blink is not only "no damage": while it runs the animals'
/// bodies do not shove him either ("during i-frame phisical efect
/// should also dont touch not only give no demage", the user,
/// 2026-11-30). Asked on the level's own rhinoceros, whose states
/// the record says ARE bodies (`SEMI_SOLID`): the same meeting that
/// moves a lion who can be hurt leaves the one whose reaction is
/// running exactly where he stands.
#[test]
fn a_blinking_lion_is_not_shoved_by_a_body_that_cannot_hurt_him() {
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, rhino) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "NOSOROG")
        .expect("ZARIA.01 places a rhinoceros");
    let run = rhino.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it walks");
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == rhino.anims[run].sheet).expect("its walk sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(rhino)];
    let mut creature = Creature::from_placed(
        object_index,
        rhino,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the rhinoceros is placed");
    for _ in 0..120 {
        creature.step(
            PHYS_DT,
            &terrain,
            (creature.centre + 30.0, creature.foot_line),
            LionStance::Standing,
            world_height,
        );
    }
    assert_eq!(creature.phase(), Phase::Alive, "it stands there, alive");
    let is_body = rhino.anims.get(creature.active_anim()).and_then(|anim| solid_word(anim.solid.as_deref()));
    assert_eq!(
        is_body,
        Some(false),
        "and the state it shows is a body that gives way, exactly as its \
         record writes (`SEMI_SOLID` on `[A_RUN]`)"
    );

    // Stand him inside that body: 14 px of side overlap, his feet
    // on its floor line. The boxes overlap on both axes and the
    // shallower side is x — the one meeting that pushes at all.
    let body = creature.body_box();
    let (across, line) = (body.2 - 4.0, body.3);
    let his_box = |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));

    // A lion who can be hurt is moved out of it, away from the
    // animal he is pressed against.
    let mut free = Lion::new(across, line, Tunables::default());
    assert!(!free.blinking(), "nothing is running yet");
    push_lion_off_bodies(
        &mut free,
        std::slice::from_mut(&mut creature),
        &manifest.objects,
        THE_WHOLE_PICTURE,
        &his_box,
    );
    let moved = free.centre - across;
    assert!(
        moved.abs() > 0.0 && moved.signum() == (across - creature.centre).signum(),
        "a body that gives way still moves a lion who can be hurt: {across} → {}",
        free.centre,
    );

    // The same meeting, the same step, with his reaction's rows
    // running: he stays exactly where the blow left him.
    let mut blind = Lion::new(across, line, Tunables::default());
    assert!(blind.hit_from(creature.centre, 10.0, 4), "the first blow lands");
    assert!(blind.blinking(), "and its rows ARE the window");
    // The blow's own knockback is not what is asked of here: put
    // him back inside the body and ask only the meeting.
    blind.centre = across;
    push_lion_off_bodies(
        &mut blind,
        std::slice::from_mut(&mut creature),
        &manifest.objects,
        THE_WHOLE_PICTURE,
        &his_box,
    );
    assert_eq!(blind.centre, across, "the blink keeps the bodies off him, not just the bites");
}
/// NOTHING STANDS A BODY BUT THE WORD ITS OWN STATE WRITES (**ENGINE
/// LAW**, 2026-12-13). ENA.03 places 44 `RBLOK` in four diagonal chains
/// across its corridor — x=1 600…1 980, 2 600…2 980, 3 600…3 980, 4 500…4
/// 880, five steps and a foot stone each — and the record makes every one
/// of them a swimmer: `[A_RUN] physics cap=(25,0) accel=(0,0)`, an `A_ATAK`
/// state with `AC_ENEMY` lines, no `SOLID`-family word in any state, and —
/// read over the bundle the same day and this one — no `damage=` on any of
/// the 44. For one day this family was named a body that HOLDS, at the
/// owner's "Solid AND they hurt" (2026-12-12), cited at the record it
/// overrode. He took the holding back at the same window the next day:
/// "for now nothing is solid except that elements that i mentioned, i will
/// tell what should be solid step by step" — and asked what that means for
/// an animal's body, the answer was "hurts, doesn't hold". So the word is
/// the whole answer, and the engine's own default (any animal with rows to
/// bite with is a giving-way body whatever its record wrote) is retired at
/// `combat::push_lion_off_bodies`. What is pinned here is the meeting the
/// unworded family answers: the block and the urchin field beside it — same
/// level, same state shape, no word — move him NOTHING, exactly as the
/// green fish the owner named already did
/// (`the_green_fish_the_owner_named_hurts_and_holds_nothing`), while the
/// animals whose states write `SEMI_SOLID` still give way a fifth of the
/// penetration (`a_blinking_lion_is_not_shoved_by_a_body_that_cannot_hurt_
/// him` asks that half, and `holding_like_a_wall_does_not_make_the_block_a_
/// wall` keeps the difference). His "and they hurt" is the other half and
/// is NOT dropped: it is the family's price, a question the records leave
/// unanswered and the owner has priced, and it is met where a blow is
/// asked, never here.
#[test]
fn nothing_stands_a_body_but_the_word_its_own_state_writes() {
    let manifest = ena();
    let objects = &manifest.objects;
    let (mut block, mut urchin) = (
        placed_swimmer(&manifest, "RBLOK", Tunables::default()),
        placed_swimmer(&manifest, "KOLC", Tunables::default()),
    );
    for creature in [&block, &urchin] {
        let placed = &objects[creature.src_index];
        assert!(
            !creatures::is_a_lane_block(placed) || placed.kind == "RBLOK",
            "and the family name reaches no other animal of this level — or of any staged bundle, where these 44 are the only `RBLOK`"
        );
        assert_eq!(
            solid_word(placed.anims[creature.active_anim()].solid.as_deref()),
            None,
            "neither the {} nor its neighbour writes a `SOLID` word in the state it is met in",
            placed.kind
        );
    }

    // The same meeting, twice: 14 px of side overlap against the face he
    // is pressing into, his feet on the creature's floor line, the boxes
    // over both axes and x the shallow side — the one meeting that would
    // push at all, if the record had said a body.
    let his_box = |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));
    let ask = |creature: &mut Creature| {
        let body = creature.body_box();
        let mut lion = Lion::new(body.0 + 4.0, body.3, Tunables::default());
        lion.speed_across = 90.0; // the lion's own swim cap, pressed into it
        push_lion_off_bodies(&mut lion, std::slice::from_mut(creature), objects, THE_WHOLE_PICTURE, &his_box);
        (lion.centre - (body.0 + 4.0), lion.speed_across)
    };
    let (block_push, block_speed) = ask(&mut block);
    let (urchin_push, urchin_speed) = ask(&mut urchin);
    assert_eq!(
        block_push, 0.0,
        "the block gives way through him and moves him nothing: its record writes no word, \
         and no word is no body — {block_push}"
    );
    assert_eq!(
        urchin_push, 0.0,
        "and the urchin field beside it answers the same nothing, {urchin_push}: the two \
         meetings are one answer, and the fifth of the penetration belongs to a state that \
         wrote `SEMI_SOLID`"
    );
    assert_eq!(block_speed, 90.0, "…and the speed pressing into the meeting is his, untouched: {block_speed}");
    assert_eq!(urchin_speed, block_speed, "…the same answer down to the speed pressing into it");
}
/// EVERY LIVING ANIMAL HOLDS A LION SWIMMING IN THE WATER HIS OWN ROWS
/// TOLD OF (the owner, 2026-12-14, at his second ENA.03 list: *"enemies
/// should be blocking, not penetrable, same like in zarias level"*;
/// asked at the measured controls — the rhino meeting that shoves him
/// from 1645 to 1631 before the bite throws him — whether he meant a
/// hold or the throw-back, "A hold — bodies physically stop him", and
/// asked which of ENA's animals, "Every living animal holds"). This
/// narrows "nothing stands a body but the word its own state writes"
/// at the medium, cited there; the ground half of that pin above is
/// untouched by construction. THE NUMBERS ARE ZARIA'S, CARRIED NOT
/// INVENTED: the same two unworded animals of ENA.03 the ground-day
/// pin asked, answered now with the `SEMI_SOLID` answer — a fifth of
/// the penetration, the speed his — at the one changed fact: the lion
/// runs the gait this level's lion rows author, which no other staged
/// bundle's lion can (`lion::load_swim_medium` is the census).
#[test]
fn every_animal_holds_a_lion_swimming_in_the_water_his_rows_told_of() {
    let manifest = ena();
    let medium = crate::lion::load_swim_medium(&manifest.animations).expect("this level's lion rows author the medium");
    let objects = &manifest.objects;
    let mut block = placed_swimmer(&manifest, "RBLOK", Tunables::default());
    let mut urchin = placed_swimmer(&manifest, "KOLC", Tunables::default());
    let his_box = |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));
    for creature in [&mut block, &mut urchin] {
        // The same meeting the ground-day pin asked: 14 px in past the
        // face, feet on the creature's floor line, x the shallow side.
        let body = creature.body_box();
        let ask = |creature: &mut Creature| {
            let mut lion = Lion::new(body.0 + 4.0, body.3, Tunables::default());
            lion.set_swim_medium(medium.clone());
            let water = Terrain::from_polylines(&[], 4000.0);
            // The gait starts itself where no floor stands — this
            // level's own load law (`step_swimming`), not a fixture's
            // favour. Stand him back at the meeting the pin asks.
            lion.step(&crate::lion::StepInput::default(), &water, 4000.0);
            assert!(lion.in_his_water(), "the body is under the gait, as it is at every spawn of this level");
            lion.centre = body.0 + 4.0;
            lion.foot_line = body.3;
            lion.speed_across = 90.0; // the lion's own swim cap, pressed into it
            push_lion_off_bodies(&mut lion, std::slice::from_mut(creature), objects, THE_WHOLE_PICTURE, &his_box);
            (lion.centre - (body.0 + 4.0), lion.speed_across)
        };
        let kind = objects[creature.src_index].kind.clone();
        let (moved, speed) = ask(&mut *creature);
        assert!(
            (moved.abs() - 14.0 / 5.0).abs() < 0.01 && moved.signum() == (body.0 + 4.0 - creature.centre).signum(),
            "the {kind} holds him now — out of the body by a fifth of the penetration, the rhino's own answer: {moved:+.2} px"
        );
        assert_eq!(speed, 90.0, "…a body that gives way never takes the speed, whatever its record wrote: {speed}");
    }
}
/// A lion stood at `at` in the water this level's own lion rows author —
/// the gait starts itself where no floor stands, which is the load's law
/// (`lion::load_swim_medium` into `Lion::set_swim_medium`), not a
/// fixture's favour.
fn stood_in_his_water(level: &LevelAssets, at: (f32, f32)) -> Lion {
    let medium =
        crate::lion::load_swim_medium(&level.manifest.animations).expect("this level's lion rows author the medium");
    let world_height = level.manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&level.manifest.ground.polylines, world_height);
    let mut lion = Lion::new(at.0, at.1, Tunables::default());
    lion.set_swim_medium(medium);
    lion.step(&crate::lion::StepInput::default(), &terrain, world_height);
    assert!(lion.in_his_water(), "the gait this level's lion rows author runs at every spawn of it");
    lion
}

/// A BLOW IN HIS WATER HAS TO REACH HIM — A BODY HE IS ALREADY STANDING
/// IN IS NOT ALSO BITING HIM (the owner's second ENA.03 list, 2026-12-14:
/// *"rest of enemies shouldn't give damage on touch but by dedicated
/// animation and demage must be sync with giving damage (like in zaria
/// level)"*). MEASURED FIRST, THE SYNC HE ASKS FOR IS THE RECORD'S OWN, and
/// a run now prints it: every ENA.03 blow that lands, lands on the row its
/// art reaches on — the `rblok` at 0.43 s of its 1.23 s state (its window
/// 0.43..1.08), the `krab` at 0.31 of 1.00 (0.30..1.00), the `rekin` at
/// 1.01 of 1.25 (1.00..1.10), the `rpila` at 1.06 of 1.33 (1.05..1.17), the
/// `rmlot` at 0.48 of 1.62 (0.47..1.08). What his words reach is the other
/// half, and that half is not right: this level STANDS its animals in his
/// lane, and the reach its records write wakes them with him already there —
/// measured opening `A_ATAK` at 90, 86, 75, 70, 59, 54, 44, 40, 37, 30, 20,
/// 12, 7 and 0 px centre to centre, and at 40 px of a 54 px picture his
/// picture already stands inside it. The window then opens on a body he has
/// been pressed against for half a second: a price with no reach in it,
/// which is what he calls damage on touch. THE LAW, THEREFORE: the price of
/// a row-armed animal asks that its gesture had something to REACH —
/// `Creature::picture_holds_him`, asked on the tick the gesture opens, since
/// no later tick can tell the two meetings apart, and `answer_their_blows`
/// refuses that gesture its price. The animal is not stopped: it turns, it
/// plays the rows its record wrote, and its call is asked — the rows stay
/// the warning the owner asked to read, only the same meeting is not paid
/// twice. THE BOUNDARY IS THE HOLD, NOT THE LEVEL: the question only exists
/// where that body already answers the meeting, which is the medium census —
/// `Lion::in_his_water`, `lion::load_swim_medium`, measured over every
/// staged bundle for ENA.03 alone, and asked here both ways. THE GROUND
/// READING IS KEPT AND PINNED SIDE BY SIDE: ZARIA.01's vulture, measured
/// the same day, opened its `A_ATAK` with the lion 20 px away and put its
/// blow on him at 0.85 s of its 1.20 s state (window 0.50..1.00) — on the
/// ground, a body he stands in is a body and a blow together, exactly as
/// "(like in zaria level)" reads. THE TOUCH-BITERS ARE NOT THIS LAW'S: the
/// `RYBKA` fields price the meeting of the two bodies by his own word, in
/// his water like anywhere.
#[test]
fn a_blow_in_his_water_has_to_reach_him_and_a_body_he_stands_in_does_not_bite_him() {
    let level = records_only("ena-03");
    let manifest = &level.manifest;
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    // The first chain's second step, at the placement the accepted lanes
    // thread — the red puffer whose 54×31 picture the owner had measured
    // out of the shipped bundle.
    let block = || placed_swimmer_at(manifest, "RBLOK", (1620, 180), Tunables::default());
    // (1) IN HIS WATER, STAND IN ITS PICTURE: the rows run and price
    // nothing. The animal is asked every tick it is in its window, with the
    // meeting re-stood each tick because the hold gives way a fifth of the
    // penetration — so a price here could only come from the law, not from
    // a missed overlap.
    let mut creatures = vec![block()];
    let stood_at = (creatures[0].centre, creatures[0].foot_line);
    let mut lion = stood_in_his_water(&level, stood_at);
    lion.centre = stood_at.0;
    lion.foot_line = stood_at.1;
    let his_body = lion_body(&level, &lion, None).expect("the gait's own cell is the body the world asks");
    assert!(
        boxes_hit(creatures[0].blow_box(), his_body),
        "he stands inside the picture that block's blow is asked in — the meeting the hold already answers"
    );
    let energy = lion.energy();
    let (mut opened, mut in_its_window, mut met_him) = (false, false, false);
    for _ in 0..300 {
        lion.centre = stood_at.0;
        lion.foot_line = stood_at.1;
        creatures[0].step(PHYS_DT, &terrain, stood_at, LionStance::Standing, world_height);
        opened |= creatures[0].attacking;
        if creatures[0].striking() {
            in_its_window = true;
            assert!(!creatures[0].blow_reached_him(), "its gesture opened on a body already in its picture");
            met_him |= boxes_hit(creatures[0].blow_box(), lion_body(&level, &lion, None).expect("his body stands"));
            asked_about_them(&level, &mut lion, &mut creatures, &mut [], &mut [], &[]);
        }
    }
    assert!(
        opened && in_its_window && met_him,
        "the block wakes what stands in its reach, runs its rows, and its picture holds him through its window: opened={opened} window={in_its_window} met={met_him}"
    );
    assert_eq!(lion.energy(), energy, "and it prices him nothing: the body is what meets him there");
}

/// THE OTHER HALF OF THE SAME LAW, ASKED SIDE BY SIDE: a gesture that had
/// something to REACH still prices him, in the same window and the same
/// picture, and the refusal is asked only of a lion in his water — a level
/// that never puts its lion there is never refused a price. The law and its
/// measurements are on
/// `a_blow_in_his_water_has_to_reach_him_and_a_body_he_stands_in_does_not_bite_him`.
#[test]
fn a_blow_that_had_to_reach_the_lion_prices_him_and_a_lion_out_of_his_water_is_never_refused() {
    let level = records_only("ena-03");
    let manifest = &level.manifest;
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let block = || placed_swimmer_at(manifest, "RBLOK", (1620, 180), Tunables::default());
    // (2) THE SAME ANIMAL AT THE DISTANCE ITS OWN REACH WAKES IT AT, its
    // body's points outside the picture: that gesture has something to
    // reach, and it pays inside its own window — the reading
    // `ena-03-wall` records, where the puffer at (1 620,210) takes 30 from
    // a lion it opened its rows on at 59 px.
    let mut creatures = vec![block()];
    let reached_from = (creatures[0].centre + 45.0, creatures[0].foot_line);
    let mut lion = stood_in_his_water(&level, reached_from);
    assert!(
        creatures[0].attack_box().0 <= reached_from.0 && reached_from.0 <= creatures[0].attack_box().2,
        "45 px is inside the reach its records write, which is what wakes it"
    );
    assert!(!creatures[0].picture_holds_him(reached_from), "…and outside the picture its blow is asked in");
    let energy = lion.energy();
    let mut paid = false;
    for _ in 0..300 {
        lion.centre = reached_from.0;
        lion.foot_line = reached_from.1;
        creatures[0].step(PHYS_DT, &terrain, reached_from, LionStance::Standing, world_height);
        if creatures[0].striking() {
            asked_about_them(&level, &mut lion, &mut creatures, &mut [], &mut [], &[]);
            paid = lion.energy() < energy;
        }
    }
    assert!(paid, "a blow that had to reach him prices him, asked in its window and in its picture");
    assert_eq!(energy - lion.energy(), 30.0, "at the price the level leaves that family unpriced, which is 30");
    // (3) THE GROUND HALF OF THE MEETING IS NOT THIS RULE'S, and it is not
    // asked here: it is asked by the other three bundles' own anchors, which
    // this sitting must not move a line (`./scripts/accept.sh check
    // zaria-01`, `… zaria-02`, `… ran-01`). What is pinned here is the
    // scope's own edge: the refusal is asked of the gait, and a lion with no
    // gait on him is never refused — measured at ZARIA.01's vulture at the
    // controls, which opened its `A_ATAK` with the lion 20 px away, put its
    // blow on him at 0.85 s of its 1.20 s state (window 0.50..1.00), and is
    // what `opening-cat` records him paying.
    let zaria = records_only("zaria-01");
    let (sep_index, sep) = zaria
        .manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "SEP")
        .expect("ZARIA.01 places its vultures");
    let zterrain =
        Terrain::from_polylines(&zaria.manifest.ground.polylines, zaria.manifest.level.world_size.height as f32);
    let vulture = placed_at(&zaria.manifest, sep_index, sep, Tunables::default());
    let mut creatures = [vulture];
    let stood_at = (creatures[0].centre + 20.0, creatures[0].foot_line);
    assert!(
        creatures[0].picture_holds_him(stood_at),
        "at 20 px the vulture already holds him — the flag is no level's"
    );
    let mut paid = false;
    for _ in 0..300 {
        creatures[0].step(
            PHYS_DT,
            &zterrain,
            stood_at,
            LionStance::Standing,
            zaria.manifest.level.world_size.height as f32,
        );
        // The refusal lives in `answer_their_blows` and asks
        // `lion.in_his_water()` there; an animal stepped against a lion this
        // fixture never puts in a lion at all is never refused anything.
        paid |= creatures[0].striking() && creatures[0].blow_reached_him();
    }
    assert!(!paid, "…and no gesture of that vulture ever opens as a reach: it is the meeting the anchor pays");
}

/// THE TOUCH-BITERS ARE NOT THIS LAW'S: the green fish the owner named
/// prices the meeting of the two bodies in his water, picture and all —
/// his words of 2026-12-14 keep it that way ("*all rybka_000x models
/// giving demage on touch, should works similar like oysters*"), and the
/// `PERLOPL` school is priced the same way by
/// `the_clam_school_prices_the_meeting_of_its_model_with_his`.
#[test]
fn the_schools_that_price_the_meeting_of_two_bodies_still_price_it_in_his_water() {
    let level = records_only("ena-03");
    let manifest = &level.manifest;
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let fish = placed_swimmer(manifest, "RYBKA", Tunables::default());
    let mut creatures = vec![fish];
    let stood_at = (creatures[0].centre, creatures[0].foot_line);
    let mut lion = stood_in_his_water(&level, stood_at);
    let energy = lion.energy();
    for _ in 0..120 {
        lion.centre = stood_at.0;
        lion.foot_line = stood_at.1;
        creatures[0].step(PHYS_DT, &terrain, stood_at, LionStance::Standing, world_height);
        asked_about_them(&level, &mut lion, &mut creatures, &mut [], &mut [], &[]);
    }
    assert!(
        creatures[0].bites_on_contact() && lion.energy() < energy,
        "the school still pays on the body, one price per touch: {} of {}",
        lion.energy(),
        energy
    );
}
/// THE FAMILY THE RECORDS LEAVE UNPRICED COSTS WHAT THE LEVEL PRICES.
/// `damage=` is what a blow costs, and ENA.03 writes one for every hazard
/// it put in the water — the `KOLC` fields, the crab, the shark, the
/// sawfish, all at 30 — and none for any of its 44 `RBLOK` (re-read over
/// the shipped bundle the day this law landed: 44 placements, 0 prices).
/// Read out and asked, the owner chose the level's own number — "Price
/// them at 30" (2026-12-13). It stands at the family as
/// `creatures::UNPRICED_HAZARD_PRICE`, not in `config/levels.ron`: a per-level
/// section may never reach what that level's own `manifest.ron` states,
/// and this number is not one level's, it is what the family is. It is
/// still paid at the level's price scale (`Tunables::price_of`), so a
/// level that asks another scale pays its own. Pinned against the level's
/// own price so the two cannot drift: the block costs the lion exactly
/// what the field beside it costs him, and nothing else about the family
/// raises or lowers a price. This family holds nothing — that half was
/// taken back the same day and is pinned by
/// `nothing_stands_a_body_but_the_word_its_own_state_writes` above; what
/// his "and they hurt" still owns is this price, and the box below.
#[test]
fn the_family_the_records_leave_unpriced_costs_what_the_level_prices() {
    let manifest = ena();
    let (_, block) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "RBLOK")
        .expect("ENA.03 places its blocks");
    assert!(creatures::is_a_lane_block(block), "the family the records leave unpriced, named by what it is placed as");
    let atak =
        block.anims.iter().find(|anim| anim.state == "A_ATAK").expect("and its record writes its own bite state");
    assert!(!atak.atc.is_empty(), "armed by its own `ATC_ON`…`ATC_OFF` rows, as authored");
    assert_eq!(
        solid_word(atak.solid.as_deref()),
        None,
        "…a bite the record asks and no word stands down: the word holds bodies, the name prices none of them"
    );
    let prices: Vec<(Option<i32>, &str)> = manifest
        .objects
        .iter()
        .filter(|object| ["RBLOK", "KOLC", "REKIN", "RYBKA", "KRAB"].contains(&object.kind.as_str()))
        .map(|object| (object.damage, object.kind.as_str()))
        .collect();
    for (price, kind) in &prices {
        if *kind == "RBLOK" {
            assert!(price.is_none(), "the block's record carries no price anywhere");
        } else {
            assert_eq!(*price, Some(30), "and the {kind} beside it carries the level's own 30");
        }
    }

    // The engine's answer at the family, asked the way the load asks it
    // and paid the way the meet pays it — at this level's OWN scale, not
    // a test's.
    let scale = Tunables::the_level_asks("ena-03");
    let (mut unpriced, priced) = (placed_swimmer(&manifest, "RBLOK", scale), placed_swimmer(&manifest, "KOLC", scale));
    assert_eq!(
        unpriced.attack_damage(),
        priced.attack_damage(),
        "the block costs the lion exactly what the field beside it costs him"
    );
    assert_eq!(
        unpriced.attack_damage(),
        30.0,
        "…which at this level's scale of 1.0 is the authored 30, neither scaled nor rounded"
    );
    let mut lion = Lion::new(unpriced.centre + 20.0, unpriced.foot_line, scale);
    let (paid, price) = (lion.energy(), unpriced.attack_damage());
    assert!(answer_blow(&mut unpriced, &mut lion, price, 8), "the blow lands on a lion who has taken nothing just now");
    assert_eq!(lion.energy(), paid - 30.0, "and what it takes is the price, once");
}
/// EVERY BLOW IS ASKED IN THE PICTURE IT STANDS IN. The owner asked the
/// same question twice at one window. First the feeling: "lion is hurt to
/// much, its one hit and im not even touch it" — the meet was asking in
/// `attack_box`, the body reached out by `ATTACK_BOX` (40 px of side, 10
/// of line), a box whose whole point is that a striking animal REACHES
/// past itself, and therefore a box that prices the lanes this level
/// authors between its pictures. Then the boxes themselves, measured off
/// the shipped bundle and read out to him: every body's physics box is its
/// art's ink cell LESS `from_placed`'s 16 px of side and 4 px of line — a
/// 38×27 ask over the red puffer's 54×31 fish, 38×26 over the urchin
/// field's 54×30, 30×50 over the crab's 46×54 — so "I am touching it and
/// nothing happened" and "nothing touched me and I paid" are both true, in
/// the fringe of the picture. Asked which box is right: "Exactly the
/// picture it draws… Every animal's blow". So the ask is the ink cell
/// stood on the body point — the same rectangle `present::actor_sprite`
/// paints, which is why its size is read here off the baked frame instead
/// of being typed. THE REACH IS KEPT WHERE IT IS USED: `[A_ATAK]` draws
/// this puffer inflating past the fish it rests in, and waking and aiming
/// still ask the class reach (`reach_covers`, `notice_range_covers`) — the
/// animal inflates as he comes, exactly as its `atc=(3,18)` rows write.
/// Only the asking moves, on the playability invariant, cited at the
/// record this engine's box came from (the reference recompile's 0x61b6e).
/// The law is docs/gameplay-mechanics.md §Walls and SOLID; the lane the
/// measurement protects is proved by the accepted threading route, which
/// pays nothing at those chains.
#[test]
fn every_blow_is_asked_in_the_picture_it_stands_in() {
    let manifest = ena();
    let scale = Tunables::the_level_asks("ena-03");
    // Three families of this one level: the puffer the owner was pointing
    // at, the field beside it, and the shark of its west band — so "every
    // animal" is said by the test and not by the comment.
    let bodies = [
        placed_swimmer_at(&manifest, "RBLOK", (1600, 80), scale),
        placed_swimmer(&manifest, "KOLC", scale),
        placed_swimmer(&manifest, "REKIN", scale),
    ];
    for creature in &bodies {
        let placed = &manifest.objects[creature.src_index];
        // What its standing state paints, read off the baked sheet.
        let anim = &placed.anims[creatures::run_anim_index(placed)];
        let sheet = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet).expect("its sheet is baked");
        let art = &sheet.frames[creatures::rest_frame(placed)];
        let ask = creature.blow_box();
        assert_eq!(
            creature.picture_box(),
            ask,
            "the {} is asked in its picture, like every body of this level",
            placed.kind
        );
        assert_eq!(
            (ask.2 - ask.0, ask.3 - ask.1),
            (art.width as f32, art.height as f32),
            "and that box IS the art its frame paints — {}×{}, not a cell built from it",
            art.width,
            art.height
        );
        // The offset the owner saw, pinned so it cannot come back: the
        // physics body is that same cell inset, its bottom line shared.
        let body = creature.body_box();
        assert_eq!(
            (body.0 - ask.0, ask.1 - body.1, ask.2 - body.2, body.3 - ask.3),
            (8.0, -4.0, 8.0, 0.0),
            "the body box sits 8 px inside each side and 4 px under the art's top, which is why a touch of the fringe answered nothing"
        );
        // And the reach is untouched, because it answers a different ask.
        let reach = creature.attack_box();
        assert!(
            reach.0 < ask.0 && reach.2 > ask.2,
            "the {} still wakes and aims past its own picture, as its records write",
            placed.kind
        );
    }
    // The meet, both ways, for the two of them the level's lane runs
    // between: inside the picture is met; 20 px past its edge, in the gap
    // the level drew, is not. One answer for every body, no family
    // exception.
    for creature in &bodies[..2] {
        let art = creature.picture_box();
        let inside = (art.2 - 6.0, art.1 + 2.0, art.2 - 2.0, art.3 - 2.0);
        let in_the_lane = (art.2 + 20.0, art.1 + 2.0, art.2 + 26.0, art.3 - 2.0);
        assert!(boxes_hit(creature.blow_box(), inside), "a body inside the picture is in it, {}", creature.src_index);
        assert!(!boxes_hit(creature.blow_box(), in_the_lane), "…and 20 px past the art, in the lane, nobody is");
    }
}

/// THE GREEN FISH HE NAMED HURTS, AND HOLDS NOTHING. His rule of
/// 2026-12-13 — "nothing is solid except that elements that i mentioned,
/// i will tell what should be solid step by step" — came pointed at one
/// element of this level in the window: the green fish, whose sheet is
/// `rybka_3001` (placed three times, at (400,190), (1 040,200) and
/// (1 050,400), read at the bundle). Asked what "solid" means for it,
/// his answer was **"Hurts, doesn't hold"** (2026-12-13) — which is what
/// the two laws above already answer, and this pin is that element named
/// inside them so the answer cannot drift. The HURTS half is the
/// placement's OWN number, not the code's: `damage=30` on every one of
/// the 16 `RYBKA` (the `UNPRICED_HAZARD_PRICE` of 30 is for families the
/// records leave unpriced, and this is not one), asked in the picture the
/// fish stands in. The HOLDS-NOTHING half is the record's silence taken
/// at its plainest: `A_RUN` and `A_ESCAPE` only, no `ATC_ON`…`ATC_OFF`
/// rows and no bite gesture anywhere — the shape `creatures::bites_on_
/// contact` names, the animal whose body IS its blow — so it is no body
/// at all and the meeting moves the lion not one pixel. Measured at the
/// bundle the day the answer was given: `--spawn 1010,150 --script
/// d1.0,w1.0` pays `the rybka hits the lion for 30 at (1040,165):
/// energy 70` and goes on west — the next thing it meets is another
/// animal 300 px away, not the fish. The boxes and the arithmetic are
/// pinned here; the window's feel of that meeting stays human.
#[test]
fn the_green_fish_the_owner_named_hurts_and_holds_nothing() {
    let manifest = ena();
    let scale = Tunables::the_level_asks("ena-03");
    let (index, placed) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "RYBKA" && (object.pos.left, object.pos.top) == (1040, 200))
        .expect("ENA.03 places its green fish there");
    assert_eq!(placed.anims[creatures::run_anim_index(placed)].sheet, "rybka_3001", "the sheet his window named");
    assert_eq!(placed.damage, Some(30), "the record prices this fish itself, all 16 of them");
    let mut creature = placed_at(&manifest, index, placed, scale);
    assert_eq!(
        creature.attack_damage(),
        30.0,
        "at this level's own scale that is what the blow costs, neither scaled nor rounded"
    );

    // The ask is the picture, like every body of this level.
    let sheet = manifest
        .sheets
        .iter()
        .find(|sheet| sheet.name == placed.anims[creatures::run_anim_index(placed)].sheet)
        .expect("its sheet is baked");
    let art = &sheet.frames[creatures::rest_frame(placed)];
    let ask = creature.blow_box();
    assert_eq!(creature.picture_box(), ask, "the green fish is asked in its picture, like every body");
    assert_eq!(
        (ask.2 - ask.0, ask.3 - ask.1),
        (art.width as f32, art.height as f32),
        "and that box IS the frame it paints — {}×{}",
        art.width,
        art.height
    );
    let inside = (ask.2 - 6.0, ask.1 + 2.0, ask.2 - 2.0, ask.3 - 2.0);
    let in_the_lane = (ask.2 + 20.0, ask.1 + 2.0, ask.2 + 26.0, ask.3 - 2.0);
    assert!(boxes_hit(ask, inside), "a body inside the picture is met");
    assert!(!boxes_hit(ask, in_the_lane), "and 20 px past the art, in the lane the level drew, nobody is");

    // HURTS: the meet, paid once, at the record's number.
    let mut lion = Lion::new(creature.centre + 20.0, creature.foot_line, scale);
    let (paid, price) = (lion.energy(), creature.attack_damage());
    assert!(answer_blow(&mut creature, &mut lion, price, 8), "the fish the lion swims into asks its blow");
    assert_eq!(lion.energy(), paid - 30.0, "and what it takes is the authored 30, once");

    // DOESN'T HOLD, at the record's own degree: its states are `A_RUN`
    // and `A_ESCAPE` with no `ATC_ON`…`ATC_OFF` rows and no bite
    // gesture anywhere — the shape `creatures::bites_on_contact` names,
    // the animal whose body IS its blow — and its states write no
    // `SOLID`-family word, so the meeting asks no push in either
    // direction. Since the law of 2026-12-13 the unworded `RBLOK` block
    // and `KOLC` field of `nothing_stands_a_body_but_the_word_its_own_
    // state_writes` answer this same nothing; what still gives way a
    // FIFTH of the penetration is an animal whose state wrote
    // `SEMI_SOLID`, which is the owner's "doesn't hold" one degree up.
    assert_eq!(
        solid_word(placed.anims[creature.active_anim()].solid.as_deref()),
        None,
        "the green fish writes no `SOLID`-family word in the state it is met in"
    );
    assert!(creature.bites_on_contact(), "…and no bite gesture to spend its price in: its body IS the blow");
    let his_box = |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));
    let body = creature.body_box();
    let mut pressing = Lion::new(body.0 + 4.0, body.3, scale);
    pressing.speed_across = 90.0; // the lion's own swim cap, pressed into it
    push_lion_off_bodies(
        &mut pressing,
        std::slice::from_mut(&mut creature),
        &manifest.objects,
        THE_WHOLE_PICTURE,
        &his_box,
    );
    assert_eq!(
        pressing.centre,
        body.0 + 4.0,
        "the fish moves him not one pixel, where the block of the same law moves him a fifth"
    );
    assert_eq!(
        pressing.speed_across, 90.0,
        "…and the speed pressing into it is untouched: he swims on through the fish that just cost him 30"
    );
}

/// THE CLAM SCHOOL PRICES THE MEETING OF ITS MODEL WITH HIS, AND NOTHING
/// ELSE (the owner, 2026-12-14, at the four phases this family had just
/// been walked through: "lion not getting demage on touch (phicical
/// contact between lion and enemy model), touching should be only way to
/// get demage from that enemy"). Two halves, both read at the shipped
/// bundle. What the school costs is THIS ENGINE'S number — `GIVE_UP_-
/// SCHOOL_PRICE`, 10, which `is_a_giving_up_school` states with the record
/// it overrides (`damage=60` on all thirteen) and the level geometry that
/// made that 60 a wall rather than a cost — asked where its model meets
/// his: `body_box`, the ink cell less the 16 px of side and 4 px of line
/// this engine keeps off every model, the one ask the green fish above is
/// met at — with the fish law that re-arms the blow only when the touch
/// ends and the lion's own grace keeping one press to one hit. And the
/// reach its `[A_ATAK]` rows name asks nothing: the picture box sits 8 px
/// wider on every side than the model, and a lion held in that lane is
/// asked nothing at all. `is_a_giving_up_school` carries the record those
/// rows are, the order that overrode them, and the census that reaches
/// (`PERLOPL` is placed in ENA.03 alone); the half about the give-up — no
/// blow and no flicker out of a reel — is pinned at
/// `creatures::tests::the_clam_school_answers_the_four_phases_
/// its_own_record_writes`.
#[test]
fn the_clam_school_prices_the_meeting_of_its_model_with_his() {
    let manifest = ena();
    let scale = Tunables::the_level_asks("ena-03");
    let record = manifest.objects.iter().find(|object| object.kind == "PERLOPL").expect("the level places it");
    let mut clam = placed_swimmer(&manifest, "PERLOPL", scale);
    assert_eq!(record.damage, Some(60), "the record prices the school at 60 — cited, and overridden");
    assert_eq!(
        clam.attack_damage(),
        creatures::GIVE_UP_SCHOOL_PRICE as f32,
        "what it asks is the engine's number, stated at the family with the geometry that made 60 a wall"
    );
    assert!(clam.bites_on_contact(), "the meeting of the two models is what asks it");

    // The lane between the two boxes: inside the picture its rows reach,
    // outside the model. A row-armed animal is asked in the first; this
    // family is asked in the second, because its rows arm no reach
    // (`Creature::striking` says so, cited there).
    let (body, picture) = (clam.body_box(), clam.picture_box());
    assert!(picture.0 < body.0 && body.2 < picture.2, "…and the two boxes are not the same box");
    let in_the_lane = (body.2 + 0.5, body.1 + 1.0, body.2 + 2.5, body.3 - 1.0);
    assert!(boxes_hit(picture, in_the_lane), "the lane IS inside the picture its `[A_ATAK]` reaches in");
    assert!(!boxes_hit(body, in_the_lane), "…and outside its model, where nothing is asked");

    // The meeting, paid once, and paid WITHOUT a throw: the health and the
    // window are his, the body he is in is his own (the owner, 2026-12-14,
    // at the school's ladder across the level's only opening — the touch is
    // the only way it reaches him, and it is not a blow).
    let mut lion = Lion::new(clam.centre, clam.foot_line, scale);
    lion.speed_across = 40.0;
    lion.speed_down = -12.0;
    let (energy, price) = (lion.energy(), clam.attack_damage());
    assert!(answer_blow(&mut clam, &mut lion, price, 8), "a body pressed into the school asks its blow");
    assert_eq!(
        lion.energy(),
        energy - creatures::GIVE_UP_SCHOOL_PRICE as f32,
        "and what it takes is the engine's number, once — the record's 60 cited above, the geometry that made it a wall stated at the family"
    );
    assert_eq!(
        (lion.speed_across, lion.speed_down),
        (40.0, -12.0),
        "…and nothing moves him: no impulse, no throw-back — the line he was swimming stays his"
    );
    assert!(lion.in_hit_window(), "the window is armed like any other price, so one press asks one hit");
    assert!(clam.lion_bitten(), "one touch puts one hit");
    clam.open_touch_window();
    assert!(!clam.lion_bitten(), "and the blow is armed again only when the touch ends — the fish law, one rule");

    // And while it gives up it asks nothing at all: the level's bite
    // loop gates on `may_bite_now`, and a body in its reel is not Alive.
    assert!(clam.hit_by_lion(1, LION_CONTACT_DAMAGE, LionBlow::Thrown), "a bolt wounds it");
    assert_eq!(clam.phase(), Phase::Hit, "and the wound's only way out is the give-up its record keys");
    assert!(!clam.may_bite_now(), "…and a lion pressed on a giving-up clam is asked nothing");
    assert!(!clam.blinking(), "…while nothing flickers over the flag it holds out");
}

/// WHAT THIS LEVEL'S BODIES COST ITS RUN IS THIS LEVEL'S OWN WORD, AND
/// EVERY OTHER LEVEL ASKS THE RECORD'S (the user, 2026-12-11, at this
/// level's sky: "lion should have 100 HP, and demage should be adjusted to
/// it"). The records keep their prices in the bundle — the two WEST
/// `GPTAK_RA` members at `damage=20`, the three next at `damage=15`, the
/// volcano columns and lava channels at `damage=33`, the 184 clouds at
/// `damage=100` — and this level's section of `config/levels.ron` states
/// what those ask of a run of 100. Measured at the records' own numbers
/// this level cannot be crossed at all: 1 005 of authored damage on the
/// accepted flight to its arena, 292 of answer between its opening and that
/// arena, and a lost life re-opens the ride at the spot he marked — the
/// first flock spends five lives at x≈1 744 (docs/JOURNAL.md, 2026-12-11).
/// BOTH WAYS ARE ASKED HERE, AT THE SHIPPED RECORDS: armed at the code's
/// own defaults the same placement asks the record's number, and armed at
/// this level's own section it asks half of it, to the whole point —
/// `damage=15` to 8 and `damage=33` to 16, the two numbers the word named,
/// the tie going to the even whole because a half point asks nothing of a
/// head that is ten frames (`Tunables::price_of`,
/// `combat::DAMAGE_PRICE_SCALE`). THE CLOUDS ARE NOT MOVED BY ANY OF IT:
/// they ride a drifting plane, they are scenery, and at this level's scale
/// as at every other their ask is 0. The other half of the same section is
/// asked too: a balloon of this level fills the bar, aboard or on foot,
/// which is what its 11 `BAL` placements were hung along its sky line for.
#[test]
fn a_levels_own_section_prices_its_records_for_its_own_run() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let code = Tunables::default();
    // Resolved the way a run resolves it: the code's defaults, then this
    // slug's shipped section, read from the repo root the way the property
    // files are always read. Nothing below is a hand-typed scale.
    let own = Tunables::the_level_asks("ran-01");
    assert_eq!(code.damage_price_scale, DAMAGE_PRICE_SCALE, "and the code's own number leaves every record standing");
    assert_eq!((own.price_of(15.0), own.price_of(33.0)), (8.0, 16.0), "…to the whole point, the tie to the even whole");

    // THE RECORDS STAND, UNCHANGED, IN THE COOKED BUNDLE — the price is a
    // reading asked at the load, never a rewrite of what the level wrote.
    let authored = |want: i32| {
        manifest.objects.iter().filter(|object| object.kind == "GPTAK_RA" && object.damage == Some(want)).count()
    };
    assert_eq!((authored(20), authored(15)), (2, 3), "two members at 20 and three at 15, as `ptaki.des` writes them");

    // THE SAME PLACEMENT, ARMED BOTH WAYS.
    let armed = |props: Tunables, want: i32| -> Creature {
        let (index, bird) = manifest
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.kind == "GPTAK_RA" && object.damage == Some(want))
            .expect("this level writes both prices of its flock");
        let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").expect("and they fly");
        let sheet =
            manifest.sheets.iter().find(|s| s.name == bird.anims[run].sheet).expect("their flight sheet is baked");
        let rest = &sheet.frames[creatures::rest_frame(bird)];
        Creature::from_placed(index, bird, (rest.width as i32, rest.height as i32), props, bird.bounds, None)
            .expect("the member is an actor")
    };
    for (price, at_this_level) in [(20.0, 10.0), (15.0, 8.0)] {
        assert_eq!(
            armed(code, price as i32).attack_damage(),
            price,
            "at the code's own number a body asks exactly what its record priced it at"
        );
        assert_eq!(
            armed(own, price as i32).attack_damage(),
            at_this_level,
            "and at this level's own section the same record asks half of it"
        );
    }

    // THE VOLCANO CLASS, ASKED THE SAME TWO WAYS THROUGH ITS OWN ANSWER.
    let kit = lion::load_balloon_ride(&manifest.animations).expect("RAN's lion states the ride");
    let channel = manifest
        .objects
        .iter()
        .position(|object| object.pos == PointI32 { left: 14459, top: 281 })
        .expect("the level places its lava at the crown the ride is asked at");
    let class = only_this_class(&level, &[channel]);
    let (tall_state, tall_frame) = the_picture_at_the_end_of_its_range(&level, &class.burning[0], true);
    let column = placed_picture_box(manifest, &manifest.objects[channel], tall_state, tall_frame)
        .expect("its own states throw a column");
    let what_one_eruption_takes = |props: Tunables| -> f32 {
        let mut asked = only_this_class(&level, &[channel]);
        pose_it_at(&mut asked.burning[0], &manifest.objects[channel], tall_state, tall_frame);
        let mut lion = Lion::new((column.0 + column.2) * 0.5, column.3 - 7.0, props);
        lion.open_ride_in_air(&kit, None, &[]);
        lion.speed_across = 90.0;
        assert!(
            boxes_hit(lion_body(&level, &lion, None).expect("the ride's box"), column),
            "the ride stands in the column it is asked about"
        );
        let before = lion.energy();
        ask_this_class_of_ground_at(&level, &props, &mut lion, &mut asked.solid, &mut asked.burning);
        before - lion.energy()
    };
    assert_eq!(what_one_eruption_takes(code), 33.0, "the class's authored 33, at the code's own number");
    assert_eq!(what_one_eruption_takes(own), 16.0, "and half of it, to the even whole, at this level's");

    // THE CLOUDS: 184 PLACEMENTS AUTHORED `damage=100`, AND NO ASK AT
    // EITHER SCALE — scenery is scenery at any price.
    let (cloud_index, cloud) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "ZWIERZ" && rides_a_plane(&manifest.layers, object).is_some())
        .expect("RAN.01 places its cloud wall");
    let run = cloud.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it drifts");
    let sheet = manifest.sheets.iter().find(|s| s.name == cloud.anims[run].sheet).expect("the cloud sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(cloud)];
    let mut painted =
        Creature::from_placed(cloud_index, cloud, (rest.width as i32, rest.height as i32), own, None, None)
            .expect("the cloud is an actor");
    painted.sit_in_the_picture();
    assert_eq!(painted.attack_damage(), 0.0, "the level's read takes its ask away, at this level's scale as at any");

    // AND THE OTHER HALF OF THE SAME SECTION: WHAT THE SKY ANSWERS BACK.
    assert_eq!(
        own.balloon_energy, own.energy_at_start,
        "one of this level's balloons fills one whole run — the same amount on foot and aboard, `Lion::heal`"
    );
    assert_eq!(
        code.balloon_energy,
        crate::entities::BALLOON_ENERGY,
        "and every other level's fills the pickup path's 32"
    );
}

/// WHAT THROWS HIM AND WHAT ONLY PRICES IS ONE RULE, READ FROM THE
/// SOURCE OF THE BLOW (the owner at ENA.03, 2026-12-16, twice: the
/// touch damage of a fish and the drops of his dripping ceiling price
/// him and move him nothing, while the creatures that attacked him
/// from their own rows and the chain-hung metal throw — and, asked at
/// his stage 2, no push anywhere in the corridor the level's lane
/// blocks make, where the carried
/// water owns his place). THE FORMS ARE THE ENGINE'S ALREADY:
/// `Lion::hit_from`
/// pays with the throw; `Lion::price_without_throw` pays without one
/// and is what the give-up school and the ride already take
/// (`Creature::prices_without_a_throw`, `Lion::hit_in_the_air`). What
/// this word settles is WHICH BLOW TAKES WHICH FORM, and that one
/// rule stands at `combat::answer_blow`. The anchor half stays there
/// by the same word — its chains hang at x=1 400 and 1 580, west of
/// this corridor's x=1 600 mouth, so the two asks never meet — and is
/// pinned at `combat::tests::anchors`; the drop half at
/// `combat::tests::drips`. This pins the three the word names at the
/// animals: the touch, the attack, and the corridor's refusal.
#[test]
fn the_push_of_a_blow_belongs_to_the_attack_and_the_corridor_refuses_it() {
    let level = records_only("ena-03");
    let manifest = &level.manifest;
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let props = Tunables::default();

    // (1) THE TOUCH PRICES AND MOVES NOTHING. The `RYBKA` field the level
    // places at (1 000,160), asked in its body — the meeting of the two
    // models is its whole bite — at his own water. The health and the
    // window are paid; the throw is not. (His teaching water, west of the
    // corridor, so what moves him here is only ever the rule.)
    let mut creatures = vec![placed_swimmer_at(manifest, "RYBKA", (1000, 160), props)];
    let stood_at = (creatures[0].centre, creatures[0].foot_line);
    let mut lion = stood_in_his_water(&level, stood_at);
    let full = lion.energy();
    for _ in 0..300 {
        lion.centre = stood_at.0;
        lion.foot_line = stood_at.1;
        lion.speed_across = 0.0;
        lion.speed_down = 0.0;
        creatures[0].step(PHYS_DT, &terrain, stood_at, LionStance::Standing, world_height);
        asked_about_them(&level, &mut lion, &mut creatures, &mut [], &mut [], &[]);
        if lion.energy() < full {
            break;
        }
    }
    assert!(lion.energy() < full, "the fish's body is the bite: the meeting prices him");
    assert_eq!(
        (lion.speed_across, lion.speed_down),
        (0.0, 0.0),
        "…and a touch-armed blow at his water moves him nothing: no throw, at the code's own impulse or any other"
    );

    // (2) THE ATTACK THROWS. The `RBLOK` puffer at (1 620,180) at the
    // distance its own reach wakes it at, the lion stood where
    // `a_blow_that_had_to_reach_the_lion_prices_him…` pins that wake —
    // and this lion carries no corridor band, the case of a body out of
    // the carried water: the blow lands through the reaction, and the
    // reaction throws at the properties the run carries. What the
    // owner's word of 2026-12-16 keeps for the ground and the open
    // water is exactly this; (3) asks the corridor.
    let mut creatures = vec![placed_swimmer_at(manifest, "RBLOK", (1620, 180), props)];
    let reached_from = (creatures[0].centre + 45.0, creatures[0].foot_line);
    let mut lion = stood_in_his_water(&level, reached_from);
    assert!(
        !lion.stands_in_his_levels_corridor(),
        "no band installed on this body — outside the carried water by construction"
    );
    let full = lion.energy();
    for _ in 0..600 {
        // Stood at that one point, re-pinned each tick as the reaching
        // test above does: what this scenario asks is the throw, not
        // the drift between the two bodies.
        lion.centre = reached_from.0;
        lion.foot_line = reached_from.1;
        creatures[0].step(PHYS_DT, &terrain, reached_from, LionStance::Standing, world_height);
        if creatures[0].striking() {
            asked_about_them(&level, &mut lion, &mut creatures, &mut [], &mut [], &[]);
        }
        if lion.energy() < full {
            break;
        }
    }
    assert!(lion.energy() < full, "the puffer's own rows put the blow on him, as ever");
    assert!(lion.in_hit_window(), "…through the reaction the family draws");
    assert!(
        (lion.speed_across - props.hit_impulse_across).abs() < 0.01
            && (lion.speed_down + props.hit_impulse_up).abs() < 0.01,
        "and the throw carries him off the striker — east, away from the puffer — at the properties the run carries: {:?}",
        (lion.speed_across, lion.speed_down)
    );

    // (3) THE CORRIDOR REFUSES IT. The same animal, the same reached
    // gesture — stood inside the corridor this level's lane blocks
    // measure (x=1 600…4 880, its stage 2), the band installed as the
    // load installs it: the price, the window and the reaction are
    // still his, and the carried water keeps its claim on his place
    // alone.
    let band = crate::level_build::corridor_current(&manifest.objects, true)
        .expect("this level's lane blocks measure a corridor");
    let mut creatures = vec![placed_swimmer_at(manifest, "RBLOK", (1620, 180), props)];
    let reached_from = (creatures[0].centre + 45.0, creatures[0].foot_line);
    assert!(
        band.mouth() <= reached_from.0 && reached_from.0 <= band.far_wall(),
        "the fight stands in the corridor's water — the passage his stage 2 IS"
    );
    let mut lion = stood_in_his_water(&level, reached_from);
    lion.set_his_levels_current(band);
    let full = lion.energy();
    for _ in 0..600 {
        lion.centre = reached_from.0;
        lion.foot_line = reached_from.1;
        assert!(
            lion.stands_in_his_levels_corridor(),
            "the body stands between the mouth and the far wall — the corridor holds him the whole fight"
        );
        creatures[0].step(PHYS_DT, &terrain, reached_from, LionStance::Standing, world_height);
        if creatures[0].striking() {
            asked_about_them(&level, &mut lion, &mut creatures, &mut [], &mut [], &[]);
        }
        if lion.energy() < full {
            break;
        }
    }
    assert!(lion.energy() < full, "the same gesture still prices him in the corridor's water");
    assert!(
        lion.in_hit_window(),
        "…and the reaction's window is still armed there — the price and the picture, not the shove"
    );
    assert_eq!(
        (lion.speed_across, lion.speed_down),
        (0.0, 0.0),
        "…and inside the corridor even an armed attack pays without a throw"
    );
}
