//! The fonts inside the program, and how wide text is in them.

use krilla::text::Font;
use ttf_parser::Face;

use crate::DocumentError;

const REGULAR: &[u8] = include_bytes!("../../fonts/NotoSans-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../../fonts/NotoSans-Bold.ttf");

/// A regular and a bold font.
pub(crate) struct Fonts {
    regular: Typeface,
    bold: Typeface,
}

struct Typeface {
    font: Font,
    face: Face<'static>,
}

impl Typeface {
    fn load(data: &'static [u8]) -> Result<Self, DocumentError> {
        Ok(Self {
            font: Font::new(data.into(), 0).ok_or(DocumentError::Font)?,
            face: Face::parse(data, 0).map_err(|_| DocumentError::Font)?,
        })
    }
}

impl Fonts {
    /// Reads the fonts.
    pub(crate) fn load() -> Result<Self, DocumentError> {
        Ok(Self {
            regular: Typeface::load(REGULAR)?,
            bold: Typeface::load(BOLD)?,
        })
    }

    fn typeface(&self, is_bold: bool) -> &Typeface {
        if is_bold { &self.bold } else { &self.regular }
    }

    /// The font to draw with.
    pub(crate) fn font(&self, is_bold: bool) -> Font {
        self.typeface(is_bold).font.clone()
    }

    /// Width of text in points.
    pub(crate) fn width(&self, text: &str, size: f32, is_bold: bool) -> f32 {
        let face = &self.typeface(is_bold).face;
        let units: f32 = text
            .chars()
            .map(|letter| {
                let glyph = face.glyph_index(letter).unwrap_or_default();
                f32::from(face.glyph_hor_advance(glyph).unwrap_or(0))
            })
            .sum();
        units * size / f32::from(face.units_per_em())
    }

    /// Cuts text into lines of at most `width` points. Breaks between words, or
    /// inside a word that is too long by itself.
    pub(crate) fn wrap(&self, text: &str, size: f32, is_bold: bool, width: f32) -> Vec<String> {
        let fits = |line: &str| self.width(line, size, is_bold) <= width;
        let mut lines = Vec::new();
        for paragraph in text.lines() {
            let mut line = String::new();
            for word in paragraph.split_whitespace() {
                let longer = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if fits(&longer) {
                    line = longer;
                    continue;
                }
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                for letter in word.chars() {
                    line.push(letter);
                    if !fits(&line) && line.chars().count() > 1 {
                        line.pop();
                        lines.push(std::mem::take(&mut line));
                        line.push(letter);
                    }
                }
            }
            lines.push(line);
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapped_lines_fit_and_lose_nothing() {
        let fonts = Fonts::load().unwrap();
        let text = "Internet plan for a site with averyveryverylongwordwithoutanyspace inside";
        let lines = fonts.wrap(text, 9.0, false, 80.0);
        assert!(lines.len() > 3);
        assert!(
            lines
                .iter()
                .all(|line| fonts.width(line, 9.0, false) <= 80.0)
        );
        let letters = |text: &str| text.replace(' ', "");
        assert_eq!(letters(&lines.join("")), letters(text));
    }
}
