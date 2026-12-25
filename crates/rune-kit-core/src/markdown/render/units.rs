//! Which stretches of prose keep a number and its unit on one line ([`MarkdownStyle::tidy_breaks`]).

use std::ops::Range;

/// Units set after a number and a space. A word that only starts like one (`5 minutes`) isn't one.
const LATIN: &[&str] = &[
    "%", "‰", "°", "°C", "°F", "℃", "℉", "Ω", "A", "B", "GB", "GHz", "GW", "Gbps", "GiB", "Hz", "J", "K", "KB", "KiB", "L",
    "M", "MB", "MHz", "MW", "Mbps", "MiB", "N", "PB", "Pa", "TB", "TiB", "V", "W", "Wh", "cm", "cm²", "dB", "dpi", "fps", "ft",
    "g", "h", "hPa", "in", "kB", "kHz", "kPa", "kW", "kWh", "kbps", "kg", "km", "km/h", "km²", "lb", "m", "m/s", "mA", "mAh",
    "mL", "mV", "mW", "mg", "min", "ml", "mm", "ms", "m²", "m³", "nm", "ns", "oz", "ppi", "pt", "px", "rpm", "s", "tok/s",
    "x", "μm", "μs", "µm", "µs",
];

/// Counters and units set after a number, with a space or without.
const HAN: &str = "个個只件条條张張本次回遍位名人岁歳歲年月日天周週号號时時点點分秒刻元円圆圓块塊角万萬亿億千百倍成折度米里克斤吨噸升\
                   亩畝层層楼樓页頁行章节節步项項种種家台部套组組份匹杯枚冊階軒";

/// From the number's last digit to the end of its unit, for each number in `text` that has one.
/// Known limit: `the 2 A teams` reads as amperes; it only keeps the two together.
pub(super) fn ranges(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    for (at, _) in bytes.iter().enumerate().filter(|(_, b)| b.is_ascii_digit()) {
        let after = &text[at + 1..];
        let unit = after.strip_prefix([' ', '\u{a0}']).unwrap_or(after);
        let from = text.len() - unit.len();
        let Some(first) = unit.chars().next() else { continue };
        if HAN.contains(first) {
            out.push(at..from + first.len_utf8());
        } else if from > at + 1 {
            let end = unit.find(|c: char| !(c.is_alphanumeric() || "%‰°/²³".contains(c)) || is_cjk(c)).unwrap_or(unit.len());
            if LATIN.contains(&&unit[..end]) {
                out.push(at..from + end);
            }
        }
    }
    out
}

fn is_cjk(c: char) -> bool {
    ('\u{2E80}'..='\u{9FFF}').contains(&c)
}

#[cfg(test)]
mod tests {
    use super::ranges;

    fn kept(text: &str) -> Vec<&str> {
        ranges(text).into_iter().map(|r| &text[r]).collect()
    }

    #[test]
    fn a_number_keeps_its_unit_and_nothing_else() {
        assert_eq!(kept("内存 512 GB，延迟 20 ms。"), ["2 GB", "0 ms"]);
        assert_eq!(kept("16 GB内存，跑 30 天，共3个"), ["6 GB", "0 天", "3个"]);
        assert_eq!(kept("At 90 km/h for 5 min, 45 % full"), ["0 km/h", "5 min", "5 %"]);
        assert!(kept("5 minutes, 3 cats, v2 of 2026 and GB 12").is_empty());
        assert!(kept("").is_empty());
        assert!(kept("7 ").is_empty());
    }
}
