//! Energy and the life: what fills it, what a lost one costs the
//! next, and the departure that runs the platformer out (§Lives and
//! death in docs/gameplay-mechanics.md).

use super::*;

#[test]
fn a_balloon_fills_him_to_full_and_never_past_it() {
    // The reference build's shipped pickup path (PR-536): at full
    // energy the balloon is skipped outright, and the +32 it gives
    // stops at the full 100.
    let mut lion = Lion::new(300.0, 600.0, Tunables::default());
    assert!(!lion.heal(32.0), "full already: the pickup does not happen");
    assert!(lion.hit_from(340.0, 60.0, 24));
    assert_eq!(lion.energy(), 40.0);
    assert!(lion.heal(32.0));
    assert_eq!(lion.energy(), 72.0);
    assert!(lion.heal(32.0));
    assert_eq!(lion.energy(), ENERGY_AT_START, "and never past the full");
    assert!(!lion.heal(32.0), "full again: skipped again");
}

/// The level's ending: `A_ODLOT` runs the platformer out. Every row
/// of it is under `lock` with `G=0,0` and `T=30,30`, so while the
/// animal carries him off nothing of his own is answered — no walk,
/// no jump, no swing, no falling — and the only way out is the
/// length of those rows. `2,300,RDIR` turns the pair right.
#[test]
fn the_departure_runs_the_platformer_out() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let still = StepInput::default();
    let left = StepInput { dir: -1, push: -1, ..still };
    let mut lion = Lion::new(400.0, 599.0, Tunables::default());
    for _ in 0..30 {
        lion.step(&left, &ground, 2000.0);
    }
    assert!(lion.grounded() && lion.speed_across < 0.0, "walking when the animal takes him");

    // The level's last animal raises this one; no key of his does.
    assert!(lion.start_departure(93));
    assert_eq!(lion.action(), Action::Departure);
    assert!(matches!(lion.facing, Facing::Right), "`2,300,RDIR`: the pair turns right");

    // Held down through every row: the body is being carried.
    let carried = StepInput { dir: 1, push: 1, jump_pressed: true, jump_held: true, ..still };
    let taken = (lion.centre, lion.foot_line);
    for _ in 0..92 {
        lion.step(&carried, &ground, 2000.0);
        assert_eq!((lion.centre, lion.foot_line), taken, "no key and no weight runs here");
        assert_eq!(lion.action(), Action::Departure);
    }
    assert!(!lion.start_fight(&fight_spec(vec![(6, 12)])), "no swing either");
    lion.step(&carried, &ground, 2000.0);
    assert!(lion.departed(), "the state's own length is the only way out");

    // What is left after it: the last picture, held. The shipped
    // script ends at `A_DEAD`, and this engine has no end-of-level
    // to hand him to, so nothing is asked of him any more.
    for _ in 0..600 {
        lion.step(&carried, &ground, 2000.0);
    }
    assert_eq!((lion.centre, lion.foot_line), taken, "the two of them, gone");
    assert_eq!(lion.action(), Action::Departure);
    assert!(!lion.start_departure(93), "and it is not asked twice");
}

/// What a life costs, as the user asked to see it (2026-11-30):
/// "Air is escaping from the lion side like from a balloon". That
/// is the authored `A_DEAD`: its rows run, the platformer answers
/// none of them, and the state's own length — the caller's count
/// up to `AC_TIME` — is the only way out, with a key (the record's
/// `|K_ANY`) cutting it short.
#[test]
fn a_lost_life_deflates_him_before_the_next_one_runs() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let still = StepInput::default();
    let mut lion = Lion::new(400.0, 599.0, Tunables::default());
    let run = StepInput { dir: 1, push: 1, jump_held: true, ..still };
    for _ in 0..30 {
        lion.step(&run, &ground, 2000.0);
    }
    assert!(lion.grounded() && lion.speed_across > 0.0, "running when the life is spent");

    lion.start_deflating(60);
    assert!(lion.deflating());
    assert_eq!(lion.action(), Action::Death, "the picture is the deflation");
    let flat = (lion.centre, lion.foot_line);
    for _ in 0..59 {
        lion.step(&run, &ground, 2000.0);
        assert_eq!((lion.centre, lion.foot_line), flat, "no key and no weight runs here");
        assert_eq!(lion.action(), Action::Death);
    }
    lion.step(&run, &ground, 2000.0);
    assert!(!lion.deflating(), "the state's own length is one way out");

    // And the next life runs again.
    for _ in 0..10 {
        lion.step(&run, &ground, 2000.0);
    }
    assert_ne!((lion.centre, lion.foot_line), flat, "he is asked to move again");
    assert_ne!(lion.action(), Action::Death);
}

/// `A_DEAD(33)=|K_ANY`: the state names any key as its way out.
#[test]
fn a_key_skips_the_deflation() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let still = StepInput::default();
    let mut lion = Lion::new(400.0, 599.0, Tunables::default());
    lion.start_deflating(600);
    assert!(lion.deflating());
    lion.skip_deflation();
    assert!(!lion.deflating(), "the key is the record's own exit");
    lion.step(&still, &ground, 2000.0);
    assert_ne!(lion.action(), Action::Death, "and the next life answers right away");
}

/// THE PLACE THE LIFE LAW SENT HIM TO OWES HIM ITS VIEW (the user,
/// 2026-12-11: "after death lion can respawn not in baloon, it happens
/// when die in erupting vulcano segment after boss fight, backing to
/// checkpoint in place where was boss fight cousing respawn without
/// baloon"). `respawn` is the engine putting him at the mark the level's
/// own crown turned at; whether the picture stands at that mark is the
/// view's law, and the ask is said here and spent there (`lib`'s camera
/// block, `FollowCam::his_pictures_west_face`). Said once per lost life,
/// spent once, and asked again by the next one.
#[test]
fn the_place_the_life_law_puts_him_owes_him_its_view() {
    let mut lion = Lion::new(400.0, 599.0, Tunables::default());
    assert!(!lion.view_is_owed(), "a body the engine never moved owes nothing");
    lion.respawn(1_450.0, 300.0);
    assert!(lion.view_is_owed(), "the mark the engine chose is where the view stands");
    lion.the_view_is_paid();
    assert!(!lion.view_is_owed(), "asked once, never twice");
    lion.respawn(1_450.0, 300.0);
    assert!(lion.view_is_owed(), "and every lost life asks again");
}

#[test]
fn zero_energy_is_the_spent_life_and_the_next_one_starts_full() {
    let mut lion = Lion::new(300.0, 600.0, Tunables::default());
    assert!(lion.hit_from(340.0, LION_CONTACT_DAMAGE * 3.0, 24));
    assert!(lion.out_of_energy(), "past the full 100 is out");
    lion.restore_energy();
    assert_eq!(lion.energy(), ENERGY_AT_START, "a new life starts as the level began");
    assert!(!lion.out_of_energy());
}
