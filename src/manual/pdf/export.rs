//! Makes the manual the aircraft show: a PDF for each, and a file saying which
//! PDF is current. `scripts/publish-manual.ps1` runs this and uploads the
//! result; it isn't part of the site.
//!
//! The EFB can't show a PDF itself: Infinity Manager downloads it, draws the
//! page asked for as a picture, and keeps both under the PDF's id for good.
//! So the id is made from the content, and a changed manual is a new file.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use image::ImageFormat;
use image::imageops::FilterType;
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};
use serde_json::json;

use super::super::load::parse;
use super::super::model::slugify;
use super::super::types::{AircraftName, Manual};
use super::book::{Builder, Request};
use super::font::Face;
use super::layout::{PAGE_WIDTH, WIDTH};

pub const ORIGIN: &str = "https://infinity-simulations.com";

/// How wide the manager draws a page, in pixels. A photo with more than its
/// share of them only makes the download longer, and the manager gives up on
/// one after 30 seconds.
const DRAWN_WIDTH: f32 = 1280.0;
const JPEG_QUALITY: u8 = 75;

pub fn public() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("public")
}

pub fn fonts() -> Result<Vec<Vec<u8>>, String> {
    let dir = public().join("manual-assets/fonts");
    Face::ALL
        .iter()
        .map(|face| read(&dir.join(face.file())))
        .collect()
}

pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes `<aircraft>.json` and the PDF it names to `out`, for every aircraft
/// in the manual. `date` is when it last changed, e.g. "2 December 2026".
pub fn export(id: &str, date: &str, out: &Path) -> Result<(), String> {
    let file = public().join("manual-data").join(format!("{id}.json"));
    let text = String::from_utf8(read(&file)?).map_err(|e| e.to_string())?;
    let manual = parse(&text)?;
    let write = |name: &str, data: &[u8]| {
        std::fs::write(out.join(name), data).map_err(|e| format!("{name}: {e}"))
    };
    let mut builders = Vec::new();
    for &aircraft in manual.aircraft {
        let request = Request {
            dated: "Updated",
            date: date.to_string(),
            ..request(manual, aircraft)
        };
        builders.push((aircraft, builder(request)?));
    }
    let pictures = builders
        .iter()
        .flat_map(|(_, builder)| (0..builder.steps()).flat_map(|step| builder.pictures(step)))
        .collect();
    let pictures = shrink_all(&assets(manual), &pictures)?;
    for (aircraft, mut builder) in builders {
        lay_out(&mut builder, |src| Ok(pictures[src].clone()))?;
        let pdf = builder.finish().concat();
        let slug = slugify(aircraft);
        let version = format!("manual-{slug}-{:016x}", fingerprint(&pdf));
        let about = json!({
            "id": version,
            "aircraft": aircraft,
            "title": manual.title,
            "updated": date,
            "bytes": pdf.len(),
        });
        write(&format!("{version}.pdf"), &pdf)?;
        write(&format!("{slug}.json"), about.to_string().as_bytes())?;
        println!("{aircraft}: {} KB", pdf.len() / 1024);
    }
    Ok(())
}

/// A whole manual for one aircraft, as the site's own button asks for it.
pub fn request(manual: &'static Manual, aircraft: AircraftName) -> Request {
    Request {
        manual,
        aircraft: Some(aircraft),
        chapter: None,
        base: format!("{ORIGIN}/manual/{}", manual.id),
        origin: ORIGIN.to_string(),
        dated: "Downloaded",
        date: "2 December 2026".to_string(),
    }
}

pub fn builder(request: Request) -> Result<Builder, String> {
    Builder::new(request, fonts()?).ok_or_else(|| "no such chapter, or a broken font".to_string())
}

pub fn assets(manual: &Manual) -> PathBuf {
    public().join("manual-assets").join(manual.id)
}

/// Runs every step, with the pictures `load` returns.
pub fn lay_out(
    builder: &mut Builder,
    load: impl Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<(), String> {
    for step in 0..builder.steps() {
        for src in builder.pictures(step) {
            if builder.needs(src) && !builder.add_picture(src, Some(load(src)?)) {
                return Err(format!("{src} can't go in a PDF"));
            }
        }
        builder.run(step);
    }
    Ok(())
}

/// Reads and shrinks the pictures, on every core.
fn shrink_all(
    assets: &Path,
    pictures: &BTreeSet<&'static str>,
) -> Result<HashMap<&'static str, Vec<u8>>, String> {
    let pictures: Vec<_> = pictures.iter().copied().collect();
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let share = pictures.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        let jobs: Vec<_> = pictures
            .chunks(share)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|src| {
                            let small = shrink(read(&assets.join(src))?);
                            Ok((*src, small.map_err(|e| format!("{src}: {e}"))?))
                        })
                        .collect::<Result<Vec<_>, String>>()
                })
            })
            .collect();
        let mut out = HashMap::new();
        for job in jobs {
            out.extend(job.join().map_err(|_| "a picture couldn't be read")??);
        }
        Ok(out)
    })
}

/// A photo at the size the manager draws it, if that makes it smaller.
/// Drawings stay as they are: resizing blurs their lines, which takes more
/// room than it saves.
fn shrink(data: Vec<u8>) -> Result<Vec<u8>, String> {
    if image::guess_format(&data).map_err(|e| e.to_string())? != ImageFormat::Jpeg {
        return Ok(data);
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a page is about a thousand pixels wide"
    )]
    let widest = (DRAWN_WIDTH * WIDTH / PAGE_WIDTH) as u32;
    let mut photo = image::load_from_memory(&data).map_err(|e| e.to_string())?;
    if photo.width() > widest {
        photo = photo.resize(widest, u32::MAX, FilterType::CatmullRom);
    }
    let photo = photo.into_rgb8();
    let side = |pixels: u32| u16::try_from(pixels).map_err(|e| e.to_string());
    let (width, height) = (side(photo.width())?, side(photo.height())?);
    let mut small = Vec::new();
    let mut encoder = Encoder::new(&mut small, JPEG_QUALITY);
    encoder.set_sampling_factor(SamplingFactor::F_2_2);
    encoder.set_optimized_huffman_tables(true);
    encoder
        .encode(photo.as_raw(), width, height, ColorType::Rgb)
        .map_err(|e| e.to_string())?;
    Ok(if small.len() < data.len() {
        small
    } else {
        data
    })
}

/// FNV-1a. Only has to differ when the file does.
fn fingerprint(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
