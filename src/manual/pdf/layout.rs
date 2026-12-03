//! Puts content on pages. Content arrives as pieces: a line of text, a table
//! row, a picture. Each piece stays whole, and a page break falls between two
//! of them wherever the first isn't kept with the next.

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::rc::Rc;

use super::file::{PdfFile, Ref, text_string, uri_string};
use super::font::{Face, Fonts};
use super::text::{Line, Rgb, Run, Span, Style, Target, wrap};

/// US Letter, in points.
pub const PAGE_WIDTH: f32 = 612.0;
pub const PAGE_HEIGHT: f32 = 792.0;
pub const LEFT: f32 = 48.0;
pub const WIDTH: f32 = PAGE_WIDTH - 2.0 * LEFT;
const RIGHT: f32 = LEFT + WIDTH;
const TOP: f32 = 66.0;
const BOTTOM: f32 = PAGE_HEIGHT - 60.0;
/// The tallest a piece can be.
pub const HEIGHT: f32 = BOTTOM - TOP;

pub const INK: Rgb = Rgb(24, 28, 33);
pub const MUTED: Rgb = Rgb(88, 96, 105);
pub const FAINT: Rgb = Rgb(140, 147, 155);
pub const RULE: Rgb = Rgb(208, 213, 218);
pub const ACCENT: Rgb = Rgb(4, 120, 87);

/// Something drawn, placed from the top left of its piece.
#[derive(Clone)]
pub enum Op {
    /// `y` is the baseline.
    Text { x: f32, y: f32, line: Line },
    Fill {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: Rgb,
    },
    Frame {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: Rgb,
        dashed: bool,
    },
    /// A dotted line leading the eye from `x` to `to`.
    Leader { x: f32, to: f32, y: f32 },
    Picture {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        picture: Ref,
    },
    /// The number of the page `key` is on, ending at `right`.
    PageNumber {
        right: f32,
        y: f32,
        style: Style,
        key: String,
    },
    Link {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        target: Rc<Target>,
    },
}

/// A rule down the side of a piece, such as a callout's.
#[derive(Clone, Copy)]
pub struct Bar {
    pub width: f32,
    pub color: Rgb,
    /// Runs up through the space above, to the piece before.
    pub joined: bool,
}

#[derive(Clone, Default)]
pub struct Piece {
    /// Space above, dropped at the top of a page.
    pub before: f32,
    pub height: f32,
    /// Stays on the same page as the next piece.
    pub keep: bool,
    /// A picture: how small it may be made to fit the page it's on.
    pub shrink: Option<f32>,
    pub bar: Option<Bar>,
    /// A rule across the space above, left out at the top of a page.
    pub divider: bool,
    pub ops: Vec<Op>,
    /// Where links and bookmarks to these lead.
    pub anchors: Vec<String>,
    /// Shown again above this piece if it starts a page: a table's headings.
    pub repeat: Option<Rc<Self>>,
}

impl Piece {
    pub fn space(height: f32) -> Self {
        Self {
            height,
            ..Self::default()
        }
    }

    pub fn rule(before: f32, weight: f32, color: Rgb) -> Self {
        Self {
            before,
            height: weight,
            ops: vec![Op::Fill {
                x: LEFT,
                y: 0.0,
                width: WIDTH,
                height: weight,
                color,
            }],
            ..Self::default()
        }
    }
}

/// Where the baseline sits in a line this high: capitals end up centred.
pub fn baseline(leading: f32, size: f32) -> f32 {
    leading.mul_add(0.5, size * 0.36)
}

/// A piece for each line of text, with no line left alone on a page.
pub fn text_pieces(
    fonts: &Fonts,
    spans: &[Span],
    x: f32,
    width: f32,
    leading: f32,
    before: f32,
) -> Vec<Piece> {
    let size = spans.first().map_or(0.0, |span| span.style.size);
    let lines = wrap(fonts, spans, width);
    let last = lines.len() - 1;
    lines
        .into_iter()
        .enumerate()
        .map(|(i, line)| Piece {
            before: if i == 0 { before } else { 0.0 },
            height: leading,
            keep: i < last && (i == 0 || i + 2 > last),
            ops: vec![Op::Text {
                x,
                y: baseline(leading, size),
                line,
            }],
            ..Piece::default()
        })
        .collect()
}

pub fn keep_all(pieces: &mut [Piece]) {
    for piece in pieces {
        piece.keep = true;
    }
}

struct LinkBox {
    rect: [f32; 4],
    target: Rc<Target>,
}

