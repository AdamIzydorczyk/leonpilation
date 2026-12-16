//! Sound: the level's own samples, played at the rates it asked for.
//!
//! What the level authored is a list (`manifest.sounds`, cooked from its
//! own `SAMPLE.DES`) of named rows, each with the rate to play the file
//! AT, and five of its placements point at a row by index
//! (`PlacedObject::sound`). This module turns that into sound: it reads
//! the cooked files (plain PCM mono, decoded by [`ll_format::wav`]),
//! resamples each one ONCE, at load, so the device plays it at the rate
//! the level asked for, and mixes the few voices that are playing into
//! the device's own buffer.
//!
//! The resampling is the part the data cares about. A row asking 16 400
//! Hz for a file recorded at 22 050 Hz is not a hint: it is a pitch and
//! a length change, and the bank was recorded for those numbers — of 269
//! files exactly ONE is at 16 400. So `play_rate` is applied here and
//! nowhere else:
//!
//! ```text
//! output[k] = input(k · play_rate / device_rate)      ENGINE LAW
//! ```
//!
//! which is the ordinary A→B resample with A relabelled to the asked
//! rate: the result holds `frames · device_rate / play_rate` samples, so
//! it lasts `frames / play_rate` seconds — shorter and higher than the
//! file's own length whenever the level asked for a higher rate
//! (`resample`'s test measures exactly that, on a tone). Linear
//! interpolation, because every rate this level asks for is BELOW this
//! machine's device rate (16 400 < 44 100): the conversion only ever
//! interpolates and never folds anything back, so there is nothing to
//! filter away.
//!
//! The device is optional on purpose. Every scenario in this repo is run
//! from the shell, on machines that may have no sound card, and a level
//! that cannot be heard is still the same level: with no device, or with
//! `--mute`, this is a quiet object and the simulation never notices.
//!
//! The mixing runs on the device's own thread, behind one lock: the
//! callback reads buffers that were prepared at load and allocates
//! nothing. The worst it can do is start a voice a few milliseconds late,
//! and nothing in the world is asked about it — sound is an output of the
//! simulation, never an input to it.
//!
//! The tune has one switch ([`Game::toggle_music`], moved here
//! 2026-12-01): the window's key loop routes it here, and it answers the
//! mixer and `music_on` only — never the simulation, exactly as
//! above.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ll_format::manifest::{Manifest, MusicTrack, SoundEvent};
use ll_format::{is, modmusic, wav};

use crate::state::Game;

/// What every mixed sample is multiplied by. The bank's peaks sit at full
/// scale, so two of them landing together would clip: this is the
/// head-room that keeps a pair of them clean. ENGINE LAW — no volume is
/// authored anywhere in the shipped data. This is the DEFAULT; a launch
/// may ask another master through the config file's `audio` section
/// (`config`), which is a player's speaker choice, not a level's word.
pub(crate) const MASTER: f32 = 0.55;

/// Concurrent voices before the oldest gives way. A level this small
/// never gets near it; it is the bound that keeps a pile of overlapping
/// sounds from filling the mix. DEFAULT — the config's `audio.voices`
/// may raise the mixer's own bound.
pub(crate) const MAX_VOICES: usize = 12;

/// How many copies of one CALL — an animal's own row-word — may sound at
/// once (the next word about the same sky, 2026-12-10: the flock's call
/// "sounds like looped"; asked what should replace it, the user chose
/// individual birds, and named the density "Sparingly" — overlapping calls
/// are the flock's texture, the seamless single wall is what was refused).
/// The cap is on [`Sound::play_row_word_voice`] — the class of record that
/// asks its call at the rows of a running state. A call the engine catches at a
/// BLOW is asked through [`Sound::hold_row_word_window`] and is never capped:
/// the fourth word about the same sky (2026-12-10: "if other bird attack
/// meantime continue bird sound") made that call one voice the flock carries on,
/// and copies of it do not overlap to be counted. A PLACED chain's word keeps
/// the one-voice law, and standing sounds their own.
pub(crate) const ANIMAL_CALL_VOICES: f32 = 2.0;

/// A standing sound is heard FULL within this many px of the water (or
/// whatever made it), and not at all past this many. ENGINE LAW, and the
/// most invented number in this engine: nothing in the shipped data — no
/// level, object or sample row — states a distance or a volume, so the
/// reach of a sound is the engine'desk. Both numbers are read off this
/// level's own geometry: its three waterfall columns are placed at x =
/// 1 076, 1 174 and 1 274 — 200 px apart, each 50 px of water — so "full"
/// is the width of one column plus a stride and "gone" is well inside the
/// gap to the next. The lion's authored start (50,640) is a thousand px
/// along x from the nearest of them, and from there the falls are not
/// heard at all; walking down to the pool is a rise, not a switch.
pub(crate) const HEARD_AT: f32 = 150.0;
pub(crate) const HEARD_PAST: f32 = 450.0;

/// What a standing sound is worth at `distance` px from the thing making
/// it: full within `HEARD_AT`, silence past `HEARD_PAST`, a straight line
/// between them so walking past the falls is a walk and not a switch.
/// The caller asks once per physics tick — 8.3 ms — which is a fade for
/// anything that moves and a cut for anything that teleports, and a cut is
/// what a teleport is.
pub fn carry(distance: f32, props: &crate::tunables::Tunables) -> f32 {
    ((props.heard_past - distance) / (props.heard_past - props.heard_at)).clamp(0.0, 1.0)
}

/// A sample, decoded and resampled to the device: playing it is a
/// straight read, one frame per device frame.
type Buffer = Arc<[f32]>;

