//! The media a level carries: music and its death cue, the chapter's
//! films, the title, and the sound bank.

use crate::cook::{CookError, decode_text, find_record, payload, read_file, write_bytes};
use crate::manifest::{FILM_GAME_END, FILM_LEVEL_END, Film, MusicTrack, SoundEvent, SoundFormat, TitleCard};
use ll_format::llrs::Container;
use ll_format::{des, is, modmusic, pcx, wav};
use std::collections::BTreeSet;
use std::path::Path;

use super::CookOptions;
use super::locate::{disc_paths, fmt_err};
use super::pixels::{bake_rgba, write_png};

/// The module the level's `muzyka=` names, copied VERBATIM into the
/// bundle — the same law every shipped sound obeys: what plays it is
/// the game, and a `.MOD` is a program, not a baked asset. What the
/// game's module player (`ll_format::modmusic`) will make of it is not
/// decided here; the bytes are carried exactly as the archive holds
/// them, and the parse below only says so out loud at bake time.
pub(super) fn bake_music(
    level_dir: &Path,
    sound_c: Option<&Container<'_>>,
    level: &str,
    name: &str,
) -> Result<Option<MusicTrack>, CookError> {
    let stored = name.to_lowercase();
    bake_music_as(level_dir, sound_c, level, name, &stored)
}

/// The same copy, under a name the GAME asks by rather than the
/// archive's own — which is what the death tune needs (see
/// [`death_tune`]): no descriptor names it, so the bundle carries it by
/// its role.
pub(super) fn bake_music_as(
    level_dir: &Path,
    sound_c: Option<&Container<'_>>,
    level: &str,
    name: &str,
    stored: &str,
) -> Result<Option<MusicTrack>, CookError> {
    let Some(sounds) = sound_c else {
        log::warn!("{level} names music {name} but no SOUND archive was given: no music");
        return Ok(None);
    };
    let Some(slot) = sounds.find(name) else {
        log::warn!("{level} names music {name}; the SOUND archive has no such record");
        return Ok(None);
    };
    let bytes = payload(sounds, slot)?;
    match modmusic::Module::parse(bytes) {
        Ok(module) => log::info!(
            "{level} music: {name} — {} channels, {} positions, {} pattern slots",
            module.channels,
            module.positions.len(),
            module.patterns
        ),
        Err(cause) => log::warn!("{level} music: {name} is not a readable module ({cause})"),
    }
    let music_dir = level_dir.join("music");
    std::fs::create_dir_all(&music_dir)
        .map_err(|cause| CookError::Io { path: music_dir.display().to_string(), source: cause })?;
    write_bytes(&music_dir.join(stored), bytes)?;
    Ok(Some(MusicTrack { name: stored.to_string(), file: format!("music/{stored}") }))
}

/// The tune a chapter plays when a life is lost. NOTHING in the level
/// data names it: no `.DES` key carries it, and the lion's `A_DEAD`
/// writes no `sample=` in ANY shipped level — while every animal's
/// `A_DEAD` does. What identifies it is the archive's own gap: beside
/// the tunes levels DO name with `muzyka=` sit ones NO level names, and
/// they are one per chapter — `SADESDEA`, `TUNGADEA`, `KARADE`,
/// `LONADE`, `KADMDEAD`, `K2DEAD`, `ENA2ED`, and RAN's own `RAN1`,
/// the record that gap leaves over once the two screen tunes and the
/// chapter-less common tune are set aside. The census that says so, and
/// what the user's word asked, is where the table lives.
///
/// The death tune of this level, chosen by the law file (`bake_laws`),
/// copied verbatim into `music/death.mod`. The law's own history — the
/// chapter tunes, what the user heard — is documented there too.
pub(super) fn bake_death_music(
    level_dir: &Path,
    sound_c: Option<&Container<'_>>,
    level: &str,
    laws: &crate::bake_laws::BakeLaws,
) -> Result<Option<MusicTrack>, CookError> {
    let tune = laws.tune_for(level);
    bake_music_as(level_dir, sound_c, level, tune, "death.mod")
}

