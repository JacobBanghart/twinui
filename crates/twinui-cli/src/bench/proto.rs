//! Just enough of protobuf's wire format to walk a Perfetto trace: fields by number, their
//! varints and their bytes. Perfetto's schema isn't needed for that, only the field numbers the
//! readers in perfetto.rs name.

/// One field of a message: its number and its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value<'a> {
    Varint(u64),
    Fixed64(u64),
    Bytes(&'a [u8]),
    Fixed32(u32),
}

impl<'a> Value<'a> {
    pub fn int(self) -> Option<u64> {
        match self {
            Value::Varint(v) | Value::Fixed64(v) => Some(v),
            Value::Fixed32(v) => Some(v.into()),
            Value::Bytes(_) => None,
        }
    }

    pub fn bytes(self) -> Option<&'a [u8]> {
        if let Value::Bytes(b) = self { Some(b) } else { None }
    }

    pub fn str(self) -> Option<&'a str> {
        self.bytes().and_then(|b| std::str::from_utf8(b).ok())
    }
}

/// A message's fields in order. A malformed message ends early (the iterator's `error` says so).
pub struct Fields<'a> {
    rest: &'a [u8],
    pub error: bool,
}

pub fn fields(message: &[u8]) -> Fields<'_> {
    Fields { rest: message, error: false }
}

fn varint(bytes: &mut &[u8]) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let (&byte, rest) = bytes.split_first()?;
        *bytes = rest;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

impl<'a> Iterator for Fields<'a> {
    type Item = (u32, Value<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        if self.rest.is_empty() || self.error {
            return None;
        }
        let field = (|| {
            let key = varint(&mut self.rest)?;
            let value = match key & 7 {
                0 => Value::Varint(varint(&mut self.rest)?),
                1 => {
                    let (b, rest) = self.rest.split_first_chunk::<8>()?;
                    self.rest = rest;
                    Value::Fixed64(u64::from_le_bytes(*b))
                }
                2 => {
                    let len = usize::try_from(varint(&mut self.rest)?).ok()?;
                    if len > self.rest.len() {
                        return None;
                    }
                    let (b, rest) = self.rest.split_at(len);
                    self.rest = rest;
                    Value::Bytes(b)
                }
                5 => {
                    let (b, rest) = self.rest.split_first_chunk::<4>()?;
                    self.rest = rest;
                    Value::Fixed32(u32::from_le_bytes(*b))
                }
                _ => return None,
            };
            Some((u32::try_from(key >> 3).ok()?, value))
        })();
        if field.is_none() {
            self.error = true;
        }
        field
    }
}

/// Writes a field (for tests: traces built by hand).
#[cfg(test)]
pub fn put(out: &mut Vec<u8>, number: u32, value: Value) {
    fn put_varint(out: &mut Vec<u8>, mut v: u64) {
        while v >= 0x80 {
            out.push((v as u8) | 0x80);
            v >>= 7;
        }
        out.push(v as u8);
    }
    let wire = match value {
        Value::Varint(_) => 0,
        Value::Fixed64(_) => 1,
        Value::Bytes(_) => 2,
        Value::Fixed32(_) => 5,
    };
    put_varint(out, (u64::from(number) << 3) | wire);
    match value {
        Value::Varint(v) => put_varint(out, v),
        Value::Fixed64(v) => out.extend(v.to_le_bytes()),
        Value::Bytes(b) => {
            put_varint(out, b.len() as u64);
            out.extend(b);
        }
        Value::Fixed32(v) => out.extend(v.to_le_bytes()),
    }
}

#[cfg(test)]
mod tests {
    use super::{fields, put, Value};

    /// Each wire type reads back as written, and a truncated message stops with an error.
    #[test]
    fn fields_read_back() {
        let mut m = Vec::new();
        put(&mut m, 1, Value::Varint(300));
        put(&mut m, 8, Value::Fixed64(u64::MAX - 1));
        put(&mut m, 39, Value::Bytes(b"hello"));
        put(&mut m, 2, Value::Fixed32(7));
        let read: Vec<_> = fields(&m).collect();
        assert_eq!(read, vec![(1, Value::Varint(300)), (8, Value::Fixed64(u64::MAX - 1)), (39, Value::Bytes(b"hello")), (2, Value::Fixed32(7))]);
        let mut truncated = fields(&m[..m.len() - 6]);
        assert_eq!(truncated.by_ref().count(), 2);
        assert!(truncated.error);
    }
}
