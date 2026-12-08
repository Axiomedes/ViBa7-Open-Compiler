//! Conditional compilation preprocessor for VB6 / VBA7 / ViBa7 sources.
//!
//! Handles `#Const`, `#If`, `#ElseIf`, `#Else` and `#End If` directives.
//! Directive lines and lines excluded by a false condition are replaced by
//! empty lines so that every surviving line keeps its original line number.
//!
//! Predefined constants (see [`Defines::for_target`]):
//! `Win32` (always True), `Win64`, `VBA7`, `VBA6`, `ViBa`, `Win16` (False), `Mac` (False).

use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PreprocessError {
    #[error("Preprocessor error at line {line}: {message}")]
    Syntax { line: usize, message: String },
    #[error("Preprocessor error at line {line}: '#If' without matching '#End If'")]
    UnterminatedIf { line: usize },
}

/// Set of conditional compilation constants (VB6 semantics: True = -1, False = 0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Defines {
    map: HashMap<String, i64>,
}

impl Defines {
    /// Empty set (every identifier evaluates to 0 / False).
    pub fn empty() -> Self {
        Self { map: HashMap::new() }
    }

    /// Standard constants for a Windows target.
    pub fn for_target(is_64bit: bool) -> Self {
        let mut d = Self::empty();
        d.set("Win32", -1);
        d.set("Win64", if is_64bit { -1 } else { 0 });
        d.set("VBA7", -1);
        d.set("VBA6", 0);
        d.set("ViBa", -1);
        d.set("Win16", 0);
        d.set("Mac", 0);
        d
    }

    pub fn set(&mut self, name: &str, value: i64) {
        self.map.insert(name.to_ascii_uppercase(), value);
    }

    pub fn get(&self, name: &str) -> Option<i64> {
        self.map.get(&name.to_ascii_uppercase()).copied()
    }

    /// Apply a command line style definition: `NAME` (= -1) or `NAME=VALUE`.
    pub fn apply_cli_define(&mut self, spec: &str) -> Result<(), String> {
        let spec = spec.trim();
        if spec.is_empty() {
            return Err("empty define".to_string());
        }
        match spec.split_once('=') {
            Some((name, value)) => {
                let name = name.trim();
                if name.is_empty() || !is_identifier(name) {
                    return Err(format!("invalid define name '{}'", name));
                }
                let v = parse_define_value(value.trim())
                    .ok_or_else(|| format!("invalid define value '{}'", value.trim()))?;
                self.set(name, v);
            }
            None => {
                if !is_identifier(spec) {
                    return Err(format!("invalid define name '{}'", spec));
                }
                self.set(spec, -1);
            }
        }
        Ok(())
    }
}

impl Default for Defines {
    fn default() -> Self {
        Self::for_target(true)
    }
}

fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn parse_define_value(v: &str) -> Option<i64> {
    if v.eq_ignore_ascii_case("true") {
        return Some(-1);
    }
    if v.eq_ignore_ascii_case("false") {
        return Some(0);
    }
    v.parse::<i64>().ok()
}

#[derive(Debug, Clone, Copy)]
struct Frame {
    parent_active: bool,
    taken: bool,
    active: bool,
    seen_else: bool,
}

