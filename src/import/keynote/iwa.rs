//! Keynote's `.iwa` files and the objects inside them. An `.iwa` is a run of chunks, each a 4-byte header (type 0,
//! then a 24-bit little-endian length) and one raw Snappy block. Unpacked and joined, the chunks hold the objects
//! one after another: a varint length, a `TSP.ArchiveInfo` message (the object's id and one `MessageInfo` per
//! payload: its type number and length), then the payloads. Objects cross chunk boundaries, so the chunks are
//! joined first.
//!
//! The file is untrusted. Each chunk may unpack to at most `MAX_CHUNK`, all `.iwa` files of a document together to
//! at most the budget the caller passes, and a document holds at most `MAX_OBJECTS`. A bad chunk or a length past
//! the end stops reading that one `.iwa` and keeps what came before it; running out of budget or objects stops the
//! whole read, because a half-read document would quietly lose slides.
use super::proto::{varint, Msg};
use super::snappy;
use std::collections::HashMap;

/// Keynote writes chunks of at most 64 KiB unpacked; one claiming more than this is not Keynote's.
pub(super) const MAX_CHUNK: usize = 1 << 20;
/// All `.iwa` files of one document unpack to at most this much together.
pub(super) const MAX_UNPACKED: usize = 256 << 20;
/// The most objects one document may hold (the samples have a few thousand).
pub(super) const MAX_OBJECTS: usize = 200_000;

/// The document is bigger than the limits allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TooBig;

/// Joins the chunks of one `.iwa`, charging every unpacked byte to `budget`. A malformed chunk ends the file early.
pub(super) fn unframe(iwa: &[u8], budget: &mut usize) -> Result<Vec<u8>, TooBig> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(head) = iwa.get(pos..pos + 4) {
        let len = usize::from(head[1]) | (usize::from(head[2]) << 8) | (usize::from(head[3]) << 16);
        let Some(block) = iwa.get(pos + 4..pos + 4 + len) else { break };
        if head[0] != 0 {
            break;
        }
        let Some((claim, _)) = snappy::size(block) else { break };
        if claim > MAX_CHUNK {
            break;
        }
        if claim > *budget {
            return Err(TooBig);
        }
        let Some(bytes) = snappy::decompress(block, claim) else { break };
        *budget -= bytes.len();
        out.extend_from_slice(&bytes);
        pos += 4 + len;
    }
    Ok(out)
}

/// Where one object's payload is.
#[derive(Debug, Clone, Copy)]
struct Entry {
    kind: u32,
    stream: usize,
    start: usize,
    end: usize,
}

/// One object: its id, its type number (Keynote's registry) and its message.
#[derive(Debug, Clone, Copy)]
pub(super) struct Object<'a> {
    pub id: u64,
    pub kind: u32,
    pub msg: Msg<'a>,
}

/// Every object of a document by id, across all its `.iwa` files. When two objects share an id (never in a real
/// file) the first one read wins; the files are read in name order, so the result does not depend on zip order.
#[derive(Default)]
pub(super) struct Objects {
    streams: Vec<Vec<u8>>,
    index: HashMap<u64, Entry>,
    budget: usize,
}

impl Objects {
    pub fn new(budget: usize) -> Self {
        Objects { budget, ..Default::default() }
    }

    /// Reads the objects of one `.iwa` file.
    pub fn add_iwa(&mut self, iwa: &[u8]) -> Result<(), TooBig> {
        let stream = unframe(iwa, &mut self.budget)?;
        self.add_stream(stream)
    }

    /// Reads the objects of an unpacked stream (`unframe`'s result).
    pub fn add_stream(&mut self, b: Vec<u8>) -> Result<(), TooBig> {
        let s = self.streams.len();
        let mut pos = 0;
        'archives: while pos < b.len() {
            let Some(info_end) = varint(&b, &mut pos).and_then(|l| end_of(pos, l, b.len())) else { break };
            let info = Msg(&b[pos..info_end]);
            pos = info_end;
            let id = info.u64(1);
            for (k, mi) in info.msgs(2).enumerate() {
                let Some(end) = end_of(pos, mi.u64(3).unwrap_or(0), b.len()) else { break 'archives };
                // Every object seen had one payload; any more are merge data the reader does not need.
                if let (0, Some(id), Some(kind)) = (k, id, mi.u32(1)) {
                    if !self.index.contains_key(&id) {
                        if self.index.len() >= MAX_OBJECTS {
                            return Err(TooBig);
                        }
                        self.index.insert(id, Entry { kind, stream: s, start: pos, end });
                    }
                }
                pos = end;
            }
        }
        self.streams.push(b);
        Ok(())
    }

