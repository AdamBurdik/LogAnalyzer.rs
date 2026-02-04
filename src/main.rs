use clap::{Parser, ValueEnum};
use std::{fmt, io};
use std::fmt::Formatter;
use std::fs::File;
use std::io::{BufRead, BufReader};
use clap::builder::Str;
use regex::Regex;

const UP: &str = "\u{001B}[1A";
const RESET: &str = "\u{001B}[0m";
const RED: &str = "\u{001B}[31m";
const YELLOW: &str = "\u{001B}[33m";
const AQUA: &str = "\u{001B}[38;5;45m";

#[derive(Clone, ValueEnum)]
enum EntryLevel {
    INFO,
    WARN,
    ERROR,
}

impl fmt::Display for EntryLevel {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let s = match self {
            EntryLevel::INFO => "INFO",
            EntryLevel::WARN => "WARN",
            EntryLevel::ERROR => "ERROR",
        };
        write!(f, "{}", s)
    }
}

impl EntryLevel {
    fn color(&self) -> &str {
        match self {
            EntryLevel::INFO => AQUA,
            EntryLevel::WARN => YELLOW,
            EntryLevel::ERROR => RED,
        }
    }
}

/// Minecraft server log analyzer CLI app
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Path to log file
    file: String,

    /// Print log entries with colors
    #[arg(short, long)]
    colored: bool,

    /// Show only specific entry level
    #[arg(long)]
    level: Option<EntryLevel>,

    /// Search log by text occurrence
    #[arg(long)]
    search: Option<String>,

    /// Regex filter
    #[arg(long)]
    regex: Option<String>,

    /// Show first N entries
    #[arg(long)]
    head: Option<usize>,

    /// Show last N entries
    #[arg(long)]
    tail: Option<usize>,

    /// Step through output
    #[arg(long)]
    interactive: bool,
}

fn pause() {
    let mut _input = String::new();
    io::stdin().read_line(&mut _input).ok();
}

fn print_log(lines: &Vec<&String>, colored: bool, interactive: bool) {
    lines.iter().enumerate().for_each(|(i, line)| {
        if colored {
            let level = get_line_entry(&line);
            print!("{}", level.unwrap().color());
        }
        println!("{}{}", line, RESET);
        if interactive {
            print!("Enter to continue");
            pause();
            if i != (lines.len() - 1) {
                print!("\n{}{}{}", UP, UP, RESET);
            }
        }
    });
}

fn get_line_entry(line: &str) -> Option<EntryLevel> {
    let entry_levels = [
        EntryLevel::INFO,
        EntryLevel::WARN,
        EntryLevel::ERROR
    ];

    for level in entry_levels {
        if line.contains(&level.to_string()) {
            return Some(level);
        }
    }
    None
}

fn is_entry(line: &str) -> bool {
    let entry_levels = [
        EntryLevel::INFO.to_string().to_ascii_uppercase(),
        EntryLevel::WARN.to_string().to_ascii_uppercase(),
        EntryLevel::ERROR.to_string().to_ascii_uppercase()
    ];
    for level in entry_levels {
        if line.contains(&level) {
            return true;
        }
    }
    false
}

fn get_entry_lines(path: &str) -> Vec<String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(err) => panic!("Could not open file: {}", err),
    };

    let reader = BufReader::new(file);

    let lines: Vec<String> = reader.lines().map(|line| line.unwrap()).collect();
    let mut collapsed_lines: Vec<String> = Vec::with_capacity(lines.len());

    for line in lines {
        if is_entry(line.as_str()) {
            collapsed_lines.push(line);
        } else if let Some(last) = collapsed_lines.last_mut() {
            last.push('\n');
            last.push_str(&line);
        }
    }
    collapsed_lines
}

fn main() {
    let args = Args::parse();

    let level: Option<String> = match &args.level {
        Some(l) => Some(l.to_string().to_ascii_uppercase()),
        None => None,
    };

    let search: Option<String> = args.search;
    let regex: Option<String> = args.regex;
    let re: Option<Regex> = match regex {
        Some(r) => Some(Regex::new(&r).unwrap()),
        None => None,
    };
    
    let lines = get_entry_lines(&args.file);

    // 1. Filter lines (by level, search, regex)
    let filtered: Vec<String> = lines.into_iter()
        .filter(|line| {
            (level.is_none() || line.contains(level.as_ref().unwrap())) &&
            (search.is_none() || line.contains(search.as_ref().unwrap())) &&
            (re.is_none() || re.as_ref().unwrap().is_match(line))
        })
        .collect();


    // Reduce lines by head and tail
    let head = match args.head {
        Some(h) => h,
        None => filtered.len(),
    };
    let head_lines: Vec<&String> = filtered.iter().take(head).collect();

    let tail = match args.tail {
        Some(t) => t,
        None => head_lines.len()
    };

    // This make slice of n last values
    let shrank_lines: Vec<&String> = head_lines[head_lines.len().saturating_sub(tail)..].to_vec();

    print_log(&shrank_lines, args.colored, args.interactive);
}
