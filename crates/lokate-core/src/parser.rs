use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Token {
    Literal {
        value: String,
        span: (usize, usize),
    },
    Placeholder {
        name: String,
        raw: String,
        span: (usize, usize),
    },
    CsvReference {
        table: String,
        key: String,
        raw: String,
        span: (usize, usize),
    },
    JsonReference {
        file: String,
        path: Vec<String>,
        format: Option<String>,
        raw: String,
        span: (usize, usize),
    },
    FormatExpression {
        format: String,
        args: Vec<String>,
        raw: String,
        span: (usize, usize),
    },
    StyleOpen {
        style: Option<String>,
        raw: String,
        span: (usize, usize),
    },
    StyleClose {
        raw: String,
        span: (usize, usize),
    },
    Malformed {
        message: String,
        raw: String,
        span: (usize, usize),
    },
}

impl Token {
    pub fn span(&self) -> (usize, usize) {
        match self {
            Token::Literal { span, .. }
            | Token::Placeholder { span, .. }
            | Token::CsvReference { span, .. }
            | Token::JsonReference { span, .. }
            | Token::FormatExpression { span, .. }
            | Token::StyleOpen { span, .. }
            | Token::StyleClose { span, .. }
            | Token::Malformed { span, .. } => *span,
        }
    }

    pub fn raw(&self) -> &str {
        match self {
            Token::Literal { value, .. } => value,
            Token::Placeholder { raw, .. }
            | Token::CsvReference { raw, .. }
            | Token::JsonReference { raw, .. }
            | Token::FormatExpression { raw, .. }
            | Token::StyleOpen { raw, .. }
            | Token::StyleClose { raw, .. }
            | Token::Malformed { raw, .. } => raw,
        }
    }
}

pub fn parse_text(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut literal_start = 0;
    let mut i = 0;

    while i < input.len() {
        let rest = &input[i..];
        let parsed = if rest.starts_with("[:") {
            parse_format(input, i)
        } else if rest.starts_with("[json.") || rest.starts_with("[j.") {
            parse_json(input, i)
        } else if rest.starts_with("[") {
            parse_square_reference(input, i)
        } else if rest.starts_with("{") {
            parse_brace(input, i)
        } else if rest.starts_with("<style") || rest.starts_with("</style") {
            parse_style(input, i)
        } else {
            None
        };

        if let Some(token) = parsed {
            if literal_start < i {
                tokens.push(Token::Literal {
                    value: input[literal_start..i].to_string(),
                    span: (literal_start, i),
                });
            }
            i = token.span().1;
            literal_start = i;
            tokens.push(token);
        } else {
            i += next_char_len(input, i);
        }
    }

    if literal_start < input.len() {
        tokens.push(Token::Literal {
            value: input[literal_start..].to_string(),
            span: (literal_start, input.len()),
        });
    }

    tokens
}

pub fn placeholders(input: &str) -> Vec<String> {
    parse_text(input)
        .into_iter()
        .filter_map(|token| match token {
            Token::Placeholder { name, .. } => Some(name),
            _ => None,
        })
        .collect()
}

fn parse_brace(input: &str, start: usize) -> Option<Token> {
    let end_rel = input[start + 1..].find('}')?;
    let end = start + 1 + end_rel + 1;
    let raw = &input[start..end];
    let content = &input[start + 1..end - 1];
    if content.is_empty() {
        return Some(Token::Malformed {
            message: "empty brace expression".to_string(),
            raw: raw.to_string(),
            span: (start, end),
        });
    }
    if let Some((table, key)) = content.split_once('#') {
        if table.is_empty() || key.is_empty() {
            return Some(Token::Malformed {
                message: "invalid csv reference".to_string(),
                raw: raw.to_string(),
                span: (start, end),
            });
        }
        return Some(Token::CsvReference {
            table: table.to_lowercase(),
            key: key.to_string(),
            raw: raw.to_string(),
            span: (start, end),
        });
    }
    Some(Token::Placeholder {
        name: content.to_string(),
        raw: raw.to_string(),
        span: (start, end),
    })
}

fn parse_square_reference(input: &str, start: usize) -> Option<Token> {
    let end = find_square_reference_end(input, start)?;
    let raw = &input[start..end];
    let content = &input[start + 1..end - 1];
    let (table, key) = content.split_once('#')?;
    if table.is_empty() || key.is_empty() {
        return Some(Token::Malformed {
            message: "invalid csv reference".to_string(),
            raw: raw.to_string(),
            span: (start, end),
        });
    }
    Some(Token::CsvReference {
        table: table.to_lowercase(),
        key: key.to_string(),
        raw: raw.to_string(),
        span: (start, end),
    })
}

fn find_square_reference_end(input: &str, start: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut index = start + 1;
    while index < input.len() {
        let rest = &input[index..];
        if rest.starts_with('[') {
            depth += 1;
        } else if rest.starts_with(']') {
            if depth == 0 {
                return Some(index + 1);
            }
            depth -= 1;
        }
        index += next_char_len(input, index);
    }
    None
}

fn parse_json(input: &str, start: usize) -> Option<Token> {
    let end_rel = input[start + 1..].find(']')?;
    let end = start + 1 + end_rel + 1;
    let raw = &input[start..end];
    let body = &input[start + 1..end - 1];
    let body = body
        .strip_prefix("json.")
        .or_else(|| body.strip_prefix("j."))?;
    let mut parts = body
        .split('.')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    if parts.len() < 2 {
        return Some(Token::Malformed {
            message: "json reference must include file and path".to_string(),
            raw: raw.to_string(),
            span: (start, end),
        });
    }
    let last = parts.pop().unwrap();
    let (last_path, format) = match last.rsplit_once(':') {
        Some((path, fmt)) if !path.is_empty() && !fmt.is_empty() => {
            (path.to_string(), Some(fmt.to_string()))
        }
        _ => (last.to_string(), None),
    };
    let file = parts.remove(0).to_string();
    let mut path = parts.into_iter().map(str::to_string).collect::<Vec<_>>();
    path.push(last_path);
    Some(Token::JsonReference {
        file,
        path,
        format,
        raw: raw.to_string(),
        span: (start, end),
    })
}

