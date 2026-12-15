//! Pixels: the level's palette and baked layers, palette to RGBA, PNG
//! writing, and the dominant-ink probes the belt asks for.

use crate::cook::{CookError, decode_text, find_record, payload, read_file};
use crate::manifest::{BakedLayer, Manifest, SizeU32};
use ll_format::llrs::Container;
use ll_format::{des, pal, pcm, pcx, seq};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::CookOptions;
use super::belt::CANONICAL_BELT_FONT;
use super::geometry::parse_scroll;
use super::locate::fmt_err;

pub(super) fn bake_palette(
    etapy_hd: &Container<'_>,
    level: &str,
    level_des: &des::LevelDes,
) -> Result<pal::Palette, CookError> {
    let record = find_record(etapy_hd, level, level_des.get("paleta").unwrap_or(""))?;
    pal::parse(payload(etapy_hd, &record)?).map_err(fmt_err("paleta"))
}

/// Bake every `tlo=` background in list order; z-order follows the list.
/// Returns the `main_back` picture's size: the floor of the world's
/// extent (`the_levels_own_extent`), not the extent itself. Every colour
/// these pictures stand is counted into `backdrop` as they are baked —
/// the same pass, the same bytes — because that census, and no opinion,
/// is what says whether this level's own interface digits would be
/// readable on it (`interface_colour`, `bake_hud`).
#[allow(clippy::too_many_arguments)] // the level's own art roots, its palette, and the two outputs this pass writes
pub(super) fn bake_layers(
    opts: &CookOptions<'_>,
    level_dir: &Path,
    etapy_cd: &Container<'_>,
    etapy_hd: &Container<'_>,
    level_des: &des::LevelDes,
    palette: &pal::Palette,
    backdrop: &mut crate::interface_colour::Backdrop,
    manifest: &mut Manifest,
) -> Result<SizeU32, CookError> {
    let tlo = level_des.get("tlo").unwrap_or("");
    let main_back: usize = level_des.get("main_back").and_then(|value| value.trim().parse().ok()).unwrap_or(0);
    let scroll = parse_scroll(level_des.get("speed").unwrap_or(""));
    let mut world = SizeU32 { width: 0, height: 0 };

    for (layer_number, spec) in tlo.split(',').map(|spec| spec.trim()).filter(|spec| !spec.is_empty()).enumerate() {
        let found = find_record(etapy_cd, opts.level, spec).or_else(|_| find_record(etapy_hd, opts.level, spec))?;
        let bytes = payload(etapy_cd, &found).or_else(|_| payload(etapy_hd, &found))?;

        let stem = spec.rsplit_once('.').map_or(spec, |(spec, _)| spec).to_ascii_lowercase();
        let (width, height, rgba) = match spec.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
            "pcx" => {
                let img = pcx::PcxImage::decode(bytes).map_err(fmt_err(spec))?;
                let own_pal: Vec<[u8; 3]> = img.palette.as_chunks::<3>().0.to_vec();
                (img.width, img.height, bake_rgba(&img.indices, None, &own_pal))
            }
            "pcm" => {
                let layer = pcm::PcmLayer::decode(bytes).map_err(fmt_err(spec))?;
                (layer.width, layer.height, bake_rgba(&layer.indices, Some(&layer.painted), &pal_rgb(palette)))
            }
            other => {
                return Err(CookError::Format {
                    what: spec.to_owned(),
                    message: format!("unknown layer type .{other}"),
                });
            }
        };

        let rel = format!("layers/{stem}.png");
        backdrop.paint_rgba(&rgba);
        write_png(&level_dir.join(&rel), width, height, &rgba)?;
        manifest.layers.push(BakedLayer {
            name: stem,
            depth: layer_number as i32,
            png: rel,
            size: SizeU32 { width: width as u32, height: height as u32 },
            scroll: scroll.get(layer_number).copied().unwrap_or([100, 100]),
        });
        if layer_number == main_back {
            world = SizeU32 { width: width as u32, height: height as u32 };
        }
    }
    if world.width == 0 || world.height == 0 {
        return Err(CookError::Format {
            what: "main_back".into(),
            message: "main backdrop layer missing or empty".into(),
        });
    }
    Ok(world)
}

pub(crate) fn pal_rgb(palette: &pal::Palette) -> Vec<[u8; 3]> {
    palette.rgb.to_vec()
}

pub(crate) fn bake_rgba(indices: &[u8], mask: Option<&[u8]>, palette: &[[u8; 3]]) -> Vec<u8> {
    let mut out = vec![0u8; indices.len() * 4];
    for (pixel_index, &palette_index) in indices.iter().enumerate() {
        if mask.is_some_and(|mask| mask[pixel_index] == 0) {
            continue;
        }
        let [red, green, blue] = palette[palette_index as usize];
        out[pixel_index * 4..pixel_index * 4 + 4].copy_from_slice(&[red, green, blue, 255]);
    }
    out
}

pub(crate) fn write_png(path: &Path, width: usize, height: usize, rgba: &[u8]) -> Result<(), CookError> {
    std::fs::create_dir_all(path.parent().unwrap_or(path))
        .map_err(|cause| CookError::Io { path: path.parent().unwrap_or(path).display().to_string(), source: cause })?;
    image::save_buffer_with_format(
        path,
        rgba,
        width as u32,
        height as u32,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .map_err(|cause| CookError::Image { path: path.display().to_string(), source: cause })
}

/// The colour a belt strip would be drawn in most — what its number READS
/// as, and the only colour the readability question is about (`interface_colour`).
pub(super) fn dominant_ink(rendered: &[seq::RasterFrame], rgb: &[[u8; 3]]) -> Option<[u8; 3]> {
    let mut counts: BTreeMap<[u8; 3], u64> = BTreeMap::new();
    for pane in rendered {
        for (index, &palette_index) in pane.indices.iter().enumerate() {
            if pane.mask.get(index) == Some(&0) {
                continue;
            }
            let Some(&colour) = rgb.get(usize::from(palette_index)) else {
                continue;
            };
            *counts.entry(colour).or_insert(0) += 1;
        }
    }
    counts.into_iter().max_by_key(|(_, count)| *count).map(|(colour, _)| colour)
}

/// The palette the reference block's own interface records are drawn with:
/// `CANONICAL_BELT_FONT`'s descriptor among the level records this
/// repository carries (all thirteen are here — `data/original/des`), and its
/// `paleta=` record read exactly as a level reads its own (`bake_palette`).
/// `None` is the honest hole, and it is only reachable on a tree that lacks
/// those records; the caller says so and leaves the level's own colours.
pub(super) fn canonical_palette(opts: &CookOptions<'_>, etapy_hd: &Container<'_>) -> Option<pal::Palette> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(opts.originals.join("des"))
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("des")))
        .collect();
    files.sort();
    for path in files {
        let Ok(bytes) = read_file(&path) else { continue };
        let Ok(parsed) = des::LevelDes::parse(&decode_text(&bytes)) else { continue };
        if parsed.get("dir").is_some_and(|dir| dir.eq_ignore_ascii_case(CANONICAL_BELT_FONT)) {
            return bake_palette(etapy_hd, CANONICAL_BELT_FONT, &parsed).ok();
        }
    }
    None
}

/// A colour as the log says it, so a reader can put it next to the game's.
pub(super) fn format_rgb(rgb: [u8; 3]) -> String {
    format!("rgb({},{},{})", rgb[0], rgb[1], rgb[2])
}
