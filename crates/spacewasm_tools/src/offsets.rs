//! Uplinked code offset to linked code offset, both counted from their module's code
//! section contents.
//!
//! Read once from `wasm-opt`'s source map ([`Offsets::from_source_map`]), then stored as
//! the `spacewasm.offsets` section: a LEB128 `u32` count, then per entry the LEB128 `u32`
//! increase in uplinked offset and the signed LEB128 `i64` change in linked offset, from
//! the entry before (from `(0, 0)` for the first).
//!
//! `split` feeds `wasm-opt` an identity map where line N is byte N of the linked module,
//! so the "original line" of each output segment is a linked offset. Only one line is
//! ever generated, and `sources`/`names`/columns carry nothing.

use crate::error::{Error, Result};
use crate::format::OFFSETS_SECTION;
use serde::Deserialize;
use wasm_encoder::Encode;
use wasmparser::BinaryReader;

#[derive(Deserialize)]
struct SourceMap {
    version: u32,
    mappings: String,
}

/// Sorted by uplinked offset. Instructions `wasm-opt` synthesised have no entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offsets(Vec<(u64, u64)>);

impl Offsets {
    /// `wasm-opt`'s source map, `json`, with `uplinked` and `linked` (each module's code
    /// start) taken off each side. Only code is ever mapped.
    pub fn from_source_map(json: &[u8], uplinked: u64, linked: u64) -> Result<Offsets> {
        let map: SourceMap = serde_json::from_slice(json)
            .map_err(|err| bad(format!("`wasm-opt` wrote no source map: {err}")))?;
        if map.version != 3 {
            return Err(bad(format!(
                "`wasm-opt` wrote source map version {}, not 3",
                map.version
            )));
        }
        let mappings = map.mappings;
        if mappings.contains(';') {
            return Err(bad(
                "`wasm-opt`'s source map has more than one generated line; a module is one".into(),
            ));
        }

        let mut entries = Vec::new();
        let (mut generated, mut original) = (0i64, 0i64);
        for segment in mappings.split(',').filter(|s| !s.is_empty()) {
            let fields = vlq(segment)?;
            generated += fields[0];
            // A one-field segment marks bytes with no origin: synthesised by `wasm-opt`.
            if let [_, _, line, ..] = fields[..] {
                original += line;
                entries.push((in_code(generated, uplinked)?, in_code(original, linked)?));
            }
        }
        entries.sort_unstable();
        Ok(Offsets(entries))
    }

    /// The `spacewasm.offsets` section's contents.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.0.len().encode(&mut out);
        let (mut uplinked, mut linked) = (0u64, 0u64);
        for &(at, from) in &self.0 {
            (at - uplinked).encode(&mut out);
            (from as i64 - linked as i64).encode(&mut out);
            (uplinked, linked) = (at, from);
        }
        out
    }

    /// [`Offsets::encode`], read back.
    pub fn decode(bytes: &[u8]) -> Result<Offsets> {
        let damaged = |err: wasmparser::BinaryReaderError| {
            bad(format!("`{OFFSETS_SECTION}` is damaged: {err}"))
        };
        let mut reader = BinaryReader::new(bytes, 0);
        let count = reader.read_var_u32().map_err(damaged)?;
        // Each entry takes at least two bytes, so a larger count is damage, not a size.
        if count as usize > bytes.len() / 2 {
            return Err(bad(format!(
                "`{OFFSETS_SECTION}` is damaged: {count} entries"
            )));
        }
        let mut entries = Vec::with_capacity(count as usize);
        let (mut uplinked, mut linked) = (0u64, 0i64);
        for _ in 0..count {
            uplinked += reader.read_var_u64().map_err(damaged)?;
            linked += reader.read_var_i64().map_err(damaged)?;
            entries.push((uplinked, offset(linked)?));
        }
        if !reader.eof() {
            return Err(bad(format!(
                "`{OFFSETS_SECTION}` has bytes past its last entry"
            )));
        }
        Ok(Offsets(entries))
    }

    /// The linked offset `uplinked` came from. Synthesised instructions take the nearest
    /// mapped one before them, which is the source they were optimised out of.
    pub fn linked(&self, uplinked: u64) -> Option<u64> {
        let index = self.0.partition_point(|&(at, _)| at <= uplinked);
        index.checked_sub(1).map(|i| self.0[i].1)
    }
}

fn offset(value: i64) -> Result<u64> {
    u64::try_from(value).map_err(|_| bad(format!("`{OFFSETS_SECTION}` maps to a negative offset")))
}