fn parse_format(input: &str, start: usize) -> Option<Token> {
    let end = find_format_end(input, start)?;
    let raw = &input[start..end];
    let body = &input[start + 2..end - 2];
    let mut parts = split_format_parts(body);
    if parts.is_empty() || parts[0].is_empty() {
        return Some(Token::Malformed {
            message: "format expression must include a format".to_string(),
            raw: raw.to_string(),
            span: (start, end),
        });
    }
    let format = parts.remove(0);
    Some(Token::FormatExpression {
        format,
        args: parts,
        raw: raw.to_string(),
        span: (start, end),
    })
}

fn find_format_end(input: &str, start: usize) -> Option<usize> {
    let mut depth = 1usize;
    let mut index = start + 2;
    while index < input.len() {
        let rest = &input[index..];
        if rest.starts_with("[:") {
            depth += 1;
            index += 2;
            continue;
        }
        if rest.starts_with(":]") {
            depth -= 1;
            index += 2;
            if depth == 0 {
                return Some(index);
            }
            continue;
        }
        index += next_char_len(input, index);
    }
    None
}

fn split_format_parts(body: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut part_start = 0usize;
    let mut index = 0usize;
    let mut format_depth = 0usize;
    let mut square_depth = 0usize;

    while index < body.len() {
        let rest = &body[index..];
        if rest.starts_with("[:") {
            format_depth += 1;
            square_depth += 1;
            index += 2;
            continue;
        }
        if rest.starts_with(":]") && format_depth > 0 {
            format_depth -= 1;
            square_depth = square_depth.saturating_sub(1);
            index += 2;
            continue;
        }
        if rest.starts_with('[') {
            square_depth += 1;
            index += 1;
            continue;
        }
        if rest.starts_with(']') {
            square_depth = square_depth.saturating_sub(1);
            index += 1;
            continue;
        }
        if rest.starts_with("::") && format_depth == 0 && square_depth == 0 {
            parts.push(body[part_start..index].to_string());
            index += 2;
            part_start = index;
            continue;
        }
        index += next_char_len(body, index);
    }
    parts.push(body[part_start..].to_string());
    parts
}

fn parse_style(input: &str, start: usize) -> Option<Token> {
    let end_rel = input[start..].find('>')?;
    let end = start + end_rel + 1;
    let raw = &input[start..end];
    if raw == "</style>" {
        return Some(Token::StyleClose {
            raw: raw.to_string(),
            span: (start, end),
        });
    }
    if raw == "<style>" {
        return Some(Token::StyleOpen {
            style: None,
            raw: raw.to_string(),
            span: (start, end),
        });
    }
    if let Some(style) = raw
        .strip_prefix("<style.")
        .and_then(|v| v.strip_suffix('>'))
    {
        if !style.is_empty() {
            return Some(Token::StyleOpen {
                style: Some(style.to_string()),
                raw: raw.to_string(),
                span: (start, end),
            });
        }
    }
    Some(Token::Malformed {
        message: "invalid style tag".to_string(),
        raw: raw.to_string(),
        span: (start, end),
    })
}

fn next_char_len(input: &str, index: usize) -> usize {
    input[index..]
        .chars()
        .next()
        .map(char::len_utf8)
        .unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_token_kinds() {
        let tokens = parse_text(
            "Use {keyword#burn} {percent} [json.item.name:P] [:Gain {0}::10:] <style.info>x</style>",
        );
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::CsvReference { table, key, .. } if table == "keyword" && key == "burn")));
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::Placeholder { name, .. } if name == "percent")));
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::JsonReference { file, format, .. } if file == "item" && format.as_deref() == Some("P"))));
        assert!(tokens.iter().any(
            |t| matches!(t, Token::FormatExpression { args, .. } if args == &vec!["10".to_string()])
        ));
        assert!(tokens.iter().any(
            |t| matches!(t, Token::StyleOpen { style, .. } if style.as_deref() == Some("info"))
        ));
        assert!(tokens.iter().any(|t| matches!(t, Token::StyleClose { .. })));
    }

    #[test]
    fn parses_square_csv_reference() {
        let tokens = parse_text("Use [spell_format#spell_des_11]");
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::CsvReference { table, key, .. } if table == "spell_format" && key == "spell_des_11")));
    }

    #[test]
    fn parses_square_csv_reference_with_nested_json_key() {
        let tokens =
            parse_text("Use [spell_translator#s_[json.const_minion.M04017.PillID:D5]_name]");
        assert!(tokens.iter().any(|t| matches!(
            t,
            Token::CsvReference { table, key, .. }
                if table == "spell_translator"
                    && key == "s_[json.const_minion.M04017.PillID:D5]_name"
        )));
    }

    #[test]
    fn parses_format_arg_with_nested_format_inside_csv_key() {
        let tokens = parse_text("[:[outer#fmt]::[spell#s_[:[inner#id]::7:]_name]:]");
        assert!(tokens.iter().any(|t| matches!(
            t,
            Token::FormatExpression { format, args, .. }
                if format == "[outer#fmt]"
                    && args == &vec!["[spell#s_[:[inner#id]::7:]_name]".to_string()]
        )));
    }
}