/// One sound playing now.
struct Voice {
    /// The row's own name. A one-shot never needs it; a STANDING voice is
    /// found again by it when the level says the thing has stopped.
    name: String,
    data: Buffer,
    /// 1 or 2. Every shipped sound is mono; only what the engine renders
    /// itself — the level's music module — comes out stereo, because the
    /// original's mix PANS its four voices L,R,R/L (`ll_format::modmusic`)
    /// and throwing that away would be losing authored data.
    channels: usize,
    /// Read position, in device frames.
    at: usize,
    /// Where this voice ENDS, in device frames — `usize::MAX` for every
    /// voice the level asks whole. Only an animal's call sets it: the record
    /// gives a flock one long chorus (RAN.01's `ptactwo.wav`, 10.75 s) and a
    /// bird's attack is 1.23 s of rows plus its own 0.8 s of re-arm, so the
    /// engine plays a WINDOW of the row — from `at` to here — and the sound is
    /// as long as the blow the player sees and no longer (the user, 2026-12-10:
    /// "mayby better sync sounds with animation of attack", then "currently
    /// sounds like long loop after first attack and long silence event when
    /// apperas new attacks", then "bird sound starts at attack and is continued
    /// bit longer after that"). Another bird's bite moves this later — that is
    /// the call being carried on — and the bird that holds it takes it down when
    /// it dies (`Sound::hold_row_word_window`, `Sound::end_row_word`). Every
    /// other animal's call sample in the shipped data is already a short event
    /// (0.2…3.1 s), so this only ever bites the long ones.
    until: usize,
    /// Where a STANDING voice starts again at its end. Zero is the raw
    /// join every standing sound uses — the level authored a length,
    /// not loop points. Only the music sets it: the module renderer
    /// reports the frame its table comes back to, so a song with a
    /// one-time intro repeats only its loop, exactly as the original
    /// player does.
    loop_at: usize,
    /// A standing sound is the level saying a thing RUNS — its waterfall
    /// while the water flows. It never ends on its own: it starts again at
    /// its first frame, and only `stand_off` takes it away.
    standing: bool,
    /// What this voice is worth, 0.0..=1.0 on top of `MASTER`. A one-shot
    /// is 1.0 — it is heard or it is not. A standing voice is the distance
    /// law (`carry`), re-set by `stand` every physics tick, which is why
    /// walking up to the world's sounds at a distance is a rise and not a
    /// switch. The level's music is 1.0: the module's own mixer already
    /// left it the headroom the original's four-voice sum needs.
    gain: f32,
    /// Whether this voice is a TUNE — the level's music or a deflation's —
    /// rather than one of the world's sounds. That is the split the OPCJE
    /// screen's two sliders answer to (asked 2026-12-02: "audio isnt
    /// on/off there are sliders to change volume"); it is what
    /// `Mixer::{music_gain, effects_gain}` are applied by.
    music: bool,
}

impl Voice {
    /// How many device frames the buffer holds.
    fn frames(&self) -> usize {
        self.data.len() / self.channels.max(1)
    }

    /// The frame this voice is heard up to — its window's end, or its last
    /// frame when nothing was asked over it (`until`).
    fn stops_at(&self) -> usize {
        self.frames().min(self.until)
    }
}

/// The mixer state the device callback owns.
struct Mixer {
    voices: Vec<Voice>,
    /// Frames of the device's interleaved buffer. A mono voice's sample
    /// reaches every one of them; a stereo voice (the level's music, and
    /// only it) maps its two channels onto the first two, and a device
    /// beyond stereo repeats the pair.
    channels: usize,
    /// WHO owns the speakers alone, when one thing owns them: the name of
    /// that thing's voice, or `None` for the level itself. Set when a
    /// deflation starts ([`Sound::play_death_music`]), cleared when it
    /// ends ([`Sound::stop_death_music`]).
    solo: Option<String>,
    /// The launch's master gain and voice bound (`config::Audio`);
    /// `Mixer::new` starts both at the module's defaults.
    master: f32,
    max_voices: usize,
    /// The two volume sliders of the OPCJE screen: one multiplier for
    /// tunes, one for the world's sounds, 0.0..=1.0 on top of `master`.
    /// Kept HERE, on the mixer the device reads, so a slider moved while
    /// a tune is playing is heard on the tune that is playing — not only
    /// on the next one started (asked 2026-12-02: "audio isnt on/off
    /// there are sliders to change volume"). `Sound::set_gains` answers
    /// the game's ask; both start at 1.0, which is what every run was
    /// before the screen had sliders.
    music_gain: f32,
    effects_gain: f32,
}

impl Mixer {
    /// A mixer for a device of `channels` channels, at the shipped
    /// defaults; `Sound::open` hands it the launch's audio instead.
    fn new(channels: usize) -> Self {
        Self {
            voices: Vec::new(),
            channels,
            solo: None,
            master: MASTER,
            max_voices: MAX_VOICES,
            music_gain: 1.0,
            effects_gain: 1.0,
        }
    }
}

/// Whether a voice named `name` may go on the speakers now. While one
/// thing owns them alone, every other ask is silence: the level keeps
/// stating its states — water flowing, a tune running — and the answer
/// to a statement that is not the owner's is silence, not an error,
/// exactly as with a row the level's list does not have.
fn owns(mixer: &Mixer, name: &str) -> bool {
    mixer.solo.as_ref().is_none_or(|owner| owner == name)
}

impl Mixer {
    /// Fills one device callback's worth of frames from every live voice,
    /// in whatever sample format the device asked for, and drops the
    /// voices that finished. `out` is interleaved: `channels` samples per
    /// frame.
    fn fill<T>(&mut self, out: &mut [T])
    where
        T: cpal::Sample + cpal::FromSample<f32>,
    {
        self.voices.retain(|voice| voice.standing || voice.at < voice.stops_at());
        for frame in out.chunks_mut(self.channels.max(1)) {
            // One sum per side of the image. A mono voice's sample joins
            // both, which is the level's sounds heard from one speaker
            // cone; a stereo voice keeps its two apart, which is what
            // the original's four-voice pan means. Sums are converted
            // once per channel, not once per voice, and a sum that
            // reached full scale still converts instead of wrapping.
            let mut sums = [0.0f32; 2];
            for voice in &mut self.voices {
                // A voice's last frame is its last even when the callback
                // outlives it, which is what a real callback does — the
                // device asks for a block of frames and sounds end in the
                // middle of one. Reading past the end panicked the audio
                // thread (measured: a long run died in `cpal_alsa_out`
                // with "index out of bounds: the len is 17382 but the
                // index is 17382"). A standing voice instead starts again:
                // the level authored a LENGTH, not loop points, so the
                // join is the raw one (ENGINE LAW) and a running
                // waterfall is heard as running, not as one clip.
                if voice.at >= voice.stops_at() {
                    if !voice.standing || voice.data.is_empty() {
                        continue;
                    }
                    voice.at = voice.loop_at.min(voice.frames());
                }
                let vg = voice.gain * if voice.music { self.music_gain } else { self.effects_gain };
                for (channel, sum) in sums.iter_mut().enumerate() {
                    // `at` counts DEVICE frames; a stereo buffer holds
                    // `channels` samples of it per frame.
                    let sample_value =
                        if voice.channels == 2 { voice.data[voice.at * 2 + channel] } else { voice.data[voice.at] };
                    *sum += sample_value * vg;
                }
            }
            let sides = frame.len();
            for (slot, channel) in frame.iter_mut().enumerate() {
                // A one-channel device gets the mean of the two sides:
                // the module's pan sends real content to BOTH, and
                // taking only the left would quietly drop the right.
                let side = if sides == 1 { (sums[0] + sums[1]) * 0.5 } else { sums[slot % 2] };
                let mixed = (side * self.master).clamp(-0.999_5, 0.999_5);
                *channel = <T as cpal::Sample>::from_sample(mixed);
            }
            for voice in &mut self.voices {
                voice.at += 1;
            }
        }
    }
}

