//! Raw Snappy blocks, the compression inside every Keynote `.iwa` chunk. Written here (about 60 lines) rather than
//! taken from a crate, following Google's public format description: a varint with the size it unpacks to, then
//! literals and back-copies. The input is untrusted, so the claimed size is checked before anything is allocated,
//! every read is bounds-checked and a bad block is `None`, never a panic.

/// Unpacks one raw Snappy block. `None` when it is malformed, or when it says it unpacks to more than `max` bytes
/// (the claim is read first, so a lying header allocates nothing).
pub(super) fn decompress(input: &[u8], max: usize) -> Option<Vec<u8>> {
    let (len, mut i) = size(input)?;
    if len > max {
        return None;
    }
    let mut out = Vec::with_capacity(len);
    while i < input.len() {
        let tag = input[i];
        i += 1;
        match tag & 3 {
            0 => {
                let (n, next) = literal_len(input, i, tag)?;
                let bytes = input.get(next..next.checked_add(n)?)?;
                if out.len() + n > len {
                    return None;
                }
                out.extend_from_slice(bytes);
                i = next + n;
            }
            kind => {
                let (n, offset, next) = copy(input, i, tag, kind)?;
                i = next;
                if offset == 0 || offset > out.len() || out.len() + n > len {
                    return None;
                }
                // A copy may overlap what it writes (offset < length repeats a pattern), so go byte by byte.
                let start = out.len() - offset;
                for k in 0..n {
                    let b = out[start + k];
                    out.push(b);
                }
            }
        }
    }
    (out.len() == len).then_some(out)
}

/// The size a block unpacks to (a varint of at most 5 bytes, as it fits in 32 bits) and where the elements start.
pub(super) fn size(input: &[u8]) -> Option<(usize, usize)> {
    let mut v: u64 = 0;
    for (i, &b) in input.iter().enumerate().take(5) {
        v |= u64::from(b & 0x7f) << (7 * i);
        if b < 0x80 {
            return (v <= u64::from(u32::MAX)).then_some((v as usize, i + 1));
        }
    }
    None
}

/// A literal's length and where its bytes start: short ones are in the tag, longer ones in 1-4 bytes after it.
fn literal_len(input: &[u8], i: usize, tag: u8) -> Option<(usize, usize)> {
    let n = usize::from(tag >> 2);
    if n < 60 {
        return Some((n + 1, i));
    }
    let extra = n - 59;
    let bytes = input.get(i..i + extra)?;
    let v = bytes.iter().rev().fold(0usize, |acc, &b| (acc << 8) | usize::from(b));
    Some((v.checked_add(1)?, i + extra))
}

