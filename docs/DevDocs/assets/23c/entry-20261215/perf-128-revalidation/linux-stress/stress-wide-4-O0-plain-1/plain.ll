; Xiao N0-B LLVM dynamic module
; target = x86_64-unknown-linux-gnu
target triple = "x86_64-unknown-linux-gnu"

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

declare %xiao.value @xiao_runtime_error_new(%xiao.bytes, %xiao.bytes, %xiao.bytes, ptr)
declare %xiao.value @xiao_runtime_error_new_values(%xiao.bytes, ptr, ptr, ptr)
declare %xiao.value @xiao_runtime_input_with_capabilities(ptr, i8, i64)
declare %xiao.value @xiao_runtime_process_spawn_with_capabilities(ptr, i64)
declare %xiao.value @xiao_runtime_process_wait_with_capabilities(ptr, i64)
declare %xiao.value @xiao_runtime_resource_open_directory_with_capabilities(ptr, i64)
declare %xiao.value @xiao_runtime_resource_open_file_with_capabilities(ptr, i64)
declare %xiao.value @xiao_runtime_resource_read_text_with_capabilities(ptr, i64)
declare %xiao.value @xiao_runtime_value_array(ptr)
declare %xiao.value @xiao_runtime_value_array_owned(ptr)
declare %xiao.value @xiao_runtime_value_bool(i8)
declare %xiao.value @xiao_runtime_value_dict(ptr, i32)
declare %xiao.value @xiao_runtime_value_dict_owned(ptr, i32)
declare %xiao.value @xiao_runtime_value_float(double)
declare %xiao.value @xiao_runtime_value_int(i64)
declare %xiao.value @xiao_runtime_value_lfloat(ptr)
declare %xiao.value @xiao_runtime_value_lfloat_owned(ptr)
declare %xiao.value @xiao_runtime_value_lint(ptr)
declare %xiao.value @xiao_runtime_value_lint_owned(ptr)
declare %xiao.value @xiao_runtime_value_none()
declare %xiao.value @xiao_runtime_value_set(ptr)
declare %xiao.value @xiao_runtime_value_set_owned(ptr)
declare %xiao.value @xiao_runtime_value_sfloat(float)
declare %xiao.value @xiao_runtime_value_sint(i32)
declare %xiao.value @xiao_runtime_value_str(ptr)
declare %xiao.value @xiao_runtime_value_str_owned(ptr)
declare %xiao.value @xiao_runtime_value_table(ptr)
declare %xiao.value @xiao_runtime_value_table_owned(ptr)
declare %xiao.value @xiao_runtime_value_tuple(ptr)
declare %xiao.value @xiao_runtime_value_tuple_owned(ptr)
declare i32 @xiao_runtime_abi_is_compatible(i32, i32)
declare i32 @xiao_runtime_array_new(ptr, i64, ptr)
declare i32 @xiao_runtime_array_push(ptr, ptr)
declare i32 @xiao_runtime_concurrency_call(%xiao.bytes, ptr, i64, ptr)
declare i32 @xiao_runtime_concurrency_call_with_entry(%xiao.bytes, ptr, ptr, ptr, i64, ptr)
declare i32 @xiao_runtime_concurrency_cancellation_check(%xiao.bytes)
declare i32 @xiao_runtime_concurrency_finish()
declare i32 @xiao_runtime_dict_get(ptr, %xiao.bytes, ptr)
declare i32 @xiao_runtime_dict_new(i32, ptr, ptr, i64, ptr)
declare i32 @xiao_runtime_dynamic_check(%xiao.bytes, ptr)
declare i32 @xiao_runtime_dynamic_member_get(ptr, %xiao.bytes, ptr)
declare i32 @xiao_runtime_error_attach_span(i64, i64)
declare i32 @xiao_runtime_error_checkpoint_finish()
declare i32 @xiao_runtime_error_class()
declare i32 @xiao_runtime_error_code(ptr, ptr)
declare i32 @xiao_runtime_error_exit_code()
declare i32 @xiao_runtime_error_matches(%xiao.bytes)
declare i32 @xiao_runtime_error_raise_value(ptr, ptr)
declare i32 @xiao_runtime_error_take(ptr)
declare i32 @xiao_runtime_language_context_set(%xiao.bytes)
declare i32 @xiao_runtime_lfloat_divide(ptr, ptr, ptr, ptr, ptr)
declare i32 @xiao_runtime_print_values_with_capabilities(ptr, i64, i64)
declare i32 @xiao_runtime_process_close_with_capabilities(ptr, i64)
declare i32 @xiao_runtime_random_seed(ptr)
declare i32 @xiao_runtime_resource_close_with_capabilities(ptr, i64)
declare i32 @xiao_runtime_set_add(ptr, ptr)
declare i32 @xiao_runtime_set_new(ptr, i64, ptr)
declare i32 @xiao_runtime_set_remove(ptr, ptr, ptr)
declare i32 @xiao_runtime_string_new(%xiao.bytes, ptr)
declare i32 @xiao_runtime_table_call(ptr, %xiao.bytes, i64, ptr, i64, ptr)
declare i32 @xiao_runtime_table_get(ptr, %xiao.bytes, ptr)
declare i32 @xiao_runtime_table_get_value(ptr, %xiao.bytes, ptr)
declare i32 @xiao_runtime_table_new(ptr, ptr)
declare i32 @xiao_runtime_table_new_v2(ptr, ptr)
declare i32 @xiao_runtime_table_new_v2_with_args(ptr, ptr, i64, ptr)
declare i32 @xiao_runtime_table_set(ptr, %xiao.bytes, ptr)
declare i32 @xiao_runtime_table_set_value(ptr, %xiao.bytes, ptr)
declare i32 @xiao_runtime_tuple_new(ptr, i64, ptr)
declare i32 @xiao_runtime_value_binary(%xiao.bytes, ptr, ptr, ptr)
declare i32 @xiao_runtime_value_cast(%xiao.bytes, ptr, ptr)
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
declare i32 @xiao_runtime_value_unary(%xiao.bytes, ptr, ptr)
declare ptr @llvm.stacksave()
declare void @llvm.stackrestore(ptr)
declare void @llvm.trap()
declare void @xiao_runtime_concurrency_entry_begin()
declare void @xiao_runtime_error_checkpoint_begin()
declare void @xiao_runtime_error_checkpoint_discard()
declare void @xiao_runtime_error_checkpoint_reset()
declare void @xiao_runtime_error_clear()
declare void @xiao_runtime_error_push_native_frame(%xiao.bytes, %xiao.bytes, i64, i64)
declare void @xiao_runtime_error_report()
declare void @xiao_runtime_fatal_abi()
declare void @xiao_runtime_release(ptr)
declare void @xiao_runtime_release_trace_begin()
declare void @xiao_runtime_release_trace_flush()
declare void @xiao_runtime_value_release_any(ptr)
declare void @xiao_runtime_value_release_strong(ptr)

