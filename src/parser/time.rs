use chrono::{DateTime, Duration, FixedOffset, NaiveDateTime, TimeZone, Utc};

use crate::Tzone;

/// Parsing Given Time format
pub fn parse_time(s: &str) -> Result<String, String> {
  if s == "all" || s == "today" || s.ends_with("d") || s.ends_with("m") || s.ends_with("h") {
    return Ok(s.to_string());
  }
  if s.contains("-") || s.contains(" - ") {
    let parts: Vec<&str> = if s.contains("-") {
      s.split("-").collect()
    } else {
      s.split(" - ").collect()
    };

    if parts.len() == 2 {
      for p in parts.iter() {
        let trimmed = p.trim();
        if NaiveDateTime::parse_from_str(trimmed, "%d/%m/%Y %H:%M:%S").is_err() {
          return Err(format!(
            "Invalid datetime part: '{}'. Expected 'DD/MM/YYYY HH:MM:SS'.",
            trimmed
          ));
        }
      }
      return Ok(s.to_string());
    }
  }

  Err(format!(
    "Invalid time: '{}'. Use 'today', 'Nd', 'Nh', 'Nm', or 'DD/MM/YYYY HH:MM:SS-DD/MM/YYYY HH:MM:SS'.",
    s
  ))
}

pub fn parse_time_range(
  time_str: &str,
  timezone: Tzone,
) -> Result<(DateTime<FixedOffset>, DateTime<FixedOffset>), String> {
  let tz = match timezone {
    Tzone::Utc => FixedOffset::east_opt(0).ok_or("Invalid UTC offset")?,
    Tzone::Ist => FixedOffset::east_opt(5 * 3600 + 30 * 60).ok_or("Invalid IST offset")?, // IST is UTC+5:30
  };

  let now: DateTime<FixedOffset> = Utc::now().with_timezone(&tz);

  if time_str == "today" {
    let start = now
      .date_naive()
      .and_hms_opt(0, 0, 0)
      .ok_or("Invalid date")?;
    let start_tz: DateTime<FixedOffset> = tz
      .from_local_datetime(&start)
      .single()
      .ok_or("Ambiguous datetime")?;
    Ok((start_tz, now))
  } else if time_str.contains("-") || time_str.contains(" - ") {
    let parts: Vec<&str> = if time_str.contains("-") {
      time_str.split("-").collect()
    } else {
      time_str.split(" - ").collect()
    };
    let start = tz
      .from_local_datetime(
        &NaiveDateTime::parse_from_str(parts[0].trim(), "%d/%m/%Y %H:%M:%S")
          .map_err(|_| "Invalid start time")?,
      )
      .single()
      .ok_or("Ambiguous start datetime")?;
    let end = tz
      .from_local_datetime(
        &NaiveDateTime::parse_from_str(parts[1].trim(), "%d/%m/%Y %H:%M:%S")
          .map_err(|_| "Invalid end time")?,
      )
      .single()
      .ok_or("Ambiguous end datetime")?;

    Ok((start, end))
  } else {
    let (num, unit) = time_str.split_at(time_str.len() - 1);
    let num: u64 = num
      .parse()
      .map_err(|_| format!("Invalid number in '{time_str}'"))?;

    let duration = match unit {
      "d" => Duration::days(num as i64),
      "h" => Duration::hours(num as i64),
      "m" => Duration::minutes(num as i64),
      _ => return Err(format!("Invalid unit in '{}'", time_str)),
    };
    let start = now - duration; // Convert start to UTC
    Ok((start, now))
  }
}
