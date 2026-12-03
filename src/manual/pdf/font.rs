//! The typefaces a PDF is set in: Inter 4.1 and JetBrains Mono 2.304, both
//! under the Open Font License, embedded as they are. Reads just enough of
//! each TrueType file to measure and place text.
//!
//! The files in `public/manual-assets/fonts/` are trimmed with fontTools'
//! `pyftsubset`, without hinting or layout features, to Latin, Greek and the
//! punctuation, arrows, shapes and maths signs a manual might use. The tests
//! fail if a manual uses a character they lack.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Sans,
    SansBold,
    SansItalic,
    Mono,
    MonoBold,
}

impl Face {
    pub const ALL: [Self; 5] = [
        Self::Sans,
        Self::SansBold,
        Self::SansItalic,
        Self::Mono,
        Self::MonoBold,
    ];

    /// The file under `manual-assets/fonts/`.
    pub const fn file(self) -> &'static str {
        match self {
            Self::Sans => "sans-regular.ttf",
            Self::SansBold => "sans-semibold.ttf",
            Self::SansItalic => "sans-italic.ttf",
            Self::Mono => "mono-regular.ttf",
            Self::MonoBold => "mono-semibold.ttf",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Sans => "Inter-Regular",
            Self::SansBold => "Inter-SemiBold",
            Self::SansItalic => "Inter-Italic",
            Self::Mono => "JetBrainsMono-Regular",
            Self::MonoBold => "JetBrainsMono-SemiBold",
        }
    }

    pub const fn is_mono(self) -> bool {
        matches!(self, Self::Mono | Self::MonoBold)
    }

    /// The same face, heavier.
    pub const fn bold(self) -> Self {
        match self {
            Self::Mono | Self::MonoBold => Self::MonoBold,
            _ => Self::SansBold,
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

pub struct Font {
    pub data: Vec<u8>,
    units: f32,
    glyphs: HashMap<char, u16>,
    widths: Vec<u16>,
    /// In thousandths of an em, as PDF wants them.
    pub bbox: [f32; 4],
    pub ascent: f32,
    pub descent: f32,
    pub cap_height: f32,
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn i16_at(data: &[u8], at: usize) -> Option<i16> {
    Some(u16_at(data, at)?.cast_signed())
}

fn u32_at(data: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize)
}

impl Font {
    pub fn parse(data: Vec<u8>) -> Option<Self> {
        let table = |tag: &[u8]| -> Option<&[u8]> {
            (0..usize::from(u16_at(&data, 4)?)).find_map(|i| {
                let at = 12 + i * 16;
                if data.get(at..at + 4)? != tag {
                    return None;
                }
                let start = u32_at(&data, at + 8)?;
                data.get(start..start + u32_at(&data, at + 12)?)
            })
        };
        let head = table(b"head")?;
        let units = f32::from(u16_at(head, 18)?);
        let mil = |v: i16| f32::from(v) * 1000.0 / units;
        let bbox = [36, 38, 40, 42].map(|at| i16_at(head, at).map_or(0.0, mil));
        let hhea = table(b"hhea")?;
        let count = usize::from(u16_at(hhea, 34)?);
        let hmtx = table(b"hmtx")?;
        let widths = (0..count)
            .map(|i| u16_at(hmtx, i * 4))
            .collect::<Option<Vec<_>>>()?;
        let cap_height = table(b"OS/2")
            .and_then(|os2| i16_at(os2, 88))
            .map_or(700.0, mil);
        let (ascent, descent) = (mil(i16_at(hhea, 4)?), mil(i16_at(hhea, 6)?));
        let glyphs = char_map(table(b"cmap")?)?;
        Some(Self {
            units,
            glyphs,
            widths,
            bbox,
            ascent,
            descent,
            cap_height,
            data,
        })
    }

    /// A glyph's width in ems.
    pub fn width(&self, glyph: u16) -> f32 {
        let width = self
            .widths
            .get(usize::from(glyph))
            .or(self.widths.last())
            .copied()
            .unwrap_or_default();
        f32::from(width) / self.units
    }
}

/// Every character in the font's format 4 map, which covers all that these
/// fonts hold.
fn char_map(cmap: &[u8]) -> Option<HashMap<char, u16>> {
    let map = (0..usize::from(u16_at(cmap, 2)?)).find_map(|i| {
        let map = cmap.get(u32_at(cmap, 8 + i * 8)?..)?;
        (u16_at(map, 0)? == 4).then_some(map)
    })?;
    let seg = usize::from(u16_at(map, 6)?);
    let mut glyphs = HashMap::new();
    for i in (0..seg).step_by(2) {
        let end = u16_at(map, 14 + i)?;
        let start = u16_at(map, 16 + seg + i)?;
        let delta = u16_at(map, 16 + 2 * seg + i)?;
        let range_at = 16 + 3 * seg + i;
        let range = usize::from(u16_at(map, range_at)?);
        for code in start..=end {
            if code == u16::MAX {
                break;
            }
            let glyph = if range == 0 {
                code.wrapping_add(delta)
            } else {
                match u16_at(map, range_at + range + usize::from(code - start) * 2)? {
                    0 => 0,
                    glyph => glyph.wrapping_add(delta),
                }
            };
            if let Some(c) = char::from_u32(u32::from(code)).filter(|_| glyph != 0) {
                glyphs.insert(c, glyph);
            }
        }
    }
    Some(glyphs)
}

/// All the faces, and which of their glyphs the PDF has used.
pub struct Fonts {
    fonts: Vec<Font>,
    used: RefCell<Vec<BTreeMap<u16, char>>>,
}

impl Fonts {
    /// `files` in the order of [`Face::ALL`].
    pub fn new(files: Vec<Vec<u8>>) -> Option<Self> {
        let fonts = files
            .into_iter()
            .map(Font::parse)
            .collect::<Option<Vec<_>>>()?;
        (fonts.len() == Face::ALL.len()).then(|| Self {
            used: RefCell::new(vec![BTreeMap::new(); fonts.len()]),
            fonts,
        })
    }

    pub fn get(&self, face: Face) -> &Font {
        &self.fonts[face.index()]
    }

    /// The glyph for a character, from another face if this one lacks it.
    pub fn glyph(&self, face: Face, c: char) -> (Face, u16) {
        let find = |face: Face, c: char| self.get(face).glyphs.get(&c).map(|&glyph| (face, glyph));
        find(face, c)
            .or_else(|| {
                find(
                    if face == face.bold() {
                        Face::SansBold
                    } else {
                        Face::Sans
                    },
                    c,
                )
            })
            .or_else(|| find(face, '?'))
            .unwrap_or((face, 0))
    }

    /// The same, remembering it for the font's character table.
    pub fn use_glyph(&self, face: Face, c: char) -> (Face, u16) {
        let (face, glyph) = self.glyph(face, c);
        self.used.borrow_mut()[face.index()]
            .entry(glyph)
            .or_insert(c);
        (face, glyph)
    }

    pub fn used(&self, face: Face) -> BTreeMap<u16, char> {
        self.used.borrow()[face.index()].clone()
    }

    pub fn char_width(&self, face: Face, size: f32, c: char) -> f32 {
        let (face, glyph) = self.glyph(face, c);
        self.get(face).width(glyph) * size
    }
}
