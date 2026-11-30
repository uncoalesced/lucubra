// SPDX-License-Identifier: Apache-2.0
// Engineered by uncoalesced

//! Calendar read (SPEC section 17): busy time from an iCal feed or from
//! host-supplied blocks, and storage of the secret iCal address in app data.
//! The address works like a password, so it never enters the workspace, the
//! event log or any message.

use std::fs;
use std::path::PathBuf;

use crate::planner::days_from_iso;
use crate::{Error, Result, Workspace};

const URL_FILE: &str = "calendar.url";

fn url_path(ws: &Workspace) -> Result<PathBuf> {
    Ok(ws.cache_dir()?.join(URL_FILE))
}

/// Stores (or with `None`, removes) the iCal address in app data.
pub fn store_url(ws: &Workspace, url: Option<&str>) -> Result<()> {
    let path = url_path(ws)?;
    match url {
        Some(url) => {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)
                    .map_err(|e| Error::io("creating calendar settings folder", e))?;
            }
            fs::write(&path, url.trim()).map_err(|e| Error::io("saving calendar address", e))
        }
        None => match fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(Error::io("removing calendar address", e))
            }
            _ => Ok(()),
        },
    }
}

/// The stored iCal address, if any.
pub fn stored_url(ws: &Workspace) -> Option<String> {
    let raw = fs::read_to_string(url_path(ws).ok()?).ok()?;
    let url = raw.trim();
    (!url.is_empty()).then(|| url.to_owned())
}

/// Minutes since the epoch for `YYYYMMDDTHHMMSS[Z]` or RFC 3339
/// `YYYY-MM-DDTHH:MM[:SS][Z]`. Offsets other than `Z` are ignored.
///
/// shortcut: times are taken as written (UTC or floating), not converted to
/// the user's zone; add TZID handling when a tester's busy blocks shift.
pub fn parse_minutes(stamp: &str) -> Option<i64> {
    let compact: String = stamp
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == 'T')
        .collect();
    let (date, time) = compact.split_once('T')?;
    if date.len() != 8 || time.len() < 4 {
        return None;
    }
    let iso = format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..8]);
    let day = days_from_iso(&iso)?;
    let h: i64 = time[..2].parse().ok()?;
    let m: i64 = time[2..4].parse().ok()?;
    Some(day * 1440 + h * 60 + m)
}

/// Minutes since the epoch for the last minute of a `YYYYMMDD` date.
fn date_end_minutes(value: &str) -> Option<i64> {
    if value.len() != 8 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let iso = format!("{}-{}-{}", &value[..4], &value[4..6], &value[6..8]);
    Some(days_from_iso(&iso)? * 1440 + 1439)
}

/// Minutes in an iCal `DURATION` such as `PT1H30M`, `P1D` or `P1W`.
fn duration_minutes(value: &str) -> Option<i64> {
    let rest = value.trim();
    let rest = rest.strip_prefix('+').unwrap_or(rest).strip_prefix('P')?;
    let (mut secs, mut num, mut in_time) = (0i64, String::new(), false);
    for c in rest.chars() {
        match c {
            '0'..='9' => num.push(c),
            'T' if num.is_empty() => in_time = true,
            _ => {
                let n: i64 = num.parse().ok()?;
                num.clear();
                secs += n * match (c, in_time) {
                    ('W', false) => 7 * 86_400,
                    ('D', false) => 86_400,
                    ('H', true) => 3_600,
                    ('M', true) => 60,
                    ('S', true) => 1,
                    _ => return None,
                };
            }
        }
    }
    num.is_empty().then_some(secs / 60)
}

/// Monday-based weekday (0 = Monday) of a day count; day 0 was a Thursday.
fn weekday(day: i64) -> i64 {
    (day + 3).rem_euclid(7)
}

