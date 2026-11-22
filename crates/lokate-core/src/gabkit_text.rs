//! TMP-style resolved text to GabKit rich text (GKRT source grammar).
//!
//! The grammar and its escapes are defined by GabKit's `ui/src/text/rich.zig`: the tags
//! `b i style color size icon link fx nobr`, `{0}`..`{9}` arguments (each with an optional number
//! specifier, `{0:F1}`), and the escapes `\<`, `\{` and `\\`. Lokate keeps style names (`<style=name>`), turns `<sprite name=X>` into
//! `<icon=X/>` and `<br>` into a newline, and applies `<uppercase>` / `<lowercase>` to the
//! text. Everything GKRT cannot express is reported, never passed through.
//!
//! Source escapes: a source `\<`, `\{` or `\\` is already the GKRT escape of that character and passes
//! through; any other backslash is a literal backslash and is doubled. TMP's colour shorthand
//! `<#RRGGBB>` becomes `<color=#RRGGBB>`, closed by `</color>`.

use crate::number_format::NumberSpec;

pub const CODE_UNSUPPORTED_TAG: &str = "gabkit_unsupported_tag";
pub const CODE_UNBALANCED_TAG: &str = "gabkit_unbalanced_tag";
pub const CODE_UNKNOWN_STYLE: &str = "gabkit_unknown_style";
pub const CODE_ARGUMENT_INDEX: &str = "gabkit_argument_index";
pub const CODE_ARGUMENT_SPEC: &str = "gabkit_argument_spec";
pub const CODE_UNESCAPED: &str = "gabkit_unescaped_character";
pub const CODE_INVALID_TAG: &str = "gabkit_invalid_tag";
pub const CODE_INVALID_OUTPUT: &str = "gabkit_invalid_output";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GkrtIssue {
    pub code: &'static str,
    pub message: String,
}

impl GkrtIssue {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GkrtConversion {
    pub text: String,
    pub issues: Vec<GkrtIssue>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Frame {
    Bold,
    Italic,
    Style,
    Color,
    Size,
    Link,
    Fx,
    Nobr,
    Upper,
    Lower,
}

impl Frame {
    fn tag(self) -> &'static str {
        match self {
            Frame::Bold => "b",
            Frame::Italic => "i",
            Frame::Style => "style",
            Frame::Color => "color",
            Frame::Size => "size",
            Frame::Link => "link",
            Frame::Fx => "fx",
            Frame::Nobr => "nobr",
            Frame::Upper => "uppercase",
            Frame::Lower => "lowercase",
        }
    }

    /// Case frames are applied at generate time and leave no tag in the output.
    fn emits_tag(self) -> bool {
        !matches!(self, Frame::Upper | Frame::Lower)
    }
}

/// Names are ASCII letters, digits and `._-:`, as in GabKit's `validName`.
pub fn is_valid_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-:".contains(&byte))
}

/// Converts resolved TMP-style text. `known_style` reports whether `style.json` defines a name.
/// `language` is the column's language code; `tr` and `az` get the dotted and dotless `i` case rules.
pub fn tmp_to_gkrt(
    input: &str,
    known_style: &dyn Fn(&str) -> bool,
    language: &str,
) -> GkrtConversion {
    let primary = language.split(['-', '_']).next().unwrap_or_default();
    let mut converter = Converter {
        out: String::with_capacity(input.len() + 16),
        stack: Vec::new(),
        protected: Vec::new(),
        issues: Vec::new(),
        known_style,
        turkic: primary.eq_ignore_ascii_case("tr") || primary.eq_ignore_ascii_case("az"),
    };
    converter.run(input);
    GkrtConversion {
        text: converter.out,
        issues: converter.issues,
    }
}

/// Sits where markup was while a case frame's text is mapped as one string. It is a format
/// character, so the case rules look through it (final sigma), and it is never case-mapped.
const SENTINEL: char = '\u{2060}';

struct Open {
    frame: Frame,
    /// Whether the open tag was written, so its close is too.
    written: bool,
    /// Start in `out` of everything inside the frame.
    start: usize,
}

struct Converter<'a> {
    out: String,
    stack: Vec<Open>,
    /// Byte ranges of `out` that case frames must not touch: markup and text an inner case frame
    /// already mapped. Only recorded while a case frame is open.
    protected: Vec<(usize, usize)>,
    issues: Vec<GkrtIssue>,
    known_style: &'a dyn Fn(&str) -> bool,
    turkic: bool,
}

