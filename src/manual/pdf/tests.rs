//! Builds PDFs of every manual in `public/manual-data`, as a browser would.
//! Set `MANUAL_PDF_OUT` to a folder to keep them.
//!
//! The crate doesn't compile without its build settings, so run these with
//! `kivro run -- cargo test`.

use std::collections::HashSet;
use std::path::Path;

use super::super::load::parse;
use super::super::model::build_outline;
use super::super::types::{AircraftName, Manual};
use super::book::Request;
use super::export::{assets, builder, fonts, lay_out, public, read, request};
use super::font::{Face, Fonts};

fn manuals() -> Vec<&'static Manual> {
    std::fs::read_dir(public().join("manual-data"))
        .expect("the manuals are in the repo")
        .map(|file| {
            let path = file.expect("a file").path();
            let text = std::fs::read_to_string(&path).expect("readable");
            parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        })
        .collect()
}

fn build(manual: &'static Manual, aircraft: AircraftName, chapter: Option<&str>) -> Vec<u8> {
    let request = Request {
        chapter: chapter.map(str::to_string),
        ..request(manual, aircraft)
    };
    let mut builder = builder(request).expect("the chapter and fonts are there");
    let assets = assets(manual);
    lay_out(&mut builder, |src| read(&assets.join(src))).expect("every picture is there");
    let pdf = builder.finish().concat();
    assert!(pdf.starts_with(b"%PDF-1.7") && pdf.ends_with(b"%%EOF\n"));
    if let Some(out) = std::env::var_os("MANUAL_PDF_OUT") {
        let name = format!(
            "{} {aircraft} {}.pdf",
            manual.id,
            chapter.unwrap_or("whole")
        );
        std::fs::write(Path::new(&out).join(name), &pdf).expect("the folder is writable");
    }
    pdf
}

/// A character no font has prints as a question mark.
#[test]
fn fonts_have_every_character() {
    let fonts =
        Fonts::new(fonts().expect("the fonts are in the repo")).expect("the fonts can be read");
    for file in std::fs::read_dir(public().join("manual-data")).expect("the manuals are there") {
        let path = file.expect("a file").path();
        let text = std::fs::read_to_string(&path).expect("readable");
        for face in [Face::Sans, Face::SansBold] {
            let missing = fonts.glyph(face, '?');
            let lacks = |c: &char| *c != '?' && !c.is_control() && fonts.glyph(face, *c) == missing;
            let lost: Vec<char> = text.chars().filter(lacks).collect();
            assert!(
                lost.is_empty(),
                "{}: {face:?} lacks {lost:?}",
                path.display()
            );
        }
    }
}

#[test]
fn whole_manuals() {
    for manual in manuals() {
        for &aircraft in manual.aircraft {
            build(manual, aircraft, None);
        }
    }
}

#[test]
fn single_chapters() {
    for manual in manuals() {
        // Each page on the first aircraft that shows it.
        let mut built = HashSet::new();
        for &aircraft in manual.aircraft {
            for entry in build_outline(manual, Some(aircraft)) {
                if built.insert(entry.chapter.slug) {
                    build(manual, aircraft, Some(entry.chapter.slug));
                }
            }
        }
    }
}
