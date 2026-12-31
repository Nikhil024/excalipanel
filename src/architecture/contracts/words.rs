//! Splits texts of languages with braces into words, for the readers of `.proto` files and of GraphQL.

use super::Trouble;

#[derive(Clone, Debug, PartialEq)]
pub enum Word {
    /// A name, a number or a path of names.
    Name(String),
    /// What's between quotes.
    Text(String),
    Sign(char),
    /// `...`, which only GraphQL has.
    Dots,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub word: Word,
    pub line: usize,
    /// The comment right before it, or behind it on the same line for `after`.
    pub before: String,
    pub after: String,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Language {
    Proto,
    Graphql,
}

/// How many words are read. Each takes much more than the text does.
const MOST: usize = 400_000;

pub fn split(text: &str, language: Language) -> Result<Vec<Token>, Trouble> {
    let c: Vec<char> = text.trim_start_matches('\u{feff}').chars().collect();
    let mut out: Vec<Token> = vec![];
    let (mut i, mut line) = (0, 1);
    let mut said: Vec<String> = vec![];
    // an empty line ends what a comment is about
    let mut empty = true;
    let is_name = |c: char| c.is_alphanumeric() || c == '_' || language == Language::Proto && matches!(c, '.' | '-' | '+');
    while i < c.len() {
        let no = |why: &str| Err(Trouble::new(Some(line), why));
        if out.len() > MOST {
            return no("There's too much in it");
        }
        match c[i] {
            '\n' => {
                line += 1;
                i += 1;
                if empty {
                    said.clear();
                }
                empty = true;
                continue;
            }
            x if x.is_whitespace() || x == ',' && language == Language::Graphql => {
                i += 1;
                continue;
            }
            '/' if language == Language::Proto && matches!(c.get(i + 1), Some('/' | '*')) => {
                let own_line = empty;
                empty = false;
                let (text, end) = if c[i + 1] == '/' {
                    let end = c[i..].iter().position(|x| *x == '\n').map_or(c.len(), |n| i + n);
                    (c[i + 2..end].iter().collect::<String>(), end)
                } else {
                    let Some(end) = (i + 2..c.len().saturating_sub(1)).find(|n| c[*n] == '*' && c[n + 1] == '/') else { return no("A comment isn't closed") };
                    let text: String = c[i + 2..end].iter().collect();
                    line += text.matches('\n').count();
                    (text.lines().map(|l| l.trim().trim_start_matches('*').trim()).collect::<Vec<_>>().join("\n"), end + 2)
                };
                let text = text.trim_start_matches('/').trim().to_string();
                match out.last_mut().filter(|_| !own_line) {
                    Some(t) if t.after.is_empty() => t.after = text,
                    _ => said.push(text),
                }
                i = end;
                continue;
            }
            '#' if language == Language::Graphql => {
                i = c[i..].iter().position(|x| *x == '\n').map_or(c.len(), |n| i + n);
                empty = false;
                continue;
            }
            _ => {}
        }
        empty = false;
        let start = line;
        let word = match c[i] {
            '"' if language == Language::Graphql && c[i..].starts_with(&['"', '"', '"']) => {
                let mut end = i + 3;
                while !c[end.min(c.len())..].starts_with(&['"', '"', '"']) {
                    if end >= c.len() {
                        return no("A text isn't closed");
                    }
                    end += if c[end..].starts_with(&['\\', '"', '"', '"']) { 4 } else { 1 };
                }
                let text: String = c[i + 3..end].iter().collect();
                line += text.matches('\n').count();
                i = end + 3;
                Word::Text(plain(&text.replace("\\\"\"\"", "\"\"\"")))
            }
            q @ ('"' | '\'') if q == '"' || language == Language::Proto => {
                let mut text = String::new();
                i += 1;
                loop {
                    match c.get(i) {
                        None | Some('\n') => return no("A text isn't closed"),
                        Some(x) if *x == q => break,
                        Some('\\') => {
                            match c.get(i + 1) {
                                Some('n') => text.push('\n'),
                                Some('t') => text.push('\t'),
                                Some(x) if *x != '\n' => text.push(*x),
                                _ => return no("A text isn't closed"),
                            }
                            i += 1;
                        }
                        Some(x) => text.push(*x),
                    }
                    i += 1;
                }
                i += 1;
                Word::Text(text)
            }
            '.' if c[i..].starts_with(&['.', '.', '.']) && language == Language::Graphql => {
                i += 3;
                Word::Dots
            }
            x if is_name(x) || x == '-' => {
                let end = c[i + 1..].iter().position(|x| !(is_name(*x) || *x == '.' || matches!(*x, '+' | '-') && c[i].is_ascii_digit())).map_or(c.len(), |n| i + 1 + n);
                let s = c[i..end].iter().collect();
                i = end;
                Word::Name(s)
            }
            x if x.is_ascii_punctuation() => {
                i += 1;
                Word::Sign(x)
            }
            x => return no(&format!("There's something here that doesn't belong: {}", if x.is_control() { "a control character".to_string() } else { x.to_string() })),
        };
        let before = std::mem::take(&mut said).join("\n").trim().to_string();
        out.push(Token { word, line: start, before, after: String::new() });
    }
    Ok(out)
}

/// Takes away what a text is moved in by as a whole.
fn plain(text: &str) -> String {
    let by = text.lines().skip(1).filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    let lines: Vec<&str> = text.lines().enumerate().map(|(i, l)| if i == 0 { l } else { l.get(by..).unwrap_or(l.trim_start()) }).collect();
    lines.join("\n").trim().to_string()
}

/// The words one after the other.
pub struct Words {
    all: Vec<Token>,
    at: usize,
}

impl Words {
    pub fn new(all: Vec<Token>) -> Words {
        Words { all, at: 0 }
    }