/// One row of the level's list, decoded and resampled to the device. The
/// row's name travels with it: it is the level's own word for the thing
/// that makes the sound, so it is what a log line can say.
struct Sample {
    name: String,
    data: Buffer,
}

/// WHAT ASKING FOR AN ANIMAL'S CALL DID — the three answers the fight has to
/// know, because the third one is the one that moves the sound's end
/// ([`Sound::hold_row_word_window`], the user's fourth word about the same sky,
/// 2026-12-10: "bird sound starts at attack and is continued bit longer after
/// that; if other bird attack meantime continue bird sound; dead bird, end of
/// sound or continue if meantime appears attack"). A bird that CARRIES a call on
/// is not a new copy: the fight records the carry, because the bird that started
/// a call stops owning it — and a bird that no longer owns the call it started
/// does not end it when it dies.
pub enum CallVoice {
    /// The level's list has no such row: nothing sounds, and no bird owns it.
    Silent,
    /// This bird's bite opened the row's voice, from its own place in the
    /// recording, for as long as its own attack and its own re-arm run.
    Started,
    /// The voice was already sounding and this bird's bite moved its END
    /// later, so the call goes on.
    Carried,
}

/// The level's samples, ready to play. Two ways in: by the row index an
/// authored `sample=` writes, and by the row's NAME — which is how the
/// engine's own events reach the bank, because the rows are named for the
/// thing that makes the sound (`jump.wav` is the jump, `lewglaz.wav` is
/// the lion at the boulder). A level whose list does not carry a name is
/// silent for that event: the bank is the level's, and nothing here
/// invents a row to fall back on.
#[derive(Default)]
pub struct Sound {
    by_index: HashMap<u32, Arc<Sample>>,
    by_name: HashMap<String, Arc<Sample>>,
    /// The level's rendered tune, ready to start and stop — `None` when
    /// the level names no module, the bundle has no bytes, or the
    /// renderer had nothing to say. One whole pass, stereo, resampled
    /// to the device, plus the frame its own table loops at.
    music: Option<Arc<Music>>,
    /// The tune a LOST LIFE plays, rendered the same way and held the
    /// same way — started only by [`Sound::play_death_music`], which is
    /// asked at the first tick of a deflation and answered by the
    /// game's OWN tune, not a row of the level's list
    /// (see `ll_format::manifest::Manifest::death_music`).
    death: Option<Arc<Music>>,
    /// The mixer the device thread reads; `None` is the quiet level.
    mixer: Option<Arc<Mutex<Mixer>>>,
    /// Held so the stream is not dropped: dropping it stops the sound.
    _stream: Option<cpal::Stream>,
    rate: u32,
}

/// The level's tune, rendered once at load: `ll_format::modmusic` has
/// verified its player bit-for-bit against the shipped game's own, so
/// starting a tune is playing a sample this engine made, not running a
/// tracker live.
struct Music {
    name: String,
    data: Buffer,
    /// Interleaved frames × 2 — the module renders stereo, and its
    /// pan is authored.
    channels: usize,
    /// Where the tune comes back to, in device frames; 0 repeats the
    /// whole pass.
    loop_at: usize,
}

impl Sound {
    /// Opens the default output device and loads every sample the level
    /// names. Never fails: no device, or `--mute`, gives a quiet level
    /// and one log line saying so.
    #[must_use]
    /// `audio` is the launch's mix (`config::Audio`): the master
    /// gain and the voice bound. Without it every value sits at the
    /// module's shipped defaults.
    pub fn open(bundle: &Path, manifest: &Manifest, muted: bool, audio: &crate::config::Audio) -> Self {
        let Some((mixer, stream, rate)) = Self::raise(muted, audio, "the level") else {
            return Self::default();
        };
        let by_index = load(bundle, &manifest.sounds, rate);
        let by_name = by_index.values().map(|sample| (sample.name.clone(), Arc::clone(sample))).collect();
        // The level's tune, rendered once here so the device thread only
        // ever plays a sample. Not started: `play_music` starts it, with
        // the level — and the M key stops and starts it again.
        let music = load_music(bundle, manifest.music.as_ref(), rate);
        // And the tune a lost life plays, rendered the same way and held
        // for the same reason. Nothing in the level asks for it: it is
        // asked at a deflation, by `play_death_music`.
        let death = load_music(bundle, manifest.death_music.as_ref(), rate);
        log::info!("sound: {rate} Hz — {} samples ready, played at the rates the level asked for", by_index.len());
        Self { by_index, by_name, music, death, mixer: Some(mixer), _stream: Some(stream), rate }
    }

    /// The mixer the boot chain stands on. A boot movie's sound is
    /// INSIDE its own `.IS` — the `ESC` regions are its PCM, and the
    /// picture counts its blocks off that same audio clock — so the
    /// chain stands on its own mixer to say them: no samples, no tunes,
    /// nothing a level names. The level's mixer takes the speakers when
    /// a level comes; `--mute` or no device, and the chain runs silent.
    /// (Asked 2026-12-02: the logo and intro are NOT silent — the
    /// cutscene reader this engine verified against the shipped game's
    /// own carries their audio; the silence claimed here was wrong and
    /// is retracted.)
    #[must_use]
    pub fn open_screen(muted: bool, audio: &crate::config::Audio) -> Self {
        let Some((mixer, stream, rate)) = Self::raise(muted, audio, "the boot chain") else {
            return Self::default();
        };
        log::info!("sound: {rate} Hz — the boot chain carries its films' own sound");
        Self { mixer: Some(mixer), _stream: Some(stream), rate, ..Self::default() }
    }

    /// The shared opening both constructors use: the default output
    /// device and the mixer it reads. `what` names, in the log, what
    /// runs silent when the device declines. `None` is the quiet case
    /// — muted, no device, no usable configuration, or no start.
    fn raise(muted: bool, audio: &crate::config::Audio, what: &str) -> Option<(Arc<Mutex<Mixer>>, cpal::Stream, u32)> {
        if muted {
            log::info!("sound: --mute — {what} runs silent");
            return None;
        }
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else {
            log::info!("sound: no output device — {what} runs silent");
            return None;
        };
        let name = device
            .description()
            .map(|desc| desc.name().to_owned())
            .unwrap_or_else(|_| "the default output".to_string());
        let config = match device.default_output_config() {
            Ok(config) => config,
            Err(cause) => {
                log::info!("sound: {name} has no usable configuration ({cause}): {what} is silent");
                return None;
            }
        };
        let rate = config.sample_rate();
        let mixer = Arc::new(Mutex::new(Mixer {
            master: audio.master,
            max_voices: audio.voices,
            ..Mixer::new(usize::from(config.channels()).max(1))
        }));
        match start(&device, &config, &mixer) {
            Ok(stream) => {
                if let Err(cause) = stream.play() {
                    log::info!("sound: {name} would not start ({cause}): {what} runs silent");
                    return None;
                }
                Some((mixer, stream, rate))
            }
            Err(cause) => {
                log::info!("sound: {name} would not open ({cause}): {what} runs silent");
                None
            }
        }
    }

