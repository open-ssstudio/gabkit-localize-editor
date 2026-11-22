//! GKRT argument specifiers (`{n:SPEC}`, contract v2) and per-language number symbols.
//!
//! The formatting here mirrors what the GabKit runtime does with the same specifier, so the
//! preview shows the final text. It is deterministic and uses decimal arithmetic on the shortest
//! round-trip text of a number, never a platform locale.
//!
//! | SPEC | Value | Result |
//! |---|---|---|
//! | `F<d>` (d 0..6) | number | d decimals, half away from zero |
//! | `P`, `P<d>` | number | value x 100 like `F<d>`; plain `P` keeps up to 6 decimals, trimmed |
//! | `N`, `N<d>` | number | grouped thousands, d decimals (default 0) |
//! | `D<w>` (w 1..9) | integer | zero-padded to width w, the sign before the padding |
//! | `O<k>` | integer | value + k |

/// Most decimals `F`, `P` and `N` accept.
pub const MAX_DECIMALS: u8 = 6;
/// Widest `D` padding.
pub const MAX_PAD_WIDTH: u8 = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberSpec {
    Fixed(u8),
    Percent(Option<u8>),
    Grouped(u8),
    Pad(u8),
    Offset(i64),
}

impl NumberSpec {
    /// Parses a specifier. ASCII and case-sensitive, as in the contract.
    pub fn parse(spec: &str) -> Result<Self, String> {
        let bad = || {
            format!(
                "{spec:?} is not a number format; use F<d>, P, P<d>, N, N<d>, D<w> or O<k> (d 0..{MAX_DECIMALS}, w 1..{MAX_PAD_WIDTH})"
            )
        };
        let mut chars = spec.chars();
        let kind = chars.next().ok_or_else(bad)?;
        let rest = chars.as_str();
        let decimals = |text: &str| -> Result<u8, String> {
            if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(bad());
            }
            text.parse::<u8>()
                .ok()
                .filter(|value| *value <= MAX_DECIMALS)
                .ok_or_else(bad)
        };
        match kind {
            'F' => decimals(rest).map(Self::Fixed),
            'P' if rest.is_empty() => Ok(Self::Percent(None)),
            'P' => decimals(rest).map(|digits| Self::Percent(Some(digits))),
            'N' if rest.is_empty() => Ok(Self::Grouped(0)),
            'N' => decimals(rest).map(Self::Grouped),
            'D' => {
                if rest.is_empty() || !rest.bytes().all(|byte| byte.is_ascii_digit()) {
                    return Err(bad());
                }
                rest.parse::<u8>()
                    .ok()
                    .filter(|width| (1..=MAX_PAD_WIDTH).contains(width))
                    .map(Self::Pad)
                    .ok_or_else(bad)
            }
            'O' => {
                let digits = rest.strip_prefix(['-', '+']).unwrap_or(rest);
                if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                    return Err(bad());
                }
                rest.parse::<i64>().map(Self::Offset).map_err(|_| bad())
            }
            _ => Err(bad()),
        }
    }

    /// `D` and `O` work on integers only; the others accept any number.
    pub fn needs_integer(self) -> bool {
        matches!(self, Self::Pad(_) | Self::Offset(_))
    }
}

/// Splits a placeholder body such as `10.0:F1` into `("10.0", Some("F1"))`. The tail is a
/// specifier candidate when it is one capital letter followed by digits or a sign, so a body
/// like `a:b` keeps its colon.
pub fn split_spec(body: &str) -> (&str, Option<&str>) {
    if let Some((name, tail)) = body.rsplit_once(':') {
        let mut chars = tail.chars();
        let looks_like_spec = chars.next().is_some_and(|first| first.is_ascii_uppercase())
            && chars.all(|character| character.is_ascii_digit() || matches!(character, '-' | '+'));
        if looks_like_spec && !name.is_empty() {
            return (name, Some(tail));
        }
    }
    (body, None)
}

/// The value of one runtime argument, as the game would pass it.
#[derive(Debug, Clone, PartialEq)]
pub enum ArgValue {
    Int(i64),
    Float(f64),
    Bool(bool),
    Text(String),
}

impl ArgValue {
    pub fn is_number(&self) -> bool {
        matches!(self, Self::Int(_) | Self::Float(_))
    }
}

/// Decimal separator, group separator and percent pattern (one `{}` for the number).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberSymbols {
    pub decimal: &'static str,
    pub group: &'static str,
    pub percent: &'static str,
}

/// What a GabKit locale uses when `languages.json` carries no `number` object.
pub const DEFAULT_SYMBOLS: NumberSymbols = NumberSymbols {
    decimal: ".",
    group: ",",
    percent: "{}%",
};

