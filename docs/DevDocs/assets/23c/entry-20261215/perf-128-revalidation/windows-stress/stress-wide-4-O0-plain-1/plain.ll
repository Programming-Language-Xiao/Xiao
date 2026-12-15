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

; xiao.source-map statement 0..241
; xiao.source-map statement 40..50
; xiao.source-map if 56..98
; xiao.source-map statement 73..92
; xiao.source-map if 98..140
; xiao.source-map statement 115..134
; xiao.source-map if 140..182
; xiao.source-map statement 157..176
; xiao.source-map if 182..224
; xiao.source-map statement 199..218
; xiao.source-map return 224..237
; xiao.source-map for 241..279
; xiao.source-map statement 264..277
; xiao.source-map statement 279..305
; xiao.source-map statement 307..332
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [9 x i8] c"iterable\00"
@.xiao.bytes2 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes3 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes4 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes5 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes6 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes7 = private unnamed_addr constant [13 x i8] c"branch_probe\00"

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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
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
  call i32 @xiao_runtime_error_attach_span(i64 255, i64 258)
  br label %dynamic.for.fail4
abi.ok6:
  store %xiao.value %t17, ptr %t26
  store i64 0, ptr %t27
  %t28 = call i32 @xiao_runtime_value_iter_len(ptr %t26, ptr %t27)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 255, i64 258)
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
  call i32 @xiao_runtime_error_attach_span(i64 245, i64 251)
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %dynamic.for.fail4
abi.ok16:
  %t42 = load %xiao.value, ptr %t39
  %t44 = getelementptr inbounds %xiao.value, ptr %t43, i64 0
  store %xiao.value %t42, ptr %t44
  %t45 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t43, i64 1, i64 127)
  %t46 = icmp eq i32 %t45, 0
  br i1 %t46, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 264, i64 277)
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
  call i32 @xiao_runtime_error_attach_span(i64 241, i64 279)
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
  call void @xiao.fn.3efc43584e2f5c7f(ptr %t59, ptr %t56)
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
  call i32 @xiao_runtime_error_attach_span(i64 279, i64 305)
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
  call void @xiao.fn.3efc43584e2f5c7f(ptr %t74, ptr %t71)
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
  call i32 @xiao_runtime_error_attach_span(i64 307, i64 332)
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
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

define void @xiao.fn.3efc43584e2f5c7f(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot1 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t4 = alloca %xiao.value
  %t5 = alloca %xiao.value
  %t13 = alloca %xiao.value
  %t14 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t23 = alloca %xiao.bytes
  %t24 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t32 = alloca %xiao.value
  %t33 = alloca %xiao.value
  %t34 = alloca %xiao.value
  %t42 = alloca %xiao.value
  %t43 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t52 = alloca %xiao.bytes
  %t53 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t55 = alloca %xiao.value
  %t59 = alloca %xiao.value
  %t60 = alloca %xiao.value
  %t61 = alloca %xiao.value
  %t62 = alloca %xiao.value
  %t63 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t72 = alloca %xiao.value
  %t77 = alloca %xiao.value
  %t81 = alloca %xiao.bytes
  %t82 = alloca %xiao.value
  %t83 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t88 = alloca %xiao.value
  %t89 = alloca %xiao.value
  %t90 = alloca %xiao.value
  %t91 = alloca %xiao.value
  %t92 = alloca %xiao.value
  %t100 = alloca %xiao.value
  %t101 = alloca %xiao.value
  %t106 = alloca %xiao.value
  %t110 = alloca %xiao.bytes
  %t111 = alloca %xiao.value
  %t112 = alloca %xiao.value
  %t113 = alloca %xiao.value
  %t117 = alloca %xiao.value
  %t118 = alloca %xiao.value
  %t119 = alloca %xiao.value
  %t120 = alloca %xiao.value
  %t121 = alloca %xiao.value
  %t140 = alloca %xiao.bytes
  %t144 = alloca %xiao.bytes
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot1
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot1)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot1
  store %xiao.value zeroinitializer, ptr %t4
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t4, i64 0)
  %t3 = load %xiao.value, ptr %t4
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t3, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t5
  %t6 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t5)
  %t7 = icmp eq i32 %t6, 0
  br i1 %t7, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok2:
  %t8 = load %xiao.value, ptr %t5
  %t9 = extractvalue %xiao.value %t8, 0
  %t10 = icmp eq i32 %t9, 1
  br i1 %t10, label %dynamic.bool.ok4, label %xiao.fn.error