define void @xiao_entry() {
entry:
  %xiao.generated.site0 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t7 = alloca %xiao.value, i64 1
  %t10 = alloca ptr
  %t13 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t23 = alloca i64
  %t27 = alloca i64
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t39 = alloca %xiao.value, i64 1
  %t43 = alloca %xiao.value
  %t45 = alloca %xiao.value
  %t51 = alloca %xiao.value
  %t53 = alloca %xiao.value
  %t57 = alloca %xiao.value, i64 1
  %t61 = alloca %xiao.value
  %t63 = alloca %xiao.value
  %t64 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t70 = alloca %xiao.value, i64 1
  %t74 = alloca %xiao.value
  %t76 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.generated.site0
  call void @xiao_runtime_error_checkpoint_reset()
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_release_trace_begin()
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes0, i64 0, i64 0
  %t1 = insertvalue %xiao.bytes zeroinitializer, ptr %t0, 0
  %t2 = insertvalue %xiao.bytes %t1, i64 5, 1
  %t3 = call i32 @xiao_runtime_language_context_set(%xiao.bytes %t2)
  %t4 = icmp eq i32 %t3, 0
  br i1 %t4, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t8 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t9 = getelementptr %xiao.value, ptr %t7, i64 0
  store %xiao.value %t8, ptr %t9
  store ptr null, ptr %t10
  %t11 = call i32 @xiao_runtime_array_new(ptr %t7, i64 1, ptr %t10)
  %t12 = icmp eq i32 %t11, 0
  br i1 %t12, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.error.terminal
abi.ok2:
  store %xiao.value %t8, ptr %t13
  call void @xiao_runtime_value_release_strong(ptr %t13)
  %t14 = load ptr, ptr %t10
  %t15 = call %xiao.value @xiao_runtime_value_array_owned(ptr %t14)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  store %xiao.value %t15, ptr %xiao.generated.site0
  %t16 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t17 = insertvalue %xiao.bytes zeroinitializer, ptr %t16, 0
  %t18 = insertvalue %xiao.bytes %t17, i64 8, 1
  store %xiao.value %t15, ptr %t19
  %t20 = call i32 @xiao_runtime_dynamic_check(%xiao.bytes %t18, ptr %t19)
  %t21 = icmp eq i32 %t20, 0
  br i1 %t21, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 255, i64 258)
  br label %dynamic.for.fail4
