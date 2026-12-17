//! Minimal JSON parser/serializer (std only, zero crates).
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(BTreeMap<String, Value>) }
impl Value {
    pub fn get(&self, k: &str) -> Option<&Value> {
        if let Value::Obj(m) = self { m.get(k) } else { None }
    }
    pub fn as_f64(&self) -> Option<f64> { if let Value::Num(x) = self { Some(*x) } else { None } }
    pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } }
    pub fn as_arr(&self) -> Option<&Vec<Value>> { if let Value::Arr(a) = self { Some(a) } else { None } }
    pub fn to_json(&self) -> String {
        match self {
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(x) => {
                if x.fract() == 0.0 && x.abs() < 1e15 { format!("{}", *x as i64) }
                else { format!("{:.1}", x) }
            }
            Value::Str(s) => format!("\"{}\"", escape(s)),
            Value::Arr(a) => format!("[{}]", a.iter().map(|v| v.to_json()).collect::<Vec<_>>().join(",")),
            Value::Obj(m) => format!("{{{}}}", m.iter()
                .map(|(k, v)| format!("\"{}\":{}", escape(k), v.to_json()))
                .collect::<Vec<_>>().join(",")),
        }
    }
}
pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
pub fn parse(s: &str) -> Result<Value, String> {
    let b: Vec<char> = s.chars().collect();
    let mut i = 0usize;
    let v = value(&b, &mut i)?;
    ws(&b, &mut i);
    if i != b.len() { return Err("trailing characters".into()); }
    Ok(v)
}
fn ws(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
fn value(b: &[char], i: &mut usize) -> Result<Value, String> {
    ws(b, i);
    match b.get(*i) {
        Some('{') => {
            *i += 1; let mut m = BTreeMap::new(); ws(b, i);
            if b.get(*i) == Some(&'}') { *i += 1; return Ok(Value::Obj(m)); }
            loop {
                let k = match value(b, i)? { Value::Str(s) => s, _ => return Err("object key".into()) };
                ws(b, i);
                if b.get(*i) != Some(&':') { return Err("expected :".into()); }
                *i += 1;
                let v = value(b, i)?;
                m.insert(k, v); ws(b, i);
                match b.get(*i) {
                    Some(',') => { *i += 1; }
                    Some('}') => { *i += 1; return Ok(Value::Obj(m)); }
                    _ => return Err("expected , or }".into()),
                }
            }
        }
        Some('[') => {
            *i += 1; let mut a = Vec::new(); ws(b, i);
            if b.get(*i) == Some(&']') { *i += 1; return Ok(Value::Arr(a)); }
            loop {
                a.push(value(b, i)?); ws(b, i);
                match b.get(*i) {
                    Some(',') => { *i += 1; }
                    Some(']') => { *i += 1; return Ok(Value::Arr(a)); }
                    _ => return Err("expected , or ]".into()),
                }
            }
        }
        Some('"') => Ok(Value::Str(string(b, i)?)),
        Some('t') => lit(b, i, "true", Value::Bool(true)),
        Some('f') => lit(b, i, "false", Value::Bool(false)),
        Some('n') => lit(b, i, "null", Value::Null),
        Some(_) => number(b, i),
        None => Err("unexpected end".into()),
    }
}
fn lit(b: &[char], i: &mut usize, word: &str, v: Value) -> Result<Value, String> {
    for c in word.chars() {
        if b.get(*i) != Some(&c) { return Err(format!("bad literal, expected {word}")); }
        *i += 1;
    }
    Ok(v)
}
fn string(b: &[char], i: &mut usize) -> Result<String, String> {
    *i += 1; let mut out = String::new();
    loop {
        match b.get(*i) {
            None => return Err("unterminated string".into()),
            Some('"') => { *i += 1; return Ok(out); }
            Some('\\') => {
                *i += 1;
                match b.get(*i) {
                    Some('"') => out.push('"'), Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'), Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'), Some('t') => out.push('\t'),
                    Some('b') => out.push('\u{0008}'), Some('f') => out.push('\u{000c}'),
                    Some('u') => {
                        let hex: String = b.get(*i + 1..*i + 5).ok_or("bad \\u")?.iter().collect();
                        let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u")?;
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        *i += 4;
                    }
                    _ => return Err("bad escape".into()),
                }
                *i += 1;
            }
            Some(c) => { out.push(*c); *i += 1; }
        }
    }
}
fn number(b: &[char], i: &mut usize) -> Result<Value, String> {
    let start = *i;
    while *i < b.len() && (b[*i].is_ascii_digit() || "-+.eE".contains(b[*i])) { *i += 1; }
    let s: String = b[start..*i].iter().collect();
    s.parse::<f64>().map(Value::Num).map_err(|_| format!("bad number {s}"))
}
