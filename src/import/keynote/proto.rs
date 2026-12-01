//! The protobuf wire format, read by field number. Keynote stores every object as a protobuf message, and Apple
//! adds fields with each release, so this reads only the fields asked for and steps over the rest. It is lazy and
//! flat: a message is a byte slice, and each lookup walks its fields once, so a deeply nested message costs no
//! recursion here. The bytes are untrusted: a malformed field ends the walk (what came before it still counts) and
//! nothing ever panics.

/// The longest varint protobuf allows.
const MAX_VARINT: usize = 10;
/// Packed lists hold at most this many values (Keynote's are a few dozen; a crafted one could claim millions).
pub(super) const MAX_PACKED: usize = 65_536;

/// Reads a varint at `*pos` and moves past it. `None` when it runs off the end or is longer than 10 bytes.
pub(super) fn varint(b: &[u8], pos: &mut usize) -> Option<u64> {
    let mut v: u64 = 0;
    for k in 0..MAX_VARINT {
        let byte = *b.get(*pos + k)?;
        v |= u64::from(byte & 0x7f).checked_shl(7 * k as u32).unwrap_or(0);
        if byte < 0x80 {
            *pos += k + 1;
            return Some(v);
        }
    }
    None
}

/// One field's value as it is on the wire.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Value<'a> {
    Varint(u64),
    Fixed64(u64),
    Bytes(&'a [u8]),
    Fixed32(u32),
}

/// The fields of a message in order: `(field number, value)`. Stops at the first malformed field.
pub(super) struct Fields<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Iterator for Fields<'a> {
    type Item = (u32, Value<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        let field = self.read();
        if field.is_none() {
            self.pos = self.b.len();
        }
        field
    }
}

impl<'a> Fields<'a> {
    fn read(&mut self) -> Option<(u32, Value<'a>)> {
        if self.pos >= self.b.len() {
            return None;
        }
        let key = varint(self.b, &mut self.pos)?;
        let number = u32::try_from(key >> 3).ok().filter(|n| *n != 0)?;
        let value = match key & 7 {
            0 => Value::Varint(varint(self.b, &mut self.pos)?),
            1 => Value::Fixed64(u64::from_le_bytes(self.take(8)?.try_into().ok()?)),
            2 => {
                let len = usize::try_from(varint(self.b, &mut self.pos)?).ok()?;
                Value::Bytes(self.take(len)?)
            }
            5 => Value::Fixed32(u32::from_le_bytes(self.take(4)?.try_into().ok()?)),
            // Groups (3, 4) were never used by Keynote; anything else is not protobuf.
            _ => return None,
        };
        Some((number, value))
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let s = self.b.get(self.pos..end)?;
        self.pos = end;
        Some(s)
    }
}

/// A protobuf message: its bytes, read on demand. When a field is repeated where one value is expected, the last
/// one wins, as protobuf says.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Msg<'a>(pub &'a [u8]);