impl Converter<'_> {
    fn run(&mut self, input: &str) {
        let mut i = 0;
        while i < input.len() {
            let rest = &input[i..];
            let mut chars = rest.chars();
            let ch = chars.next().expect("non-empty rest");
            match ch {
                '<' => i += self.angle(rest),
                '{' => i += self.brace(rest),
                '\\' => match chars.next() {
                    // Already a GKRT escape.
                    Some(next @ ('<' | '{' | '\\')) => {
                        if next == '{' {
                            self.escaped_argument(&rest[2..]);
                        }
                        self.out.push('\\');
                        self.out.push(next);
                        i += 2;
                    }
                    _ => {
                        self.out.push_str("\\\\");
                        i += 1;
                    }
                },
                '\r' => {
                    self.out.push('\n');
                    i += if rest.starts_with("\r\n") { 2 } else { 1 };
                }
                _ => {
                    self.out.push(ch);
                    i += ch.len_utf8();
                }
            }
        }
        while let Some(open) = self.stack.pop() {
            self.issues.push(GkrtIssue::new(
                CODE_UNBALANCED_TAG,
                format!("tag <{}> is never closed", open.frame.tag()),
            ));
            if open.written {
                self.emit(&format!("</{}>", open.frame.tag()));
            } else if !open.frame.emits_tag() {
                self.apply_case(open.frame, open.start);
            }
        }
    }

    /// `\{0}` is a literal "{0}", never an argument. It usually comes from a named placeholder
    /// that follows a backslash and was numbered on the way here, so it is an error.
    fn escaped_argument(&mut self, after: &str) {
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 && after[digits..].starts_with('}') {
            self.issues.push(GkrtIssue::new(
                CODE_UNESCAPED,
                format!(
                    "\\{{{}}} would show the text {{{0}}} instead of an argument; remove the backslash, or use another wording for a literal {{{0}}}",
                    &after[..digits]
                ),
            ));
        }
    }

    fn in_case(&self) -> bool {
        self.stack.iter().any(|open| !open.frame.emits_tag())
    }

    /// Writes markup that must not be case-mapped.
    fn emit(&mut self, markup: &str) {
        let start = self.out.len();
        self.out.push_str(markup);
        if self.in_case() {
            self.protected.push((start, self.out.len()));
        }
    }

    /// Case-maps everything written since `start`, except protected ranges, as one string so that
    /// context rules such as final sigma see across tags.
    fn apply_case(&mut self, frame: Frame, start: usize) {
        let first = self.protected.partition_point(|&(from, _)| from < start);
        let inner = self.protected.split_off(first);
        let tail = self.out.split_off(start);
        let mut plain = Vec::with_capacity(inner.len() + 1);
        let mut kept = Vec::with_capacity(inner.len());
        let mut at = 0;
        for &(from, to) in &inner {
            plain.push(&tail[at..from - start]);
            kept.push(&tail[from - start..to - start]);
            at = to - start;
        }
        plain.push(&tail[at..]);
        let upper = frame == Frame::Upper;
        let mapped: Vec<String> = if tail.contains(SENTINEL) {
            plain
                .iter()
                .map(|text| map_case(text, upper, self.turkic))
                .collect()
        } else {
            let joined = plain.join(&SENTINEL.to_string());
            map_case(&joined, upper, self.turkic)
                .split(SENTINEL)
                .map(str::to_string)
                .collect()
        };
        debug_assert_eq!(mapped.len(), kept.len() + 1);
        self.out.push_str(&mapped[0]);
        for (markup, text) in kept.iter().zip(&mapped[1..]) {
            self.out.push_str(markup);
            self.out.push_str(text);
        }
        if self.in_case() {
            self.protected.push((start, self.out.len()));
        }
    }

    /// Returns the bytes consumed.
    fn brace(&mut self, rest: &str) -> usize {
        let bytes = rest.as_bytes();
        if bytes.len() >= 3 && bytes[1].is_ascii_digit() && bytes[2] == b'}' {
            self.emit(&rest[..3]);
            return 3;
        }
        if bytes.len() >= 4 && bytes[1].is_ascii_digit() && bytes[2] == b':' {
            if let Some(end) = rest.find('}') {
                if let Err(why) = NumberSpec::parse(&rest[3..end]) {
                    self.issues.push(GkrtIssue::new(
                        CODE_ARGUMENT_SPEC,
                        format!("argument {}: {why}", &rest[..=end]),
                    ));
                }
                self.emit(&rest[..=end]);
                return end + 1;
            }
        }
        if let Some(end) = rest.find('}') {
            let body = &rest[1..end];
            let looks_like_argument = !body.is_empty()
                && !body.contains(|c: char| c.is_whitespace() || c == '{' || c == '<');
            if looks_like_argument {
                if body.bytes().all(|byte| byte.is_ascii_digit()) {
                    self.issues.push(GkrtIssue::new(
                        CODE_ARGUMENT_INDEX,
                        format!("argument {{{body}}} is above {{9}}; GabKit arguments are {{0}} to {{9}}"),
                    ));
                } else {
                    self.issues.push(GkrtIssue::new(
                        CODE_UNESCAPED,
                        format!(
                            "{{{body}}} is not a GabKit argument ({{0}} to {{9}}); write \\{{ in the source for a literal brace"
                        ),
                    ));
                }
            }
        }
        self.out.push_str("\\{");
        1
    }

    /// Returns the bytes consumed.
    fn angle(&mut self, rest: &str) -> usize {
        let after = rest[1..].strip_prefix('/').unwrap_or(&rest[1..]);
        let shorthand = rest[1..].starts_with('#');
        if !shorthand && !after.starts_with(|c: char| c.is_ascii_alphabetic()) {
            // Prose such as "HP < 50": a literal character.
            self.out.push_str("\\<");
            return 1;
        }
        let Some(stop) = rest.find('>') else {
            self.unterminated();
            return 1;
        };
        let raw = &rest[1..stop];
        if raw.contains('<') {
            self.unterminated();
            return 1;
        }
        self.tag(raw);
        stop + 1
    }

    fn unterminated(&mut self) {
        self.issues.push(GkrtIssue::new(
            CODE_UNESCAPED,
            "'<' starts a tag that is never closed with '>'; write \\< in the source for a literal '<'",
        ));
        self.out.push_str("\\<");
    }

    fn tag(&mut self, raw: &str) {
        if raw.starts_with('#') {
            return self.color_shorthand(raw);
        }
        let closing = raw.starts_with('/');
        let body = &raw[usize::from(closing)..];
        let self_closing = body.ends_with('/');
        let body = body.strip_suffix('/').unwrap_or(body);
        let name_end = body
            .find(|c: char| c == '=' || c.is_whitespace())
            .unwrap_or(body.len());
        let name = body[..name_end].to_ascii_lowercase();
        let rest = &body[name_end..];

        let frame = match name.as_str() {
            "b" => Some(Frame::Bold),
            "i" => Some(Frame::Italic),
            "style" => Some(Frame::Style),
            "color" => Some(Frame::Color),
            "size" => Some(Frame::Size),
            "link" => Some(Frame::Link),
            "fx" => Some(Frame::Fx),
            "nobr" => Some(Frame::Nobr),
            "uppercase" => Some(Frame::Upper),
            "lowercase" => Some(Frame::Lower),
            _ => None,
        };
        if let Some(frame) = frame {
            if closing {
                self.close(frame, rest.trim(), self_closing, raw);
            } else {
                self.open(frame, rest, self_closing, raw);
            }
            return;
        }
        match name.as_str() {
            "br" if !closing && rest.trim().is_empty() => self.emit("\n"),
            "icon" if !closing => self.icon(rest, self_closing, raw),
            "sprite" if !closing => self.sprite(rest, raw),
            _ => self.issues.push(GkrtIssue::new(
                CODE_UNSUPPORTED_TAG,
                format!("tag <{raw}> is not supported by GabKit rich text"),
            )),
        }
    }

    fn bad_tag(&mut self, raw: &str, why: &str) {
        self.issues.push(GkrtIssue::new(
            CODE_INVALID_TAG,
            format!("tag <{raw}> is malformed: {why}"),
        ));
    }

    fn close(&mut self, frame: Frame, rest: &str, self_closing: bool, raw: &str) {
        if !rest.is_empty() || self_closing {
            self.bad_tag(raw, "a closing tag takes no value");
            return;
        }
        match self.stack.last() {
            Some(top) if top.frame == frame => {
                let open = self.stack.pop().expect("checked above");
                if frame.emits_tag() {
                    if open.written {
                        self.emit(&format!("</{}>", frame.tag()));
                    }
                } else {
                    self.apply_case(frame, open.start);
                }
            }
            Some(top) => {
                let message = format!(
                    "</{}> closes <{}>; tags must nest properly",
                    frame.tag(),
                    top.frame.tag()
                );
                self.issues
                    .push(GkrtIssue::new(CODE_UNBALANCED_TAG, message));
            }
            None => self.issues.push(GkrtIssue::new(
                CODE_UNBALANCED_TAG,
                format!("</{}> has no matching open tag", frame.tag()),
            )),
        }
    }

    /// TMP's `<#RRGGBB>`, closed by `</color>`. Never prose: a bad value is an invalid tag.
    fn color_shorthand(&mut self, raw: &str) {
        if raw.ends_with('/') {
            return self.bad_tag(raw, "only <icon=name/> is self-closing");
        }
        let color = normalize_color(raw).filter(|color| color.starts_with('#'));
        if color.is_none() {
            self.bad_tag(raw, "color must be #RGB, #RGBA, #RRGGBB or #RRGGBBAA");
        }
        self.stack.push(Open {
            frame: Frame::Color,
            written: color.is_some(),
            start: self.out.len(),
        });
        if let Some(color) = color {
            self.emit(&format!("<color={color}>"));
        }
    }

    fn open(&mut self, frame: Frame, rest: &str, self_closing: bool, raw: &str) {
        if self_closing {
            self.bad_tag(raw, "only <icon=name/> is self-closing");
            return;
        }
        let markup = self.open_markup(frame, rest, raw);
        // A rejected tag still opens a frame so that its closing tag does not cascade.
        let written = markup.is_some() && frame.emits_tag();
        self.stack.push(Open {
            frame,
            written,
            start: self.out.len(),
        });
        if let (true, Some(markup)) = (written, markup) {
            self.emit(&markup);
        }
    }

    /// Returns the GKRT opening tag, or None after reporting an issue.
    fn open_markup(&mut self, frame: Frame, rest: &str, raw: &str) -> Option<String> {
        let has_value = matches!(
            frame,
            Frame::Style | Frame::Color | Frame::Size | Frame::Link | Frame::Fx
        );
        let value = rest.strip_prefix('=').map(unquote);
        match (has_value, value) {
            (true, None) => {
                self.bad_tag(raw, "a value is required");
                return None;
            }
            (false, Some(_)) => {
                self.bad_tag(raw, "this tag takes no value");
                return None;
            }
            (false, None) if !rest.trim().is_empty() => {
                self.bad_tag(raw, "this tag takes no attributes");
                return None;
            }
            _ => {}
        }
        let markup = match (frame, value) {
            (Frame::Style, Some(name)) => {
                if !is_valid_name(name) {
                    self.bad_tag(raw, "style names use letters, digits and ._-:");
                    return None;
                }
                if !(self.known_style)(name) {
                    self.issues.push(GkrtIssue::new(
                        CODE_UNKNOWN_STYLE,
                        format!("style \"{name}\" is not defined in style.json"),
                    ));
                }
                format!("<style={name}>")
            }
            (Frame::Color, Some(value)) => match normalize_color(value) {
                Some(color) => format!("<color={color}>"),
                None => {
                    self.bad_tag(raw, "color must be #RRGGBB, #RRGGBBAA or a palette name");
                    return None;
                }
            },
            (Frame::Size, Some(value)) => {
                if !is_valid_size(value) {
                    self.bad_tag(raw, "size must be N% or Nem");
                    return None;
                }
                format!("<size={value}>")
            }
            (Frame::Link | Frame::Fx, Some(name)) => {
                if !is_valid_name(name) {
                    self.bad_tag(raw, "names use letters, digits and ._-:");
                    return None;
                }
                format!("<{}={name}>", frame.tag())
            }
            (frame, None) => format!("<{}>", frame.tag()),
            _ => unreachable!("value presence was checked"),
        };
        Some(markup)
    }

    fn icon(&mut self, rest: &str, self_closing: bool, raw: &str) {
        let Some(name) = rest.strip_prefix('=').map(unquote) else {
            return self.bad_tag(raw, "an icon name is required");
        };
        if !self_closing {
            return self.bad_tag(raw, "write <icon=name/>");
        }
        if !is_valid_name(name) {
            return self.bad_tag(raw, "icon names use letters, digits and ._-:");
        }
        self.emit(&format!("<icon={name}/>"));
    }

    fn sprite(&mut self, rest: &str, raw: &str) {
        let mut name = None;
        for (key, value) in attributes(rest) {
            if key != "name" || name.is_some() {
                return self.issues.push(GkrtIssue::new(
                    CODE_UNSUPPORTED_TAG,
                    format!("tag <{raw}> uses sprite attribute \"{key}\"; only name is supported"),
                ));
            }
            if value.is_empty() {
                return self.bad_tag(raw, "the sprite name has no value");
            }
            name = Some(value);
        }
        let Some(name) = name else {
            return self.bad_tag(raw, "a sprite needs name=...");
        };
        if !is_valid_name(name) {
            return self.bad_tag(raw, "sprite names use letters, digits and ._-:");
        }
        self.emit(&format!("<icon={name}/>"));
    }
}

