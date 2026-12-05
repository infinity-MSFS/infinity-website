//! Builds a PDF of a whole manual, or of one chapter and its parts, for one
//! aircraft. Works a chapter at a time, so the page it's made on can fetch
//! pictures and stay responsive in between.

use std::sync::Arc;

use super::super::model::{self, OutlineChapter, OutlineSection, Visibility};
use super::super::types::{AircraftName, BlockBody, Manual};
use super::blocks::{BODY, Pictures, Setter, key, label_style};
use super::font::{Face, Fonts};
use super::layout::{
    ACCENT, Book, Bookmark, Furniture, INK, LEFT, MUTED, Op, Piece, RULE, WIDTH, baseline,
    keep_all, measure, text_pieces,
};
use super::picture::add_picture;
use super::text::{Span, Style, Target, wrap};

const NOTICE: &str = "This manual is written for Microsoft Flight Simulator. It is not a real aircraft's flight manual and must not be used for real-world flight or training.";
const FOOT: &str = "For flight simulation only. Not for real-world use.";

/// The introduction's place in links and bookmarks.
const INTRODUCTION: &str = "/introduction";

/// What to put in the PDF.
pub struct Request {
    pub manual: &'static Manual,
    pub aircraft: Option<AircraftName>,
    /// A chapter or part, with everything under it. `None` for the whole manual.
    pub chapter: Option<String>,
    /// The manual's full address, e.g. `https://example.com/manual/dc10`.
    pub base: String,
    /// The site's, e.g. `https://example.com`.
    pub origin: String,
    /// What the date is of, e.g. "Downloaded".
    pub dated: &'static str,
    /// e.g. "2 December 2026".
    pub date: String,
}

#[derive(Clone, Copy)]
enum Step {
    /// The cover, the contents and the introduction.
    Front,
    /// A page of the outline.
    Chapter(usize),
}

pub struct Builder {
    request: Request,
    label: &'static str,
    visibility: Visibility,
    outline: Vec<OutlineChapter>,
    intro: Vec<Arc<OutlineSection>>,
    steps: Vec<Step>,
    pictures: Pictures,
    book: Book,
}

impl Builder {
    /// `fonts` are the files of [`Face::ALL`], in order. `None` if they can't
    /// be read or the manual has no such chapter.
    pub fn new(request: Request, fonts: Vec<Vec<u8>>) -> Option<Self> {
        let outline = model::build_outline(request.manual, request.aircraft);
        let intro = model::build_intro(request.manual, request.aircraft).sections;
        let steps = match &request.chapter {
            Some(slug) => {
                let at = outline.iter().position(|e| e.chapter.slug == slug)?;
                let mut steps = Vec::new();
                add_steps(&outline, at, &mut steps);
                steps
            }
            None => std::iter::once(Step::Front)
                .chain((0..outline.len()).map(Step::Chapter))
                .collect(),
        };
        Some(Self {
            label: request.manual.chapter_label.unwrap_or("Chapter"),
            visibility: model::build_visibility(request.manual),
            outline,
            intro,
            steps,
            pictures: Pictures::new(),
            book: Book::new(Fonts::new(fonts)?),
            request,
        })
    }

    pub fn steps(&self) -> usize {
        self.steps.len()
    }