const fn symbols(
    decimal: &'static str,
    group: &'static str,
    percent: &'static str,
) -> NumberSymbols {
    NumberSymbols {
        decimal,
        group,
        percent,
    }
}

const NBSP: &str = "\u{a0}";
const NNBSP: &str = "\u{202f}";

/// Number symbols for the CLDR locales whose values are certain. Keys are lowercase; the full
/// code is tried first, then its language subtag. None means "use `DEFAULT_SYMBOLS`", which
/// is also what CLDR gives en, ja, ko, zh, th, hi and ms.
pub fn number_symbols(code: &str) -> Option<NumberSymbols> {
    let lower = code.trim().replace('_', "-").to_ascii_lowercase();
    let primary = lower.split('-').next().unwrap_or_default();
    let by = |key: &str| -> Option<NumberSymbols> {
        Some(match key {
            "en" | "ja" | "ko" | "zh" | "th" | "hi" | "ms" => DEFAULT_SYMBOLS,
            "es-mx" => DEFAULT_SYMBOLS,
            "vi" | "id" | "it" | "pt" | "nl" => symbols(",", ".", "{}%"),
            "de" | "da" => symbols(",", ".", "{}\u{a0}%"),
            "es" => symbols(",", ".", "{}\u{a0}%"),
            "tr" => symbols(",", ".", "%{}"),
            "fr" => symbols(",", NNBSP, "{}\u{202f}%"),
            "ru" => symbols(",", NBSP, "{}\u{a0}%"),
            "pl" => symbols(",", NBSP, "{}%"),
            _ => return None,
        })
    };
    by(&lower).or_else(|| by(primary))
}

/// Symbols for a language code, `DEFAULT_SYMBOLS` when the table has none.
pub fn symbols_for(code: &str) -> NumberSymbols {
    number_symbols(code).unwrap_or(DEFAULT_SYMBOLS)
}

/// Formats `value` the way the runtime formats `{n}` or `{n:SPEC}`.
pub fn format_argument(
    value: &ArgValue,
    spec: Option<NumberSpec>,
    symbols: &NumberSymbols,
) -> Result<String, String> {
    let Some(spec) = spec else {
        return Ok(match value {
            ArgValue::Int(number) => number.to_string(),
            ArgValue::Float(number) => shortest(*number)?,
            ArgValue::Bool(flag) => flag.to_string(),
            ArgValue::Text(text) => text.clone(),
        });
    };
    if !value.is_number() {
        return Err("a number format needs a number argument".to_string());
    }
    if spec.needs_integer() && !matches!(value, ArgValue::Int(_)) {
        return Err("this number format needs an integer argument".to_string());
    }
    match spec {
        NumberSpec::Fixed(digits) => Ok(localize(
            &fixed(&decimal_text(value)?, digits),
            symbols,
            false,
        )),
        NumberSpec::Percent(digits) => {
            let scaled = shift_two_places(&decimal_text(value)?);
            let text = match digits {
                Some(digits) => fixed(&scaled, digits),
                None => trim_zeros(&fixed(&scaled, MAX_DECIMALS)),
            };
            let number = localize(&text, symbols, false);
            Ok(symbols.percent.replacen("{}", &number, 1))
        }
        NumberSpec::Grouped(digits) => Ok(localize(
            &fixed(&decimal_text(value)?, digits),
            symbols,
            true,
        )),
        NumberSpec::Pad(width) => {
            let ArgValue::Int(number) = value else {
                unreachable!("checked integer");
            };
            let sign = if *number < 0 { "-" } else { "" };
            Ok(format!(
                "{sign}{:0>width$}",
                number.unsigned_abs(),
                width = usize::from(width)
            ))
        }
        NumberSpec::Offset(offset) => {
            let ArgValue::Int(number) = value else {
                unreachable!("checked integer");
            };
            number
                .checked_add(offset)
                .map(|sum| sum.to_string())
                .ok_or_else(|| "the offset overflows a 64-bit integer".to_string())
        }
    }
}

fn shortest(number: f64) -> Result<String, String> {
    if number.is_finite() {
        Ok(format!("{number}"))
    } else {
        Err("the number is not finite".to_string())
    }
}

/// The number as plain decimal text, `-12.5`, with no exponent.
fn decimal_text(value: &ArgValue) -> Result<String, String> {
    match value {
        ArgValue::Int(number) => Ok(number.to_string()),
        // `Display` for f64 is the shortest round-trip form and never uses an exponent.
        ArgValue::Float(number) => shortest(*number),
        _ => Err("a number format needs a number argument".to_string()),
    }
}

