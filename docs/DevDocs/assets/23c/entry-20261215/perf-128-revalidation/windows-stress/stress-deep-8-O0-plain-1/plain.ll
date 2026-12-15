; Xiao N0-B LLVM dynamic module
; target = x86_64-pc-windows-msvc
target triple = "x86_64-pc-windows-msvc"

%xiao.value = type { i32, i64 }
%xiao.bytes = type { ptr, i64 }

%xiao.table.field = type { %xiao.bytes, i32, i8 }
%xiao.table.descriptor = type { %xiao.bytes, i32, ptr, i64 }

%xiao.table.method = type { %xiao.bytes, i64, ptr, i64, i32, i8, ptr }
%xiao.table.descriptor.v2 = type { i32, i32, %xiao.table.descriptor, ptr, i64, ptr, ptr, ptr }

%xiao.error.location = type { i64, i64, i8, [7 x i8] }

; xiao.source-map statement 0..746
; xiao.source-map if 38..746
; xiao.source-map if 55..720
; xiao.source-map if 76..688
; xiao.source-map if 101..648
; xiao.source-map if 130..600
; xiao.source-map if 163..544
; xiao.source-map if 200..480
; xiao.source-map if 241..408
; xiao.source-map return 286..294
; xiao.source-map return 370..378
; xiao.source-map return 446..454
; xiao.source-map return 514..522
; xiao.source-map return 574..582
; xiao.source-map return 626..634
; xiao.source-map return 670..678
; xiao.source-map return 706..714
; xiao.source-map return 734..742
; xiao.source-map for 746..784
; xiao.source-map statement 769..782
; xiao.source-map statement 784..808
; xiao.source-map statement 810..833
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [9 x i8] c"iterable\00"
@.xiao.bytes2 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes3 = private unnamed_addr constant [11 x i8] c"deep_probe\00"

