use crate::parser::logs::LogEntry;
use chrono::{DateTime, FixedOffset};
use colored::*;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use reqwest::blocking::Client;
use std::collections::{HashMap, HashSet};
use tabled::{
  builder::Builder,
  settings::{
    Alignment, Color as CLR, Modify, Style, Width,
    object::{Columns, Rows},
    peaker::Priority,
    style::BorderColor,
  },
};
use terminal_size::terminal_size;

#[derive(Debug)]
struct FieldSpec {
  key: String,
  limit: Option<usize>,
}

fn parse_fields(fields: Option<&str>) -> Vec<FieldSpec> {
  let mut seen = HashSet::new();
  let mut specs = Vec::new();

  if let Some(f) = fields {
    for part in f.split(',') {
      let (key, limit) = if let Some((k, num)) = part.split_once(':') {
        (k.trim().to_string(), num.parse().ok())
      } else {
        (part.trim().to_string(), Some(5))
      };

      if !seen.contains(&key) {
        seen.insert(key.clone());
        specs.push(FieldSpec { key, limit });
      }
    }
  }
  specs
}

pub fn run(
  count: usize,
  entries: &[LogEntry],
  range: (DateTime<FixedOffset>, DateTime<FixedOffset>),
  fields: Option<&str>,
  term: u16,
) -> Result<(), Box<dyn std::error::Error>> {
  let specs = parse_fields(fields);

  // primary is always first spec
  let primary = &specs[0].key;
  let client = Client::new();

  // filter entries
  let entries: Vec<_> = entries
    .par_iter()
    .filter(|e| (range.0..=range.1).contains(&e.timestamp))
    .collect();

  let mut builder = Builder::default();

  // headers: No | Hits | Primary | Rest
  let mut headers = vec![
    "No".red().bold().to_string(),
    "Hits".yellow().bold().to_string(),
  ];

  match primary.as_str() {
    "ip" => headers.push("IP".green().bold().to_string()),
    "uri" => headers.push("URI".green().bold().to_string()),
    "ua" => headers.push("User-Agent".green().bold().to_string()),
    _ => {}
  }

  for spec in specs.iter().skip(1) {
    match spec.key.as_str() {
      "ip" => headers.push("IP".blue().bold().to_string()),
      "uri" => headers.push("Endpoints".blue().bold().to_string()),
      "ua" => headers.push("User-Agent".blue().bold().to_string()),
      "loc" => headers.push("Location".magenta().bold().to_string()),
      _ => {}
    }
  }

  builder.insert_record(0, headers);

  // group by primary
  let mut groups: HashMap<String, Vec<&LogEntry>> = HashMap::new();
  for e in &entries {
    let key = match primary.as_str() {
      "ip" => e.ip.clone(),
      "uri" => e.path.clone(),
      "ua" => e.user_agent.clone(),
      _ => "".to_string(),
    };
    groups.entry(key).or_default().push(e);
  }

  let mut data: Vec<_> = groups
    .into_iter()
    .map(|(k, v)| {
      let hits = v.len();
      (hits, k, v)
    })
    .collect();

  data.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
  if count > 0 {
    data.truncate(count.min(data.len()));
  }

  // optional location fetch
  let mut locs: HashMap<String, String> = HashMap::new();
  if specs.iter().any(|s| s.key == "loc") && primary == "ip" {
    locs = data
      .par_iter()
      .map(|(_, ip, _)| {
        let url = format!("http://ip-api.com/line/{}?fields=country,org", ip);
        let loc = client
          .get(&url)
          .send()
          .ok()
          .and_then(|r| r.text().ok())
          .map(|t| {
            let mut lines = t.lines();
            format!(
              "{}, {}",
              lines.next().unwrap_or(""),
              lines.next().unwrap_or("")
            )
            .trim()
            .to_string()
          })
          .unwrap_or_else(|| "Unknown".into());
        (ip.clone(), loc)
      })
      .collect();
  }

  for (i, (hits, key, group)) in data.into_iter().enumerate() {
    let mut row = vec![
      (i + 1).to_string().red().to_string(),
      hits.to_string().yellow().to_string(),
    ];
    row.push(key.clone().green().to_string());

    for spec in specs.iter().skip(1) {
      match spec.key.as_str() {
        "ip" => {
          let mut ips: HashMap<String, usize> = HashMap::new();
          for e in &group {
            *ips.entry(e.ip.clone()).or_insert(0) += 1;
          }
          let mut ips: Vec<_> = ips.into_iter().collect();
          ips.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
          if let Some(limit) = spec.limit {
            ips.truncate(limit);
          }
          row.push(
            ips
              .iter()
              .map(|(ip, h)| {
                format!(
                  "{} {} -> {}",
                  "❯".color(Color::TrueColor {
                    r: 0x5f,
                    g: 0xd7,
                    b: 0x00
                  }),
                  h.to_string().cyan(),
                  ip.yellow(),
                )
              })
              .collect::<Vec<_>>()
              .join("\n"),
          );
        }
        "uri" => {
          let mut uris: HashMap<String, usize> = HashMap::new();
          for e in &group {
            *uris.entry(e.path.clone()).or_insert(0) += 1;
          }
          let mut uris: Vec<_> = uris.into_iter().collect();
          uris.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
          if let Some(limit) = spec.limit {
            uris.truncate(limit);
          }
          row.push(
            uris
              .iter()
              .map(|(u, h)| {
                format!(
                  "{} {} -> {}",
                  "❯".color(Color::TrueColor {
                    r: 0x5f,
                    g: 0xd7,
                    b: 0x00
                  }),
                  h.to_string().cyan(),
                  u.yellow()
                )
              })
              .collect::<Vec<_>>()
              .join("\n"),
          );
        }
        "ua" => {
          let mut uas: HashMap<String, usize> = HashMap::new();
          for e in &group {
            *uas.entry(e.user_agent.clone()).or_insert(0) += 1;
          }
          let mut uas: Vec<_> = uas.into_iter().collect();
          uas.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
          if let Some(limit) = spec.limit {
            uas.truncate(limit);
          }
          row.push(
            uas
              .iter()
              .map(|(ua, h)| {
                format!(
                  "{} {} -> {}",
                  "❯".color(Color::TrueColor {
                    r: 0x5f,
                    g: 0xd7,
                    b: 0x00
                  }),
                  h.to_string().cyan(),
                  ua.yellow()
                )
              })
              .collect::<Vec<_>>()
              .join("\n"),
          );
        }
        "loc" => {
          if primary == "ip" {
            row.push(
              locs
                .get(&key)
                .cloned()
                .unwrap_or("Unknown".to_string())
                .magenta()
                .to_string(),
            );
          } else {
            row.push("N/A".magenta().to_string());
          }
        }
        _ => {}
      }
    }

    builder.push_record(row);
  }

  let total: u16 = get_terminal_size().0;
  let width: u16 = (total as u32 * term as u32 / 100) as u16;

  let mut table = builder.build();
  table
    .with(Width::wrap(width as usize).priority(Priority::max(true)))
    .with(Width::increase(width as usize))
    .with(Modify::new(Rows::first()).with(Alignment::center()))
    .with(Style::modern_rounded())
    .with(BorderColor::filled(CLR::FG_BLUE))
    .modify(Columns::first(), BorderColor::filled(CLR::FG_BLUE))
    .modify(Columns::one(1), BorderColor::filled(CLR::FG_BLUE))
    .modify(Columns::one(2), BorderColor::filled(CLR::FG_BLUE))
    .modify(Columns::one(3), BorderColor::filled(CLR::FG_BLUE))
    .modify(Columns::one(4), BorderColor::filled(CLR::FG_BLUE))
    .modify(Columns::one(5), BorderColor::filled(CLR::FG_BLUE))
    .modify(Columns::last(), BorderColor::filled(CLR::FG_BLUE));

  if primary == "ip" {
    table.modify(Columns::first(), Alignment::center());
    table.modify(Columns::one(1), Alignment::center());
    table.modify(Columns::one(2), Alignment::center());
  }

  let mut flag: bool = false;

  if let Some(f) = fields {
    f.contains("loc");
    flag = true;
  }

  if primary == "ip" && flag {
    table.modify(Columns::first(), Alignment::center());
    table.modify(Columns::one(1), Alignment::center());
    table.modify(Columns::one(2), Alignment::center());
    table.modify(Columns::one(3), Alignment::center());
  }

  println!("{}", table);

  Ok(())
}

fn get_terminal_size() -> (u16, u16) {
  if let Some((terminal_size::Width(w), terminal_size::Height(h))) = terminal_size() {
    (w, h)
  } else {
    (80, 24)
  }
}