#[derive(Default)]
struct Page {
    content: String,
    /// Written once every page is known: page numbers.
    numbers: Vec<(f32, f32, Style, String)>,
    links: Vec<LinkBox>,
    pictures: BTreeSet<Ref>,
    /// The right-hand running head. `None` leaves the page bare: the cover.
    head: Option<String>,
}

struct DonePage {
    content: Ref,
    page: Page,
}

/// A bookmark, and those under it.
pub struct Bookmark {
    pub title: String,
    pub key: String,
    pub children: Vec<Self>,
}

/// What's the same on every page, and what the file says about itself.
pub struct Furniture {
    pub title: String,
    pub head: String,
    pub foot: String,
}

pub struct Book {
    pub file: PdfFile,
    pub fonts: Fonts,
    done: Vec<DonePage>,
    page: Page,
    y: f32,
    /// Where each anchor landed: its page, and how far up.
    places: HashMap<String, (usize, f32)>,
}

fn color(Rgb(r, g, b): Rgb, op: &str) -> String {
    let part = |v: u8| f32::from(v) / 255.0;
    format!("{:.3} {:.3} {:.3} {op}\n", part(r), part(g), part(b))
}

impl Book {
    pub fn new(fonts: Fonts) -> Self {
        Self {
            file: PdfFile::new(),
            fonts,
            done: Vec::new(),
            page: Page::default(),
            y: TOP,
            places: HashMap::new(),
        }
    }

    /// Finishes the page, if anything is on it, and starts another.
    pub fn start_page(&mut self, head: Option<String>) {
        if !self.page.content.is_empty() {
            self.end_page();
        }
        self.page.head = head;
        self.y = TOP;
    }

    fn end_page(&mut self) {
        let page = std::mem::take(&mut self.page);
        let content = self.file.add_packed("", page.content.as_bytes());
        self.done.push(DonePage {
            content,
            page: Page {
                content: String::new(),
                ..page
            },
        });
    }

    fn turn_page(&mut self) {
        let head = self.page.head.clone();
        self.start_page(head);
    }

    pub fn add(&mut self, pieces: &[Piece]) {
        let mut at = 0;
        while at < pieces.len() {
            let kept = pieces[at..].iter().take_while(|p| p.keep).count();
            let end = (at + kept + 1).min(pieces.len());
            let group = &pieces[at..end];
            if self.fit(group).is_none() && self.y > TOP {
                self.turn_page();
                self.repeat(&group[0]);
            }
            if let Some(scale) = self.fit(group) {
                for piece in group {
                    self.place(piece, scale);
                }
            } else {
                // Longer than a page: break it where it has to.
                for piece in group {
                    if self.y + self.gap(piece) + piece.height > BOTTOM && self.y > TOP {
                        self.turn_page();
                        self.repeat(piece);
                    }
                    self.place(piece, 1.0);
                }
            }
            at = end;
        }
    }

    fn repeat(&mut self, piece: &Piece) {
        if let Some(head) = &piece.repeat {
            self.place(head, 1.0);
        }
    }

    fn gap(&self, piece: &Piece) -> f32 {
        if self.y > TOP { piece.before } else { 0.0 }
    }

    /// The scale its picture needs for a group to fit on this page, if it can.
    fn fit(&self, group: &[Piece]) -> Option<f32> {
        let gaps: f32 = group[1..].iter().map(|p| p.before).sum();
        let heights: f32 = group.iter().map(|p| p.height).sum();
        let over = self.y + self.gap(&group[0]) + gaps + heights - BOTTOM;
        if over <= 0.0 {
            return Some(1.0);
        }
        let picture = group.iter().find(|p| p.shrink.is_some())?;
        let scale = 1.0 - over / picture.height;
        (scale >= picture.shrink?).then_some(scale)
    }

    fn place(&mut self, piece: &Piece, scale: f32) {
        let gap = self.gap(piece);
        let top = self.y + gap;
        let scale = if piece.shrink.is_some() { scale } else { 1.0 };
        let height = piece.height * scale;
        for anchor in &piece.anchors {
            self.places
                .entry(anchor.clone())
                .or_insert((self.done.len(), PAGE_HEIGHT - top + 12.0));
        }
        if let Some(bar) = piece.bar {
            let up = if bar.joined { gap } else { 0.0 };
            self.fill(LEFT, top - up, bar.width, height + up, bar.color);
        }
        if piece.divider && gap > 0.0 {
            self.fill(LEFT, top - gap * 0.3, WIDTH, 0.8, RULE);
        }
        for op in &piece.ops {
            self.draw(op, top, scale);
        }
        self.y = top + height;
        // A page that holds only space still counts as used.
        if self.page.content.is_empty() {
            self.page.content.push('\n');
        }
    }

