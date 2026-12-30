# c_example

A test runner that checks the SpaceWasm C API works end-to-end from real C code.
It is not a library.

## What it does

1. Builds the `spacewasm_c_staticlib` crate into `libspacewasm_c_api.a`.
2. Compiles the C programs in [`examples/`](examples) against the committed
   headers and that archive.
3. Runs them. The test is skipped if no C compiler is found.

The crate deliberately does not depend on `spacewasm_c_staticlib` as a Rust
dependency. The staticlib is `no_std` and defines its own `#[panic_handler]`,
which can't be linked into a `std` crate. It is built with `cargo` and used only
as a C library.

## Examples

- [`ctest.c`](examples/ctest.c): minimal example. Loads a small module and calls
  `add(20, 22)`. Start here to see how to use the API.
- [`ctest_suite.c`](examples/ctest_suite.c): the full ABI suite. It covers
  modules, streaming, host functions, error paths, statistics, and leak checks.

Both programs supply the hooks the library expects from C: a `spacewasm_panic`
handler and a `libc`-backed heap allocator registered with
`spacewasm_set_global_allocator`. A flight build would supply its own
deterministic versions of these.

## Running

```sh
cargo test -p c_example
```

The driver is [`tests/c_abi.rs`](tests/c_abi.rs).

## Related

- [`spacewasm_c_api`](../spacewasm_c_api): the `spacewasm_*` C entry points
  and [`spacewasm.h`](../spacewasm_c_api/include/spacewasm.h).
- [`spacewasm_c_api/staticlib`](../spacewasm_c_api/staticlib): the staticlib
  wrapper (global allocator, panic handler) and
  [`spacewasm_staticlib.h`](../spacewasm_c_api/staticlib/include/spacewasm_staticlib.h).
  Configuration options and header regeneration are documented there.