fn map_case(text: &str, upper: bool, turkic: bool) -> String {
    match (upper, turkic) {
        (true, false) => text.to_uppercase(),
        (true, true) => text.replace('i', "\u{130}").to_uppercase(),
        (false, false) => text.to_lowercase(),
        (false, true) => text
            .replace('I', "\u{131}")
            .replace('\u{130}', "i")
            .to_lowercase(),
    }
}

fn unquote(value: &str) -> &str {
    let value = value.trim();
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

/// Parses `key=value` pairs after a tag name. A leading `="x"` is the TMP `sprite="asset"` form.
fn attributes(mut rest: &str) -> Vec<(String, &str)> {
    let mut pairs = Vec::new();
    let mut first = true;
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            return pairs;
        }
        let key_end = rest
            .find(|c: char| c == '=' || c.is_whitespace())
            .unwrap_or(rest.len());
        let key = if first && key_end == 0 {
            "sprite".to_string()
        } else {
            rest[..key_end].to_ascii_lowercase()
        };
        first = false;
        rest = rest[key_end..].trim_start();
        let Some(after_equals) = rest.strip_prefix('=') else {
            pairs.push((key, ""));
            continue;
        };
        let after_equals = after_equals.trim_start();
        let (value, remaining) = match after_equals.chars().next() {
            Some(quote @ ('"' | '\'')) => match after_equals[1..].find(quote) {
                Some(end) => (&after_equals[1..1 + end], &after_equals[end + 2..]),
                None => (&after_equals[1..], ""),
            },
            _ => {
                let end = after_equals
                    .find(char::is_whitespace)
                    .unwrap_or(after_equals.len());
                (&after_equals[..end], &after_equals[end..])
            }
        };
        pairs.push((key, value));
        rest = remaining;
    }
}

