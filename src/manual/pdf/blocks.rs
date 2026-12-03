//! Turns a manual's blocks into pieces for the page: the printed counterpart
//! of the reader's `blocks`.

use std::collections::HashMap;
use std::rc::Rc;

use super::super::model::{self, Inline, Visibility, parse_inline, plain_text};
use super::super::types::{
    AircraftName, BlockBody, CalloutTone, ChecklistItem, Manual, ManualBlock,
};
use super::file::Ref;
use super::font::{Face, Fonts};
use super::layout::{
    ACCENT, Bar, FAINT, HEIGHT, INK, LEFT, MUTED, Op, Piece, RULE, WIDTH, baseline, keep_all,
    measure, text_pieces,
};
use super::text::{Line, Rgb, Span, Style, Target, extent, wrap};

const CAUTION: Rgb = Rgb(180, 83, 9);
const WARNING: Rgb = Rgb(185, 28, 28);
const BADGE: Rgb = Rgb(3, 105, 161);

pub const BODY: Style = Style::new(Face::Sans, 9.5, INK);
pub const LEADING: f32 = 14.0;
/// Between blocks, and between paragraphs.
const GAP: f32 = 11.0;
const PARAGRAPH_GAP: f32 = 7.0;
/// How wide a figure's pixels print: a full-width drawing is 1600 across.
const FIGURE_SCALE: f32 = WIDTH / 1600.0;

/// A picture: its place in the file, or `None` if it couldn't be loaded.
pub type Pictures = HashMap<&'static str, Option<Ref>>;

/// What turning content into pieces needs to know.
pub struct Setter<'a> {
    pub fonts: &'a Fonts,
    pub manual: &'static Manual,
    pub aircraft: Option<AircraftName>,
    pub visibility: &'a Visibility,
    pub pictures: &'a Pictures,
    /// The manual's full address, e.g. `https://example.com/manual/dc10`, and
    /// the site's.
    pub base: &'a str,
    pub origin: &'a str,
    /// The chapter being set. `None` for the introduction.
    pub chapter: Option<&'static str>,
}

/// What a page or a section goes by in links and bookmarks. The
/// introduction's sections have no chapter.
pub fn key(chapter: Option<&str>, section: Option<&str>) -> String {
    let chapter = chapter.unwrap_or_default();
    section.map_or_else(|| chapter.to_string(), |s| format!("{chapter}#{s}"))
}

pub const fn label_style(color: Rgb) -> Style {
    Style {
        tracking: 0.5,
        ..Style::new(Face::SansBold, 7.5, color)
    }
}

