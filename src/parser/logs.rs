use chrono::{DateTime, FixedOffset, NaiveDateTime};

// #[derive(Debug)]
pub struct LogEntry {
  pub raw_line: String,
  pub ip: String,
  pub timestamp: DateTime<FixedOffset>,
  pub method: String,
  pub path: String,
  pub proto: String,
  pub status: u16,
  pub bytes: usize,
  pub referer: String,
  pub user_agent: String,
}

pub fn parse_line(line: &str) -> LogEntry {
  let parts: Vec<&str> = line.split(' ').collect();

  let ip = parts.first().unwrap_or(&"").to_string();

  let temp = parts[3];
  let stripped = &temp[1..];
  let tz_offset = FixedOffset::east_opt(0).unwrap();
  let naive = NaiveDateTime::parse_from_str(stripped, "%d/%b/%Y:%H:%M:%S").unwrap_or_default();
  let timestamp = DateTime::<FixedOffset>::from_naive_utc_and_offset(naive, tz_offset);

  let request_str = line.split('"').nth(1).unwrap_or("");

  // Handle invalid UTF-8 in the request string
  let request_line = str::from_utf8(request_str.as_bytes()).unwrap_or("MALFORMED REQUEST");

  let mut request_parts = request_line.split(' ');

  let method = request_parts.next().unwrap_or("").to_string();
  let path = request_parts.next().unwrap_or("").to_string();
  let proto = request_parts.next().unwrap_or("").to_string();

  // The status and bytes fields are fixed positions after the request quotes
  let status_str = parts.get(8).unwrap_or(&"0");
  let bytes_str = parts.get(9).unwrap_or(&"0");

  let status = status_str.parse().unwrap_or(0);
  let bytes = bytes_str.parse().unwrap_or(0);

  // The referer is the second-to-last quoted string
  let referer_parts: Vec<&str> = line.split('"').collect();
  let referer = referer_parts.get(3).unwrap_or(&"").to_string();

  // The user-agent is the last quoted string
  let user_agent = referer_parts.get(5).unwrap_or(&"").to_string();

  LogEntry {
    raw_line: line.to_string(),
    ip,
    timestamp,
    method,
    path,
    proto,
    status,
    bytes,
    referer,
    user_agent,
  }
}
