//! QR codes, drawn as SVG pictures, for phones to scan.

use qrcode::{EcLevel, QrCode, render::svg};

use crate::DocumentError;

/// Draws `text` as a QR code.
///
/// Black on white with the usual quiet border, so that cameras read it in a dark
/// theme too. Medium error correction copes with a smudged or glaring screen.
pub fn qr_code_svg(text: &str) -> Result<String, DocumentError> {
    let code = QrCode::with_error_correction_level(text.as_bytes(), EcLevel::M)
        .map_err(|error| DocumentError::Write(format!("QR code: {error}")))?;
    Ok(code
        .render::<svg::Color>()
        .min_dimensions(200, 200)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .quiet_zone(true)
        .build())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_an_svg_picture() {
        let svg = qr_code_svg("otpauth://totp/RouteDesk:asha%40example.com?secret=ABC").unwrap();
        assert!(svg.starts_with("<?xml"));
        assert!(svg.contains("<svg"));
    }
}
