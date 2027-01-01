//! Which kinds of files are accepted.

use crate::shared::stored_enum;

stored_enum! {
    /// Format of a file. Web pages, SVG pictures and programs are missing on
    /// purpose: a browser could run what is inside them.
    pub enum FileFormat {
        /// JPEG picture.
        Jpeg = "jpeg",
        /// PNG picture.
        Png = "png",
        /// WebP picture.
        Webp = "webp",
        /// Picture of an iPhone.
        Heic = "heic",
        /// PDF document.
        Pdf = "pdf",
        /// Word document.
        Docx = "docx",
        /// Excel workbook.
        Xlsx = "xlsx",
        /// Table as text.
        Csv = "csv",
        /// Plain text.
        Txt = "txt",
    }
}

impl FileFormat {
    /// Every format.
    pub const ALL: [Self; 9] = [
        Self::Jpeg,
        Self::Png,
        Self::Webp,
        Self::Heic,
        Self::Pdf,
        Self::Docx,
        Self::Xlsx,
        Self::Csv,
        Self::Txt,
    ];

    /// Recognises a file by its name and its first bytes. Both have to agree, so
    /// that a file is what its name says.
    pub fn recognise(name: &str, content: &[u8]) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|format| format.fits_name(name))
            .filter(|format| format.fits_content(content))
    }

    /// Endings of names in this format, in small letters.
    pub fn endings(self) -> &'static [&'static str] {
        match self {
            Self::Jpeg => &["jpg", "jpeg"],
            Self::Png => &["png"],
            Self::Webp => &["webp"],
            Self::Heic => &["heic", "heif"],
            Self::Pdf => &["pdf"],
            Self::Docx => &["docx"],
            Self::Xlsx => &["xlsx"],
            Self::Csv => &["csv"],
            Self::Txt => &["txt"],
        }
    }

    /// Whether a name ends the way this format does.
    pub fn fits_name(self, name: &str) -> bool {
        name.rsplit_once('.').is_some_and(|(stem, ending)| {
            !stem.is_empty() && self.endings().contains(&ending.to_lowercase().as_str())
        })
    }

    fn fits_content(self, content: &[u8]) -> bool {
        match self {
            Self::Jpeg => content.starts_with(&[0xFF, 0xD8, 0xFF]),
            Self::Png => content.starts_with(b"\x89PNG\r\n\x1A\n"),
            Self::Webp => content.starts_with(b"RIFF") && content.get(8..12) == Some(b"WEBP"),
            Self::Heic => content.get(4..8) == Some(b"ftyp"),
            Self::Pdf => content.starts_with(b"%PDF-"),
            // Both are ZIP archives.
            Self::Docx | Self::Xlsx => content.starts_with(b"PK\x03\x04"),
            // Text has no mark of its own, but it never holds a zero byte.
            Self::Csv | Self::Txt => !content.contains(&0),
        }
    }

    /// Content type for browsers.
    pub fn content_type(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
            Self::Heic => "image/heic",
            Self::Pdf => "application/pdf",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Csv => "text/csv; charset=utf-8",
            Self::Txt => "text/plain; charset=utf-8",
        }
    }

    /// Whether every browser can show it. Others are downloaded.
    pub fn is_shown_in_browser(self) -> bool {
        matches!(self, Self::Jpeg | Self::Png | Self::Webp | Self::Pdf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_files_whose_name_and_content_agree() {
        for (name, content, expected) in [
            ("Rack.JPG", &b"\xFF\xD8\xFF\xE0"[..], FileFormat::Jpeg),
            ("bill.v2.pdf", b"%PDF-1.7", FileFormat::Pdf),
            ("IMG_1.heic", b"\0\0\0\x18ftypheic", FileFormat::Heic),
            ("speed.csv", b"down,up\n100,100", FileFormat::Csv),
        ] {
            assert_eq!(
                FileFormat::recognise(name, content),
                Some(expected),
                "{name}"
            );
        }
    }

    #[test]
    fn refuses_everything_else() {
        for (name, content) in [
            ("page.html", &b"<script>"[..]),
            ("logo.svg", b"<svg>"),
            ("setup.exe", b"MZ"),
            // A program that calls itself a picture.
            ("rack.jpg", b"MZ"),
            ("notes.txt", b"\0\x01"),
            (".pdf", b"%PDF-1.7"),
            ("pdf", b"%PDF-1.7"),
        ] {
            assert_eq!(FileFormat::recognise(name, content), None, "{name}");
        }
    }
}