fn split_sign(text: &str) -> (&str, &str) {
    match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text),
    }
}

/// Moves the decimal point two places right: the exact value times 100.
fn shift_two_places(text: &str) -> String {
    let (sign, rest) = split_sign(text);
    let (whole, fraction) = rest.split_once('.').unwrap_or((rest, ""));
    let mut fraction = fraction.to_string();
    while fraction.len() < 2 {
        fraction.push('0');
    }
    let (moved, kept) = fraction.split_at(2);
    let whole = format!("{whole}{moved}");
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    if kept.is_empty() {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{kept}")
    }
}

/// `digits` decimals, half away from zero, on decimal text. A result of zero has no sign.
fn fixed(text: &str, digits: u8) -> String {
    let digits = usize::from(digits);
    let (sign, rest) = split_sign(text);
    let (whole, fraction) = rest.split_once('.').unwrap_or((rest, ""));
    let mut kept = format!(
        "{whole}{:0<digits$}",
        &fraction[..fraction.len().min(digits)]
    );
    let round_up = fraction
        .as_bytes()
        .get(digits)
        .is_some_and(|digit| *digit >= b'5');
    if round_up {
        let mut bytes = kept.into_bytes();
        let mut index = bytes.len();
        loop {
            if index == 0 {
                bytes.insert(0, b'1');
                break;
            }
            index -= 1;
            if bytes[index] == b'9' {
                bytes[index] = b'0';
            } else {
                bytes[index] += 1;
                break;
            }
        }
        kept = String::from_utf8(bytes).expect("ascii digits");
    }
    let split_at = kept.len() - digits;
    let (whole, fraction) = kept.split_at(split_at);
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    let is_zero = whole == "0" && fraction.bytes().all(|digit| digit == b'0');
    let sign = if is_zero { "" } else { sign };
    if digits == 0 {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{fraction}")
    }
}