    /// Sets the two volume sliders' gains: tunes at `music`, the
    /// world's sounds at `effects`, each 0.0..=1.0 on top of the mix's
    /// master. The OPCJE screen asks for this whenever a bar moves
    /// (asked 2026-12-02: "audio isnt on/off there are sliders to
    /// change volume"); the mixer applies it to every live voice, so a
    /// tune already playing drops and rises with the bar rather than
    /// only from its next start. Silent on a run with no device — the
    /// quiet case `raise` already logged.
    pub fn set_gains(&self, music: f32, effects: f32) {
        let Some(mixer) = &self.mixer else { return };
        let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
        mixer.music_gain = music.clamp(0.0, 1.0);
        mixer.effects_gain = effects.clamp(0.0, 1.0);
    }

    /// Plays one row of the level's list by the index an authored
    /// `sample=` addresses. Nothing happens for an index the level does
    /// not have — the cook already warned about that one.
    pub fn play_index(&self, index: u32) {
        match self.by_index.get(&index) {
            Some(sample) => self.start(sample, false, 1.0, 0),
            None => log::debug!("sound: this level has no sample {index}"),
        }
    }

    /// Starts a row of the level's list by index as a STANDING sound:
    /// it runs on, round again from its first frame, for as long as the
    /// thing that asked it is running. A state that writes `smp_loop 0`
    /// on its rows says exactly this — ZARIA.01 writes it for its
    /// Walkman (`[A_BORRING]`, `metal.wav` looping under the sit).
    /// Re-asking every tick is one voice, not a crowd — the same
    /// standing law as `stand`.
    pub fn stand_index(&self, index: u32, level: f32) {
        let Some(sample) = self.by_index.get(&index) else {
            log::debug!("sound: this level has no sample {index}");
            return;
        };
        let level = level.clamp(0.0, 1.0);
        if let Some(mixer) = &self.mixer {
            // The standing law, same as `stand`: re-asking is a gain
            // update on the one voice, never a second one.
            let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
            if let Some(voice) = mixer.voices.iter_mut().find(|voice| voice.standing && voice.name == sample.name) {
                voice.gain = level;
                return;
            }
        }
        if level > 0.0 {
            self.start(sample, true, level, 0);
        }
    }

    /// Asks a word a PLACED STATE CHAIN wrote on one of its own rows: the
    /// level's volcanoes and their bubbling, its own lightning and its thunder,
    /// its flock and their calling (`combat::ask_the_rows_word`,
    /// `Creature::advance_playback`). One-shot, at full level — these records
    /// write `smpauto`, not `smp_loop`, so they are not standing sounds; the
    /// water IS one and keeps its own path (`stand`).
    ///
    /// ONE VOICE PER SAMPLE, and it is not a number: a word a placed chain asks
    /// is said about a STATE of the level, and a level places the same state
    /// many times. RAN.01 places 52 lightnings at no offset from each other, so
    /// every one of them reaches its bolt on the same tick, and it places its
    /// birds from one record; asked as separate voices the thunder came twice a
    /// second and the birds' own call — 10.7 s of it — started 593 times in the
    /// 175 s of the level's own flight route, which is not weather or a flock,
    /// it is a wall of noise. If the sample is already sounding, this ask adds
    /// nothing to it. That is the same reasoning `stand` and `stand_index`
    /// already state for the level's running sounds ("re-asking is a gain update
    /// on the one voice, never a second one"); the difference is only that these
    /// records end. An EVENT ask — the lion's own states, a crown met, an
    /// animal hit — does not go through here and keeps its one voice per event,
    /// because that is a thing that happened. Neither does an ANIMAL's own
    /// call: that is [`Sound::play_row_word_voice`], and
    /// `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE
    /// says why five birds are not one placed state.
    /// The paragraph above is the law for a word said about a PLACED STATE.
    pub fn play_row_word(&self, index: u32) {
        // Named at debug: the census of a level's own list (2026-12-10) was read
        // from a run this way, and any future one is read the same way.
        log::debug!("sound: a state of this level asks row {index} of its list");
        let Some(sample) = self.by_index.get(&index) else {
            log::debug!("sound: this level has no sample {index}");
            return;
        };
        if let Some(mixer) = &self.mixer {
            let guard = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
            if guard.voices.iter().any(|voice| !voice.standing && voice.name == sample.name) {
                return;
            }
        }
        self.start(sample, false, 1.0, 0);
    }

    /// AN ANIMAL'S CALL IS ITS OWN VOICE (the next word about the same sky,
    /// 2026-12-10: "currently sounds of birds sounds like looped"). The
    /// one-voice filter
    /// above fits a word said ABOUT A PLACED STATE — 52 lightnings are one
    /// thunder — but an animal is an individual, and a flock of them calling
    /// through that one filter was one seamless recording: the bird call is
    /// 10.7 s, its row asks it every 2.45 s, and some bird always re-asked
    /// the moment the sample ended. So this path starts the ask as its own
    /// voice, up to `voices` copies of the sample sounding at once; WHEN each
    /// animal asks is its own drawn gap (`Creature::called_now`). Answers
    /// whether the voice started: an animal the cap refused stays ready and
    /// asks again at its next row, which is what hands a freed voice to
    /// another bird rather than queueing one. Named at debug for the same
    /// reason as the ask above — the census of a level's call is read from
    /// a run this way.
    pub fn play_row_word_voice(&self, index: u32, voices: usize) -> bool {
        let Some(sample) = self.by_index.get(&index) else {
            log::debug!("sound: this level has no sample {index}");
            return false;
        };
        if let Some(mixer) = &self.mixer {
            let guard = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
            let sounding = guard.voices.iter().filter(|voice| !voice.standing && voice.name == sample.name).count();
            if sounding >= voices {
                log::debug!("sound: the call of row {index} already sounds {sounding} times — this animal stays quiet");
                return false;
            }
        }
        log::debug!("sound: an animal starts its own copy of row {index} of its list");
        self.start(sample, false, 1.0, 0);
        true
    }