/// The cutscene films that frame this level, copied VERBATIM into the
/// bundle — the same law as every sound and the music module: what
/// plays a film is the game (`ll_format::is` + its own player), and
/// the parse below only says out loud at bake time what the game will
/// be asked to play.
///
/// WHICH films and WHEN is not a record: nothing in the data names or
/// orders a film. It is the shipped game's own naming read honestly —
/// the film carrying a level's own name (`ZARIA1.DES` ↔ `ZARIA1.IS`)
/// is that level's ENDING, its decoded frames being the SEP carrying
/// the lion away over the jungle — and the user's asked scope of
/// 2026-11-30: a level ends with that flight (`KONIEC` ends the GAME,
/// which this build does not reach). A first pass put the named film
/// at the level's start; the user's eye at the original corrected it
/// (the start is the green title card — see [`bake_title`]). A film
/// no tree carries is a warning, not a failure: the level still cooks,
/// and the game frames it with nothing.
pub(super) fn bake_films(level_dir: &Path, opts: &CookOptions<'_>, chapter: &str) -> Result<Vec<Film>, CookError> {
    let wanted = [(FILM_LEVEL_END, chapter.to_owned()), (FILM_GAME_END, "KONIEC".to_owned())];
    let films_dir = level_dir.join("films");
    let mut out = Vec::new();
    for (role, stem) in wanted {
        let upper = format!("{}.IS", stem.to_ascii_uppercase());
        let mut candidates = vec![opts.data.join(&upper)];
        candidates.extend(disc_paths(opts, &[&format!("LEO/{upper}"), &format!("LEO_HDD/{upper}")]));
        let Some(path) = candidates.iter().find(|plane| plane.exists()) else {
            log::warn!("{} carries no film {upper}: the game frames it with nothing", opts.level);
            continue;
        };
        let bytes = read_file(path)?;
        match is::Stream::parse(&bytes).and_then(|stream| stream.decode()) {
            Ok(film) => {
                let holds: u64 = film.frames.iter().map(|plane| u64::from(plane.hold)).sum();
                log::info!(
                    "{upper}: {} presented frames over {} s of audio clock, {} channels",
                    film.frames.len(),
                    holds as f64 / 70.0,
                    film.channels,
                );
            }
            Err(cause) => log::warn!("{upper}: not a readable cutscene ({cause})"),
        }
        std::fs::create_dir_all(&films_dir)
            .map_err(|cause| CookError::Io { path: films_dir.display().to_string(), source: cause })?;
        let stored = stem.to_ascii_lowercase();
        write_bytes(&films_dir.join(format!("{stored}.is")), &bytes)?;
        out.push(Film { name: stored.clone(), file: format!("films/{stored}.is"), role: role.to_owned() });
    }
    Ok(out)
}

/// The green title card the original shows before a level begins (the
/// user, 2026-11-30: "at begginig should be green titles with name of
/// level like in orginal"). It is authored, and it is a STILL, not a
/// film: the level's own `ETAPY` block carries it as `<chapter stem>.PCX`
/// — ZARIA.01 carries `ZARIA1.PCX`, "ZARIA I pierwsze kroki" in green
/// on blue, 320×200, the original's whole picture. The cook decodes it
/// like every other `.PCX` (8-bit indexed, its own embedded palette)
/// and writes it to the bundle; the game holds it in front of the
/// window for a short beat before the level speaks. A level that
/// carries no title card is a warning, not a failure — the same law
/// as the films: the level cooks, and the game opens it with nothing.
pub(super) fn bake_title(
    level_dir: &Path,
    opts: &CookOptions<'_>,
    etapy_cd: &Container<'_>,
    etapy_hd: &Container<'_>,
    chapter: &str,
) -> Result<Option<TitleCard>, CookError> {
    let upper = format!("{chapter}.PCX");
    let Ok(found) = find_record(etapy_cd, opts.level, &upper).or_else(|_| find_record(etapy_hd, opts.level, &upper))
    else {
        log::warn!("{} carries no title card {upper}: the game opens it with nothing", opts.level);
        return Ok(None);
    };
    let bytes = payload(etapy_cd, &found).or_else(|_| payload(etapy_hd, &found))?;
    let img = pcx::PcxImage::decode(bytes).map_err(fmt_err(&upper))?;
    // The card is indexed into the game's OWN screen palette, and
    // index 0 is that screen's black — the recovered menu DAC (the
    // reference's `ll_menu_dac.h`: "idx 1 = near-black key", index 0
    // captured as 0x000000) and the original's own title screen both
    // say so (the user's screenshot of it, 2026-11-30: black behind
    // the green name, no blue anywhere). The file's own entry 0 reads
    // pure blue — an authoring key never shown, the blue stands for
    // "the screen behind me". Everything from entry 1 up bakes
    // straight through: the card's greens match that recovered DAC
    // two steps at a time. So bake the key as the black it shows.
    let mut own_pal: Vec<[u8; 3]> = img.palette.as_chunks::<3>().0.to_vec();
    own_pal[0] = [0, 0, 0];
    let rgba = bake_rgba(&img.indices, None, &own_pal);
    let rel = "title/title.png";
    write_png(&level_dir.join(rel), img.width, img.height, &rgba)?;
    log::info!("the title card {upper}: {}x{} cooked to {rel}", img.width, img.height);
    Ok(Some(TitleCard { name: chapter.to_ascii_lowercase(), png: rel.to_owned() }))
}