/// Start minutes of every occurrence of a `DAILY` or `WEEKLY` rule up to
/// `horizon` (minutes). Other frequencies keep only the first occurrence.
///
/// shortcut: MONTHLY/YEARLY rules, BYSETPOS and WKST other than Monday are
/// not expanded; add them if a tester's timetable uses them.
fn occurrences(start: i64, rrule: &str, horizon: i64) -> Vec<i64> {
    let (mut freq, mut interval, mut count, mut until) = ("", 1i64, None, None);
    let mut byday: Vec<i64> = Vec::new();
    for part in rrule.split(';') {
        let Some((key, value)) = part.split_once('=') else {
            continue;
        };
        match key.trim() {
            "FREQ" => freq = value.trim(),
            "INTERVAL" => interval = value.trim().parse().unwrap_or(1).max(1),
            "COUNT" => count = value.trim().parse::<usize>().ok(),
            "UNTIL" => until = parse_minutes(value).or_else(|| date_end_minutes(value.trim())),
            "BYDAY" => {
                byday = value
                    .split(',')
                    .filter_map(|d| {
                        let d = d.trim();
                        let code = d.get(d.len().saturating_sub(2)..)?;
                        ["MO", "TU", "WE", "TH", "FR", "SA", "SU"]
                            .iter()
                            .position(|w| *w == code)
                            .map(|i| i as i64)
                    })
                    .collect();
            }
            _ => {}
        }
    }
    let limit = until.unwrap_or(i64::MAX).min(horizon);
    let max = count.unwrap_or(usize::MAX);
    let (day0, time) = (start.div_euclid(1440), start.rem_euclid(1440));
    let mut out = Vec::new();
    match freq {
        "DAILY" => {
            let mut day = day0;
            while out.len() < max && day * 1440 + time <= limit {
                out.push(day * 1440 + time);
                day += interval;
            }
        }
        "WEEKLY" => {
            if byday.is_empty() {
                byday.push(weekday(day0));
            }
            byday.sort_unstable();
            byday.dedup();
            let mut week = day0 - weekday(day0);
            'weeks: loop {
                for wd in &byday {
                    let s = (week + wd) * 1440 + time;
                    if s < start {
                        continue;
                    }
                    if s > limit || out.len() >= max {
                        break 'weeks;
                    }
                    out.push(s);
                }
                week += 7 * interval;
            }
        }
        _ => out.push(start),
    }
    out
}

/// One `VEVENT` as read from the feed.
#[derive(Default)]
struct Vevent {
    start: Option<i64>,
    end: Option<i64>,
    duration: Option<i64>,
    rrule: Option<String>,
    ex_minutes: Vec<i64>,
    ex_days: Vec<i64>,
    uid: String,
    recurrence_id: Option<i64>,
    free: bool,
}

