//! The gamepad's ear: what `gilrs` hears, and the road it puts it on.
//!
//! The OPCJE JOYSTICK row is the original's fourth switch and this is
//! what it switches: the pads are opened once, their events drained
//! every frame, and each stick and button becomes the ask the SAME key
//! table (`keymap::PAD_BINDINGS`) means — the pad never reaches the
//! lion or the world directly. Off, the events are still drained (a
//! device nobody reads must not burst back to life on the next press)
//! and anything the stick held is let go, so a walk stops at the
//! switch. This family left `lib.rs` with the root's size payment
//! (2026-12-16, docs/JOURNAL.md); the `Game` methods here sit at the
//! same module distance the other parts (`flow.rs`, `present.rs`)
//! already keep.
use winit::event_loop::ActiveEventLoop;

use crate::keymap::{KeyMap, Pad};
use crate::state::Game;

impl Game {
    /// The pads' ear opens with the window, once. A machine that gives
    /// the game no pad device simply has none, like a game with no art
    /// for one part of a picture: the keyboard answers everything.
    pub(super) fn open_pads(&mut self) {
        if self.pads.is_some() {
            return;
        }
        match gilrs::Gilrs::new() {
            Ok(gil) => {
                log::info!("the game hears the gamepads");
                self.pads = Some(gil);
            }
            Err(cause) => log::info!("no gamepad: {cause}"),
        }
    }
    /// One frame's pad events, drained and answered on the road every
    /// key takes (`heard`). The OPCJE screen's `JOYSTICK` row is the
    /// original's own fourth switch and this is what it switches: off,
    /// the events are still drained — a device nobody reads must not
    /// burst back to life on the next press — and anything the stick
    /// held is let go, so a walk stops at the switch.
    pub(super) fn poll_pads(&mut self, event_loop: &ActiveEventLoop) {
        let Some(gil) = self.pads.as_mut() else { return };
        // Read them all, then answer them: the ear is a separate thing
        // from the run, and one pad event may stand a level up.
        let mut batch: Vec<gilrs::EventType> = Vec::new();
        while let Some(pad_event) = gil.next_event() {
            if !matches!(pad_event.event, gilrs::EventType::ButtonRepeated(..)) {
                batch.push(pad_event.event);
            }
        }
        for event in batch {
            match event {
                gilrs::EventType::ButtonPressed(button, _) => self.pad_ask(pad_button(button), true, event_loop),
                gilrs::EventType::ButtonReleased(button, _) => self.pad_ask(pad_button(button), false, event_loop),
                // A held button's repeat is not a press — the same law
                // the keyboard's auto-repeat carries — and was already
                // let out of the batch.
                gilrs::EventType::AxisChanged(axis, deflection, _) => {
                    let (left_part, right_part) = match axis {
                        gilrs::ev::Axis::LeftStickX | gilrs::ev::Axis::DPadX => (Some(Pad::Left), Some(Pad::Right)),
                        gilrs::ev::Axis::LeftStickY | gilrs::ev::Axis::DPadY => (Some(Pad::Up), Some(Pad::Down)),
                        _ => (None, None),
                    };
                    for (part, sign) in [(left_part, deflection < 0.0), (right_part, deflection > 0.0)] {
                        let held = part.is_some() && deflection.abs() > PAD_DEAD && sign;
                        self.pad_stick(part, held, event_loop);
                    }
                }
                _ => {}
            }
        }
    }
    /// A direction the stick holds. Only a CHANGE of state is an edge:
    /// a value that merely deepens on the way to the same direction
    /// asks nothing again.
    pub(super) fn pad_stick(&mut self, part: Option<Pad>, held: bool, event_loop: &ActiveEventLoop) {
        let Some(pad) = part else { return };
        if pad_held_bit(pad).is_none_or(|bit| self.pad_held[bit] == held) {
            return;
        }
        self.pad_ask(Some(pad), held, event_loop);
    }
    /// A pad part's press or release, heard as the verb it carries. The
    /// held-state bookkeeping is kept whether or not the switch is on,
    /// so the ear can be shut mid-walk without the walk running on.
    pub(super) fn pad_ask(&mut self, part: Option<Pad>, down: bool, event_loop: &ActiveEventLoop) {
        let Some(pad) = part else { return };
        let was = pad_held_bit(pad).is_some_and(|bit| self.pad_held[bit]);
        if let Some(bit) = pad_held_bit(pad) {
            self.pad_held[bit] = down;
        }
        let Some(action) = KeyMap::pad_action(pad) else { return };
        if self.joystick_on {
            // A pad press is never a repeat of one already held.
            self.heard(Some(action), None, down, down, event_loop);
        } else if was {
            self.heard(Some(action), None, false, false, event_loop);
        }
    }
}

/// Which held-stick slot a direction occupies, `None` for a part that
/// is not a direction.
pub(super) fn pad_held_bit(pad: Pad) -> Option<usize> {
    match pad {
        Pad::Left => Some(0),
        Pad::Right => Some(1),
        Pad::Up => Some(2),
        Pad::Down => Some(3),
        _ => None,
    }
}
/// How far a stick must be from its centre before it means a direction
/// — a quarter of the way, in the `[-1.0, 1.0]` the device reports.
/// THIS ENGINE'S number, no record's: a stick at rest must never walk
/// the lion, and the original's own calibration screen (`KALIBRUJ`) says
/// the 1996 game drew such a line somewhere too.
pub(super) const PAD_DEAD: f32 = 0.25;
/// The library's button names, in this engine's words — the pad map is
/// `keymap`'s law, and nothing downstream of here knows what `South` is.
pub(super) fn pad_button(button: gilrs::ev::Button) -> Option<Pad> {
    use gilrs::ev::Button;
    Some(match button {
        Button::DPadLeft => Pad::Left,
        Button::DPadRight => Pad::Right,
        Button::DPadUp => Pad::Up,
        Button::DPadDown => Pad::Down,
        Button::South => Pad::Jump,
        Button::East => Pad::Use,
        Button::West => Pad::Throw,
        Button::North => Pad::Equip,
        Button::Start => Pad::Quit,
        _ => return None,
    })
}