    fn fill(&mut self, x: f32, y: f32, width: f32, height: f32, fill: Rgb) {
        self.page.content.push_str(&color(fill, "rg"));
        let bottom = PAGE_HEIGHT - y - height;
        let _ = writeln!(
            self.page.content,
            "{x:.2} {bottom:.2} {width:.2} {height:.2} re f"
        );
    }

    fn draw(&mut self, op: &Op, top: f32, scale: f32) {
        match op {
            Op::Text { x, y, line } => {
                for run in &line.runs {
                    let x = x + run.x;
                    if let Some(target) = &run.link {
                        self.link(
                            [x, top + y - run.style.size, run.width, run.style.size * 1.3],
                            target,
                        );
                    }
                    draw_run(&self.fonts, &mut self.page.content, x, top + y, run);
                }
            }
            Op::Fill {
                x,
                y,
                width,
                height,
                color,
            } => self.fill(*x, top + y, *width, *height, *color),
            Op::Frame {
                x,
                y,
                width,
                height,
                color: stroke,
                dashed,
            } => {
                let content = &mut self.page.content;
                content.push_str(&color(*stroke, "RG"));
                content.push_str(if *dashed {
                    "q 0.7 w [3 2.5] 0 d "
                } else {
                    "q 0.7 w "
                });
                let bottom = PAGE_HEIGHT - top - y - height;
                let _ = writeln!(content, "{x:.2} {bottom:.2} {width:.2} {height:.2} re S Q");
            }
            Op::Leader { x, to, y } => {
                if to - x < 4.0 {
                    return;
                }
                let content = &mut self.page.content;
                content.push_str(&color(FAINT, "RG"));
                let y = PAGE_HEIGHT - top - y;
                // Dots counted from the right edge, so those on every line match.
                let _ = writeln!(
                    content,
                    "q 0.75 w 1 J [0 3] 0 d {to:.2} {y:.2} m {x:.2} {y:.2} l S Q"
                );
            }
            Op::Picture {
                x,
                y,
                width,
                height,
                picture,
            } => {
                let (w, h) = (width * scale, height * scale);
                let bottom = PAGE_HEIGHT - top - y * scale - h;
                let content = &mut self.page.content;
                let _ = writeln!(
                    content,
                    "q {w:.2} 0 0 {h:.2} {x:.2} {bottom:.2} cm /P{picture} Do Q"
                );
                content.push_str(&color(RULE, "RG"));
                let _ = writeln!(content, "0.5 w {x:.2} {bottom:.2} {w:.2} {h:.2} re S");
                self.page.pictures.insert(*picture);
            }
            Op::PageNumber {
                right,
                y,
                style,
                key,
            } => self
                .page
                .numbers
                .push((*right, top + y, *style, key.clone())),
            Op::Link {
                x,
                y,
                width,
                height,
                target,
            } => self.link([*x, top + y, *width, *height], target),
        }
    }

    fn link(&mut self, [x, y, width, height]: [f32; 4], target: &Rc<Target>) {
        let top = PAGE_HEIGHT - y;
        self.page.links.push(LinkBox {
            rect: [x, top - height, x + width, top],
            target: Rc::clone(target),
        });
    }

