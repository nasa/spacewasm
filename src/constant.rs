use crate::{
    BaseVisitor, FuncIdx, GlobalIdx, LabelIdx, LocalIdx, MemArg, Module, Ref, ResultType, Store,
    TypeIdx, Value, WasmVisitor,
};

pub struct ConstantCompiler<'a> {
    store: &'a Store,
    module: &'a Module,
}

impl<'a> ConstantCompiler<'a> {
    pub fn new(store: &'a Store, module: &'a Module) -> Self {
        Self { store, module }
    }
}

macro_rules! invalid_constant_fn {
    // No additional parameters
    ($name:ident) => {
        fn $name(&self, state: &mut Self::State) -> Result<(), Self::Error> {
            let _ = state;
            Err(ConstantExprError::InvalidConstantInstruction)
        }
    };

    // With additional parameters
    ($name:ident, $($param:ident : $ty:ty),+) => {
        fn $name(&self, $($param: $ty),+, state: &mut Self::State) -> Result<(), Self::Error> {
            $(let _ = $param;)+
            let _ = state;
            Err(ConstantExprError::InvalidConstantInstruction)
        }
    };
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConstantExprError {
    InvalidConstantInstruction,
    AlreadyHasValue,
    NoValue,
    InvalidGlobal,
}

impl<'a> BaseVisitor for ConstantCompiler<'a> {
    type Error = ConstantExprError;
    type State = Option<Value>;

    // Control instructions
    invalid_constant_fn!(unreachable);
    invalid_constant_fn!(nop);

    // Control flow is not handled by the base visitor

    // Memory instructions - loads
    invalid_constant_fn!(i32_load, m: MemArg);
    invalid_constant_fn!(i64_load, m: MemArg);
    invalid_constant_fn!(f32_load, m: MemArg);
    invalid_constant_fn!(f64_load, m: MemArg);
    invalid_constant_fn!(i32_load8_s, m: MemArg);
    invalid_constant_fn!(i32_load8_u, m: MemArg);
    invalid_constant_fn!(i32_load16_s, m: MemArg);
    invalid_constant_fn!(i32_load16_u, m: MemArg);
    invalid_constant_fn!(i64_load8_s, m: MemArg);
    invalid_constant_fn!(i64_load8_u, m: MemArg);
    invalid_constant_fn!(i64_load16_s, m: MemArg);
    invalid_constant_fn!(i64_load16_u, m: MemArg);
    invalid_constant_fn!(i64_load32_s, m: MemArg);
    invalid_constant_fn!(i64_load32_u, m: MemArg);

    // Memory instructions - stores
    invalid_constant_fn!(i32_store, m: MemArg);
    invalid_constant_fn!(i64_store, m: MemArg);
    invalid_constant_fn!(f32_store, m: MemArg);
    invalid_constant_fn!(f64_store, m: MemArg);
    invalid_constant_fn!(i32_store8, m: MemArg);
    invalid_constant_fn!(i32_store16, m: MemArg);
    invalid_constant_fn!(i64_store8, m: MemArg);
    invalid_constant_fn!(i64_store16, m: MemArg);
    invalid_constant_fn!(i64_store32, m: MemArg);

    // Memory instructions - size/grow
    invalid_constant_fn!(memory_size, i: i32);
    invalid_constant_fn!(memory_grow, i: i32);

    // Numeric instructions - const
    fn i32_const(&self, n: i32, state: &mut Self::State) -> Result<(), Self::Error> {
        let before = state.replace(Value::I32(n));
        if before.is_some() {
            Err(ConstantExprError::AlreadyHasValue)
        } else {
            Ok(())
        }
    }
    fn i64_const(&self, n: i64, state: &mut Self::State) -> Result<(), Self::Error> {
        let before = state.replace(Value::I64(n));
        if before.is_some() {
            Err(ConstantExprError::AlreadyHasValue)
        } else {
            Ok(())
        }
    }
    fn f32_const(&self, z: f32, state: &mut Self::State) -> Result<(), Self::Error> {
        let before = state.replace(Value::F32(z));
        if before.is_some() {
            Err(ConstantExprError::AlreadyHasValue)
        } else {
            Ok(())
        }
    }
    fn f64_const(&self, z: f64, state: &mut Self::State) -> Result<(), Self::Error> {
        let before = state.replace(Value::F64(z));
        if before.is_some() {
            Err(ConstantExprError::AlreadyHasValue)
        } else {
            Ok(())
        }
    }

    // Numeric instructions - i32 test/rel
    invalid_constant_fn!(i32_eqz);
    invalid_constant_fn!(i32_eq);
    invalid_constant_fn!(i32_ne);
    invalid_constant_fn!(i32_lt_s);
    invalid_constant_fn!(i32_lt_u);
    invalid_constant_fn!(i32_gt_s);
    invalid_constant_fn!(i32_gt_u);
    invalid_constant_fn!(i32_le_s);
    invalid_constant_fn!(i32_le_u);
    invalid_constant_fn!(i32_ge_s);
    invalid_constant_fn!(i32_ge_u);

    // Numeric instructions - i64 test/rel
    invalid_constant_fn!(i64_eqz);
    invalid_constant_fn!(i64_eq);
    invalid_constant_fn!(i64_ne);
    invalid_constant_fn!(i64_lt_s);
    invalid_constant_fn!(i64_lt_u);
    invalid_constant_fn!(i64_gt_s);
    invalid_constant_fn!(i64_gt_u);
    invalid_constant_fn!(i64_le_s);
    invalid_constant_fn!(i64_le_u);
    invalid_constant_fn!(i64_ge_s);
    invalid_constant_fn!(i64_ge_u);

    // Numeric instructions - f32 rel
    invalid_constant_fn!(f32_eq);
    invalid_constant_fn!(f32_ne);
    invalid_constant_fn!(f32_lt);
    invalid_constant_fn!(f32_gt);
    invalid_constant_fn!(f32_le);
    invalid_constant_fn!(f32_ge);

    // Numeric instructions - f64 rel
    invalid_constant_fn!(f64_eq);
    invalid_constant_fn!(f64_ne);
    invalid_constant_fn!(f64_lt);
    invalid_constant_fn!(f64_gt);
    invalid_constant_fn!(f64_le);
    invalid_constant_fn!(f64_ge);

    // Numeric instructions - i32 unary/binary
    invalid_constant_fn!(i32_clz);
    invalid_constant_fn!(i32_ctz);
    invalid_constant_fn!(i32_popcnt);
    invalid_constant_fn!(i32_add);
    invalid_constant_fn!(i32_sub);
    invalid_constant_fn!(i32_mul);
    invalid_constant_fn!(i32_div_s);
    invalid_constant_fn!(i32_div_u);
    invalid_constant_fn!(i32_rem_s);
    invalid_constant_fn!(i32_rem_u);
    invalid_constant_fn!(i32_and);
    invalid_constant_fn!(i32_or);
    invalid_constant_fn!(i32_xor);
    invalid_constant_fn!(i32_shl);
    invalid_constant_fn!(i32_shr_s);
    invalid_constant_fn!(i32_shr_u);
    invalid_constant_fn!(i32_rotl);
    invalid_constant_fn!(i32_rotr);

    // Numeric instructions - i64 unary/binary
    invalid_constant_fn!(i64_clz);
    invalid_constant_fn!(i64_ctz);
    invalid_constant_fn!(i64_popcnt);
    invalid_constant_fn!(i64_add);
    invalid_constant_fn!(i64_sub);
    invalid_constant_fn!(i64_mul);
    invalid_constant_fn!(i64_div_s);
    invalid_constant_fn!(i64_div_u);
    invalid_constant_fn!(i64_rem_s);
    invalid_constant_fn!(i64_rem_u);
    invalid_constant_fn!(i64_and);
    invalid_constant_fn!(i64_or);
    invalid_constant_fn!(i64_xor);
    invalid_constant_fn!(i64_shl);
    invalid_constant_fn!(i64_shr_s);
    invalid_constant_fn!(i64_shr_u);
    invalid_constant_fn!(i64_rotl);
    invalid_constant_fn!(i64_rotr);

    // Numeric instructions - f32 unary/binary
    invalid_constant_fn!(f32_abs);
    invalid_constant_fn!(f32_neg);
    invalid_constant_fn!(f32_ceil);
    invalid_constant_fn!(f32_floor);
    invalid_constant_fn!(f32_trunc);
    invalid_constant_fn!(f32_nearest);
    invalid_constant_fn!(f32_sqrt);
    invalid_constant_fn!(f32_add);
    invalid_constant_fn!(f32_sub);
    invalid_constant_fn!(f32_mul);
    invalid_constant_fn!(f32_div);
    invalid_constant_fn!(f32_min);
    invalid_constant_fn!(f32_max);
    invalid_constant_fn!(f32_copysign);

    // Numeric instructions - f64 unary/binary
    invalid_constant_fn!(f64_abs);
    invalid_constant_fn!(f64_neg);
    invalid_constant_fn!(f64_ceil);
    invalid_constant_fn!(f64_floor);
    invalid_constant_fn!(f64_trunc);
    invalid_constant_fn!(f64_nearest);
    invalid_constant_fn!(f64_sqrt);
    invalid_constant_fn!(f64_add);
    invalid_constant_fn!(f64_sub);
    invalid_constant_fn!(f64_mul);
    invalid_constant_fn!(f64_div);
    invalid_constant_fn!(f64_min);
    invalid_constant_fn!(f64_max);
    invalid_constant_fn!(f64_copysign);

    // Numeric instructions - conversions
    invalid_constant_fn!(i32_wrap_i64);
    invalid_constant_fn!(i32_trunc_f32_s);
    invalid_constant_fn!(i32_trunc_f32_u);
    invalid_constant_fn!(i32_trunc_f64_s);
    invalid_constant_fn!(i32_trunc_f64_u);
    invalid_constant_fn!(i64_extend_i32_s);
    invalid_constant_fn!(i64_extend_i32_u);
    invalid_constant_fn!(i64_trunc_f32_s);
    invalid_constant_fn!(i64_trunc_f32_u);
    invalid_constant_fn!(i64_trunc_f64_s);
    invalid_constant_fn!(i64_trunc_f64_u);
    invalid_constant_fn!(f32_convert_i32_s);
    invalid_constant_fn!(f32_convert_i32_u);
    invalid_constant_fn!(f32_convert_i64_s);
    invalid_constant_fn!(f32_convert_i64_u);
    invalid_constant_fn!(f32_demote_f64);
    invalid_constant_fn!(f64_convert_i32_s);
    invalid_constant_fn!(f64_convert_i32_u);
    invalid_constant_fn!(f64_convert_i64_s);
    invalid_constant_fn!(f64_convert_i64_u);
    invalid_constant_fn!(f64_promote_f32);
    invalid_constant_fn!(i32_extend8_s);
    invalid_constant_fn!(i32_extend16_s);
    invalid_constant_fn!(i64_extend8_s);
    invalid_constant_fn!(i64_extend16_s);
    invalid_constant_fn!(i64_extend32_s);
    invalid_constant_fn!(i32_trunc_sat_f32_s);
    invalid_constant_fn!(i32_trunc_sat_f32_u);
    invalid_constant_fn!(i32_trunc_sat_f64_s);
    invalid_constant_fn!(i32_trunc_sat_f64_u);
    invalid_constant_fn!(i64_trunc_sat_f32_s);
    invalid_constant_fn!(i64_trunc_sat_f32_u);
    invalid_constant_fn!(i64_trunc_sat_f64_s);
    invalid_constant_fn!(i64_trunc_sat_f64_u);
}

impl<'a> WasmVisitor for ConstantCompiler<'a> {
    // Parametric instructions
    invalid_constant_fn!(drop);
    invalid_constant_fn!(select);

    // Exit the expression
    fn finish(&self, state: &mut Self::State) -> Result<(), Self::Error> {
        if state.is_some() {
            Ok(())
        } else {
            Err(ConstantExprError::NoValue)
        }
    }

    invalid_constant_fn!(enter_block, block_type: ResultType);
    invalid_constant_fn!(exit_block);
    invalid_constant_fn!(loop_, block_type: ResultType);
    invalid_constant_fn!(if_, block_type: ResultType);
    invalid_constant_fn!(else_);
    invalid_constant_fn!(br, l: LabelIdx);
    invalid_constant_fn!(br_if, l: LabelIdx);
    invalid_constant_fn!(br_table_start, len: u32);
    invalid_constant_fn!(br_table_branch, br: LabelIdx);
    invalid_constant_fn!(br_table_finish, default_: LabelIdx);

    invalid_constant_fn!(return_);
    invalid_constant_fn!(call, x: FuncIdx);
    invalid_constant_fn!(call_indirect, x: TypeIdx);

    // Variable instructions
    invalid_constant_fn!(local_get, x: LocalIdx);
    invalid_constant_fn!(local_set, x: LocalIdx);
    invalid_constant_fn!(local_tee, x: LocalIdx);

    fn global_get(&self, x: GlobalIdx, state: &mut Self::State) -> Result<(), Self::Error> {
        let v = match self
            .module
            .get_global_ref(x)
            .ok_or(ConstantExprError::InvalidGlobal)?
        {
            // Non-imported (module-local) global: not allowed in a const-expr.
            Ref::Module(_) => return Err(ConstantExprError::InvalidConstantInstruction),
            Ref::Host { module, index } => {
                // Look up the host module/global and read its value
                let global = self
                    .store
                    .host_modules()
                    .get(module.0 as usize)
                    .ok_or(ConstantExprError::InvalidGlobal)?
                    .globals
                    .get(index as usize)
                    .ok_or(ConstantExprError::InvalidGlobal)?;

                // Mutable globals cannot appear in a constant expression.
                if global.value.mutable() {
                    return Err(ConstantExprError::InvalidConstantInstruction);
                }

                global
                    .value
                    .read()
                    .ok()
                    .ok_or(ConstantExprError::InvalidGlobal)?
            }
            Ref::Extern { module, index } => {
                // Look up the external wasm module and read the globals value
                let global = self
                    .store
                    .modules()
                    .get(module.0 as usize)
                    .ok_or(ConstantExprError::InvalidGlobal)?
                    .globals
                    .get(index as usize)
                    .ok_or(ConstantExprError::InvalidGlobal)?;

                // Mutable globals cannot appear in a constant expression.
                if global.type_.mutable {
                    return Err(ConstantExprError::InvalidConstantInstruction);
                }

                global.value()
            }
        };

        let before = state.replace(v);
        if before.is_some() {
            Err(ConstantExprError::AlreadyHasValue)
        } else {
            Ok(())
        }
    }

    invalid_constant_fn!(global_set, x: GlobalIdx);
    invalid_constant_fn!(i32_reinterpret_f32);
    invalid_constant_fn!(i64_reinterpret_f64);
    invalid_constant_fn!(f32_reinterpret_i32);
    invalid_constant_fn!(f64_reinterpret_i64);
}
