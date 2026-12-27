//! Fonts for ferrowse, built on fontdue (used under its MIT option).
//! No font is bundled. A font comes from a path given on the command line,
//! or from the first common system font found for this OS.

use std::path::Path;

use layout::TextMeasure;

/// Common font files, tried in order. Covers Linux, macOS and Windows.
const SYSTEM_FONTS: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "/Library/Fonts/Arial.ttf",
    "/system/fonts/Roboto-Regular.ttf",
    r"C:\Windows\Fonts\arial.ttf",
    r"C:\Windows\Fonts\segoeui.ttf",
];

pub struct Font {
    inner: fontdue::Font,
}

impl Font {
    pub fn from_bytes(bytes: &[u8]) -> Result<Font, String> {
        fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
            .map(|inner| Font { inner })
            .map_err(|e| e.to_string())
    }

    pub fn load(path: &Path) -> Result<Font, String> {
        let bytes =
            std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        Font::from_bytes(&bytes).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The first system font that loads, if any.
    pub fn system() -> Option<Font> {
        SYSTEM_FONTS
            .iter()
            .find_map(|path| Font::load(Path::new(path)).ok())
    }

    /// Coverage bitmap and metrics for one character at `size` px.
    pub fn raster(&self, c: char, size: f32) -> (fontdue::Metrics, Vec<u8>) {
        self.inner.rasterize(c, size)
    }

    /// Distance from the top of a line to the baseline, in px.
    pub fn ascent(&self, size: f32) -> f32 {
        self.inner
            .horizontal_line_metrics(size)
            .map_or(size * 0.8, |m| m.ascent)
    }
}

impl TextMeasure for Font {
    fn width(&self, text: &str, size: f32) -> f32 {
        // Shortcut: advances only, no kerning. Add kerning when layout needs it.
        text.chars()
            .map(|c| self.inner.metrics(c, size).advance_width)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bytes_that_are_not_a_font() {
        assert!(Font::from_bytes(b"not a font").is_err());
    }

    #[test]
    fn missing_file_reports_the_path() {
        let err = Font::load(Path::new("/nonexistent/ferrowse.ttf"))
            .err()
            .unwrap();
        assert!(err.contains("ferrowse.ttf"));
    }
}
