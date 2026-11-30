use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum CueFitStatus {
    #[default]
    Pending,
    Exact,
    Compressed,
    Overflowed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SrtCue {
    pub index: usize,
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    pub actual_duration_ms: Option<u64>,
    pub applied_speed: Option<f32>,
    pub status: CueFitStatus,
}

impl SrtCue {
    pub fn slot_duration_sec(&self) -> f32 {
        self.end_ms.saturating_sub(self.start_ms) as f32 / 1000.0
    }
}

pub fn format_ms(ms: u64) -> String {
    let total_cs = ms / 10;
    let cs = total_cs % 100;
    let total_s = total_cs / 100;
    let s = total_s % 60;
    let total_m = total_s / 60;
    let m = total_m % 60;
    let h = total_m / 60;
    format!("{h:02}:{m:02}:{s:02}.{cs:02}")
}

fn parse_timestamp_ms(raw: &str) -> Option<u64> {
    let token = raw.split_whitespace().next()?.trim();
    let (hms, ms_part) = if let Some((l, r)) = token.split_once(',') {
        (l, r)
    } else if let Some((l, r)) = token.split_once('.') {
        (l, r)
    } else {
        (token, "0")
    };

    let parts: Vec<&str> = hms.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let h: u64 = parts[0].trim().parse().ok()?;
    let m: u64 = parts[1].trim().parse().ok()?;
    let s: u64 = parts[2].trim().parse().ok()?;

    let ms_digits: String = ms_part.chars().take_while(|c| c.is_ascii_digit()).collect();
    let ms: u64 = match ms_digits.len() {
        0 => 0,
        1 => ms_digits.parse::<u64>().ok()? * 100,
        2 => ms_digits.parse::<u64>().ok()? * 10,
        _ => ms_digits[..3].parse::<u64>().ok()?,
    };

    Some(((h * 3600 + m * 60 + s) * 1000) + ms)
}

fn strip_subtitle_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            // Strip HTML tags like <i>, </b>, <font color="...">
            for inner in chars.by_ref() {
                if inner == '>' {
                    break;
                }
            }
            continue;
        }
        if ch == '{' && chars.peek() == Some(&'\\') {
            // Strip ASS/SSA tags like {\an8}
            for inner in chars.by_ref() {
                if inner == '}' {
                    break;
                }
            }
            continue;
        }
        out.push(ch);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn parse_srt(content: &str) -> Result<Vec<SrtCue>, String> {
    let clean = content
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");

    let mut cues = Vec::new();
    for block in clean.split("\n\n") {
        let lines: Vec<&str> = block
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        if lines.is_empty() {
            continue;
        }

        let Some(arrow_pos) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };

        let index = if arrow_pos > 0 {
            lines[arrow_pos - 1]
                .parse::<usize>()
                .unwrap_or(cues.len() + 1)
        } else {
            cues.len() + 1
        };

        let timing_line = lines[arrow_pos];
        let Some((left, right)) = timing_line.split_once("-->") else {
            continue;
        };
        let Some(start_ms) = parse_timestamp_ms(left.trim()) else {
            continue;
        };
        let Some(end_ms_raw) = parse_timestamp_ms(right.trim()) else {
            continue;
        };
        let end_ms = end_ms_raw.max(start_ms + 100);

        let text = strip_subtitle_tags(&lines[arrow_pos + 1..].join(" "));
        if text.is_empty() {
            continue;
        }

        cues.push(SrtCue {
            index,
            start_ms,
            end_ms,
            text,
            actual_duration_ms: None,
            applied_speed: None,
            status: CueFitStatus::Pending,
        });
    }

    if cues.is_empty() {
        return Err("Không tìm thấy câu phụ đề hợp lệ trong file .srt.".into());
    }

    cues.sort_by_key(|c| (c.start_ms, c.index));
    for (i, cue) in cues.iter_mut().enumerate() {
        cue.index = i + 1;
    }

    Ok(cues)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_srt_with_bom_tags_and_mixed_ms() {
        let raw = "\u{feff}2\r\n00:00:05.200 --> 00:00:08,500 align:center\r\n{\\an8}<i>Xin chào</i>\r\nViệt Nam!\r\n\r\n1\r\n00:00:01,000 --> 00:00:03,250\r\nCâu đầu tiên.\r\n";
        let cues = parse_srt(raw).unwrap();
        assert_eq!(cues.len(), 2);

        assert_eq!(cues[0].index, 1);
        assert_eq!(cues[0].start_ms, 1000);
        assert_eq!(cues[0].end_ms, 3250);
        assert_eq!(cues[0].text, "Câu đầu tiên.");
        assert_eq!(cues[0].status, CueFitStatus::Pending);

        assert_eq!(cues[1].index, 2);
        assert_eq!(cues[1].start_ms, 5200);
        assert_eq!(cues[1].end_ms, 8500);
        assert_eq!(cues[1].text, "Xin chào Việt Nam!");
    }

    #[test]
    fn parse_srt_empty_returns_error() {
        assert!(parse_srt("invalid content").is_err());
    }

    #[test]
    fn format_ms_works() {
        assert_eq!(format_ms(0), "00:00:00.00");
        assert_eq!(format_ms(65_430), "00:01:05.43");
    }
}
