use std::path::{Path, PathBuf};

use crate::cook;
use crate::pipeline;
use crate::screens;
use anyhow::{Context, Result};
use clap::Parser;
use ll_format::{des, llrs, mov, pal, pcm, pcx, plt, seq};

#[derive(Parser)]
#[command(name = "ll-cook", version, about = "Lew Leon asset inspector and bundle cooker")]
enum Cli {
    /// Inspect containers and records: list blocks or summarize a decoded record.
    Dump {
        /// Container file (ETAPY, ANIMACJE, LEVELDES, SOUND, ...).
        file: PathBuf,
        /// Nested block key to inspect (e.g. ZARIA.01 or LEW.ZAR).
        #[arg(long)]
        block: Option<String>,
        /// Record name inside the block to decode and summarize.
        #[arg(long)]
        record: Option<String>,
    },
    /// Print the raw payload of a text record (with summaries for binary records).
    Cat {
        /// Container file (LEVELDES, ETAPY, ANIMACJE, ...).
        file: PathBuf,
        /// Block to search first (e.g. ZARIA.01); falls back to searching all blocks.
        #[arg(long)]
        block: Option<String>,
        /// Record name to print.
        record: String,
    },
    /// Cook a level's assets to PNG sheets, WAV audio, and manifest.ron.
    Cook {
        /// Directory holding the original CD containers (ANIMACJE, ETAPY, ...).
        #[arg(long)]
        data: PathBuf,
        /// Repository text records and HD twins vendored under `data/original/`.
        #[arg(long, default_value = "data/original")]
        originals: PathBuf,
        /// Optional original disc tree (`LEO/`, `LEO_HDD/`) for films/media absent from the repo.
        #[arg(long)]
        reference: Option<PathBuf>,
        /// Output directory for the cooked level bundle.
        #[arg(long)]
        out: PathBuf,
        /// Level record to cook (e.g. ZARIA.01, RAN.01, ENA.03).
        #[arg(long, default_value = "ZARIA.01")]
        level: String,
        /// Per-chapter bake laws file (e.g. death tune mappings).
        #[arg(long, default_value = "config/bake_laws.ron")]
        bake_laws: PathBuf,
    },
    /// Cook shared game screens (map art, credits, boot films/tunes) into `screens/manifest.ron`.
    Screens {
        /// Directory holding the original CD containers (ANIMACJE, ETAPY, SOUND, ...).
        #[arg(long)]
        data: PathBuf,
        /// Repository text records and HD twins vendored under `data/original/`.
        #[arg(long, default_value = "data/original")]
        originals: PathBuf,
        /// Optional original disc tree (`LEO/`) for films and sound archive fallback.
        #[arg(long)]
        reference: Option<PathBuf>,
        /// Output directory for the cooked screens bundle.
        #[arg(long)]
        out: PathBuf,
    },
    /// Extract named records (or specific `--slice` fixtures) from a container with manifests.
    Extract {
        /// Container file to read (e.g. LEVELDES).
        #[arg(long)]
        container: PathBuf,
        /// Output root directory for extracted records and manifests.
        #[arg(long, default_value = "data/original")]
        out: PathBuf,
        /// Slice a single fixture as `RECORD=OUT_PATH` or `BLOCK/RECORD=OUT_PATH` (repeatable).
        #[arg(long = "slice", value_name = "RECORD=OUT")]
        slice: Vec<String>,
    },
}