abi.ok6:
  store %xiao.value %t15, ptr %t22
  store i64 0, ptr %t23
  %t24 = call i32 @xiao_runtime_value_iter_len(ptr %t22, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 255, i64 258)
  br label %dynamic.for.fail4
abi.ok8:
  %t26 = load i64, ptr %t23
  store i64 0, ptr %t27
  br label %dynamic.for.cond10
dynamic.for.cond10:
  %t28 = load i64, ptr %t27
  %t29 = icmp ult i64 %t28, %t26
  br i1 %t29, label %dynamic.for.body11, label %dynamic.for.end13
dynamic.for.body11:
  store %xiao.value %t15, ptr %t30
  store %xiao.value zeroinitializer, ptr %t31
  %t32 = call i32 @xiao_runtime_value_iter_get(ptr %t30, i64 %t28, ptr %t31)
  %t33 = icmp eq i32 %t32, 0
  br i1 %t33, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 245, i64 251)
  br label %dynamic.for.fail4
abi.ok14:
  %t34 = load %xiao.value, ptr %t31
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t34, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t35
  %t36 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t35)
  %t37 = icmp eq i32 %t36, 0
  br i1 %t37, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %dynamic.for.fail4
abi.ok16:
  %t38 = load %xiao.value, ptr %t35
  %t40 = getelementptr inbounds %xiao.value, ptr %t39, i64 0
  store %xiao.value %t38, ptr %t40
  %t41 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t39, i64 1, i64 127)
  %t42 = icmp eq i32 %t41, 0
  br i1 %t42, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 264, i64 277)
  br label %dynamic.for.fail4
abi.ok18:
  store %xiao.value %t38, ptr %t43
  call void @xiao_runtime_value_release_strong(ptr %t43)
  %t44 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t44, ptr %t45
  call void @xiao_runtime_value_release_strong(ptr %t45)
  br label %dynamic.for.advance12
dynamic.for.advance12:
  %t46 = add i64 %t28, 1
  store i64 %t46, ptr %t27
  br label %dynamic.for.cond10
dynamic.for.end13:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %dynamic.for.continue5
dynamic.for.fail4:
  %t47 = call i32 @xiao_runtime_error_class()
  %t48 = icmp eq i32 %t47, 2
  br i1 %t48, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable21
dynamic.error-cleanup.recoverable21:
  br label %dynamic.for.source-cleanup20
dynamic.for.source-cleanup20:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.terminal
dynamic.for.continue5:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t49 = call i32 @xiao_runtime_error_class()
  %t50 = icmp eq i32 %t49, 0
  br i1 %t50, label %abi.error.ok22, label %abi.error.fail23
abi.error.fail23:
  call i32 @xiao_runtime_error_attach_span(i64 241, i64 279)
  br label %xiao.error.terminal
abi.error.ok22:
  store %xiao.value zeroinitializer, ptr %t51
  %t52 = call %xiao.value @xiao_runtime_value_bool(i8 0)
  store %xiao.value %t52, ptr %t51
  br label %dynamic.call.arguments.ready25
dynamic.call.arguments.fail24:
  call void @xiao_runtime_value_release_strong(ptr %t51)
  br label %xiao.error.terminal