impl Setter<'_> {
    /// Inline markup as spans: **bold**, *italic*, `code` and links.
    pub fn spans(&self, text: &str, base: Style) -> Vec<Span> {
        let mut out = Vec::new();
        self.push_spans(text, base, None, &mut out);
        out
    }

    fn push_spans(&self, text: &str, base: Style, link: Option<&Rc<Target>>, out: &mut Vec<Span>) {
        for part in parse_inline(text) {
            let style = match part {
                Inline::Text(_) => base,
                Inline::Strong(_) => Style {
                    face: base.face.bold(),
                    ..base
                },
                Inline::Em(_) => Style {
                    face: Face::SansItalic,
                    ..base
                },
                Inline::Code(_) => Style {
                    face: if base.face == base.face.bold() {
                        Face::MonoBold
                    } else {
                        Face::Mono
                    },
                    size: base.size * 0.92,
                    ..base
                },
                Inline::Link { label, target } => {
                    let (target, other) = self.target(target);
                    let style = Style {
                        color: ACCENT,
                        ..base
                    };
                    self.push_spans(label, style, Some(&Rc::new(target)), out);
                    // The reader tags links that open on another aircraft.
                    if let Some(other) = other {
                        let style = Style {
                            size: base.size * 0.85,
                            color: BADGE,
                            ..base
                        };
                        out.push(Span::new(format!("\u{a0}({other})"), style));
                    }
                    continue;
                }
            };
            out.push(Span {
                text: part.label().to_string(),
                style,
                link: link.cloned(),
            });
        }
    }

    fn target(&self, target: &str) -> (Target, Option<AircraftName>) {
        let link = model::resolve_link(
            target,
            self.base,
            self.chapter,
            self.aircraft,
            Some(self.visibility),
        );
        let local = !link.external && !target.starts_with('/');
        let key = (local && link.aircraft.is_none()).then(|| {
            let (chapter, section) = target.split_once('#').unwrap_or((target, ""));
            let chapter = Some(chapter).filter(|c| !c.is_empty()).or(self.chapter);
            key(chapter, Some(section).filter(|s| !s.is_empty()))
        });
        let url = if target.starts_with('/') && !link.external {
            format!("{}{}", self.origin, link.href)
        } else {
            link.href
        };
        (Target { key, url }, link.aircraft)
    }

    /// Every block with the space between them.
    pub fn blocks(&self, blocks: &[&'static ManualBlock]) -> Vec<Piece> {
        let mut out = Vec::new();
        let mut after_text = false;
        for block in blocks {
            let text = matches!(block.body, BlockBody::Text(_));
            let mut pieces = Vec::new();
            if let Some(label) = model::applies_to_label(self.manual, block.applies_to) {
                pieces.extend(self.badge(&label));
            }
            let start = pieces.len();
            self.block(&block.body, &mut pieces);
            // A line that leads into the next block stays with it.
            if matches!(block.body, BlockBody::Text(t) if t.ends_with(':') || t.ends_with("**")) {
                if let Some(last) = pieces.last_mut() {
                    last.keep = true;
                }
            }
            if let Some(first) = pieces.get_mut(start) {
                first.before = 3.0;
            }
            if let Some(first) = pieces.first_mut() {
                let runs_on = text && after_text && start == 0;
                first.before = if runs_on { PARAGRAPH_GAP } else { GAP };
            }
            after_text = text;
            out.extend(pieces);
        }
        out
    }

    pub fn badge(&self, label: &str) -> Vec<Piece> {
        let spans = [Span::new(label, label_style(BADGE))];
        let mut pieces = text_pieces(self.fonts, &spans, LEFT, WIDTH, 11.0, 0.0);
        keep_all(&mut pieces);
        pieces
    }

    fn title(&self, title: &str, out: &mut Vec<Piece>) {
        let spans = [Span::new(title, Style::new(Face::SansBold, 9.0, INK))];
        let mut pieces = text_pieces(self.fonts, &spans, LEFT, WIDTH, 13.0, 0.0);
        keep_all(&mut pieces);
        out.extend(pieces);
        out.push(Piece {
            keep: true,
            ..Piece::space(3.0)
        });
    }

    fn block(&self, body: &'static BlockBody, out: &mut Vec<Piece>) {
        match *body {
            BlockBody::Text(content) => out.extend(self.paragraphs(content, BODY, LEFT, WIDTH)),
            BlockBody::Callout {
                tone,
                title,
                content,
            } => self.callout(tone, title, content, out),
            BlockBody::List { ordered, items } => self.list(ordered, items, out),
            BlockBody::Checklist { title, items } => self.checklist(title, items, out),
            BlockBody::Table {
                title,
                columns,
                rows,
                dense,
            } => self.table(title, columns, rows, dense, out),
            BlockBody::Figure {
                src,
                alt,
                title,
                caption,
                width,
                height,
                placeholder,
            } => {
                if let Some(title) = title {
                    self.title(title, out);
                }
                let size = (width.unwrap_or(1600), height.unwrap_or(900));
                if placeholder {
                    self.no_picture("Picture to come", alt, out);
                } else {
                    match self.pictures.get(src) {
                        Some(&Some(picture)) => out.push(figure(picture, size)),
                        _ => self.no_picture("This picture couldn't be loaded", alt, out),
                    }
                }
                if let Some(caption) = caption {
                    // The caption stays with its picture.
                    if let Some(picture) = out.last_mut() {
                        picture.keep = true;
                    }
                    let spans = self.spans(caption, Style::new(Face::Sans, 8.5, MUTED));
                    let mut lines = text_pieces(self.fonts, &spans, LEFT, WIDTH, 12.0, 5.0);
                    let last = lines.len() - 1;
                    keep_all(&mut lines[..last]);
                    out.extend(lines);
                }
            }
        }
    }

    /// A blank line starts a paragraph; a single newline is a line break.
    pub fn paragraphs(&self, text: &str, style: Style, x: f32, width: f32) -> Vec<Piece> {
        let mut out: Vec<Piece> = Vec::new();
        let mut lines: Vec<&str> = Vec::new();
        let mut flush = |lines: &mut Vec<&str>| {
            if !lines.is_empty() {
                let spans = self.spans(&lines.join("\n"), style);
                let before = if out.is_empty() { 0.0 } else { PARAGRAPH_GAP };
                out.extend(text_pieces(self.fonts, &spans, x, width, LEADING, before));
                lines.clear();
            }
        };
        for line in text.trim().split('\n') {
            if line.trim().is_empty() {
                flush(&mut lines);
            } else {
                lines.push(line);
            }
        }
        flush(&mut lines);
        out
    }

    fn callout(&self, tone: CalloutTone, title: Option<&str>, content: &str, out: &mut Vec<Piece>) {
        let (label, color, weight) = match tone {
            CalloutTone::Note => ("NOTE", ACCENT, 1.2),
            CalloutTone::Caution => ("CAUTION", CAUTION, 2.0),
            CalloutTone::Warning => ("WARNING", WARNING, 3.0),
        };
        let mut head = vec![Span::new(label, label_style(color))];
        if let Some(title) = title {
            let style = Style::new(Face::SansBold, 8.5, color);
            head.push(Span::new(format!("  {title}"), style));
        }
        let (x, width) = (LEFT + 12.0, WIDTH - 12.0);
        let mut pieces = text_pieces(self.fonts, &head, x, width, 13.0, 0.0);
        keep_all(&mut pieces);
        pieces.extend(self.paragraphs(content, BODY, x, width));
        for (i, piece) in pieces.iter_mut().enumerate() {
            piece.bar = Some(Bar {
                width: weight,
                color,
                joined: i > 0,
            });
        }
        out.extend(pieces);
    }

    fn list(&self, ordered: bool, items: &[&str], out: &mut Vec<Piece>) {
        let marker = if ordered {
            Style::new(Face::Mono, 8.5, ACCENT)
        } else {
            Style::new(Face::SansBold, 9.5, ACCENT)
        };
        let widest = measure(self.fonts, marker, &format!("{}.", items.len()));
        let indent = if ordered {
            (widest + 7.0).max(18.0)
        } else {
            14.0
        };
        for (i, item) in items.iter().enumerate() {
            let spans = self.spans(item, BODY);
            let before = if i == 0 { 0.0 } else { 3.0 };
            let mut lines = text_pieces(
                self.fonts,
                &spans,
                LEFT + indent,
                WIDTH - indent,
                LEADING,
                before,
            );
            let text = if ordered {
                format!("{}.", i + 1)
            } else {
                "•".to_string()
            };
            let x = if ordered {
                LEFT + indent - 7.0 - measure(self.fonts, marker, &text)
            } else {
                LEFT + 4.0
            };
            lines[0].ops.push(Op::Text {
                x,
                y: baseline(LEADING, BODY.size),
                line: self.line(&text, marker),
            });
            // Never just one item before a page break or after it.
            if i == 0 || i + 2 == items.len() {
                let last = lines.len() - 1;
                lines[last].keep = i + 1 < items.len();
            }
            out.extend(lines);
        }
    }

    /// Text known to fit on one line.
    fn line(&self, text: &str, style: Style) -> Line {
        let spans = [Span::new(text, style)];
        wrap(self.fonts, &spans, f32::MAX).swap_remove(0)
    }

    fn checklist(
        &self,
        title: Option<&str>,
        items: &'static [ChecklistItem],
        out: &mut Vec<Piece>,
    ) {
        const INSET: f32 = 5.0;
        const DOTS: f32 = 26.0;
        let crew_style = Style::new(Face::Mono, 7.5, MUTED);
        let crew = |entry: &ChecklistItem| entry.crew.map(|crew| format!("({crew})"));
        let crew_width = items
            .iter()
            .filter_map(crew)
            .map(|text| measure(self.fonts, crew_style, &text) + 8.0)
            .fold(0.0, f32::max);
        let repeat = title.map(|title| {
            let style = Style::new(Face::SansItalic, 8.5, MUTED);
            Rc::new(Piece {
                height: 18.0,
                ops: vec![Op::Text {
                    x: LEFT,
                    y: baseline(13.0, 8.5),
                    line: self.line(&format!("{title} (continued)"), style),
                }],
                ..Piece::default()
            })
        });
        if let Some(title) = title {
            self.title(title, out);
        }
        out.push(Piece {
            keep: true,
            ..Piece::rule(0.0, 0.8, MUTED)
        });
        out.push(Piece {
            keep: true,
            ..Piece::space(3.0)
        });
        let count = items.len();
        for (i, entry) in items.iter().enumerate() {
            let (x, right) = (LEFT + INSET, LEFT + WIDTH - INSET);
            let action_right = right - crew_width;
            let room = action_right - x - DOTS;
            let color = if entry.memory { INK } else { BODY.color };
            let (item_face, action_face) = if entry.memory {
                (Face::SansBold, Face::MonoBold)
            } else {
                (Face::Sans, Face::Mono)
            };
            let item = self.spans(entry.item, Style::new(item_face, 9.5, color));
            let action = self.spans(entry.action, Style::new(action_face, 8.5, ACCENT));
            let (_, item_wide) = extent(self.fonts, &item);
            let (_, action_wide) = extent(self.fonts, &action);
            // The action gets what the item leaves, but never less than half.
            let action_room = (room - item_wide).max(room * 0.5).min(action_wide + 0.1);
            let item_lines = wrap(self.fonts, &item, room - action_room);
            let action_lines = wrap(self.fonts, &action, action_room);

            let leading = 13.0;
            let pad = if entry.memory { 3.0 } else { 1.5 };
            let first = item_lines.len() - 1;
            #[expect(clippy::cast_precision_loss, reason = "a few lines at most")]
            let at = |line: usize| (line as f32).mul_add(leading, pad + baseline(leading, 9.5));
            #[expect(clippy::cast_precision_loss, reason = "a few lines at most")]
            let height = (first + action_lines.len()) as f32 * leading + 2.0 * pad;
            let mut ops = Vec::new();
            if entry.memory {
                ops.push(Op::Frame {
                    x: LEFT,
                    y: 0.0,
                    width: WIDTH,
                    height,
                    color: WARNING,
                    dashed: false,
                });
            }
            ops.push(Op::Leader {
                x: x + item_lines[first].width + 5.0,
                to: action_right - action_lines[0].width - 5.0,
                y: at(first),
            });
            for (n, line) in item_lines.into_iter().enumerate() {
                ops.push(Op::Text { x, y: at(n), line });
            }
            for (n, line) in action_lines.into_iter().enumerate() {
                ops.push(Op::Text {
                    x: action_right - line.width,
                    y: at(first + n),
                    line,
                });
            }
            if let Some(text) = crew(entry) {
                let line = self.line(&text, crew_style);
                ops.push(Op::Text {
                    x: right - line.width,
                    y: at(first),
                    line,
                });
            }
            out.push(Piece {
                before: if entry.memory && i > 0 { 2.0 } else { 0.0 },
                height,
                keep: i == 0 || i + 2 >= count,
                ops,
                repeat: repeat.clone(),
                ..Piece::default()
            });
        }
        out.push(Piece::rule(3.0, 0.8, MUTED));
    }

    fn table(
        &self,
        title: Option<&str>,
        columns: &[&str],
        rows: &'static [&'static [&'static str]],
        dense: bool,
        out: &mut Vec<Piece>,
    ) {
        let count = rows.iter().map(|row| row.len()).max().unwrap_or(0);
        let count = count.max(columns.len());
        if count == 0 {
            return;
        }
        // Smaller type if the columns can't hold their longest words.
        let mut size: f32 = if dense { 7.5 } else { 8.5 };
        let (widths, gap) = loop {
            let gap = size * 1.2;
            let room = gap.mul_add(-f32::from(u16::try_from(count - 1).unwrap_or(0)), WIDTH);
            let (widths, fits) = self.columns(columns, rows, count, size, room);
            if fits || size <= 5.5 {
                break (widths, gap);
            }
            size -= 0.5;
        };
        let leading = (size * 1.4).round();
        let pad = if dense { 2.5 } else { 3.5 };
        let cells = |row: &[&str], style: Style| -> Vec<(f32, Vec<Line>)> {
            let mut x = LEFT;
            widths
                .iter()
                .enumerate()
                .map(|(i, width)| {
                    let spans = self.spans(row.get(i).copied().unwrap_or_default(), style);
                    let cell = (x, wrap(self.fonts, &spans, *width));
                    x += width + gap;
                    cell
                })
                .collect()
        };

        if let Some(title) = title {
            self.title(title, out);
        }
        out.push(Piece {
            keep: true,
            ..Piece::rule(0.0, 0.8, MUTED)
        });
        let head = columns.iter().any(|c| !c.trim().is_empty()).then(|| {
            let style = Style::new(Face::SansBold, size, MUTED);
            let mut piece = row_piece(&cells(columns, style), size, leading, pad);
            piece.keep = true;
            piece
        });
        let repeat = head.as_ref().map(|head| {
            // On a new page the headings bring their rule with them.
            let mut head = head.clone();
            head.ops.push(Op::Fill {
                x: LEFT,
                y: 0.0,
                width: WIDTH,
                height: 0.8,
                color: MUTED,
            });
            Rc::new(head)
        });
        out.extend(head);

        let last = rows.len().saturating_sub(1);
        let mut first = true;
        for (i, row) in rows.iter().enumerate() {
            let cells = cells(row, Style::new(Face::Sans, size, INK));
            let whole = row_piece(&cells, size, leading, pad);
            let mut pieces = if whole.height < HEIGHT / 4.0 {
                vec![whole]
            } else {
                sliced_row(&cells, size, leading, pad)
            };
            for piece in &mut pieces {
                piece.repeat.clone_from(&repeat);
            }
            // Never just one row before a page break or after it.
            let n = pieces.len();
            if first && n == 1 && i < last || i + 1 == last && n == 1 {
                pieces[0].keep = true;
            }
            first = false;
            out.extend(pieces);
        }
        if let Some(bottom) = out.last_mut() {
            bottom.ops.push(Op::Fill {
                x: LEFT,
                y: bottom.height - 0.5,
                width: WIDTH,
                height: 0.8,
                color: MUTED,
            });
        }
    }

    /// Column widths the way a browser sets them: each gets its natural width
    /// if they all fit, and otherwise a share between that and its longest
    /// word. Also whether every word fits.
    fn columns(
        &self,
        columns: &[&str],
        rows: &[&[&str]],
        count: usize,
        size: f32,
        room: f32,
    ) -> (Vec<f32>, bool) {
        let mut narrow = vec![0.0_f32; count];
        let mut wide = vec![1.0_f32; count];
        let head = Style::new(Face::SansBold, size, MUTED);
        let body = Style::new(Face::Sans, size, INK);
        for (row, style) in std::iter::once((columns, head)).chain(rows.iter().map(|&r| (r, body)))
        {
            for (i, text) in row.iter().enumerate() {
                let (min, max) = extent(self.fonts, &self.spans(text, style));
                narrow[i] = narrow[i].max(min + 0.1);
                wide[i] = wide[i].max(max + 0.1);
            }
        }
        let least: f32 = narrow.iter().sum();
        let most: f32 = wide.iter().sum();
        let widths = if most <= room {
            wide.iter().map(|w| w * room / most).collect()
        } else if least <= room {
            let share = (room - least) / (most - least);
            narrow
                .iter()
                .zip(&wide)
                .map(|(min, max)| (max - min).mul_add(share, *min))
                .collect()
        } else {
            narrow.iter().map(|w| w * room / least).collect()
        };
        (widths, least <= room)
    }

    /// Stands in for a picture that isn't there.
    fn no_picture(&self, label: &str, alt: &str, out: &mut Vec<Piece>) {
        const PAD: f32 = 10.0;
        let mut spans = vec![Span::new(format!("{label}\n"), label_style(MUTED))];
        spans.push(Span::new(
            plain_text(alt),
            Style::new(Face::Sans, 8.5, MUTED),
        ));
        let mut y = PAD;
        let mut ops = Vec::new();
        for line in wrap(self.fonts, &spans, WIDTH - 2.0 * PAD) {
            ops.push(Op::Text {
                x: LEFT + PAD,
                y: y + baseline(12.0, 8.5),
                line,
            });
            y += 12.0;
        }
        ops.push(Op::Frame {
            x: LEFT,
            y: 0.0,
            width: WIDTH,
            height: y + PAD,
            color: FAINT,
            dashed: true,
        });
        out.push(Piece {
            height: y + PAD,
            ops,
            ..Piece::default()
        });
    }
}

#[expect(clippy::cast_precision_loss, reason = "pixel sizes are small")]
fn figure(picture: Ref, (width, height): (u32, u32)) -> Piece {
    let ratio = height as f32 / width as f32;
    let mut width = (width as f32 * FIGURE_SCALE).min(WIDTH);
    // Leaves room for a title and a caption.
    width = width.min((HEIGHT - 110.0) / ratio);
    let height = width * ratio;
    Piece {
        height,
        shrink: Some(0.78),
        ops: vec![Op::Picture {
            x: LEFT,
            y: 0.0,
            width,
            height,
            picture,
        }],
        ..Piece::default()
    }
}

/// A table row in one piece, with the rule under it.
fn row_piece(cells: &[(f32, Vec<Line>)], size: f32, leading: f32, pad: f32) -> Piece {
    let count = cells
        .iter()
        .map(|(_, lines)| lines.len())
        .max()
        .unwrap_or(1);
    #[expect(clippy::cast_precision_loss, reason = "a few hundred lines at most")]
    let height = (count as f32).mul_add(leading, 2.0 * pad);
    let mut ops = vec![row_rule(height)];
    for (x, lines) in cells {
        let mut y = pad + baseline(leading, size);
        for line in lines {
            ops.push(Op::Text {
                x: *x,
                y,
                line: line.clone(),
            });
            y += leading;
        }
    }
    Piece {
        height,
        ops,
        ..Piece::default()
    }
}

/// A long row, a piece to each line, so it can run onto another page.
fn sliced_row(cells: &[(f32, Vec<Line>)], size: f32, leading: f32, pad: f32) -> Vec<Piece> {
    let count = cells
        .iter()
        .map(|(_, lines)| lines.len())
        .max()
        .unwrap_or(1);
    (0..count)
        .map(|n| {
            let top = if n == 0 { pad } else { 0.0 };
            let bottom = if n + 1 == count { pad } else { 0.0 };
            let height = top + leading + bottom;
            let mut ops: Vec<Op> = cells
                .iter()
                .filter_map(|(x, lines)| {
                    Some(Op::Text {
                        x: *x,
                        y: top + baseline(leading, size),
                        line: lines.get(n)?.clone(),
                    })
                })
                .collect();
            if n + 1 == count {
                ops.push(row_rule(height));
            }
            Piece {
                height,
                keep: n < 2 || (n + 3 > count && n + 1 < count),
                ops,
                ..Piece::default()
            }
        })
        .collect()
}

const fn row_rule(height: f32) -> Op {
    Op::Fill {
        x: LEFT,
        y: height - 0.5,
        width: WIDTH,
        height: 0.5,
        color: RULE,
    }
}
