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

; xiao.source-map statement 0..15
; xiao.source-map statement 16..36
; xiao.source-map statement 37..57
; xiao.source-map statement 58..70
; xiao.source-map statement 71..91
@xiao.hook.971cf87f991a4f41 = internal global i64 0, align 8
@xiao.hook.65da5343a453d44a = internal global i64 0, align 8
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [4 x i8] c"dep\00"
@.xiao.bytes2 = private unnamed_addr constant [2 x i8] c"f\00"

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
declare i32 @xiao_runtime_error_raise_numeric(i32, ptr, i64, ptr, i64, i64, i64)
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
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.bytes
  %t8 = alloca %xiao.value
  %t12 = alloca %xiao.value, i64 1
  %t16 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t24 = alloca %xiao.value
  %t25 = alloca %xiao.value, i64 1
  %t29 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t32 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t36 = alloca %xiao.value, i64 1
  %t40 = alloca %xiao.value
  %t42 = alloca %xiao.value
  %t43 = alloca %xiao.value
  %t44 = alloca %xiao.value
  %t48 = alloca %xiao.value, i64 1
  %t52 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t55 = alloca %xiao.value
  %t58 = alloca %xiao.value
  %t59 = alloca %xiao.value, i64 1
  %t63 = alloca %xiao.value
  %t65 = alloca %xiao.value
  %t66 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 92)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  br label %dynamic.call.arguments.ready3
dynamic.call.arguments.fail2:
  br label %xiao.error.terminal
dynamic.call.arguments.ready3:
  store %xiao.value zeroinitializer, ptr %t8
  call void @xiao.fn.78ab293b37098ed2(ptr %t8)
  %t9 = call i32 @xiao_runtime_error_class()
  %t10 = icmp eq i32 %t9, 0
  br i1 %t10, label %dynamic.call.ok4, label %dynamic.call.fail5
dynamic.call.fail5:
  br label %xiao.error.terminal
dynamic.call.ok4:
  %t11 = load %xiao.value, ptr %t8
  %t13 = getelementptr inbounds %xiao.value, ptr %t12, i64 0
  store %xiao.value %t11, ptr %t13
  %t14 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t12, i64 1, i64 127)
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 70, i64 80)
  br label %xiao.error.terminal
abi.ok6:
  store %xiao.value %t11, ptr %t16
  call void @xiao_runtime_value_release_strong(ptr %t16)
  store %xiao.value zeroinitializer, ptr %t18
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t18)
  %t17 = load %xiao.value, ptr %t18
  store %xiao.value %t17, ptr %t19
  call void @xiao_runtime_value_release_strong(ptr %t19)
  %t20 = load atomic i64, ptr @xiao.hook.971cf87f991a4f41 monotonic, align 8
  %t21 = icmp ne i64 %t20, 0
  %t22 = zext i1 %t21 to i8
  store %xiao.value zeroinitializer, ptr %t24
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t24, i8 %t22)
  %t23 = load %xiao.value, ptr %t24
  %t26 = getelementptr inbounds %xiao.value, ptr %t25, i64 0
  store %xiao.value %t23, ptr %t26
  %t27 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t25, i64 1, i64 127)
  %t28 = icmp eq i32 %t27, 0
  br i1 %t28, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 36)
  br label %xiao.error.terminal
abi.ok8:
  store %xiao.value %t23, ptr %t29
  call void @xiao_runtime_value_release_strong(ptr %t29)
  store %xiao.value zeroinitializer, ptr %t31
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t31)
  %t30 = load %xiao.value, ptr %t31
  store %xiao.value %t30, ptr %t32
  call void @xiao_runtime_value_release_strong(ptr %t32)
  %t33 = load atomic i64, ptr @xiao.hook.65da5343a453d44a monotonic, align 8
  store %xiao.value zeroinitializer, ptr %t35
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t35, i64 %t33)
  %t34 = load %xiao.value, ptr %t35
  %t37 = getelementptr inbounds %xiao.value, ptr %t36, i64 0
  store %xiao.value %t34, ptr %t37
  %t38 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t36, i64 1, i64 127)
  %t39 = icmp eq i32 %t38, 0
  br i1 %t39, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 37, i64 57)
  br label %xiao.error.terminal
abi.ok10:
  store %xiao.value %t34, ptr %t40
  call void @xiao_runtime_value_release_strong(ptr %t40)
  store %xiao.value zeroinitializer, ptr %t42
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t42)
  %t41 = load %xiao.value, ptr %t42
  store %xiao.value %t41, ptr %t43
  call void @xiao_runtime_value_release_strong(ptr %t43)
  br label %dynamic.call.arguments.ready13
dynamic.call.arguments.fail12:
  br label %xiao.error.terminal
dynamic.call.arguments.ready13:
  store %xiao.value zeroinitializer, ptr %t44
  call void @xiao.fn.78ab293b37098ed2(ptr %t44)
  %t45 = call i32 @xiao_runtime_error_class()
  %t46 = icmp eq i32 %t45, 0
  br i1 %t46, label %dynamic.call.ok14, label %dynamic.call.fail15
dynamic.call.fail15:
  br label %xiao.error.terminal
dynamic.call.ok14:
  %t47 = load %xiao.value, ptr %t44
  %t49 = getelementptr inbounds %xiao.value, ptr %t48, i64 0
  store %xiao.value %t47, ptr %t49
  %t50 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t48, i64 1, i64 127)
  %t51 = icmp eq i32 %t50, 0
  br i1 %t51, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 58, i64 70)
  br label %xiao.error.terminal
