//! Desktop window for ferrowse, built on minifb (used under its MIT option).
//! Shows a finished canvas and lets the reader scroll it with the mouse wheel,
//! a left-button drag, or the arrow, page and home/end keys. Escape closes it.

use minifb::{Key, KeyRepeat, MouseButton, MouseMode};
use paint::Canvas;

/// Largest window height in px. Taller pages scroll inside the window.
const MAX_VIEW_HEIGHT: u32 = 900;
/// Pixels moved by one arrow key press or one wheel notch.
const STEP: f32 = 40.0;

pub fn show(canvas: &Canvas, title: &str) -> Result<(), String> {
    let width = canvas.width;
    let height = canvas.height.min(MAX_VIEW_HEIGHT);
    let (w, h) = (width as usize, height as usize);
    let mut window = minifb::Window::new(title, w, h, minifb::WindowOptions::default())
        .map_err(|e| e.to_string())?;
    window.set_target_fps(60);

    let mut top = 0f32;
    let mut drag_y: Option<f32> = None;
    let mut buffer = vec![0u32; w * h];
    while window.is_open() && !window.is_key_down(Key::Escape) {
        let max = canvas.max_scroll(height) as f32;
        if window.is_key_pressed(Key::Down, KeyRepeat::Yes) {
            top += STEP;
        }
        if window.is_key_pressed(Key::Up, KeyRepeat::Yes) {
            top -= STEP;
        }
        if window.is_key_pressed(Key::PageDown, KeyRepeat::Yes) {
            top += height as f32 * 0.9;
        }
        if window.is_key_pressed(Key::PageUp, KeyRepeat::Yes) {
            top -= height as f32 * 0.9;
        }
        if window.is_key_pressed(Key::Home, KeyRepeat::No) {
            top = 0.0;
        }
        if window.is_key_pressed(Key::End, KeyRepeat::No) {
            top = max;
        }
        if let Some((_, dy)) = window.get_scroll_wheel() {
            top -= dy * STEP;
        }
        if window.get_mouse_down(MouseButton::Left) {
            if let Some((_, y)) = window.get_mouse_pos(MouseMode::Clamp) {
                if let Some(prev) = drag_y {
                    top += prev - y;
                }
                drag_y = Some(y);
            }
        } else {
            drag_y = None;
        }
        top = top.clamp(0.0, max);

        let first = top as u32;
        for (row, out) in buffer.chunks_mut(w).enumerate() {
            match canvas.row(first + row as u32) {
                // minifb wants 0RGB words; the canvas is RGBA bytes.
                Some(bytes) => {
                    for (px, word) in bytes.chunks(4).zip(out.iter_mut()) {
                        *word =
                            (u32::from(px[0]) << 16) | (u32::from(px[1]) << 8) | u32::from(px[2]);
                    }
                }
                None => out.fill(0xFF_FF_FF),
            }
        }
        window
            .update_with_buffer(&buffer, w, h)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
