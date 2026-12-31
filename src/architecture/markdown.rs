//! The usual part of Markdown, as something to be shown: headings, emphasis, lists, quotes, code, links and rules.
//!
//! Nothing in a text is ever run or fetched. HTML is text like any other, and an image is a link to it. The text itself
//! is kept as it was typed.

use super::{Id, Kind, Link, Model, links};
use std::ops::Range;

/// How far the end of a link is looked for, so that a text full of brackets doesn't take forever.
const LONGEST: usize = 1000;
/// How deep lists and quotes can be in each other. What's deeper is a text.
const DEEPEST: usize = 8;

/// A piece of a line that looks the same throughout.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Span {
    pub text: String,
    pub strong: bool,
    pub emphasis: bool,
    pub struck: bool,
    pub code: bool,
    /// As it's written. Whether it can be opened is up to [`links::target`].
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// From 1 for the largest to 6.
    Heading(usize, Vec<Span>),
    Paragraph(Vec<Span>),
    Quote(Vec<Block>),
    /// With the number of the first one, if they're numbered.
    List(Option<u32>, Vec<Vec<Block>>),
    Code(String),
    Rule,
}

pub fn parse(text: &str) -> Vec<Block> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n").replace('\t', "    ");
    blocks(&text.lines().collect::<Vec<_>>(), 0)
}

fn indent(l: &str) -> usize {
    l.len() - l.trim_start_matches(' ').len()
}

/// The backticks or tildes that start a piece of code.
fn fence(l: &str) -> Option<&str> {
    let t = l.trim_start();
    let c = t.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let n = t.len() - t.trim_start_matches(c).len();
    (indent(l) < 4 && n >= 3 && !(c == '`' && t[n..].contains('`'))).then(|| &t[..n])
}

fn heading(l: &str) -> Option<(usize, &str)> {
    let t = l.trim();
    let n = t.len() - t.trim_start_matches('#').len();
    let rest = t.get(n..).filter(|r| (1..=6).contains(&n) && (r.is_empty() || r.starts_with(' ')) && indent(l) < 4)?;
    let shut = rest.trim_end_matches('#');
    Some((n, if shut.is_empty() || shut.ends_with(' ') { shut.trim() } else { rest.trim() }))
}

fn is_rule(l: &str) -> bool {
    let t: String = l.chars().filter(|c| *c != ' ').collect();
    indent(l) < 4 && t.len() >= 3 && ["-", "*", "_"].iter().any(|c| t.trim_start_matches(c).is_empty())
}

/// The mark of an item, with its number, and where its text starts.
fn item(l: &str) -> Option<(Option<u32>, usize)> {
    let at = indent(l);
    let t = &l[at..];
    if at > 3 || is_rule(l) {
        return None;
    }
    let (number, mark) = match t.chars().next()? {
        '-' | '*' | '+' => (None, 1),
        '0'..='9' => {
            let n = t.len() - t.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            (n < 10 && t[n..].starts_with(['.', ')'])).then_some(())?;
            (Some(t[..n].parse().ok()?), n + 1)
        }
        _ => return None,
    };
    let rest = &t[mark..];
    match indent(rest) {
        _ if rest.trim().is_empty() => Some((number, at + mark + 1)),
        0 => None,
        n if n > 4 => Some((number, at + mark + 1)),
        n => Some((number, at + mark + n)),
    }
}

fn quoted(l: &str) -> Option<&str> {
    let t = l.trim_start_matches(' ').strip_prefix('>').filter(|_| indent(l) < 4)?;
    Some(t.strip_prefix(' ').unwrap_or(t))
}

/// Whether a line ends the paragraph before it.
fn starts_something(l: &str) -> bool {
    fence(l).is_some() || heading(l).is_some() || is_rule(l) || quoted(l).is_some() || item(l).is_some_and(|i| i.0.is_none_or(|n| n == 1))
}

