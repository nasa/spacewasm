//! `spacewasm backtrace`: PCs or module offsets, resolved to source.

use crate::Outcome;
use crate::args::BacktraceArgs;
use spacewasm_tools::{Resolved, Symbols, host_modules_for, ir_map, resolve_offsets, resolve_pcs};

pub fn run(args: &BacktraceArgs) -> Outcome {
    let module =
        std::fs::read(&args.module).map_err(|err| format!("{}: {err}", args.module.display()))?;
    let symbols =
        std::fs::read(&args.symbols).map_err(|err| format!("{}: {err}", args.symbols.display()))?;
    let symbols = Symbols::parse(&symbols, &module).map_err(|err| {
        format!(
            "{} with {}: {err}",
            args.symbols.display(),
            args.module.display()
        )
    })?;

    let resolved = match args.pc.is_empty() {
        true => resolve_offsets(&symbols, &args.offset)?,
        false => {
            let pcs = args
                .pc
                .iter()
                .map(|&pc| {
                    pc.checked_sub(args.base)
                        .ok_or_else(|| format!("PC {pc:#x} is below --base {:#x}", args.base))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let hosts = host_modules_for(&module)?;
            let map = ir_map(
                &module,
                args.compiler.options(),
                hosts,
                args.compiler.decoder_limits,
            )?;
            resolve_pcs(&symbols, &map, &pcs)?
        }
    };

    print!("{}", render(&resolved));
    Ok(resolved.iter().all(|entry| !entry.frames.is_empty()))
}

/// One block per entry; numbered when there is more than one, as a backtrace.
fn render(resolved: &[Resolved]) -> String {
    let mut out = String::new();
    let numbered = resolved.len() > 1;
    for (depth, entry) in resolved.iter().enumerate() {
        if numbered {
            out.push_str(&format!("#{depth} "));
        }
        match entry.pc {
            Some(pc) => out.push_str(&format!("pc {pc:#x}, offset {:#x}", entry.offset)),
            None => out.push_str(&format!("offset {:#x}", entry.offset)),
        }
        if entry.frames.is_empty() {
            out.push_str(": no source recorded\n");
            continue;
        }
        out.push_str(":\n");
        for frame in &entry.frames {
            out.push_str(&format!(
                "  {}\n",
                frame.function.as_deref().unwrap_or("??")
            ));
            if let Some(location) = &frame.location {
                out.push_str(&format!("      at {location}\n"));
            }
        }
    }
    out
}
