//! The mount and its arrival, read whole from the level: a machine
//! asked only by the arrival.

use super::*;

/// THE MOUNT AND ITS ARRIVAL ARE READ WHOLE FROM THE RECORDS: the
/// `KONIK`'s placement box comes off its own `A_RUN` frame's anchor
/// (the point its art stands on), and the arrival is the `ZONE` the
/// level places at the mount's reach east, in its band — not the
/// corridor's zone, which stands AT the far wall and asks what the
/// (E) step will read. Whole or not at all: ENA.03 is the only
/// bundle that writes either part, and its pair reads to the pixel.
#[test]
fn the_mount_and_its_arrival_are_read_whole_from_the_level() {
    let level = ena03_records();
    let mount = crate::lion::load_mount_ride(&level.manifest).expect("ENA.03 places its mount and marks its arrival");
    let konik =
        level.manifest.objects.iter().position(|object| object.kind == "KONIK").expect("the level names its mount");
    assert_eq!(mount.object, konik, "the ride belongs to the placement, by index");
    // (5 044,444,5 056,456): the authored corners, ordered.
    assert_eq!(mount.zone, (5044.0, 444.0, 5056.0, 456.0), "the arrival is the level's `ZONE`, not an invented one");
    // The corridor's zone (5 170,0,5 300,1000) stands 157 px east of
    // the mount's box, outside the reach this reading keeps — it is
    // NOT chosen, and it stays unnamed at the ride.
    let zones = level
        .manifest
        .regions
        .iter()
        .filter(|region| region.kind == "ZONE")
        .map(|region| region.rect)
        .collect::<Vec<_>>();
    assert_eq!(zones.len(), 2, "the level writes two marks and this law reads one");
    // THE RIDE HAS NO FARTHER MARK OF ITS OWN: it runs to the level's
    // own edge (the owner's word of 2026-12-16). CITED, NOT DROPPED:
    // this type carried an `arrival` read from the first `SURPRISE` box
    // the level stood east of its mount (for ENA.03 the box at
    // (6 515,160)) — a reading of the owner's earlier word of 2026-12-13
    // and the recording he named — and that field is gone: the ride ends
    // at the face its own `world_size` states (x=7 500 here), and the
    // mount and its marked zone are all this load reads.
    // So a level that strips every box east of its mount still reads the
    // ride whole: the boxes were never what carried the ending.
    let mut no_box = level.manifest.clone();
    no_box.objects.retain(|object| !(object.kind == "SURPRISE" && object.pos.left >= 5056));
    assert!(
        crate::lion::load_mount_ride(&no_box).is_some(),
        "the ride is the mount and its mark, not a box down the line"
    );
    // A level with the mount and no zone asks no ride: whole or not
    // at all, like the balloon's chain.
    let mut bare = level.manifest.clone();
    bare.regions.retain(|region| region.kind != "ZONE");
    assert!(crate::lion::load_mount_ride(&bare).is_none(), "a mount with no marked arrival is not a ride");
}

/// THE MOUNT IS A MACHINE THE RIDER ALONE ASKS: claimed by family
/// name, held at its first state's first row at the load — its
/// `A_RUN` frame is the picture a rider meets — and asked NOTHING by
/// a body brushing it (`body_never_asks`) and NOTHING by a bolt
/// (only the wall family's keyed lines answer shots). Its keyed line
/// `[A_RUN] A_IDLE=K_GEN1` is the C2b comment's "ride's ask": it is
/// raised at the arrival, in `Lion::step_ride`, not at a contact
/// edge.
#[test]
fn the_mount_is_a_machine_asked_only_by_the_arrival() {
    let level = ena03_records();
    let (index, konik) =
        level.manifest.objects.iter().enumerate().find(|(_, o)| o.kind == "KONIK").expect("the level names its mount");
    assert!(
        is_gadget(konik),
        "its first state keys its only exit to the level's ask — the spelled-on-the-transition machine"
    );
    let mut machine = Gadget::from_placed(index, konik, Tunables::default()).expect("claimed as a machine");
    assert!(machine.held(), "wound at the load: its `A_RUN` first row is the picture the arrival faces");
    assert_eq!(machine.state_index(), 0, "held on its `A_RUN` — the state the ride runs");
    let lion = crate::lion::Lion::new(5000.0, 500.0, Tunables::default());
    let water = crate::terrain::Terrain::from_polylines(&[], 574.0);
    let body = (5000.0, 444.0, 5028.0, 500.0);
    assert!(!gadget_touches(&konik.kind, body, &lion, &water), "a swimming body passing the box asks nothing");
    assert!(!machine.touch(konik), "the contact edge never starts this machine");
    assert!(!machine.answer_shot(konik), "no record asks a harpoon of the animal — the shot law is the wall family's");
    assert!(machine.held(), "and it stays wound: the arrival is the only ask");
    // The ride's picture: the named start the record itself writes
    // for `A_RUN` works, and the row machine runs it.
    assert!(machine.start_named(konik, "A_RUN"), "the chain's link is the record's own state name");
    machine.step(konik, PHYS_DT);
    assert!(!machine.held(), "the ride's picture is running");
}