fn blocks(lines: &[&str], depth: usize) -> Vec<Block> {
    let mut out = vec![];
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if l.trim().is_empty() {
            i += 1;
        } else if let Some(f) = fence(l) {
            let end = |l: &&str| indent(l) < 4 && l.trim().starts_with(f) && l.trim().trim_start_matches(&f[..1]).is_empty();
            let n = lines[i + 1..].iter().position(end).unwrap_or(lines.len() - i - 1);
            let by = indent(l);
            let code: Vec<&str> = lines[i + 1..i + 1 + n].iter().map(|l| &l[indent(l).min(by)..]).collect();
            out.push(Block::Code(code.join("\n")));
            i += n + 2;
        } else if indent(l) > 3 {
            let n = lines[i..].iter().position(|l| !l.trim().is_empty() && indent(l) < 4).unwrap_or(lines.len() - i);
            let code: Vec<&str> = lines[i..i + n].iter().map(|l| &l[indent(l).min(4)..]).collect();
            out.push(Block::Code(code.join("\n").trim_end().into()));
            i += n;
        } else if let Some((n, t)) = heading(l) {
            out.push(Block::Heading(n, spans(t)));
            i += 1;
        } else if is_rule(l) {
            out.push(Block::Rule);
            i += 1;
        } else if l.starts_with('|') {
            // a table is easier to read with its columns below each other
            let n = lines[i..].iter().position(|l| !l.starts_with('|')).unwrap_or(lines.len() - i);
            out.push(Block::Code(lines[i..i + n].join("\n")));
            i += n;
        } else if quoted(l).is_some() && depth < DEEPEST {
            let mut inside = vec![];
            while let Some(l) = lines.get(i) {
                match quoted(l) {
                    Some(t) => inside.push(t),
                    None if l.trim().is_empty() || starts_something(l) => break,
                    None => inside.push(l),
                }
                i += 1;
            }
            out.push(Block::Quote(blocks(&inside, depth + 1)));
        } else if let Some((first, _)) = item(l).filter(|_| depth < DEEPEST) {
            let mut items = vec![];
            while let Some((number, from)) = lines.get(i).and_then(|l| item(l)).filter(|n| n.0.is_some() == first.is_some()) {
                let _ = number;
                let mut inside = vec![lines[i].get(from..).unwrap_or("")];
                i += 1;
                while let Some(l) = lines.get(i) {
                    if l.trim().is_empty() {
                        // it only goes on if what follows is further in
                        let next = lines[i..].iter().find(|l| !l.trim().is_empty());
                        if next.is_none_or(|n| indent(n) < from) {
                            break;
                        }
                        inside.push("");
                    } else if indent(l) >= from {
                        inside.push(&l[from..]);
                    } else if starts_something(l) || lines[i - 1].trim().is_empty() || item(l).is_some() {
                        break;
                    } else {
                        inside.push(l.trim_start());
                    }
                    i += 1;
                }
                items.push(blocks(&inside, depth + 1));
                // an empty line between two items
                let next = lines[i..].iter().position(|l| !l.trim().is_empty()).unwrap_or(0);
                if lines.get(i + next).and_then(|l| item(l)).is_some_and(|n| n.0.is_some() == first.is_some()) {
                    i += next;
                }
            }
            out.push(Block::List(first, items));
        } else {
            let mut text = String::new();
            while let Some(l) = lines.get(i).filter(|l| !l.trim().is_empty()) {
                if !text.is_empty() {
                    if starts_something(l) {
                        break;
                    }
                    let before = lines[i - 1];
                    let broken = before.ends_with("  ") || before.ends_with('\\');
                    if before.ends_with('\\') {
                        text.pop();
                    }
                    text.push(if broken { '\n' } else { ' ' });
                }
                text.push_str(l.trim());
                i += 1;
            }
            out.push(Block::Paragraph(spans(&text)));
        }
    }
    out
}

/// A line with its emphasis, code and links.
pub fn spans(text: &str) -> Vec<Span> {
    let c: Vec<char> = text.chars().collect();
    let mut out = vec![];
    inline(&c, &Span::default(), 0, &mut out);
    out
}

fn say(out: &mut Vec<Span>, like: &Span, c: char) {
    match out.last_mut() {
        Some(l) if (l.strong, l.emphasis, l.struck, l.code, &l.link) == (like.strong, like.emphasis, like.struck, like.code, &like.link) => l.text.push(c),
        _ => out.push(Span { text: c.into(), ..like.clone() }),
    }
}