impl<'a> Msg<'a> {
    pub fn fields(self) -> Fields<'a> {
        Fields { b: self.0, pos: 0 }
    }

    /// Every value of field `n`, in order.
    pub fn all(self, n: u32) -> impl Iterator<Item = Value<'a>> + 'a {
        self.fields().filter(move |(f, _)| *f == n).map(|(_, v)| v)
    }

    pub fn last(self, n: u32) -> Option<Value<'a>> {
        self.all(n).last()
    }

    pub fn has(self, n: u32) -> bool {
        self.all(n).next().is_some()
    }

    /// An integer field (any varint or fixed field).
    pub fn u64(self, n: u32) -> Option<u64> {
        match self.last(n)? {
            Value::Varint(v) | Value::Fixed64(v) => Some(v),
            Value::Fixed32(v) => Some(u64::from(v)),
            Value::Bytes(_) => None,
        }
    }

    /// An integer field that must fit in 32 bits (an enum, a count, a character index); `None` when it does not.
    pub fn u32(self, n: u32) -> Option<u32> {
        u32::try_from(self.u64(n)?).ok()
    }

    pub fn bool(self, n: u32) -> Option<bool> {
        self.u64(n).map(|v| v != 0)
    }

    /// A `float` (or `double`) field; `None` when it is missing, not a number or infinite.
    pub fn f32(self, n: u32) -> Option<f32> {
        let v = match self.last(n)? {
            Value::Fixed32(v) => f32::from_bits(v),
            Value::Fixed64(v) => f64::from_bits(v) as f32,
            _ => return None,
        };
        v.is_finite().then_some(v)
    }

    pub fn bytes(self, n: u32) -> Option<&'a [u8]> {
        match self.last(n)? {
            Value::Bytes(b) => Some(b),
            _ => None,
        }
    }

    /// A string field; bad UTF-8 is replaced, not refused.
    pub fn string(self, n: u32) -> Option<String> {
        self.bytes(n).map(|b| String::from_utf8_lossy(b).into_owned())
    }

    /// Every value of a repeated string field.
    pub fn strings(self, n: u32) -> impl Iterator<Item = std::borrow::Cow<'a, str>> + 'a {
        self.all(n).filter_map(|v| match v {
            Value::Bytes(b) => Some(String::from_utf8_lossy(b)),
            _ => None,
        })
    }

    /// An embedded message.
    pub fn msg(self, n: u32) -> Option<Msg<'a>> {
        self.bytes(n).map(Msg)
    }

    /// Every message of a repeated message field.
    pub fn msgs(self, n: u32) -> impl Iterator<Item = Msg<'a>> + 'a {
        self.all(n).filter_map(|v| match v {
            Value::Bytes(b) => Some(Msg(b)),
            _ => None,
        })
    }

    /// A `TSP.Reference` or `TSP.DataReference` (an object or data id in its field 1).
    pub fn reference(self, n: u32) -> Option<u64> {
        self.msg(n)?.u64(1)
    }

    /// Every id of a repeated reference field.
    pub fn references(self, n: u32) -> impl Iterator<Item = u64> + 'a {
        self.msgs(n).filter_map(|m| m.u64(1))
    }

    /// A repeated integer field, packed or not (writers may do either), at most `MAX_PACKED` values.
    pub fn packed(self, n: u32) -> Vec<u64> {
        let mut out = Vec::new();
        for v in self.all(n) {
            match v {
                Value::Varint(x) | Value::Fixed64(x) => out.push(x),
                Value::Fixed32(x) => out.push(u64::from(x)),
                Value::Bytes(b) => {
                    let mut pos = 0;
                    while pos < b.len() && out.len() < MAX_PACKED {
                        let Some(x) = varint(b, &mut pos) else { break };
                        out.push(x);
                    }
                }
            }
            if out.len() >= MAX_PACKED {
                out.truncate(MAX_PACKED);
                break;
            }
        }
        out
    }
}

/// Writes protobuf for the tests of this module and the reader's (builders of crafted files).
#[cfg(test)]
pub(super) mod write {
    pub fn varint(mut v: u64) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let b = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                out.push(b);
                return out;
            }
            out.push(b | 0x80);
        }
    }

    pub fn key(n: u32, wire: u8) -> Vec<u8> {
        varint((u64::from(n) << 3) | u64::from(wire))
    }

    /// A varint field.
    pub fn int(n: u32, v: u64) -> Vec<u8> {
        let mut out = key(n, 0);
        out.extend(varint(v));
        out
    }

    /// A length-delimited field (a message, string or packed list).
    pub fn bytes(n: u32, b: &[u8]) -> Vec<u8> {
        let mut out = key(n, 2);
        out.extend(varint(b.len() as u64));
        out.extend_from_slice(b);
        out
    }

    pub fn float(n: u32, v: f32) -> Vec<u8> {
        let mut out = key(n, 5);
        out.extend(v.to_le_bytes());
        out
    }

    /// A `TSP.Reference` to `id`.
    pub fn reference(n: u32, id: u64) -> Vec<u8> {
        bytes(n, &int(1, id))
    }
}

#[cfg(test)]
mod tests {
    use super::write;
    use super::*;

    #[test]
    fn varints_read_like_protobuf() {
        let mut pos = 0;
        assert_eq!(varint(&[0x01], &mut pos), Some(1));
        assert_eq!(pos, 1);
        let mut pos = 0;
        assert_eq!(varint(&[0xac, 0x02], &mut pos), Some(300));
        assert_eq!(pos, 2);
        for v in [0, 127, 128, 16_383, 16_384, u64::from(u32::MAX), u64::MAX] {
            let b = write::varint(v);
            let mut pos = 0;
            assert_eq!(varint(&b, &mut pos), Some(v), "{v}");
            assert_eq!(pos, b.len());
        }
    }