dynamic.call.arguments.ready25:
  store %xiao.value zeroinitializer, ptr %t53
  call void @xiao.fn.3efc43584e2f5c7f(ptr %t53, ptr %t51)
  call void @xiao_runtime_value_release_strong(ptr %t51)
  %t54 = call i32 @xiao_runtime_error_class()
  %t55 = icmp eq i32 %t54, 0
  br i1 %t55, label %dynamic.call.ok26, label %dynamic.call.fail27
dynamic.call.fail27:
  br label %xiao.error.terminal
dynamic.call.ok26:
  %t56 = load %xiao.value, ptr %t53
  %t58 = getelementptr inbounds %xiao.value, ptr %t57, i64 0
  store %xiao.value %t56, ptr %t58
  %t59 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t57, i64 1, i64 127)
  %t60 = icmp eq i32 %t59, 0
  br i1 %t60, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 279, i64 305)
  br label %xiao.error.terminal
abi.ok28:
  store %xiao.value %t56, ptr %t61
  call void @xiao_runtime_value_release_strong(ptr %t61)
  %t62 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t62, ptr %t63
  call void @xiao_runtime_value_release_strong(ptr %t63)
  store %xiao.value zeroinitializer, ptr %t64
  %t65 = call %xiao.value @xiao_runtime_value_bool(i8 1)
  store %xiao.value %t65, ptr %t64
  br label %dynamic.call.arguments.ready31
dynamic.call.arguments.fail30:
  call void @xiao_runtime_value_release_strong(ptr %t64)
  br label %xiao.error.terminal
dynamic.call.arguments.ready31:
  store %xiao.value zeroinitializer, ptr %t66
  call void @xiao.fn.3efc43584e2f5c7f(ptr %t66, ptr %t64)
  call void @xiao_runtime_value_release_strong(ptr %t64)
  %t67 = call i32 @xiao_runtime_error_class()
  %t68 = icmp eq i32 %t67, 0
  br i1 %t68, label %dynamic.call.ok32, label %dynamic.call.fail33
dynamic.call.fail33:
  br label %xiao.error.terminal
dynamic.call.ok32:
  %t69 = load %xiao.value, ptr %t66
  %t71 = getelementptr inbounds %xiao.value, ptr %t70, i64 0
  store %xiao.value %t69, ptr %t71
  %t72 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t70, i64 1, i64 127)
  %t73 = icmp eq i32 %t72, 0
  br i1 %t73, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 307, i64 332)
  br label %xiao.error.terminal
abi.ok34:
  store %xiao.value %t69, ptr %t74
  call void @xiao_runtime_value_release_strong(ptr %t74)
  %t75 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t75, ptr %t76
  call void @xiao_runtime_value_release_strong(ptr %t76)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t77 = call i32 @xiao_runtime_error_class()
  %t78 = icmp eq i32 %t77, 0
  br i1 %t78, label %abi.ok36, label %abi.status.fail37
abi.status.fail37:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.error.terminal
abi.ok36:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t79 = call i32 @xiao_runtime_error_class()
  %t80 = icmp eq i32 %t79, 2
  br i1 %t80, label %xiao.error.report38, label %xiao.error.unmatched39
xiao.error.unmatched39:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.report38
xiao.error.report38:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t81 = call i32 @xiao_runtime_error_exit_code()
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
  %t12 = alloca %xiao.value
  %t13 = alloca %xiao.value
  %t21 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t39 = alloca %xiao.value
  %t40 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t55 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t57 = alloca %xiao.value
  %t58 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t67 = alloca %xiao.value
  %t75 = alloca %xiao.value
  %t76 = alloca %xiao.value
  %t77 = alloca %xiao.value
  %t81 = alloca %xiao.value
  %t82 = alloca %xiao.value
  %t83 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t85 = alloca %xiao.value
  %t93 = alloca %xiao.value
  %t94 = alloca %xiao.value
  %t102 = alloca %xiao.value
  %t103 = alloca %xiao.value
  %t104 = alloca %xiao.value
  %t108 = alloca %xiao.value
  %t109 = alloca %xiao.value
  %t110 = alloca %xiao.value
  %t111 = alloca %xiao.value
  %t112 = alloca %xiao.value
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
  %t3 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t3, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t4
  %t5 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t4)
  %t6 = icmp eq i32 %t5, 0
  br i1 %t6, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok2:
  %t7 = load %xiao.value, ptr %t4
  %t8 = extractvalue %xiao.value %t7, 0
  %t9 = icmp eq i32 %t8, 1
  br i1 %t9, label %dynamic.bool.ok4, label %xiao.fn.error
