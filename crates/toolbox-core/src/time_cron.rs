use crate::Language;
use anyhow::{bail, Context, Result};
use chrono::{
    DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc,
};

#[derive(Clone, Debug)]
pub struct NowSummary {
    pub sec: i64,
    pub millis: i64,
    pub local_str: String,
    pub utc_str: String,
    pub iso_str: String,
}

pub fn now_summary() -> NowSummary {
    let now_local = Local::now();
    let now_utc = now_local.with_timezone(&Utc);
    NowSummary {
        sec: now_utc.timestamp(),
        millis: now_utc.timestamp_millis(),
        local_str: now_local.format("%Y-%m-%d %H:%M:%S").to_string(),
        utc_str: now_utc.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
        iso_str: now_local.to_rfc3339(),
    }
}

fn format_dt_line(raw: &str, dt_utc: DateTime<Utc>, language: Language) -> String {
    let dt_local: DateTime<Local> = dt_utc.with_timezone(&Local);
    format!(
        "{raw}\n  {}：{}\n  {}：{}\n  ISO 8601：{}\n  {}：  {}\n  {}：{}",
        language.text("本地时间"),
        dt_local.format("%Y-%m-%d %H:%M:%S%.3f"),
        language.text("UTC 时间"),
        dt_utc.format("%Y-%m-%d %H:%M:%S%.3f UTC"),
        dt_local.to_rfc3339(),
        language.text("Unix 秒"),
        dt_utc.timestamp(),
        language.text("Unix 毫秒"),
        dt_utc.timestamp_millis(),
    )
}

fn parse_one_timestamp(line: &str) -> Result<DateTime<Utc>> {
    let s = line.trim();
    if s.is_empty() {
        bail!("空行");
    }
    // Numeric Unix timestamp (seconds, milliseconds, or microseconds).
    if s.chars()
        .enumerate()
        .all(|(i, c)| c.is_ascii_digit() || (i == 0 && c == '-'))
    {
        let n: i64 = s.parse().context("无效时间戳数字")?;
        let abs = n.unsigned_abs();
        let dt = if abs >= 100_000_000_000_000 {
            DateTime::from_timestamp_micros(n)
        } else if abs >= 100_000_000_000 {
            DateTime::from_timestamp_millis(n)
        } else {
            DateTime::from_timestamp(n, 0)
        };
        return dt.context("时间戳超出有效范围");
    }
    // RFC 3339 / ISO 8601 with timezone offset.
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Ok(dt.with_timezone(&Utc));
    }
    // Common local datetime formats.
    for fmt in [
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y/%m/%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%Y/%m/%d %H:%M",
    ] {
        if let Ok(naive) = NaiveDateTime::parse_from_str(s, fmt) {
            if let Some(local_dt) = Local.from_local_datetime(&naive).earliest() {
                return Ok(local_dt.with_timezone(&Utc));
            }
        }
    }
    // Date-only formats (interpreted at 00:00:00 local time).
    for fmt in ["%Y-%m-%d", "%Y/%m/%d"] {
        if let Ok(date) = NaiveDate::parse_from_str(s, fmt) {
            if let Some(naive) = date.and_hms_opt(0, 0, 0) {
                if let Some(local_dt) = Local.from_local_datetime(&naive).earliest() {
                    return Ok(local_dt.with_timezone(&Utc));
                }
            }
        }
    }
    bail!("无法识别时间格式：{s}")
}

/// Convert one or multiple lines of Unix timestamps or date strings.
pub fn convert_timestamps(input: &str) -> Result<String> {
    convert_timestamps_localized(input, Language::Chinese)
}

pub fn convert_timestamps_localized(input: &str, language: Language) -> Result<String> {
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if lines.is_empty() {
        bail!("请输入时间戳或日期时间（支持多行）");
    }
    let mut out = Vec::with_capacity(lines.len());
    for line in lines {
        let dt = parse_one_timestamp(line)?;
        out.push(format_dt_line(line, dt, language));
    }
    Ok(out.join("\n\n"))
}

// --- Cron 5/6/7-field parser, Chinese explainer, and next-run calculator ---

#[derive(Clone, Debug)]
struct CronField {
    allowed: Vec<bool>,
    min: u32,
    raw: String,
    is_wildcard: bool,
}

impl CronField {
    fn matches(&self, val: u32) -> bool {
        if val < self.min {
            return false;
        }
        let idx = (val - self.min) as usize;
        self.allowed.get(idx).copied().unwrap_or(false)
    }
}

