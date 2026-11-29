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

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ll_cook::manifest::{Manifest, SoundEvent};
use ll_format::wav;

/// What every mixed sample is multiplied by. The bank's peaks sit at full
/// scale, so two of them landing together would clip: this is the
/// head-room that keeps a pair of them clean. ENGINE LAW — no volume is
/// authored anywhere in the shipped data.
const MASTER: f32 = 0.55;

/// Concurrent voices before the oldest gives way. A level this small
/// never gets near it; it is the bound that keeps a pile of overlapping
/// sounds from filling the mix.
const MAX_VOICES: usize = 12;

/// A standing sound is heard FULL within this many px of the water (or
/// whatever made it), and not at all past this many. ENGINE LAW, and the
/// most invented number in this engine: nothing in the shipped data — no
/// level, object or sample row — states a distance or a volume, so the
/// reach of a sound is the engine's. Both numbers are read off this
/// level's own geometry: its three waterfall columns are placed at x =
/// 1 076, 1 174 and 1 274 — 200 px apart, each 50 px of water — so "full"
/// is the width of one column plus a stride and "gone" is well inside the
/// gap to the next. The lion's authored start (50,640) is a thousand px
/// along x from the nearest of them, and from there the falls are not
/// heard at all; walking down to the pool is a rise, not a switch.
const HEARD_AT: f32 = 150.0;
const HEARD_PAST: f32 = 450.0;

/// What a standing sound is worth at `distance` px from the thing making
/// it: full within `HEARD_AT`, silence past `HEARD_PAST`, a straight line
/// between them so walking past the falls is a walk and not a switch.
/// The caller asks once per physics tick — 8.3 ms — which is a fade for
/// anything that moves and a cut for anything that teleports, and a cut is
/// what a teleport is.
pub fn carry(distance: f32) -> f32 {
    ((HEARD_PAST - distance) / (HEARD_PAST - HEARD_AT)).clamp(0.0, 1.0)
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
    /// Read position, in device frames.
    at: usize,
    /// A standing sound is the level saying a thing RUNS — its waterfall
    /// while the water flows. It never ends on its own: it starts again at
    /// its first frame, and only `stand_off` takes it away.
    standing: bool,
    /// What this voice is worth, 0.0..=1.0 on top of `MASTER`. A one-shot
    /// is 1.0 — it is heard or it is not. A standing voice is the distance
    /// law (`carry`), re-set by `stand` every physics tick, which is why
    /// walking up to the falls is a rise and not a switch.
    gain: f32,
}