    /// Writes everything that waited for the last page: page numbers, links,
    /// bookmarks, the fonts and the list of pages.
    pub fn finish(mut self, bookmarks: &[Bookmark], furniture: &Furniture) -> Vec<Vec<u8>> {
        self.end_page();
        let done = std::mem::take(&mut self.done);
        let ids: Vec<Ref> = done.iter().map(|_| self.file.reserve()).collect();
        let tree = self.file.reserve();
        let fonts = self.file.reserve();
        let place = |key: &str| {
            let (page, y) = self.places.get(key)?;
            Some((*page, format!("[{} 0 R /XYZ 0 {y:.0} null]", ids[*page])))
        };

        for (i, DonePage { content, page }) in done.iter().enumerate() {
            let mut over = String::new();
            for (right, y, style, key) in &page.numbers {
                if let Some((at, _)) = place(key) {
                    let text = (at + 1).to_string();
                    put_text(
                        &self.fonts,
                        &mut over,
                        *right,
                        *y,
                        *style,
                        &text,
                        Align::Right,
                    );
                }
            }
            if let Some(head) = &page.head {
                let count = format!("Page {} of {}", i + 1, done.len());
                put_furniture(&self.fonts, &mut over, furniture, head, &count);
            }
            let over = self.file.add_packed("", over.as_bytes());

            let mut dict = format!(
                "<< /Type /Page /Parent {tree} 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Contents [{content} 0 R {over} 0 R] /Resources << /Font {fonts} 0 R"
            );
            if !page.pictures.is_empty() {
                dict.push_str(" /XObject <<");
                for id in &page.pictures {
                    let _ = write!(dict, " /P{id} {id} 0 R");
                }
                dict.push_str(" >>");
            }
            dict.push_str(" >>");
            if !page.links.is_empty() {
                dict.push_str(" /Annots [");
                for LinkBox { rect, target } in &page.links {
                    let [x0, y0, x1, y1] = rect;
                    let _ = write!(
                        dict,
                        "<< /Type /Annot /Subtype /Link /Border [0 0 0] /F 4 /Rect [{x0:.1} {y0:.1} {x1:.1} {y1:.1}] "
                    );
                    let _ = match target.key.as_deref().and_then(place) {
                        Some((_, dest)) => write!(dict, "/Dest {dest} >>"),
                        None => {
                            write!(dict, "/A << /S /URI /URI {} >> >>", uri_string(&target.url))
                        }
                    };
                }
                dict.push(']');
            }
            dict.push_str(" >>");
            self.file.put(ids[i], &dict);
        }

        let kids = ids.iter().fold(String::new(), |mut out, id| {
            let _ = write!(out, "{id} 0 R ");
            out
        });
        self.file.put(
            tree,
            &format!("<< /Type /Pages /Count {} /Kids [{kids}] >>", ids.len()),
        );

        let mut dict = String::from("<<");
        for face in Face::ALL {
            let id = add_font(&mut self.file, &self.fonts, face);
            let _ = write!(dict, " /{face:?} {id} 0 R");
        }
        dict.push_str(" >>");
        self.file.put(fonts, &dict);

        let outlines = self.file.reserve();
        let (first, last, _) = put_bookmarks(&mut self.file, outlines, bookmarks, &|key| {
            self.places
                .get(key)
                .map(|(page, y)| format!("[{} 0 R /XYZ 0 {y:.0} null]", ids[*page]))
        });
        self.file.put(
            outlines,
            &format!(
                "<< /Type /Outlines /First {first} 0 R /Last {last} 0 R /Count {} >>",
                bookmarks.len()
            ),
        );
        let catalog = self.file.add(&format!(
            "<< /Type /Catalog /Pages {tree} 0 R /Outlines {outlines} 0 R /PageMode /UseOutlines /Lang (en-US) /ViewerPreferences << /DisplayDocTitle true >> >>"
        ));
        let info = self.file.add(&format!(
            "<< /Title {} /Author {} >>",
            text_string(&furniture.title),
            text_string("Infinity Simulations")
        ));
        self.file.finish(catalog, info)
    }
}

/// Writes a level of bookmarks, all but the top one closed. Returns the first
/// and last, and how many there are.
fn put_bookmarks(
    file: &mut PdfFile,
    parent: Ref,
    items: &[Bookmark],
    place: &dyn Fn(&str) -> Option<String>,
) -> (Ref, Ref, usize) {
    let ids: Vec<Ref> = items.iter().map(|_| file.reserve()).collect();
    for (i, item) in items.iter().enumerate() {
        let mut dict = format!(
            "<< /Title {} /Parent {parent} 0 R",
            text_string(&item.title)
        );
        if let Some(dest) = place(&item.key) {
            let _ = write!(dict, " /Dest {dest}");
        }
        if let Some(prev) = i.checked_sub(1) {
            let _ = write!(dict, " /Prev {} 0 R", ids[prev]);
        }
        if let Some(next) = ids.get(i + 1) {
            let _ = write!(dict, " /Next {next} 0 R");
        }
        if !item.children.is_empty() {
            let (first, last, count) = put_bookmarks(file, ids[i], &item.children, place);
            let _ = write!(dict, " /First {first} 0 R /Last {last} 0 R /Count -{count}");
        }
        dict.push_str(" >>");
        file.put(ids[i], &dict);
    }
    (
        ids.first().copied().unwrap_or_default(),
        ids.last().copied().unwrap_or_default(),
        ids.len(),
    )
}

