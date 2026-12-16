//! Who drives a placement: a crown belongs to its own body and
//! never to the machine, and the level's last animal is never run
//! as a machine.

use super::*;

/// …and no machine may run the crown. Its rest state really IS
/// gated, so the data reads it as a wound set piece — but the
/// machine draws the rest frame and waits, so the twist `entities::Crown`
/// had started on the placement's own animator was never drawn:
/// the crown marked its spot, said so in the log, and stood there
/// still for the whole six seconds. One owner per placement, and
/// its own record says the crown's is the body that raises
/// `A_TWIST` on `K_GEN1`.
#[test]
fn the_crown_belongs_to_its_own_body_and_never_to_the_machine() {
    let manifest = zaria();
    let crown = &level_crowns(&manifest.objects, &Tunables::default())[0];
    let object = &manifest.objects[crown.src_index];
    assert_eq!(
        object.anims[crown.showing(object)].gate.as_deref(),
        Some("K_NEVER"),
        "its standing state IS gated — that is why the machine claimed it"
    );
    assert!(
        level_gadgets(
            &manifest.objects,
            &ownership(
                &manifest.objects,
                the_air_the_level_authors(&manifest),
                the_water_the_level_authors(&manifest),
            ),
            Tunables::default()
        )
        .iter()
        .all(|machine| machine.src_index != crown.src_index),
        "and the machine does not have it"
    );

    // And nothing takes the crown back: the turning state is the
    // last state this placement has.
    let reached = Crown { turned: true, ..crown.clone() };
    assert_eq!(object.anims[reached.showing(object)].state, "A_TWIST", "reached, it is turning — and stays turning");
}

/// What drives a placement is decided by its record. The level's
/// last vulture is the case that shows the difference: `SEP2`
/// gates ONE row — its `A_DEAD`, behind `K_NEVER`, the death that
/// holds — and the earlier reading, "any gated state makes a
/// machine", claimed it for the set-piece machine. The draw path
/// then asked the machine for a frame instead of the animal: the
/// vulture stood on one still picture all through its own fight
/// while its body went on hitting the lion. A machine is a
/// placement whose REST state is gated, which is every real
/// machine of this level and none of its animals.
#[test]
fn the_level_s_last_animal_is_never_run_as_a_machine() {
    let manifest = zaria();
    let machines = level_gadgets(
        &manifest.objects,
        &ownership(&manifest.objects, the_air_the_level_authors(&manifest), the_water_the_level_authors(&manifest)),
        Tunables::default(),
    );
    let armed = |kind: &str| {
        manifest.objects.iter().enumerate().any(|(object_index, object)| {
            object.kind == kind && machines.iter().any(|machine| machine.src_index == object_index)
        })
    };
    for kind in ["PALMA", "KATAPULT", "DRABINKA", "LINA", "POCISK"] {
        assert!(armed(kind), "{kind} rests behind a gate: a machine");
    }
    for kind in ["SEP", "SEP2", "NOSOROG", "RYBA", "PAJAK", "LICHA"] {
        assert!(!armed(kind), "{kind} answers through its own animal body");
    }
    let sep2 = manifest.objects.iter().find(|object| object.kind == "SEP2").expect("the level's last animal");
    assert!(creatures::is_actor(sep2, None, None), "and it is an animal the level placed");
    assert_eq!(
        sep2.anims.iter().find(|anim| anim.state == "A_ATAK").map(|anim| anim.timeline.len()),
        Some(12),
        "whose attack art exists and must be the thing drawn"
    );
}
