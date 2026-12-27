//! Painting for ferrowse: a pixel canvas, box painting, image decoding (PNG and JPEG)
//! and a PNG encoder. The encoder writes stored (uncompressed) deflate blocks.

use std::collections::HashMap;

use css::Color;
use layout::{BoxKind, LayoutBox};
use text::Font;

/// Largest image we decode, in pixels. Bounds memory for hostile files.
const MAX_IMAGE_PIXELS: u64 = 25_000_000;

/// A decoded image: RGBA8 pixels, row by row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Decoded images by their `src` attribute.
pub type Images = HashMap<String, Image>;

/// Decode a PNG or JPEG file. The format is found from the first bytes.
pub fn decode_image(bytes: &[u8]) -> Result<Image, String> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        decode_png(bytes)
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        decode_jpeg(bytes)
    } else {
        Err("unsupported image format (PNG and JPEG only)".into())
    }
}

fn decode_png(bytes: &[u8]) -> Result<Image, String> {
    let mut decoder = png::Decoder::new(bytes);
    // Palette, low bit depth and 16-bit data become 8-bit RGB or RGBA.
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| format!("png: {e}"))?;
    let (width, height) = reader.info().size();
    check_size(width, height)?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let frame = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("png: {e}"))?;
    buf.truncate(frame.buffer_size());
    let rgba = match frame.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf
            .chunks(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => buf
            .chunks(2)
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        other => return Err(format!("png: colour type {other:?} is not supported")),
    };
    Ok(Image {
        width,
        height,
        rgba,
    })
}

fn decode_jpeg(bytes: &[u8]) -> Result<Image, String> {
    let mut decoder = jpeg_decoder::Decoder::new(bytes);
    decoder.read_info().map_err(|e| format!("jpeg: {e}"))?;
    let info = decoder.info().ok_or("jpeg: no header")?;
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    check_size(width, height)?;
    let pixels = decoder.decode().map_err(|e| format!("jpeg: {e}"))?;
    let rgba = match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => pixels
            .chunks(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        jpeg_decoder::PixelFormat::L8 => pixels.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        other => return Err(format!("jpeg: pixel format {other:?} is not supported")),
    };
    Ok(Image {
        width,
        height,
        rgba,
    })
}

fn check_size(width: u32, height: u32) -> Result<(), String> {
    if u64::from(width) * u64::from(height) > MAX_IMAGE_PIXELS || width == 0 || height == 0 {
        return Err(format!("image size {width}x{height} is not allowed"));
    }
    Ok(())
}

/// RGBA8 pixels, row by row. Always at least 1x1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Canvas {
    pub fn new(width: u32, height: u32, fill: Color) -> Self {
        let (width, height) = (width.max(1), height.max(1));
        let count = width as usize * height as usize;
        let mut pixels = Vec::with_capacity(count * 4);
        for _ in 0..count {
            pixels.extend_from_slice(&[fill.r, fill.g, fill.b, 255]);
        }
        Canvas {
            width,
            height,
            pixels,
        }
    }

    /// Blend `color` over the pixel at (x, y) with coverage `alpha` (0-255). Off-canvas pixels are ignored.
    pub fn blend(&mut self, x: i64, y: i64, color: Color, alpha: u8) {
        if x < 0 || y < 0 || x >= i64::from(self.width) || y >= i64::from(self.height) {
            return;
        }
        let i = ((y as u32 * self.width + x as u32) * 4) as usize;
        let a = u32::from(alpha);
        for (dst, src) in self.pixels[i..i + 3]
            .iter_mut()
            .zip([color.r, color.g, color.b])
        {
            *dst = ((u32::from(*dst) * (255 - a) + u32::from(src) * a) / 255) as u8;
        }
    }

    /// The RGBA bytes of row `y`, or None past the bottom of the canvas.
    pub fn row(&self, y: u32) -> Option<&[u8]> {
        if y >= self.height {
            return None;
        }
        let stride = self.width as usize * 4;
        let start = y as usize * stride;
        self.pixels.get(start..start + stride)
    }

    /// Largest scroll offset that still leaves a view of `view_height` rows full of page.
    pub fn max_scroll(&self, view_height: u32) -> u32 {
        self.height.saturating_sub(view_height)
    }

    /// Fill a rectangle, clipped to the canvas.
    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let x0 = (x.round().max(0.0) as u32).min(self.width);
        let y0 = (y.round().max(0.0) as u32).min(self.height);
        let x1 = ((x + w).round().max(0.0) as u32).min(self.width);
        let y1 = ((y + h).round().max(0.0) as u32).min(self.height);
        for py in y0..y1 {
            for px in x0..x1 {
                let i = ((py * self.width + px) * 4) as usize;
                self.pixels[i..i + 4].copy_from_slice(&[color.r, color.g, color.b, 255]);
            }
        }
    }
}

