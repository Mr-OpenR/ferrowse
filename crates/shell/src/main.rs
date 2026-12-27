//! Command-line entry point. Parses a local HTML file, lays it out and writes a PNG.
//! With `--tree` it prints the DOM instead.

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use engine::{parse, render};
use text::Font;

const DEFAULT_WIDTH: u32 = 800;
const USAGE: &str = "usage: ferrowse <file.html> [--out page.png] [--width 800] [--font file.ttf] [--window] [--tree]";

struct Options {
    input: PathBuf,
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
            other => input = Some(PathBuf::from(other)),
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

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(opts) => opts,
        Err(msg) => {
            eprintln!("ferrowse: {msg}");
            return ExitCode::from(2);
        }
    };
    let bytes = match fs::read(&opts.input) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("ferrowse: cannot read {}: {err}", opts.input.display());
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
    let canvas = render(&bytes, opts.width, font.as_ref());

    // --window alone only shows the page; --out also writes a PNG.
    if opts.window {
        let title = format!("ferrowse: {}", opts.input.display());
        if let Err(err) = window::show(&canvas, &title) {
            eprintln!("ferrowse: window: {err}");
            return ExitCode::FAILURE;
        }
    }
    if !opts.window || opts.output.is_some() {
        let output = opts.output.unwrap_or_else(|| {
            let stem = opts.input.file_stem().unwrap_or(OsStr::new("page"));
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