dynamic.bool.ok4:
  %t11 = extractvalue %xiao.value %t8, 1
  %t12 = trunc i64 %t11 to i1
  store %xiao.value %t8, ptr %t13
  call void @xiao_runtime_value_release_strong(ptr %t13)
  br i1 %t12, label %dynamic.if.then5, label %dynamic.if.next6
dynamic.if.then5:
  store %xiao.value zeroinitializer, ptr %t14
  %t15 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t14)
  %t16 = icmp eq i32 %t15, 0
  br i1 %t16, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok8:
  %t17 = load %xiao.value, ptr %t14
  store %xiao.value zeroinitializer, ptr %t19
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t19, i64 1)
  %t18 = load %xiao.value, ptr %t19
  %t20 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t21 = insertvalue %xiao.bytes zeroinitializer, ptr %t20, 0
  %t22 = insertvalue %xiao.bytes %t21, i64 3, 1
  store %xiao.bytes %t22, ptr %t23
  store %xiao.value %t17, ptr %t24
  store %xiao.value %t18, ptr %t25
  store %xiao.value zeroinitializer, ptr %t26
  %t27 = call i32 @xiao_runtime_value_binary(ptr %t23, ptr %t24, ptr %t25, ptr %t26)
  %t28 = icmp eq i32 %t27, 0
  br i1 %t28, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 82, i64 92)
  br label %dynamic.binary.fail11
abi.ok13:
  %t29 = load %xiao.value, ptr %t26
  store %xiao.value %t17, ptr %t30
  call void @xiao_runtime_value_release_strong(ptr %t30)
  store %xiao.value %t18, ptr %t31
  call void @xiao_runtime_value_release_strong(ptr %t31)
  br label %dynamic.binary.continue12
dynamic.binary.fail11:
  store %xiao.value %t18, ptr %t32
  call void @xiao_runtime_value_release_strong(ptr %t32)
  br label %dynamic.binary.left.fail10
dynamic.binary.left.fail10:
  store %xiao.value %t17, ptr %t33
  call void @xiao_runtime_value_release_strong(ptr %t33)
  br label %xiao.fn.error
dynamic.binary.continue12:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t29, ptr %slot0
  br label %dynamic.if.merge7
dynamic.if.next6:
  br label %dynamic.if.merge7
dynamic.if.merge7:
  store %xiao.value zeroinitializer, ptr %t34
  %t35 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t34)
  %t36 = icmp eq i32 %t35, 0
  br i1 %t36, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok15:
  %t37 = load %xiao.value, ptr %t34
  %t38 = extractvalue %xiao.value %t37, 0
  %t39 = icmp eq i32 %t38, 1
  br i1 %t39, label %dynamic.bool.ok17, label %xiao.fn.error
dynamic.bool.ok17:
  %t40 = extractvalue %xiao.value %t37, 1
  %t41 = trunc i64 %t40 to i1
  store %xiao.value %t37, ptr %t42
  call void @xiao_runtime_value_release_strong(ptr %t42)
  br i1 %t41, label %dynamic.if.then18, label %dynamic.if.next19
dynamic.if.then18:
  store %xiao.value zeroinitializer, ptr %t43
  %t44 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t43)
  %t45 = icmp eq i32 %t44, 0
  br i1 %t45, label %abi.ok21, label %abi.status.fail22
abi.status.fail22:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok21:
  %t46 = load %xiao.value, ptr %t43
  store %xiao.value zeroinitializer, ptr %t48
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t48, i64 2)
  %t47 = load %xiao.value, ptr %t48
  %t49 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t50 = insertvalue %xiao.bytes zeroinitializer, ptr %t49, 0
  %t51 = insertvalue %xiao.bytes %t50, i64 3, 1
  store %xiao.bytes %t51, ptr %t52
  store %xiao.value %t46, ptr %t53
  store %xiao.value %t47, ptr %t54
  store %xiao.value zeroinitializer, ptr %t55
  %t56 = call i32 @xiao_runtime_value_binary(ptr %t52, ptr %t53, ptr %t54, ptr %t55)
  %t57 = icmp eq i32 %t56, 0
  br i1 %t57, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 124, i64 134)
  br label %dynamic.binary.fail24