dynamic.bool.ok4:
  %t10 = extractvalue %xiao.value %t7, 1
  %t11 = trunc i64 %t10 to i1
  store %xiao.value %t7, ptr %t12
  call void @xiao_runtime_value_release_strong(ptr %t12)
  br i1 %t11, label %dynamic.if.then5, label %dynamic.if.next6
dynamic.if.then5:
  store %xiao.value zeroinitializer, ptr %t13
  %t14 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t13)
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok8:
  %t16 = load %xiao.value, ptr %t13
  %t17 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t18 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t19 = insertvalue %xiao.bytes zeroinitializer, ptr %t18, 0
  %t20 = insertvalue %xiao.bytes %t19, i64 3, 1
  store %xiao.value %t16, ptr %t21
  store %xiao.value %t17, ptr %t22
  store %xiao.value zeroinitializer, ptr %t23
  %t24 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t20, ptr %t21, ptr %t22, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 82, i64 92)
  br label %dynamic.binary.fail11
abi.ok13:
  %t26 = load %xiao.value, ptr %t23
  store %xiao.value %t16, ptr %t27
  call void @xiao_runtime_value_release_strong(ptr %t27)
  store %xiao.value %t17, ptr %t28
  call void @xiao_runtime_value_release_strong(ptr %t28)
  br label %dynamic.binary.continue12
dynamic.binary.fail11:
  store %xiao.value %t17, ptr %t29
  call void @xiao_runtime_value_release_strong(ptr %t29)
  br label %dynamic.binary.left.fail10
dynamic.binary.left.fail10:
  store %xiao.value %t16, ptr %t30
  call void @xiao_runtime_value_release_strong(ptr %t30)
  br label %xiao.fn.error
dynamic.binary.continue12:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t26, ptr %slot0
  br label %dynamic.if.merge7
dynamic.if.next6:
  br label %dynamic.if.merge7
dynamic.if.merge7:
  store %xiao.value zeroinitializer, ptr %t31
  %t32 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t31)
  %t33 = icmp eq i32 %t32, 0
  br i1 %t33, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok15:
  %t34 = load %xiao.value, ptr %t31
  %t35 = extractvalue %xiao.value %t34, 0
  %t36 = icmp eq i32 %t35, 1
  br i1 %t36, label %dynamic.bool.ok17, label %xiao.fn.error
dynamic.bool.ok17:
  %t37 = extractvalue %xiao.value %t34, 1
  %t38 = trunc i64 %t37 to i1
  store %xiao.value %t34, ptr %t39
  call void @xiao_runtime_value_release_strong(ptr %t39)
  br i1 %t38, label %dynamic.if.then18, label %dynamic.if.next19
dynamic.if.then18:
  store %xiao.value zeroinitializer, ptr %t40
  %t41 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t40)
  %t42 = icmp eq i32 %t41, 0
  br i1 %t42, label %abi.ok21, label %abi.status.fail22
abi.status.fail22:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok21:
  %t43 = load %xiao.value, ptr %t40
  %t44 = call %xiao.value @xiao_runtime_value_int(i64 2)
  %t45 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t46 = insertvalue %xiao.bytes zeroinitializer, ptr %t45, 0
  %t47 = insertvalue %xiao.bytes %t46, i64 3, 1
  store %xiao.value %t43, ptr %t48
  store %xiao.value %t44, ptr %t49
  store %xiao.value zeroinitializer, ptr %t50
  %t51 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t47, ptr %t48, ptr %t49, ptr %t50)
  %t52 = icmp eq i32 %t51, 0
  br i1 %t52, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 124, i64 134)
  br label %dynamic.binary.fail24
