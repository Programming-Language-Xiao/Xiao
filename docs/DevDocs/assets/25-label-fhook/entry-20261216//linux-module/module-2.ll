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
declare i32 @xiao_runtime_error_raise_numeric(i32, ptr, i64, ptr, i64, i64, i64)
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
  %slot0 = alloca %xiao.value
  %t7 = alloca %xiao.value
  %t11 = alloca %xiao.value, i64 1
  %t15 = alloca %xiao.value
  %t17 = alloca %xiao.value
  %t22 = alloca %xiao.value, i64 1
  %t26 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t31 = alloca %xiao.value, i64 1
  %t35 = alloca %xiao.value
  %t37 = alloca %xiao.value
  %t38 = alloca %xiao.value
  %t42 = alloca %xiao.value, i64 1
  %t46 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t51 = alloca %xiao.value, i64 1
  %t55 = alloca %xiao.value
  %t57 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 92)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  br label %dynamic.call.arguments.ready3
dynamic.call.arguments.fail2:
  br label %xiao.error.terminal
dynamic.call.arguments.ready3:
  store %xiao.value zeroinitializer, ptr %t7
  call void @xiao.fn.78ab293b37098ed2(ptr %t7)
  %t8 = call i32 @xiao_runtime_error_class()
  %t9 = icmp eq i32 %t8, 0
  br i1 %t9, label %dynamic.call.ok4, label %dynamic.call.fail5
dynamic.call.fail5:
  br label %xiao.error.terminal
dynamic.call.ok4:
  %t10 = load %xiao.value, ptr %t7
  %t12 = getelementptr inbounds %xiao.value, ptr %t11, i64 0
  store %xiao.value %t10, ptr %t12
  %t13 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t11, i64 1, i64 127)
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 70, i64 80)
  br label %xiao.error.terminal
abi.ok6:
  store %xiao.value %t10, ptr %t15
  call void @xiao_runtime_value_release_strong(ptr %t15)
  %t16 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t16, ptr %t17
  call void @xiao_runtime_value_release_strong(ptr %t17)
  %t18 = load atomic i64, ptr @xiao.hook.971cf87f991a4f41 monotonic, align 8
  %t19 = icmp ne i64 %t18, 0
  %t20 = zext i1 %t19 to i8
  %t21 = call %xiao.value @xiao_runtime_value_bool(i8 %t20)
  %t23 = getelementptr inbounds %xiao.value, ptr %t22, i64 0
  store %xiao.value %t21, ptr %t23
  %t24 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t22, i64 1, i64 127)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 36)
  br label %xiao.error.terminal
abi.ok8:
  store %xiao.value %t21, ptr %t26
  call void @xiao_runtime_value_release_strong(ptr %t26)
  %t27 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t27, ptr %t28
  call void @xiao_runtime_value_release_strong(ptr %t28)
  %t29 = load atomic i64, ptr @xiao.hook.65da5343a453d44a monotonic, align 8
  %t30 = call %xiao.value @xiao_runtime_value_int(i64 %t29)
  %t32 = getelementptr inbounds %xiao.value, ptr %t31, i64 0
  store %xiao.value %t30, ptr %t32
  %t33 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t31, i64 1, i64 127)
  %t34 = icmp eq i32 %t33, 0
  br i1 %t34, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 37, i64 57)
  br label %xiao.error.terminal
abi.ok10:
  store %xiao.value %t30, ptr %t35
  call void @xiao_runtime_value_release_strong(ptr %t35)
  %t36 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t36, ptr %t37
  call void @xiao_runtime_value_release_strong(ptr %t37)
  br label %dynamic.call.arguments.ready13
dynamic.call.arguments.fail12:
  br label %xiao.error.terminal
