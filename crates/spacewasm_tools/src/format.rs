//! The symbol file: a module as linked, debug info and all, followed by custom sections.
//!
//! * `spacewasm.code`: the 64-bit FNV-1a hash of the code section contents of the module
//!   that flies, little-endian.
//!   Only its code decides what an offset resolves to, so any other section of that
//!   module may change after the split, e.g. to put a header first, and these symbols
//!   still describe it.
//! * `spacewasm.offsets`: from each code byte of that module to the linked code byte it
//!   was optimised from, as [`Offsets::encode`] writes it. Absent when nothing was
//!   optimised, since then the code is the same bytes.
//!
//! Being a Wasm module itself, a symbol file opens in `wasm-tools`, `llvm-dwarfdump` and
//! `llvm-symbolizer` as it is: their addresses are linked addresses.

use crate::error::{Error, Result};
use crate::offsets::Offsets;
use crate::source::{Frame, Source};
use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;
use std::rc::Rc;
use wasmparser::{Parser, Payload};

pub const CODE_SECTION: &str = "spacewasm.code";
pub const OFFSETS_SECTION: &str = "spacewasm.offsets";

/// A symbol file, read against the module it describes.
pub struct Symbols {
    /// Where the uplinked module's code section contents start, and its length.
    code: Range<u64>,
    module_len: u64,
    /// `None` when nothing was optimised, so code offsets in both modules agree.
    offsets: Option<Offsets>,
    source: Source,
}

impl Symbols {
    /// [`Symbols::parse`], from files.
    pub fn read(symbols: &Path, module: &Path) -> Result<Symbols> {
        Symbols::parse(&std::fs::read(symbols)?, &std::fs::read(module)?)
    }

    /// `symbols`, a symbol file, for `module`, the module that flew.
    /// [`Error::Mismatch`] when its code is not the code these symbols describe.
    pub fn parse(symbols: &[u8], module: &[u8]) -> Result<Symbols> {
        let mut hash = None;
        let mut offsets = None;
        let mut dwarf: HashMap<String, Rc<[u8]>> = HashMap::new();

        for payload in Parser::new(0).parse_all(symbols) {
            let payload = payload
                .map_err(|err| Error::Format(format!("not a readable Wasm module: {err}")))?;
            if let Payload::CustomSection(section) = payload {
                match section.name() {
                    CODE_SECTION => hash = Some(section.data().to_vec()),
                    OFFSETS_SECTION => offsets = Some(Offsets::decode(section.data())?),
                    name if name.starts_with(".debug_") => {
                        dwarf.insert(name.to_string(), Rc::from(section.data()));
                    }
                    _ => {}
                }
            }
        }

        let hash = hash.ok_or_else(|| {
            Error::Format(format!(
                "it has no `{CODE_SECTION}` section, so it was not written by \
                 `spacewasm split` or `spacewasm link`"
            ))
        })?;
        let code = code(module)?;
        if hash != code_hash(&module[code.clone()]) {
            return Err(Error::Mismatch);
        }
        if dwarf.get(".debug_info").is_none_or(|info| info.is_empty()) {
            return Err(Error::NoDebugInfo);
        }

        Ok(Symbols {
            code: code.start as u64..code.end as u64,
            module_len: module.len() as u64,
            offsets,
            source: Source::new(dwarf)?,
        })
    }

    /// The inline chain at `offset`, innermost first. `offset` is a byte offset into the
    /// uplinked module, from its first byte.
    pub fn frames(&self, offset: u64) -> Result<Vec<Frame>> {
        if offset >= self.module_len {
            return Err(Error::Position(format!(
                "offset {offset:#x} is past the end of the {}-byte module",
                self.module_len
            )));
        }
        if !self.code.contains(&offset) {
            return Err(Error::Position(format!(
                "offset {offset:#x} is not in the module's code"
            )));
        }
        let in_code = offset - self.code.start;
        // DWARF addresses count from the linked module's code section, as the map does.
        let address = match &self.offsets {
            Some(offsets) => offsets.linked(in_code).ok_or_else(|| {
                Error::Position(format!("offset {offset:#x} is not in the module's code"))
            })?,
            None => in_code,
        };
        self.source.frames(address)
    }
}

/// The range of `module`'s code section contents; empty for a module with none.
pub(crate) fn code(module: &[u8]) -> Result<Range<usize>> {
    for payload in Parser::new(0).parse_all(module) {
        match payload {
            Ok(Payload::CodeSectionStart { range, .. }) => {
                return Ok(range.start as usize..range.end as usize);
            }
            Ok(_) => {}
            Err(err) => return Err(Error::Format(format!("not a readable Wasm module: {err}"))),
        }
    }
    Ok(0..0)
}

/// FNV-1a: no dependency, and two builds sharing a hash by accident is not a real risk.
pub(crate) fn code_hash(code: &[u8]) -> [u8; 8] {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in code {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash.to_le_bytes()
}

#[cfg(test)]
mod tests {
    use super::code_hash;

    #[test]
    fn code_hash_is_fnv_1a() {
        assert_eq!(code_hash(b""), 0xcbf2_9ce4_8422_2325u64.to_le_bytes());
        assert_eq!(code_hash(b"a"), 0xaf63_dc4c_8601_ec8cu64.to_le_bytes());
        assert_eq!(code_hash(b"foobar"), 0x8594_4171_f739_67e8u64.to_le_bytes());
    }
}
