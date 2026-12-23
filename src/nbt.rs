use std::collections::BTreeMap;
const MAX_TAGS: usize = 1_000_000;
const MAX_DEPTH: usize = 64;
pub(crate) const MAX_BYTES: usize = 32 * 1024 * 1024;
type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Tag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<u8>),
    String(String),
    List(Vec<Tag>),
    Compound(BTreeMap<String, Tag>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}
impl Tag {
    pub(crate) fn compound(&self) -> Option<&BTreeMap<String, Tag>> {
        if let Self::Compound(v) = self {
            Some(v)
        } else {
            None
        }
    }
    pub(crate) fn list(&self) -> Option<&[Tag]> {
        if let Self::List(v) = self {
            Some(v)
        } else {
            None
        }
    }
    pub(crate) fn string(&self) -> Option<&str> {
        if let Self::String(v) = self {
            Some(v)
        } else {
            None
        }
    }
    pub(crate) fn int(&self) -> Option<i32> {
        match self {
            Self::Byte(v) => Some(*v as i32),
            Self::Short(v) => Some(*v as i32),
            Self::Int(v) => Some(*v),
            _ => None,
        }
    }
    pub(crate) fn long_array(&self) -> Option<&[i64]> {
        if let Self::LongArray(v) = self {
            Some(v)
        } else {
            None
        }
    }
}
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    tags: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.at.checked_add(n).ok_or("NBT length overflow")?;
        let s = self.bytes.get(self.at..end).ok_or("Truncated NBT")?;
        self.at = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn i64(&mut self) -> Result<i64> {
        Ok(i64::from_be_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn len(&mut self, multiplier: usize) -> Result<usize> {
        let n = self.i32()?;
        if n < 0 {
            return Err("Negative NBT length".into());
        }
        let n = n as usize;
        if n > MAX_BYTES
            || n.checked_mul(multiplier).ok_or("NBT size overflow")? > self.bytes.len() - self.at
        {
            return Err("NBT array exceeds payload".into());
        }
        Ok(n)
    }
    fn string(&mut self) -> Result<String> {
        let n = self.u16()? as usize;
        let bytes = self.take(n)?;
        cesu8::from_java_cesu8(bytes)
            .map(|s| s.into_owned())
            .map_err(|_| "Invalid Java modified UTF-8 NBT string".into())
    }
    fn payload(&mut self, kind: u8, depth: usize) -> Result<Tag> {
        self.tags += 1;
        if depth > MAX_DEPTH || self.tags > MAX_TAGS {
            return Err("NBT recursion or tag limit exceeded".into());
        }
        match kind {
            1 => Ok(Tag::Byte(self.u8()? as i8)),
            2 => Ok(Tag::Short(i16::from_be_bytes(
                self.take(2)?.try_into().unwrap(),
            ))),
            3 => Ok(Tag::Int(self.i32()?)),
            4 => Ok(Tag::Long(self.i64()?)),
            5 => Ok(Tag::Float(f32::from_be_bytes(
                self.take(4)?.try_into().unwrap(),
            ))),
            6 => Ok(Tag::Double(f64::from_be_bytes(
                self.take(8)?.try_into().unwrap(),
            ))),
            7 => {
                let n = self.len(1)?;
                Ok(Tag::ByteArray(self.take(n)?.to_vec()))
            }
            8 => Ok(Tag::String(self.string()?)),
            9 => {
                let item = self.u8()?;
                let len = self.i32()?;
                if len < 0
                    || len as usize > MAX_TAGS - self.tags
                    || (len > 0 && !(1..=12).contains(&item))
                {
                    return Err("Invalid NBT list".into());
                }
                let mut v = Vec::with_capacity((len as usize).min(4096));
                for _ in 0..len {
                    v.push(self.payload(item, depth + 1)?);
                }
                Ok(Tag::List(v))
            }
            10 => {
                let mut v = BTreeMap::new();
                loop {
                    let kind = self.u8()?;
                    if kind == 0 {
                        break;
                    }
                    let name = self.string()?;
                    let value = self.payload(kind, depth + 1)?;
                    if v.insert(name, value).is_some() {
                        return Err("Repeated NBT compound key".into());
                    }
                }
                Ok(Tag::Compound(v))
            }
            11 => {
                let n = self.len(4)?;
                let mut v = Vec::with_capacity(n);
                for _ in 0..n {
                    v.push(self.i32()?);
                }
                Ok(Tag::IntArray(v))
            }
            12 => {
                let n = self.len(8)?;
                let mut v = Vec::with_capacity(n);
                for _ in 0..n {
                    v.push(self.i64()?);
                }
                Ok(Tag::LongArray(v))
            }
            _ => Err(format!("Unknown NBT tag type {kind}")),
        }
    }
}
pub(crate) fn decode(bytes: &[u8]) -> Result<Tag> {
    if bytes.len() > MAX_BYTES {
        return Err("NBT payload exceeds 32 MiB".into());
    }
    let mut r = Reader {
        bytes,
        at: 0,
        tags: 0,
    };
    if r.u8()? != 10 {
        return Err("NBT root must be a named compound".into());
    }
    r.string()?;
    let root = r.payload(10, 0)?;
    if r.at != bytes.len() {
        return Err("Trailing data after NBT root".into());
    }
    Ok(root)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_nbt() {
        assert!(decode(&[10, 0, 0]).is_err());
        assert!(decode(&[10, 0, 0, 7, 0, 1, b'a', 0xff, 0xff, 0xff, 0xff, 0]).is_err());
        assert!(decode(&[10, 0, 0, 0, 1]).is_err());
    }
    #[test]
    fn java_modified_utf8() {
        let b = [10, 0, 0, 8, 0, 1, b'a', 0, 2, 0xc0, 0x80, 0];
        assert_eq!(
            decode(&b).unwrap().compound().unwrap()["a"].string(),
            Some("\0")
        );
    }
}