/// Paint a layout tree in document order. Text is drawn with `font`, or as
/// placeholder bars when there is no font.
pub fn paint(canvas: &mut Canvas, layout_box: &LayoutBox, font: Option<&Font>, images: &Images) {
    if let Some(bg) = layout_box.background {
        canvas.fill_rect(
            layout_box.x,
            layout_box.y,
            layout_box.width,
            layout_box.height,
            bg,
        );
    }
    if let BoxKind::Line { text, color, size } = &layout_box.kind {
        match font {
            Some(font) => {
                let baseline = layout_box.y + font.ascent(*size);
                draw_text(canvas, font, text, layout_box.x, baseline, *size, *color);
            }
            None => canvas.fill_rect(
                layout_box.x,
                layout_box.y + layout_box.height * 0.3,
                layout_box.width,
                layout_box.height * 0.4,
                *color,
            ),
        }
    }
    if let BoxKind::Image { src } = &layout_box.kind {
        if let Some(image) = images.get(src) {
            draw_image(canvas, image, layout_box);
        }
    }
    for child in &layout_box.children {
        paint(canvas, child, font, images);
    }
}

/// Draw `image` scaled to the box, nearest-neighbour, blended by its alpha.
fn draw_image(canvas: &mut Canvas, image: &Image, b: &LayoutBox) {
    let (bw, bh) = (b.width.max(1.0) as u32, b.height.max(1.0) as u32);
    let (x0, y0) = (b.x as i64, b.y as i64);
    for dy in 0..bh {
        for dx in 0..bw {
            let (x, y) = (x0 + i64::from(dx), y0 + i64::from(dy));
            if x < 0 || y < 0 || x >= i64::from(canvas.width) || y >= i64::from(canvas.height) {
                continue;
            }
            let sx = (u64::from(dx) * u64::from(image.width) / u64::from(bw)) as usize;
            let sy = (u64::from(dy) * u64::from(image.height) / u64::from(bh)) as usize;
            let src = (sy * image.width as usize + sx) * 4;
            let dst = (y as usize * canvas.width as usize + x as usize) * 4;
            let a = u32::from(image.rgba[src + 3]);
            for c in 0..3 {
                let s = u32::from(image.rgba[src + c]);
                let d = u32::from(canvas.pixels[dst + c]);
                canvas.pixels[dst + c] = ((s * a + d * (255 - a)) / 255) as u8;
            }
            canvas.pixels[dst + 3] = 255;
        }
    }
}

/// Draw one line of text: each glyph's coverage is blended over the canvas.
pub fn draw_text(
    canvas: &mut Canvas,
    font: &Font,
    text: &str,
    x: f32,
    baseline: f32,
    size: f32,
    color: Color,
) {
    let mut pen = x;
    for c in text.chars() {
        let (metrics, coverage) = font.raster(c, size);
        let left = (pen + metrics.xmin as f32).round() as i64;
        let top = (baseline - (metrics.ymin as f32 + metrics.height as f32)).round() as i64;
        for row in 0..metrics.height {
            for col in 0..metrics.width {
                let alpha = coverage[row * metrics.width + col];
                if alpha > 0 {
                    canvas.blend(left + col as i64, top + row as i64, color, alpha);
                }
            }
        }
        pen += metrics.advance_width;
    }
}