declare i32 @xiao_runtime_abi_is_compatible(i32, i32)
declare i32 @xiao_runtime_array_new(ptr, i64, ptr)
declare i32 @xiao_runtime_array_push(ptr, ptr)
declare i32 @xiao_runtime_concurrency_call(ptr, ptr, i64, ptr)
declare i32 @xiao_runtime_concurrency_call_with_entry(ptr, ptr, ptr, ptr, i64, ptr)
declare i32 @xiao_runtime_concurrency_cancellation_check(ptr)
declare i32 @xiao_runtime_concurrency_finish()
declare i32 @xiao_runtime_dict_get(ptr, ptr, ptr)
declare i32 @xiao_runtime_dict_new(i32, ptr, ptr, i64, ptr)
declare i32 @xiao_runtime_dynamic_check(ptr, ptr)
declare i32 @xiao_runtime_dynamic_member_get(ptr, ptr, ptr)
declare i32 @xiao_runtime_error_attach_span(i64, i64)
declare i32 @xiao_runtime_error_checkpoint_finish()
declare i32 @xiao_runtime_error_class()
declare i32 @xiao_runtime_error_code(ptr, ptr)
declare i32 @xiao_runtime_error_exit_code()
declare i32 @xiao_runtime_error_matches(ptr)
declare i32 @xiao_runtime_error_raise_value(ptr, ptr)
declare i32 @xiao_runtime_error_take(ptr)
declare i32 @xiao_runtime_language_context_set(ptr)
declare i32 @xiao_runtime_lfloat_divide(ptr, ptr, ptr, ptr, ptr)
declare i32 @xiao_runtime_print_values_with_capabilities(ptr, i64, i64)
declare i32 @xiao_runtime_process_close_with_capabilities(ptr, i64)
declare i32 @xiao_runtime_random_seed(ptr)
declare i32 @xiao_runtime_resource_close_with_capabilities(ptr, i64)
declare i32 @xiao_runtime_set_add(ptr, ptr)
declare i32 @xiao_runtime_set_new(ptr, i64, ptr)
declare i32 @xiao_runtime_set_remove(ptr, ptr, ptr)
declare i32 @xiao_runtime_string_new(ptr, ptr)
declare i32 @xiao_runtime_table_call(ptr, ptr, i64, ptr, i64, ptr)
declare i32 @xiao_runtime_table_get(ptr, ptr, ptr)
declare i32 @xiao_runtime_table_get_value(ptr, ptr, ptr)
declare i32 @xiao_runtime_table_new(ptr, ptr)
declare i32 @xiao_runtime_table_new_v2(ptr, ptr)
declare i32 @xiao_runtime_table_new_v2_with_args(ptr, ptr, i64, ptr)
declare i32 @xiao_runtime_table_set(ptr, ptr, ptr)
declare i32 @xiao_runtime_table_set_value(ptr, ptr, ptr)
declare i32 @xiao_runtime_tuple_new(ptr, i64, ptr)
declare i32 @xiao_runtime_value_binary(ptr, ptr, ptr, ptr)
declare i32 @xiao_runtime_value_cast(ptr, ptr, ptr)
declare i32 @xiao_runtime_value_chr(ptr, ptr)
declare i32 @xiao_runtime_value_copy(ptr, ptr)
declare i32 @xiao_runtime_value_dict_keys(ptr, ptr)
declare i32 @xiao_runtime_value_dict_remove_dynamic(ptr, ptr)
declare i32 @xiao_runtime_value_dict_values(ptr, ptr)
declare i32 @xiao_runtime_value_index_get_dynamic(ptr, ptr, ptr)
declare i32 @xiao_runtime_value_index_set_dynamic(ptr, ptr, ptr)
declare i32 @xiao_runtime_value_iter_get(ptr, i64, ptr)
declare i32 @xiao_runtime_value_iter_len(ptr, ptr)
declare i32 @xiao_runtime_value_iter_snapshot(ptr, ptr)
declare i32 @xiao_runtime_value_release_weak(ptr)
declare i32 @xiao_runtime_value_select(ptr, i64, ptr, ptr)
declare i32 @xiao_runtime_value_unary(ptr, ptr, ptr)
declare ptr @llvm.stacksave()
declare void @llvm.stackrestore(ptr)
declare void @llvm.trap()
declare void @xiao_runtime_concurrency_entry_begin()
declare void @xiao_runtime_error_checkpoint_begin()
declare void @xiao_runtime_error_checkpoint_discard()
declare void @xiao_runtime_error_checkpoint_reset()
declare void @xiao_runtime_error_clear()
declare void @xiao_runtime_error_new(ptr sret(%xiao.value) align 8, ptr, ptr, ptr, ptr)
declare void @xiao_runtime_error_new_values(ptr sret(%xiao.value) align 8, ptr, ptr, ptr, ptr)
declare void @xiao_runtime_error_push_native_frame(ptr, ptr, i64, i64)
declare void @xiao_runtime_error_report()
declare void @xiao_runtime_fatal_abi()
declare void @xiao_runtime_input_with_capabilities(ptr sret(%xiao.value) align 8, ptr, i8, i64)
declare void @xiao_runtime_process_spawn_with_capabilities(ptr sret(%xiao.value) align 8, ptr, i64)
declare void @xiao_runtime_process_wait_with_capabilities(ptr sret(%xiao.value) align 8, ptr, i64)
declare void @xiao_runtime_release(ptr)
declare void @xiao_runtime_release_trace_begin()
declare void @xiao_runtime_release_trace_flush()
declare void @xiao_runtime_resource_open_directory_with_capabilities(ptr sret(%xiao.value) align 8, ptr, i64)
declare void @xiao_runtime_resource_open_file_with_capabilities(ptr sret(%xiao.value) align 8, ptr, i64)
declare void @xiao_runtime_resource_read_text_with_capabilities(ptr sret(%xiao.value) align 8, ptr, i64)
declare void @xiao_runtime_value_array(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_array_owned(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_bool(ptr sret(%xiao.value) align 8, i8)
declare void @xiao_runtime_value_dict(ptr sret(%xiao.value) align 8, ptr, i32)
declare void @xiao_runtime_value_dict_owned(ptr sret(%xiao.value) align 8, ptr, i32)
declare void @xiao_runtime_value_float(ptr sret(%xiao.value) align 8, double)
declare void @xiao_runtime_value_int(ptr sret(%xiao.value) align 8, i64)
declare void @xiao_runtime_value_lfloat(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_lfloat_owned(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_lint(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_lint_owned(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_none(ptr sret(%xiao.value) align 8)
declare void @xiao_runtime_value_release_any(ptr)
declare void @xiao_runtime_value_release_strong(ptr)
declare void @xiao_runtime_value_set(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_set_owned(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_sfloat(ptr sret(%xiao.value) align 8, float)
declare void @xiao_runtime_value_sint(ptr sret(%xiao.value) align 8, i32)
declare void @xiao_runtime_value_str(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_str_owned(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_table(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_table_owned(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_tuple(ptr sret(%xiao.value) align 8, ptr)
declare void @xiao_runtime_value_tuple_owned(ptr sret(%xiao.value) align 8, ptr)

define void @xiao_entry() {
entry:
  %xiao.generated.site0 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.bytes
  %t8 = alloca %xiao.value, i64 1
  %t10 = alloca %xiao.value
  %t12 = alloca ptr
  %t15 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t22 = alloca %xiao.bytes
  %t23 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t27 = alloca i64
  %t31 = alloca i64
  %t34 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t39 = alloca %xiao.value
  %t43 = alloca %xiao.value, i64 1
  %t47 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t58 = alloca %xiao.value
  %t59 = alloca %xiao.value
  %t63 = alloca %xiao.value, i64 1
  %t67 = alloca %xiao.value
  %t69 = alloca %xiao.value
  %t70 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t73 = alloca %xiao.value
  %t74 = alloca %xiao.value
  %t78 = alloca %xiao.value, i64 1
  %t82 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t85 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.generated.site0
  call void @xiao_runtime_error_checkpoint_reset()
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_release_trace_begin()
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes0, i64 0, i64 0
  %t1 = insertvalue %xiao.bytes zeroinitializer, ptr %t0, 0
  %t2 = insertvalue %xiao.bytes %t1, i64 5, 1
  store %xiao.bytes %t2, ptr %t3
  %t4 = call i32 @xiao_runtime_language_context_set(ptr %t3)
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t10
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t10, i64 1)
  %t9 = load %xiao.value, ptr %t10
  %t11 = getelementptr %xiao.value, ptr %t8, i64 0
  store %xiao.value %t9, ptr %t11
  store ptr null, ptr %t12
  %t13 = call i32 @xiao_runtime_array_new(ptr %t8, i64 1, ptr %t12)
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.error.terminal
abi.ok2:
  store %xiao.value %t9, ptr %t15
  call void @xiao_runtime_value_release_strong(ptr %t15)
  %t16 = load ptr, ptr %t12
  store %xiao.value zeroinitializer, ptr %t18
  call void @xiao_runtime_value_array_owned(ptr sret(%xiao.value) %t18, ptr %t16)
  %t17 = load %xiao.value, ptr %t18
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  store %xiao.value %t17, ptr %xiao.generated.site0
  %t19 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t20 = insertvalue %xiao.bytes zeroinitializer, ptr %t19, 0
  %t21 = insertvalue %xiao.bytes %t20, i64 8, 1
  store %xiao.bytes %t21, ptr %t22
  store %xiao.value %t17, ptr %t23
  %t24 = call i32 @xiao_runtime_dynamic_check(ptr %t22, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 760, i64 763)
  br label %dynamic.for.fail4
abi.ok6:
  store %xiao.value %t17, ptr %t26
  store i64 0, ptr %t27
  %t28 = call i32 @xiao_runtime_value_iter_len(ptr %t26, ptr %t27)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 760, i64 763)
  br label %dynamic.for.fail4
abi.ok8:
  %t30 = load i64, ptr %t27
  store i64 0, ptr %t31
  br label %dynamic.for.cond10
dynamic.for.cond10:
  %t32 = load i64, ptr %t31
  %t33 = icmp ult i64 %t32, %t30
  br i1 %t33, label %dynamic.for.body11, label %dynamic.for.end13
dynamic.for.body11:
  store %xiao.value %t17, ptr %t34
  store %xiao.value zeroinitializer, ptr %t35
  %t36 = call i32 @xiao_runtime_value_iter_get(ptr %t34, i64 %t32, ptr %t35)
  %t37 = icmp eq i32 %t36, 0
  br i1 %t37, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 750, i64 756)
  br label %dynamic.for.fail4
abi.ok14:
  %t38 = load %xiao.value, ptr %t35
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t38, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t39
  %t40 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t39)
  %t41 = icmp eq i32 %t40, 0
  br i1 %t41, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %dynamic.for.fail4
abi.ok16:
  %t42 = load %xiao.value, ptr %t39
  %t44 = getelementptr inbounds %xiao.value, ptr %t43, i64 0
  store %xiao.value %t42, ptr %t44
  %t45 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t43, i64 1, i64 127)
  %t46 = icmp eq i32 %t45, 0
  br i1 %t46, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 769, i64 782)
  br label %dynamic.for.fail4
abi.ok18:
  store %xiao.value %t42, ptr %t47
  call void @xiao_runtime_value_release_strong(ptr %t47)
  store %xiao.value zeroinitializer, ptr %t49
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t49)
  %t48 = load %xiao.value, ptr %t49
  store %xiao.value %t48, ptr %t50
  call void @xiao_runtime_value_release_strong(ptr %t50)
  br label %dynamic.for.advance12
dynamic.for.advance12:
  %t51 = add i64 %t32, 1
  store i64 %t51, ptr %t31
  br label %dynamic.for.cond10
dynamic.for.end13:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %dynamic.for.continue5
dynamic.for.fail4:
  %t52 = call i32 @xiao_runtime_error_class()
  %t53 = icmp eq i32 %t52, 2
  br i1 %t53, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable21
dynamic.error-cleanup.recoverable21:
  br label %dynamic.for.source-cleanup20
dynamic.for.source-cleanup20:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.terminal
dynamic.for.continue5:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t54 = call i32 @xiao_runtime_error_class()
  %t55 = icmp eq i32 %t54, 0
  br i1 %t55, label %abi.error.ok22, label %abi.error.fail23
abi.error.fail23:
  call i32 @xiao_runtime_error_attach_span(i64 746, i64 784)
  br label %xiao.error.terminal
abi.error.ok22:
  store %xiao.value zeroinitializer, ptr %t56
  store %xiao.value zeroinitializer, ptr %t58
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t58, i8 0)
  %t57 = load %xiao.value, ptr %t58
  store %xiao.value %t57, ptr %t56
  br label %dynamic.call.arguments.ready25
dynamic.call.arguments.fail24:
  call void @xiao_runtime_value_release_strong(ptr %t56)
  br label %xiao.error.terminal
dynamic.call.arguments.ready25:
  store %xiao.value zeroinitializer, ptr %t59
  call void @xiao.fn.8ad49499b38fed23(ptr %t59, ptr %t56)
  call void @xiao_runtime_value_release_strong(ptr %t56)
  %t60 = call i32 @xiao_runtime_error_class()
  %t61 = icmp eq i32 %t60, 0
  br i1 %t61, label %dynamic.call.ok26, label %dynamic.call.fail27
dynamic.call.fail27:
  br label %xiao.error.terminal
dynamic.call.ok26:
  %t62 = load %xiao.value, ptr %t59
  %t64 = getelementptr inbounds %xiao.value, ptr %t63, i64 0
  store %xiao.value %t62, ptr %t64
  %t65 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t63, i64 1, i64 127)
  %t66 = icmp eq i32 %t65, 0
  br i1 %t66, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 784, i64 808)
  br label %xiao.error.terminal
abi.ok28:
  store %xiao.value %t62, ptr %t67
  call void @xiao_runtime_value_release_strong(ptr %t67)
  store %xiao.value zeroinitializer, ptr %t69
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t69)
  %t68 = load %xiao.value, ptr %t69
  store %xiao.value %t68, ptr %t70
  call void @xiao_runtime_value_release_strong(ptr %t70)
  store %xiao.value zeroinitializer, ptr %t71
  store %xiao.value zeroinitializer, ptr %t73
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t73, i8 1)
  %t72 = load %xiao.value, ptr %t73
  store %xiao.value %t72, ptr %t71
  br label %dynamic.call.arguments.ready31
dynamic.call.arguments.fail30:
  call void @xiao_runtime_value_release_strong(ptr %t71)
  br label %xiao.error.terminal
dynamic.call.arguments.ready31:
  store %xiao.value zeroinitializer, ptr %t74
  call void @xiao.fn.8ad49499b38fed23(ptr %t74, ptr %t71)
  call void @xiao_runtime_value_release_strong(ptr %t71)
  %t75 = call i32 @xiao_runtime_error_class()
  %t76 = icmp eq i32 %t75, 0
  br i1 %t76, label %dynamic.call.ok32, label %dynamic.call.fail33
dynamic.call.fail33:
  br label %xiao.error.terminal
dynamic.call.ok32:
  %t77 = load %xiao.value, ptr %t74
  %t79 = getelementptr inbounds %xiao.value, ptr %t78, i64 0
  store %xiao.value %t77, ptr %t79
  %t80 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t78, i64 1, i64 127)
  %t81 = icmp eq i32 %t80, 0
  br i1 %t81, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 810, i64 833)
  br label %xiao.error.terminal
