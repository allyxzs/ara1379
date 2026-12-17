//! Minimal JSON parser/escaper (stdlib only, no crates).
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(BTreeMap<String, Value>) }
impl Value {
    pub fn get(&self, k: &str) -> Option<&Value> { if let Value::Obj(m) = self { m.get(k) } else { None } }
    pub fn as_str(&self) -> &str { if let Value::Str(s) = self { s } else { "" } }
    pub fn as_arr(&self) -> &[Value] { if let Value::Arr(a) = self { a } else { &[] } }
    pub fn as_bool(&self) -> bool { matches!(self, Value::Bool(true)) }
}
pub fn escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)), c => o.push(c) }
    }
    o
}
struct P<'a> { b: &'a [u8], i: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && (self.b[self.i] as char).is_whitespace() { self.i += 1; } }
    fn peek(&mut self) -> Result<u8, String> { self.ws(); self.b.get(self.i).copied().ok_or("unexpected end".into()) }
    fn value(&mut self) -> Result<Value, String> {
        match self.peek()? {
            b'{' => { self.i += 1; let mut m = BTreeMap::new();
                if self.peek()? == b'}' { self.i += 1; return Ok(Value::Obj(m)); }
                loop { let k = match self.value()? { Value::Str(s) => s, _ => return Err("key".into()) };
                    if self.peek()? != b':' { return Err("expected :".into()); } self.i += 1;
                    let v = self.value()?; m.insert(k, v);
                    match self.peek()? { b',' => self.i += 1, b'}' => { self.i += 1; break; } _ => return Err("expected , or }".into()) } }
                Ok(Value::Obj(m)) }
            b'[' => { self.i += 1; let mut a = Vec::new();
                if self.peek()? == b']' { self.i += 1; return Ok(Value::Arr(a)); }
                loop { a.push(self.value()?);
                    match self.peek()? { b',' => self.i += 1, b']' => { self.i += 1; break; } _ => return Err("expected , or ]".into()) } }
                Ok(Value::Arr(a)) }
            b'"' => Ok(Value::Str(self.string()?)),
            b't' => { self.lit("true")?; Ok(Value::Bool(true)) }
            b'f' => { self.lit("false")?; Ok(Value::Bool(false)) }
            b'n' => { self.lit("null")?; Ok(Value::Null) }
            _ => { let s = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
                std::str::from_utf8(&self.b[s..self.i]).map_err(|e| e.to_string())?
                    .parse::<f64>().map(Value::Num).map_err(|e| e.to_string()) }
        }
    }
    fn lit(&mut self, s: &str) -> Result<(), String> {
        if self.b[self.i..].starts_with(s.as_bytes()) { self.i += s.len(); Ok(()) } else { Err("bad literal".into()) }
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; let mut o = String::new();
        loop {
            let c = *self.b.get(self.i).ok_or("unterminated string")?; self.i += 1;
            match c {
                b'"' => break,
                b'\\' => { let e = *self.b.get(self.i).ok_or("bad escape")?; self.i += 1;
                    match e { b'n' => o.push('\n'), b't' => o.push('\t'), b'r' => o.push('\r'),
                        b'u' => { let h = std::str::from_utf8(&self.b[self.i..self.i+4]).map_err(|e| e.to_string())?;
                            let n = u32::from_str_radix(h, 16).map_err(|e| e.to_string())?; self.i += 4;
                            o.push(char::from_u32(n).unwrap_or('\u{fffd}')); }
                        _ => o.push(e as char) } }
                _ => { // copy full UTF-8 char
                    let start = self.i - 1;
                    let mut end = self.i;
                    while end < self.b.len() && (self.b[end] & 0xC0) == 0x80 { end += 1; }
                    o.push_str(std::str::from_utf8(&self.b[start..end]).map_err(|e| e.to_string())?);
                    self.i = end; }
            }
        }
        Ok(o)
    }
}
pub fn parse(s: &str) -> Result<Value, String> { let mut p = P { b: s.as_bytes(), i: 0 }; p.value() }
