//! Desktop window for ferrowse, built on minifb (used under its MIT option).
//! A URL bar sits above the page. Ctrl+L (or Cmd+L) edits the address, Enter loads it,
//! and Escape cancels the edit. Otherwise the page scrolls with the mouse wheel,
//! a left-button drag, or the arrow, page and home/end keys. Alt+Left and Alt+Right go
//! back and forward. Escape closes the window.

use std::cell::RefCell;
use std::rc::Rc;

use minifb::{InputCallback, Key, KeyRepeat, MouseButton, MouseMode};
use paint::Canvas;

/// Largest page height in px. Taller pages scroll inside the window.
const MAX_VIEW_HEIGHT: u32 = 900;
/// Pixels moved by one arrow key press or one wheel notch.
const STEP: f32 = 40.0;
/// Height of the address bar in px.
pub const BAR_H: u32 = 36;

/// What the window needs from the app: load a page, and draw the address bar.
pub trait Pages {
    /// Load and render the page at `url` at the window's width.
    fn load(&mut self, url: &str) -> Result<Canvas, String>;
    /// Draw the address bar with `text`, `width` px wide and `BAR_H` px tall.
    fn bar(&mut self, text: &str, width: u32) -> Canvas;
}

/// Pages visited in this window, with a cursor on the current one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History {
    urls: Vec<String>,
    at: usize,
}

impl History {
    pub fn new(url: &str) -> Self {
        History {
            urls: vec![url.to_string()],
            at: 0,
        }
    }

    /// A new page replaces the forward pages.
    pub fn push(&mut self, url: &str) {
        self.urls.truncate(self.at + 1);
        self.urls.push(url.to_string());
        self.at += 1;
    }

    /// The page `delta` steps away from the current one (-1 is back), if there is one.
    pub fn at_offset(&self, delta: isize) -> Option<&str> {
        let index = self.at.checked_add_signed(delta)?;
        self.urls.get(index).map(String::as_str)
    }

    /// Move the cursor by `delta` steps. Only call this for a step that exists.
    pub fn move_by(&mut self, delta: isize) {
        self.at = self.at.checked_add_signed(delta).unwrap_or(self.at);
    }
}

/// Collects typed characters for the address bar.
struct Typed(Rc<RefCell<Vec<u32>>>);

impl InputCallback for Typed {
    fn add_char(&mut self, uni_char: u32) {
        self.0.borrow_mut().push(uni_char);
    }
}

