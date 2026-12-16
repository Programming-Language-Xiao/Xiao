//! 每个程序实例共享的函数状态；只有原子数值在线程间共享。
use super::*;
use std::sync::{
    Mutex,
    atomic::{AtomicI64, Ordering},
};
/// 模块、函数声明区间和变量族的稳定槽键。
type HookSlotKey = (String, usize, usize, u8);
/// 共享槽表只保存可跨线程的原子整数。
type HookSlots = BTreeMap<HookSlotKey, Arc<AtomicI64>>;
/// 每模块、声明区间及变量族唯一的原子槽。
#[derive(Default)]
pub(super) struct HookState {
    slots: Mutex<HookSlots>,
}
impl HookState {
    /// 零值在模块代码执行前注册；已有槽不重新初始化。
    pub(super) fn initialize(&self, module: &str, program: &TacProgram) {
        for function in &program.functions {
            for instruction in function.blocks.iter().flat_map(|block| &block.instructions) {
                if let TacOp::HookEnter { kind } = instruction.op {
                    let _ = self.slot(module, function.span, kind);
                }
            }
        }
    }
    /// 查找一个只读声明槽；类型和族已由字节码验证器检查。
    fn slot(&self, module: &str, span: xiao_ir::IrSpan, kind: u8) -> Arc<AtomicI64> {
        Arc::clone(
            self.slots
                .lock()
                .expect("监视槽锁")
                .entry((module.to_owned(), span.start, span.end, kind))
                .or_insert_with(|| {
                    Arc::new(AtomicI64::new(
                        xiao_bytecode::hooks::descriptor(kind)
                            .expect("验证过的标")
                            .initial,
                    ))
                }),
        )
    }
    /// 原子入口更新；溢出沿用 int 的错误，不提交回绕值。
    pub(super) fn enter(&self, module: &str, span: xiao_ir::IrSpan, kind: u8) -> Result<(), Fault> {
        let slot = self.slot(module, span, kind);
        let descriptor = xiao_bytecode::hooks::descriptor(kind)
            .map_err(|message| Fault::Error(XiaoError::invalid_value(message)))?;
        match descriptor.update {
            xiao_syntax::HookUpdate::SetTrue => slot.store(1, Ordering::Relaxed),
            xiao_syntax::HookUpdate::FetchAddOne => {
                slot.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                    value.checked_add(1)
                })
                .map_err(|_| {
                    Fault::Error(xiao_runtime::RuntimeError::numeric_overflow("int 运算溢出"))
                })?;
            }
        }
        Ok(())
    }
    /// relaxed 读取保持 bool/int 的语言类型。
    pub(super) fn read(&self, module: &str, span: xiao_ir::IrSpan, kind: u8) -> RuntimeValue {
        let value = self.slot(module, span, kind).load(Ordering::Relaxed);
        match xiao_bytecode::hooks::descriptor(kind)
            .expect("验证过的标")
            .ty
        {
            ScalarType::Bool => RuntimeValue::Bool(value != 0),
            _ => RuntimeValue::Int(value),
        }
    }
}

impl<C: Carrier, S: VmEventSink> Vm<'_, C, S> {
    /// 跨模块读取沿用普通模块访问的初始化规则，不另设声明加载通道。
    pub(super) fn read_hook(
        &mut self,
        module: Option<&str>,
        span: xiao_ir::IrSpan,
        kind: u8,
    ) -> Result<RuntimeValue, Fault> {
        let identity = module
            .map(|identity| self.import_identity(identity))
            .unwrap_or_else(|| self.current_module.clone());
        if identity != self.current_module {
            self.initialize_module(&identity)?;
            let instance = self
                .session
                .initialized_modules
                .get(&identity)
                .ok_or_else(|| self.module_fault(&identity, "模块声明不存在"))?;
            if !instance.program.functions.iter().any(|f| {
                f.span == span
                    && f.blocks
                        .iter()
                        .flat_map(|b| &b.instructions)
                        .any(|i| matches!(i.op, TacOp::HookEnter { kind: k } if k == kind))
            }) {
                return Err(self.module_fault(&identity, "监视声明不存在"));
            }
        }
        Ok(self.hooks.read(&identity, span, kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    /// 多线程共享原子槽，递增不丢失；bool 状态幂等。
    fn relaxed_atomic_updates() {
        let state = Arc::new(HookState::default());
        let span = xiao_ir::IrSpan::new(1, 2);
        let threads = (0..8)
            .map(|_| {
                let state = Arc::clone(&state);
                std::thread::spawn(move || {
                    for _ in 0..10000 {
                        state.enter("m", span, 0).unwrap();
                        state.enter("m", span, 1).unwrap();
                    }
                })
            })
            .collect::<Vec<_>>();
        for thread in threads {
            thread.join().unwrap();
        }
        assert!(matches!(state.read("m", span, 0), RuntimeValue::Bool(true)));
        assert!(matches!(state.read("m", span, 1), RuntimeValue::Int(80000)));
        assert!(matches!(state.read("other", span, 1), RuntimeValue::Int(0)));
    }
    #[test]
    /// 已有调用深度拒绝发生在执行块前，不能触发函数标。
    fn rejected_entry_does_not_update() {
        let ir = xiao_ir::IrProgram::new(
            xiao_ir::IrEntryMode::Script,
            vec![],
            xiao_ir::IrSpan::new(0, 1),
        );
        let mut program = xiao_bytecode::lower_program(&ir);
        program.functions[0].name = "f".to_owned();
        program.functions[0].blocks[0].instructions.insert(
            0,
            xiao_bytecode::TacInstr::new(TacOp::HookEnter { kind: 1 }, ir.span),
        );
        let signature = program.signatures.intern(xiao_bytecode::CallSig::plain(
            vec![xiao_ir::IrType::Secret],
            xiao_ir::IrType::None,
        ));
        program.functions[0].signature = Some(signature);
        program.functions[0].parameters = vec![VReg::new(0)];
        program.functions[0]
            .categories
            .insert(VReg::new(0), xiao_bytecode::RegisterClass::ObjHandle);
        let mut vm = Vm::<crate::StackCarrier, crate::NullSink>::new(
            &program,
            VmOptions::default(),
            crate::NullSink,
        );
        vm.session.tables.depth.set(vm.options.max_call_depth);
        assert!(vm.execute(FuncId::new(0), &[], None).is_err());
        vm.session.tables.depth.set(0);
        let result = vm.execute(
            FuncId::new(0),
            &[BoundArgument {
                keyword: None,
                value: RuntimeValue::Int(1),
            }],
            None,
        );
        assert!(matches!(result, Err(Fault::Error(_))));
        assert!(matches!(
            vm.hooks.read("", ir.span, 1),
            RuntimeValue::Int(0)
        ));
    }
    #[test]
    /// int 溢出沿用既有错误且不回绕；原值保持不变。
    fn counter_overflow_is_checked() {
        let state = HookState::default();
        let span = xiao_ir::IrSpan::new(1, 2);
        state.slot("m", span, 1).store(i64::MAX, Ordering::Relaxed);
        let error = state.enter("m", span, 1).unwrap_err();
        let expected = xiao_runtime::RuntimeError::numeric_overflow("int 运算溢出");
        assert!(matches!(error, Fault::Error(error) if error.code() == expected.code()));
        assert!(matches!(
            state.read("m", span, 1),
            RuntimeValue::Int(i64::MAX)
        ));
    }
}
