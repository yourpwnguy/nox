use rayon::str::ParallelString;

use crate::parser::logs::{self, LogEntry};
use rayon::iter::ParallelIterator;
use std::{
  error::Error,
  fs::{self, File},
  io::{BufRead, BufReader},
};
pub fn load_logs(p: &str) -> Result<Vec<LogEntry>, Box<dyn Error>> {
  // read entire file into memory
  let content = fs::read_to_string(p)?;

  // split into lines, parse in parallel
  let mut entries: Vec<LogEntry> = content
    .par_lines() // rayon magic: parallel over lines
    .map(logs::parse_line)
    .collect();

  // reverse for your "latest first" thing
  entries.reverse();

  Ok(entries)
}