    pub fn peek(&self) -> Option<&Word> {
        self.all.get(self.at).map(|t| &t.word)
    }

    pub fn is(&self, name: &str) -> bool {
        matches!(self.peek(), Some(Word::Name(n)) if n == name)
    }

    pub fn sees(&self, sign: char) -> bool {
        self.peek() == Some(&Word::Sign(sign))
    }

    /// The word after the next one.
    pub fn second(&self) -> Option<&Word> {
        self.all.get(self.at + 1).map(|t| &t.word)
    }

    pub fn line(&self) -> usize {
        self.all.get(self.at).or(self.all.last()).map_or(1, |t| t.line)
    }

    /// The comment before what comes next.
    pub fn comment(&self) -> String {
        self.all.get(self.at).map(|t| t.before.clone()).unwrap_or_default()
    }

    /// The comment on the same line behind the last word.
    pub fn trailing(&self) -> String {
        self.at.checked_sub(1).map(|i| self.all[i].after.clone()).unwrap_or_default()
    }

    pub fn next(&mut self) -> Option<Word> {
        let t = self.all.get(self.at)?;
        self.at += 1;
        Some(t.word.clone())
    }

    pub fn no<T>(&self, wanted: &str) -> Result<T, Trouble> {
        let found = match self.peek() {
            None => "the end".to_string(),
            Some(Word::Name(n)) => format!("“{}”", n.chars().take(40).collect::<String>()),
            Some(Word::Text(_)) => "a text".into(),
            Some(Word::Sign(c)) => format!("“{c}”"),
            Some(Word::Dots) => "“...”".into(),
        };
        Err(Trouble::new(Some(self.line()), &format!("Expected {wanted}, but there's {found}")))
    }

    pub fn name(&mut self, what: &str) -> Result<String, Trouble> {
        match self.peek() {
            Some(Word::Name(n)) => {
                let n = n.clone();
                self.at += 1;
                Ok(n)
            }
            _ => self.no(what),
        }
    }

    pub fn take(&mut self, sign: char) -> bool {
        let is = self.sees(sign);
        self.at += usize::from(is);
        is
    }

    pub fn takes(&mut self, name: &str) -> bool {
        let is = self.is(name);
        self.at += usize::from(is);
        is
    }

    pub fn need(&mut self, sign: char) -> Result<(), Trouble> {
        if self.take(sign) { Ok(()) } else { self.no(&format!("“{sign}”")) }
    }

    /// Goes past what's in brackets, with all that's in brackets in there. The first bracket comes next.
    pub fn skip(&mut self) -> Result<(), Trouble> {
        let mut open = vec![];
        loop {
            match self.next() {
                None => return self.no("a closing bracket"),
                Some(Word::Sign(c @ ('{' | '(' | '['))) => open.push(match c { '{' => '}', '(' => ')', _ => ']' }),
                // the last one is closed by asking for it
                Some(Word::Sign(c @ ('}' | ')' | ']'))) if open.pop() != Some(c) => {
                    self.at -= 1;
                    return self.no("another bracket");
                }
                _ => {}
            }
            if open.is_empty() {
                return Ok(());
            }
        }
    }
}
