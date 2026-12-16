//! Bridge from spacewasm's Rust host-function closures to C callbacks.

use core::ffi::c_void;
use core::ops::ControlFlow;

use spacewasm::{Engine, HostFunctionBreak, HostFunctionResult, ModuleRef, Store, Value};

use crate::{capi::SpacewasmMemory, value::spacewasm_value_t};

/// Maximum number of parameters marshalled for a single host call; larger
/// arities trap.
const MAX_HOST_PARAMS: usize = 32;

/// Opaque handle passed to C host callbacks, wrapping a borrowed core
/// [`Engine`]. Valid only for the duration of the call.
pub struct SpacewasmStore;

impl SpacewasmStore {
    /// Re-derive the borrowed store from an opaque store pointer.
    ///
    /// # Safety
    /// `ptr` must be a store pointer from the trampoline for an in-progress call.
    pub(crate) unsafe fn store<'a>(ptr: *const SpacewasmStore) -> Option<&'a Store> {
        if ptr.is_null() {
            None
        } else {
            Some(unsafe { &*(ptr as *const Store) })
        }
    }
}

/// Callback signature for a host function implemented in C.
pub type spacewasm_host_fn_t = Option<
    unsafe extern "C" fn(
        memory: *mut SpacewasmMemory,
        userdata: *mut c_void,
        params: *const spacewasm_value_t,
        n_params: usize,
        out_result: *mut spacewasm_value_t,
    ) -> spacewasm_hostcall_result_t,
>;

/// Result of a C host function call.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum spacewasm_hostcall_result_t {
    /// Continue, do not return a value
    SPACEWASM_CONTINUE_NONE = 0,
    /// Continue; populate `out_result` if the function has a result type.
    SPACEWASM_CONTINUE_SOME = 1,
    /// Trap the interpreter.
    SPACEWASM_TRAP = 2,
    /// Pause the interpreter. [`spacewasm_run`](crate::capi::spacewasm_run)
    /// returns `SPACEWASM_RUN_PAUSE` until resumed.
    SPACEWASM_PAUSE = 3,
}

/// A C function pointer plus its (embedder-owned) user data, stored inside the
/// boxed Rust closure that [`spacewasm::HostFunction`] expects.
pub(crate) struct CHostFunction {
    f: unsafe extern "C" fn(
        *mut SpacewasmMemory,
        *mut c_void,
        *const spacewasm_value_t,
        usize,
        *mut spacewasm_value_t,
    ) -> spacewasm_hostcall_result_t,
    userdata: *mut c_void,
}

impl CHostFunction {
    pub(crate) fn new(
        f: unsafe extern "C" fn(
            *mut SpacewasmMemory,
            *mut c_void,
            *const spacewasm_value_t,
            usize,
            *mut spacewasm_value_t,
        ) -> spacewasm_hostcall_result_t,
        userdata: *mut c_void,
    ) -> CHostFunction {
        CHostFunction { f, userdata }
    }

    /// Invoke the C callback for a guest→host call: marshal the arguments,
    /// expose the store as an opaque handle, and translate the result
    /// back into spacewasm's `ControlFlow` outcome.
    pub(crate) fn call(&self, state: &mut Engine, args: &[Value]) -> HostFunctionResult {
        if args.len() > MAX_HOST_PARAMS {
            return ControlFlow::Break(HostFunctionBreak::Trap);
        }

        // Marshal parameters into a fixed C-layout buffer.
        let mut params: [spacewasm_value_t; MAX_HOST_PARAMS] = [spacewasm_value_t {
            tag: crate::value::spacewasm_valtype_t::SPACEWASM_I32,
            u: crate::value::spacewasm_value_payload_t { i32_: 0 },
        }; MAX_HOST_PARAMS];
        for (i, v) in args.iter().enumerate() {
            params[i] = spacewasm_value_t::from_value(*v);
        }

        let mut out_result = spacewasm_value_t {
            tag: crate::value::spacewasm_valtype_t::SPACEWASM_I32,
            u: crate::value::spacewasm_value_payload_t { i32_: 0 },
        };

        // Expose the borrowed store as an opaque pointer. The callback
        // may only use it for the duration of this call.
        let mut memory = SpacewasmMemory::new(
            &mut state.store as *mut Store as *mut SpacewasmStore,
            state.module.0 as u32
        );
        // SAFETY: `f` is a valid C function pointer supplied at registration.
        let outcome = unsafe {
            (self.f)(
                &mut memory as *mut SpacewasmMemory,
                self.userdata,
                params.as_ptr(),
                args.len(),
                &mut out_result,
            )
        };

        match outcome {
            spacewasm_hostcall_result_t::SPACEWASM_CONTINUE_NONE => ControlFlow::Continue(None),
            spacewasm_hostcall_result_t::SPACEWASM_CONTINUE_SOME => {
                match out_result.try_to_value() {
                    Some(v) => ControlFlow::Continue(Some(v)),
                    None => panic!("invalid out_result type"),
                }
            }
            spacewasm_hostcall_result_t::SPACEWASM_TRAP => {
                ControlFlow::Break(HostFunctionBreak::Trap)
            }
            spacewasm_hostcall_result_t::SPACEWASM_PAUSE => {
                ControlFlow::Break(HostFunctionBreak::Pause)
            }
        }
    }
}

/// Read guest linear memory into a destination buffer. Returns a status code.
/// 
/// # Safety
/// `memory` must be a live memory handle; `src` must be valid for `len` bytes.
pub unsafe fn mem_read(
    store: &Store,
    module: ModuleRef,
    addr: u32,
    dst: *mut u8,
    len: usize,
) -> crate::status::spacewasm_status_t {
    if dst.is_null() && len != 0 {
        return crate::status::SPACEWASM_ERR_NULL_ARG;
    }
    match store.get_memory(module).load(addr as usize, len) {
        Ok(src) => {
            // SAFETY: caller guarantees dst is valid for len bytes; src is a
            // valid slice of len bytes from guest memory.
            unsafe { core::ptr::copy_nonoverlapping(src.as_ptr(), dst, len) };
            crate::status::SPACEWASM_OK
        }
        Err(e) => crate::status::memory_status(e),
    }
}

/// Write a source buffer into guest linear memory. Returns a status code.
///
/// # Safety
/// `memory` must be a live memory handle; `src` must be valid for `len` bytes.
pub unsafe fn mem_write(
    store: &Store,
    module: ModuleRef,
    addr: u32,
    src: *const u8,
    len: usize,
) -> crate::status::spacewasm_status_t {
    if src.is_null() && len != 0 {
        return crate::status::SPACEWASM_ERR_NULL_ARG;
    }
    // SAFETY: caller guarantees src is valid for len bytes.
    let data = unsafe { core::slice::from_raw_parts(src, len) };
    match store.get_memory(module).store(addr as usize, data) {
        Ok(()) => crate::status::SPACEWASM_OK,
        Err(e) => crate::status::memory_status(e),
    }
}

/// Report the size of guest linear memory in pages, from within a host callback.
///
/// # Safety
/// `memory` must be a live memory handle; `out_pages` must be a valid pointer.
pub unsafe fn mem_size(
    store: &Store,
    module: ModuleRef,
    out_pages: *mut u32,
) -> crate::status::spacewasm_status_t {
    if out_pages.is_null() {
        return crate::status::SPACEWASM_ERR_NULL_ARG;
    }
    // SAFETY: out_pages is non-null and valid per the contract.
    let memory_pages = store.get_memory(module).size();
    unsafe { *out_pages = memory_pages };
    crate::status::SPACEWASM_OK
}