fn replace_named(token: &str, is_month: bool, is_dow: bool) -> String {
    let up = token.to_ascii_uppercase();
    if is_month {
        match up.as_str() {
            "JAN" => "1".into(),
            "FEB" => "2".into(),
            "MAR" => "3".into(),
            "APR" => "4".into(),
            "MAY" => "5".into(),
            "JUN" => "6".into(),
            "JUL" => "7".into(),
            "AUG" => "8".into(),
            "SEP" => "9".into(),
            "OCT" => "10".into(),
            "NOV" => "11".into(),
            "DEC" => "12".into(),
            _ => up,
        }
    } else if is_dow {
        match up.as_str() {
            "SUN" => "0".into(),
            "MON" => "1".into(),
            "TUE" => "2".into(),
            "WED" => "3".into(),
            "THU" => "4".into(),
            "FRI" => "5".into(),
            "SAT" => "6".into(),
            _ => up,
        }
    } else {
        up
    }
}

fn parse_cron_field(
    raw: &str,
    min: u32,
    max: u32,
    is_month: bool,
    is_dow: bool,
) -> Result<CronField> {
    let size = (max - min + 1) as usize;
    let mut allowed = vec![false; size];
    let trimmed = raw.trim();
    if trimmed == "*" || trimmed == "?" {
        allowed.fill(true);
        return Ok(CronField {
            allowed,
            min,
            raw: trimmed.into(),
            is_wildcard: true,
        });
    }
    for part in trimmed.split(',') {
        let (range_part, step) = match part.split_once('/') {
            Some((r, st)) => {
                let step_n: u32 = st.parse().context("Cron 步长必须为正整数")?;
                if step_n == 0 {
                    bail!("Cron 步长不能为 0");
                }
                (r, step_n)
            }
            None => (part, 1),
        };
        let (start, end) = if range_part == "*" || range_part == "?" {
            (min, max)
        } else if let Some((a, b)) = range_part.split_once('-') {
            let a = replace_named(a, is_month, is_dow)
                .parse::<u32>()
                .with_context(|| format!("无效 Cron 范围起点：{part}"))?;
            let b = replace_named(b, is_month, is_dow)
                .parse::<u32>()
                .with_context(|| format!("无效 Cron 范围终点：{part}"))?;
            // In Unix/Spring cron, 7 is an alias for Sunday (0), so ranges like 1-7 or 5-7 include Sunday.
            let upper_limit = if is_dow { 7 } else { max };
            let a = if is_dow && a == 7 && b == 7 { 0 } else { a };
            if a < min || b > upper_limit || a > b {
                bail!("Cron 范围越界：{part}（允许 {min}..={upper_limit}）");
            }
            (a, b)
        } else {
            let mut v = replace_named(range_part, is_month, is_dow)
                .parse::<u32>()
                .with_context(|| format!("无效 Cron 字段值：{part}"))?;
            if is_dow && v == 7 {
                v = 0;
            }
            if v < min || v > max {
                bail!("Cron 字段值越界：{part}（允许 {min}..={max}）");
            }
            if part.contains('/') {
                (v, max)
            } else {
                (v, v)
            }
        };
        let mut cur = start;
        while cur <= end {
            let mapped = if is_dow && cur == 7 { 0 } else { cur };
            allowed[(mapped - min) as usize] = true;
            cur = cur.saturating_add(step);
        }
    }
    Ok(CronField {
        allowed,
        min,
        raw: trimmed.into(),
        is_wildcard: false,
    })
}

fn describe_field(field: &CronField, unit: &str, language: Language) -> String {
    let unit = language.text(unit);
    if field.is_wildcard {
        return language.text(&format!("每{unit}"));
    }
    if let Some(step) = field.raw.strip_prefix("*/") {
        return language.text(&format!("每隔 {step} {unit}"));
    }
    language.text(&format!("第 {} {unit}", field.raw))
}

#[derive(Clone, Debug)]
pub struct CronResult {
    pub dialect: &'static str,
    pub summary_zh: String,
    pub next_runs: Vec<String>,
}

pub fn explain_cron(expr: &str, count: usize) -> Result<CronResult> {
    explain_cron_localized(expr, count, Language::Chinese)
}

