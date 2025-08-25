use std::error::Error;

use chrono::{DateTime, FixedOffset};
use clap::{Parser, ValueEnum};
use colored::Colorize;

use crate::parser::time::{parse_time, parse_time_range};
mod app;
mod file;
mod parser;

#[derive(Parser, Debug)]
struct Cli {
  /// Path to the log file to analyze (e.g., 'access.log')
  #[arg(short = 'f', long = "file", value_name = "FILE")]
  file: String,

  /// Total width of terminal to display results (e.g., 80%)
  #[arg(
    short = 'w',
    long = "term",
    default_value_t = 100,
    value_name = "PERCENT"
  )]
  term: u16,

  /// Additional columns to include in output (e.g., 'loc,ug' for location and user-agent)
  #[arg(
    short = 'x',
    long = "fields",
    value_name = "FIELDS",
    help = "Add columns like 'loc' (location), 'ua' (user-agent), 'uri' (endpoints)",
    long_help = "Specify additional columns to include in the output table, comma-separated (e.g., 'loc,ug' for location and user-agent)."
  )]
  fields: Option<String>,

  /// Number of log lines to display (0 = all lines)
  #[clap(
    short = 'c',
    long = "count",
    default_value_t = 0,
    value_name = "COUNT",
    help = "Limit number of log lines (0 = all)",
    long_help = "Specify the maximum number of log lines to show. Use 0 to display all matching lines."
  )]
  count: usize,

  /// Time range for filtering logs (e.g., 'today', '1d', '4h', '60m', or 'DD/MM/YYYY HH:MM:SS-DD/MM/YYYY HH:MM:SS')
  #[clap(
    short = 't',
    long = "time",
    default_value = "all",
    value_name = "TIME",
    value_parser = parse_time,
help = "Filter by time (e.g., 'today', '1d', 'DD/MM/YYYY HH:MM:SS-DD/MM/YYYY HH:MM:SS')",
    long_help = "Filter logs by time range. Use 'today' for current day, 'Nd' (N days), 'Nh' (N hours), 'Nm' (N minutes), or 'DD/MM/YYYY HH:MM:SS-DD/MM/YYYY HH:MM:SS' for a specific range."
    )]
  time: String,

  /// Timezone for time range (utc = UTC, ist = Indian Standard Time)
  #[clap(
    short = 'z',
    long = "timezone",
    value_enum,
    default_value_t = Tzone::Utc,
    value_name = "TIMEZONE",
    help = "Timezone: 'utc' (UTC) or 'ist' (IST)",
    long_help = "Specify the timezone for time ranges: 'utc' for UTC or 'ist' for Indian Standard Time (UTC+5:30)."
    )]
  timezone: Tzone,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Tzone {
  #[clap(name = "u")]
  Utc,
  #[clap(name = "i")]
  Ist,
}

fn main() -> Result<(), Box<dyn Error>> {
  let args = Cli::parse();

  if args.fields.is_none() {
    return Err("-x switch, no argument provided".into());
  }

  if let Some(f) = &args.fields
    && f.trim().is_empty()
  {
    return Err("-x switch, no argument provided".into());
  }

  let entries = file::load_logs(&args.file)?;

  let range = if args.time.trim().is_empty() || args.time.trim() == "all" {
    let tz = match args.timezone {
      Tzone::Utc => FixedOffset::east_opt(0).unwrap(),
      Tzone::Ist => FixedOffset::east_opt(5 * 3600 + 1800).unwrap(), // UTC+5:30
    };

    println!("[{}] Using Time Range: {}", "INF".blue(), "ALL".green());

    (
      DateTime::<FixedOffset>::MIN_UTC.with_timezone(&tz),
      DateTime::<FixedOffset>::MAX_UTC.with_timezone(&tz),
    )
  } else {
    let temp = parse_time_range(&args.time, args.timezone)?;
    println!(
      "[{}] Using Time Range: {} - {}",
      "INF".blue(),
      temp.0.format("%Y-%m-%d %H:%M").to_string().green(),
      temp.1.format("%Y-%m-%d %H:%M").to_string().green()
    );
    temp
  };

  app::run(
    args.count,
    &entries,
    range,
    args.fields.as_deref(),
    args.term,
  )
}
