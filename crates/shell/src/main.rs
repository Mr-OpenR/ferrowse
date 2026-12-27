//! Command-line entry point. Parses a local HTML file, lays it out and writes a PNG.
//! With `--tree` it prints the DOM instead.

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use engine::{parse, render_with};
use paint::Canvas;
use text::Font;

const DEFAULT_WIDTH: u32 = 800;
const USAGE: &str = "usage: ferrowse <file.html or https://url> [--out page.png] [--width 800] [--font file.ttf] [--window] [--tree]";

struct Options {
    /// A local file path, or an http or https URL.
    input: String,
    output: Option<PathBuf>,
    width: u32,
    tree: bool,
    window: bool,
    font: Option<PathBuf>,
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut input = None;
    let mut output = None;
    let mut width = DEFAULT_WIDTH;
    let mut tree = false;
    let mut window = false;
    let mut font = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--out" => output = Some(PathBuf::from(iter.next().ok_or("--out needs a path")?)),
            "--width" => {
                width = iter
                    .next()
                    .ok_or("--width needs a number")?
                    .parse()
                    .map_err(|_| "--width must be a whole number".to_string())?;
            }
            "--tree" => tree = true,
            "--window" => window = true,
            "--font" => font = Some(PathBuf::from(iter.next().ok_or("--font needs a path")?)),
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other => input = Some(other.to_string()),
        }
    }
    let input = input.ok_or(USAGE)?;
    Ok(Options {
        input,
        output,
        width,
        tree,
        window,
        font,
    })
}

fn print_tree(node: &dom::Node, depth: usize) {
    let indent = "  ".repeat(depth);
    match &node.kind {
        dom::NodeKind::Document => println!("{indent}#document"),
        dom::NodeKind::Element { tag, .. } => println!("{indent}<{tag}>"),
        dom::NodeKind::Text(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return;
            }
            println!("{indent}\"{trimmed}\"");
        }
    }
    for child in &node.children {
        print_tree(child, depth + 1);
    }
}

/// Loads an `<img>` source: relative to the page's URL, or to its file's folder.
fn image_loader(page: &str) -> impl Fn(&str) -> Option<Vec<u8>> + '_ {
    move |src| {
        let target = if page.starts_with("http://") || page.starts_with("https://") {
            net::join(page, src).ok()?
        } else {
            std::path::Path::new(page)
                .parent()?
                .join(src)
                .to_str()?
                .to_string()
        };
        load(&target).ok()
    }
}

/// What the window uses to load pages and draw its address bar.
struct Nav {
    width: u32,
    font: Option<Font>,
}

impl window::Pages for Nav {
    fn load(&mut self, url: &str) -> Result<Canvas, String> {
        let bytes = load(url)?;
        Ok(render_with(
            &bytes,
            self.width,
            self.font.as_ref(),
            &image_loader(url),
        ))
    }

    fn bar(&mut self, text: &str, width: u32) -> Canvas {
        let mut bar = Canvas::new(
            width,
            window::BAR_H,
            css::Color {
                r: 232,
                g: 232,
                b: 232,
            },
        );
        if let Some(font) = &self.font {
            let baseline = window::BAR_H as f32 - 12.0;
            paint::draw_text(&mut bar, font, text, 8.0, baseline, 16.0, css::Color::BLACK);
        }
        bar
    }
}

/// Read the page: a file, or a page fetched over http or https.
fn load(input: &str) -> Result<Vec<u8>, String> {
    if input.starts_with("http://") || input.starts_with("https://") {
        let page = net::fetch(input).map_err(|e| format!("cannot fetch {input}: {e}"))?;
        if page.status >= 400 {
            return Err(format!("{input} answered with status {}", page.status));
        }
        Ok(page.body)
    } else {
        fs::read(input).map_err(|e| format!("cannot read {input}: {e}"))
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(opts) => opts,
        Err(msg) => {
            eprintln!("ferrowse: {msg}");
            return ExitCode::from(2);
        }
    };
    let bytes = match load(&opts.input) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("ferrowse: {err}");
            return ExitCode::FAILURE;
        }
    };
    if opts.tree {
        print_tree(&parse(&bytes), 0);
        return ExitCode::SUCCESS;
    }
    let font = match &opts.font {
        Some(path) => match Font::load(path) {
            Ok(font) => Some(font),
            Err(err) => {
                eprintln!("ferrowse: {err}");
                return ExitCode::FAILURE;
            }
        },
        None => Font::system(),
    };
    if font.is_none() {
        eprintln!("ferrowse: no font found; drawing text as bars (use --font file.ttf)");
    }
    let canvas = render_with(
        &bytes,
        opts.width,
        font.as_ref(),
        &image_loader(&opts.input),
    );

    // --window alone only shows the page; --out also writes a PNG.
    if opts.window {
        let title = format!("ferrowse: {}", opts.input);
        let mut nav = Nav {
            width: opts.width,
            font,
        };
        if let Err(err) = window::show(&canvas, &opts.input, &title, &mut nav) {
            eprintln!("ferrowse: window: {err}");
            return ExitCode::FAILURE;
        }
    }
    if !opts.window || opts.output.is_some() {
        let output = opts.output.unwrap_or_else(|| {
            let stem = PathBuf::from(&opts.input);
            let stem = stem.file_stem().unwrap_or(OsStr::new("page"));
            PathBuf::from(stem).with_extension("png")
        });
        if let Err(err) = fs::write(&output, paint::encode_png(&canvas)) {
            eprintln!("ferrowse: cannot write {}: {err}", output.display());
            return ExitCode::FAILURE;
        }
        println!(
            "ferrowse: wrote {} ({}x{})",
            output.display(),
            canvas.width,
            canvas.height
        );
    }
    ExitCode::SUCCESS
}
