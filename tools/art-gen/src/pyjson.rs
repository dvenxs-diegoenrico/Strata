//! Ordered JSON that prints exactly like Python's `json.dumps` (insertion-ordered objects, `repr` floats,
//! `ensure_ascii`), so generated manifests can be byte-compared with the ones the Python pipeline wrote.

/// A JSON object that keeps file order (serde's default map sorts keys; Python's dicts do not).
#[derive(Clone, Debug)]
pub struct Ordered<V>(pub Vec<(String, V)>);

impl<'de, V: serde::Deserialize<'de>> serde::Deserialize<'de> for Ordered<V> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Vis<V>(std::marker::PhantomData<V>);
        impl<'de, V: serde::Deserialize<'de>> serde::de::Visitor<'de> for Vis<V> {
            type Value = Ordered<V>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut m: A,
            ) -> Result<Self::Value, A::Error> {
                let mut v = vec![];
                while let Some(kv) = m.next_entry::<String, V>()? {
                    v.push(kv);
                }
                Ok(Ordered(v))
            }
        }
        d.deserialize_map(Vis(std::marker::PhantomData))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    pub fn obj() -> J {
        J::Obj(vec![])
    }
    pub fn s(v: &str) -> J {
        J::Str(v.to_string())
    }
    pub fn ints(v: &[i64]) -> J {
        J::Arr(v.iter().map(|&i| J::Int(i)).collect())
    }
    pub fn strs<S: AsRef<str>>(v: &[S]) -> J {
        J::Arr(v.iter().map(|s| J::s(s.as_ref())).collect())
    }
    /// dict assignment: replace in place if the key exists, else append.
    pub fn set(&mut self, key: &str, val: J) {
        if let J::Obj(v) = self {
            if let Some(slot) = v.iter_mut().find(|(k, _)| k == key) {
                slot.1 = val;
            } else {
                v.push((key.to_string(), val));
            }
        }
    }
    pub fn get(&self, key: &str) -> Option<&J> {
        match self {
            J::Obj(v) => v.iter().find(|(k, _)| k == key).map(|(_, x)| x),
            _ => None,
        }
    }
    pub fn str(&self) -> &str {
        match self {
            J::Str(s) => s,
            _ => "",
        }
    }
    pub fn int(&self) -> i64 {
        match self {
            J::Int(i) => *i,
            _ => 0,
        }
    }
    pub fn items(&self) -> &[J] {
        match self {
            J::Arr(a) => a,
            _ => &[],
        }
    }
    pub fn entries(&self) -> &[(String, J)] {
        match self {
            J::Obj(o) => o,
            _ => &[],
        }
    }
    pub fn get_mut(&mut self, key: &str) -> Option<&mut J> {
        match self {
            J::Obj(v) => v.iter_mut().find(|(k, _)| k == key).map(|(_, x)| x),
            _ => None,
        }
    }
    pub fn floats(v: &[f64]) -> J {
        J::Arr(v.iter().map(|&f| J::Float(f)).collect())
    }
    /// dict.pop(key)
    pub fn pop(&mut self, key: &str) -> Option<J> {
        if let J::Obj(v) = self {
            let i = v.iter().position(|(k, _)| k == key)?;
            return Some(v.remove(i).1);
        }
        None
    }
}

/// Convert a parsed (sorted-key) serde value; only for leaves whose object order does not matter.
impl From<&serde_json::Value> for J {
    fn from(v: &serde_json::Value) -> J {
        match v {
            serde_json::Value::Null => J::Null,
            serde_json::Value::Bool(b) => J::Bool(*b),
            serde_json::Value::Number(n) => n
                .as_i64()
                .map(J::Int)
                .unwrap_or_else(|| J::Float(n.as_f64().unwrap_or(0.0))),
            serde_json::Value::String(s) => J::Str(s.clone()),
            serde_json::Value::Array(a) => J::Arr(a.iter().map(J::from).collect()),
            serde_json::Value::Object(o) => {
                J::Obj(o.iter().map(|(k, x)| (k.clone(), J::from(x))).collect())
            }
        }
    }
}

