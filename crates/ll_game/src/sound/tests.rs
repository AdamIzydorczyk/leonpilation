// The sound module's law pins — the same module, moved out whole at
// the spelling docs/testing-and-harness.md §Where tests live gives an
// inline test module past ~600 lines (2026-12-16, the sound.rs size
// payment, docs/JOURNAL.md). `use super::*` still sees the private
// items; names, counts and output are unchanged.

use super::*;
use crate::tunables::Tunables;

mod films_voice;
mod mixer;
mod music_radio;
mod standing_sounds;

/// A one-shot voice and a standing one: the mixer's own shape, and the
/// only difference between them is the flag.
fn shot(data: Buffer) -> Voice {
    Voice {
        name: "t.wav".to_string(),
        data,
        at: 0,
        until: usize::MAX,
        channels: 1,
        loop_at: 0,
        standing: false,
        gain: 1.0,
        music: false,
    }
}

fn standing(data: Buffer) -> Voice {
    Voice {
        name: "t.wav".to_string(),
        data,
        at: 0,
        until: usize::MAX,
        channels: 1,
        loop_at: 0,
        standing: true,
        gain: 1.0,
        music: false,
    }
}

/// A bank of row NAMES with no device behind it: the level's naming
/// law is a name question, and answering it must not need a sound card.
fn bank(names: &[&str]) -> Sound {
    Sound {
        by_name: names
            .iter()
            .map(|name| {
                // Eight frames of a flat level, so the same bank can
                // also be asked what gets started and stopped.
                let sample = Sample { name: (*name).to_string(), data: Arc::from(vec![0.5f32; 8]) };
                ((*name).to_string(), Arc::new(sample))
            })
            .collect(),
        ..Sound::default()
    }
}

/// How many voices a desk is holding, and of what: what a placed state's word
/// did to the mix, which the combat tests ask too. A free function because
/// `mixer` is the module's own — no production code ever reads it back.
pub(crate) fn sounding(desk: &Sound) -> Vec<String> {
    desk.mixer.as_ref().map_or_else(Vec::new, |mixer| {
        let mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
        mixer.voices.iter().map(|voice| voice.name.clone()).collect()
    })
}

/// Plays the stage's one-shot voices out: `Mixer::fill` lets a played-out
/// voice go on its next block, so the blocks are filled until the mix holds
/// nothing that is not standing. The bound is the test's own safety — a
/// voice that never ends is a mixer bug, and it fails here with a name
/// rather than as a hang. A test that asks what happens when a voice frees
/// (an animal's call ending, the next one's turn) ends the voices this way,
/// with no sound card behind it.
pub(crate) fn play_out_voices(desk: &Sound) {
    let Some(mixer) = &desk.mixer else { return };
    let mut out = vec![0.0f32; 16];
    let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
    for _ in 0..(STAGE_FRAMES / 16 + 2) {
        mixer.fill(&mut out);
        if mixer.voices.iter().all(|voice| voice.standing) {
            return;
        }
    }
    let still = mixer.voices.iter().map(|voice| voice.name.clone()).collect::<Vec<_>>();
    panic!("the stage's one-shot voices never played out: {still:?}");
}

/// The same bank with a mixer behind it, and with the list's own
/// positions: a cooked level's `sample=N` addresses its list BY INDEX,
/// so a stage that answers a word by index needs the same table the
/// level has. Stands for the combat tests too — which ask what a placed
/// state's word does to the mix, with no sound card behind it.
///
/// Its rows are [`STAGE_FRAMES`] frames at [`STAGE_RATE`] — four seconds
/// of a row — where the bare [`bank`] holds eight. That length is the
/// whole point for the animal-call law: the longest call window any
/// shipped record asks is RAN.01's flock at 1.23 s of its own attack plus
/// its 0.8 s of re-arm, and a one-second row could never show a window
/// being cut or carried on at all. The frames
/// are still whole seconds of the rate, so a window asked in seconds
/// lands on whole frames and is countable
/// ([`Sound::hold_row_word_window`], [`windows]).
pub(crate) fn stage(names: &[&str]) -> Sound {
    let rows: Vec<Arc<Sample>> = names
        .iter()
        .map(|name| Arc::new(Sample { name: (*name).to_string(), data: Arc::from(vec![0.5f32; STAGE_FRAMES]) }))
        .collect();
    Sound {
        by_name: rows.iter().map(|sample| (sample.name.clone(), Arc::clone(sample))).collect(),
        by_index: rows.iter().enumerate().map(|(index, sample)| (index as u32, Arc::clone(sample))).collect(),
        mixer: Some(Arc::new(Mutex::new(Mixer::new(1)))),
        rate: STAGE_RATE,
        ..Sound::default()
    }
}

/// The device rate of [`stage`]: eight frames of its rows are one second
/// of them. Named so a test asks for a window in seconds and reads whole
/// frames back.
pub(crate) const STAGE_RATE: u32 = 8;

/// The frames a row of [`stage`] holds: four seconds at [`STAGE_RATE`],
/// longer than any call window the shipped records ask.
pub(crate) const STAGE_FRAMES: usize = STAGE_RATE as usize * 4;

/// The one-shot voices a desk is holding, with the window each was asked
/// for — (name, first frame, the frame it ends at). The row-word tests ask
/// what was started; the call tests ask HOW MUCH of it was started.
pub(crate) fn windows(desk: &Sound) -> Vec<(String, usize, usize)> {
    desk.mixer.as_ref().map_or_else(Vec::new, |mixer| {
        let mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
        mixer
            .voices
            .iter()
            .filter(|voice| !voice.standing)
            .map(|voice| (voice.name.clone(), voice.at, voice.stops_at()))
            .collect()
    })
}

/// A state's row list of `n` rows of 400 ms (exactly 5 ticks each),
/// arming `atc` and writing `loops` — the shapes the lion's own
/// attack states write, without their art.
/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
}