/// Run the preprocessor over a full source text.
pub fn preprocess(source: &str, defines: &Defines) -> Result<String, PreprocessError> {
    let mut defs = defines.clone();
    let mut stack: Vec<(Frame, usize)> = Vec::new();
    let mut out = String::with_capacity(source.len());

    let mut line_no = 0usize;
    for raw_line in source.split_inclusive('\n') {
        line_no += 1;
        let (content, eol) = split_eol(raw_line);
        let active = stack.last().map(|(f, _)| f.active).unwrap_or(true);

        match classify_directive(content) {
            Some(Directive::If(cond)) => {
                let parent_active = active;
                let value = if parent_active {
                    eval_condition(&cond, &defs, line_no)?
                } else {
                    false
                };
                stack.push((
                    Frame {
                        parent_active,
                        taken: value,
                        active: parent_active && value,
                        seen_else: false,
                    },
                    line_no,
                ));
                out.push_str(eol);
            }
            Some(Directive::ElseIf(cond)) => {
                let Some((frame, _)) = stack.last_mut() else {
                    return Err(PreprocessError::Syntax {
                        line: line_no,
                        message: "'#ElseIf' without '#If'".to_string(),
                    });
                };
                if frame.seen_else {
                    return Err(PreprocessError::Syntax {
                        line: line_no,
                        message: "'#ElseIf' after '#Else'".to_string(),
                    });
                }
                if frame.parent_active && !frame.taken {
                    let value = eval_condition(&cond, &defs, line_no)?;
                    frame.taken = value;
                    frame.active = value;
                } else {
                    frame.active = false;
                }
                out.push_str(eol);
            }
            Some(Directive::Else) => {
                let Some((frame, _)) = stack.last_mut() else {
                    return Err(PreprocessError::Syntax {
                        line: line_no,
                        message: "'#Else' without '#If'".to_string(),
                    });
                };
                if frame.seen_else {
                    return Err(PreprocessError::Syntax {
                        line: line_no,
                        message: "duplicate '#Else'".to_string(),
                    });
                }
                frame.seen_else = true;
                frame.active = frame.parent_active && !frame.taken;
                frame.taken = true;
                out.push_str(eol);
            }
            Some(Directive::EndIf) => {
                if stack.pop().is_none() {
                    return Err(PreprocessError::Syntax {
                        line: line_no,
                        message: "'#End If' without '#If'".to_string(),
                    });
                }
                out.push_str(eol);
            }
            Some(Directive::Const(name, expr)) => {
                if active {
                    let v = eval_expression(&expr, &defs, line_no)?;
                    defs.set(&name, v);
                }
                out.push_str(eol);
            }
            None => {
                if active {
                    out.push_str(content);
                }
                out.push_str(eol);
            }
        }
    }

    if let Some((_, open_line)) = stack.last() {
        return Err(PreprocessError::UnterminatedIf { line: *open_line });
    }

    Ok(out)
}

fn split_eol(line: &str) -> (&str, &str) {
    if let Some(stripped) = line.strip_suffix("\r\n") {
        (stripped, "\r\n")
    } else if let Some(stripped) = line.strip_suffix('\n') {
        (stripped, "\n")
    } else {
        (line, "")
    }
}

enum Directive {
    If(String),
    ElseIf(String),
    Else,
    EndIf,
    Const(String, String),
}

fn strip_comment(s: &str) -> &str {
    // A directive's expression has no string literals in practice; cut at first quote char `'`.
    match s.find('\'') {
        Some(idx) => &s[..idx],
        None => s,
    }
}

fn take_word<'a>(s: &'a str) -> (&'a str, &'a str) {
    let s = s.trim_start();
    let end = s
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    (&s[..end], &s[end..])
}

fn classify_directive(line: &str) -> Option<Directive> {
    let trimmed = line.trim_start();
    let rest = trimmed.strip_prefix('#')?;
    let (word, tail) = take_word(rest);
    if word.is_empty() {
        return None;
    }
    let tail = strip_comment(tail);
    match word.to_ascii_lowercase().as_str() {
        "if" => Some(Directive::If(strip_then(tail))),
        "elseif" => Some(Directive::ElseIf(strip_then(tail))),
        "else" => {
            // `#Else If` is also accepted as `#ElseIf`
            let (w2, t2) = take_word(tail);
            if w2.eq_ignore_ascii_case("if") {
                Some(Directive::ElseIf(strip_then(t2)))
            } else {
                Some(Directive::Else)
            }
        }
        "end" => {
            let (w2, _) = take_word(tail);
            if w2.eq_ignore_ascii_case("if") {
                Some(Directive::EndIf)
            } else {
                None
            }
        }
        "endif" => Some(Directive::EndIf),
        "const" => {
            let (name, after) = take_word(tail);
            if name.is_empty() {
                return None;
            }
            let after = after.trim_start();
            let expr = after.strip_prefix('=')?;
            Some(Directive::Const(name.to_string(), expr.trim().to_string()))
        }
        _ => None,
    }
}

fn strip_then(cond: &str) -> String {
    let c = cond.trim();
    if c.len() >= 4 && c[c.len() - 4..].eq_ignore_ascii_case("then") {
        let head = &c[..c.len() - 4];
        // make sure `then` is a standalone word
        if head.is_empty() || head.ends_with(|ch: char| ch.is_whitespace() || ch == ')') {
            return head.trim().to_string();
        }
    }
    c.to_string()
}