/// The level's own sound list, resolved to real samples, plus the music
/// track its descriptor names.
///
/// `sample=` names a list file the level's own `ETAPY` block carries
/// (`SAMPLE.DES`; KADMAR.07 writes its variant as `SAMPLE.LST`). Its row
/// order IS the index every authored `sample=N` on a placement addresses —
/// which is how ZARIA.01's `KORONA` placements mean `korona.wav` and its
/// `SURPRISE` boxes mean `surprise.wav`. Each row's second number is the
/// rate to play the file AT, and the samples live in the CD `SOUND`
/// archive under the same name. Every file is copied VERBATIM into the
/// bundle — it is already plain PCM, playable as it stands — and its
/// `fmt ` is read once here, so the engine never has to guess a width or
/// a rate.
///
/// A level that names no list, names one it does not carry, or ships no
/// `SOUND` archive has no sounds: the level is unchanged, not broken.
pub(super) fn bake_sounds(
    level_dir: &Path,
    sound_c: Option<&Container<'_>>,
    etapy_hd: &Container<'_>,
    level: &str,
    level_des: &des::LevelDes,
) -> Result<(Vec<SoundEvent>, Option<MusicTrack>), CookError> {
    let music = match level_des.get("muzyka") {
        Some(name) => bake_music(level_dir, sound_c, level, name)?,
        None => None,
    };
    // `sample=none` is the authored word for "this level has no sounds",
    // the same keyword `belka=none` carries — JUNCTION.DES writes both,
    // lines 12 and 19 — and the law is the one §The pipeline's laws of
    // docs/asset-pipeline.md states: a key whose value is the keyword
    // `none` names no record, so nothing is looked for and nothing is
    // missing to warn about. Only the hub writes it; every level names a
    // real list.
    let Some(list_name) = level_des.get("sample").filter(|name| !name.eq_ignore_ascii_case("none")) else {
        return Ok((Vec::new(), music));
    };
    let Some(sounds) = sound_c else {
        log::warn!("{level} names {list_name} but no SOUND archive was given: no sounds");
        return Ok((Vec::new(), music));
    };
    let Ok(rec) = find_record(etapy_hd, level, list_name) else {
        log::warn!("sample list {list_name} not found for {level}: the level has no sounds");
        return Ok((Vec::new(), music));
    };
    let text = decode_text(payload(etapy_hd, &rec)?);
    let sound_dir = level_dir.join("sounds");
    std::fs::create_dir_all(&sound_dir)
        .map_err(|cause| CookError::Io { path: sound_dir.display().to_string(), source: cause })?;
    let list_label = rec.name.clone().unwrap_or_else(|| "sample list".into());
    let mut out = Vec::new();
    let mut written: BTreeSet<String> = BTreeSet::new();
    for (index, line) in text.lines().map(str::trim).filter(|line| !line.is_empty()).enumerate() {
        let mut fields = line.split(',').map(str::trim);
        let name = fields.next().filter(|field| !field.is_empty());
        let rate = fields.next().filter(|field| !field.is_empty());
        let (Some(name), Some(rate)) = (name, rate) else {
            log::warn!("{level} sample row {index}: {line:?} is not `name,rate`");
            continue;
        };
        let Some(slot) = sounds.find(name) else {
            log::warn!("{list_label} names {name}; the SOUND archive has no such record");
            continue;
        };
        let bytes = payload(sounds, slot)?;
        let wave = match wav::Wave::parse(bytes) {
            Ok(wave) => wave,
            Err(cause) => {
                log::warn!("{name} ({level} sample {index}) is not a readable WAV: {cause}");
                continue;
            }
        };
        let play_rate = match rate.parse::<u32>() {
            Ok(rate_value) if rate_value > 0 => rate_value,
            _ => {
                log::warn!(
                    "{level} asks {name} for an unusable rate {rate:?}: playing its own \
                     {} Hz",
                    wave.format.rate
                );
                wave.format.rate
            }
        };
        // The file is copied verbatim — 8-bit unsigned or 16-bit signed
        // PCM mono is what the game plays — under the lowercase name, the
        // convention every baked path here uses. Two rows MAY name one
        // file at different rates (SADES.06 does exactly that with
        // `strzal1.wav`, at 32 000 and 8 200): the row is the index, not
        // the file, so both events exist and the bytes land on disk once.
        let stored = name.to_lowercase();
        if written.insert(stored.clone()) {
            write_bytes(&sound_dir.join(&stored), bytes)?;
        }
        out.push(SoundEvent {
            // Row order IS the index. A text list of dozens of rows: this
            // count cannot approach u32.
            index: index as u32,
            name: stored.clone(),
            file: format!("sounds/{stored}"),
            play_rate,
            format: SoundFormat { bits: wave.format.bits, channels: wave.format.channels, rate: wave.format.rate },
            // A shipped sound is ≤ 300 kB: its frame count cannot
            // approach u32 either.
            frames: wave.frames() as u32,
            duration_s: wave.duration_seconds(),
        });
    }
    Ok((out, music))
}
