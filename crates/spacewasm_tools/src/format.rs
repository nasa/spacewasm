//! The symbol file: a module as linked, debug info and all, followed by two custom
//! sections.
//!
//! * `spacewasm.module`: the exact module that flies.
//! * `spacewasm.offsets`: a source map from each byte of that module's code to the
//!   linked code byte it was optimised from, both counted from their code section's
//!   contents. Absent when nothing was optimised, since then the code is the same bytes.
//!
//! So a module whose sections around its code change still resolves, once
//! [`Symbols::with_module`] has embedded it.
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
use wasm_encoder::{CustomSection, Encode, Section};
use wasmparser::{Parser, Payload};

pub const MODULE_SECTION: &str = "spacewasm.module";
pub const OFFSETS_SECTION: &str = "spacewasm.offsets";

/// One symbol file, ready to resolve offsets into the module it describes.
pub struct Symbols {
    /// The exact bytes uplinked.
    module: Vec<u8>,
    /// Where `module`'s code section contents start.
    module_code: Option<u64>,
    /// `None` when nothing was optimised, so code offsets in both modules agree.
    offsets: Option<Offsets>,
    source: Source,
}

impl Symbols {
    pub fn read(path: &Path) -> Result<Symbols> {
        let bytes = std::fs::read(path)?;
        Symbols::parse(&bytes)
    }

    pub fn parse(bytes: &[u8]) -> Result<Symbols> {
        let mut module = None;
        let mut offsets = None;
        let mut dwarf: HashMap<String, Rc<[u8]>> = HashMap::new();

        for payload in Parser::new(0).parse_all(bytes) {
            let payload = payload
                .map_err(|err| Error::Format(format!("not a readable Wasm module: {err}")))?;
            if let Payload::CustomSection(section) = payload {
                match section.name() {
                    MODULE_SECTION => module = Some(section.data().to_vec()),
                    OFFSETS_SECTION => offsets = Some(Offsets::parse(section.data())?),
                    name if name.starts_with(".debug_") => {
                        dwarf.insert(name.to_string(), Rc::from(section.data()));
                    }
                    _ => {}
                }
            }
        }

        let module = module.ok_or_else(|| {
            Error::Format(format!(
                "it has no `{MODULE_SECTION}` section, so it was not written by \
                 `spacewasm split` or `spacewasm link`"
            ))
        })?;
        if dwarf.get(".debug_info").is_none_or(|info| info.is_empty()) {
            return Err(Error::NoDebugInfo);
        }

        Ok(Symbols {
            module_code: code(&module)?.map(|code| code.start as u64),
            module,
            offsets,
            source: Source::new(dwarf)?,
        })
    }

    /// Whether `uplinked` is the module these symbols describe.
    pub fn describes(&self, uplinked: &[u8]) -> bool {
        self.module == uplinked
    }

    /// The module that flies, as embedded in the symbol file.
    pub fn module(&self) -> &[u8] {
        &self.module
    }

    /// The inline chain at `offset`, innermost first. `offset` is a byte offset into the
    /// uplinked module, from its first byte.
    pub fn frames(&self, offset: u64) -> Result<Vec<Frame>> {
        if offset >= self.module.len() as u64 {
            return Err(Error::Position(format!(
                "offset {offset:#x} is past the end of the {}-byte module",
                self.module.len()
            )));
        }
        let in_code = self
            .module_code
            .and_then(|code| offset.checked_sub(code))
            .ok_or_else(|| {
                Error::Position(format!(
                    "offset {offset:#x} comes before the module's code section"
                ))
            })?;
        // DWARF addresses count from the linked module's code section, as the map does.
        let address = match &self.offsets {
            Some(offsets) => offsets.linked(in_code).ok_or_else(|| {
                Error::Position(format!("offset {offset:#x} is not in the module's code"))
            })?,
            None => in_code,
        };
        self.source.frames(address)
    }

    /// `symbols`, a symbol file, describing `module` instead of the module it embeds.
    ///
    /// For a module rewritten after the split, e.g. given a header: any section may
    /// change but the code, which must be the same bytes, since that is all the offsets
    /// and the debug info describe.
    pub fn with_module(symbols: &[u8], module: &[u8]) -> Result<Vec<u8>> {
        let old = Symbols::parse(symbols)?;
        if code_bytes(&old.module)? != code_bytes(module)? {
            return Err(Error::Format(
                "the module's code is not the code these symbols describe".into(),
            ));
        }
        let mut out = symbols
            .get(..8)
            .ok_or_else(|| Error::Format("shorter than the Wasm header".into()))?
            .to_vec();
        for payload in Parser::new(0).parse_all(symbols) {
            let payload = payload
                .map_err(|err| Error::Format(format!("not a readable Wasm module: {err}")))?;
            if let Payload::CustomSection(section) = &payload {
                if section.name() == MODULE_SECTION {
                    continue;
                }
            }
            if let Some((id, range)) = payload.as_section() {
                let body = &symbols[range.start as usize..range.end as usize];
                out.push(id);
                body.len().encode(&mut out);
                out.extend_from_slice(body);
            }
        }
        append(&mut out, MODULE_SECTION, module);
        Ok(out)
    }
}

/// The range of `module`'s code section contents, if it has one.
pub(crate) fn code(module: &[u8]) -> Result<Option<Range<usize>>> {
    for payload in Parser::new(0).parse_all(module) {
        match payload {
            Ok(Payload::CodeSectionStart { range, .. }) => {
                return Ok(Some(range.start as usize..range.end as usize));
            }
            Ok(_) => {}
            Err(err) => return Err(Error::Format(format!("not a readable Wasm module: {err}"))),
        }
    }
    Ok(None)
}

fn code_bytes(module: &[u8]) -> Result<&[u8]> {
    Ok(code(module)?.map_or(&[][..], |range| &module[range]))
}

pub(crate) fn append(out: &mut Vec<u8>, name: &str, data: &[u8]) {
    CustomSection {
        name: name.into(),
        data: data.into(),
    }
    .append_to(out);
}