    /// THE FLOCK HOLDS ITS CALL: A BITE OPENS THE ROW'S VOICE, AND THE NEXT
    /// BITE CARRIES IT ON (the fourth word about the same sky, 2026-12-10:
    /// "1. bird sound starts at attack and is continued bit longer after that
    /// 2. if other bird attack meantime continue bird sound 3. dead bird, end
    /// of sound or continue if meantime appears attack"). The row of the level's
    /// list is played as a WINDOW of it — `from_seconds..until_seconds` of its
    /// own length, which is the bird's own attack rows and the re-arm interval
    /// after them (`Creature::call_window`): the sound starts with the animation
    /// the player sees and goes on past it, for as long as that bird could
    /// strike again. RAN.01's flock is given ONE 10.75 s chorus for its whole
    /// level while a bird's blow is 1.23 s of rows, and the whole flock meeting
    /// runs 13.0 s; asked whole, that sound outlives the event it belongs to and
    /// reads as a bed — the "long loop" of the word before this one. Every other
    /// animal's call sample in the staged data is already a short event (kara-07's
    /// frog 0.35 s, zaria-02's crocodile 0.2 s, kadmar-07's cobra 0.85 s,
    /// tunga2-12's gorilla 1.86 s, ena-03's gull 3.08 s) and a row shorter than
    /// the window is played whole, so the window bites the one long sample and
    /// stretches nothing.
    ///
    /// A bird that strikes while the call is already sounding does not start a
    /// second copy of it and is not refused: it moves the voice's END to its own,
    /// which is what "continue bird sound" says — the flock calls as one voice
    /// for as long as it keeps attacking, and the voice ends on its own when the
    /// attacking stops. This path therefore has no voice cap (the cap of
    /// [`Sound::play_row_word_voice`] counted copies that could overlap; here none
    /// do, by construction) and no voice that has no frames left to play counts as
    /// sounding: a bite then opens a fresh call from that bird's own place.
    pub fn hold_row_word_window(&self, index: u32, from_seconds: f32, until_seconds: f32) -> CallVoice {
        let Some(sample) = self.by_index.get(&index) else {
            log::debug!("sound: this level has no sample {index}");
            return CallVoice::Silent;
        };
        let (from, until) = self.window_of(sample, from_seconds, until_seconds);
        if let Some(mixer) = &self.mixer {
            let mut guard = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
            let held = guard
                .voices
                .iter_mut()
                .find(|voice| !voice.standing && voice.name == sample.name && voice.stops_at() > voice.at);
            if let Some(voice) = held {
                let was = self.ms_of(voice.stops_at());
                voice.until = voice.until.max(until);
                let now = self.ms_of(voice.stops_at());
                log::debug!(
                    "sound: another bird's bite carries row {index}'s call on — to {now} ms, {} ms further",
                    now.saturating_sub(was)
                );
                return CallVoice::Carried;
            }
        }
        log::debug!(
            "sound: an animal starts its own copy of row {index} of its list — {} ms of it, from {} ms",
            self.ms_of(until - from),
            self.ms_of(from)
        );
        self.start_window(sample, false, 1.0, 0, from, until);
        CallVoice::Started
    }

    /// THE CALL ENDS WITH THE BIRD THAT HOLDS IT (the same word, point 3: "dead
    /// bird, end of sound or continue if meantime appears attack"). Takes down the
    /// live window of a row of the level's list: asked by the fight when the bird
    /// that LAST carried that call stops standing. Whether a death ends a call is
    /// the fight's law — a bird that started a call and had it carried on by
    /// another bird's bite owns it no longer, and its death is silent — so this is
    /// only the taking-down. Cut at the read position, the same hard end every
    /// window has: the row's samples are what the level's list carries, and
    /// nothing here invents a fade. Answers whether anything went.
    pub fn end_row_word(&self, index: u32) -> bool {
        let Some(name) = self.name_of(index) else {
            return false;
        };
        let Some(mixer) = &self.mixer else { return false };
        let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
        let before = mixer.voices.len();
        // A standing sound is never taken down here, and a voice of another row
        // never is: only this row's one-shot call.
        mixer.voices.retain(|voice| voice.standing || voice.name != name);
        if mixer.voices.len() != before {
            log::debug!("sound: the bird that held row {index}'s call is gone — {name} ends with it");
            return true;
        }
        false
    }

    /// Seconds of a row → the device frames of that window, clamped to what the
    /// row holds: a window reaching past the end stops at the end, and a row
    /// shorter than the window is taken whole. Nothing here stretches or invents
    /// audio — the row is what the level's list carries.
    fn window_of(&self, sample: &Sample, from_seconds: f32, until_seconds: f32) -> (usize, usize) {
        let frames = sample.data.len();
        let at = |seconds: f32| -> usize {
            let scaled = f64::from(seconds.max(0.0)) * f64::from(self.rate);
            usize::try_from(scaled.floor() as i64).unwrap_or(0).min(frames)
        };
        let until = at(until_seconds);
        (at(from_seconds).min(until), until)
    }

    /// The name a row of the level's list answers to — so what was
    /// started by index can be taken away by name.
    pub fn name_of(&self, index: u32) -> Option<&str> {
        self.by_index.get(&index).map(|sample| sample.name.as_str())
    }

    /// Plays the row named `name` (`"jump.wav"`, `"au.wav"`, …) — the
    /// LEVEL's own word for the event, which is how a thing this engine
    /// notices reaches a sound: the rows are named for the thing that
    /// makes them, so the event and the file meet by name and nothing is
    /// invented in between. A level whose list does not carry that row
    /// stays silent for it.
    pub fn play(&self, name: &str) {
        match self.by_name.get(name) {
            Some(sample) => self.start(sample, false, 1.0, 0),
            None => log::debug!("sound: {name} is not in this level's list"),
        }
    }

    fn start(&self, sample: &Arc<Sample>, standing: bool, gain: f32, loop_at: usize) {
        self.start_window(sample, standing, gain, loop_at, 0, usize::MAX);
    }

    /// Starts a WINDOW of a sample — the frames `from..until` of it, read from
    /// `from`. `until` beyond the sample's own end is the whole row, which is
    /// what every other ask wants; only an animal's call cuts one, so that the
    /// sound is as long as the blow the player sees ([`Voice::until`],
    /// [`Sound::hold_row_word_window`]).
    fn start_window(&self, sample: &Arc<Sample>, standing: bool, gain: f32, loop_at: usize, from: usize, until: usize) {
        let Some(mixer) = &self.mixer else { return };
        {
            // One thing owns the speakers at a time: while a deflation's
            // tune owns them, every other ask is silence, and the level
            // is full of asks that do not stop coming (see `owns`).
            let guard = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
            if !owns(&guard, &sample.name) {
                return;
            }
        }
        let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
        if mixer.voices.iter().filter(|voice| !voice.standing).count() >= mixer.max_voices {
            // The level's standing sounds are never among the ones dropped
            // to make room: they say what is running, and dropping one
            // would be a lie about the world. If every live voice stands,
            // this new one is what goes.
            match mixer.voices.iter().position(|voice| !voice.standing) {
                Some(index) => mixer.voices.remove(index),
                None => return,
            };
        }
        let frames = sample.data.len().min(until).saturating_sub(from);
        log::debug!(
            "sound: {} plays for {} ms at the asked rate{}",
            sample.name,
            self.ms_of(frames),
            if standing { ", standing" } else { "" }
        );
        mixer.voices.push(Voice {
            name: sample.name.clone(),
            data: Arc::clone(&sample.data),
            at: from,
            until,
            channels: 1,
            loop_at,
            standing,
            gain,
            music: false,
        });
    }

