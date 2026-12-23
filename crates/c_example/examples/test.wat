(module
  (import "env" "add_one" (func $add_one (param i32) (result i32)))
  (import "env" "add_one_mem" (func $add_one_mem (param i32)))
  (memory (export "memory") 1)
  (func $run (export "run") (param i32) (result i32) (local $r i32)
    local.get 0 call $add_one local.set $r
    i32.const 0 local.get $r i32.store
    local.get $r)
  (func $run_mem (export "run_mem") (result i32)
    i32.const 0 call $add_one_mem
    i32.const 0 i32.load))