abi.ok26:
  %t58 = load %xiao.value, ptr %t55
  store %xiao.value %t46, ptr %t59
  call void @xiao_runtime_value_release_strong(ptr %t59)
  store %xiao.value %t47, ptr %t60
  call void @xiao_runtime_value_release_strong(ptr %t60)
  br label %dynamic.binary.continue25
dynamic.binary.fail24:
  store %xiao.value %t47, ptr %t61
  call void @xiao_runtime_value_release_strong(ptr %t61)
  br label %dynamic.binary.left.fail23
dynamic.binary.left.fail23:
  store %xiao.value %t46, ptr %t62
  call void @xiao_runtime_value_release_strong(ptr %t62)
  br label %xiao.fn.error
dynamic.binary.continue25:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t58, ptr %slot0
  br label %dynamic.if.merge20
dynamic.if.next19:
  br label %dynamic.if.merge20
dynamic.if.merge20:
  store %xiao.value zeroinitializer, ptr %t63
  %t64 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t63)
  %t65 = icmp eq i32 %t64, 0
  br i1 %t65, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok28:
  %t66 = load %xiao.value, ptr %t63
  %t67 = extractvalue %xiao.value %t66, 0
  %t68 = icmp eq i32 %t67, 1
  br i1 %t68, label %dynamic.bool.ok30, label %xiao.fn.error
dynamic.bool.ok30:
  %t69 = extractvalue %xiao.value %t66, 1
  %t70 = trunc i64 %t69 to i1
  store %xiao.value %t66, ptr %t71
  call void @xiao_runtime_value_release_strong(ptr %t71)
  br i1 %t70, label %dynamic.if.then31, label %dynamic.if.next32
dynamic.if.then31:
  store %xiao.value zeroinitializer, ptr %t72
  %t73 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t72)
  %t74 = icmp eq i32 %t73, 0
  br i1 %t74, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok34:
  %t75 = load %xiao.value, ptr %t72
  store %xiao.value zeroinitializer, ptr %t77
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t77, i64 3)
  %t76 = load %xiao.value, ptr %t77
  %t78 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t79 = insertvalue %xiao.bytes zeroinitializer, ptr %t78, 0
  %t80 = insertvalue %xiao.bytes %t79, i64 3, 1
  store %xiao.bytes %t80, ptr %t81
  store %xiao.value %t75, ptr %t82
  store %xiao.value %t76, ptr %t83
  store %xiao.value zeroinitializer, ptr %t84
  %t85 = call i32 @xiao_runtime_value_binary(ptr %t81, ptr %t82, ptr %t83, ptr %t84)
  %t86 = icmp eq i32 %t85, 0
  br i1 %t86, label %abi.ok39, label %abi.status.fail40
abi.status.fail40:
  call i32 @xiao_runtime_error_attach_span(i64 166, i64 176)
  br label %dynamic.binary.fail37
abi.ok39:
  %t87 = load %xiao.value, ptr %t84
  store %xiao.value %t75, ptr %t88
  call void @xiao_runtime_value_release_strong(ptr %t88)
  store %xiao.value %t76, ptr %t89
  call void @xiao_runtime_value_release_strong(ptr %t89)
  br label %dynamic.binary.continue38
dynamic.binary.fail37:
  store %xiao.value %t76, ptr %t90
  call void @xiao_runtime_value_release_strong(ptr %t90)
  br label %dynamic.binary.left.fail36
dynamic.binary.left.fail36:
  store %xiao.value %t75, ptr %t91
  call void @xiao_runtime_value_release_strong(ptr %t91)
  br label %xiao.fn.error
dynamic.binary.continue38:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t87, ptr %slot0
  br label %dynamic.if.merge33
dynamic.if.next32:
  br label %dynamic.if.merge33
dynamic.if.merge33:
  store %xiao.value zeroinitializer, ptr %t92
  %t93 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t92)
  %t94 = icmp eq i32 %t93, 0
  br i1 %t94, label %abi.ok41, label %abi.status.fail42
abi.status.fail42:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok41:
  %t95 = load %xiao.value, ptr %t92
  %t96 = extractvalue %xiao.value %t95, 0
  %t97 = icmp eq i32 %t96, 1
  br i1 %t97, label %dynamic.bool.ok43, label %xiao.fn.error
dynamic.bool.ok43:
  %t98 = extractvalue %xiao.value %t95, 1
  %t99 = trunc i64 %t98 to i1
  store %xiao.value %t95, ptr %t100
  call void @xiao_runtime_value_release_strong(ptr %t100)
  br i1 %t99, label %dynamic.if.then44, label %dynamic.if.next45