    /// Starts the row this level names for a thing that RUNS — its
    /// `wodospad.wav` (waterfall) while the authored columns of water
    /// stand — at `level` (0.0..=1.0, see `carry`), and leaves it running,
    /// end to end and round again.
    ///
    /// Asking again for a row that already stands only re-sets its level,
    /// and that is the point: the caller states the STATE of the world every
    /// tick (`a fall is flowing, and the water is this far off`) instead of
    /// hunting for the edge where that state began, so the sound can drift
    /// neither out of step with the water nor out of step with the walk.
    pub fn stand(&self, name: &str, level: f32) {
        let Some(mixer) = &self.mixer else { return };
        let level = level.clamp(0.0, 1.0);
        {
            let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
            if let Some(voice) = mixer.voices.iter_mut().find(|voice| voice.standing && voice.name == name) {
                voice.gain = level;
                return;
            }
        }
        if level <= 0.0 {
            // Nothing to hear, and nothing to start: the caller says the
            // water is out of earshot, so this is silence, not a voice at
            // zero that only the log knows about.
            return;
        }
        if let Some(sample) = self.by_name.get(name) {
            self.start(sample, true, level, 0);
        } else {
            log::debug!("sound: {name} is not in this level's list");
        }
    }

    /// Takes a standing row away: the thing that made its sound has
    /// stopped. A row that was never standing is not an error — the world
    /// says what it says every tick.
    pub fn stand_off(&self, name: &str) {
        let Some(mixer) = &self.mixer else { return };
        let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
        let before = mixer.voices.len();
        mixer.voices.retain(|voice| !(voice.standing && voice.name == name));
        if mixer.voices.len() != before {
            // The taking-down of a standing voice, said like its
            // asking is: `stand_index` logs when a song starts, and
            // this says the moment it was taken away.
            log::debug!("sound: {name} stands down");
        }
    }

    /// Takes down every standing voice at once: the end of a level's
    /// playing is the end of everything its world asked to run — its
    /// tune (`stop_music` reaches that one alone), the nearest fall, a
    /// walkman still sitting. Asked 2026-12-03: the walkman's song kept
    /// playing under the main menu after the level's ask screen took the
    /// run out of the level, because the menu edge stopped only the
    /// tune. One-shots are their own business: each ends with its own
    /// buffer.
    pub fn stand_all_off(&self) {
        let Some(mixer) = &self.mixer else { return };
        let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
        let gone: Vec<String> =
            mixer.voices.iter().filter(|voice| voice.standing).map(|voice| voice.name.clone()).collect();
        if gone.is_empty() {
            return;
        }
        mixer.voices.retain(|voice| !voice.standing);
        // Said like the asking is: what stood gets named as it goes.
        log::debug!("sound: what the level had standing goes down with it: {}", gone.join(", "));
    }

    /// Whether this level HAS a tune the M key can mean. A level that
    /// names no module, or whose bytes do not parse, never does.
    #[must_use]
    pub fn has_music(&self) -> bool {
        self.music.is_some()
    }

    /// The level's whole bank and both tunes, stood on a mixer of the
    /// tests' own with no device in sight: the questions about WHICH
    /// voices stand, answerable the same on any machine. This is
    /// `open` without `raise` — same rows, same names, same rates.
    #[cfg(test)]
    pub(crate) fn open_for_tests(bundle: &std::path::Path) -> Self {
        let text =
            std::fs::read_to_string(bundle.join("manifest.ron")).expect("the level's manifest (the test needs it)");
        let manifest: ll_format::manifest::Manifest = ron::from_str(&text).expect("parse manifest.ron");
        let rate = 44_100;
        let by_index = load(bundle, &manifest.sounds, rate);
        let by_name = by_index.values().map(|sample| (sample.name.clone(), Arc::clone(sample))).collect();
        let music = load_music(bundle, manifest.music.as_ref(), rate);
        let death = load_music(bundle, manifest.death_music.as_ref(), rate);
        Self {
            by_index,
            by_name,
            music,
            death,
            mixer: Some(Arc::new(Mutex::new(Mixer::new(rate as usize)))),
            _stream: None,
            rate,
        }
    }