/// Accepts `#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA` and palette names; returns GKRT's spelling.
pub(crate) fn normalize_color(value: &str) -> Option<String> {
    let Some(hex) = value.strip_prefix('#') else {
        return is_valid_name(value).then(|| value.to_string());
    };
    if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        3 | 4 => Some(format!(
            "#{}",
            hex.chars().flat_map(|c| [c, c]).collect::<String>()
        )),
        6 | 8 => Some(format!("#{hex}")),
        _ => None,
    }
}

/// `N%` or `Nem` with digits and at most one dot, as GabKit's `size`.
pub(crate) fn is_valid_size(value: &str) -> bool {
    let number = value
        .strip_suffix('%')
        .or_else(|| value.strip_suffix("em"))
        .unwrap_or("");
    let digits = number.bytes().filter(u8::is_ascii_digit).count();
    let dots = number.bytes().filter(|byte| *byte == b'.').count();
    digits > 0
        && dots <= 1
        && number
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'.')
        && number
            .parse::<f32>()
            .is_ok_and(|n| n > 0.0 && n.is_finite())
}

/// Checks finished GKRT source the way GabKit's parser does. Returns the first problem.
pub fn check_gkrt(source: &str) -> Result<(), GkrtIssue> {
    let mut stack: Vec<&str> = Vec::new();
    let bytes = source.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => match bytes.get(i + 1) {
                Some(b'<' | b'{' | b'\\') => i += 2,
                _ => return Err(invalid_output(i, "bad escape")),
            },
            b'{' => {
                if bytes.len() >= i + 3 && bytes[i + 1].is_ascii_digit() && bytes[i + 2] == b'}' {
                    i += 3;
                } else if let Some(end) = argument_with_spec(&source[i..]) {
                    i += end;
                } else {
                    return Err(invalid_output(i, "bad argument"));
                }
            }
            b'<' => {
                let Some(stop) = source[i + 1..].find('>') else {
                    return Err(invalid_output(i, "unterminated tag"));
                };
                let raw = &source[i + 1..i + 1 + stop];
                check_tag(raw, &mut stack).map_err(|why| invalid_output(i, why))?;
                i += stop + 2;
            }
            _ => i += 1,
        }
    }
    if stack.is_empty() {
        Ok(())
    } else {
        Err(invalid_output(source.len(), "unclosed tag"))
    }
}