/// Python `repr(float)`.
pub fn py_float(f: f64) -> String {
    if f == 0.0 {
        return if f.is_sign_negative() {
            "-0.0".into()
        } else {
            "0.0".into()
        };
    }
    let e = format!("{:e}", f); // shortest round-trip digits, e.g. "3.75e-1"
    let (mant, exp) = e.split_once('e').expect("exp");
    let exp: i32 = exp.parse().expect("exp int");
    let neg = mant.starts_with('-');
    let digits: String = mant.chars().filter(|c| c.is_ascii_digit()).collect();
    let n = digits.len() as i32;
    let sign = if neg { "-" } else { "" };
    if (-4..16).contains(&exp) {
        if exp >= 0 {
            if n <= exp + 1 {
                format!("{sign}{digits}{}.0", "0".repeat((exp + 1 - n) as usize))
            } else {
                format!(
                    "{sign}{}.{}",
                    &digits[..(exp + 1) as usize],
                    &digits[(exp + 1) as usize..]
                )
            }
        } else {
            format!("{sign}0.{}{digits}", "0".repeat((-exp - 1) as usize))
        }
    } else {
        let m = if n == 1 {
            digits.clone()
        } else {
            format!("{}.{}", &digits[..1], &digits[1..])
        };
        format!(
            "{sign}{m}e{}{:02}",
            if exp < 0 { "-" } else { "+" },
            exp.abs()
        )
    }
}

fn esc(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{:04x}", u));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write(j: &J, indent: Option<usize>, level: usize, out: &mut String) {
    let nl = |out: &mut String, lvl: usize| {
        if let Some(n) = indent {
            out.push('\n');
            out.push_str(&" ".repeat(n * lvl));
        }
    };
    match j {
        J::Null => out.push_str("null"),
        J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        J::Int(i) => out.push_str(&i.to_string()),
        J::Float(f) => out.push_str(&py_float(*f)),
        J::Str(s) => esc(s, out),
        J::Arr(a) if a.is_empty() => out.push_str("[]"),
        J::Arr(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                nl(out, level + 1);
                write(x, indent, level + 1, out);
            }
            nl(out, level);
            out.push(']');
        }
        J::Obj(o) if o.is_empty() => out.push_str("{}"),
        J::Obj(o) => {
            out.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                nl(out, level + 1);
                esc(k, out);
                out.push(':');
                if indent.is_some() {
                    out.push(' ');
                }
                write(x, indent, level + 1, out);
            }
            nl(out, level);
            out.push('}');
        }
    }
}

/// `json.dumps(j, indent=indent)` (pretty) or `json.dumps(j, separators=(",", ":"))` (compact).
pub fn dumps(j: &J, indent: Option<usize>) -> String {
    let mut out = String::new();
    write(j, indent, 0, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_print_like_python() {
        for (f, s) in [
            (0.375, "0.375"),
            (1.0, "1.0"),
            (0.0, "0.0"),
            (0.214286, "0.214286"),
            (1e-5, "1e-05"),
            (123456.0, "123456.0"),
            (0.0001, "0.0001"),
            (2.5e-5, "2.5e-05"),
            (1e16, "1e+16"),
        ] {
            assert_eq!(py_float(f), s);
        }
    }

    #[test]
    fn pretty_matches_python_indent() {
        let mut o = J::obj();
        o.set("a", J::ints(&[1, 2]));
        o.set("b", J::Obj(vec![]));
        assert_eq!(
            dumps(&o, Some(1)),
            "{\n \"a\": [\n  1,\n  2\n ],\n \"b\": {}\n}"
        );
        assert_eq!(dumps(&o, None), "{\"a\":[1,2],\"b\":{}}");
    }
}
