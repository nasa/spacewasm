mod util;
use spacewasm::vec;
use util::{run_wast_test_file, spectest_host_module};

fn run(test_name: &str) {
    run_wast_test_file(test_name, || vec![spectest_host_module()]);
}

#[test]
fn imports0() {
    run("multi-memory/imports0");
}

#[test]
fn memory_size1() {
    run("multi-memory/memory_size1");
}

#[test]
fn memory_size0() {
    run("multi-memory/memory_size0");
}

#[test]
fn imports1() {
    run("multi-memory/imports1");
}

#[test]
fn linking0() {
    run("multi-memory/linking0");
}

#[test]
fn memory_copy0() {
    run("multi-memory/memory_copy0");
}

#[test]
fn address0() {
    run("multi-memory/address0");
}

#[test]
fn data0() {
    run("multi-memory/data0");
}

#[test]
fn align0() {
    run("multi-memory/align0");
}

#[test]
fn memory_init0() {
    run("multi-memory/memory_init0");
}

#[test]
fn load2() {
    run("multi-memory/load2");
}

#[test]
fn float_exprs0() {
    run("multi-memory/float_exprs0");
}

#[test]
fn float_exprs1() {
    run("multi-memory/float_exprs1");
}

#[test]
fn data1() {
    run("multi-memory/data1");
}

#[test]
fn memory_copy1() {
    run("multi-memory/memory_copy1");
}

#[test]
fn address1() {
    run("multi-memory/address1");
}

#[test]
fn linking1() {
    run("multi-memory/linking1");
}

#[test]
fn linking2() {
    run("multi-memory/linking2");
}

#[test]
fn float_memory0() {
    run("multi-memory/float_memory0");
}

#[test]
fn start0() {
    run("multi-memory/start0");
}

#[test]
fn load0() {
    run("multi-memory/load0");
}

#[test]
fn memory_trap0() {
    run("multi-memory/memory_trap0");
}

#[test]
fn imports4() {
    run("multi-memory/imports4");
}

#[test]
fn memory_trap1() {
    run("multi-memory/memory_trap1");
}

#[test]
fn load1() {
    run("multi-memory/load1");
}

#[test]
fn memory_fill0() {
    run("multi-memory/memory_fill0");
}

#[test]
fn linking3() {
    run("multi-memory/linking3");
}

#[test]
fn data_drop0() {
    run("multi-memory/data_drop0");
}

#[test]
fn store0() {
    run("multi-memory/store0");
}

#[test]
fn binary0() {
    run("multi-memory/binary0");
}

#[test]
fn memory_size3() {
    run("multi-memory/memory_size3");
}

#[test]
fn imports2() {
    run("multi-memory/imports2");
}

#[test]
fn traps0() {
    run("multi-memory/traps0");
}

#[test]
fn exports0() {
    run("multi-memory/exports0");
}

#[test]
fn imports3() {
    run("multi-memory/imports3");
}

#[test]
fn memory_size2() {
    run("multi-memory/memory_size2");
}

#[test]
fn store1() {
    run("multi-memory/store1");
}