abi.ok34:
  store %xiao.value %t77, ptr %t82
  call void @xiao_runtime_value_release_strong(ptr %t82)
  store %xiao.value zeroinitializer, ptr %t84
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t84)
  %t83 = load %xiao.value, ptr %t84
  store %xiao.value %t83, ptr %t85
  call void @xiao_runtime_value_release_strong(ptr %t85)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t86 = call i32 @xiao_runtime_error_class()
  %t87 = icmp eq i32 %t86, 0
  br i1 %t87, label %abi.ok36, label %abi.status.fail37
abi.status.fail37:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.error.terminal
abi.ok36:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t88 = call i32 @xiao_runtime_error_class()
  %t89 = icmp eq i32 %t88, 2
  br i1 %t89, label %xiao.error.report38, label %xiao.error.unmatched39
xiao.error.unmatched39:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.report38
xiao.error.report38:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t90 = call i32 @xiao_runtime_error_exit_code()
  ret void
abi.fail:
  call void @xiao_runtime_fatal_abi()
  unreachable
}

define i32 @main() {
entry:
  call void @xiao_entry()
  %xiao_exit_code = call i32 @xiao_runtime_error_exit_code()
  ret i32 %xiao_exit_code
}

define void @xiao.fn.8ad49499b38fed23(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.site1 = alloca %xiao.value
  %xiao.return.site2 = alloca %xiao.value
  %xiao.return.site3 = alloca %xiao.value
  %xiao.return.site4 = alloca %xiao.value
  %xiao.return.site5 = alloca %xiao.value
  %xiao.return.site6 = alloca %xiao.value
  %xiao.return.site7 = alloca %xiao.value
  %xiao.return.site8 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.value
  %t11 = alloca %xiao.value
  %t12 = alloca %xiao.value
  %t20 = alloca %xiao.value
  %t21 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t30 = alloca %xiao.value
  %t38 = alloca %xiao.value
  %t39 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t57 = alloca %xiao.value
  %t65 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t74 = alloca %xiao.value
  %t76 = alloca %xiao.value
  %t78 = alloca %xiao.value
  %t80 = alloca %xiao.value
  %t82 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t86 = alloca %xiao.value
  %t88 = alloca %xiao.value
  %t90 = alloca %xiao.value
  %t92 = alloca %xiao.value
  %t94 = alloca %xiao.value
  %t110 = alloca %xiao.bytes
  %t114 = alloca %xiao.bytes
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store %xiao.value zeroinitializer, ptr %xiao.return.site1
  store %xiao.value zeroinitializer, ptr %xiao.return.site2
  store %xiao.value zeroinitializer, ptr %xiao.return.site3
  store %xiao.value zeroinitializer, ptr %xiao.return.site4
  store %xiao.value zeroinitializer, ptr %xiao.return.site5
  store %xiao.value zeroinitializer, ptr %xiao.return.site6
  store %xiao.value zeroinitializer, ptr %xiao.return.site7
  store %xiao.value zeroinitializer, ptr %xiao.return.site8
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t3
  %t4 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t3)
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.fn.error
abi.ok2:
  %t6 = load %xiao.value, ptr %t3
  %t7 = extractvalue %xiao.value %t6, 0
  %t8 = icmp eq i32 %t7, 1
  br i1 %t8, label %dynamic.bool.ok4, label %xiao.fn.error
