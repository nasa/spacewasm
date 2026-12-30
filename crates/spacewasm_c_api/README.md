# spacewasm_c_api

C bindings for the [`spacewasm`](../..) WebAssembly interpreter, declared in
[`include/spacewasm.h`](include/spacewasm.h).

## Usage

1. Declare host functions with `spacewasm_host_new`,
   `spacewasm_add_host_module` and `spacewasm_add_host_function`.
2. Create an engine with `spacewasm_new`.
3. Stream modules in with `spacewasm_load_module`.
4. Find an export with `spacewasm_find_export_func`, start it with
   `spacewasm_invoke`, and call `spacewasm_run` with a fuel budget until it
   finishes, traps or pauses.
5. Read the result with `spacewasm_get_result`, and free the engine with
   `spacewasm_destroy`.

See [`ctest.c`](../c_example/examples/ctest.c) for a minimal program, and
[`ctest_suite.c`](../c_example/examples/ctest_suite.c) for the rest of the API.

## Regenerating the header

```sh
cargo build -p spacewasm_c_api --features codegen
```