fn eval_condition(expr: &str, defs: &Defines, line: usize) -> Result<bool, PreprocessError> {
    Ok(eval_expression(expr, defs, line)? != 0)
}

// ---------------------------------------------------------------------------
// Expression evaluator
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(i64),
    Ident(String),
    Op(&'static str),
    LParen,
    RParen,
}

fn tokenize(expr: &str, line: usize) -> Result<Vec<Tok>, PreprocessError> {
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;
    let mut toks = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            let n = s.parse::<i64>().map_err(|_| PreprocessError::Syntax {
                line,
                message: format!("invalid number '{}'", s),
            })?;
            // optional type suffix (& % ^)
            if i < chars.len() && matches!(chars[i], '&' | '%' | '^') {
                i += 1;
            }
            toks.push(Tok::Num(n));
        } else if c == '&' && i + 1 < chars.len() && chars[i + 1].eq_ignore_ascii_case(&'h') {
            i += 2;
            let start = i;
            while i < chars.len() && chars[i].is_ascii_hexdigit() {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            let n = i64::from_str_radix(&s, 16).map_err(|_| PreprocessError::Syntax {
                line,
                message: format!("invalid hex literal '&H{}'", s),
            })?;
            if i < chars.len() && chars[i] == '&' {
                i += 1;
            }
            toks.push(Tok::Num(n));
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            toks.push(Tok::Ident(chars[start..i].iter().collect()));
        } else {
            match c {
                '(' => {
                    toks.push(Tok::LParen);
                    i += 1;
                }
                ')' => {
                    toks.push(Tok::RParen);
                    i += 1;
                }
                '+' => {
                    toks.push(Tok::Op("+"));
                    i += 1;
                }
                '-' => {
                    toks.push(Tok::Op("-"));
                    i += 1;
                }
                '*' => {
                    toks.push(Tok::Op("*"));
                    i += 1;
                }
                '\\' => {
                    toks.push(Tok::Op("\\"));
                    i += 1;
                }
                '=' => {
                    toks.push(Tok::Op("="));
                    i += 1;
                }
                '<' => {
                    if i + 1 < chars.len() && chars[i + 1] == '>' {
                        toks.push(Tok::Op("<>"));
                        i += 2;
                    } else if i + 1 < chars.len() && chars[i + 1] == '=' {
                        toks.push(Tok::Op("<="));
                        i += 2;
                    } else {
                        toks.push(Tok::Op("<"));
                        i += 1;
                    }
                }
                '>' => {
                    if i + 1 < chars.len() && chars[i + 1] == '=' {
                        toks.push(Tok::Op(">="));
                        i += 2;
                    } else {
                        toks.push(Tok::Op(">"));
                        i += 1;
                    }
                }
                other => {
                    return Err(PreprocessError::Syntax {
                        line,
                        message: format!("unexpected character '{}' in conditional expression", other),
                    });
                }
            }
        }
    }
    Ok(toks)
}

struct ExprParser<'a> {
    toks: Vec<Tok>,
    pos: usize,
    defs: &'a Defines,
    line: usize,
}