abi.ok16:
  store %xiao.value %t47, ptr %t52
  call void @xiao_runtime_value_release_strong(ptr %t52)
  store %xiao.value zeroinitializer, ptr %t54
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t54)
  %t53 = load %xiao.value, ptr %t54
  store %xiao.value %t53, ptr %t55
  call void @xiao_runtime_value_release_strong(ptr %t55)
  %t56 = load atomic i64, ptr @xiao.hook.65da5343a453d44a monotonic, align 8
  store %xiao.value zeroinitializer, ptr %t58
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t58, i64 %t56)
  %t57 = load %xiao.value, ptr %t58
  %t60 = getelementptr inbounds %xiao.value, ptr %t59, i64 0
  store %xiao.value %t57, ptr %t60
  %t61 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t59, i64 1, i64 127)
  %t62 = icmp eq i32 %t61, 0
  br i1 %t62, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 71, i64 91)
  br label %xiao.error.terminal
abi.ok18:
  store %xiao.value %t57, ptr %t63
  call void @xiao_runtime_value_release_strong(ptr %t63)
  store %xiao.value zeroinitializer, ptr %t65
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t65)
  %t64 = load %xiao.value, ptr %t65
  store %xiao.value %t64, ptr %t66
  call void @xiao_runtime_value_release_strong(ptr %t66)
  %t67 = call i32 @xiao_runtime_error_class()
  %t68 = icmp eq i32 %t67, 0
  br i1 %t68, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 92)
  br label %xiao.error.terminal
abi.ok20:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t69 = call i32 @xiao_runtime_error_class()
  %t70 = icmp eq i32 %t69, 2
  br i1 %t70, label %xiao.error.report22, label %xiao.error.unmatched23
xiao.error.unmatched23:
  br label %xiao.error.report22
xiao.error.report22:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t71 = call i32 @xiao_runtime_error_exit_code()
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

define void @xiao.fn.78ab293b37098ed2(ptr %xiao.function.result) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %t2 = alloca %xiao.value
  %t18 = alloca %xiao.bytes
  %t22 = alloca %xiao.bytes
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store atomic i64 1, ptr @xiao.hook.971cf87f991a4f41 monotonic, align 8
  br label %hook3.loop
hook3.loop:
  %hook3.old = load atomic i64, ptr @xiao.hook.65da5343a453d44a monotonic, align 8
  %hook3.full = icmp eq i64 %hook3.old, 9223372036854775807
  br i1 %hook3.full, label %hook.overflow4, label %hook3.try
hook3.try:
  %hook3.next = add nsw i64 %hook3.old, 1
  %hook3.pair = cmpxchg ptr @xiao.hook.65da5343a453d44a, i64 %hook3.old, i64 %hook3.next monotonic monotonic, align 8
  %hook3.ok = extractvalue { i64, i1 } %hook3.pair, 1
  br i1 %hook3.ok, label %hook3.done, label %hook3.loop
hook3.done:
  br label %hook.continue5
hook.overflow4:
  call i32 @xiao_runtime_error_raise_numeric(i32 0, ptr null, i64 0, ptr null, i64 0, i64 32, i64 70)
  br label %xiao.fn.error
hook.continue5:
  %t0 = load atomic i64, ptr @xiao.hook.65da5343a453d44a monotonic, align 8
  store %xiao.value zeroinitializer, ptr %t2
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t2, i64 %t0)
  %t1 = load %xiao.value, ptr %t2
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t1, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t3 = call i32 @xiao_runtime_error_class()
  %t4 = icmp eq i32 %t3, 0
  br i1 %t4, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 70)
  br label %xiao.fn.error
abi.ok6:
  %t5 = load ptr, ptr %xiao.return.source
  %t6 = icmp ne ptr %t5, null
  br i1 %t6, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t7 = load i1, ptr %xiao.return.temporary
  br i1 %t7, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t8 = call i32 @xiao_runtime_value_copy(ptr %t5, ptr %xiao.function.result)
  %t9 = icmp eq i32 %t8, 0
  br i1 %t9, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 92)
  br label %xiao.fn.error
abi.ok8:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t10 = load %xiao.value, ptr %t5
  store %xiao.value %t10, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t5
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t11 = call i32 @xiao_runtime_error_class()
  %t12 = icmp eq i32 %t11, 0
  br i1 %t12, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 70)
  br label %xiao.fn.error
abi.ok10:
  ret void
xiao.fn.error:
  %t13 = call i32 @xiao_runtime_error_class()
  %t14 = icmp eq i32 %t13, 2
  br i1 %t14, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t15 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t16 = insertvalue %xiao.bytes zeroinitializer, ptr %t15, 0
  %t17 = insertvalue %xiao.bytes %t16, i64 3, 1
  store %xiao.bytes %t17, ptr %t18
  %t19 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t20 = insertvalue %xiao.bytes zeroinitializer, ptr %t19, 0
  %t21 = insertvalue %xiao.bytes %t20, i64 1, 1
  store %xiao.bytes %t21, ptr %t22
  call void @xiao_runtime_error_push_native_frame(ptr %t18, ptr %t22, i64 32, i64 70)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}


@llvm.used = appending global [1 x ptr] [ptr @xiao_runtime_value_release_weak], section "llvm.metadata"
