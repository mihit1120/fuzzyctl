mod matcher;
mod preview;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const USAGE: &str = "\
fuzzyctl - fuzzy file finder with preview

USAGE:
    fuzzyctl [OPTIONS] [QUERY...]

OPTIONS:
    --root <dir>           Directory tree to walk (default: .)
    --limit <n>            Maximum number of matches to print (default: 15)
    --preview-lines <n>    Lines shown in the preview of the top match (default: 12)
    --no-preview           Do not render a preview
    -h, --help             Print this help
    -V, --version          Print version

EXIT CODES:
    0  at least one match was printed
    1  no path matched the query
    2  invalid command line usage
    3  I/O error";

struct Options {
    root: PathBuf,
    query: String,
    limit: usize,
    preview_lines: usize,
    preview: bool,
}

enum ParseOutcome {
    Run(Options),
    Help,
    Version,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    let opts = match parse_args(&args) {
        Ok(ParseOutcome::Help) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Ok(ParseOutcome::Version) => {
            println!("fuzzyctl {VERSION}");
            return ExitCode::SUCCESS;
        }
        Ok(ParseOutcome::Run(opts)) => opts,
        Err(message) => {
            eprintln!("fuzzyctl: {message}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    match run(&opts) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("fuzzyctl: {message}");
            ExitCode::from(3)
        }
    }
}

fn parse_args(args: &[String]) -> Result<ParseOutcome, String> {
    let mut opts = Options {
        root: PathBuf::from("."),
        query: String::new(),
        limit: 15,
        preview_lines: 12,
        preview: true,
    };
    let mut query_parts: Vec<String> = Vec::new();
    let mut index = 0usize;

    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "-h" | "--help" => return Ok(ParseOutcome::Help),
            "-V" | "--version" => return Ok(ParseOutcome::Version),
            "--root" => {
                index += 1;
                opts.root = PathBuf::from(next_value(args, index, "--root")?);
            }
            "--limit" => {
                index += 1;
                opts.limit = parse_count(next_value(args, index, "--limit")?, "--limit")?;
            }
            "--preview-lines" => {
                index += 1;
                opts.preview_lines =
                    parse_count(next_value(args, index, "--preview-lines")?, "--preview-lines")?;
            }
            "--no-preview" => opts.preview = false,
            "--" => {
                query_parts.extend_from_slice(&args[index + 1..]);
                break;
            }
            unknown if unknown.starts_with('-') => {
                return Err(format!("unknown option: {unknown}"));
            }
            word => query_parts.push(word.to_string()),
        }
        index += 1;
    }

    opts.query = query_parts.join(" ");
    Ok(ParseOutcome::Run(opts))
}

fn next_value<'a>(args: &'a [String], index: usize, flag: &str) -> Result<&'a str, String> {
    args.get(index)
        .map(String::as_str)
        .ok_or_else(|| format!("{flag} requires a value"))
}

fn parse_count(value: &str, flag: &str) -> Result<usize, String> {
    value
        .parse::<usize>()
        .map_err(|_| format!("{flag} expects a non-negative integer, got {value}"))
}

fn run(opts: &Options) -> Result<bool, String> {
    if !opts.root.is_dir() {
        return Err(format!("--root is not a directory: {}", opts.root.display()));
    }

    let mut paths = Vec::new();
    collect_files(&opts.root, &opts.root, &mut paths, 0);

    let mut matches: Vec<(i32, String)> = paths
        .iter()
        .filter_map(|path| matcher::fuzzy_score(path, &opts.query).map(|score| (score, path.clone())))
        .collect();
    matches.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    matches.truncate(opts.limit);

    if matches.is_empty() {
        eprintln!("no matches for {:?}", opts.query);
        return Ok(false);
    }

    for (rank, (score, path)) in matches.iter().enumerate() {
        println!("{:>2}. {:>6}  {}", rank + 1, score, path);
    }

    if opts.preview {
        let top = opts.root.join(&matches[0].1);
        match preview::render(&top, opts.preview_lines) {
            Ok(text) => {
                println!();
                print!("{text}");
            }
            Err(err) => eprintln!("preview failed for {}: {err}", matches[0].1),
        }
    }

    Ok(true)
}

fn collect_files(dir: &Path, base: &Path, out: &mut Vec<String>, depth: usize) {
    if depth > 16 {
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }

        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };
        let path = entry.path();

        if file_type.is_dir() {
            collect_files(&path, base, out, depth + 1);
        } else if file_type.is_file() {
            if let Ok(relative) = path.strip_prefix(base) {
                out.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}