impl<'a> ExprParser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn err<T>(&self, message: &str) -> Result<T, PreprocessError> {
        Err(PreprocessError::Syntax {
            line: self.line,
            message: message.to_string(),
        })
    }

    fn peek_keyword(&self, kw: &str) -> bool {
        matches!(self.peek(), Some(Tok::Ident(id)) if id.eq_ignore_ascii_case(kw))
    }

    fn parse_imp(&mut self) -> Result<i64, PreprocessError> {
        let mut l = self.parse_eqv()?;
        while self.peek_keyword("imp") {
            self.pos += 1;
            let r = self.parse_eqv()?;
            l = !l | r;
        }
        Ok(l)
    }

    fn parse_eqv(&mut self) -> Result<i64, PreprocessError> {
        let mut l = self.parse_xor()?;
        while self.peek_keyword("eqv") {
            self.pos += 1;
            let r = self.parse_xor()?;
            l = !(l ^ r);
        }
        Ok(l)
    }

    fn parse_xor(&mut self) -> Result<i64, PreprocessError> {
        let mut l = self.parse_or()?;
        while self.peek_keyword("xor") {
            self.pos += 1;
            let r = self.parse_or()?;
            l ^= r;
        }
        Ok(l)
    }

    fn parse_or(&mut self) -> Result<i64, PreprocessError> {
        let mut l = self.parse_and()?;
        while self.peek_keyword("or") {
            self.pos += 1;
            let r = self.parse_and()?;
            l |= r;
        }
        Ok(l)
    }

    fn parse_and(&mut self) -> Result<i64, PreprocessError> {
        let mut l = self.parse_not()?;
        while self.peek_keyword("and") {
            self.pos += 1;
            let r = self.parse_not()?;
            l &= r;
        }
        Ok(l)
    }

    fn parse_not(&mut self) -> Result<i64, PreprocessError> {
        if self.peek_keyword("not") {
            self.pos += 1;
            let v = self.parse_not()?;
            return Ok(!v);
        }
        self.parse_cmp()
    }

    fn parse_cmp(&mut self) -> Result<i64, PreprocessError> {
        let l = self.parse_add()?;
        if let Some(Tok::Op(op)) = self.peek().cloned() {
            if matches!(op, "=" | "<>" | "<" | ">" | "<=" | ">=") {
                self.pos += 1;
                let r = self.parse_add()?;
                let b = match op {
                    "=" => l == r,
                    "<>" => l != r,
                    "<" => l < r,
                    ">" => l > r,
                    "<=" => l <= r,
                    _ => l >= r,
                };
                return Ok(if b { -1 } else { 0 });
            }
        }
        Ok(l)
    }

    fn parse_add(&mut self) -> Result<i64, PreprocessError> {
        let mut l = self.parse_mul()?;
        while let Some(Tok::Op(op)) = self.peek().cloned() {
            if op == "+" || op == "-" {
                self.pos += 1;
                let r = self.parse_mul()?;
                l = if op == "+" { l.wrapping_add(r) } else { l.wrapping_sub(r) };
            } else {
                break;
            }
        }
        Ok(l)
    }

    fn parse_mul(&mut self) -> Result<i64, PreprocessError> {
        let mut l = self.parse_unary()?;
        loop {
            if let Some(Tok::Op(op)) = self.peek().cloned() {
                if op == "*" {
                    self.pos += 1;
                    let r = self.parse_unary()?;
                    l = l.wrapping_mul(r);
                    continue;
                } else if op == "\\" {
                    self.pos += 1;
                    let r = self.parse_unary()?;
                    if r == 0 {
                        return self.err("division by zero");
                    }
                    l /= r;
                    continue;
                }
            }
            if self.peek_keyword("mod") {
                self.pos += 1;
                let r = self.parse_unary()?;
                if r == 0 {
                    return self.err("division by zero");
                }
                l %= r;
                continue;
            }
            break;
        }
        Ok(l)
    }

    fn parse_unary(&mut self) -> Result<i64, PreprocessError> {
        if let Some(Tok::Op(op)) = self.peek().cloned() {
            if op == "-" {
                self.pos += 1;
                return Ok(self.parse_unary()?.wrapping_neg());
            }
            if op == "+" {
                self.pos += 1;
                return self.parse_unary();
            }
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<i64, PreprocessError> {
        match self.peek().cloned() {
            Some(Tok::Num(n)) => {
                self.pos += 1;
                Ok(n)
            }
            Some(Tok::Ident(id)) => {
                self.pos += 1;
                if id.eq_ignore_ascii_case("true") {
                    Ok(-1)
                } else if id.eq_ignore_ascii_case("false") {
                    Ok(0)
                } else {
                    Ok(self.defs.get(&id).unwrap_or(0))
                }
            }
            Some(Tok::LParen) => {
                self.pos += 1;
                let v = self.parse_imp()?;
                match self.peek() {
                    Some(Tok::RParen) => {
                        self.pos += 1;
                        Ok(v)
                    }
                    _ => self.err("missing ')' in conditional expression"),
                }
            }
            _ => self.err("unexpected token in conditional expression"),
        }
    }
}

fn eval_expression(expr: &str, defs: &Defines, line: usize) -> Result<i64, PreprocessError> {
    let toks = tokenize(expr, line)?;
    if toks.is_empty() {
        return Err(PreprocessError::Syntax {
            line,
            message: "empty conditional expression".to_string(),
        });
    }
    let mut p = ExprParser { toks, pos: 0, defs, line };
    let v = p.parse_imp()?;
    if p.pos != p.toks.len() {
        return p.err("unexpected trailing tokens in conditional expression");
    }
    Ok(v)
}