pub fn run() -> i32 {
    let cli = Cli::parse();
    let result = match cli {
        Cli::Dump { file, block, record } => dump(file, block, record),
        Cli::Cat { file, block, record } => cat(file, block.unwrap_or_default(), record),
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
        Err(cause) => {
            eprintln!("error: {cause:#}");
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
        .map_err(|cause| anyhow::anyhow!("{cause:#}"))?;
    println!(
        "cooked {} (layers={} sheets={} screens_art={} unclaimed={} screens={} animations={} objects={} polylines={} regions={} \
         walls={} ceilings={} sounds={})",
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
        summary.ceilings,
        summary.sounds,
    );
    Ok(())
}

/// Cook the game's own screens: the map's art, the credits portraits, the
/// tunes and films that belong to no level (`screens.rs`).
fn screens_cmd(data: &Path, originals: &Path, reference: &Path, out: &Path) -> Result<()> {
    let summary = screens::run(&screens::ScreensOptions { data, originals, reference, out })
        .map_err(|cause| anyhow::anyhow!("{cause:#}"))?;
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
            slices.iter().map(|spec_text| crate::extract::parse_slice_spec(spec_text)).collect::<Result<_>>()?;
        let manifest = crate::extract::extract_slices(container, out, &specs)?;
        let name = crate::extract::container_name(container);
        let source = manifest
            .sources
            .iter()
            .find(|spec_text| spec_text.container == name)
            .ok_or_else(|| anyhow::anyhow!("no source for {name} in the fixture manifest"))?;
        let count = specs.len();
        println!(
            "sliced {count} record{} from {} ({} bytes, sha256 {}) under {}; they are named in {}",
            if count == 1 { "" } else { "s" },
            source.container,
            source.size,
            source.sha256,
            out.display(),
            out.join(crate::extract::FIXTURES_FILE).display(),
        );
        return Ok(());
    }
    let manifest = crate::extract::extract(container, out)?;
    println!(
        "extracted {} records from {} ({} bytes, sha256 {}) to {}",
        manifest.records.len(),
        manifest.container,
        manifest.size,
        manifest.sha256,
        out.display(),
    );
    Ok(())
}

fn cat(file: PathBuf, block: String, record: String) -> Result<()> {
    let bytes = read(&file)?;
    let parsed = llrs::Container::parse(&bytes).context("parsing container")?;
    let slot = cook::find_record(&parsed, &block, &record).map_err(|cause| anyhow::anyhow!("{cause}"))?;
    let payload = cook::payload(&parsed, &slot).map_err(|cause| anyhow::anyhow!("{cause}"))?;
    let text = std::str::from_utf8(payload).context("payload is not valid UTF-8 text")?;
    print!("{text}");
    Ok(())
}

fn hexkey(key: &[u8; 14]) -> String {
    let mut out = String::from("<binary ");
    for byte in key {
        out.push_str(&format!("{byte:02x}"));
    }
    out.push('>');
    out
}

fn dump(file: PathBuf, block: Option<String>, record: Option<String>) -> Result<()> {
    let bytes = read(&file)?;
    let parsed = llrs::Container::parse(&bytes).context("parsing container")?;
    println!(
        "# {} llrs v1 cap={} actual={} data@{:#x}",
        file.display(),
        parsed.capacity(),
        parsed.actual(),
        parsed.data_start()
    );
    for slot in parsed.slots() {
        println!(
            "  id={} off={:#x} size={:#x} {}",
            slot.id,
            slot.data_off,
            slot.size,
            slot.name.clone().unwrap_or_else(|| hexkey(&slot.key))
        );
    }
    if let Some(name) = block {
        let slot = match parsed.find(&name) {
            Some(slot) => slot.clone(),
            None => {
                // Nested leaf tables (LEW.ZAR, …) live one level deeper.
                let mut found = None;
                for top in parsed.slots().iter().filter(|slot| slot.id == 2) {
                    if let Some(entry) = parsed.block_find(top, &name)? {
                        found = Some(entry);
                        break;
                    }
                }
                found.with_context(|| format!("block {name} not found"))?
            }
        };
        for entry in parsed.block(&slot)? {
            if entry.id == 0 {
                continue;
            }
            println!(
                "  block {name}: id={} off={:#x} size={:#x} {}",
                entry.id,
                entry.data_off,
                entry.size,
                entry.name.clone().unwrap_or_else(|| hexkey(&entry.key))
            );
            // Leaf tables nest one level deeper (GRABOBJ -> KIJ…);
            // list those children too so `dump` can probe a class.
            if entry.id == 2 {
                for child in parsed.block(&entry)? {
                    if child.id == 0 {
                        continue;
                    }
                    println!(
                        "    {} {}: id={} off={:#x} size={:#x} {}",
                        name,
                        entry.name.clone().unwrap_or_else(|| hexkey(&entry.key)),
                        child.id,
                        child.data_off,
                        child.size,
                        child.name.clone().unwrap_or_else(|| hexkey(&child.key))
                    );
                }
            }
        }
        if let Some(record_name) = record {
            let entry = parsed
                .block_find(&slot, &record_name)?
                .with_context(|| format!("record {record_name} not in block {name}"))?;
            summarize(&parsed, &entry, &record_name)?;
        }
    }
    Ok(())
}

fn summarize(parsed: &llrs::Container, slot: &llrs::Slot, record_name: &str) -> Result<()> {
    let payload = parsed.payload(slot)?;
    let ext = record_name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "pcx" => {
            let image = pcx::PcxImage::decode(payload).context("decoding pcx")?;
            println!("  pcx: {}x{}, palette tail present", image.width, image.height);
        }
        "pcm" => {
            let layer = pcm::PcmLayer::decode(payload).context("decoding pcm")?;
            let painted = layer.painted.iter().filter(|&&cell| cell != 0).count();
            println!("  pcm: {}x{} tile_h={} painted_px={}", layer.width, layer.height, layer.tile_height, painted);
        }
        "seq" => {
            let blob = seq::SeqBlob::parse(payload).context("decoding seq")?;
            println!("  seq: {} frames", blob.frames().len());
            for (index, frame) in blob.frames().iter().enumerate() {
                println!(
                    "    frame {index}: {}x{} (declared rows {}) anchor={:?} codec={:?} chunks={} margins={}",
                    frame.width,
                    frame.shape_rows.max(0),
                    frame.shape_rows,
                    frame.anchor,
                    frame.codec,
                    frame.chunks.len(),
                    frame.left_margins.is_some(),
                );
            }
        }
        "pal" => {
            let palette = pal::parse(payload).context("decoding pal")?;
            println!("  pal: 256 colors, scaled_from_6bit={}", palette.scaled_from_6bit);
        }
        "plt" => {
            let polyline_table = plt::parse(std::str::from_utf8(payload)?).context("decoding plt")?;
            println!("  plt: {} polylines", polyline_table.polylines.len());
        }
        "mov" => {
            let movement = mov::parse(std::str::from_utf8(payload)?).context("decoding mov")?;
            println!(
                "  mov: {} declared states, {} blocks, {} ignored lines",
                movement.declared.len(),
                movement.states.len(),
                movement.ignored.len()
            );
        }
        "des" => {
            let text = std::str::from_utf8(payload)?;
            if let Ok(descriptor) = des::LevelDes::parse(text) {
                println!("  des: level descriptor, {} keys", descriptor.entries.len());
            } else if let Ok(placements) = des::parse_placement(text) {
                println!("  des: placement file, {} entries", placements.entries.len());
            }
        }
        _ => println!("  record {record_name}: {} bytes (no decoder for this type)", payload.len()),
    }
    Ok(())
}
