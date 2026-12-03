//! Pictures as PDF keeps them. A JPEG goes in as it is, and so does a PNG's
//! compressed data, since PDF reads the same compression. Only a PNG with
//! transparency has to be unpacked first, onto white.

use std::fmt::Write as _;

use super::file::{PdfFile, Ref, deflate};

/// Adds the picture to the file. `None` if it isn't a kind this can read.
pub fn add_picture(file: &mut PdfFile, data: Vec<u8>) -> Option<Ref> {
    if data.starts_with(&[0xFF, 0xD8]) {
        let (width, height, space) = jpeg_size(&data)?;
        let dict = format!(
            "{} /ColorSpace /{space} /Filter /DCTDecode",
            image(width, height, 8)
        );
        return Some(file.add_stream(&dict, data));
    }
    let png = Png::read(&data)?;
    let Png { width, height, .. } = png;
    let (colors, space) = match png.color {
        0 => (1, "/DeviceGray".to_string()),
        2 => (3, "/DeviceRGB".to_string()),
        3 => {
            let mut hex = String::with_capacity(png.palette.len() * 2);
            for byte in png.palette {
                let _ = write!(hex, "{byte:02X}");
            }
            let last = (png.palette.len() / 3).checked_sub(1)?;
            (1, format!("[/Indexed /DeviceRGB {last} <{hex}>]"))
        }
        4 | 6 if png.depth == 8 => {
            let channels = if png.color == 4 { 2 } else { 4 };
            let flat = flatten(&png, channels)?;
            let space = if channels == 2 {
                "DeviceGray"
            } else {
                "DeviceRGB"
            };
            let dict = format!(
                "{} /ColorSpace /{space} /Filter /FlateDecode",
                image(width, height, 8)
            );
            return Some(file.add_stream(&dict, deflate(&flat)));
        }
        _ => return None,
    };
    let depth = png.depth;
    let dict = format!(
        "{} /ColorSpace {space} /Filter /FlateDecode /DecodeParms << /Predictor 15 /Colors {colors} /BitsPerComponent {depth} /Columns {width} >>",
        image(width, height, depth)
    );
    Some(file.add_stream(&dict, png.data))
}

fn image(width: usize, height: usize, depth: u8) -> String {
    format!(
        "/Type /XObject /Subtype /Image /Width {width} /Height {height} /BitsPerComponent {depth}"
    )
}

fn be(data: &[u8], at: usize, len: usize) -> Option<usize> {
    let bytes = data.get(at..at + len)?;
    Some(bytes.iter().fold(0, |n, &b| n << 8 | usize::from(b)))
}

fn jpeg_size(data: &[u8]) -> Option<(usize, usize, &'static str)> {
    let mut at = 2;
    loop {
        if *data.get(at)? != 0xFF {
            return None;
        }
        let marker = *data.get(at + 1)?;
        // A start of frame, which holds the size.
        if matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
            let space = match data.get(at + 9)? {
                1 => "DeviceGray",
                3 => "DeviceRGB",
                _ => return None,
            };
            return Some((be(data, at + 7, 2)?, be(data, at + 5, 2)?, space));
        }
        at += 2 + be(data, at + 2, 2)?;
    }
}

struct Png<'a> {
    width: usize,
    height: usize,
    depth: u8,
    color: u8,
    palette: &'a [u8],
    data: Vec<u8>,
}

impl<'a> Png<'a> {
    fn read(file: &'a [u8]) -> Option<Self> {
        let mut rest = file.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
        let mut png = None::<Self>;
        loop {
            let len = be(rest, 0, 4)?;
            let body = rest.get(8..8 + len)?;
            match rest.get(4..8)? {
                b"IHDR" => {
                    // Interlaced files keep their pixels in another order.
                    if *body.get(12)? != 0 {
                        return None;
                    }
                    png = Some(Self {
                        width: be(body, 0, 4)?,
                        height: be(body, 4, 4)?,
                        depth: body[8],
                        color: body[9],
                        palette: &[],
                        data: Vec::new(),
                    });
                }
                b"PLTE" => png.as_mut()?.palette = body,
                b"IDAT" => png.as_mut()?.data.extend_from_slice(body),
                b"IEND" => return png,
                _ => {}
            }
            rest = rest.get(12 + len..)?;
        }
    }
}

/// Unpacks a PNG whose last channel is transparency, laying it on white.
fn flatten(png: &Png, channels: usize) -> Option<Vec<u8>> {
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&png.data).ok()?;
    let stride = png.width * channels;
    let mut above = vec![0_u8; stride];
    let mut out = Vec::with_capacity(png.height * png.width * (channels - 1));
    for row in raw.chunks_exact(stride + 1).take(png.height) {
        let mut line = row[1..].to_vec();
        for i in 0..stride {
            let left = if i >= channels { line[i - channels] } else { 0 };
            let up = above[i];
            let corner = if i >= channels {
                above[i - channels]
            } else {
                0
            };
            let guess = match row[0] {
                0 => 0,
                1 => left,
                2 => up,
                3 => u8::midpoint(left, up),
                4 => paeth(left, up, corner),
                _ => return None,
            };
            line[i] = line[i].wrapping_add(guess);
        }
        for pixel in line.chunks_exact(channels) {
            let (color, alpha) = pixel.split_at(channels - 1);
            let alpha = u32::from(alpha[0]);
            out.extend(color.iter().map(|&c| {
                let mixed = (u32::from(c) * alpha + 255 * (255 - alpha) + 127) / 255;
                u8::try_from(mixed).unwrap_or(u8::MAX)
            }));
        }
        above = line;
    }
    Some(out)
}

fn paeth(left: u8, up: u8, corner: u8) -> u8 {
    let (a, b, c) = (i16::from(left), i16::from(up), i16::from(corner));
    let p = a + b - c;
    let (da, db, dc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
    if da <= db && da <= dc {
        left
    } else if db <= dc {
        up
    } else {
        corner
    }
}
