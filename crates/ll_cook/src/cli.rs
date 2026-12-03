use std::path::{Path, PathBuf};

use crate::cook;
use crate::pipeline;
use crate::screens;
use anyhow::{Context, Result};
use clap::Parser;
use ll_format::{des, llrs, mov, pal, pcm, pcx, plt, seq};

#[derive(Parser)]
#[command(name = "ll-cook", about = "Lew Leon asset inspector / converter")]
enum Cli {
    /// Inspect containers and records: list blocks, dump record summaries as JSON-ish text.
    Dump {
        /// Container file (ETAPY, ANIMACJE, LEVELDES, SOUND, …).
        file: PathBuf,
        /// Nested block key to inspect (e.g. ZARIA.01 or LEW.ZAR).
        #[arg(long)]
        block: Option<String>,
        /// Record name inside the block to decode and summarize.
        #[arg(long)]
        record: Option<String>,
    },
    /// Print the raw payload of a text record (DES/MOV/PLT/PAL summaries aside).
    Cat {
        /// Container file (LEVELDES, ETAPY, ANIMACJE, …).
        file: PathBuf,
        /// Block to search first (e.g. ZARIA.01); all blocks are searched as fallback.
        #[arg(long, default_value = "")]
        block: String,
        /// Record name to print.
        record: String,
    },
    /// Convert a level's assets to PNG + RON under an output directory.
    Cook {
        /// Directory holding the original CD containers (ANIMACJE, ETAPY, …).
        #[arg(long)]
        data: PathBuf,
        /// This repository's own text layer: the `des/` records and `hd/`
        /// twins vendored under `data/original/` by `extract` (J2a).
        /// Read first; the reference tree answers only what is missing.
        #[arg(long, default_value = "data/original")]
        originals: PathBuf,
        /// The original game's tree (the disc copy: `LEO/`, `LEO_HDD/`),
        /// for what the records above do not carry — the chapter films
        /// before their bundle exists, a level this repo has no record
        /// for — and for re-verifying the records against real media.
        /// Omit it to cook from this repository alone: what is not
        /// carried here is announced, never silently invented.
        #[arg(long)]
        reference: Option<PathBuf>,
        /// Output directory for the cooked bundle.
        #[arg(long)]
        out: PathBuf,
        /// Level to cook (default: ZARIA.01).
        #[arg(long, default_value = "ZARIA.01")]
        level: String,
        /// The cook's law file: authored per-chapter facts its
        /// records never state (the death tune table, `bake_laws`).
        #[arg(long, default_value = "assets_cooked/bake_laws.ron")]
        bake_laws: PathBuf,
    },
    /// Cook the game's own screens — the map's art, the credits portraits,
    /// the tunes and films that belong to no level — into one bundle
    /// (`screens/manifest.ron`). No level, no descriptor: see `screens.rs`.
    Screens {
        /// Directory holding the original CD containers (ANIMACJE, ETAPY, SOUND, …).
        #[arg(long)]
        data: PathBuf,
        /// This repository's own records and HD twins, vendored under
        /// `data/original/` by `extract` — the only place the `.MNU`
        /// screen definitions exist. Read first; the reference tree
        /// answers only what is not carried here.
        #[arg(long, default_value = "data/original")]
        originals: PathBuf,
        /// The original game's tree (`LEO/`), for the films and the sound
        /// archive when `--data` does not hold them. Omit for no disc.
        #[arg(long)]
        reference: Option<PathBuf>,
        /// Output directory for the cooked bundle.
        #[arg(long)]
        out: PathBuf,
    },
    /// Write every named record of a container into its own file, with a
    /// MANIFEST.ron recording the original, its SHA-256, and what each
    /// record is. With `--slice`, write ONE record (or one inside an
    /// index block) instead, for a test fixture, and record it in
    /// FIXTURES.ron with the container, the offset and the length.
    Extract {
        /// The container to read (e.g. the original's LEVELDES).
        #[arg(long)]
        container: PathBuf,
        /// Output root for the records and the manifest.
        #[arg(long, default_value = "data/original")]
        out: PathBuf,
        /// `RECORD=OUT_PATH` — the record's name, or `BLOCK/RECORD` for
        /// one inside an index block, and the file to write it under the
        /// output root. Repeatable. The bytes are the record verbatim;
        /// `FIXTURES.ron` beside them says which container, which offset
        /// and what length, so the file can be re-made and checked
        /// against the original instead of trusted.
        #[arg(long = "slice", value_name = "RECORD=OUT")]
        slice: Vec<String>,
    },
}

