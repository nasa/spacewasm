//! # spacewasm_c_api
//!
//! C-ABI support layer for the [`spacewasm`] interpreter.
#![no_std]
#![allow(non_camel_case_types)]
// Flight code must not format errors on panic; see `clippy.toml`. Test
// code is exempt.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

pub mod alloc;
pub mod capi;
pub mod host;
pub mod status;
pub mod stream;
pub mod value;

#[cfg(test)]
mod tests;

// Re-exports for C callers and downstream Rust consumers.
pub use alloc::{CAllocator, spacewasm_alloc_fn_t, spacewasm_dealloc_fn_t, spacewasm_realloc_fn_t};
pub use capi::{
    CEngine, spacewasm_compiler_options_t, spacewasm_control_frame_t, spacewasm_decoder_stack_t,
    spacewasm_operand_t,
};
pub use host::{SpacewasmCaller, spacewasm_host_fn_t, spacewasm_hostcall_result_t};
pub use status::{spacewasm_run_status_t, spacewasm_status_t, spacewasm_trap_t};
pub use stream::{spacewasm_read_fn_t, spacewasm_read_result_t};
pub use value::{spacewasm_valtype_t, spacewasm_value_t};