abi.ok26:
  %t53 = load %xiao.value, ptr %t50
  store %xiao.value %t43, ptr %t54
  call void @xiao_runtime_value_release_strong(ptr %t54)
  store %xiao.value %t44, ptr %t55
  call void @xiao_runtime_value_release_strong(ptr %t55)
  br label %dynamic.binary.continue25
dynamic.binary.fail24:
  store %xiao.value %t44, ptr %t56
  call void @xiao_runtime_value_release_strong(ptr %t56)
  br label %dynamic.binary.left.fail23
dynamic.binary.left.fail23:
  store %xiao.value %t43, ptr %t57
  call void @xiao_runtime_value_release_strong(ptr %t57)
  br label %xiao.fn.error
dynamic.binary.continue25:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t53, ptr %slot0
  br label %dynamic.if.merge20
dynamic.if.next19:
  br label %dynamic.if.merge20
dynamic.if.merge20:
  store %xiao.value zeroinitializer, ptr %t58
  %t59 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t58)
  %t60 = icmp eq i32 %t59, 0
  br i1 %t60, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok28:
  %t61 = load %xiao.value, ptr %t58
  %t62 = extractvalue %xiao.value %t61, 0
  %t63 = icmp eq i32 %t62, 1
  br i1 %t63, label %dynamic.bool.ok30, label %xiao.fn.error
dynamic.bool.ok30:
  %t64 = extractvalue %xiao.value %t61, 1
  %t65 = trunc i64 %t64 to i1
  store %xiao.value %t61, ptr %t66
  call void @xiao_runtime_value_release_strong(ptr %t66)
  br i1 %t65, label %dynamic.if.then31, label %dynamic.if.next32
dynamic.if.then31:
  store %xiao.value zeroinitializer, ptr %t67
  %t68 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t67)
  %t69 = icmp eq i32 %t68, 0
  br i1 %t69, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok34:
  %t70 = load %xiao.value, ptr %t67
  %t71 = call %xiao.value @xiao_runtime_value_int(i64 3)
  %t72 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t73 = insertvalue %xiao.bytes zeroinitializer, ptr %t72, 0
  %t74 = insertvalue %xiao.bytes %t73, i64 3, 1
  store %xiao.value %t70, ptr %t75
  store %xiao.value %t71, ptr %t76
  store %xiao.value zeroinitializer, ptr %t77
  %t78 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t74, ptr %t75, ptr %t76, ptr %t77)
  %t79 = icmp eq i32 %t78, 0
  br i1 %t79, label %abi.ok39, label %abi.status.fail40
abi.status.fail40:
  call i32 @xiao_runtime_error_attach_span(i64 166, i64 176)
  br label %dynamic.binary.fail37
abi.ok39:
  %t80 = load %xiao.value, ptr %t77
  store %xiao.value %t70, ptr %t81
  call void @xiao_runtime_value_release_strong(ptr %t81)
  store %xiao.value %t71, ptr %t82
  call void @xiao_runtime_value_release_strong(ptr %t82)
  br label %dynamic.binary.continue38
dynamic.binary.fail37:
  store %xiao.value %t71, ptr %t83
  call void @xiao_runtime_value_release_strong(ptr %t83)
  br label %dynamic.binary.left.fail36
dynamic.binary.left.fail36:
  store %xiao.value %t70, ptr %t84
  call void @xiao_runtime_value_release_strong(ptr %t84)
  br label %xiao.fn.error
dynamic.binary.continue38:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t80, ptr %slot0
  br label %dynamic.if.merge33
dynamic.if.next32:
  br label %dynamic.if.merge33
dynamic.if.merge33:
  store %xiao.value zeroinitializer, ptr %t85
  %t86 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t85)
  %t87 = icmp eq i32 %t86, 0
  br i1 %t87, label %abi.ok41, label %abi.status.fail42
abi.status.fail42:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok41:
  %t88 = load %xiao.value, ptr %t85
  %t89 = extractvalue %xiao.value %t88, 0
  %t90 = icmp eq i32 %t89, 1
  br i1 %t90, label %dynamic.bool.ok43, label %xiao.fn.error
dynamic.bool.ok43:
  %t91 = extractvalue %xiao.value %t88, 1
  %t92 = trunc i64 %t91 to i1
  store %xiao.value %t88, ptr %t93
  call void @xiao_runtime_value_release_strong(ptr %t93)
  br i1 %t92, label %dynamic.if.then44, label %dynamic.if.next45
