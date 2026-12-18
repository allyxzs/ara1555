
#[derive(Debug, Clone, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(Vec<(String, Value)>) }
impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        if let Value::Obj(pairs) = self { pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v) } else { None }
    }
    pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } }
    pub fn as_f64(&self) -> Option<f64> { if let Value::Num(x) = self { Some(*x) } else { None } }
    pub fn as_bool(&self) -> Option<bool> { if let Value::Bool(b) = self { Some(*b) } else { None } }
    pub fn as_arr(&self) -> Option<&Vec<Value>> { if let Value::Arr(a) = self { Some(a) } else { None } }
}
pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c) }
    }
    out
}
struct Parser<'a> { b: &'a [u8], i: usize }
impl<'a> Parser<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') { self.i += 1; } }
    fn peek(&mut self) -> Result<u8, String> { self.ws(); self.b.get(self.i).copied().ok_or("unexpected end".to_string()) }
    fn expect(&mut self, c: u8) -> Result<(), String> {
        if self.peek()? == c { self.i += 1; Ok(()) } else { Err(format!("expected {}", c as char)) }
    }
    fn value(&mut self) -> Result<Value, String> {
        match self.peek()? {
            b'{' => { self.i += 1; let mut pairs = Vec::new();
                if self.peek()? == b'}' { self.i += 1; return Ok(Value::Obj(pairs)); }
                loop { let k = match self.value()? { Value::Str(s) => s, _ => return Err("object key must be string".into()) };
                    self.expect(b':')?; let v = self.value()?; pairs.push((k, v));
                    match self.peek()? { b',' => { self.i += 1; } b'}' => { self.i += 1; break; } c => return Err(format!("expected , or }} got {}", c as char)) } }
                Ok(Value::Obj(pairs)) }
            b'[' => { self.i += 1; let mut items = Vec::new();
                if self.peek()? == b']' { self.i += 1; return Ok(Value::Arr(items)); }
                loop { items.push(self.value()?);
                    match self.peek()? { b',' => { self.i += 1; } b']' => { self.i += 1; break; } c => return Err(format!("expected , or ] got {}", c as char)) } }
                Ok(Value::Arr(items)) }
            b'"' => Ok(Value::Str(self.string()?)),
            b't' => { self.lit("true")?; Ok(Value::Bool(true)) }
            b'f' => { self.lit("false")?; Ok(Value::Bool(false)) }
            b'n' => { self.lit("null")?; Ok(Value::Null) }
            _ => self.number(),
        }
    }
    fn lit(&mut self, s: &str) -> Result<(), String> {
        if self.b[self.i..].starts_with(s.as_bytes()) { self.i += s.len(); Ok(()) } else { Err("invalid literal".into()) }
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.i;
        while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
        let s = std::str::from_utf8(&self.b[start..self.i]).map_err(|_| "bad number")?;
        s.parse::<f64>().map(Value::Num).map_err(|_| "bad number".to_string())
    }
    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?; let mut out = String::new();
        loop {
            let c = *self.b.get(self.i).ok_or("unterminated string")?; self.i += 1;
            match c {
                b'"' => break,
                b'\\' => { let e = *self.b.get(self.i).ok_or("bad escape")?; self.i += 1;
                    match e { b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                        b'n' => out.push('\n'), b'r' => out.push('\r'), b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'), b'f' => out.push('\u{000c}'),
                        b'u' => { let hex = std::str::from_utf8(self.b.get(self.i..self.i+4).ok_or("bad \\u")?).map_err(|_| "bad \\u")?;
                            let code = u32::from_str_radix(hex, 16).map_err(|_| "bad \\u")?; self.i += 4;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}')); }
                        _ => return Err("bad escape".into()) } }
                _ => { // copy full UTF-8 char
                    let mut end = self.i;
                    while end < self.b.len() && (self.b[end] & 0xC0) == 0x80 { end += 1; }
                    out.push_str(std::str::from_utf8(&self.b[self.i-1..end]).map_err(|_| "bad utf8")?);
                    self.i = end; }
            }
        }
        Ok(out)
    }
}
pub fn parse(s: &str) -> Result<Value, String> {
    let mut p = Parser { b: s.as_bytes(), i: 0 };
    let v = p.value()?; p.ws();
    if p.i != p.b.len() { return Err("trailing data".into()); }
    Ok(v)
}
