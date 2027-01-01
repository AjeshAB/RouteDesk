//! Headers of an answer that is a file.

use std::fmt::Write;

use axum::http::{HeaderName, header};

/// Says what the file is called and whether the browser shows or saves it.
///
/// Names can hold any letters. Headers cannot, so the name is sent in the
/// encoded form of RFC 6266, which every browser understands.
pub fn file_headers(name: &str, content_type: &str, is_shown: bool) -> [(HeaderName, String); 3] {
    let disposition = if is_shown { "inline" } else { "attachment" };
    [
        (header::CONTENT_TYPE, content_type.to_owned()),
        (
            header::CONTENT_DISPOSITION,
            format!("{disposition}; filename*=UTF-8''{}", encoded(name)),
        ),
        // The browser must not guess another type and run what it finds.
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
    ]
}

/// Writes everything but plain letters, digits and a few signs as `%XX`.
fn encoded(name: &str) -> String {
    let mut text = String::with_capacity(name.len());
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.".contains(&byte) {
            text.push(char::from(byte));
        } else {
            // Writing to a string cannot fail.
            let _ = write!(text, "%{byte:02X}");
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_cannot_break_out_of_the_header() {
        let [_, (_, disposition), _] = file_headers("a \"b\";\r\né.pdf", "application/pdf", true);
        assert_eq!(
            disposition,
            "inline; filename*=UTF-8''a%20%22b%22%3B%0D%0A%C3%A9.pdf"
        );
    }
}