/// The argument slots of finished GKRT, `{n}` or `{n:SPEC}`, in order, as `(index, spec)`.
pub fn argument_slots(source: &str) -> Vec<(usize, Option<String>)> {
    let bytes = source.as_bytes();
    let mut slots = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'{' => {
                if bytes.len() >= i + 3 && bytes[i + 1].is_ascii_digit() && bytes[i + 2] == b'}' {
                    slots.push((usize::from(bytes[i + 1] - b'0'), None));
                    i += 3;
                } else if let Some(end) = argument_with_spec(&source[i..]) {
                    slots.push((
                        usize::from(bytes[i + 1] - b'0'),
                        Some(source[i + 3..i + end - 1].to_string()),
                    ));
                    i += end;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    slots
}

/// The icons and links of finished GKRT, each name with how often it appears. GabKit compares a
/// translation's icons and links with its source's by count, like its arguments.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MarkupTokens {
    pub icons: std::collections::BTreeMap<String, usize>,
    pub links: std::collections::BTreeMap<String, usize>,
}

pub fn markup_tokens(source: &str) -> MarkupTokens {
    let bytes = source.as_bytes();
    let mut tokens = MarkupTokens::default();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'<' => {
                let Some(stop) = source[i + 1..].find('>') else {
                    break;
                };
                let raw = &source[i + 1..i + 1 + stop];
                if let Some(name) = raw
                    .strip_prefix("icon=")
                    .and_then(|name| name.strip_suffix('/'))
                {
                    *tokens.icons.entry(name.to_string()).or_default() += 1;
                } else if let Some(name) = raw.strip_prefix("link=") {
                    *tokens.links.entry(name.to_string()).or_default() += 1;
                }
                i += stop + 2;
            }
            _ => i += 1,
        }
    }
    tokens
}

/// The length of `{n:SPEC}` at the start of `rest`, when its specifier is valid.
fn argument_with_spec(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    if bytes.len() < 4 || !bytes[1].is_ascii_digit() || bytes[2] != b':' {
        return None;
    }
    let end = rest.find('}')?;
    NumberSpec::parse(&rest[3..end]).ok().map(|_| end + 1)
}

fn invalid_output(offset: usize, why: &str) -> GkrtIssue {
    GkrtIssue::new(
        CODE_INVALID_OUTPUT,
        format!("generated GabKit rich text is invalid at byte {offset}: {why}"),
    )
}