    /// How many voices stand right now: the test asks whether a run
    /// left any of a level's speakers running behind it.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn standing_voices(&self) -> usize {
        self.mixer.as_ref().map_or(0, |mixer| {
            mixer
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .voices
                .iter()
                .filter(|voice| voice.standing)
                .count()
        })
    }

    /// Starts the level's tune and leaves it running, end to its loop
    /// point and round again — this is the level saying the MUSIC runs,
    /// the same standing law as its waterfall, with the loop where the
    /// module's own table comes back rather than at frame 0.
    ///
    /// Asking again while it plays is one tune, not two: the module's
    /// four voices summed twice would clamp.
    pub fn play_music(&self) {
        if let Some(music) = &self.music {
            self.start_music(music, "the level");
        }
    }

    /// The tune a LOST LIFE plays, and the reason the mixer has a
    /// `stand_off` law: a deflation OWNS the speakers. The level's tune
    /// and every standing voice of the world — the waterfall, a
    /// walkman still running — are taken away when it starts, and the
    /// game re-states what should be running when it ends (its tune if
    /// the player has it on, the water from the state every tick).
    /// Nothing new is asked during the deflation, because the level is
    /// waiting through it: its animals and script hold their places and
    /// ask for nothing.
    ///
    /// This tune is not a row of the level's list and no state names it:
    /// see `ll_format::manifest::Manifest::death_music`. A bundle with no
    /// such tune — an older cook, or `--mute` — leaves the deflation as
    /// silent as it was.
    pub fn play_death_music(&self) {
        let Some(death) = &self.death else { return };
        if let Some(mixer) = &self.mixer {
            let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
            // The speakers are handed over: what already stands — the
            // level's tune, the nearest waterfall — stops being read, and
            // the gate below is what keeps it from coming back while the
            // deflation runs.
            mixer.solo = Some(death.name.clone());
            mixer.voices.retain(|voice| !voice.standing);
        }
        self.start_music(death, "a spent life");
    }

    /// How long the tune a lost life plays runs on this device, in
    /// seconds — `None` when the bundle carries no such tune. The game
    /// asks so that its cut does not end in the middle of its own music
    /// (see `stretch_deflation`).
    #[must_use]
    pub fn death_seconds(&self) -> Option<f32> {
        let music = self.death.as_ref()?;
        if self.rate == 0 {
            return None;
        }
        let frames = music.data.len() / music.channels.max(1);
        Some(frames as f32 / self.rate as f32)
    }

    /// Takes the deflation's tune away and hands the speakers back to
    /// the level. Nothing is restored here: what runs again is the
    /// game's statement to make, not the mixer'desk.
    pub fn stop_death_music(&self) {
        let Some(mixer) = &self.mixer else { return };
        let Some(death) = &self.death else { return };
        let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
        mixer.solo = None;
        mixer.voices.retain(|voice| voice.name != death.name);
    }

    /// Puts a tune on the speakers for `who` — one whole pass, back to
    /// its own loop point, and one voice if it is already there. A tune
    /// that is not the owner of the speakers is not put on them at all
    /// (see `owns`).
    fn start_music(&self, music: &Arc<Music>, who: &str) {
        let Some(mixer) = &self.mixer else { return };
        {
            let guard = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
            if !owns(&guard, &music.name) {
                return;
            }
        }
        {
            let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
            if let Some(voice) = mixer.voices.iter_mut().find(|voice| voice.standing && voice.name == music.name) {
                voice.gain = 1.0;
                return;
            }
        }
        let sample_frames = music.data.len() / music.channels;
        let seconds = match usize::try_from(self.rate) {
            Ok(rate) if rate > 0 => sample_frames / rate,
            _ => 0,
        };
        log::info!("sound: {} plays for {seconds} s for {who}, looping at frame {}", music.name, music.loop_at);
        let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
        mixer.voices.push(Voice {
            name: music.name.clone(),
            data: Arc::clone(&music.data),
            at: 0,
            until: usize::MAX,
            channels: music.channels,
            loop_at: music.loop_at,
            standing: true,
            gain: 1.0,
            music: true,
        });
    }

    /// The audio of a cutscene film: the `.IS`'s own PCM — s16 LE at
    /// [`ll_format::is::AUDIO_RATE`], mono or stereo as the file's own
    /// totals say — resampled to the device once at ask time like every
    /// other sound here, then played as one voice that ENDS with its
    /// buffer. The film's clock is this audio (the codec holds frames
    /// in units of its sample blocks), so the voice is the film's
    /// length; `stop_film` is what a skip takes away.
    pub fn play_film(&self, name: &str, pcm: &[u8], channels: usize) {
        let Some(mixer) = &self.mixer else { return };
        let channels = channels.max(1);
        let flat: Vec<f32> = pcm
            .as_chunks::<2>()
            .0
            .iter()
            .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]) as f32 / 32768.0)
            .collect();
        let mut data: Vec<f32> = Vec::with_capacity(flat.len());
        if channels == 1 {
            data = resample(&flat, is::AUDIO_RATE, self.rate);
        } else {
            let (stereo, _) = flat.as_chunks::<2>();
            let left: Vec<f32> = stereo.iter().map(|pair| pair[0]).collect();
            let right: Vec<f32> = stereo.iter().map(|pair| pair[1]).collect();
            let (left, right) =
                (resample(&left, is::AUDIO_RATE, self.rate), resample(&right, is::AUDIO_RATE, self.rate));
            for index in 0..left.len().min(right.len()) {
                data.push(left[index]);
                data.push(right[index]);
            }
        }
        let seconds = data.len() / channels / self.rate.max(1) as usize;
        log::info!("sound: the film {name} plays for {seconds} s");
        mixer.lock().unwrap_or_else(|poison| poison.into_inner()).voices.push(Voice {
            name: format!("film:{name}"),
            data: Arc::from(data.into_boxed_slice()),
            at: 0,
            until: usize::MAX,
            channels,
            loop_at: 0,
            standing: false,
            gain: 1.0,
            music: false,
        });
    }

    /// Takes a film's audio away — the skip. As with the tune, whether
    /// it played is not an error: the key states the STATE.
    pub fn stop_film(&self, name: &str) {
        let Some(mixer) = &self.mixer else { return };
        mixer
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .voices
            .retain(|voice| voice.name != format!("film:{name}"));
    }

    /// Whether a film's own audio voice is on this mixer — the boot
    /// chain's test asks, to be sure a boot film's embedded sound was
    /// started and that taking the screen down stops it. A muted or
    /// device-less run is never playing, which is the same answer.
    #[must_use]
    pub fn film_playing(&self, name: &str) -> bool {
        self.mixer.as_ref().is_some_and(|mixer| {
            mixer
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .voices
                .iter()
                .any(|voice| voice.name == format!("film:{name}"))
        })
    }

    /// Takes the tune away — the M key. Whether it played is not an
    /// error: the key states the STATE, like every other standing ask.
    pub fn stop_music(&self) {
        let Some(mixer) = &self.mixer else { return };
        let Some(music) = &self.music else { return };
        mixer
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .voices
            .retain(|voice| !(voice.standing && voice.name == music.name));
    }

    /// How long a run of sound is on this device: a frame count at the rate
    /// the level asked for, which is NOT the length a file's own header says.
    /// The honesty check behind the log lines, asked of whole samples and of
    /// the windows the animal calls are cut from.
    fn ms_of(&self, frames: usize) -> u32 {
        if self.rate == 0 {
            return 0;
        }
        let ms = u64::try_from(frames).unwrap_or(0) * 1_000 / u64::from(self.rate);
        u32::try_from(ms).unwrap_or(u32::MAX)
    }

    /// How long a row of the level's list runs, in seconds: what a caller
    /// needs in order to ask for a window of it ([`Sound::call_window`]).
    /// `None` for a row this level does not have.
    #[must_use]
    pub fn row_seconds(&self, index: u32) -> Option<f32> {
        let sample = self.by_index.get(&index)?;
        if self.rate == 0 {
            return None;
        }
        Some((f64::from(self.ms_of(sample.data.len())) / 1_000.0) as f32)
    }
}

/// Reads and resamples every row of the level's list. A row whose file is
/// missing, or is a WAV this engine cannot decode, is dropped here with a
/// warning: the level runs without that one sound.
fn load(bundle: &Path, rows: &[SoundEvent], device_rate: u32) -> HashMap<u32, Arc<Sample>> {
    let mut out = HashMap::new();
    for row in rows {
        let Ok(bytes) = std::fs::read(bundle.join(&row.file)) else {
            log::warn!("sound: {} cannot be read", row.file);
            continue;
        };
        let Ok(wave) = wav::Wave::parse(&bytes) else {
            log::warn!("sound: {} is not a playable WAV", row.name);
            continue;
        };
        let Some(samples) = wave.to_f32_samples() else {
            log::warn!(
                "sound: {} is {} bit × {} channel, which this engine does not decode",
                row.name,
                wave.format.bits,
                wave.format.channels
            );
            continue;
        };
        // A row's rate is a sound-card rate, and this engine checks that
        // it reads like one: 0 Hz or 4 MHz would stretch the sample to
        // nothing or to everything. Outside the band an output device
        // carries, the row is played at the rate its own file says it was
        // recorded at, and the level says so.
        let asked = if (8_000..=192_000).contains(&row.play_rate) {
            row.play_rate
        } else {
            log::warn!(
                "sound: {} asks for {} Hz, which no output device carries — played at its \
                 recorded {} Hz",
                row.name,
                row.play_rate,
                row.format.rate
            );
            row.format.rate
        };
        let data: Buffer = Arc::from(resample(&samples, asked, device_rate));
        if data.is_empty() {
            log::warn!("sound: {} holds no samples", row.name);
            continue;
        }
        out.insert(row.index, Arc::new(Sample { name: row.name.clone(), data }));
    }
    out
}