pub fn explain_cron_localized(expr: &str, count: usize, language: Language) -> Result<CronResult> {
    let parts: Vec<&str> = expr.split_whitespace().collect();
    let (dialect, sec_f, min_f, hour_f, dom_f, mon_f, dow_f, year_opt) = match parts.len() {
        5 => (
            "标准 5 位 Cron（分 时 日 月 周）",
            parse_cron_field("0", 0, 59, false, false)?,
            parse_cron_field(parts[0], 0, 59, false, false)?,
            parse_cron_field(parts[1], 0, 23, false, false)?,
            parse_cron_field(parts[2], 1, 31, false, false)?,
            parse_cron_field(parts[3], 1, 12, true, false)?,
            parse_cron_field(parts[4], 0, 6, false, true)?,
            None,
        ),
        6 | 7 => (
            if parts.len() == 6 {
                "Spring / Quartz 6 位 Cron（秒 分 时 日 月 周）"
            } else {
                "Quartz 7 位 Cron（秒 分 时 日 月 周 年）"
            },
            parse_cron_field(parts[0], 0, 59, false, false)?,
            parse_cron_field(parts[1], 0, 59, false, false)?,
            parse_cron_field(parts[2], 0, 23, false, false)?,
            parse_cron_field(parts[3], 1, 31, false, false)?,
            parse_cron_field(parts[4], 1, 12, true, false)?,
            parse_cron_field(parts[5], 0, 6, false, true)?,
            if parts.len() == 7 {
                Some(parse_cron_field(parts[6], 1970, 2099, false, false)?)
            } else {
                None
            },
        ),
        _ => bail!("Cron 表达式应为 5 位（分 时 日 月 周）或 6/7 位（含秒/年）"),
    };

    let mut desc_parts = Vec::new();
    if let Some(y) = &year_opt {
        if !y.is_wildcard {
            desc_parts.push(language.text(&format!("{} 年", y.raw)));
        }
    }
    if !mon_f.is_wildcard {
        desc_parts.push(describe_field(&mon_f, "月", language));
    }
    if !dow_f.is_wildcard {
        desc_parts.push(language.text(&format!("星期 {}", dow_f.raw)));
    }
    if !dom_f.is_wildcard {
        desc_parts.push(describe_field(&dom_f, "日", language));
    }
    desc_parts.push(describe_field(&hour_f, "点", language));
    desc_parts.push(describe_field(&min_f, "分", language));
    if parts.len() >= 6 {
        desc_parts.push(describe_field(&sec_f, "秒", language));
    }
    let separator = if language == Language::Chinese {
        "，"
    } else if language == Language::Japanese {
        "、"
    } else {
        ", "
    };
    let summary_zh = language.text(&format!("在 {} 触发执行", desc_parts.join(separator)));

    // Compute next `count` local trigger times (scanning forward cleanly with smart jumps).
    let target_count = count.clamp(1, 20);
    let mut next_runs = Vec::with_capacity(target_count);
    let now = Local::now().naive_local();
    let mut cur = now.with_nanosecond(0).unwrap_or(now) + Duration::seconds(1);
    let limit_year = now.year() + 5;
    let mut iterations = 0usize;

    while next_runs.len() < target_count && cur.year() <= limit_year && iterations < 500_000 {
        iterations += 1;
        if let Some(yf) = &year_opt {
            if !yf.matches(cur.year() as u32) {
                cur = NaiveDate::from_ymd_opt(cur.year() + 1, 1, 1)
                    .and_then(|d| d.and_hms_opt(0, 0, 0))
                    .unwrap_or(cur + Duration::days(365));
                continue;
            }
        }
        if !mon_f.matches(cur.month()) {
            let (ny, nm) = if cur.month() == 12 {
                (cur.year() + 1, 1)
            } else {
                (cur.year(), cur.month() + 1)
            };
            cur = NaiveDate::from_ymd_opt(ny, nm, 1)
                .and_then(|d| d.and_hms_opt(0, 0, 0))
                .unwrap_or(cur + Duration::days(28));
            continue;
        }
        let dow = cur.weekday().num_days_from_sunday();
        let day_match = if !dom_f.is_wildcard && !dow_f.is_wildcard {
            dom_f.matches(cur.day()) || dow_f.matches(dow)
        } else {
            dom_f.matches(cur.day()) && dow_f.matches(dow)
        };
        if !day_match {
            cur = (cur.date() + Duration::days(1))
                .and_hms_opt(0, 0, 0)
                .unwrap_or(cur + Duration::days(1));
            continue;
        }
        if !hour_f.matches(cur.hour()) {
            cur = (cur + Duration::hours(1))
                .with_minute(0)
                .and_then(|t| t.with_second(0))
                .unwrap_or(cur + Duration::hours(1));
            continue;
        }
        if !min_f.matches(cur.minute()) {
            cur = (cur + Duration::minutes(1))
                .with_second(0)
                .unwrap_or(cur + Duration::minutes(1));
            continue;
        }
        if !sec_f.matches(cur.second()) {
            cur += Duration::seconds(1);
            continue;
        }
        let weekday_zh = match cur.weekday().num_days_from_sunday() {
            0 => "周日",
            1 => "周一",
            2 => "周二",
            3 => "周三",
            4 => "周四",
            5 => "周五",
            _ => "周六",
        };
        let weekday_zh = language.text(weekday_zh);
        next_runs.push(format!(
            "{}  ({weekday_zh})",
            cur.format("%Y-%m-%d %H:%M:%S")
        ));
        cur += Duration::seconds(1);
    }

    if next_runs.is_empty() {
        bail!("未来 5 年内没有匹配的触发时间，请检查日期组合（例如 2 月 31 日）");
    }

    Ok(CronResult {
        dialect,
        summary_zh,
        next_runs,
    })
}