    pub fn get(&self, id: u64) -> Option<Object<'_>> {
        let e = self.index.get(&id)?;
        let msg = Msg(self.streams.get(e.stream)?.get(e.start..e.end)?);
        Some(Object { id, kind: e.kind, msg })
    }

    /// The object `id` when it has one of `kinds`.
    pub fn get_kind(&self, id: u64, kinds: &[u32]) -> Option<Object<'_>> {
        self.get(id).filter(|o| kinds.contains(&o.kind))
    }

    /// Every object of type `kind`, lowest id first.
    pub fn of_kind(&self, kind: u32) -> Vec<Object<'_>> {
        let mut ids: Vec<u64> = self.index.iter().filter(|(_, e)| e.kind == kind).map(|(id, _)| *id).collect();
        ids.sort_unstable();
        ids.into_iter().filter_map(|id| self.get(id)).collect()
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.index.len()
    }
}

/// `pos + len` when it is inside a stream of `total` bytes.
fn end_of(pos: usize, len: u64, total: usize) -> Option<usize> {
    pos.checked_add(usize::try_from(len).ok()?).filter(|e| *e <= total)
}

/// Builders of `.iwa` files for the tests here and the reader's.
#[cfg(test)]
pub(super) mod write {
    use super::super::proto::write as pb;

    /// A raw Snappy block holding `data` as literals (valid, if not compressed).
    pub fn snappy(data: &[u8]) -> Vec<u8> {
        let mut out = pb::varint(data.len() as u64);
        for piece in data.chunks(60) {
            out.push(((piece.len() - 1) as u8) << 2);
            out.extend_from_slice(piece);
        }
        out
    }

    /// One object: its ArchiveInfo with one MessageInfo, then the payload.
    pub fn object(id: u64, kind: u32, payload: &[u8]) -> Vec<u8> {
        let mi = [pb::int(1, u64::from(kind)), pb::int(3, payload.len() as u64)].concat();
        let info = [pb::int(1, id), pb::bytes(2, &mi)].concat();
        [pb::varint(info.len() as u64), info, payload.to_vec()].concat()
    }

