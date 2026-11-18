//! Reading and writing JSON exactly as the module text needs it.
//!
//! A reader of its own, not a general library: a JSON number, a key written
//! twice, and the constants NaN and Infinity are refused at reading, since
//! after reading they can no longer be seen (as `document.load` in Python).
//! Objects keep the order in which their keys were written.

use std::fmt::Write as _;

#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    /// A text, and whether it held half a character (a lone surrogate),
    /// which a Rust string cannot hold: it is kept as U+FFFD and flagged.
    Str(String, bool),
    Int(i64),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    /// The object with one more part.
    pub fn with(mut self, key: &str, value: J) -> J {
        if let J::Obj(p) = &mut self {
            p.push((key.to_string(), value));
        }
        self
    }

    pub fn s(text: &str) -> J {
        J::Str(text.to_string(), false)
    }
    pub fn get(&self, key: &str) -> Option<&J> {
        match self {
            J::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            J::Str(s, _) => Some(s),
            _ => None,
        }
    }
    pub fn as_obj(&self) -> Option<&Vec<(String, J)>> {
        match self {
            J::Obj(p) => Some(p),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&Vec<J>> {
        match self {
            J::Arr(a) => Some(a),
            _ => None,
        }
    }
    pub fn is_obj(&self) -> bool {
        matches!(self, J::Obj(_))
    }
    pub fn is_true(&self) -> bool {
        matches!(self, J::Bool(true))
    }
}

/// Builds an object from pairs, in the order given.
pub fn obj(pairs: Vec<(&str, J)>) -> J {
    J::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

pub struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

pub fn parse(text: &str) -> Result<J, String> {
    if text.starts_with('\u{feff}') {
        return Err("not JSON: a byte order mark".into());
    }
    let mut p = Parser { b: text.as_bytes(), i: 0 };
    p.ws();
    let v = p.value()?;
    p.ws();
    if p.i != p.b.len() {
        return Err(format!("not JSON: extra data at {}", p.i));
    }
    Ok(v)
}

impl<'a> Parser<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }
    fn lit(&mut self, word: &str) -> bool {
        if self.b[self.i..].starts_with(word.as_bytes()) {
            self.i += word.len();
            true
        } else {
            false
        }
    }
    fn value(&mut self) -> Result<J, String> {
        match self.peek() {
            None => Err("not JSON: ends early".into()),
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'"') => {
                let (s, lone) = self.string()?;
                Ok(J::Str(s, lone))
            }
            Some(b't') if self.lit("true") => Ok(J::Bool(true)),
            Some(b'f') if self.lit("false") => Ok(J::Bool(false)),
            Some(b'n') if self.lit("null") => Ok(J::Null),
            Some(b'N') if self.lit("NaN") => Err("a JSON number is not allowed: NaN".into()),
            Some(b'I') if self.lit("Infinity") => Err("a JSON number is not allowed: Infinity".into()),
            Some(b'-') if self.b[self.i..].starts_with(b"-Infinity") => {
                Err("a JSON number is not allowed: -Infinity".into())
            }
            Some(c) if c == b'-' || c.is_ascii_digit() => {
                // Python's reader takes a number here, and the hook refuses it.
                let start = self.i;
                if c == b'-' {
                    self.i += 1;
                }
                if !matches!(self.peek(), Some(d) if d.is_ascii_digit()) {
                    return Err("not JSON: expecting value".into());
                }
                while matches!(self.peek(), Some(d) if d.is_ascii_digit()) {
                    self.i += 1;
                }
                Err(format!("a JSON number is not allowed: {}", String::from_utf8_lossy(&self.b[start..self.i])))
            }
            _ => Err(format!("not JSON: expecting value at {}", self.i)),
        }
    }
    fn object(&mut self) -> Result<J, String> {
        self.i += 1;
        let mut pairs: Vec<(String, J)> = Vec::new();
        self.ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            return Ok(J::Obj(pairs));
        }
        loop {
            self.ws();
            if self.peek() != Some(b'"') {
                return Err(format!("not JSON: expecting a key at {}", self.i));
            }
            let (key, _) = self.string()?;
            self.ws();
            if self.peek() != Some(b':') {
                return Err(format!("not JSON: expecting ':' at {}", self.i));
            }
            self.i += 1;
            self.ws();
            let v = self.value()?;
            if pairs.iter().any(|(k, _)| *k == key) && !fault(2) {
                return Err(format!("key written twice: {key:?}"));
            }
            pairs.push((key, v));
            self.ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    return Ok(J::Obj(pairs));
                }
                _ => return Err(format!("not JSON: expecting ',' or '}}' at {}", self.i)),
            }
        }
    }
    fn array(&mut self) -> Result<J, String> {
        self.i += 1;
        let mut items = Vec::new();
        self.ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            return Ok(J::Arr(items));
        }
        loop {
            self.ws();
            items.push(self.value()?);
            self.ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    return Ok(J::Arr(items));
                }
                _ => return Err(format!("not JSON: expecting ',' or ']' at {}", self.i)),
            }
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        if self.i + 4 > self.b.len() {
            return Err("not JSON: a short \\u escape".into());
        }
        let h = std::str::from_utf8(&self.b[self.i..self.i + 4]).map_err(|_| "not JSON: bad escape")?;
        let v = u32::from_str_radix(h, 16).map_err(|_| "not JSON: bad \\u escape".to_string())?;
        if !h.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err("not JSON: bad \\u escape".into());
        }
        self.i += 4;
        Ok(v)
    }
    fn string(&mut self) -> Result<(String, bool), String> {
        self.i += 1;
        let mut out = String::new();
        let mut lone = false;
        loop {
            let c = match self.peek() {
                None => return Err("not JSON: a text never closed".into()),
                Some(c) => c,
            };
            match c {
                b'"' => {
                    self.i += 1;
                    return Ok((out, lone));
                }
                b'\\' => {
                    self.i += 1;
                    let e = self.peek().ok_or("not JSON: a text never closed")?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let u = self.hex4()?;
                            if (0xD800..0xDC00).contains(&u)
                                && self.b[self.i..].starts_with(b"\\u")
                            {
                                let save = self.i;
                                self.i += 2;
                                let v = self.hex4()?;
                                if (0xDC00..0xE000).contains(&v) {
                                    let ch = 0x10000 + ((u - 0xD800) << 10) + (v - 0xDC00);
                                    out.push(char::from_u32(ch).unwrap());
                                    continue;
                                }
                                self.i = save;
                            }
                            match char::from_u32(u) {
                                Some(ch) => out.push(ch),
                                None => {
                                    out.push('\u{fffd}');
                                    lone = true;
                                }
                            }
                        }
                        _ => return Err("not JSON: invalid escape".into()),
                    }
                }
                c if c < 0x20 => return Err("not JSON: a control character in a text".into()),
                _ => {
                    // one character of UTF-8
                    let s = std::str::from_utf8(&self.b[self.i..]).map_err(|_| "not UTF-8")?;
                    let ch = s.chars().next().unwrap();
                    out.push(ch);
                    self.i += ch.len_utf8();
                }
            }
        }
    }
}