pub fn run() -> i32 {
    let cli = Cli::parse();
    let result = match cli {
        Cli::Dump { file, block, record } => dump(file, block, record),
        Cli::Cat { file, block, record } => cat(file, block, record),
        Cli::Cook {
            data,
            originals,
            // No `--reference` means no disc: an empty root, which
            // `pipeline` treats as "the disc's copies are not
            // candidates" rather than as cwd-relative paths.
            reference,
            out,
            level,
            bake_laws,
        } => cook_cmd(
            &data,
            &originals,
            reference.as_deref().unwrap_or(std::path::Path::new("")),
            &out,
            &level,
            &bake_laws,
        ),
        Cli::Extract { container, out, slice } => extract_cmd(&container, &out, &slice),
        Cli::Screens { data, originals, reference, out } => {
            screens_cmd(&data, &originals, reference.as_deref().unwrap_or(std::path::Path::new("")), &out)
        }
    };
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("error: {e:#}");
            1
        }
    }
}

fn read(file: &PathBuf) -> Result<Vec<u8>> {
    std::fs::read(file).with_context(|| format!("reading {}", file.display()))
}

fn cook_cmd(data: &Path, originals: &Path, reference: &Path, out: &Path, level: &str, laws: &Path) -> Result<()> {
    let laws = crate::bake_laws::BakeLaws::load(laws)?;
    let summary = pipeline::run(&pipeline::CookOptions { data, originals, reference, out, level, laws: &laws })
        .map_err(|e| anyhow::anyhow!("{e:#}"))?;
    println!(
        "cooked {} (layers={} sheets={} screens_art={} unclaimed={} screens={} animations={} objects={} polylines={} regions={} \
         walls={} sounds={})",
        summary.dir.display(),
        summary.layers,
        summary.sheets,
        summary.screens_art,
        summary.unclaimed,
        summary.screens,
        summary.animations,
        summary.objects,
        summary.polylines,
        summary.regions,
        summary.walls,
        summary.sounds,
    );
    Ok(())
}

/// Cook the game's own screens: the map's art, the credits portraits, the
/// tunes and films that belong to no level (`screens.rs`).
fn screens_cmd(data: &Path, originals: &Path, reference: &Path, out: &Path) -> Result<()> {
    let summary = screens::run(&screens::ScreensOptions { data, originals, reference, out })
        .map_err(|e| anyhow::anyhow!("{e:#}"))?;
    println!(
        "cooked {} (sheets={} screens={} tunes={} films={} authored={})",
        summary.dir.display(),
        summary.sheets,
        summary.screens,
        summary.tunes,
        summary.films,
        summary.authored,
    );
    Ok(())
}

fn extract_cmd(container: &Path, out: &Path, slices: &[String]) -> Result<()> {
    if !slices.is_empty() {
        let specs: Vec<crate::extract::SliceSpec> =
            slices.iter().map(|s| crate::extract::parse_slice_spec(s)).collect::<Result<_>>()?;
        let m = crate::extract::extract_slices(container, out, &specs)?;
        let name = crate::extract::container_name(container);
        let source = m
            .sources
            .iter()
            .find(|s| s.container == name)
            .ok_or_else(|| anyhow::anyhow!("no source for {name} in the fixture manifest"))?;
        let n = specs.len();
        println!(
            "sliced {n} record{} from {} ({} bytes, sha256 {}) under {}; they are named in {}",
            if n == 1 { "" } else { "s" },
            source.container,
            source.size,
            source.sha256,
            out.display(),
            out.join(crate::extract::FIXTURES_FILE).display(),
        );
        return Ok(());
    }
    let m = crate::extract::extract(container, out)?;
    println!(
        "extracted {} records from {} ({} bytes, sha256 {}) to {}",
        m.records.len(),
        m.container,
        m.size,
        m.sha256,
        out.display(),
    );
    Ok(())
}

fn cat(file: PathBuf, block: String, record: String) -> Result<()> {
    let bytes = read(&file)?;
    let c = llrs::Container::parse(&bytes).context("parsing container")?;
    let slot = cook::find_record(&c, &block, &record).map_err(|e| anyhow::anyhow!("{e}"))?;
    let payload = cook::payload(&c, &slot).map_err(|e| anyhow::anyhow!("{e}"))?;
    let text = std::str::from_utf8(payload).context("payload is not valid UTF-8 text")?;
    print!("{text}");
    Ok(())
}

fn hexkey(key: &[u8; 14]) -> String {
    let mut s = String::from("<binary ");
    for b in key {
        s.push_str(&format!("{b:02x}"));
    }
    s.push('>');
    s
}