    /// The pictures a step shows, in order.
    pub fn pictures(&self, step: usize) -> Vec<&'static str> {
        let sections = match self.steps[step] {
            Step::Front => &self.intro,
            Step::Chapter(at) => &self.outline[at].sections,
        };
        let mut out = Vec::new();
        find_pictures(sections, &mut out);
        out
    }

    /// Whether a picture still has to be loaded.
    pub fn needs(&self, src: &str) -> bool {
        !self.pictures.contains_key(src)
    }

    /// Hands over a picture's file, or `None` if it couldn't be loaded.
    /// Returns whether the PDF can show it.
    pub fn add_picture(&mut self, src: &'static str, data: Option<Vec<u8>>) -> bool {
        let picture = data.and_then(|data| add_picture(&mut self.book.file, data));
        self.pictures.insert(src, picture);
        picture.is_some()
    }

    /// Lays out a step. Its pictures have to be in already.
    pub fn run(&mut self, step: usize) {
        match self.steps[step] {
            Step::Front => self.front(),
            Step::Chapter(at) => self.chapter(at),
        }
    }

    /// The finished file, in pieces.
    pub fn finish(self) -> Vec<Vec<u8>> {
        let mut bookmarks = Vec::new();
        for &step in &self.steps {
            match step {
                Step::Front => {
                    bookmarks.push(Bookmark {
                        title: "Contents".to_string(),
                        key: "/contents".to_string(),
                        children: Vec::new(),
                    });
                    if !self.intro.is_empty() {
                        bookmarks.push(Bookmark {
                            title: "Introduction".to_string(),
                            key: INTRODUCTION.to_string(),
                            children: section_bookmarks(None, &self.intro),
                        });
                    }
                }
                Step::Chapter(at) => {
                    let top = match &self.request.chapter {
                        Some(slug) => self.outline[at].chapter.slug == slug,
                        None => self.outline[at].parent.is_none(),
                    };
                    if top {
                        bookmarks.push(self.bookmark(at));
                    }
                }
            }
        }
        let manual = self.request.manual;
        let name = self.name();
        let title = self.request.chapter.as_deref().map_or_else(
            || name.clone(),
            |slug| {
                let chapter = self.outline.iter().find(|e| e.chapter.slug == slug);
                let label = chapter.map(OutlineChapter::label).unwrap_or_default();
                format!("{label} - {name}")
            },
        );
        let foot = [manual.revision, Some(&self.request.date), Some(FOOT)]
            .into_iter()
            .flatten()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("  ·  ");
        let furniture = Furniture {
            title,
            head: name,
            foot,
        };
        self.book.finish(&bookmarks, &furniture)
    }

    /// The manual's title, with the aircraft if it covers several.
    fn name(&self) -> String {
        let manual = self.request.manual;
        match self.request.aircraft {
            Some(aircraft) if manual.aircraft.len() > 1 => {
                format!("{}  ·  {aircraft}", manual.title)
            }
            _ => manual.title.to_string(),
        }
    }

    fn setter(&self, chapter: Option<&'static str>) -> Setter<'_> {
        Setter {
            fonts: &self.book.fonts,
            manual: self.request.manual,
            aircraft: self.request.aircraft,
            visibility: &self.visibility,
            pictures: &self.pictures,
            base: &self.request.base,
            origin: &self.request.origin,
            chapter,
        }
    }

    fn text(&self, text: &str, style: Style, leading: f32, before: f32) -> Vec<Piece> {
        let spans = [Span::new(text, style)];
        text_pieces(&self.book.fonts, &spans, LEFT, WIDTH, leading, before)
    }

    fn front(&mut self) {
        let cover = self.cover();
        self.book.start_page(None);
        self.book.add(&cover);

        let mut contents = self.text("Contents", TITLE, 30.0, 0.0);
        contents[0].anchors.push("/contents".to_string());
        contents.push(Piece::space(8.0));
        if !self.intro.is_empty() {
            contents.push(self.entry(1, "", "Introduction", INTRODUCTION.to_string()));
        }
        for entry in &self.outline {
            let level = if entry.parent.is_none() { 1 } else { 2 };
            let key = key(Some(entry.chapter.slug), None);
            contents.push(self.entry(level, &entry.number, entry.chapter.title, key));
        }
        self.book.start_page(Some("Contents".to_string()));
        self.book.add(&contents);

        if self.intro.is_empty() {
            return;
        }
        let mut pieces = self.text("Introduction", TITLE, 30.0, 0.0);
        pieces[0].anchors.push(INTRODUCTION.to_string());
        pieces[0].anchors.push(key(None, None));
        pieces.extend(self.topics(None, &self.intro));
        self.sections(None, &self.intro, &mut pieces);
        self.book.start_page(Some("Introduction".to_string()));
        self.book.add(&pieces);
    }

    fn cover(&self) -> Vec<Piece> {
        let manual = self.request.manual;
        let big = Style::new(Face::SansBold, 38.0, INK);
        let mut out = vec![Piece::space(96.0)];
        let eyebrow = Style {
            tracking: 1.6,
            ..label_style(ACCENT)
        };
        out.extend(self.text("INFINITY SIMULATIONS", eyebrow, 12.0, 0.0));
        out.extend(self.text(manual.title, big, 44.0, 18.0));
        if let Some(aircraft) = self.request.aircraft.filter(|_| manual.aircraft.len() > 1) {
            let style = Style::new(Face::Sans, 24.0, ACCENT);
            out.extend(self.text(aircraft, style, 32.0, 6.0));
        }
        if let Some(summary) = manual.summary {
            let style = Style::new(Face::Sans, 12.0, MUTED);
            let spans = [Span::new(summary, style)];
            let width = WIDTH * 0.8;
            out.extend(text_pieces(
                &self.book.fonts,
                &spans,
                LEFT,
                width,
                18.0,
                16.0,
            ));
        }
        out.push(Piece::rule(30.0, 0.8, RULE));
        let small = Style::new(Face::Sans, 9.0, MUTED);
        let mut about = Vec::new();
        about.extend(manual.revision.map(str::to_string));
        if !self.request.date.is_empty() {
            about.push(format!("{} {}", self.request.dated, self.request.date));
        }
        if !about.is_empty() {
            out.extend(self.text(&about.join("  ·  "), small, 13.0, 14.0));
        }
        out.extend(self.text(NOTICE, small, 13.0, 8.0));
        let mut latest = vec![Span::new("The latest version is at ", small)];
        latest.push(Span {
            link: Some(
                Target {
                    key: None,
                    url: self.url(None),
                }
                .into(),
            ),
            ..Span::new(
                self.request
                    .base
                    .trim_start_matches("https://")
                    .trim_start_matches("http://"),
                Style {
                    color: ACCENT,
                    ..small
                },
            )
        });
        out.extend(text_pieces(
            &self.book.fonts,
            &latest,
            LEFT,
            WIDTH,
            13.0,
            8.0,
        ));
        out
    }

    fn url(&self, chapter: Option<&str>) -> String {
        model::manual_href(&self.request.base, chapter, None, self.request.aircraft)
    }

    fn chapter(&mut self, at: usize) {
        let entry = &self.outline[at];
        let chapter = entry.chapter;
        let setter = self.setter(Some(chapter.slug));
        let mut pieces = Vec::new();
        let label = entry.tag(self.label).to_uppercase();
        let mut eyebrow = vec![Span::new(
            label,
            Style {
                tracking: 1.2,
                ..label_style(ACCENT)
            },
        )];
        if let Some(parent) = entry.parent {
            let style = Style::new(Face::Sans, 8.0, MUTED);
            let title = self.outline[parent].chapter.title;
            eyebrow.push(Span::new(format!("   {title}"), style));
        }
        pieces.extend(text_pieces(
            &self.book.fonts,
            &eyebrow,
            LEFT,
            WIDTH,
            12.0,
            0.0,
        ));
        pieces[0].anchors.push(key(Some(chapter.slug), None));
        pieces.extend(self.text(chapter.title, TITLE, 30.0, 4.0));
        if let Some(badge) = model::applies_to_label(self.request.manual, chapter.applies_to) {
            pieces.extend(setter.badge(&badge));
        }
        if let Some(summary) = chapter.summary {
            let style = Style::new(Face::Sans, 11.0, MUTED);
            pieces.extend(self.text(summary, style, 16.0, 4.0));
        }
        pieces.extend(self.topics(Some(chapter.slug), &entry.sections));
        if !entry.parts.is_empty() {
            let mut head = self.text("Parts", SUBHEAD, 14.0, 12.0);
            keep_all(&mut head);
            pieces.extend(head);
            for &part in &entry.parts {
                let part = &self.outline[part];
                let key = key(Some(part.chapter.slug), None);
                pieces.push(self.entry(1, &part.number, part.chapter.title, key));
            }
        }
        if entry.sections.is_empty() && entry.parts.is_empty() {
            let text = format!(
                "This {} hasn't been written yet.",
                self.label.to_lowercase()
            );
            pieces.extend(self.text(&text, EMPTY, 14.0, 14.0));
        }
        self.sections(Some(chapter.slug), &entry.sections, &mut pieces);
        let head = match entry.number.as_str() {
            "" => entry.label(),
            _ => format!("{} {}", self.label, entry.label()),
        };
        self.book.start_page(Some(head));
        self.book.add(&pieces);
    }

    /// The list of topics that opens a chapter. One topic needs no list.
    fn topics(&self, chapter: Option<&str>, sections: &[Arc<OutlineSection>]) -> Vec<Piece> {
        let children: usize = sections.iter().map(|s| s.children.len()).sum();
        if sections.len() + children < 2 {
            return Vec::new();
        }
        let mut out = self.text("Topics", SUBHEAD, 14.0, 12.0);
        keep_all(&mut out);
        for section in sections {
            let mut add = |level: u8, node: &OutlineSection| {
                let key = key(chapter, Some(&node.slug));
                out.push(self.entry(level, &node.number, node.section.title, key));
            };
            add(3, section);
            for child in &section.children {
                add(4, child);
            }
        }
        out
    }

    /// A line of a table of contents, with its page number. Levels 1 and 2
    /// are chapters and parts, 3 and 4 are topics.
    fn entry(&self, level: u8, number: &str, title: &str, key: String) -> Piece {
        let fonts = &self.book.fonts;
        let (face, size, color, leading, before, x, column) = match level {
            1 => (Face::SansBold, 10.0, INK, 16.0, 5.0, 0.0, 28.0),
            2 => (Face::Sans, 9.0, INK, 13.5, 0.0, 28.0, 28.0),
            3 => (Face::SansBold, 8.5, INK, 12.5, 2.5, 0.0, 34.0),
            _ => (Face::Sans, 8.5, MUTED, 12.0, 0.0, 34.0, 34.0),
        };
        let style = Style::new(face, size, color);
        let y = baseline(leading, size);
        let mut x = LEFT + x;
        let mut ops = Vec::new();
        if !number.is_empty() {
            let spans = [Span::new(
                number,
                Style {
                    color: ACCENT,
                    ..style
                },
            )];
            let line = wrap(fonts, &spans, f32::MAX).swap_remove(0);
            let wide = line.width + 6.0;
            ops.push(Op::Text { x, y, line });
            x += wide.max(column);
        }
        // Room for a four-figure page number.
        let end = LEFT + WIDTH - measure(fonts, style, "0000") - 4.0;
        let line = wrap(fonts, &[Span::new(title, style)], end - x).swap_remove(0);
        ops.push(Op::Leader {
            x: x + line.width + 5.0,
            to: end,
            y,
        });
        ops.push(Op::Text { x, y, line });
        ops.push(Op::PageNumber {
            right: LEFT + WIDTH,
            y,
            style,
            key: key.clone(),
        });
        ops.push(Op::Link {
            x: LEFT,
            y: 0.0,
            width: WIDTH,
            height: leading,
            target: Target {
                key: Some(key),
                url: self.request.base.clone(),
            }
            .into(),
        });
        Piece {
            before,
            height: leading,
            ops,
            ..Piece::default()
        }
    }

    fn sections(
        &self,
        chapter: Option<&'static str>,
        sections: &[Arc<OutlineSection>],
        out: &mut Vec<Piece>,
    ) {
        let setter = self.setter(chapter);
        for node in sections {
            self.section(&setter, node, out);
        }
    }

    fn section(&self, setter: &Setter, node: &OutlineSection, out: &mut Vec<Piece>) {
        let fonts = &self.book.fonts;
        let section = node.section;
        let (size, leading, before) = match node.depth {
            0 => (15.0, 20.0, 34.0),
            1 => (11.5, 16.0, 20.0),
            _ => (10.0, 14.0, 15.0),
        };
        let start = out.len();
        let style = Style::new(Face::SansBold, size, INK);
        let mut indent = 0.0;
        let mut number = None;
        if !node.number.is_empty() {
            let style = Style {
                color: ACCENT,
                ..style
            };
            let spans = [Span::new(node.number.as_str(), style)];
            let line = wrap(fonts, &spans, f32::MAX).swap_remove(0);
            indent = line.width + size * 0.7;
            number = Some(Op::Text {
                x: LEFT,
                y: baseline(leading, size),
                line,
            });
        }
        let mut heading = text_pieces(
            fonts,
            &[Span::new(section.title, style)],
            LEFT + indent,
            WIDTH - indent,
            leading,
            before,
        );
        heading[0].ops.extend(number);
        out.extend(heading);
        out[start]
            .anchors
            .push(key(setter.chapter, Some(&node.slug)));
        out[start].divider = node.depth == 0;
        if let Some(badge) = model::applies_to_label(self.request.manual, section.applies_to) {
            out.extend(setter.badge(&badge));
        }
        if let Some(summary) = section.summary {
            out.extend(self.text(
                summary,
                Style {
                    color: MUTED,
                    ..BODY
                },
                14.0,
                3.0,
            ));
        }
        // A heading stays with what follows it.
        keep_all(&mut out[start..]);
        if node.blocks.is_empty() && node.children.is_empty() {
            let text = "This topic hasn't been written yet.";
            out.extend(self.text(text, EMPTY, 14.0, 4.0));
        }
        let mut blocks = setter.blocks(&node.blocks);
        if let Some(first) = blocks.first_mut() {
            first.before = 7.0;
        }
        out.extend(blocks);
        for child in &node.children {
            self.section(setter, child, out);
        }
    }

    fn bookmark(&self, at: usize) -> Bookmark {
        let entry = &self.outline[at];
        let slug = entry.chapter.slug;
        let mut children = section_bookmarks(Some(slug), &entry.sections);
        children.extend(entry.parts.iter().map(|&part| self.bookmark(part)));
        Bookmark {
            title: entry.label(),
            key: key(Some(slug), None),
            children,
        }
    }
}

const TITLE: Style = Style::new(Face::SansBold, 24.0, INK);
const SUBHEAD: Style = label_style(MUTED);
const EMPTY: Style = Style::new(Face::SansItalic, 9.5, MUTED);

fn add_steps(outline: &[OutlineChapter], at: usize, steps: &mut Vec<Step>) {
    steps.push(Step::Chapter(at));
    for &part in &outline[at].parts {
        add_steps(outline, part, steps);
    }
}

fn section_bookmarks(chapter: Option<&str>, sections: &[Arc<OutlineSection>]) -> Vec<Bookmark> {
    sections
        .iter()
        .map(|node| Bookmark {
            title: format!("{} {}", node.number, node.section.title)
                .trim_start()
                .to_string(),
            key: key(chapter, Some(&node.slug)),
            children: section_bookmarks(chapter, &node.children),
        })
        .collect()
}

fn find_pictures(sections: &[Arc<OutlineSection>], out: &mut Vec<&'static str>) {
    for node in sections {
        for block in &node.blocks {
            if let BlockBody::Figure {
                src,
                placeholder: false,
                ..
            } = block.body
                && !out.contains(&src)
            {
                out.push(src);
            }
        }
        find_pictures(&node.children, out);
    }
}