/// Writes a text as Python's `json.dumps(..., ensure_ascii=False)` does.
pub fn write_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// A fault planted on purpose (criterion 4 of the check): on when the
/// variable UNITI_FAULT names its number. Every fault must be caught by the
/// comparison with the Python tools.
pub fn fault(n: u32) -> bool {
    std::env::var("UNITI_FAULT").map(|v| v == n.to_string()).unwrap_or(false)
}

/// The canonical form: keys sorted, no whitespace (RFC 8785 for these documents).
pub fn canonical(v: &J) -> String {
    let mut out = String::new();
    write_canonical(&mut out, v);
    out
}

fn write_canonical(out: &mut String, v: &J) {
    match v {
        J::Null => out.push_str("null"),
        J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        J::Int(i) => {
            let _ = write!(out, "{i}");
        }
        J::Str(s, _) => write_str(out, s),
        J::Arr(a) => {
            out.push('[');
            for (n, x) in a.iter().enumerate() {
                if n > 0 {
                    out.push(',');
                }
                write_canonical(out, x);
            }
            out.push(']');
        }
        J::Obj(p) => {
            let mut keys: Vec<&(String, J)> = p.iter().collect();
            if !fault(1) {
                keys.sort_by(|a, b| a.0.cmp(&b.0));
            }
            out.push('{');
            for (n, (k, x)) in keys.into_iter().enumerate() {
                if n > 0 {
                    out.push(',');
                }
                write_str(out, k);
                out.push(':');
                write_canonical(out, x);
            }
            out.push('}');
        }
    }
}
