//! Desktop window for ferrowse, built on minifb (used under its MIT option).
//! Shows a finished canvas until the window closes or Escape is pressed.

use paint::Canvas;

pub fn show(canvas: &Canvas, title: &str) -> Result<(), String> {
    let (width, height) = (canvas.width as usize, canvas.height as usize);
    let mut window = minifb::Window::new(title, width, height, minifb::WindowOptions::default())
        .map_err(|e| e.to_string())?;
    window.set_target_fps(60);
    // minifb wants 0RGB words; the canvas is RGBA bytes.
    let buffer: Vec<u32> = canvas
        .pixels
        .chunks(4)
        .map(|px| (u32::from(px[0]) << 16) | (u32::from(px[1]) << 8) | u32::from(px[2]))
        .collect();
    while window.is_open() && !window.is_key_down(minifb::Key::Escape) {
        window
            .update_with_buffer(&buffer, width, height)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