dynamic.if.then44:
  store %xiao.value zeroinitializer, ptr %t101
  %t102 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t101)
  %t103 = icmp eq i32 %t102, 0
  br i1 %t103, label %abi.ok47, label %abi.status.fail48
abi.status.fail48:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok47:
  %t104 = load %xiao.value, ptr %t101
  store %xiao.value zeroinitializer, ptr %t106
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t106, i64 4)
  %t105 = load %xiao.value, ptr %t106
  %t107 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t108 = insertvalue %xiao.bytes zeroinitializer, ptr %t107, 0
  %t109 = insertvalue %xiao.bytes %t108, i64 3, 1
  store %xiao.bytes %t109, ptr %t110
  store %xiao.value %t104, ptr %t111
  store %xiao.value %t105, ptr %t112
  store %xiao.value zeroinitializer, ptr %t113
  %t114 = call i32 @xiao_runtime_value_binary(ptr %t110, ptr %t111, ptr %t112, ptr %t113)
  %t115 = icmp eq i32 %t114, 0
  br i1 %t115, label %abi.ok52, label %abi.status.fail53
abi.status.fail53:
  call i32 @xiao_runtime_error_attach_span(i64 208, i64 218)
  br label %dynamic.binary.fail50
abi.ok52:
  %t116 = load %xiao.value, ptr %t113
  store %xiao.value %t104, ptr %t117
  call void @xiao_runtime_value_release_strong(ptr %t117)
  store %xiao.value %t105, ptr %t118
  call void @xiao_runtime_value_release_strong(ptr %t118)
  br label %dynamic.binary.continue51
dynamic.binary.fail50:
  store %xiao.value %t105, ptr %t119
  call void @xiao_runtime_value_release_strong(ptr %t119)
  br label %dynamic.binary.left.fail49
dynamic.binary.left.fail49:
  store %xiao.value %t104, ptr %t120
  call void @xiao_runtime_value_release_strong(ptr %t120)
  br label %xiao.fn.error
dynamic.binary.continue51:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t116, ptr %slot0
  br label %dynamic.if.merge46
dynamic.if.next45:
  br label %dynamic.if.merge46
dynamic.if.merge46:
  store %xiao.value zeroinitializer, ptr %t121
  %t122 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t121)
  %t123 = icmp eq i32 %t122, 0
  br i1 %t123, label %abi.ok54, label %abi.status.fail55
abi.status.fail55:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok54:
  %t124 = load %xiao.value, ptr %t121
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t124, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t125 = call i32 @xiao_runtime_error_class()
  %t126 = icmp eq i32 %t125, 0
  br i1 %t126, label %abi.ok56, label %abi.status.fail57
abi.status.fail57:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 241)
  br label %xiao.fn.error
abi.ok56:
  %t127 = load ptr, ptr %xiao.return.source
  %t128 = icmp ne ptr %t127, null
  br i1 %t128, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t129 = load i1, ptr %xiao.return.temporary
  br i1 %t129, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t130 = call i32 @xiao_runtime_value_copy(ptr %t127, ptr %xiao.function.result)
  %t131 = icmp eq i32 %t130, 0
  br i1 %t131, label %abi.ok58, label %abi.status.fail59
abi.status.fail59:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok58:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t132 = load %xiao.value, ptr %t127
  store %xiao.value %t132, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t127
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t133 = call i32 @xiao_runtime_error_class()
  %t134 = icmp eq i32 %t133, 0
  br i1 %t134, label %abi.ok60, label %abi.status.fail61
abi.status.fail61:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 241)
  br label %xiao.fn.error
abi.ok60:
  ret void
xiao.fn.error:
  %t135 = call i32 @xiao_runtime_error_class()
  %t136 = icmp eq i32 %t135, 2
  br i1 %t136, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t137 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t138 = insertvalue %xiao.bytes zeroinitializer, ptr %t137, 0
  %t139 = insertvalue %xiao.bytes %t138, i64 5, 1
  store %xiao.bytes %t139, ptr %t140
  %t141 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t142 = insertvalue %xiao.bytes zeroinitializer, ptr %t141, 0
  %t143 = insertvalue %xiao.bytes %t142, i64 12, 1
  store %xiao.bytes %t143, ptr %t144
  call void @xiao_runtime_error_push_native_frame(ptr %t140, ptr %t144, i64 0, i64 241)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