fn run(c: &[char], at: usize) -> usize {
    c[at..].iter().take_while(|x| **x == c[at]).count()
}

/// The `[text](address)` that starts there: its text, its address, and where it ends.
fn link(c: &[char], at: usize) -> Option<(Range<usize>, String, usize)> {
    let c = &c[..c.len().min(at + 2 * LONGEST)];
    let (mut depth, mut i) = (0, at);
    loop {
        match c.get(i)? {
            '\\' => i += 1,
            '[' => depth += 1,
            ']' if depth == 1 => break,
            ']' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    let text = at + 1..i;
    if c.get(i + 1) != Some(&'(') {
        return None;
    }
    i += 2;
    // a line can end anywhere in there, which is a space once it's read
    while matches!(c.get(i), Some(' ' | '\n')) {
        i += 1;
    }
    let mut address = String::new();
    if c.get(i) == Some(&'<') {
        i += 1;
        while *c.get(i)? != '>' {
            address.push(c[i]);
            i += 1;
        }
        i += 1;
    } else {
        let mut depth = 0;
        while !matches!((c.get(i)?, depth), (' ' | '\n', _) | (')', 0)) {
            match c[i] {
                '(' => depth += 1,
                ')' => depth -= 1,
                '\\' if matches!(c.get(i + 1), Some('(' | ')')) => i += 1,
                _ => {}
            }
            address.push(c[i]);
            i += 1;
        }
    }
    // a title may follow, which isn't shown
    while *c.get(i)? != ')' {
        i += 1;
    }
    Some((text, address, i + 1))
}

fn inline(c: &[char], like: &Span, depth: usize, out: &mut Vec<Span>) {
    let mut i = 0;
    // marks that are known not to end again, so that it isn't looked for each time
    let mut open: Vec<(char, usize)> = vec![];
    let mut close = 0;
    while i < c.len() {
        let next = c.get(i + 1);
        match c[i] {
            '\\' if next.is_some_and(char::is_ascii_punctuation) => {
                say(out, like, c[i + 1]);
                i += 2;
                continue;
            }
            '`' => {
                let n = run(c, i);
                let mut j = i + n;
                while j < c.len() && !(c[j] == '`' && run(c, j) == n) {
                    j += if c[j] == '`' { run(c, j) } else { 1 };
                }
                if j < c.len() && !open.contains(&('`', n)) {
                    let mut code = &c[i + n..j];
                    if code.len() > 2 && code[0] == ' ' && code[code.len() - 1] == ' ' {
                        code = &code[1..code.len() - 1];
                    }
                    let like = Span { code: true, ..like.clone() };
                    code.iter().for_each(|x| say(out, &like, *x));
                    i = j + n;
                    continue;
                }
                open.push(('`', n));
                (0..n).for_each(|_| say(out, like, '`'));
                i += n;
                continue;
            }
            '!' if next == Some(&'[') && like.link.is_none() => {
                if let Some((text, address, end)) = link(c, i + 1) {
                    let like = Span { link: Some(address), ..like.clone() };
                    let text = &c[text];
                    if text.is_empty() { "image".chars().for_each(|x| say(out, &like, x)) } else { text.iter().for_each(|x| say(out, &like, *x)) }
                    i = end;
                    continue;
                }
            }
            '[' if like.link.is_none() && depth < DEEPEST && may_close(c, i, &mut close) => {
                if let Some((text, address, end)) = link(c, i) {
                    let like = Span { link: Some(address), ..like.clone() };
                    inline(&c[text], &like, depth + 1, out);
                    i = end;
                    continue;
                }
            }
            '<' if like.link.is_none() => {
                let end = c[i..].iter().take(LONGEST).position(|x| matches!(x, '>' | ' ')).map(|n| i + n).filter(|e| c[*e] == '>');
                if let Some(e) = end {
                    let address: String = c[i + 1..e].iter().collect();
                    if (address.contains("://") || address.contains('@') && !address.contains(['/', '"'])) && links::target(&address) != links::Target::Refused {
                        let like = Span { link: Some(address.clone()), ..like.clone() };
                        address.chars().for_each(|x| say(out, &like, x));
                        i = e + 1;
                        continue;
                    }
                }
            }
            'h' if like.link.is_none() && (i == 0 || !c[i - 1].is_alphanumeric()) => {
                let head: String = c[i..c.len().min(i + 8)].iter().collect();
                if head.starts_with("http://") || head == "https://" {
                    let mut e = c[i..].iter().position(|x| x.is_whitespace() || matches!(x, '<' | '>' | '"')).map_or(c.len(), |n| i + n);
                    while matches!(c[e - 1], '.' | ',' | ';' | ':' | '!' | '?' | '*' | '_' | '\'') || c[e - 1] == ')' && !c[i..e].contains(&'(') {
                        e -= 1;
                    }
                    let address: String = c[i..e].iter().collect();
                    let like = Span { link: Some(address.clone()), ..like.clone() };
                    address.chars().for_each(|x| say(out, &like, x));
                    i = e;
                    continue;
                }
            }
            m @ ('*' | '_' | '~') => {
                let n = run(c, i);
                let used = if m == '~' { 2 } else { n.min(3) };
                let spaced = c.get(i + n).is_none_or(|x| x.is_whitespace());
                let in_word = m == '_' && i > 0 && c[i - 1].is_alphanumeric();
                let fits = n == used && !spaced && !in_word && depth < DEEPEST && !open.contains(&(m, used));
                if let Some(end) = fits.then(|| closing(c, i + n, m, used)).flatten() {
                    let mut like = like.clone();
                    match (m, used) {
                        ('~', _) => like.struck = true,
                        (_, 1) => like.emphasis = true,
                        (_, 2) => like.strong = true,
                        _ => (like.strong, like.emphasis) = (true, true),
                    }
                    inline(&c[i + n..end], &like, depth + 1, out);
                    i = end + used;
                    continue;
                }
                if fits {
                    open.push((m, used));
                }
                (0..n).for_each(|_| say(out, like, m));
                i += n;
                continue;
            }
            _ => {}
        }
        say(out, like, c[i]);
        i += 1;
    }
}

/// Where the marks are that end an emphasis.
fn closing(c: &[char], from: usize, m: char, n: usize) -> Option<usize> {
    let mut i = from;
    while i < c.len() {
        match c[i] {
            '\\' => i += 2,
            '`' => {
                // what's in code doesn't count
                let k = run(c, i);
                let mut j = i + k;
                while j < c.len() && !(c[j] == '`' && run(c, j) == k) {
                    j += if c[j] == '`' { run(c, j) } else { 1 };
                }
                i = if j < c.len() { j + k } else { i + k };
            }
            x if x == m => {
                let k = run(c, i);
                let after = c.get(i + k);
                let shuts = !c[i - 1].is_whitespace() && (m != '_' || after.is_none_or(|a| !a.is_alphanumeric()));
                // `**a *b***` ends both at once
                if shuts && (k == n || k == 3 && n < 3) {
                    return Some(if n == 2 && k == 3 { i + 1 } else { i });
                }
                i += k;
            }
            _ => i += 1,
        }
    }
    None
}

/// What a text says, without its marks.
pub fn plain(text: &str) -> String {
    fn all(b: &[Block], out: &mut Vec<String>) {
        for b in b {
            match b {
                Block::Heading(_, s) | Block::Paragraph(s) => out.push(s.iter().map(|s| s.text.as_str()).collect()),
                Block::Quote(b) => all(b, out),
                Block::List(_, items) => items.iter().for_each(|i| all(i, out)),
                Block::Code(s) => out.push(s.clone()),
                Block::Rule => {}
            }
        }
    }
    let mut out = vec![];
    all(&parse(text), &mut out);
    out.join("\n")
}

/// The same text with something else in place of some links, by the text and the address of each.
pub fn with_links(text: &str, other: &mut dyn FnMut(&str, &str) -> Option<String>) -> String {
    links_in(text, false, other)
}

/// The same for a text that's only looked at as a text: what looks like a link in code isn't one.
pub fn with_links_outside_code(text: &str, other: &mut dyn FnMut(&str, &str) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prose = String::new();
    let mut fence: Option<String> = None;
    // whether the line before was empty or code that's moved in, and whether there's a list that such a line would be a part of
    let (mut free, mut listed) = (true, false);
    for l in text.split_inclusive('\n') {
        let t = l.trim_start_matches([' ', '\t', '>']).trim_end();
        let mark: String = t.chars().next().filter(|c| matches!(c, '`' | '~')).map(|c| t.chars().take_while(|x| *x == c).collect()).unwrap_or_default();
        let code = match &fence {
            Some(f) => {
                if mark.starts_with(f.as_str()) && mark.len() == t.len() {
                    fence = None;
                }
                true
            }
            None if mark.len() >= 3 && !t[mark.len()..].contains('`') => {
                fence = Some(mark);
                true
            }
            None => free && !listed && indent(l) > 3 && !t.is_empty(),
        };
        if !t.is_empty() && !code {
            listed = item(l.trim_end()).is_some() || listed && indent(l) > 0;
        }
        free = t.is_empty() || code && fence.is_none();
        if code || t.is_empty() {
            out += &links_in(&std::mem::take(&mut prose), true, other);
            out += l;
        } else {
            prose += l;
        }
    }
    out + &links_in(&prose, true, other)
}

fn links_in(text: &str, but_code: bool, other: &mut dyn FnMut(&str, &str) -> Option<String>) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let (mut i, mut close) = (0, 0);
    // marks of code that don't end again, so that it isn't looked for each time
    let mut open: Vec<usize> = vec![];
    while i < c.len() {
        if but_code && c[i] == '\\' {
            out.extend(&c[i..c.len().min(i + 2)]);
            i += 2;
            continue;
        }
        if but_code && c[i] == '`' {
            let n = run(&c, i);
            let mut j = i + n;
            while !open.contains(&n) && j < c.len() && !(c[j] == '`' && run(&c, j) == n) {
                j += if c[j] == '`' { run(&c, j) } else { 1 };
            }
            let end = if j < c.len() && !open.contains(&n) { j + n } else { i + n };
            if end == i + n {
                open.push(n);
            }
            out.extend(&c[i..end]);
            i = end;
            continue;
        }
        if c[i] == '['
            && may_close(&c, i, &mut close)
            && let Some((name, address, end)) = link(&c, i)
            && let Some(new) = other(&c[name].iter().collect::<String>(), &address)
        {
            // what's no link any more is no picture either
            if !new.starts_with('[') && out.ends_with('!') {
                out.pop();
            }
            out.push_str(&new);
            i = end;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

/// Whether there's an end for a bracket near enough. `known` is where the last one was found, so that a text full of brackets is only
/// gone through once.
fn may_close(c: &[char], at: usize, known: &mut usize) -> bool {
    if *known < at {
        *known = c[at..].iter().position(|x| *x == ']').map_or(usize::MAX, |n| at + n);
    }
    *known != usize::MAX && *known - at < 2 * LONGEST
}

/// The same text, but links to files on this computer are only their names.
pub fn without_local_links(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let (mut i, mut close) = (0, 0);
    while i < c.len() {
        if c[i] == '['
            && may_close(&c, i, &mut close)
            && let Some((name, address, end)) = link(&c, i)
            && links::is_local(&address)
        {
            if out.ends_with('!') {
                out.pop();
            }
            let name: String = c[name].iter().collect();
            out.push_str(&without_local_links(&name));
            i = end;
        } else if c[i] == '<'
            && let Some(n) = c[i..].iter().take(LONGEST).position(|x| matches!(x, '>' | ' ')).filter(|n| c[i + n] == '>')
            && c[i + 1..i + n].iter().collect::<String>().to_lowercase().starts_with("file:")
        {
            i += n + 1;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

// --------------------------------------------------------------- writing

/// What a key or a button does to what's selected in a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Strong,
    Emphasis,
    Code,
    Link,
    Heading,
    List,
    Numbers,
    Quote,
}

/// Marks what's selected, or takes the marks off again. Works in characters, as the cursor does.
pub fn mark(text: &str, selected: Range<usize>, m: Mark) -> (String, Range<usize>) {
    let c: Vec<char> = text.chars().collect();
    let (from, to) = (selected.start.min(c.len()), selected.end.min(c.len()));
    let (from, to) = (from.min(to), from.max(to));
    let string = |r: &[char]| r.iter().collect::<String>();
    let around = |before: &str, after: &str| {
        let (b, a): (Vec<char>, Vec<char>) = (before.chars().collect(), after.chars().collect());
        // the marks of a stronger emphasis aren't those of a weaker one
        let alone = |n: usize| !(b.len() == 1 && b[0] == '*' && from > n && c[from - n - 1] == '*');
        if from >= b.len() && c[from - b.len()..from] == b[..] && c[to..].starts_with(&a) && alone(b.len()) {
            let s = string(&c[..from - b.len()]) + &string(&c[from..to]) + &string(&c[to + a.len()..]);
            return (s, from - b.len()..to - b.len());
        }
        let s = string(&c[..from]) + before + &string(&c[from..to]) + after + &string(&c[to..]);
        (s, from + b.len()..to + b.len())
    };
    let line_marks = |mark: &dyn Fn(usize) -> String| {
        let start = c[..from].iter().rposition(|x| *x == '\n').map_or(0, |i| i + 1);
        let end = c[to..].iter().position(|x| *x == '\n').map_or(c.len(), |i| to + i);
        let old = string(&c[start..end]);
        let all: Vec<&str> = old.split('\n').collect();
        let marked = all.iter().enumerate().all(|(i, l)| l.starts_with(&mark(i)));
        let new: Vec<String> = all.iter().enumerate().map(|(i, l)| if marked { l[mark(i).len()..].to_string() } else { mark(i) + l }).collect();
        let new = new.join("\n");
        let n = new.chars().count();
        let at = if from == to { start + n..start + n } else { start..start + n };
        (string(&c[..start]) + &new + &string(&c[end..]), at)
    };
    match m {
        Mark::Strong => around("**", "**"),
        Mark::Emphasis => around("*", "*"),
        Mark::Code if c[from..to].contains(&'\n') => around("```\n", "\n```"),
        Mark::Code => around("`", "`"),
        Mark::Link => {
            let name = if from == to { "link".to_string() } else { string(&c[from..to]) };
            let at = from + name.chars().count() + 3;
            // the address is what's typed next
            (format!("{}[{name}](https://){}", string(&c[..from]), string(&c[to..])), at..at + 8)
        }
        Mark::Heading => line_marks(&|_| "## ".into()),
        Mark::List => line_marks(&|_| "- ".into()),
        Mark::Numbers => line_marks(&|i| format!("{}. ", i + 1)),
        Mark::Quote => line_marks(&|_| "> ".into()),
    }
}

/// All that's written about something, to be pasted elsewhere. It has no paths of files on this computer.
pub fn about(m: &Model, kind: Kind, id: &Id) -> String {
    let (caption, description, all): (&str, &str, &[Link]) = match kind {
        Kind::Object => m.objects.get(id).map(|o| (o.caption.as_str(), o.description.as_str(), &o.links[..])).unwrap_or_default(),
        Kind::Connection => m.connections.get(id).map(|c| ("", c.description.as_str(), &c.links[..])).unwrap_or_default(),
        Kind::Diagram => m.diagrams.get(id).map(|d| ("", d.description.as_str(), &[][..])).unwrap_or_default(),
        Kind::Contract => m.contracts.get(id).map(|c| ("", c.description.as_str(), &[][..])).unwrap_or_default(),
        Kind::Channel => m.channels.get(id).map(|c| ("", c.description.as_str(), &[][..])).unwrap_or_default(),
        Kind::Document => m.documents.get(id).map(|d| ("", d.text.as_str(), &[][..])).unwrap_or_default(),
        _ => Default::default(),
    };
    let mut parts = vec![format!("# {}", m.name_of(kind, id))];
    if !caption.trim().is_empty() {
        parts.push(caption.trim().into());
    }
    if !description.trim().is_empty() {
        parts.push(super::mentions::as_names(m, &without_local_links(description)).trim().into());
    }
    let links = links::shareable(all).iter().map(|l| format!("- [{}]({})", if l.name.is_empty() { &l.url } else { &l.name }, l.url)).collect::<Vec<_>>();
    if !links.is_empty() {
        parts.push(links.join("\n"));
    }
    parts.join("\n\n") + "\n"
}