/// `absolute`, a byte of a module, as an offset into its code that starts at `code`.
fn in_code(absolute: i64, code: u64) -> Result<u64> {
    u64::try_from(absolute)
        .ok()
        .and_then(|absolute| absolute.checked_sub(code))
        .ok_or_else(|| {
            bad(format!(
                "`wasm-opt` mapped byte {absolute:#x}, before the code"
            ))
        })
}

fn bad(why: String) -> Error {
    Error::Format(why)
}

/// One segment's base64 VLQ fields.
fn vlq(segment: &str) -> Result<Vec<i64>> {
    let mut fields = Vec::new();
    let (mut value, mut shift) = (0i64, 0u32);
    for c in segment.bytes() {
        let digit = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => {
                return Err(bad(format!(
                    "`wasm-opt`'s source map has `{}` in a mapping",
                    c as char
                )));
            }
        } as i64;
        if shift > 60 {
            return Err(bad(
                "`wasm-opt`'s source map has a field too large to be an offset".into(),
            ));
        }
        value |= (digit & 31) << shift;
        shift += 5;
        if digit & 32 == 0 {
            fields.push(if value & 1 == 1 {
                -(value >> 1)
            } else {
                value >> 1
            });
            (value, shift) = (0, 0);
        }
    }
    if shift != 0 {
        return Err(bad("`wasm-opt`'s source map ends mid-field".into()));
    }
    Ok(fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(mappings: &str) -> Vec<u8> {
        format!(r#"{{"version":3,"sources":["linked"],"names":[],"mappings":"{mappings}"}}"#)
            .into_bytes()
    }

    #[test]
    fn decodes_vlq() {
        assert_eq!(vlq("AAAA").unwrap(), [0, 0, 0, 0]);
        assert_eq!(vlq("CACA").unwrap(), [1, 0, 1, 0]);
        assert_eq!(vlq("D").unwrap(), [-1]);
        // 16 needs a continuation digit.
        assert_eq!(vlq("gB").unwrap(), [16]);
        assert!(vlq("g").is_err(), "a dangling continuation must not decode");
    }

    #[test]
    fn deltas_accumulate() {
        // 0x10 -> 0x20, then +2 -> +3, then a synthesised byte, then +1 -> +1.
        let offsets = Offsets::from_source_map(&map("gBAgCA,EAGA,C,CACA"), 0, 0).unwrap();
        assert_eq!(offsets.0, [(0x10, 0x20), (0x12, 0x23), (0x14, 0x24)]);
    }

    #[test]
    fn synthesised_takes_preceding() {
        let offsets = Offsets::from_source_map(&map("gBAgCA,EAGA,C,CACA"), 0, 0).unwrap();
        assert_eq!(
            offsets.linked(0x0f),
            None,
            "nothing maps before the first entry"
        );
        assert_eq!(offsets.linked(0x10), Some(0x20));
        assert_eq!(
            offsets.linked(0x13),
            Some(0x23),
            "the unmapped byte at 0x13"
        );
        assert_eq!(offsets.linked(0x99), Some(0x24));
    }

    #[test]
    fn counts_from_each_code_section() {
        let offsets = Offsets::from_source_map(&map("gBAgCA,EAGA"), 0x08, 0x18).unwrap();
        assert_eq!(offsets.0, [(0x08, 0x08), (0x0a, 0x0b)]);
        assert!(
            Offsets::from_source_map(&map("gBAgCA"), 0x11, 0).is_err(),
            "a mapped byte before the code"
        );
    }

    #[test]
    fn encoding_round_trips() {
        // The linked side moving backwards, as optimised code often does.
        let offsets = Offsets(vec![(0, 5), (3, 2), (200, 1000), (201, 0)]);
        assert_eq!(Offsets::decode(&offsets.encode()).unwrap(), offsets);
        assert_eq!(Offsets::decode(&Offsets(vec![]).encode()).unwrap().0, []);
    }

    #[test]
    fn decoding_refuses_damage() {
        let mut encoded = Offsets(vec![(1, 1), (2, 2)]).encode();
        assert!(
            Offsets::decode(&encoded[..encoded.len() - 1]).is_err(),
            "truncated"
        );
        encoded.push(0);
        assert!(Offsets::decode(&encoded).is_err(), "trailing bytes");
        assert!(
            Offsets::decode(&[0xff, 0xff, 0xff, 0x0f]).is_err(),
            "huge count"
        );
        // A linked offset below zero.
        assert!(Offsets::decode(&[1, 0, 0x7f]).is_err());
    }

    #[test]
    fn rejects_other_maps() {
        assert!(Offsets::from_source_map(b"not json", 0, 0).is_err());
        assert!(Offsets::from_source_map(&map("AAAA;AAAA"), 0, 0).is_err());
        let v2 = br#"{"version":2,"mappings":""}"#;
        assert!(Offsets::from_source_map(v2, 0, 0).is_err());
    }
}