dynamic.bool.ok4:
  %t9 = extractvalue %xiao.value %t6, 1
  %t10 = trunc i64 %t9 to i1
  store %xiao.value %t6, ptr %t11
  call void @xiao_runtime_value_release_strong(ptr %t11)
  br i1 %t10, label %dynamic.if.then5, label %dynamic.if.next6
dynamic.if.then5:
  store %xiao.value zeroinitializer, ptr %t12
  %t13 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t12)
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.fn.error
abi.ok8:
  %t15 = load %xiao.value, ptr %t12
  %t16 = extractvalue %xiao.value %t15, 0
  %t17 = icmp eq i32 %t16, 1
  br i1 %t17, label %dynamic.bool.ok10, label %xiao.fn.error
dynamic.bool.ok10:
  %t18 = extractvalue %xiao.value %t15, 1
  %t19 = trunc i64 %t18 to i1
  store %xiao.value %t15, ptr %t20
  call void @xiao_runtime_value_release_strong(ptr %t20)
  br i1 %t19, label %dynamic.if.then11, label %dynamic.if.next12
dynamic.if.then11:
  store %xiao.value zeroinitializer, ptr %t21
  %t22 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t21)
  %t23 = icmp eq i32 %t22, 0
  br i1 %t23, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.fn.error