/// Timed events in an iCal text as `(start, end)` minutes since the epoch,
/// with daily and weekly repeats expanded up to the end of day `horizon_day`.
/// All-day, cancelled and "free" (transparent) events are skipped: they do
/// not take study hours. Excluded dates and moved single occurrences
/// (`EXDATE`, `RECURRENCE-ID`) are honoured.
pub fn ics_intervals(ics: &str, horizon_day: i64) -> Vec<(i64, i64)> {
    // Unfold continuation lines (RFC 5545 section 3.1).
    let unfolded = ics
        .replace("\r\n ", "")
        .replace("\r\n\t", "")
        .replace("\n ", "");
    let mut events = Vec::new();
    let mut current: Option<Vevent> = None;
    let mut nested = 0usize;
    for line in unfolded.lines() {
        let line = line.trim_end_matches('\r');
        if line == "BEGIN:VEVENT" {
            current = Some(Vevent::default());
            nested = 0;
            continue;
        }
        let Some(ev) = current.as_mut() else {
            continue;
        };
        // Alarms inside an event carry their own DURATION and TRIGGER lines.
        if line == "END:VEVENT" {
            events.extend(current.take());
        } else if line.starts_with("BEGIN:") {
            nested += 1;
        } else if line.starts_with("END:") {
            nested = nested.saturating_sub(1);
        } else if nested == 0
            && let Some((key, value)) = line.split_once(':')
        {
            let name = key.split(';').next().unwrap_or_default();
            let date_only = key.contains("VALUE=DATE") && !key.contains("DATE-TIME");
            match name {
                "DTSTART" if !date_only => ev.start = parse_minutes(value),
                "DTEND" if !date_only => ev.end = parse_minutes(value),
                "DURATION" => ev.duration = duration_minutes(value),
                "RRULE" => ev.rrule = Some(value.to_owned()),
                "UID" => ev.uid = value.trim().to_owned(),
                "RECURRENCE-ID" => ev.recurrence_id = parse_minutes(value),
                "STATUS" => ev.free |= value.trim().eq_ignore_ascii_case("CANCELLED"),
                "TRANSP" => ev.free |= value.trim().eq_ignore_ascii_case("TRANSPARENT"),
                "EXDATE" => {
                    for v in value.split(',') {
                        match parse_minutes(v) {
                            Some(m) => ev.ex_minutes.push(m),
                            None => ev
                                .ex_days
                                .extend(date_end_minutes(v.trim()).map(|m| m / 1440)),
                        }
                    }
                }
                _ => {}
            }
        }
    }
    // A moved or cancelled single occurrence replaces that start in its series.
    let overridden: std::collections::HashSet<(&str, i64)> = events
        .iter()
        .filter_map(|e| Some((e.uid.as_str(), e.recurrence_id?)))
        .collect();
    let horizon = (horizon_day + 1) * 1440;
    let mut out = Vec::new();
    for ev in &events {
        let Some(start) = ev.start else {
            continue;
        };
        let length = match (ev.end, ev.duration) {
            (Some(end), _) => end - start,
            (None, Some(d)) => d,
            (None, None) => continue,
        };
        if length <= 0 || ev.free {
            continue;
        }
        let starts = match (&ev.rrule, ev.recurrence_id) {
            (Some(rule), None) => occurrences(start, rule, horizon),
            _ => vec![start],
        };
        for s in starts {
            let excluded = ev.ex_minutes.contains(&s)
                || ev.ex_days.contains(&s.div_euclid(1440))
                || (ev.recurrence_id.is_none() && overridden.contains(&(ev.uid.as_str(), s)));
            if !excluded {
                out.push((s, s + length));
            }
        }
    }
    out
}