/// The mixer state the device callback owns.
struct Mixer {
    voices: Vec<Voice>,
    /// Frames of the device's interleaved buffer: the level's samples are
    /// mono, so one sample of the mix is copied to each of them.
    channels: usize,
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
        self.voices.retain(|v| v.standing || v.at < v.data.len());
        for frame in out.chunks_mut(self.channels.max(1)) {
            // Summed in f32 and converted once: the mix is scaled once
            // per frame, not once per channel, and a sum that reached
            // full scale still converts instead of wrapping around it.
            let mut sum = 0.0f32;
            for v in &mut self.voices {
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
                if v.at >= v.data.len() {
                    if !v.standing || v.data.is_empty() {
                        continue;
                    }
                    v.at = 0;
                }
                sum += v.data[v.at] * v.gain;
            }
            let mixed = (sum * MASTER).clamp(-0.999_5, 0.999_5);
            for channel in frame.iter_mut() {
                *channel = <T as cpal::Sample>::from_sample(mixed);
            }
            for v in &mut self.voices {
                v.at += 1;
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
    /// The mixer the device thread reads; `None` is the quiet level.
    mixer: Option<Arc<Mutex<Mixer>>>,
    /// Held so the stream is not dropped: dropping it stops the sound.
    _stream: Option<cpal::Stream>,
    rate: u32,
}

impl Sound {
    /// Opens the default output device and loads every sample the level
    /// names. Never fails: no device, or `--mute`, gives a quiet level
    /// and one log line saying so.
    #[must_use]
    pub fn open(bundle: &Path, manifest: &Manifest, muted: bool) -> Self {
        if muted {
            log::info!("sound: --mute — the level runs silent");
            return Self::default();
        }
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else {
            log::info!("sound: no output device — the level runs silent");
            return Self::default();
        };
        let name = device
            .description()
            .map(|d| d.name().to_owned())
            .unwrap_or_else(|_| "the default output".to_string());
        let config = match device.default_output_config() {
            Ok(c) => c,
            Err(e) => {
                log::info!("sound: {name} has no usable configuration ({e}): the level is silent");
                return Self::default();
            }
        };
        let rate = config.sample_rate();
        let by_index = load(bundle, &manifest.sounds, rate);
        let by_name = by_index
            .values()
            .map(|s| (s.name.clone(), Arc::clone(s)))
            .collect();
        let mixer = Arc::new(Mutex::new(Mixer {
            voices: Vec::new(),
            channels: usize::from(config.channels()).max(1),
        }));
        match start(&device, &config, &mixer) {
            Ok(stream) => {
                if let Err(e) = stream.play() {
                    log::info!("sound: {name} would not start ({e}): the level runs silent");
                    return Self::default();
                }
                log::info!(
                    "sound: {name} at {rate} Hz — {} samples ready, played at the rates the \
                     level asked for",
                    by_index.len()
                );
                Self { by_index, by_name, mixer: Some(mixer), _stream: Some(stream), rate }
            }
            Err(e) => {
                log::info!("sound: {name} would not open ({e}): the level runs silent");
                Self::default()
            }
        }
    }

    /// Plays one row of the level's list by the index an authored
    /// `sample=` addresses. Nothing happens for an index the level does
    /// not have — the cook already warned about that one.
    pub fn play_index(&self, index: u32) {
        match self.by_index.get(&index) {
            Some(sample) => self.start(sample, false, 1.0),
            None => log::debug!("sound: this level has no sample {index}"),
        }
    }

    /// Plays the row named `name` (`"jump.wav"`, `"au.wav"`, …) — the
    /// LEVEL's own word for the event, which is how a thing this engine
    /// notices reaches a sound: the rows are named for the thing that
    /// makes them, so the event and the file meet by name and nothing is
    /// invented in between. A level whose list does not carry that row
    /// stays silent for it.
    pub fn play(&self, name: &str) {
        match self.by_name.get(name) {
            Some(sample) => self.start(sample, false, 1.0),
            None => log::debug!("sound: {name} is not in this level's list"),
        }
    }

    /// Plays the row this level names for `actor` (a class name as the
    /// level wrote it, `PAJAK`) performing `action` (`"at"`, `"de"`).
    ///
    /// This is the level's own naming law, not a table this engine keeps:
    /// rows are named for the thing that makes the sound, and an animal's
    /// row is that animal's name with `at` for its attack and `de` for its
    /// death — ZARIA.01 places `PAJAK` and writes `pajakat` and `pajakde`,
    /// `LISZKA` and writes `liszkat`, `SEP` and `SEP2` and writes `sepat`.
    ///
    /// ENGINE READING, and narrow on purpose: the level abbreviates its own
    /// names — the rhino class it places is `NOSOROG` and its two rows read
    /// `noso` — so a row matches when its word is the class name itself or
    /// a prefix of it at least four letters long, and a class name ending
    /// in a digit is the same animal placed again with its own art (`SEP`,
    /// `SEP2`), so its rows resolve for both. Nothing else matches: the
    /// row called `spider` is not a name any creature here carries, and a
    /// level that has no `sepde` is silent when the scorpion dies.
    pub fn play_action(&self, actor: &str, action: &str) {
        match self.row_for_action(actor, action) {
            Some(name) => self.play(name),
            None => log::debug!("sound: this level names no {action} for {actor}"),
        }
    }

    /// Which row of the list names `actor` doing `action`, by its file
    /// name — the name question `play_action` asks, kept apart from the
    /// mixer so the law can be answered by a test with no sound card.
    fn row_for_action(&self, actor: &str, action: &str) -> Option<&str> {
        let actor = actor.trim_end_matches(char::is_numeric).to_lowercase();
        self.by_name
            .keys()
            .filter(|file| {
                let word = file.strip_suffix(".wav").unwrap_or(file);
                match word.strip_suffix(action) {
                    // A row only counts if what comes before the act is
                    // the animal's own name — whole, or abbreviated the way
                    // the level abbreviates it (at least four letters of it).
                    Some(stem) => stem == actor || (stem.len() >= 4 && actor.starts_with(stem)),
                    None => false,
                }
            })
            // The most specific name wins, so a level carrying both a
            // short form and the whole word is heard in the longer one.
            .max_by_key(|file| file.strip_suffix(".wav").unwrap_or(file).len() - action.len())
            .map(String::as_str)
    }

    fn start(&self, sample: &Arc<Sample>, standing: bool, gain: f32) {
        let Some(mixer) = &self.mixer else { return };
        let mut mixer = mixer.lock().unwrap_or_else(|p| p.into_inner());
        if mixer.voices.iter().filter(|v| !v.standing).count() >= MAX_VOICES {
            // The level's standing sounds are never among the ones dropped
            // to make room: they say what is running, and dropping one
            // would be a lie about the world. If every live voice stands,
            // this new one is what goes.
            match mixer.voices.iter().position(|v| !v.standing) {
                Some(i) => mixer.voices.remove(i),
                None => return,
            };
        }
        log::debug!(
            "sound: {} plays for {} ms at the asked rate{}",
            sample.name,
            self.length_ms(&sample.data),
            if standing { ", standing" } else { "" }
        );
        mixer.voices.push(Voice {
            name: sample.name.clone(),
            data: Arc::clone(&sample.data),
            at: 0,
            standing,
            gain,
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
            let mut mixer = mixer.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(v) = mixer.voices.iter_mut().find(|v| v.standing && v.name == name) {
                v.gain = level;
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
            self.start(sample, true, level);
        } else {
            log::debug!("sound: {name} is not in this level's list");
        }
    }

    /// Takes a standing row away: the thing that made its sound has
    /// stopped. A row that was never standing is not an error — the world
    /// says what it says every tick.
    pub fn stand_off(&self, name: &str) {
        let Some(mixer) = &self.mixer else { return };
        mixer
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .voices
            .retain(|v| !(v.standing && v.name == name));
    }

    /// How long a loaded sample runs on this device: its frame count at
    /// the rate the level asked for, which is NOT the length its own file
    /// header says. The honesty check behind the log line.
    fn length_ms(&self, data: &[f32]) -> u32 {
        if self.rate == 0 {
            return 0;
        }
        let ms = u64::try_from(data.len()).unwrap_or(0) * 1_000 / u64::from(self.rate);
        u32::try_from(ms).unwrap_or(u32::MAX)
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
        let i = (whole as usize).min(last);
        let a = f64::from(input[i]);
        let b = f64::from(input[(i + 1).min(last)]);
        // Interpolated in f64, narrowed once, to what the mixer and the
        // device work in.
        out.push((a + (b - a) * (at - whole)) as f32);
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
                    let mut mixer = mixer.lock().unwrap_or_else(|p| p.into_inner());
                    mixer.fill(data);
                },
                |e| log::warn!("sound: the device dropped a buffer ({e})"),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-shot voice and a standing one: the mixer's own shape, and the
    /// only difference between them is the flag.
    fn shot(data: Buffer) -> Voice {
        Voice { name: "t.wav".to_string(), data, at: 0, standing: false, gain: 1.0 }
    }
    fn standing(data: Buffer) -> Voice {
        Voice { name: "t.wav".to_string(), data, at: 0, standing: true, gain: 1.0 }
    }

    /// A sine at `hz` over `ms` milliseconds, sampled at `rate`.
    fn tone(rate: u32, hz: f64, ms: u32) -> Vec<f32> {
        let n = usize::try_from(rate * ms / 1_000).unwrap();
        let step = (2.0 * std::f64::consts::PI * hz) / f64::from(rate);
        (0..n)
            .map(|k| {
                let k = f64::from(u32::try_from(k).unwrap());
                (step * k).sin() as f32
            })
            .collect()
    }

    /// Cycles per second, counted the only way that needs no FFT: the
    /// zero crossings, across the buffer's own length.
    fn measured_hz(v: &[f32], rate: u32) -> f64 {
        let crossings = f64::from(u32::try_from(v.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count()).unwrap());
        crossings * f64::from(rate) / (2.0 * f64::from(u32::try_from(v.len()).unwrap()))
    }

    /// The asked rate is a PITCH and a LENGTH at once — the second
    /// number on the level's row is not metadata. Measured on a tone, so
    /// the law above is checked against what a listener would hear.
    #[test]
    fn the_asked_rate_changes_the_length_and_the_pitch() {
        let src = tone(8_000, 200.0, 1_000);
        assert!(
            (measured_hz(&src, 8_000) - 200.0).abs() < 1.0,
            "the test's own tone, first"
        );

        // Asked at its own rate onto the same device: nothing to hear.
        let same = resample(&src, 8_000, 8_000);
        assert_eq!(same.len(), src.len(), "a matching rate is the identity");
        assert!((measured_hz(&same, 8_000) - 200.0).abs() < 1.0);
        assert!((same[0] - src[0]).abs() < 1e-3, "and it starts where the file starts");

        // An octave DOWN from the rate it was recorded at: the sound
        // lasts twice as long and the tone is half the frequency.
        let slow = resample(&src, 4_000, 8_000);
        assert_eq!(
            slow.len(),
            src.len() * 2,
            "it lasts frames/asked seconds, not frames/recorded seconds"
        );
        assert!((measured_hz(&slow, 8_000) - 100.0).abs() < 1.0);

        // And UP, which is what every row of ZARIA.01 asks: a file
        // recorded at 8 000 played at 16 000. The frame count is the
        // same — the device rate and the asked rate agree — but the
        // device reads them twice as fast, so the sound is half as long
        // and an octave higher. This is the case the bank was recorded
        // for, and the reason the file's own header rate is not used.
        let up = resample(&src, 16_000, 16_000);
        assert_eq!(up.len(), src.len(), "the asked rate decides the length, not the device");
        assert!((measured_hz(&up, 16_000) - 400.0).abs() < 2.0);

        // The same asked rate onto a different device: the same seconds,
        // in that device's own frame count.
        let other = resample(&src, 16_000, 32_000);
        assert_eq!(other.len(), src.len() * 2, "one device frame per 1/16 000 s, either way");
        assert!((measured_hz(&other, 32_000) - 400.0).abs() < 2.0);

        // Nothing an empty input or a zero rate can turn into a panic.
        assert!(resample(&[], 16_000, 44_100).is_empty());
        assert!(resample(&src, 0, 44_100).is_empty());
        assert!(resample(&src, 16_000, 0).is_empty());
    }

    #[test]
    fn a_voice_is_read_once_per_device_frame_and_dropped_on_the_next_callback() {
        let mut mixer = Mixer { voices: Vec::new(), channels: 1 };
        mixer.voices.push(shot(Arc::from(tone(1_000, 50.0, 1_000))));
        let mut out = vec![0.0f32; 1_000];
        mixer.fill(&mut out);
        assert_eq!(
            mixer.voices[0].at,
            1_000,
            "one frame of the sample per device frame, and no further"
        );
        let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(peak > 0.0 && peak <= MASTER + 1e-3, "one voice peaks at the master gain");
        // Its end is noticed at the NEXT callback: the cost of mixing in
        // the callback itself, and one that no part of the world can see.
        let mut next = vec![0.0f32; 10];
        mixer.fill(&mut next);
        assert!(mixer.voices.is_empty(), "a finished voice is gone, not rewound");
        assert!(next.iter().all(|s| *s == 0.0), "and it leaves silence, not a repeat");
    }

    #[test]
    fn a_voice_that_ends_inside_a_callback_leaves_the_rest_of_it_silent() {
        // The case the first version of `fill` got wrong: a real callback
        // is a block of frames, and sounds end in the middle of one. The
        // audio thread panicked on the frame past the end.
        let mut mixer = Mixer { voices: Vec::new(), channels: 1 };
        mixer.voices.push(shot(Arc::from(vec![0.5f32; 4])));
        let mut out = vec![0.0f32; 10];
        mixer.fill(&mut out);
        assert_eq!(&out[..4], &[0.5 * MASTER; 4], "its four frames play");
        assert!(
            out[4..].iter().all(|s| *s == 0.0),
            "and the callback's remaining six frames hold nothing from it"
        );
        assert_eq!(mixer.voices[0].at, 10, "the read position still walks the callback");
    }

    #[test]
    fn mono_reaches_every_channel_of_a_stereo_device_at_one_gain() {
        let mut mixer = Mixer { voices: Vec::new(), channels: 2 };
        mixer.voices.push(shot(Arc::from(vec![0.5f32; 8])));
        let mut out = vec![0.0f32; 10];
        mixer.fill(&mut out);
        assert_eq!(out[0], out[1], "mono in, both channels out");
        assert!(
            (out[0] - 0.5 * MASTER).abs() < 1e-3,
            "scaled once per frame, not once per channel"
        );
        // Ten samples of a stereo device is five frames: the voice moved
        // five, not ten.
        assert_eq!(mixer.voices[0].at, 5);
    }

    #[test]
    fn voices_add_up_and_never_wrap_past_the_device() {
        let mut mixer = Mixer { voices: Vec::new(), channels: 1 };
        let loud: Buffer = Arc::from(vec![1.0f32; 8]);
        for _ in 0..4 {
            mixer.voices.push(shot(Arc::clone(&loud)));
        }
        let mut out = vec![0.0f32; 8];
        mixer.fill(&mut out);
        assert!(out.iter().all(|s| s.abs() <= 0.999_5), "no wrap into silence or into a click");
        assert!(
            out[0] > 0.99 && out[0] <= 0.999_5,
            "four full-scale voices add up to more than one — and the ceiling, not the \
             sample width, is what stops them"
        );
    }

    /// The same mix into a 16-bit device: in the device's own scale, and
    /// still no wrap.
    #[test]
    fn the_same_mix_reaches_a_16_bit_device_in_its_own_scale() {
        let mut mixer = Mixer { voices: Vec::new(), channels: 1 };
        mixer.voices.push(shot(Arc::from(vec![0.5f32; 4])));
        let mut out = vec![0i16; 4];
        mixer.fill(&mut out);
        let expected = 0.5 * f64::from(MASTER) * f64::from(i16::MAX);
        let got = f64::from(out[0]);
        assert!(
            (got - expected).abs() < expected * 0.02,
            "the device's own scale, not a second gain: {got} against {expected}"
        );
        assert!(out.iter().all(|s| *s > 0), "not silence, not a wrap past the maximum");
    }

    /// The quiet level is a real state, not a missing one: every call the
    /// game makes on it is allowed and does nothing.
    #[test]
    fn a_level_with_no_device_answers_everything_with_silence() {
        let quiet = Sound::default();
        quiet.play_index(18);
        quiet.play_index(999);
        assert!(quiet.by_index.is_empty());
        assert!(quiet.mixer.is_none());
        assert_eq!(quiet.length_ms(&[0.0f32; 441]), 0);
    }

    /// A bank of row NAMES with no device behind it: the level's naming
    /// law is a name question, and answering it must not need a sound card.
    fn bank(names: &[&str]) -> Sound {
        Sound {
            by_name: names
                .iter()
                .map(|n| {
                    // Eight frames of a flat level, so the same bank can
                    // also be asked what gets started and stopped.
                    let s = Sample {
                        name: (*n).to_string(),
                        data: Arc::from(vec![0.5f32; 8]),
                    };
                    ((*n).to_string(), Arc::new(s))
                })
                .collect(),
            ..Sound::default()
        }
    }

    /// The same bank with a mixer behind it: the questions about what
    /// stands and what is taken away.
    fn stage(names: &[&str]) -> Sound {
        let bank = bank(names);
        Sound {
            by_name: bank.by_name,
            mixer: Some(Arc::new(Mutex::new(Mixer { voices: Vec::new(), channels: 1 }))),
            ..Sound::default()
        }
    }

    /// What the level's water is worth at a distance: full at the water,
    /// gone well before the next one, and a line between. ENGINE LAW —
    /// nothing in the shipped data states a volume or a reach.
    #[test]
    fn a_standing_sound_carries_so_far_and_no_farther() {
        assert_eq!(carry(0.0), 1.0, "in the water");
        assert_eq!(carry(HEARD_AT), 1.0, "still the width of one column away");
        assert!((carry((HEARD_AT + HEARD_PAST) / 2.0) - 0.5).abs() < 1e-6, "a walk is a slope");
        assert_eq!(carry(HEARD_PAST), 0.0, "and it is gone, not a hum");
        assert_eq!(carry(5_000.0), 0.0, "the far end of the level is silent");
    }

    /// Asking every tick with the lion walking is a fade, and asking with
    /// him out of earshot starts nothing at all.
    #[test]
    fn a_standing_voice_is_turned_down_as_the_world_moves_away() {
        let s = stage(&["wodospad.wav"]);
        s.stand("wodospad.wav", carry(1_040.0));
        assert!(s.mixer.as_ref().unwrap().lock().unwrap().voices.is_empty(), "the level start");
        s.stand("wodospad.wav", carry(100.0));
        let live = s.mixer.as_ref().unwrap().lock().unwrap();
        assert_eq!(live.voices.len(), 1, "heard when the water is near");
        assert!(live.voices[0].gain > 0.99, "close enough is full");
        drop(live);
        s.stand("wodospad.wav", carry(300.0));
        let live = s.mixer.as_ref().unwrap().lock().unwrap();
        assert_eq!(live.voices.len(), 1, "one voice, whatever the distance");
        assert!((live.voices[0].gain - 0.5).abs() < 1e-6, "half-way is half as loud");
        drop(live);
        let mut out = vec![0.0f32; 4];
        s.mixer.as_ref().unwrap().lock().unwrap().voices.iter().for_each(|_| {});
        let mut mixer = s.mixer.as_ref().unwrap().lock().unwrap();
        mixer.fill(&mut out);
        assert!(out[0] > 0.0 && out[0] < 0.5 * MASTER + 1e-3, "and the mix hears that gain");
    }

    /// The rows that stand are the level saying a thing RUNS. It has a
    /// length, not loop points, so the join is the raw one and the sound
    /// is heard as running rather than as one clip.
    #[test]
    fn a_standing_voice_starts_again_rather_than_ending() {
        let mut mixer = Mixer { voices: Vec::new(), channels: 1 };
        mixer.voices.push(standing(Arc::from(vec![0.5f32; 4])));
        let mut out = vec![0.0f32; 10];
        mixer.fill(&mut out);
        assert!(out.iter().all(|s| *s > 0.0), "the callback never runs out of it");
        assert_eq!(mixer.voices[0].at, 10 % 4, "the read position wrapped, and only the wraps");
        mixer.voices.retain(|v| v.standing || v.at < v.data.len());
        assert_eq!(mixer.voices.len(), 1, "and it is never dropped for being at its end");
    }

    /// The caller asks from the state of the world every tick, so the two
    /// calls have to be idempotent — and the standing sound must not be
    /// dropped to make room for a one-shot.
    #[test]
    fn standing_is_asked_once_and_taken_away_by_name() {
        let s = stage(&["wodospad.wav", "au.wav"]);
        for _ in 0..5 {
            s.stand("wodospad.wav", 1.0);
        }
        let live = s.mixer.as_ref().unwrap().lock().unwrap();
        assert_eq!(live.voices.len(), 1, "asking five times is one sound");
        assert!(live.voices[0].standing, "and it is the standing one");
        drop(live);
        for _ in 0..MAX_VOICES + 3 {
            s.play("au.wav");
        }
        let live = s.mixer.as_ref().unwrap().lock().unwrap();
        assert!(live.voices.iter().any(|v| v.standing), "the water outlives the crowd");
        assert!(
            live.voices.iter().filter(|v| !v.standing).count() <= MAX_VOICES,
            "the one-shots are what gets capped"
        );
        drop(live);
        s.stand_off("wodospad.wav");
        s.stand_off("wodospad.wav");
        assert!(s.mixer.as_ref().unwrap().lock().unwrap().voices.iter().all(|v| !v.standing));
    }

    /// A bank answers every name question even when it is the silent kind,
    /// and a row the level does not have is never invented.
    #[test]
    fn a_quiet_level_still_refuses_a_row_it_does_not_have() {
        let s = bank(&["pajakat.wav"]);
        s.stand("wodospad.wav", 1.0);
        s.stand_off("wodospad.wav");
        assert!(s.mixer.is_none(), "no device, no voice, no change");
    }

    #[test]
    fn an_animal_is_found_by_the_name_the_level_calls_it() {
        let s = bank(&[
            "pajakat.wav",
            "pajakde.wav",
            "sepat.wav",
            "nosoat.wav",
            "nosode.wav",
            "liszkat.wav",
            "spider.wav",
            "lewglaz.wav",
            "jump.wav",
        ]);
        assert_eq!(s.row_for_action("PAJAK", "at"), Some("pajakat.wav"));
        assert_eq!(s.row_for_action("PAJAK", "de"), Some("pajakde.wav"));
        assert_eq!(s.row_for_action("LISZKA", "at"), Some("liszkat.wav"));
        assert_eq!(
            s.row_for_action("NOSOROG", "at"),
            Some("nosoat.wav"),
            "the level shortens its own rhino to `noso`, and so it is found"
        );
        assert_eq!(s.row_for_action("NOSOROG", "de"), Some("nosode.wav"));
        assert_eq!(
            s.row_for_action("SEP2", "at"),
            Some("sepat.wav"),
            "SEP2 is the same animal placed again, with its own art"
        );
        assert_eq!(s.row_for_action("SEP", "de"), None, "no death row: it dies silent");
        assert_eq!(s.row_for_action("PTAK", "at"), None, "a bird this level does not name");
        assert_eq!(s.row_for_action("SPIDER", "at"), None, "`spider` is not a class name here");
        assert_eq!(s.row_for_action("LEW", "at"), None, "`lewglaz` is a pair, not a lion's attack");
        assert_eq!(s.row_for_action("PAJAK", "zz"), None, "an act the level never wrote");
    }

    #[test]
    fn a_level_naming_an_animal_whole_is_heard_in_the_longer_name() {
        let s = bank(&["nosoat.wav", "nosorogat.wav"]);
        assert_eq!(
            s.row_for_action("NOSOROG", "at"),
            Some("nosorogat.wav"),
            "both would match; the whole word is the more specific one"
        );
    }
}
