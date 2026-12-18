
// Minimal JSON parser/serializer (std only, zero crates).
#[derive(Clone, Debug)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(Vec<(String, Json)>) }
impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        if let Json::Obj(pairs) = self { pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v) } else { None }
    }
    pub fn f(&self, key: &str, default: f64) -> f64 {
        match self.get(key) { Some(Json::Num(x)) => *x, _ => default }
    }
    pub fn s(&self, key: &str) -> String {
        match self.get(key) { Some(Json::Str(x)) => x.clone(), _ => String::new() }
    }
    pub fn arr(&self, key: &str) -> Vec<Json> {
        match self.get(key) { Some(Json::Arr(a)) => a.clone(), _ => Vec::new() }
    }
}
pub fn parse(text: &str) -> Result<Json, String> {
    let bytes: Vec<char> = text.chars().collect();
    let mut pos = 0usize;
    let v = value(&bytes, &mut pos)?;
    skip(&bytes, &mut pos);
    if pos != bytes.len() { return Err("trailing characters".into()); }
    Ok(v)
}
fn skip(b: &[char], p: &mut usize) { while *p < b.len() && b[*p].is_whitespace() { *p += 1; } }
fn value(b: &[char], p: &mut usize) -> Result<Json, String> {
    skip(b, p);
    match b.get(*p) {
        Some('{') => { *p += 1; let mut pairs = Vec::new(); skip(b, p);
            if b.get(*p) == Some(&'}') { *p += 1; return Ok(Json::Obj(pairs)); }
            loop { skip(b, p); let k = match value(b, p)? { Json::Str(s) => s, _ => return Err("key".into()) };
                skip(b, p); if b.get(*p) != Some(&':') { return Err("colon".into()); } *p += 1;
                let v = value(b, p)?; pairs.push((k, v)); skip(b, p);
                match b.get(*p) { Some(',') => *p += 1, Some('}') => { *p += 1; break; } _ => return Err("object".into()) } }
            Ok(Json::Obj(pairs)) }
        Some('[') => { *p += 1; let mut items = Vec::new(); skip(b, p);
            if b.get(*p) == Some(&']') { *p += 1; return Ok(Json::Arr(items)); }
            loop { items.push(value(b, p)?); skip(b, p);
                match b.get(*p) { Some(',') => *p += 1, Some(']') => { *p += 1; break; } _ => return Err("array".into()) } }
            Ok(Json::Arr(items)) }
        Some('"') => { *p += 1; let mut s = String::new();
            while *p < b.len() { let c = b[*p]; *p += 1;
                match c { '"' => return Ok(Json::Str(s)),
                    '\\' => { let e = *b.get(*p).ok_or("escape")?; *p += 1;
                        match e { 'n' => s.push('\n'), 't' => s.push('\t'), 'r' => s.push('\r'),
                            'u' => { let hex: String = b[*p..*p+4].iter().collect(); *p += 4;
                                let code = u32::from_str_radix(&hex, 16).unwrap_or(0xfffd);
                                s.push(char::from_u32(code).unwrap_or('\u{fffd}')); }
                            other => s.push(other) } }
                    _ => s.push(c) } }
            Err("unterminated string".into()) }
        Some('t') => { expect(b, p, "true")?; Ok(Json::Bool(true)) }
        Some('f') => { expect(b, p, "false")?; Ok(Json::Bool(false)) }
        Some('n') => { expect(b, p, "null")?; Ok(Json::Null) }
        Some(_) => { let start = *p;
            while *p < b.len() && (b[*p].is_ascii_digit() || "-+.eE".contains(b[*p])) { *p += 1; }
            let text: String = b[start..*p].iter().collect();
            text.parse::<f64>().map(Json::Num).map_err(|_| "number".to_string()) }
        None => Err("empty".into()),
    }
}
fn expect(b: &[char], p: &mut usize, word: &str) -> Result<(), String> {
    for c in word.chars() { if b.get(*p) != Some(&c) { return Err("literal".into()); } *p += 1; }
    Ok(())
}
pub fn esc(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() { match c { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
        '\n' => out.push_str("\\n"), _ => out.push(c) } }
    out
}