fn check_tag<'a>(raw: &'a str, stack: &mut Vec<&'a str>) -> Result<(), &'static str> {
    let closing = raw.starts_with('/');
    let self_closing = raw.ends_with('/');
    if raw.is_empty() || (closing && self_closing) {
        return Err("bad tag");
    }
    let body = &raw[usize::from(closing)..raw.len() - usize::from(self_closing)];
    let (name, value) = match body.split_once('=') {
        Some((name, value)) => (name, Some(value)),
        None => (body, None),
    };
    let known = [
        "b", "i", "style", "color", "size", "icon", "link", "fx", "nobr",
    ];
    let Some(tag) = known.iter().find(|tag| **tag == name) else {
        return Err("unknown tag");
    };
    let has_value = matches!(*tag, "style" | "color" | "size" | "icon" | "link" | "fx");
    if closing {
        if value.is_some() || *tag == "icon" {
            return Err("bad tag");
        }
        return if stack.last() == Some(tag) {
            stack.pop();
            Ok(())
        } else {
            Err("mismatched close")
        };
    }
    if self_closing != (*tag == "icon") || has_value != value.is_some() {
        return Err("bad tag");
    }
    let value = value.unwrap_or("");
    if has_value
        && *tag != "size"
        && !(*tag == "color" && value.starts_with('#'))
        && !is_valid_name(value)
    {
        return Err("bad value");
    }
    match *tag {
        "color" if value.starts_with('#') => {
            if !(matches!(value.len(), 7 | 9) && value[1..].bytes().all(|b| b.is_ascii_hexdigit()))
            {
                return Err("bad value");
            }
        }
        "size" if !is_valid_size(value) => return Err("bad value"),
        _ => {}
    }
    if *tag != "icon" {
        stack.push(tag);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(input: &str) -> GkrtConversion {
        convert_in(input, "en")
    }

    fn convert_in(input: &str, language: &str) -> GkrtConversion {
        let result = tmp_to_gkrt(
            input,
            &|name| matches!(name, "info" | "hot" | "a.b-c:d"),
            language,
        );
        if result.issues.is_empty() {
            check_gkrt(&result.text).unwrap_or_else(|issue| {
                panic!(
                    "{input:?} converted to invalid {:?}: {}",
                    result.text, issue.message
                )
            });
        }
        result
    }

    fn ok(input: &str) -> String {
        let result = convert(input);
        assert!(result.issues.is_empty(), "{input:?}: {:?}", result.issues);
        result.text
    }

    fn codes(input: &str) -> Vec<&'static str> {
        convert(input)
            .issues
            .iter()
            .map(|issue| issue.code)
            .collect()
    }

    #[test]
    fn markup_tokens_count_icons_and_links() {
        let tokens = markup_tokens(r"<icon=a/> x <icon=a/><link=7>y</link>\<icon=b/> <b>z</b>");
        assert_eq!(tokens.icons.get("a"), Some(&2));
        assert!(!tokens.icons.contains_key("b"));
        assert_eq!(tokens.links.get("7"), Some(&1));
    }

    #[test]
    fn argument_slots_skip_escapes_and_read_specs() {
        assert_eq!(
            argument_slots(r"\{0} {1} {2:F1} {3:Q} <b>{0}</b> \\{1}"),
            vec![(1, None), (2, Some("F1".to_string())), (0, None), (1, None)]
        );
        assert!(argument_slots("no é arguments \\é {x}").is_empty());
    }

    #[test]
    fn plain_text_and_arguments_pass_through() {
        assert_eq!(
            ok("Deal {0} damage in {1} times."),
            "Deal {0} damage in {1} times."
        );
        assert_eq!(ok("Xin chào, 世界! 😀"), "Xin chào, 世界! 😀");
        assert_eq!(ok("[[prediction:slot]] tail"), "[[prediction:slot]] tail");
        assert_eq!(ok(""), "");
    }

    #[test]
    fn simple_tags_are_kept_and_names_lowercased() {
        assert_eq!(
            ok("<b>x</b><i>y</i><nobr>z</nobr>"),
            "<b>x</b><i>y</i><nobr>z</nobr>"
        );
        assert_eq!(ok("<B>x</B>"), "<b>x</b>");
        assert_eq!(ok("<style=info>x</style>"), "<style=info>x</style>");
        assert_eq!(
            ok("<style=\"a.b-c:d\">x</style>"),
            "<style=a.b-c:d>x</style>"
        );
        assert_eq!(ok("<link=\"tip_1\">x</link>"), "<link=tip_1>x</link>");
        assert_eq!(ok("<fx=wave>x</fx>"), "<fx=wave>x</fx>");
    }

    #[test]
    fn colors_normalise_hex_and_keep_palette_names() {
        assert_eq!(ok("<color=#ff0000>x</color>"), "<color=#ff0000>x</color>");
        assert_eq!(ok("<color=\"#F00\">x</color>"), "<color=#FF0000>x</color>");
        assert_eq!(ok("<color=#f008>x</color>"), "<color=#ff000088>x</color>");
        assert_eq!(
            ok("<color=#11223344>x</color>"),
            "<color=#11223344>x</color>"
        );
        assert_eq!(ok("<color=gold>x</color>"), "<color=gold>x</color>");
        assert_eq!(codes("<color=#12345>x</color>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<color=#gg0000>x</color>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<color>x</color>"), [CODE_INVALID_TAG]);
    }

    #[test]
    fn sizes_need_percent_or_em() {
        assert_eq!(ok("<size=80%>x</size>"), "<size=80%>x</size>");
        assert_eq!(ok("<size=1.5em>x</size>"), "<size=1.5em>x</size>");
        assert_eq!(codes("<size=12>x</size>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<size=+2>x</size>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<size=0%>x</size>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<size=1.2.3em>x</size>"), [CODE_INVALID_TAG]);
    }

    #[test]
    fn sprites_become_icons() {
        assert_eq!(ok("<sprite name=icon_gold>"), "<icon=icon_gold/>");
        assert_eq!(ok("<sprite name=\"icon_gold\">"), "<icon=icon_gold/>");
        assert_eq!(ok("<sprite name='icon_gold'/>"), "<icon=icon_gold/>");
        assert_eq!(ok("+<SPRITE NAME=a.b>+"), "+<icon=a.b/>+");
        assert_eq!(ok("<icon=coin/>"), "<icon=coin/>");
        assert_eq!(codes("<sprite=3>"), [CODE_UNSUPPORTED_TAG]);
        assert_eq!(codes("<sprite=\"atlas\" name=x>"), [CODE_UNSUPPORTED_TAG]);
        assert_eq!(codes("<sprite name=x color=#fff>"), [CODE_UNSUPPORTED_TAG]);
        assert_eq!(codes("<sprite>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<sprite name=\"a b\">"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<icon=coin>"), [CODE_INVALID_TAG]);
    }

    #[test]
    fn line_breaks_become_newlines() {
        assert_eq!(ok("a<br>b<BR/>c"), "a\nb\nc");
        assert_eq!(ok("a\r\nb\rc"), "a\nb\nc");
        assert_eq!(codes("</br>"), [CODE_UNSUPPORTED_TAG]);
    }

    #[test]
    fn uppercase_and_lowercase_are_applied_and_removed() {
        assert_eq!(ok("<uppercase>straße</uppercase>"), "STRASSE");
        assert_eq!(ok("<lowercase>ÀÉÎ Ω</lowercase>"), "àéî ω");
        assert_eq!(ok("a<uppercase>b<i>c</i>d</uppercase>e"), "aB<i>C</i>De");
        // Names and argument digits are not text.
        assert_eq!(
            ok("<uppercase><style=info>hi {0} <sprite name=icon_x></style></uppercase>"),
            "<style=info>HI {0} <icon=icon_x/></style>"
        );
        // The innermost case frame wins.
        assert_eq!(
            ok("<uppercase>a<lowercase>B</lowercase>c</uppercase>"),
            "AbC"
        );
        assert_eq!(ok("<uppercase>é</uppercase>"), "É");
        // Escapes survive case mapping.
        assert_eq!(ok("<uppercase>a < b {</uppercase>"), "A \\< B \\{");
    }

    #[test]
    fn literal_specials_are_escaped() {
        assert_eq!(ok("HP < 50"), "HP \\< 50");
        assert_eq!(ok("1 <3 you"), "1 \\<3 you");
        assert_eq!(ok("a < b > c"), "a \\< b > c");
        assert_eq!(ok("C:\\dir"), "C:\\\\dir");
        // A source escape is already the GKRT escape; any other backslash is doubled.
        assert_eq!(ok("a \\< b"), "a \\< b");
        assert_eq!(ok("a \\{ b \\\\ c"), "a \\{ b \\\\ c");
        assert_eq!(ok("a \\< b then c> d"), "a \\< b then c> d");
        assert_eq!(ok("\\n \\e end\\"), "\\\\n \\\\e end\\\\");
        assert_eq!(ok("open { brace"), "open \\{ brace");
        assert_eq!(ok("{ }"), "\\{ }");
        assert_eq!(ok("a } b > c"), "a } b > c");
        assert_eq!(ok("<<b>x</b>"), "\\<<b>x</b>");
    }

    #[test]
    fn unescaped_characters_that_look_like_markup_are_errors() {
        assert_eq!(codes("Gain {amount}"), [CODE_UNESCAPED]);
        assert!(codes("{}").is_empty());
        assert_eq!(codes("a <b never closed"), [CODE_UNESCAPED]);
        assert_eq!(codes("a <b and <i>"), [CODE_UNESCAPED, CODE_UNBALANCED_TAG]);
        assert_eq!(convert("Gain {amount}").text, "Gain \\{amount}");
    }

    #[test]
    fn argument_indices_above_nine_are_errors() {
        assert_eq!(ok("{0}{9}"), "{0}{9}");
        assert_eq!(codes("{10}"), [CODE_ARGUMENT_INDEX]);
        assert_eq!(codes("{0} {123}"), [CODE_ARGUMENT_INDEX]);
    }

    #[test]
    fn unsupported_tags_are_errors() {
        for tag in [
            "<u>x</u>",
            "<s>x</s>",
            "<mark=#ff0000>x</mark>",
            "<font=\"X\">x</font>",
            "<align=center>x",
            "<line-height=10>x",
            "<allcaps>x</allcaps>",
            "<sup>x</sup>",
            "<missing {a#b}>",
            "<ERR_JSON#[j.a.b]>",
            "<noparse>x</noparse>",
        ] {
            assert!(
                codes(tag).contains(&CODE_UNSUPPORTED_TAG)
                    || codes(tag).contains(&CODE_INVALID_TAG),
                "{tag}: {:?}",
                convert(tag).issues
            );
        }
        let issue = &convert("a<u>b</u>").issues[0];
        assert_eq!(issue.code, CODE_UNSUPPORTED_TAG);
        assert!(issue.message.contains("<u>"));
    }

    #[test]
    fn unknown_styles_are_errors_but_still_emitted() {
        let result = convert("<style=nope>x</style>");
        assert_eq!(result.text, "<style=nope>x</style>");
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].code, CODE_UNKNOWN_STYLE);
        assert!(result.issues[0].message.contains("nope"));
        assert_eq!(codes("<style=bad name>x</style>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<style>x</style>"), [CODE_INVALID_TAG]);
        assert_eq!(convert("<style>x</style>").text, "x");
    }

    #[test]
    fn unbalanced_tags_are_errors() {
        assert_eq!(codes("<b>x"), [CODE_UNBALANCED_TAG]);
        assert_eq!(codes("x</b>"), [CODE_UNBALANCED_TAG]);
        assert_eq!(
            codes("<b><i>x</b></i>"),
            [CODE_UNBALANCED_TAG, CODE_UNBALANCED_TAG]
        );
        assert_eq!(codes("<uppercase>x"), [CODE_UNBALANCED_TAG]);
        assert_eq!(codes("</uppercase>"), [CODE_UNBALANCED_TAG]);
        assert_eq!(codes("<b/>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("</b=1>"), [CODE_INVALID_TAG]);
        // Best effort output keeps the markup parseable.
        assert_eq!(convert("<b>x").text, "<b>x</b>");
    }

    #[test]
    fn nesting_is_kept() {
        assert_eq!(
            ok("<style=info><b>a <color=#fff>b</color></b></style>"),
            "<style=info><b>a <color=#ffffff>b</color></b></style>"
        );
        assert_eq!(
            ok("<size=80%>a<size=120%>b</size></size>"),
            "<size=80%>a<size=120%>b</size></size>"
        );
    }

    #[test]
    fn checker_matches_the_zig_parser_rules() {
        assert!(check_gkrt("a \\< \\{ \\\\ {3} <b>x</b> <icon=i/>").is_ok());
        assert!(check_gkrt("\\e").is_err());
        assert!(check_gkrt("a \\").is_err());
        assert!(check_gkrt("{10}").is_err());
        assert!(check_gkrt("{a}").is_err());
        assert!(check_gkrt("<u>x</u>").is_err());
        assert!(check_gkrt("<b>x").is_err());
        assert!(check_gkrt("<b>x</i>").is_err());
        assert!(check_gkrt("<b >x</b>").is_err());
        assert!(check_gkrt("<color=#12345>x</color>").is_err());
        assert!(check_gkrt("<icon=x>").is_err());
        assert!(check_gkrt("<size=12>x</size>").is_err());
        assert!(check_gkrt("a < b").is_err());
    }

    #[test]
    fn escaped_markup_in_source_is_not_a_tag() {
        assert_eq!(ok("\\<b>x"), "\\<b>x");
        assert_eq!(ok("\\{ and {0}"), "\\{ and {0}");
        assert!(codes("\\<b never closed").is_empty());
        assert_eq!(codes("a <b never closed"), [CODE_UNESCAPED]);
        assert!(convert("a <b never closed").issues[0]
            .message
            .contains("in the source"));
    }

    #[test]
    fn an_escaped_brace_before_an_argument_is_an_error() {
        assert_eq!(codes("a \\{0}"), [CODE_UNESCAPED]);
        assert_eq!(codes("a \\{12} b"), [CODE_UNESCAPED]);
        assert_eq!(convert("a \\{0}").text, "a \\{0}");
        let message = &convert("\\{3}").issues[0].message;
        assert!(message.contains("literal {3}"), "{message}");
        // A plain escaped brace, or one that is not an argument, is fine.
        assert!(codes("a \\{ b {0}").is_empty());
        assert!(codes("a \\{x}").is_empty());
        assert!(codes("a \\{ 0}").is_empty());
    }

    #[test]
    fn tmp_color_shorthand_becomes_a_color_tag() {
        assert_eq!(ok("<#ff0000>x</color>"), "<color=#ff0000>x</color>");
        assert_eq!(ok("<#F00>x</color>"), "<color=#FF0000>x</color>");
        assert_eq!(ok("<#11223344>x</color>"), "<color=#11223344>x</color>");
        assert_eq!(ok("<#f008>x</color>"), "<color=#ff000088>x</color>");
        assert_eq!(codes("<#ff0000>x"), [CODE_UNBALANCED_TAG]);
        assert_eq!(codes("<#12345>x</color>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<#>x</color>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<#gg0000>x</color>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<#ff0000/>x"), [CODE_INVALID_TAG]);
        // Never prose, even unterminated.
        assert_eq!(codes("a <#ff0000 b"), [CODE_UNESCAPED]);
        // A rejected shorthand does not cascade into its close.
        assert_eq!(convert("<#12345>x</color>").text, "x");
        assert_eq!(
            ok("<uppercase><#ff0000>red</color> text</uppercase>"),
            "<color=#ff0000>RED</color> TEXT"
        );
    }

    #[test]
    fn closing_tags_may_have_trailing_spaces() {
        assert_eq!(ok("<b>x</b >"), "<b>x</b>");
        assert_eq!(ok("<style=info>x</style  >"), "<style=info>x</style>");
        assert_eq!(ok("<uppercase>x</uppercase >"), "X");
        assert_eq!(
            codes("<b>x</b =1>"),
            [CODE_INVALID_TAG, CODE_UNBALANCED_TAG]
        );
    }

    #[test]
    fn sprite_without_a_name_value_says_so() {
        let issue = &convert("<sprite name>").issues[0];
        assert_eq!(issue.code, CODE_INVALID_TAG);
        assert!(issue.message.contains("no value"), "{}", issue.message);
        assert_eq!(codes("<sprite name=>"), [CODE_INVALID_TAG]);
        assert_eq!(codes("<sprite name=a name=b>"), [CODE_UNSUPPORTED_TAG]);
    }

    #[test]
    fn case_mapping_spans_tags_so_final_sigma_is_right() {
        // The sigma is last in the word even though a tag follows the preceding letters.
        assert_eq!(ok("<lowercase>ΟΔΟ<b>Σ</b></lowercase>"), "οδο<b>ς</b>");
        assert_eq!(ok("<lowercase>ΟΔΟΣ <b>Σ</b></lowercase>"), "οδος <b>σ</b>");
        // Not final when a letter follows across the tag.
        assert_eq!(ok("<lowercase>ΟΔΟΣ<b>Α</b></lowercase>"), "οδοσ<b>α</b>");
        // Tags and arguments are never mapped; the inner frame keeps its own mapping.
        assert_eq!(
            ok("<uppercase>a<b>b</b>{0}<lowercase>C<i>D</i></lowercase>e</uppercase>"),
            "A<b>B</b>{0}c<i>d</i>E"
        );
        assert_eq!(
            ok("<uppercase>x\u{2060}y<b>z</b></uppercase>"),
            "X\u{2060}Y<b>Z</b>"
        );
        assert_eq!(
            codes("<uppercase>a<b>b</uppercase></b>"),
            [CODE_UNBALANCED_TAG, CODE_UNBALANCED_TAG]
        );
    }

    #[test]
    fn turkish_and_azeri_use_dotted_and_dotless_i() {
        for language in ["tr", "tr-TR", "az", "az-Latn-AZ", "TR"] {
            let upper = convert_in("<uppercase>iıIİ <b>ii</b></uppercase>", language);
            assert_eq!(upper.text, "İIIİ <b>İİ</b>", "{language}");
            let lower = convert_in("<lowercase>iıIİ <b>II</b></lowercase>", language);
            assert_eq!(lower.text, "iııi <b>ıı</b>", "{language}");
        }
        let en = convert_in("<uppercase>i</uppercase><lowercase>I</lowercase>", "en");
        assert_eq!(en.text, "Ii");
        let ti = convert_in("<uppercase>i</uppercase>", "ti");
        assert_eq!(ti.text, "I");
    }
}