fn trim_zeros(text: &str) -> String {
    if !text.contains('.') {
        return text.to_string();
    }
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Puts the locale's separators into plain decimal text, grouping the integer part by three
/// digits when asked.
fn localize(text: &str, symbols: &NumberSymbols, group: bool) -> String {
    let (sign, rest) = split_sign(text);
    let (whole, fraction) = rest.split_once('.').unwrap_or((rest, ""));
    let mut out = String::from(sign);
    if group {
        for (index, digit) in whole.chars().enumerate() {
            if index > 0 && (whole.len() - index) % 3 == 0 {
                out.push_str(symbols.group);
            }
            out.push(digit);
        }
    } else {
        out.push_str(whole);
    }
    if !fraction.is_empty() {
        out.push_str(symbols.decimal);
        out.push_str(fraction);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(value: ArgValue, spec: &str) -> String {
        format_argument(
            &value,
            Some(NumberSpec::parse(spec).unwrap()),
            &DEFAULT_SYMBOLS,
        )
        .unwrap()
    }

    #[test]
    fn parses_every_specifier_and_rejects_the_rest() {
        assert_eq!(NumberSpec::parse("F1"), Ok(NumberSpec::Fixed(1)));
        assert_eq!(NumberSpec::parse("F0"), Ok(NumberSpec::Fixed(0)));
        assert_eq!(NumberSpec::parse("P"), Ok(NumberSpec::Percent(None)));
        assert_eq!(NumberSpec::parse("P2"), Ok(NumberSpec::Percent(Some(2))));
        assert_eq!(NumberSpec::parse("N"), Ok(NumberSpec::Grouped(0)));
        assert_eq!(NumberSpec::parse("N3"), Ok(NumberSpec::Grouped(3)));
        assert_eq!(NumberSpec::parse("D3"), Ok(NumberSpec::Pad(3)));
        assert_eq!(NumberSpec::parse("O2"), Ok(NumberSpec::Offset(2)));
        assert_eq!(NumberSpec::parse("O-2"), Ok(NumberSpec::Offset(-2)));
        for bad in [
            "", "F", "F7", "f1", "D", "D0", "D10", "O", "Ox", "P7", "X1", "N-1", "F1x",
        ] {
            assert!(NumberSpec::parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn splits_a_specifier_off_a_placeholder_body() {
        assert_eq!(split_spec("10.0:F1"), ("10.0", Some("F1")));
        assert_eq!(split_spec("hp:P"), ("hp", Some("P")));
        assert_eq!(split_spec("0:O-2"), ("0", Some("O-2")));
        assert_eq!(split_spec("a:b"), ("a:b", None));
        assert_eq!(split_spec("10:30"), ("10:30", None));
        assert_eq!(split_spec(":F1"), (":F1", None));
        assert_eq!(split_spec("plain"), ("plain", None));
    }

    #[test]
    fn fixed_rounds_half_away_from_zero() {
        assert_eq!(run(ArgValue::Float(2.25), "F1"), "2.3");
        assert_eq!(run(ArgValue::Float(-2.25), "F1"), "-2.3");
        assert_eq!(run(ArgValue::Float(2.5), "F0"), "3");
        assert_eq!(run(ArgValue::Float(0.04), "F1"), "0.0");
        assert_eq!(run(ArgValue::Float(-0.04), "F1"), "0.0");
        assert_eq!(run(ArgValue::Float(9.96), "F1"), "10.0");
        assert_eq!(run(ArgValue::Int(5), "F2"), "5.00");
        assert_eq!(run(ArgValue::Float(1234.5), "F6"), "1234.500000");
    }

    #[test]
    fn percent_scales_by_one_hundred() {
        assert_eq!(run(ArgValue::Float(0.25), "P"), "25%");
        assert_eq!(run(ArgValue::Float(0.255), "P"), "25.5%");
        assert_eq!(run(ArgValue::Float(0.25), "P1"), "25.0%");
        assert_eq!(run(ArgValue::Float(0.12345), "P1"), "12.3%");
        assert_eq!(run(ArgValue::Int(1), "P"), "100%");
        assert_eq!(run(ArgValue::Float(-0.5), "P"), "-50%");
        assert_eq!(run(ArgValue::Float(0.0), "P"), "0%");
        assert_eq!(run(ArgValue::Float(0.000_000_004), "P"), "0%");
    }

    #[test]
    fn grouped_uses_the_locale_symbols() {
        assert_eq!(run(ArgValue::Float(12345.6), "N1"), "12,345.6");
        assert_eq!(run(ArgValue::Int(1_234_567), "N"), "1,234,567");
        assert_eq!(run(ArgValue::Int(-999), "N"), "-999");
        assert_eq!(run(ArgValue::Int(-1000), "N"), "-1,000");
        let de = symbols_for("de-DE");
        let number =
            format_argument(&ArgValue::Float(12345.6), Some(NumberSpec::Grouped(1)), &de).unwrap();
        assert_eq!(number, "12.345,6");
        let percent =
            format_argument(&ArgValue::Float(0.25), Some(NumberSpec::Percent(None)), &de).unwrap();
        assert_eq!(percent, "25\u{a0}%");
        let tr = symbols_for("tr");
        let percent =
            format_argument(&ArgValue::Float(0.25), Some(NumberSpec::Percent(None)), &tr).unwrap();
        assert_eq!(percent, "%25");
    }

    #[test]
    fn pad_and_offset_are_integer_only() {
        assert_eq!(run(ArgValue::Int(7), "D3"), "007");
        assert_eq!(run(ArgValue::Int(-7), "D3"), "-007");
        assert_eq!(run(ArgValue::Int(12345), "D3"), "12345");
        assert_eq!(run(ArgValue::Int(7), "O2"), "9");
        assert_eq!(run(ArgValue::Int(7), "O-10"), "-3");
        assert!(format_argument(
            &ArgValue::Float(1.5),
            NumberSpec::parse("D3").ok(),
            &DEFAULT_SYMBOLS
        )
        .is_err());
        assert!(format_argument(
            &ArgValue::Text("x".into()),
            NumberSpec::parse("F1").ok(),
            &DEFAULT_SYMBOLS
        )
        .is_err());
        assert!(format_argument(
            &ArgValue::Bool(true),
            NumberSpec::parse("N").ok(),
            &DEFAULT_SYMBOLS
        )
        .is_err());
    }

    #[test]
    fn no_specifier_prints_the_value_as_is() {
        let plain = |value| format_argument(&value, None, &DEFAULT_SYMBOLS).unwrap();
        assert_eq!(plain(ArgValue::Int(5)), "5");
        assert_eq!(plain(ArgValue::Float(2.5)), "2.5");
        assert_eq!(plain(ArgValue::Bool(true)), "true");
        assert_eq!(plain(ArgValue::Text("hi".into())), "hi");
    }

    #[test]
    fn symbols_come_from_the_full_code_then_the_language() {
        assert_eq!(symbols_for("vi-VN").decimal, ",");
        assert_eq!(symbols_for("pt-BR").group, ".");
        assert_eq!(symbols_for("es-MX").decimal, ".");
        assert_eq!(symbols_for("zh-TW"), DEFAULT_SYMBOLS);
        assert_eq!(symbols_for("xx"), DEFAULT_SYMBOLS);
        assert!(number_symbols("xx").is_none());
        assert_eq!(symbols_for("fr").percent, "{}\u{202f}%");
    }
}