abi.ok14:
  %t24 = load %xiao.value, ptr %t21
  %t25 = extractvalue %xiao.value %t24, 0
  %t26 = icmp eq i32 %t25, 1
  br i1 %t26, label %dynamic.bool.ok16, label %xiao.fn.error
dynamic.bool.ok16:
  %t27 = extractvalue %xiao.value %t24, 1
  %t28 = trunc i64 %t27 to i1
  store %xiao.value %t24, ptr %t29
  call void @xiao_runtime_value_release_strong(ptr %t29)
  br i1 %t28, label %dynamic.if.then17, label %dynamic.if.next18
dynamic.if.then17:
  store %xiao.value zeroinitializer, ptr %t30
  %t31 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t30)
  %t32 = icmp eq i32 %t31, 0
  br i1 %t32, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.fn.error
abi.ok20:
  %t33 = load %xiao.value, ptr %t30
  %t34 = extractvalue %xiao.value %t33, 0
  %t35 = icmp eq i32 %t34, 1
  br i1 %t35, label %dynamic.bool.ok22, label %xiao.fn.error
dynamic.bool.ok22:
  %t36 = extractvalue %xiao.value %t33, 1
  %t37 = trunc i64 %t36 to i1
  store %xiao.value %t33, ptr %t38
  call void @xiao_runtime_value_release_strong(ptr %t38)
  br i1 %t37, label %dynamic.if.then23, label %dynamic.if.next24
