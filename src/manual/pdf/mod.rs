//! Manuals as PDFs, made in the reader's browser from the same content it's
//! showing: the whole manual or one chapter, for the aircraft picked. Nothing
//! extra is hosted, and a PDF is always up to date with the page it came from.
//!
//! The aircraft's copies are the exception: `export` makes them ahead of time.

mod blocks;
mod book;
mod download;
#[cfg(not(target_arch = "wasm32"))]
mod export;
mod file;
mod font;
mod layout;
mod picture;
mod text;

#[cfg(test)]
mod tests;

pub use download::{PdfButton, PdfState};
#[cfg(not(target_arch = "wasm32"))]
pub use export::export;
