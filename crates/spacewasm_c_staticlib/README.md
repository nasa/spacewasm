# spacewasm_c_staticlib

Builds `libspacewasm_c_api.a`, the [`spacewasm_c_api`](../spacewasm_c_api) C library.
Programs that link it define `spacewasm_panic` and register a heap with
`spacewasm_set_global_allocator`. Both are declared in
[`include/spacewasm_staticlib.h`](include/spacewasm_staticlib.h).

## Building

```cmake
add_subdirectory(spacewasm/crates/spacewasm_c_staticlib)
target_link_libraries(your_target PRIVATE spacewasm)
```

Set `SPACEWASM_TARGET` to a Rust target triple to cross-compile. Heap limits
are in [`config.rs`](config.rs); point `SPACEWASM_CONFIG` at a copy to change
them.