/// Reads and renders the level's tune. A level that names no module,
/// whose bytes are missing, or whose bytes do not parse, gets `None`
/// and a log line — the level runs without music, exactly as it runs
/// without an unreadable sound row. The bytes are the shipped module,
/// copied verbatim into the bundle by the cook; `ll_format::modmusic`
/// renders it once, stereo and at its own rate, and everything after
/// is the same resample every sound gets.
fn load_music(bundle: &Path, track: Option<&MusicTrack>, device_rate: u32) -> Option<Arc<Music>> {
    let track = track?;
    let Ok(bytes) = std::fs::read(bundle.join(&track.file)) else {
        log::warn!("sound: {} cannot be read", track.file);
        return None;
    };
    let Ok(module) = modmusic::Module::parse(&bytes) else {
        log::warn!("sound: {} is not a readable module", track.name);
        return None;
    };
    let song = modmusic::render(&module);
    let frames = song.samples.len() / 2;
    if frames == 0 {
        log::warn!("sound: {} renders to silence", track.name);
        return None;
    }
    // The render is stereo at the module's own rate; its loop seam is
    // a frame of THAT clock. The resample below moves both to the
    // device's, the seam scaled like any other position.
    let mono: Vec<Vec<f32>> = (0..2)
        .map(|channel_index| {
            let one: Vec<f32> = song
                .samples
                .as_chunks::<2>()
                .0
                .iter()
                .map(|frame_index| f32::from(frame_index[channel_index]) / 32768.0)
                .collect();
            resample(&one, modmusic::RATE, device_rate)
        })
        .collect();
    let device_frames = mono[0].len().min(mono[1].len());
    if device_frames == 0 {
        log::warn!("sound: {} renders to silence at {device_rate} Hz", track.name);
        return None;
    }
    let ratio = f64::from(device_rate) / f64::from(modmusic::RATE);
    let loop_at = ((f64::from(u32::try_from(song.loop_frame.min(frames - 1)).unwrap_or(u32::MAX)) * ratio) as usize)
        .min(device_frames - 1);
    let mut data = Vec::with_capacity(device_frames * 2);
    for frame_index in 0..device_frames {
        data.push(mono[0][frame_index]);
        data.push(mono[1][frame_index]);
    }
    log::info!(
        "sound: {} ready — {} channels, {} pattern slots, {} s of music at {device_rate} Hz",
        track.name,
        module.channels,
        module.patterns,
        device_frames / usize::try_from(device_rate).unwrap_or(1),
    );
    Some(Arc::new(Music { name: track.name.clone(), data: Arc::from(data.into_boxed_slice()), channels: 2, loop_at }))
}

/// The resample: the samples relabelled to `asked` Hz, then taken to
/// `device` Hz. One pass at load; the result is read one sample per
/// device frame afterwards, which is why playback carries no rate at all.
fn resample(input: &[f32], asked: u32, device: u32) -> Vec<f32> {
    if input.is_empty() || asked == 0 || device == 0 {
        return Vec::new();
    }
    // The length the asked rate implies and the stride that reads the
    // input at that rate — the module's law. Both in f64: an f32's
    // 24-bit tail would lose the end of a sample this long. `load` keeps
    // `asked` inside the band a device carries, so the length stays a
    // small multiple of the file's own frame count.
    let frames = f64::from(u32::try_from(input.len()).unwrap_or(u32::MAX));
    let ratio = f64::from(asked) / f64::from(device);
    let len = (frames / ratio).ceil() as usize;
    let last = input.len() - 1;
    let mut out = Vec::with_capacity(len);
    // `at` is the read position in INPUT frames: one stride per output
    // frame. Its whole part is the index, its fraction the interpolation.
    let mut at = 0.0f64;
    for _ in 0..len {
        let whole = at.floor();
        // Inside `len` by construction, and `min` keeps the read in the
        // file at the last frame, where the stride steps past its end.
        let index = (whole as usize).min(last);
        let at_index = f64::from(input[index]);
        let at_next = f64::from(input[(index + 1).min(last)]);
        // Interpolated in f64, narrowed once, to what the mixer and the
        // device work in.
        out.push((at_index + (at_next - at_index) * (at - whole)) as f32);
        at += ratio;
    }
    out
}

/// Builds and starts the output stream in whatever sample format the
/// device asks for.
fn start(
    device: &cpal::Device,
    config: &cpal::SupportedStreamConfig,
    mixer: &Arc<Mutex<Mixer>>,
) -> Result<cpal::Stream, cpal::BuildStreamError> {
    macro_rules! sink {
        ($t:ty) => {{
            let mixer = Arc::clone(mixer);
            device.build_output_stream(
                &config.config(),
                move |data: &mut [$t], _| {
                    let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
                    mixer.fill(data);
                },
                |cause| log::warn!("sound: the device dropped a buffer ({cause})"),
                None,
            )
        }};
    }
    match config.sample_format() {
        cpal::SampleFormat::F32 => sink!(f32),
        cpal::SampleFormat::F64 => sink!(f64),
        cpal::SampleFormat::I16 => sink!(i16),
        cpal::SampleFormat::U16 => sink!(u16),
        cpal::SampleFormat::I32 => sink!(i32),
        cpal::SampleFormat::U32 => sink!(u32),
        cpal::SampleFormat::I8 => sink!(i8),
        cpal::SampleFormat::U8 => sink!(u8),
        other => {
            log::info!("sound: the device asks for {other:?}, which this engine does not feed");
            Err(cpal::BuildStreamError::StreamConfigNotSupported)
        }
    }
}

/// The tune's own switch, as a `Game` method (here since 2026-12-01):
/// the key's dispatch stays with the state that owns the window,
/// and the press edge stays there with it; what the switch DOES is
/// the tune's business and lives here. Sound never touches the
/// simulation — this answers only `music_on` and the mixer.
impl Game {
    pub(crate) fn toggle_music(&mut self) {
        self.music_on = !self.music_on;
        if !self.world.sound.has_music() {
            log::info!("music: this level names no tune");
        } else if self.music_on {
            self.world.sound.play_music();
            log::info!("music: the level's tune plays again");
        } else {
            self.world.sound.stop_music();
            log::info!("music: the level's tune is hushed");
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