/// Busy minutes on each of `days` days starting at day `today`.
pub fn busy_per_day(intervals: &[(i64, i64)], today: i64, days: usize) -> Vec<u32> {
    (0..days as i64)
        .map(|d| {
            let (lo, hi) = ((today + d) * 1440, (today + d + 1) * 1440);
            intervals
                .iter()
                .map(|(s, e)| ((*e).min(hi) - (*s).max(lo)).max(0))
                .sum::<i64>()
                .min(1440) as u32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nDTSTART:20261124T090000Z\r\nDTEND:20261124T1\r\n 03000Z\r\nSUMMARY:Lab\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART;VALUE=DATE:20261125\r\nDTEND;VALUE=DATE:20261126\r\nSUMMARY:Holiday\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART;TZID=Asia/Kolkata:20261125T233000\r\nDTEND;TZID=Asia/Kolkata:20261126T003000\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    #[test]
    fn calendar_parses_timed_events_and_splits_midnight() {
        let today = days_from_iso("2026-11-24").unwrap();
        let iv = ics_intervals(FEED, today + 3);
        assert_eq!(iv.len(), 2, "all-day event skipped, folded line joined");
        assert_eq!(busy_per_day(&iv, today, 3), vec![90, 30, 30]);
        assert_eq!(
            parse_minutes("2026-11-24T09:15:00Z"),
            parse_minutes("20261124T091500Z")
        );
    }

    /// A term timetable: a Monday/Wednesday lecture with one Wednesday off
    /// and one Monday moved, a three-day gym run, a fortnightly club, a
    /// cancelled meeting and a "free" reminder. 2026-11-23 is a Monday.
    const TIMETABLE: &str = "BEGIN:VCALENDAR\r\n\
BEGIN:VEVENT\r\nUID:lec\r\nDTSTART:20261102T090000\r\nDURATION:PT1H30M\r\n\
RRULE:FREQ=WEEKLY;BYDAY=MO,WE;UNTIL=20261231T235959Z\r\nEXDATE:20261125T090000\r\n\
BEGIN:VALARM\r\nTRIGGER:-PT15M\r\nDURATION:PT5M\r\nREPEAT:2\r\nEND:VALARM\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:lec\r\nRECURRENCE-ID:20261123T090000\r\nDTSTART:20261123T140000\r\nDTEND:20261123T150000\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:gym\r\nDTSTART:20261122T070000\r\nDTEND:20261122T073000\r\nRRULE:FREQ=DAILY;COUNT=3\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:club\r\nDTSTART:20261103T180000\r\nDTEND:20261103T190000\r\nRRULE:FREQ=WEEKLY;INTERVAL=2\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:meet\r\nSTATUS:CANCELLED\r\nDTSTART:20261124T100000\r\nDTEND:20261124T120000\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:note\r\nTRANSP:TRANSPARENT\r\nDTSTART:20261126T100000\r\nDTEND:20261126T120000\r\nEND:VEVENT\r\n\
END:VCALENDAR\r\n";

    #[test]
    fn calendar_expands_recurring_events() {
        let monday = days_from_iso("2026-11-23").unwrap();
        let iv = ics_intervals(TIMETABLE, monday + 8);
        // Mon: moved lecture 60 + gym 30. Tue: gym only (meeting cancelled).
        // Wed: lecture excluded. Thu: free reminder. Next Mon: lecture 90.
        // Next Tue: fortnightly club 60 (Nov 3, 17, Dec 1).
        assert_eq!(
            busy_per_day(&iv, monday, 9),
            vec![90, 30, 0, 0, 0, 0, 0, 90, 60]
        );
        // Nothing past the horizon is generated.
        assert!(iv.iter().all(|(s, _)| *s < (monday + 9) * 1440));
        // COUNT stops the run even with a far horizon.
        let gym = occurrences(
            parse_minutes("20261122T070000").unwrap(),
            "FREQ=DAILY;COUNT=3",
            i64::MAX,
        );
        assert_eq!(gym.len(), 3);
        // A date-only UNTIL includes that whole day.
        let until = occurrences(
            parse_minutes("20261123T090000").unwrap(),
            "FREQ=DAILY;UNTIL=20261125",
            i64::MAX,
        );
        assert_eq!(until.len(), 3);
    }

    #[test]
    fn calendar_reads_durations() {
        for (text, minutes) in [
            ("PT1H30M", Some(90)),
            ("PT45M", Some(45)),
            ("P1D", Some(1440)),
            ("P1W", Some(10_080)),
            ("P1DT2H", Some(1560)),
            ("+PT90S", Some(1)),
            ("PT1H30", None),
            ("-PT15M", None),
            ("soon", None),
        ] {
            assert_eq!(duration_minutes(text), minutes, "{text}");
        }
    }

    #[test]
    fn calendar_url_lives_in_app_data_not_the_workspace() {
        let root = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let ws = Workspace::init(root.path(), data.path()).unwrap();
        let secret = "https://calendar.example/private-abc123/basic.ics";
        store_url(&ws, Some(secret)).unwrap();
        assert_eq!(stored_url(&ws).as_deref(), Some(secret));
        let mut stack = vec![root.path().to_path_buf()];
        while let Some(dir) = stack.pop() {
            for e in fs::read_dir(dir).unwrap().flatten() {
                if e.path().is_dir() {
                    stack.push(e.path());
                } else {
                    let bytes = fs::read(e.path()).unwrap();
                    assert!(!String::from_utf8_lossy(&bytes).contains("private-abc123"));
                }
            }
        }
        store_url(&ws, None).unwrap();
        assert!(stored_url(&ws).is_none());
    }
}
