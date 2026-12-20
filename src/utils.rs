use std::future::Future;
use std::pin::Pin;

/// Boxed `Send` future returned by handlers, filters and middlewares.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// A parsed `/command`: lower-cased `name` without the slash, the rest
/// of the text as `args`, and the `@mention` if there was one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCommand {
    pub name: String,
    pub args: String,
    pub mention: Option<String>,
}

/// Parse a command. `None` for plain text, and for `/cmd@OtherBot` when
/// `bot_username` is known; pass `None` to accept any mention.
pub fn parse_command(text: &str, bot_username: Option<&str>) -> Option<ParsedCommand> {
    let text = text.trim_start();
    let token = text.strip_prefix('/')?;
    let mut parts = token.splitn(2, |c: char| c.is_whitespace());
    let head = parts.next()?;
    let (name, mention) = match head.split_once('@') {
        Some((name, mention)) => (name, Some(mention.to_string())),
        None => (head, None),
    };
    if name.is_empty() {
        return None;
    }
    if let (Some(mention), Some(expected)) = (mention.as_deref(), bot_username) {
        if !mention.eq_ignore_ascii_case(expected) {
            return None;
        }
    }
    Some(ParsedCommand {
        name: name.to_lowercase(),
        args: parts.next().unwrap_or("").trim().to_string(),
        mention,
    })
}

/// Escape `&`, `<`, `>` for Telegram's HTML mode.
pub fn escape_html(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            _ => output.push(c),
        }
    }
    output
}

/// Escape every reserved punctuation char for Telegram's MarkdownV2 mode,
/// so user text can't break your templates.
pub fn escape_markdown_v2(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for c in input.chars() {
        if matches!(
            c,
            '_' | '*'
                | '['
                | ']'
                | '('
                | ')'
                | '~'
                | '`'
                | '>'
                | '#'
                | '+'
                | '-'
                | '='
                | '|'
                | '{'
                | '}'
                | '.'
                | '!'
                | '\\'
        ) {
            output.push('\\');
        }
        output.push(c);
    }
    output
}

/// Glob match: `*` is anything (possibly empty), `?` is one character.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let (mut p, mut t) = (0usize, 0usize);
    let (mut star, mut restart) = (usize::MAX, 0usize);
    while t < text.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = p;
            restart = t;
            p += 1;
        } else if star != usize::MAX {
            p = star + 1;
            restart += 1;
            t = restart;
        } else {
            return false;
        }
    }
    while p < pattern.len() && pattern[p] == '*' {
        p += 1;
    }
    p == pattern.len()
}

/// Cut to `max_chars` characters (not bytes — safe for UTF-8), with `…`
/// appended when something was cut.
pub fn truncate(input: &str, max_chars: usize) -> String {
    if input.chars().count() <= max_chars {
        return input.to_string();
    }
    let mut output: String = input.chars().take(max_chars.saturating_sub(1)).collect();
    output.push('…');
    output
}

#[cfg(test)]
mod tests {
    use super::{escape_html, escape_markdown_v2, glob_match, parse_command, truncate};

    #[test]
    fn parses_commands() {
        let parsed = parse_command("/start hello world", Some("MyBot")).unwrap();
        assert_eq!(parsed.name, "start");
        assert_eq!(parsed.args, "hello world");
        assert_eq!(parsed.mention, None);

        let parsed = parse_command("/HELP@mybot now", Some("MyBot")).unwrap();
        assert_eq!(parsed.name, "help");
        assert_eq!(parsed.mention.as_deref(), Some("mybot"));

        assert!(parse_command("/start@OtherBot", Some("MyBot")).is_none());
        assert!(parse_command("/start@OtherBot", None).is_some());
        assert!(parse_command("just text", Some("MyBot")).is_none());
        assert!(parse_command("/", Some("MyBot")).is_none());
    }

    #[test]
    fn escapes_text() {
        assert_eq!(escape_html("<a>&</a>"), "&lt;a&gt;&amp;&lt;/a&gt;");
        assert_eq!(escape_markdown_v2("1+1=2."), r"1\+1\=2\.");
        assert_eq!(escape_markdown_v2("plain"), "plain");
    }

    #[test]
    fn matches_globs() {
        assert!(glob_match("hello *", "hello world"));
        assert!(glob_match("*world", "hello world"));
        assert!(glob_match("h?llo", "hello"));
        assert!(glob_match("*", "anything at all"));
        assert!(glob_match("no wildcards", "no wildcards"));
        assert!(!glob_match("hello *", "goodbye world"));
        assert!(!glob_match("h?llo", "hllo"));
        assert!(glob_match("", ""));
    }

    #[test]
    fn truncates_by_chars() {
        assert_eq!(truncate("абвгд", 4), "абв…");
        assert_eq!(truncate("abc", 10), "abc");
    }
}