fn draw_run(fonts: &Fonts, out: &mut String, x: f32, y: f32, run: &Run) {
    let style = run.style;
    out.push_str("BT ");
    out.push_str(&color(style.color, "rg"));
    let _ = write!(out, "{x:.2} {:.2} Td ", PAGE_HEIGHT - y);
    if style.tracking > 0.0 {
        let _ = write!(out, "{} Tc ", style.tracking);
    }
    let mut face = None;
    for c in run.text.chars() {
        let (real, glyph) = fonts.use_glyph(style.face, c);
        if face != Some(real) {
            if face.is_some() {
                out.push_str("> Tj ");
            }
            let _ = write!(out, "/{real:?} {} Tf <", style.size);
            face = Some(real);
        }
        let _ = write!(out, "{glyph:04X}");
    }
    if face.is_some() {
        out.push_str("> Tj ");
    }
    if style.tracking > 0.0 {
        out.push_str("0 Tc ");
    }
    out.push_str("ET\n");
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Align {
    Left,
    Right,
}

/// One line of text, not wrapped.
fn put_text(
    fonts: &Fonts,
    out: &mut String,
    x: f32,
    y: f32,
    style: Style,
    text: &str,
    align: Align,
) {
    let width = measure(fonts, style, text);
    let run = Run {
        text: text.to_string(),
        style,
        link: None,
        x: 0.0,
        width,
    };
    let x = if align == Align::Right { x - width } else { x };
    draw_run(fonts, out, x, y, &run);
}

pub fn measure(fonts: &Fonts, style: Style, text: &str) -> f32 {
    text.chars()
        .map(|c| fonts.char_width(style.face, style.size, c) + style.tracking)
        .sum()
}

/// The running head and foot.
fn put_furniture(fonts: &Fonts, out: &mut String, furniture: &Furniture, head: &str, count: &str) {
    let small = Style::new(Face::Sans, 7.5, MUTED);
    let strong = Style {
        face: Face::SansBold,
        ..small
    };
    put_text(fonts, out, LEFT, 40.0, strong, &furniture.head, Align::Left);
    put_text(fonts, out, RIGHT, 40.0, small, head, Align::Right);
    let foot = PAGE_HEIGHT - 34.0;
    put_text(fonts, out, LEFT, foot, small, &furniture.foot, Align::Left);
    put_text(fonts, out, RIGHT, foot, strong, count, Align::Right);
    out.push_str(&color(RULE, "rg"));
    for y in [PAGE_HEIGHT - 47.0, 46.0] {
        let _ = writeln!(out, "{LEFT} {y} {WIDTH} 0.5 re f");
    }
}

/// Embeds a face, with the widths of the glyphs used and the characters they
/// stand for, so text can be searched and copied.
fn add_font(file: &mut PdfFile, fonts: &Fonts, face: Face) -> Ref {
    let font = fonts.get(face);
    let used = fonts.used(face);
    let name = face.name();
    let data = file.add_packed(&format!("/Length1 {}", font.data.len()), &font.data);
    let [x0, y0, x1, y1] = font.bbox;
    let flags = if face.is_mono() { 5 } else { 4 };
    let slant = if face == Face::SansItalic { -9.4 } else { 0.0 };
    let descriptor = file.add(&format!(
        "<< /Type /FontDescriptor /FontName /{name} /Flags {flags} /FontBBox [{x0:.0} {y0:.0} {x1:.0} {y1:.0}] /ItalicAngle {slant} /Ascent {:.0} /Descent {:.0} /CapHeight {:.0} /StemV 80 /FontFile2 {data} 0 R >>",
        font.ascent, font.descent, font.cap_height
    ));
    let mut widths = String::new();
    let mut map = String::from(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
    );
    let used: Vec<(u16, char)> = used.into_iter().collect();
    for chunk in used.chunks(100) {
        let _ = writeln!(map, "{} beginbfchar", chunk.len());
        for (glyph, c) in chunk {
            let _ = write!(widths, "{glyph} [{:.0}] ", font.width(*glyph) * 1000.0);
            let _ = write!(map, "<{glyph:04X}> <");
            for unit in c.encode_utf16(&mut [0; 2]) {
                let _ = write!(map, "{unit:04X}");
            }
            map.push_str(">\n");
        }
        map.push_str("endbfchar\n");
    }
    map.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
    let map = file.add_packed("", map.as_bytes());
    let cid = file.add(&format!(
        "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{name} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {descriptor} 0 R /CIDToGIDMap /Identity /DW 1000 /W [{widths}] >>"
    ));
    file.add(&format!(
        "<< /Type /Font /Subtype /Type0 /BaseFont /{name} /Encoding /Identity-H /DescendantFonts [{cid} 0 R] /ToUnicode {map} 0 R >>"
    ))
}