    /// `stream` cut into chunks of at most `chunk` bytes, each its own Snappy block, as an `.iwa` file.
    pub fn iwa(stream: &[u8], chunk: usize) -> Vec<u8> {
        let mut out = Vec::new();
        for piece in stream.chunks(chunk.max(1)) {
            let block = snappy(piece);
            let len = block.len() as u32;
            out.push(0);
            out.extend_from_slice(&len.to_le_bytes()[..3]);
            out.extend(block);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::proto::write as pb;
    use super::write::*;
    use super::*;

    fn objects(iwa_files: &[Vec<u8>]) -> Objects {
        let mut o = Objects::new(MAX_UNPACKED);
        for f in iwa_files {
            o.add_iwa(f).unwrap();
        }
        o
    }

    #[test]
    fn chunks_join_and_objects_split_across_them() {
        let stream = [object(10, 5, &pb::int(1, 1)), object(11, 2001, &pb::bytes(3, b"hello there"))].concat();
        // Chunks of 7 bytes cut objects in the middle.
        let o = objects(&[iwa(&stream, 7)]);
        assert_eq!(o.len(), 2);
        let a = o.get(10).unwrap();
        assert_eq!((a.kind, a.msg.u64(1)), (5, Some(1)));
        assert_eq!(o.get(11).unwrap().msg.string(3).as_deref(), Some("hello there"));
        assert!(o.get(12).is_none());
        assert_eq!(o.of_kind(2001).len(), 1);
        assert!(o.get_kind(10, &[2001]).is_none());
    }

    #[test]
    fn unframe_charges_the_budget_and_stops_when_it_runs_out() {
        let file = iwa(&[7u8; 100], 40);
        let mut budget = 1000;
        assert_eq!(unframe(&file, &mut budget).unwrap(), vec![7u8; 100]);
        assert_eq!(budget, 900);
        let mut budget = 50;
        assert_eq!(unframe(&file, &mut budget), Err(TooBig));
    }

    #[test]
    fn a_bad_chunk_keeps_what_came_before() {
        let good = iwa(&[1u8; 10], 10);
        // Another type of chunk.
        let mut file = good.clone();
        file.extend([1, 3, 0, 0, 1, 2, 3]);
        assert_eq!(unframe(&file, &mut MAX_UNPACKED.clone()).unwrap(), vec![1u8; 10]);
        // A length past the end of the file.
        let mut file = good.clone();
        file.extend([0, 0xff, 0xff, 0xff, 1]);
        assert_eq!(unframe(&file, &mut MAX_UNPACKED.clone()).unwrap(), vec![1u8; 10]);
        // A broken Snappy block, and a header cut short.
        let mut file = good.clone();
        file.extend([0, 2, 0, 0, 5, 1]);
        file.extend(good.clone());
        assert_eq!(unframe(&file, &mut MAX_UNPACKED.clone()).unwrap(), vec![1u8; 10]);
        let mut file = good.clone();
        file.extend([0, 1]);
        assert_eq!(unframe(&file, &mut MAX_UNPACKED.clone()).unwrap(), vec![1u8; 10]);
    }

    #[test]
    fn a_chunk_claiming_too_much_is_not_unpacked() {
        // The block's size says 2 MiB; nothing is allocated for it and the file ends there.
        let mut block = pb::varint(2 << 20);
        block.push(0);
        let mut file = vec![0, block.len() as u8, 0, 0];
        file.extend(block);
        let mut budget = MAX_UNPACKED;
        assert_eq!(unframe(&file, &mut budget).unwrap(), Vec::<u8>::new());
        assert_eq!(budget, MAX_UNPACKED);
    }

    #[test]
    fn a_payload_past_the_end_keeps_the_objects_before_it() {
        let mut stream = object(1, 5, b"");
        let mi = [pb::int(1, 5), pb::int(3, 1_000_000)].concat();
        let info = [pb::int(1, 2), pb::bytes(2, &mi)].concat();
        stream.extend(pb::varint(info.len() as u64));
        stream.extend(info);
        stream.extend(b"short");
        let o = objects(&[iwa(&stream, 1000)]);
        assert!(o.get(1).is_some());
        assert!(o.get(2).is_none());
        // An ArchiveInfo length past the end, and one that is a broken varint.
        for tail in [pb::varint(500), vec![0xff; 12]] {
            let stream = [object(1, 5, b""), tail].concat();
            assert_eq!(objects(&[iwa(&stream, 1000)]).len(), 1);
        }
    }

    #[test]
    fn the_first_object_with_an_id_wins() {
        let a = iwa(&object(7, 5, &pb::int(1, 1)), 100);
        let b = iwa(&object(7, 2, &pb::int(1, 2)), 100);
        let o = objects(&[a, b]);
        assert_eq!(o.len(), 1);
        assert_eq!(o.get(7).unwrap().kind, 5);
    }

    #[test]
    fn an_archive_without_an_id_is_stepped_over() {
        let mi = [pb::int(1, 5), pb::int(3, 3)].concat();
        let info = pb::bytes(2, &mi);
        let stream = [pb::varint(info.len() as u64), info, b"abc".to_vec(), object(9, 4, b"")].concat();
        let o = objects(&[iwa(&stream, 1000)]);
        assert_eq!(o.len(), 1);
        assert_eq!(o.get(9).unwrap().kind, 4);
    }

    #[test]
    fn too_many_objects_is_too_big() {
        let mut o = Objects::new(MAX_UNPACKED);
        let stream: Vec<u8> = (0..MAX_OBJECTS as u64 + 1).flat_map(|id| object(id, 5, b"")).collect();
        assert_eq!(o.add_stream(stream), Err(TooBig));
    }
}
