//! The pickup-sound reading: an authored row outranks
//! everything, the fruit with no row takes the level's own sample.

use super::*;

/// The rule itself: an authored row outranks everything; the fruit
/// with no row takes the level's `kokos.wav`; anything else stays as
/// silent as the level left item.
#[test]
fn a_pickup_asks_the_levels_own_sound_for_that_object() {
    assert!(matches!(pickup_sound(ItemKind::Pickaxe, Some(10)), Pickup::Authored(10)));
    assert!(matches!(pickup_sound(ItemKind::Coconut, None), Pickup::Named("kokos.wav")));
    assert!(
        matches!(pickup_sound(ItemKind::Coconut, Some(10)), Pickup::Authored(10)),
        "a fruit placement that ever authors a row is heard, not the name"
    );
    assert!(matches!(pickup_sound(ItemKind::Stick, None), Pickup::Silent));
}