/// Show `first` (the page at `url`) in a window. Later pages come from `pages`.
pub fn show(first: &Canvas, url: &str, title: &str, pages: &mut dyn Pages) -> Result<(), String> {
    let width = first.width;
    let view_h = first.height.min(MAX_VIEW_HEIGHT);
    let (w, h) = (width as usize, (BAR_H + view_h) as usize);
    let mut window = minifb::Window::new(title, w, h, minifb::WindowOptions::default())
        .map_err(|e| e.to_string())?;
    window.set_target_fps(60);
    let typed = Rc::new(RefCell::new(Vec::new()));
    window.set_input_callback(Box::new(Typed(Rc::clone(&typed))));

    let mut page = first.clone();
    let mut page_url = url.to_string();
    let mut history = History::new(url);
    let mut top = 0f32;
    let mut drag_y: Option<f32> = None;
    let mut editing = false;
    let mut address = String::new();
    let mut error: Option<String> = None;
    let mut bar_text = String::new();
    let mut bar = pages.bar(&page_url, width);
    let mut buffer = vec![0u32; w * h];
    while window.is_open() {
        let ctrl = window.is_key_down(Key::LeftCtrl)
            || window.is_key_down(Key::RightCtrl)
            || window.is_key_down(Key::LeftSuper)
            || window.is_key_down(Key::RightSuper);
        if window.is_key_pressed(Key::Escape, KeyRepeat::No) {
            if editing {
                editing = false;
            } else {
                break;
            }
        }
        if ctrl && window.is_key_pressed(Key::L, KeyRepeat::No) {
            editing = true;
            address = page_url.clone();
            typed.borrow_mut().clear();
        }
        let alt = window.is_key_down(Key::LeftAlt) || window.is_key_down(Key::RightAlt);
        let step = if !alt {
            None
        } else if window.is_key_pressed(Key::Left, KeyRepeat::No) {
            Some(-1)
        } else if window.is_key_pressed(Key::Right, KeyRepeat::No) {
            Some(1)
        } else {
            None
        };
        if let Some(delta) = step {
            if let Some(url) = history.at_offset(delta).map(str::to_string) {
                match pages.load(&url) {
                    Ok(next) => {
                        history.move_by(delta);
                        page = next;
                        page_url = url;
                        top = 0.0;
                        error = None;
                    }
                    Err(e) => error = Some(e),
                }
            }
        }
        if editing {
            for code in typed.borrow_mut().drain(..) {
                if let Some(c) = char::from_u32(code).filter(|c| !c.is_control()) {
                    address.push(c);
                }
            }
            if window.is_key_pressed(Key::Backspace, KeyRepeat::Yes) {
                address.pop();
            }
            if window.is_key_pressed(Key::Enter, KeyRepeat::No) {
                let target = if address.contains("://") {
                    address.clone()
                } else {
                    format!("https://{address}")
                };
                match pages.load(&target) {
                    Ok(next) => {
                        history.push(&target);
                        page = next;
                        page_url = target;
                        top = 0.0;
                        error = None;
                        editing = false;
                    }
                    Err(e) => error = Some(e),
                }
            }
        } else {
            typed.borrow_mut().clear();
            scroll_keys(&window, &mut top, view_h);
        }

        let max = page.max_scroll(view_h) as f32;
        if let Some((_, dy)) = window.get_scroll_wheel() {
            if !editing {
                top -= dy * STEP;
            }
        }
        if window.get_mouse_down(MouseButton::Left) && !editing {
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

        let text = if editing {
            format!("{address}|")
        } else if let Some(e) = &error {
            format!("Error: {e}")
        } else {
            page_url.clone()
        };
        if text != bar_text {
            bar = pages.bar(&text, width);
            bar_text = text;
        }

        let first_row = top as u32;
        for (row, out) in buffer.chunks_mut(w).enumerate() {
            let bytes = if (row as u32) < BAR_H {
                bar.row(row as u32)
            } else {
                page.row(first_row + row as u32 - BAR_H)
            };
            match bytes {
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

/// Arrow, page and home/end keys move the page `top`.
fn scroll_keys(window: &minifb::Window, top: &mut f32, view_h: u32) {
    if window.is_key_pressed(Key::Down, KeyRepeat::Yes) {
        *top += STEP;
    }
    if window.is_key_pressed(Key::Up, KeyRepeat::Yes) {
        *top -= STEP;
    }
    if window.is_key_pressed(Key::PageDown, KeyRepeat::Yes) {
        *top += view_h as f32 * 0.9;
    }
    if window.is_key_pressed(Key::PageUp, KeyRepeat::Yes) {
        *top -= view_h as f32 * 0.9;
    }
    if window.is_key_pressed(Key::Home, KeyRepeat::No) {
        *top = 0.0;
    }
    if window.is_key_pressed(Key::End, KeyRepeat::No) {
        *top = f32::MAX;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_back_and_forward_and_drops_forward_pages_on_push() {
        let mut h = History::new("a");
        h.push("b");
        h.push("c");
        assert_eq!(h.at_offset(-1), Some("b"));
        assert_eq!(h.at_offset(1), None);
        h.move_by(-2);
        assert_eq!(h.at_offset(-1), None);
        assert_eq!(h.at_offset(1), Some("b"));
        h.push("d");
        assert_eq!(h.at_offset(1), None);
        assert_eq!(h.at_offset(-1), Some("a"));
    }
}
