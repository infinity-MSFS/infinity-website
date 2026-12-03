//! Writes the PDF file itself: numbered objects, then the table of where each
//! one starts. Kept in pieces, so a manual with hundreds of pictures is never
//! copied into one block of memory.

use std::fmt::Write as _;

pub type Ref = usize;

pub struct PdfFile {
    parts: Vec<Vec<u8>>,
    len: usize,
    /// Where each object starts; object 1 is at index 0.
    offsets: Vec<usize>,
}

pub fn deflate(data: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(data, 6)
}

/// A text string as PDF keeps it outside the pages: UTF-16, in hex.
pub fn text_string(text: &str) -> String {
    let mut out = String::from("<FEFF");
    for unit in text.encode_utf16() {
        let _ = write!(out, "{unit:04X}");
    }
    out.push('>');
    out
}

/// A URL as a PDF string.
pub fn uri_string(url: &str) -> String {
    let mut out = String::from("(");
    for byte in url.bytes() {
        match byte {
            b'(' | b')' | b'\\' => {
                out.push('\\');
                out.push(char::from(byte));
            }
            0x21..=0x7e => out.push(char::from(byte)),
            _ => {
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out.push(')');
    out
}

impl PdfFile {
    pub fn new() -> Self {
        let mut file = Self {
            parts: Vec::new(),
            len: 0,
            offsets: Vec::new(),
        };
        // The second line marks the file as binary.
        file.push(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec());
        file
    }

    fn push(&mut self, bytes: Vec<u8>) {
        self.len += bytes.len();
        self.parts.push(bytes);
    }

    /// A number for an object to be written later.
    pub fn reserve(&mut self) -> Ref {
        self.offsets.push(0);
        self.offsets.len()
    }

    pub fn put(&mut self, id: Ref, body: &str) {
        self.offsets[id - 1] = self.len;
        self.push(format!("{id} 0 obj\n{body}\nendobj\n").into_bytes());
    }

    pub fn add(&mut self, body: &str) -> Ref {
        let id = self.reserve();
        self.put(id, body);
        id
    }

    /// A stream; `dict` is its dictionary's entries, apart from the length.
    pub fn put_stream(&mut self, id: Ref, dict: &str, data: Vec<u8>) {
        self.offsets[id - 1] = self.len;
        let head = format!("{id} 0 obj\n<< {dict} /Length {} >>\nstream\n", data.len());
        self.push(head.into_bytes());
        self.push(data);
        self.push(b"\nendstream\nendobj\n".to_vec());
    }

    pub fn add_stream(&mut self, dict: &str, data: Vec<u8>) -> Ref {
        let id = self.reserve();
        self.put_stream(id, dict, data);
        id
    }

    /// A stream of text, compressed.
    pub fn add_packed(&mut self, dict: &str, data: &[u8]) -> Ref {
        self.add_stream(&format!("{dict} /Filter /FlateDecode"), deflate(data))
    }

    pub fn finish(mut self, catalog: Ref, info: Ref) -> Vec<Vec<u8>> {
        let start = self.len;
        let size = self.offsets.len() + 1;
        let mut tail = format!("xref\n0 {size}\n0000000000 65535 f \n");
        for offset in &self.offsets {
            let _ = writeln!(tail, "{offset:010} 00000 n ");
        }
        let _ = write!(
            tail,
            "trailer\n<< /Size {size} /Root {catalog} 0 R /Info {info} 0 R >>\nstartxref\n{start}\n%%EOF\n"
        );
        self.push(tail.into_bytes());
        self.parts
    }
}