dynamic.if.then23:
  store %xiao.value zeroinitializer, ptr %t39
  %t40 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t39)
  %t41 = icmp eq i32 %t40, 0
  br i1 %t41, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.fn.error
abi.ok26:
  %t42 = load %xiao.value, ptr %t39
  %t43 = extractvalue %xiao.value %t42, 0
  %t44 = icmp eq i32 %t43, 1
  br i1 %t44, label %dynamic.bool.ok28, label %xiao.fn.error
dynamic.bool.ok28:
  %t45 = extractvalue %xiao.value %t42, 1
  %t46 = trunc i64 %t45 to i1
  store %xiao.value %t42, ptr %t47
  call void @xiao_runtime_value_release_strong(ptr %t47)
  br i1 %t46, label %dynamic.if.then29, label %dynamic.if.next30
dynamic.if.then29:
  store %xiao.value zeroinitializer, ptr %t48
  %t49 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t48)
  %t50 = icmp eq i32 %t49, 0
  br i1 %t50, label %abi.ok32, label %abi.status.fail33
abi.status.fail33:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.fn.error
abi.ok32:
  %t51 = load %xiao.value, ptr %t48
  %t52 = extractvalue %xiao.value %t51, 0
  %t53 = icmp eq i32 %t52, 1
  br i1 %t53, label %dynamic.bool.ok34, label %xiao.fn.error