dynamic.call.arguments.ready13:
  store %xiao.value zeroinitializer, ptr %t38
  call void @xiao.fn.78ab293b37098ed2(ptr %t38)
  %t39 = call i32 @xiao_runtime_error_class()
  %t40 = icmp eq i32 %t39, 0
  br i1 %t40, label %dynamic.call.ok14, label %dynamic.call.fail15
dynamic.call.fail15:
  br label %xiao.error.terminal
dynamic.call.ok14:
  %t41 = load %xiao.value, ptr %t38
  %t43 = getelementptr inbounds %xiao.value, ptr %t42, i64 0
  store %xiao.value %t41, ptr %t43
  %t44 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t42, i64 1, i64 127)
  %t45 = icmp eq i32 %t44, 0
  br i1 %t45, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 58, i64 70)
  br label %xiao.error.terminal
abi.ok16:
  store %xiao.value %t41, ptr %t46
  call void @xiao_runtime_value_release_strong(ptr %t46)
  %t47 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t47, ptr %t48
  call void @xiao_runtime_value_release_strong(ptr %t48)
  %t49 = load atomic i64, ptr @xiao.hook.65da5343a453d44a monotonic, align 8
  %t50 = call %xiao.value @xiao_runtime_value_int(i64 %t49)
  %t52 = getelementptr inbounds %xiao.value, ptr %t51, i64 0
  store %xiao.value %t50, ptr %t52
  %t53 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t51, i64 1, i64 127)
  %t54 = icmp eq i32 %t53, 0
  br i1 %t54, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 71, i64 91)
  br label %xiao.error.terminal
abi.ok18:
  store %xiao.value %t50, ptr %t55
  call void @xiao_runtime_value_release_strong(ptr %t55)
  %t56 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t56, ptr %t57
  call void @xiao_runtime_value_release_strong(ptr %t57)
  %t58 = call i32 @xiao_runtime_error_class()
  %t59 = icmp eq i32 %t58, 0
  br i1 %t59, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 92)
  br label %xiao.error.terminal
abi.ok20:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t60 = call i32 @xiao_runtime_error_class()
  %t61 = icmp eq i32 %t60, 2
  br i1 %t61, label %xiao.error.report22, label %xiao.error.unmatched23
xiao.error.unmatched23:
  br label %xiao.error.report22
xiao.error.report22:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t62 = call i32 @xiao_runtime_error_exit_code()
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
  %t1 = call %xiao.value @xiao_runtime_value_int(i64 %t0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t1, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t2 = call i32 @xiao_runtime_error_class()
  %t3 = icmp eq i32 %t2, 0
  br i1 %t3, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 70)
  br label %xiao.fn.error
abi.ok6:
  %t4 = load ptr, ptr %xiao.return.source
  %t5 = icmp ne ptr %t4, null
  br i1 %t5, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t6 = load i1, ptr %xiao.return.temporary
  br i1 %t6, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t7 = call i32 @xiao_runtime_value_copy(ptr %t4, ptr %xiao.function.result)
  %t8 = icmp eq i32 %t7, 0
  br i1 %t8, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 92)
  br label %xiao.fn.error
abi.ok8:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t9 = load %xiao.value, ptr %t4
  store %xiao.value %t9, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t4
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t10 = call i32 @xiao_runtime_error_class()
  %t11 = icmp eq i32 %t10, 0
  br i1 %t11, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 70)
  br label %xiao.fn.error
abi.ok10:
  ret void
xiao.fn.error:
  %t12 = call i32 @xiao_runtime_error_class()
  %t13 = icmp eq i32 %t12, 2
  br i1 %t13, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t14 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t15 = insertvalue %xiao.bytes zeroinitializer, ptr %t14, 0
  %t16 = insertvalue %xiao.bytes %t15, i64 3, 1
  %t17 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t18 = insertvalue %xiao.bytes zeroinitializer, ptr %t17, 0
  %t19 = insertvalue %xiao.bytes %t18, i64 1, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t16, %xiao.bytes %t19, i64 32, i64 70)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

