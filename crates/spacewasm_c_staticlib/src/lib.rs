//! # spacewasm_c_staticlib
//!
//! Builds `libspacewasm_c_api.a`, the standalone C library for the
//! [`spacewasm`] interpreter. It re-exports every `spacewasm_*` entry point
//! from [`spacewasm_c_api`] and adds what a C program cannot provide itself:
//!
//! - a `#[panic_handler]` that delegates to the C-defined `spacewasm_panic`,
//! - the process-wide heap allocator, backed by C callbacks registered with
//!   `spacewasm_set_global_allocator`.
//!
//! A Rust project that has its own panic handler and allocator depends on
//! `spacewasm_c_api` instead, which is only an `rlib`.
#![no_std]
#![allow(non_camel_case_types)]
// Flight code must not format errors on panic; see `clippy.toml`. Test
// code is exempt.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

pub use c_api::*;

mod config;
pub mod global_alloc;

#[cfg(not(test))]
mod panic;

pub use global_alloc::{
    spacewasm_global_alloc_fn_t, spacewasm_global_dealloc_fn_t, spacewasm_set_global_allocator,
};