/// A back-copy's length, offset and where the next element starts (kinds 1, 2 and 3 of the format).
fn copy(input: &[u8], i: usize, tag: u8, kind: u8) -> Option<(usize, usize, usize)> {
    match kind {
        1 => {
            let b = *input.get(i)?;
            Some((usize::from((tag >> 2) & 7) + 4, (usize::from(tag >> 5) << 8) | usize::from(b), i + 1))
        }
        2 => {
            let b = input.get(i..i + 2)?;
            Some((usize::from(tag >> 2) + 1, usize::from(u16::from_le_bytes([b[0], b[1]])), i + 2))
        }
        _ => {
            let b = input.get(i..i + 4)?;
            let offset = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
            Some((usize::from(tag >> 2) + 1, usize::try_from(offset).ok()?, i + 4))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAX: usize = 1 << 20;

    #[test]
    fn a_literal_comes_back_as_it_was() {
        // Size 5, then a literal tag for 5 bytes ((5-1) << 2).
        let block = [5, 4 << 2, b'h', b'e', b'l', b'l', b'o'];
        assert_eq!(decompress(&block, MAX).unwrap(), b"hello");
    }

    #[test]
    fn an_empty_block_is_empty() {
        assert_eq!(decompress(&[0], MAX).unwrap(), b"");
    }

    #[test]
    fn a_long_literal_reads_its_length_from_the_next_bytes() {
        // 100 bytes: tag 60 << 2 says one length byte follows, holding 100 - 1.
        let mut block = vec![100, 60 << 2, 99];
        block.extend(std::iter::repeat_n(b'x', 100));
        assert_eq!(decompress(&block, MAX).unwrap(), vec![b'x'; 100]);
        // Two length bytes (61 << 2), little-endian: 300 - 1 = 0x012b.
        let mut block = vec![0xac, 0x02, 61 << 2, 0x2b, 0x01];
        block.extend(std::iter::repeat_n(b'y', 300));
        assert_eq!(decompress(&block, MAX).unwrap(), vec![b'y'; 300]);
    }

    #[test]
    fn a_one_byte_offset_copy_repeats_earlier_bytes() {
        // "abcd" then copy 4 from offset 4: tag = ((4-4) << 2) | 1, offset byte 4.
        let block = [8, 3 << 2, b'a', b'b', b'c', b'd', 0b0000_0001, 4];
        assert_eq!(decompress(&block, MAX).unwrap(), b"abcdabcd");
    }

    #[test]
    fn an_overlapping_copy_repeats_a_pattern() {
        // "ab" then copy 6 from offset 2 (offset < length): "abababab".
        let block = [8, 1 << 2, b'a', b'b', ((6 - 4) << 2) | 1, 2];
        assert_eq!(decompress(&block, MAX).unwrap(), b"abababab");
        // A run of one byte: offset 1.
        let block = [10, 0, b'z', ((9 - 1) << 2) | 2, 1, 0];
        assert_eq!(decompress(&block, MAX).unwrap(), vec![b'z'; 10]);
    }

    #[test]
    fn two_and_four_byte_offsets_work() {
        let block = [6, 2 << 2, b'x', b'y', b'z', (2 << 2) | 2, 3, 0];
        assert_eq!(decompress(&block, MAX).unwrap(), b"xyzxyz");
        let block = [6, 2 << 2, b'x', b'y', b'z', (2 << 2) | 3, 3, 0, 0, 0];
        assert_eq!(decompress(&block, MAX).unwrap(), b"xyzxyz");
    }

    #[test]
    fn bad_blocks_are_none() {
        // Nothing at all, and a size varint that never ends.
        assert_eq!(decompress(&[], MAX), None);
        assert_eq!(decompress(&[0x80, 0x80, 0x80, 0x80, 0x80, 0x01], MAX), None);
        // A literal running past the end.
        assert_eq!(decompress(&[5, 4 << 2, b'h', b'i'], MAX), None);
        // A copy before anything was written, and one with offset 0.
        assert_eq!(decompress(&[4, 1, 1], MAX), None);
        assert_eq!(decompress(&[5, 0, b'a', 1, 0], MAX), None);
        // An offset further back than the output.
        assert_eq!(decompress(&[6, 0, b'a', 1, 2], MAX), None);
        // More output than the size said, and less.
        assert_eq!(decompress(&[1, 1 << 2, b'a', b'b'], MAX), None);
        assert_eq!(decompress(&[3, 0, b'a'], MAX), None);
        // A copy tag cut short.
        assert_eq!(decompress(&[4, 0, b'a', 2, 1], MAX), None);
        assert_eq!(decompress(&[4, 0, b'a', 3, 1, 0, 0], MAX), None);
    }

    #[test]
    fn a_huge_claimed_size_is_refused_before_allocating() {
        // Claims 4 GiB - 1: refused on the header alone.
        assert_eq!(decompress(&[0xff, 0xff, 0xff, 0xff, 0x0f, 0], MAX), None);
        // Just over the limit given.
        assert_eq!(decompress(&[11, 10 << 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 10), None);
        // A literal whose 4-byte length is huge does not overflow.
        assert_eq!(decompress(&[4, 63 << 2, 0xff, 0xff, 0xff, 0xff], MAX), None);
    }
}