    #[test]
    fn bad_varints_are_none() {
        let mut pos = 0;
        assert_eq!(varint(&[], &mut pos), None);
        assert_eq!(varint(&[0x80, 0x80], &mut pos), None, "runs off the end");
        assert_eq!(varint(&[0xff; 11], &mut pos), None, "longer than 10 bytes");
        assert_eq!(pos, 0, "a failed read does not move");
    }

    #[test]
    fn fields_read_by_number_and_unknown_ones_are_skipped() {
        let mut b = write::int(1, 7);
        b.extend(write::bytes(99, b"unknown"));
        b.extend(write::float(3, 1.5));
        b.extend(write::bytes(4, b"hi"));
        b.extend(write::int(1, 8));
        b.extend(write::key(6, 1));
        b.extend(2.5f64.to_le_bytes());
        let m = Msg(&b);
        assert_eq!(m.u64(1), Some(8), "the last value wins");
        assert_eq!(m.f32(3), Some(1.5));
        assert_eq!(m.f32(6), Some(2.5), "a double reads as a float");
        assert_eq!(m.string(4).as_deref(), Some("hi"));
        assert_eq!(m.u64(2), None);
        assert!(m.has(99) && !m.has(5));
        assert_eq!(m.fields().count(), 6);
    }

    #[test]
    fn messages_references_and_strings_nest() {
        let inner = [write::int(1, 42), write::bytes(2, b"x")].concat();
        let mut b = write::bytes(5, &inner);
        b.extend(write::reference(6, 10));
        b.extend(write::reference(6, 11));
        b.extend(write::bytes(7, b"ab"));
        b.extend(write::bytes(7, b"cd"));
        let m = Msg(&b);
        assert_eq!(m.msg(5).unwrap().u64(1), Some(42));
        assert_eq!(m.reference(5), Some(42));
        assert_eq!(m.references(6).collect::<Vec<_>>(), [10, 11]);
        assert_eq!(m.strings(7).collect::<String>(), "abcd");
    }

    #[test]
    fn packed_and_unpacked_lists_both_read() {
        let packed: Vec<u8> = [1u64, 300, 5].iter().flat_map(|v| write::varint(*v)).collect();
        let mut b = write::bytes(2, &packed);
        b.extend(write::int(2, 9));
        assert_eq!(Msg(&b).packed(2), [1, 300, 5, 9]);
    }

    #[test]
    fn a_huge_packed_list_is_cut() {
        let packed = vec![1u8; MAX_PACKED + 100];
        let b = write::bytes(2, &packed);
        assert_eq!(Msg(&b).packed(2).len(), MAX_PACKED);
    }

    #[test]
    fn malformed_messages_keep_what_came_before() {
        // A length past the end.
        let mut b = write::int(1, 5);
        b.extend(write::key(2, 2));
        b.extend(write::varint(1000));
        b.extend(b"short");
        let m = Msg(&b);
        assert_eq!(m.u64(1), Some(5));
        assert_eq!(m.bytes(2), None);
        assert_eq!(m.fields().count(), 1);
        // A huge length that would overflow a position.
        let mut b = write::int(1, 5);
        b.extend(write::key(2, 2));
        b.extend(write::varint(u64::MAX));
        assert_eq!(Msg(&b).fields().count(), 1);
        // Field number 0, a group and an unknown wire type end the walk.
        for bad in [write::key(0, 0), write::key(3, 3), write::key(3, 7)] {
            let b = [write::int(1, 5), bad, write::int(4, 1)].concat();
            assert_eq!(Msg(&b).fields().count(), 1);
            assert_eq!(Msg(&b).u64(4), None);
        }
        // Cut-short fixed fields.
        let b = [write::key(1, 5), vec![0, 0]].concat();
        assert_eq!(Msg(&b).f32(1), None);
        let b = [write::key(1, 1), vec![0; 7]].concat();
        assert_eq!(Msg(&b).u64(1), None);
    }

    #[test]
    fn numbers_that_are_not_numbers_are_none() {
        let b = [write::float(1, f32::NAN), write::float(2, f32::INFINITY), write::int(3, u64::MAX)].concat();
        let m = Msg(&b);
        assert_eq!(m.f32(1), None);
        assert_eq!(m.f32(2), None);
        assert_eq!(m.u32(3), None);
        assert_eq!(m.u64(3), Some(u64::MAX));
        // A string where a number belongs.
        let b = write::bytes(1, b"7");
        assert_eq!(Msg(&b).u64(1), None);
        assert_eq!(Msg(&b).f32(1), None);
    }
}