/// Encode the canvas as an RGBA PNG.
pub fn encode_png(canvas: &Canvas) -> Vec<u8> {
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&canvas.width.to_be_bytes());
    ihdr.extend_from_slice(&canvas.height.to_be_bytes());
    // 8-bit depth, RGBA colour, deflate, filter method 0, no interlace.
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    write_chunk(&mut out, b"IHDR", &ihdr);

    // Each scanline is prefixed with filter type 0 (none).
    let stride = canvas.width as usize * 4;
    let mut raw = Vec::with_capacity((stride + 1) * canvas.height as usize);
    for row in canvas.pixels.chunks(stride) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    write_chunk(&mut out, b"IDAT", &zlib_stored(&raw));
    write_chunk(&mut out, b"IEND", &[]);
    out
}

fn write_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc32(kind, data).to_be_bytes());
}

/// zlib stream made of stored (uncompressed) deflate blocks.
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut blocks = data.chunks(65_535).peekable();
    while let Some(block) = blocks.next() {
        let last = blocks.peek().is_none();
        out.push(u8::from(last)); // BFINAL in bit 0, BTYPE 00 (stored)
        let len = block.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(block);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

fn crc32(kind: &[u8], data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in kind.iter().chain(data) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = Color { r: 255, g: 0, b: 0 };

    #[test]
    fn fills_only_the_rectangle() {
        let mut canvas = Canvas::new(4, 4, Color::WHITE);
        canvas.fill_rect(1.0, 1.0, 2.0, 2.0, RED);
        let pixel = |x: u32, y: u32| {
            let i = ((y * 4 + x) * 4) as usize;
            canvas.pixels[i..i + 3].to_vec()
        };
        assert_eq!(pixel(1, 1), vec![255, 0, 0]);
        assert_eq!(pixel(2, 2), vec![255, 0, 0]);
        assert_eq!(pixel(0, 0), vec![255, 255, 255]);
        assert_eq!(pixel(3, 3), vec![255, 255, 255]);
    }

    #[test]
    fn checksums_match_reference_values() {
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(crc32(b"IEND", &[]), 0xAE42_6082);
    }

    #[test]
    fn png_has_signature_size_and_end_chunk() {
        let png = encode_png(&Canvas::new(3, 2, Color::WHITE));
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        assert_eq!(&png[16..20], &3u32.to_be_bytes());
        assert_eq!(&png[20..24], &2u32.to_be_bytes());
        assert!(png.ends_with(&[0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82]));
    }

    #[test]
    fn decodes_what_the_png_encoder_writes() {
        let mut canvas = Canvas::new(3, 2, Color::WHITE);
        canvas.fill_rect(
            0.0,
            0.0,
            1.0,
            1.0,
            Color {
                r: 200,
                g: 10,
                b: 20,
            },
        );
        let image = decode_image(&encode_png(&canvas)).unwrap();
        assert_eq!((image.width, image.height), (3, 2));
        assert_eq!(image.rgba, canvas.pixels);
    }

    #[test]
    fn rejects_unknown_formats_and_bad_data() {
        assert!(decode_image(b"GIF89a").is_err());
        assert!(decode_image(&[0x89, b'P', b'N', b'G', 0, 0]).is_err());
    }
}

#[cfg(test)]
mod jpeg_tests {
    use super::*;

    #[test]
    fn decodes_a_jpeg_file() {
        let bytes = include_bytes!("../tests/data/four-by-two.jpg");
        let image = decode_image(bytes).unwrap();
        assert_eq!((image.width, image.height), (4, 2));
        // JPEG is lossy: the colour is close to the (10, 200, 30) it was saved with.
        let (r, g, b) = (image.rgba[0], image.rgba[1], image.rgba[2]);
        assert!(r < 30 && g > 170 && b < 60, "got {r},{g},{b}");
        assert_eq!(image.rgba[3], 255);
    }
}