dynamic.bool.ok34:
  %t54 = extractvalue %xiao.value %t51, 1
  %t55 = trunc i64 %t54 to i1
  store %xiao.value %t51, ptr %t56
  call void @xiao_runtime_value_release_strong(ptr %t56)
  br i1 %t55, label %dynamic.if.then35, label %dynamic.if.next36
dynamic.if.then35:
  store %xiao.value zeroinitializer, ptr %t57
  %t58 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t57)
  %t59 = icmp eq i32 %t58, 0
  br i1 %t59, label %abi.ok38, label %abi.status.fail39
abi.status.fail39:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.fn.error
abi.ok38:
  %t60 = load %xiao.value, ptr %t57
  %t61 = extractvalue %xiao.value %t60, 0
  %t62 = icmp eq i32 %t61, 1
  br i1 %t62, label %dynamic.bool.ok40, label %xiao.fn.error
dynamic.bool.ok40:
  %t63 = extractvalue %xiao.value %t60, 1
  %t64 = trunc i64 %t63 to i1
  store %xiao.value %t60, ptr %t65
  call void @xiao_runtime_value_release_strong(ptr %t65)
  br i1 %t64, label %dynamic.if.then41, label %dynamic.if.next42
dynamic.if.then41:
  store %xiao.value zeroinitializer, ptr %t66
  %t67 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t66)
  %t68 = icmp eq i32 %t67, 0
  br i1 %t68, label %abi.ok44, label %abi.status.fail45
abi.status.fail45:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.fn.error
abi.ok44:
  %t69 = load %xiao.value, ptr %t66
  %t70 = extractvalue %xiao.value %t69, 0
  %t71 = icmp eq i32 %t70, 1
  br i1 %t71, label %dynamic.bool.ok46, label %xiao.fn.error
dynamic.bool.ok46:
  %t72 = extractvalue %xiao.value %t69, 1
  %t73 = trunc i64 %t72 to i1
  store %xiao.value %t69, ptr %t74
  call void @xiao_runtime_value_release_strong(ptr %t74)
  br i1 %t73, label %dynamic.if.then47, label %dynamic.if.next48
dynamic.if.then47:
  store %xiao.value zeroinitializer, ptr %t76
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t76, i64 1)
  %t75 = load %xiao.value, ptr %t76
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t75, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.next48:
  store %xiao.value zeroinitializer, ptr %t78
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t78, i64 0)
  %t77 = load %xiao.value, ptr %t78
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  store %xiao.value %t77, ptr %xiao.return.site1
  store ptr %xiao.return.site1, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge49:
  br label %dynamic.if.merge43
dynamic.if.next42:
  store %xiao.value zeroinitializer, ptr %t80
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t80, i64 0)
  %t79 = load %xiao.value, ptr %t80
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site2)
  store %xiao.value %t79, ptr %xiao.return.site2
  store ptr %xiao.return.site2, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge43:
  br label %dynamic.if.merge37
dynamic.if.next36:
  store %xiao.value zeroinitializer, ptr %t82
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t82, i64 0)
  %t81 = load %xiao.value, ptr %t82
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site3)
  store %xiao.value %t81, ptr %xiao.return.site3
  store ptr %xiao.return.site3, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge37:
  br label %dynamic.if.merge31