fn dump(file: PathBuf, block: Option<String>, record: Option<String>) -> Result<()> {
    let bytes = read(&file)?;
    let c = llrs::Container::parse(&bytes).context("parsing container")?;
    println!("# {} llrs v1 cap={} actual={} data@{:#x}", file.display(), c.capacity(), c.actual(), c.data_start());
    for s in c.slots() {
        println!(
            "  id={} off={:#x} size={:#x} {}",
            s.id,
            s.data_off,
            s.size,
            s.name.clone().unwrap_or_else(|| hexkey(&s.key))
        );
    }
    if let Some(name) = block {
        let slot = match c.find(&name) {
            Some(s) => s.clone(),
            None => {
                // Nested leaf tables (LEW.ZAR, …) live one level deeper.
                let mut found = None;
                for top in c.slots().iter().filter(|s| s.id == 2) {
                    if let Some(rec) = c.block_find(top, &name)? {
                        found = Some(rec);
                        break;
                    }
                }
                found.with_context(|| format!("block {name} not found"))?
            }
        };
        for rec in c.block(&slot)? {
            if rec.id == 0 {
                continue;
            }
            println!(
                "  block {name}: id={} off={:#x} size={:#x} {}",
                rec.id,
                rec.data_off,
                rec.size,
                rec.name.clone().unwrap_or_else(|| hexkey(&rec.key))
            );
            // Leaf tables nest one level deeper (GRABOBJ -> KIJ…);
            // list those children too so `dump` can probe a class.
            if rec.id == 2 {
                for inner in c.block(&rec)? {
                    if inner.id == 0 {
                        continue;
                    }
                    println!(
                        "    {} {}: id={} off={:#x} size={:#x} {}",
                        name,
                        rec.name.clone().unwrap_or_else(|| hexkey(&rec.key)),
                        inner.id,
                        inner.data_off,
                        inner.size,
                        inner.name.clone().unwrap_or_else(|| hexkey(&inner.key))
                    );
                }
            }
        }
        if let Some(rec_name) = record {
            let rec =
                c.block_find(&slot, &rec_name)?.with_context(|| format!("record {rec_name} not in block {name}"))?;
            summarize(&c, &rec, &rec_name)?;
        }
    }
    Ok(())
}

fn summarize(c: &llrs::Container, rec: &llrs::Slot, name: &str) -> Result<()> {
    let payload = c.payload(rec)?;
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "pcx" => {
            let img = pcx::PcxImage::decode(payload).context("decoding pcx")?;
            println!("  pcx: {}x{}, palette tail present", img.width, img.height);
        }
        "pcm" => {
            let layer = pcm::PcmLayer::decode(payload).context("decoding pcm")?;
            let painted = layer.painted.iter().filter(|&&p| p != 0).count();
            println!("  pcm: {}x{} tile_h={} painted_px={}", layer.width, layer.height, layer.tile_height, painted);
        }
        "seq" => {
            let blob = seq::SeqBlob::parse(payload).context("decoding seq")?;
            println!("  seq: {} frames", blob.frames().len());
            for (i, f) in blob.frames().iter().enumerate() {
                println!(
                    "    frame {i}: {}x{} (declared rows {}) anchor={:?} codec={:?} chunks={} margins={}",
                    f.width,
                    f.shape_rows.max(0),
                    f.shape_rows,
                    f.anchor,
                    f.codec,
                    f.chunks.len(),
                    f.left_margins.is_some(),
                );
            }
        }
        "pal" => {
            let p = pal::parse(payload).context("decoding pal")?;
            println!("  pal: 256 colors, scaled_from_6bit={}", p.scaled_from_6bit);
        }
        "plt" => {
            let d = plt::parse(std::str::from_utf8(payload)?).context("decoding plt")?;
            println!("  plt: {} polylines", d.polylines.len());
        }
        "mov" => {
            let m = mov::parse(std::str::from_utf8(payload)?).context("decoding mov")?;
            println!(
                "  mov: {} declared states, {} blocks, {} ignored lines",
                m.declared.len(),
                m.states.len(),
                m.ignored.len()
            );
        }
        "des" => {
            let text = std::str::from_utf8(payload)?;
            if let Ok(d) = des::LevelDes::parse(text) {
                println!("  des: level descriptor, {} keys", d.entries.len());
            } else if let Ok(p) = des::parse_placement(text) {
                println!("  des: placement file, {} entries", p.entries.len());
            }
        }
        _ => println!("  record {name}: {} bytes (no decoder for this type)", payload.len()),
    }
    Ok(())
}
