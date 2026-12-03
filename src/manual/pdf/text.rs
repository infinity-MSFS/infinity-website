//! Sets text: styled spans in, measured lines out.

use std::rc::Rc;

use super::font::{Face, Fonts};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub face: Face,
    pub size: f32,
    pub color: Rgb,
    /// Extra space after each character, for small capitals.
    pub tracking: f32,
}

impl Style {
    pub const fn new(face: Face, size: f32, color: Rgb) -> Self {
        Self {
            face,
            size,
            color,
            tracking: 0.0,
        }
    }
}

/// Where a link leads.
#[derive(Debug, PartialEq, Eq)]
pub struct Target {
    /// The page or section it points at, if the PDF might hold it.
    pub key: Option<String>,
    /// The address to open otherwise.
    pub url: String,
}

#[derive(Clone, Debug)]
pub struct Span {
    pub text: String,
    pub style: Style,
    pub link: Option<Rc<Target>>,
}

impl Span {
    pub fn new(text: impl Into<String>, style: Style) -> Self {
        Self {
            text: text.into(),
            style,
            link: None,
        }
    }
}

/// Part of a line in one style.
#[derive(Clone, Debug)]
pub struct Run {
    pub text: String,
    pub style: Style,
    pub link: Option<Rc<Target>>,
    pub x: f32,
    pub width: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Line {
    pub runs: Vec<Run>,
    pub width: f32,
}

/// Letters of one word that share a span.
struct Piece {
    span: usize,
    text: String,
    width: f32,
}

#[derive(Default)]
struct Word {
    pieces: Vec<Piece>,
    width: f32,
    /// The span whose space comes before it, unless it starts a line.
    gap: Option<usize>,
}

impl Word {
    fn push(&mut self, span: usize, c: char, width: f32) {
        self.width += width;
        match self.pieces.last_mut().filter(|p| p.span == span) {
            Some(piece) => {
                piece.text.push(c);
                piece.width += width;
            }
            None => self.pieces.push(Piece {
                span,
                text: c.to_string(),
                width,
            }),
        }
    }
}

enum Token {
    Word(Word),
    Break,
}

fn char_width(fonts: &Fonts, style: Style, c: char) -> f32 {
    fonts.char_width(style.face, style.size, c) + style.tracking
}

fn tokens(fonts: &Fonts, spans: &[Span]) -> Vec<Token> {
    let mut out = Vec::new();
    let mut word = Word::default();
    for (i, span) in spans.iter().enumerate() {
        for c in span.text.chars() {
            if matches!(c, ' ' | '\t' | '\n') {
                let done = std::mem::take(&mut word);
                if !done.pieces.is_empty() {
                    out.push(Token::Word(done));
                }
                if c == '\n' {
                    out.push(Token::Break);
                } else {
                    word.gap = Some(i);
                }
                continue;
            }
            let width = char_width(fonts, span.style, c);
            word.push(i, c, width);
        }
    }
    if !word.pieces.is_empty() {
        out.push(Token::Word(word));
    }
    out
}

/// The narrowest these can be set without breaking a word, and the width they
/// take without wrapping.
pub fn extent(fonts: &Fonts, spans: &[Span]) -> (f32, f32) {
    let (mut narrow, mut wide, mut line) = (0.0_f32, 0.0_f32, 0.0_f32);
    for token in tokens(fonts, spans) {
        match token {
            Token::Break => line = 0.0,
            Token::Word(word) => {
                narrow = narrow.max(word.width);
                if line > 0.0 {
                    line += word
                        .gap
                        .map_or(0.0, |g| char_width(fonts, spans[g].style, ' '));
                }
                line += word.width;
                wide = wide.max(line);
            }
        }
    }
    (narrow, wide)
}

pub fn wrap(fonts: &Fonts, spans: &[Span], width: f32) -> Vec<Line> {
    let mut lines = vec![Line::default()];
    for token in tokens(fonts, spans) {
        let mut word = match token {
            Token::Break => {
                lines.push(Line::default());
                continue;
            }
            Token::Word(word) => word,
        };
        let gap = word
            .gap
            .map_or(0.0, |g| char_width(fonts, spans[g].style, ' '));
        let line = lines.last_mut().expect("there is always a line");
        let used = if line.runs.is_empty() {
            0.0
        } else {
            line.width + gap
        };
        if used + word.width <= width + 0.01 {
            place(line, spans, &word, gap);
            continue;
        }
        if !line.runs.is_empty() {
            lines.push(Line::default());
        }
        // A word wider than the line: break it, after a slash or a hyphen if
        // there is one.
        while word.width > width + 0.01 {
            let (head, rest) = split(fonts, spans, &word, width);
            place(lines.last_mut().expect("just pushed"), spans, &head, 0.0);
            lines.push(Line::default());
            word = rest;
        }
        place(lines.last_mut().expect("just pushed"), spans, &word, 0.0);
    }
    lines
}

fn place(line: &mut Line, spans: &[Span], word: &Word, gap: f32) {
    for (i, piece) in word.pieces.iter().enumerate() {
        let span = &spans[piece.span];
        let gap = if i == 0 && !line.runs.is_empty() {
            gap
        } else {
            0.0
        };
        // The space belongs to the run before it, so copied text keeps it.
        if gap > 0.0
            && let Some(last) = line.runs.last_mut()
        {
            last.text.push(' ');
        }
        line.width += gap;
        match line
            .runs
            .last_mut()
            .filter(|run| run.style == span.style && run.link == span.link)
        {
            Some(run) => {
                run.text.push_str(&piece.text);
                run.width = line.width + piece.width - run.x;
            }
            None => line.runs.push(Run {
                text: piece.text.clone(),
                style: span.style,
                link: span.link.clone(),
                x: line.width,
                width: piece.width,
            }),
        }
        line.width += piece.width;
    }
}

/// The part of a word that fits `width`, and the rest.
fn split(fonts: &Fonts, spans: &[Span], word: &Word, width: f32) -> (Word, Word) {
    let chars: Vec<(usize, char, f32)> = word
        .pieces
        .iter()
        .flat_map(|p| {
            let style = spans[p.span].style;
            p.text
                .chars()
                .map(move |c| (p.span, c, char_width(fonts, style, c)))
        })
        .collect();
    let mut used = 0.0;
    let fits = chars
        .iter()
        .take_while(|(_, _, w)| {
            used += w;
            used <= width
        })
        .count()
        .clamp(1, chars.len() - 1);
    let at = chars[..fits]
        .iter()
        .rposition(|(_, c, _)| matches!(c, '/' | '-' | '–' | ',' | '_' | '·'))
        .map_or(fits, |i| i + 1);
    let collect = |chars: &[(usize, char, f32)]| {
        let mut out = Word::default();
        for &(span, c, width) in chars {
            out.push(span, c, width);
        }
        out
    };
    (collect(&chars[..at]), collect(&chars[at..]))
}