dynamic.if.next30:
  store %xiao.value zeroinitializer, ptr %t84
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t84, i64 0)
  %t83 = load %xiao.value, ptr %t84
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site4)
  store %xiao.value %t83, ptr %xiao.return.site4
  store ptr %xiao.return.site4, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge31:
  br label %dynamic.if.merge25
dynamic.if.next24:
  store %xiao.value zeroinitializer, ptr %t86
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t86, i64 0)
  %t85 = load %xiao.value, ptr %t86
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site5)
  store %xiao.value %t85, ptr %xiao.return.site5
  store ptr %xiao.return.site5, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge25:
  br label %dynamic.if.merge19
dynamic.if.next18:
  store %xiao.value zeroinitializer, ptr %t88
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t88, i64 0)
  %t87 = load %xiao.value, ptr %t88
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site6)
  store %xiao.value %t87, ptr %xiao.return.site6
  store ptr %xiao.return.site6, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge19:
  br label %dynamic.if.merge13
dynamic.if.next12:
  store %xiao.value zeroinitializer, ptr %t90
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t90, i64 0)
  %t89 = load %xiao.value, ptr %t90
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site7)
  store %xiao.value %t89, ptr %xiao.return.site7
  store ptr %xiao.return.site7, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge13:
  br label %dynamic.if.merge7
dynamic.if.next6:
  store %xiao.value zeroinitializer, ptr %t92
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t92, i64 0)
  %t91 = load %xiao.value, ptr %t92
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site8)
  store %xiao.value %t91, ptr %xiao.return.site8
  store ptr %xiao.return.site8, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge7:
  store ptr null, ptr %xiao.return.source
  store %xiao.value zeroinitializer, ptr %t94
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t94)
  %t93 = load %xiao.value, ptr %t94
  store %xiao.value %t93, ptr %xiao.function.result
  br label %xiao.fn.return
xiao.fn.return:
  %t95 = call i32 @xiao_runtime_error_class()
  %t96 = icmp eq i32 %t95, 0
  br i1 %t96, label %abi.ok50, label %abi.status.fail51
abi.status.fail51:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 746)
  br label %xiao.fn.error
abi.ok50:
  %t97 = load ptr, ptr %xiao.return.source
  %t98 = icmp ne ptr %t97, null
  br i1 %t98, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t99 = load i1, ptr %xiao.return.temporary
  br i1 %t99, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t100 = call i32 @xiao_runtime_value_copy(ptr %t97, ptr %xiao.function.result)
  %t101 = icmp eq i32 %t100, 0
  br i1 %t101, label %abi.ok52, label %abi.status.fail53
abi.status.fail53:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 835)
  br label %xiao.fn.error
abi.ok52:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t102 = load %xiao.value, ptr %t97
  store %xiao.value %t102, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t97
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site2)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site3)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site4)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site5)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site6)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site7)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site8)
  %t103 = call i32 @xiao_runtime_error_class()
  %t104 = icmp eq i32 %t103, 0
  br i1 %t104, label %abi.ok54, label %abi.status.fail55
abi.status.fail55:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 746)
  br label %xiao.fn.error
abi.ok54:
  ret void
xiao.fn.error:
  %t105 = call i32 @xiao_runtime_error_class()
  %t106 = icmp eq i32 %t105, 2
  br i1 %t106, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site2)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site3)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site4)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site5)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site6)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site7)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site8)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t107 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t108 = insertvalue %xiao.bytes zeroinitializer, ptr %t107, 0
  %t109 = insertvalue %xiao.bytes %t108, i64 5, 1
  store %xiao.bytes %t109, ptr %t110
  %t111 = getelementptr inbounds [11 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t112 = insertvalue %xiao.bytes zeroinitializer, ptr %t111, 0
  %t113 = insertvalue %xiao.bytes %t112, i64 10, 1
  store %xiao.bytes %t113, ptr %t114
  call void @xiao_runtime_error_push_native_frame(ptr %t110, ptr %t114, i64 0, i64 746)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

