//! Little-endian byte helpers for the `.kn5` reader and writer.

use std::fmt;

/// Why a `.kn5` could not be read or written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kn5Error {
    /// The file ended before a value could be read; holds the byte offset.
    UnexpectedEnd(usize),
    /// The file does not start with `sc6969`.
    BadMagic,
    /// A count or length was negative or impossibly large; holds what it was for.
    BadCount(&'static str),
    /// A node type this crate does not handle (3 is a skinned mesh).
    UnsupportedNode(i32),
    /// A string was not valid UTF-8.
    BadString,
    /// Bytes were left over after the node tree.
    TrailingBytes(usize),
    /// A mesh has more vertices than `u16` indices can address; holds the mesh name.
    TooManyVertices(String),
    /// The file version is outside the supported range.
    UnsupportedVersion(i32),
    /// Nodes nest deeper than [`super::MAX_NODE_DEPTH`].
    TooDeep,
    /// A list or blob is too long for its `i32` length field; holds what it was.
    TooLarge(&'static str),
    /// A mesh index points past its vertices; holds the mesh name.
    IndexOutOfRange(String),
    /// A mesh's index count is not a multiple of 3; holds the mesh name.
    NotTriangles(String),
    /// A mesh names a material that does not exist; holds the mesh name.
    BadMaterial(String),
}

impl fmt::Display for Kn5Error {
    /// A one-line description for logs and error dialogs.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Match each case to a short human-readable message.
        match self {
            Self::UnexpectedEnd(at) => write!(f, "kn5 ended early at byte {at}"),
            Self::BadMagic => write!(f, "not a kn5 file (missing sc6969 header)"),
            Self::BadCount(what) => write!(f, "invalid {what} count in kn5"),
            Self::UnsupportedNode(t) => write!(f, "unsupported kn5 node type {t}"),
            Self::BadString => write!(f, "kn5 string is not valid UTF-8"),
            Self::TrailingBytes(n) => write!(f, "{n} unread bytes after the kn5 node tree"),
            Self::TooManyVertices(name) => write!(f, "mesh {name} has over 65,535 vertices"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported kn5 version {v}"),
            Self::TooDeep => write!(f, "kn5 nodes nest too deeply"),
            Self::TooLarge(what) => write!(f, "too many {what} entries for a kn5 file"),
            Self::IndexOutOfRange(name) => write!(f, "mesh {name} has an index past its vertices"),
            Self::BadMaterial(name) => write!(f, "mesh {name} uses a material that does not exist"),
            Self::NotTriangles(name) => write!(f, "mesh {name} index count is not a multiple of 3"),
        }
    }
}

impl std::error::Error for Kn5Error {}

/// Appends little-endian values to a byte buffer.
#[derive(Default)]
pub struct ByteWriter {
    /// The bytes written so far.
    pub buf: Vec<u8>,
}

impl ByteWriter {
    /// Appends an `i32`.
    pub fn i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    /// Appends an `f32`.
    pub fn f32(&mut self, v: f32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    /// Appends each `f32` of a slice in order.
    pub fn f32s(&mut self, vs: &[f32]) {
        for &v in vs {
            self.f32(v);
        }
    }

    /// Appends one byte.
    pub fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    /// Appends a length or count as an `i32`, failing if it does not fit.
    pub fn len(&mut self, what: &'static str, len: usize) -> Result<(), Kn5Error> {
        let v = i32::try_from(len).map_err(|_| Kn5Error::TooLarge(what))?;
        self.i32(v);
        Ok(())
    }

    /// Appends a length-prefixed string (no terminator).
    pub fn string(&mut self, s: &str) -> Result<(), Kn5Error> {
        self.len("string byte", s.len())?;
        self.buf.extend_from_slice(s.as_bytes());
        Ok(())
    }
}

/// Reads little-endian values from a byte slice, tracking the position.
pub struct ByteReader<'a> {
    /// The whole file.
    data: &'a [u8],
    /// Offset of the next unread byte.
    pub pos: usize,
}

impl<'a> ByteReader<'a> {
    /// A reader positioned at the start of `data`.
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// Bytes not yet read.
    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    /// The next `n` bytes, or an error if the file ends first.
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], Kn5Error> {
        // Check the slice fits before taking it, then advance past it.
        let end = self.pos.checked_add(n).filter(|&e| e <= self.data.len());
        let end = end.ok_or(Kn5Error::UnexpectedEnd(self.pos))?;
        let out = &self.data[self.pos..end];
        self.pos = end;
        Ok(out)
    }

    /// Reads an `i32`.
    pub fn i32(&mut self) -> Result<i32, Kn5Error> {
        Ok(i32::from_le_bytes(
            self.bytes(4)?.try_into().unwrap_or_default(),
        ))
    }

    /// Reads an `f32`.
    pub fn f32(&mut self) -> Result<f32, Kn5Error> {
        Ok(f32::from_le_bytes(
            self.bytes(4)?.try_into().unwrap_or_default(),
        ))
    }

    /// Reads `N` consecutive `f32` values.
    pub fn f32s<const N: usize>(&mut self) -> Result<[f32; N], Kn5Error> {
        let mut out = [0.0; N];
        for v in &mut out {
            *v = self.f32()?;
        }
        Ok(out)
    }

    /// Reads one byte.
    pub fn u8(&mut self) -> Result<u8, Kn5Error> {
        Ok(self.bytes(1)?[0])
    }

    /// Reads a non-negative `i32` count, checking it could fit in the rest of the file
    /// when each item takes at least `min_item_bytes`.
    pub fn count(&mut self, what: &'static str, min_item_bytes: usize) -> Result<usize, Kn5Error> {
        // Reject negative counts and counts that would run past the end of the file.
        let n = usize::try_from(self.i32()?).map_err(|_| Kn5Error::BadCount(what))?;
        if n.saturating_mul(min_item_bytes) > self.remaining() {
            return Err(Kn5Error::BadCount(what));
        }
        Ok(n)
    }

    /// Reads a length-prefixed UTF-8 string.
    pub fn string(&mut self) -> Result<String, Kn5Error> {
        let len = self.count("string length", 1)?;
        let bytes = self.bytes(len)?;
        String::from_utf8(bytes.to_vec()).map_err(|_| Kn5Error::BadString)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writer_and_reader_agree_on_each_type() {
        // Write one of each value type, then read them back in order.
        let mut w = ByteWriter::default();
        w.i32(-5);
        w.f32(1.5);
        w.f32s(&[2.0, 3.0]);
        w.u8(9);
        w.string("ab").unwrap();
        let mut r = ByteReader::new(&w.buf);
        assert_eq!(r.i32(), Ok(-5));
        assert_eq!(r.f32(), Ok(1.5));
        assert_eq!(r.f32s::<2>(), Ok([2.0, 3.0]));
        assert_eq!(r.u8(), Ok(9));
        assert_eq!(r.string().as_deref(), Ok("ab"));
        assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn strings_are_length_prefixed_without_terminator() {
        // "ab" is the length 2 as an i32, then the two bytes.
        let mut w = ByteWriter::default();
        w.string("ab").unwrap();
        assert_eq!(w.buf, [2, 0, 0, 0, b'a', b'b']);
    }

    #[test]
    fn len_refuses_values_over_i32() {
        // A length past i32::MAX cannot be stored and writes nothing.
        let mut w = ByteWriter::default();
        assert_eq!(w.len("thing", 1 << 31), Err(Kn5Error::TooLarge("thing")));
        assert!(w.buf.is_empty());
        assert_eq!(w.len("thing", 3), Ok(()));
        assert_eq!(w.buf, [3, 0, 0, 0]);
    }

    #[test]
    fn reader_reports_where_it_ran_out() {
        // Reading 4 bytes from a 3-byte buffer fails at offset 0 and does not advance.
        let mut r = ByteReader::new(&[1, 2, 3]);
        assert_eq!(r.i32(), Err(Kn5Error::UnexpectedEnd(0)));
        assert_eq!(r.bytes(3), Ok(&[1, 2, 3][..]));
        assert_eq!(r.u8(), Err(Kn5Error::UnexpectedEnd(3)));
    }

    #[test]
    fn count_rejects_values_the_file_cannot_hold() {
        // A count of 10 items of 4 bytes cannot fit in the 4 bytes that follow.
        let mut w = ByteWriter::default();
        w.i32(10);
        w.i32(0);
        let mut r = ByteReader::new(&w.buf);
        assert_eq!(r.count("item", 4), Err(Kn5Error::BadCount("item")));
        // A count of zero always fits.
        let mut r = ByteReader::new(&w.buf[4..]);
        assert_eq!(r.count("item", 0), Ok(0));
    }
}