dynamic.if.then44:
  store %xiao.value zeroinitializer, ptr %t94
  %t95 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t94)
  %t96 = icmp eq i32 %t95, 0
  br i1 %t96, label %abi.ok47, label %abi.status.fail48
abi.status.fail48:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok47:
  %t97 = load %xiao.value, ptr %t94
  %t98 = call %xiao.value @xiao_runtime_value_int(i64 4)
  %t99 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t100 = insertvalue %xiao.bytes zeroinitializer, ptr %t99, 0
  %t101 = insertvalue %xiao.bytes %t100, i64 3, 1
  store %xiao.value %t97, ptr %t102
  store %xiao.value %t98, ptr %t103
  store %xiao.value zeroinitializer, ptr %t104
  %t105 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t101, ptr %t102, ptr %t103, ptr %t104)
  %t106 = icmp eq i32 %t105, 0
  br i1 %t106, label %abi.ok52, label %abi.status.fail53
abi.status.fail53:
  call i32 @xiao_runtime_error_attach_span(i64 208, i64 218)
  br label %dynamic.binary.fail50
abi.ok52:
  %t107 = load %xiao.value, ptr %t104
  store %xiao.value %t97, ptr %t108
  call void @xiao_runtime_value_release_strong(ptr %t108)
  store %xiao.value %t98, ptr %t109
  call void @xiao_runtime_value_release_strong(ptr %t109)
  br label %dynamic.binary.continue51
dynamic.binary.fail50:
  store %xiao.value %t98, ptr %t110
  call void @xiao_runtime_value_release_strong(ptr %t110)
  br label %dynamic.binary.left.fail49
dynamic.binary.left.fail49:
  store %xiao.value %t97, ptr %t111
  call void @xiao_runtime_value_release_strong(ptr %t111)
  br label %xiao.fn.error
dynamic.binary.continue51:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t107, ptr %slot0
  br label %dynamic.if.merge46
dynamic.if.next45:
  br label %dynamic.if.merge46
dynamic.if.merge46:
  store %xiao.value zeroinitializer, ptr %t112
  %t113 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t112)
  %t114 = icmp eq i32 %t113, 0
  br i1 %t114, label %abi.ok54, label %abi.status.fail55
abi.status.fail55:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok54:
  %t115 = load %xiao.value, ptr %t112
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t115, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t116 = call i32 @xiao_runtime_error_class()
  %t117 = icmp eq i32 %t116, 0
  br i1 %t117, label %abi.ok56, label %abi.status.fail57
abi.status.fail57:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 241)
  br label %xiao.fn.error
abi.ok56:
  %t118 = load ptr, ptr %xiao.return.source
  %t119 = icmp ne ptr %t118, null
  br i1 %t119, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t120 = load i1, ptr %xiao.return.temporary
  br i1 %t120, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t121 = call i32 @xiao_runtime_value_copy(ptr %t118, ptr %xiao.function.result)
  %t122 = icmp eq i32 %t121, 0
  br i1 %t122, label %abi.ok58, label %abi.status.fail59
abi.status.fail59:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 334)
  br label %xiao.fn.error
abi.ok58:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t123 = load %xiao.value, ptr %t118
  store %xiao.value %t123, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t118
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t124 = call i32 @xiao_runtime_error_class()
  %t125 = icmp eq i32 %t124, 0
  br i1 %t125, label %abi.ok60, label %abi.status.fail61
abi.status.fail61:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 241)
  br label %xiao.fn.error
abi.ok60:
  ret void
xiao.fn.error:
  %t126 = call i32 @xiao_runtime_error_class()
  %t127 = icmp eq i32 %t126, 2
  br i1 %t127, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t128 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t129 = insertvalue %xiao.bytes zeroinitializer, ptr %t128, 0
  %t130 = insertvalue %xiao.bytes %t129, i64 5, 1
  %t131 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t132 = insertvalue %xiao.bytes zeroinitializer, ptr %t131, 0
  %t133 = insertvalue %xiao.bytes %t132, i64 12, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t130, %xiao.bytes %t133, i64 0, i64 241)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

