//! Manuals as PDFs, made in the reader's browser from the same content it's
//! showing: the whole manual or one chapter, for the aircraft picked. Nothing
//! extra is hosted, and a PDF is always up to date with the page it came from.

mod blocks;
mod book;
mod download;
mod file;
mod font;
mod layout;
mod picture;
mod text;

#[cfg(test)]
mod tests;

pub use download::{PdfButton, PdfState};
