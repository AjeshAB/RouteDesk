//! Pages that fill from top to bottom.

use krilla::{
    Document,
    color::rgb,
    geom::{PathBuilder, Point},
    metadata::Metadata,
    page::PageSettings,
    paint::{Fill, Stroke},
    surface::Surface,
    text::TextDirection,
};

use super::Fonts;
use crate::DocumentError;

const WIDTH: f32 = 595.0;
const HEIGHT: f32 = 842.0;
/// Left edge of the text, in points from the left side of the page.
pub(crate) const LEFT: f32 = 42.0;
/// Right edge of the text.
pub(crate) const RIGHT: f32 = WIDTH - 42.0;
/// Lowest point for text. The page number goes below it.
const BOTTOM: f32 = HEIGHT - 56.0;
const TOP: f32 = 48.0;

/// Which side of text stands at the given position.
#[derive(Clone, Copy)]
pub(crate) enum Align {
    /// The text starts there.
    Left,
    /// The text ends there.
    Right,
}

/// How text looks.
#[derive(Clone, Copy)]
pub(crate) struct Style {
    /// Size in points.
    pub(crate) size: f32,
    /// Whether it is bold.
    pub(crate) is_bold: bool,
    /// Whether it is grey.
    pub(crate) is_muted: bool,
}

impl Style {
    /// Normal text.
    pub(crate) const BODY: Self = Self {
        size: 9.0,
        is_bold: false,
        is_muted: false,
    };
    /// Text that matters.
    pub(crate) const STRONG: Self = Self {
        is_bold: true,
        ..Self::BODY
    };
    /// Labels and remarks.
    pub(crate) const SMALL: Self = Self {
        size: 7.5,
        is_bold: false,
        is_muted: true,
    };
    /// The name of the document.
    pub(crate) const TITLE: Self = Self {
        size: 18.0,
        is_bold: true,
        is_muted: false,
    };

    /// Distance to the next line.
    pub(crate) fn line_height(self) -> f32 {
        self.size * 1.4
    }
}

enum Mark {
    Text {
        x: f32,
        baseline: f32,
        style: Style,
        text: String,
    },
    Rule {
        y: f32,
    },
}

/// Collects what is drawn. Nothing is written before the end, because only then
/// it is known how many pages there are.
pub(crate) struct Canvas<'a> {
    /// The fonts.
    pub(crate) fonts: &'a Fonts,
    /// Where the next thing goes, in points from the top of the page.
    pub(crate) y: f32,
    pages: Vec<Vec<Mark>>,
}

impl<'a> Canvas<'a> {
    /// Starts with one empty page.
    pub(crate) fn new(fonts: &'a Fonts) -> Self {
        Self {
            fonts,
            y: TOP,
            pages: vec![Vec::new()],
        }
    }

    /// Goes on at the top of a new page.
    pub(crate) fn new_page(&mut self) {
        self.pages.push(Vec::new());
        self.y = TOP;
    }

    /// Whether `height` points still fit on this page.
    pub(crate) fn has_room(&self, height: f32) -> bool {
        self.y + height <= BOTTOM
    }

    /// Starts a new page unless `height` points still fit.
    pub(crate) fn need_room(&mut self, height: f32) {
        if !self.has_room(height) {
            self.new_page();
        }
    }

    fn draw(&mut self, mark: Mark) {
        if let Some(page) = self.pages.last_mut() {
            page.push(mark);
        }
    }

    /// Writes one line of text with its top at `y`.
    pub(crate) fn text_at(&mut self, x: f32, y: f32, align: Align, style: Style, text: &str) {
        let x = match align {
            Align::Left => x,
            Align::Right => x - self.fonts.width(text, style.size, style.is_bold),
        };
        self.draw(Mark::Text {
            x,
            baseline: y + style.size,
            style,
            text: text.to_owned(),
        });
    }

    /// Writes text in a column with its top at `y`. Returns where it ends.
    pub(crate) fn column(&mut self, x: f32, y: f32, width: f32, style: Style, text: &str) -> f32 {
        let mut y = y;
        for line in self.fonts.wrap(text, style.size, style.is_bold, width) {
            self.text_at(x, y, Align::Left, style, &line);
            y += style.line_height();
        }
        y
    }

    /// Draws a thin line over the width of the page.
    pub(crate) fn rule(&mut self) {
        self.draw(Mark::Rule { y: self.y });
    }

    /// Writes the file. `footer` stands at the bottom of each page, next to the
    /// page number.
    pub(crate) fn finish(mut self, title: &str, footer: &str) -> Result<Vec<u8>, DocumentError> {
        let count = self.pages.len();
        let pages = std::mem::take(&mut self.pages);
        let mut document = Document::new();
        document.set_metadata(Metadata::new().title(title.to_owned()));
        for (index, mut marks) in pages.into_iter().enumerate() {
            let number = format!("Page {} of {count}", index + 1);
            let width = self
                .fonts
                .width(&number, Style::SMALL.size, Style::SMALL.is_bold);
            let baseline = HEIGHT - 30.0;
            for (x, text) in [(LEFT, footer.to_owned()), (RIGHT - width, number)] {
                marks.push(Mark::Text {
                    x,
                    baseline,
                    style: Style::SMALL,
                    text,
                });
            }
            let settings = PageSettings::from_wh(WIDTH, HEIGHT)
                .ok_or_else(|| DocumentError::Write("page size".to_owned()))?;
            let mut page = document.start_page_with(settings);
            let mut surface = page.surface();
            for mark in marks {
                draw(&mut surface, self.fonts, mark);
            }
            surface.finish();
            page.finish();
        }
        document
            .finish()
            .map_err(|error| DocumentError::Write(format!("{error:?}")))
    }
}

fn draw(surface: &mut Surface<'_>, fonts: &Fonts, mark: Mark) {
    match mark {
        Mark::Text {
            x,
            baseline,
            style,
            text,
        } => {
            let shade = if style.is_muted { 95 } else { 20 };
            surface.set_stroke(None);
            surface.set_fill(Some(Fill {
                paint: rgb::Color::new(shade, shade, shade).into(),
                ..Fill::default()
            }));
            surface.draw_text(
                Point::from_xy(x, baseline),
                fonts.font(style.is_bold),
                style.size,
                &text,
                false,
                TextDirection::Auto,
            );
        }
        Mark::Rule { y } => {
            let mut line = PathBuilder::new();
            line.move_to(LEFT, y);
            line.line_to(RIGHT, y);
            if let Some(path) = line.finish() {
                surface.set_fill(None);
                surface.set_stroke(Some(Stroke {
                    paint: rgb::Color::new(200, 200, 200).into(),
                    width: 0.6,
                    ..Stroke::default()
                }));
                surface.draw_path(&path);
            }
        }
    }
}
