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

; xiao.source-map statement 0..12
; xiao.source-map if 13..61
; xiao.source-map statement 25..33
; xiao.source-map statement 52..60
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"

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
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.bytes
  %t9 = alloca %xiao.value
  %t10 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t20 = alloca %xiao.value
  %t21 = alloca %xiao.value, i64 1
  %t25 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t37 = alloca %xiao.value
  %t40 = alloca %xiao.value
  %t41 = alloca %xiao.value, i64 1
  %t45 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t48 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 61)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t9
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t9, i8 0)
  %t8 = load %xiao.value, ptr %t9
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t8, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t10
  %t11 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t10)
  %t12 = icmp eq i32 %t11, 0
  br i1 %t12, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 61)
  br label %xiao.error.terminal
abi.ok2:
  %t13 = load %xiao.value, ptr %t10
  %t14 = extractvalue %xiao.value %t13, 0
  %t15 = icmp eq i32 %t14, 1
  br i1 %t15, label %dynamic.bool.ok4, label %xiao.error.terminal
dynamic.bool.ok4:
  %t16 = extractvalue %xiao.value %t13, 1
  %t17 = trunc i64 %t16 to i1
  store %xiao.value %t13, ptr %t18
  call void @xiao_runtime_value_release_strong(ptr %t18)
  br i1 %t17, label %dynamic.if.then5, label %dynamic.if.next6
dynamic.if.then5:
  store %xiao.value zeroinitializer, ptr %t20
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t20, i64 0)
  %t19 = load %xiao.value, ptr %t20
  %t22 = getelementptr inbounds %xiao.value, ptr %t21, i64 0
  store %xiao.value %t19, ptr %t22
  %t23 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t21, i64 1, i64 127)
  %t24 = icmp eq i32 %t23, 0
  br i1 %t24, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 25, i64 33)
  br label %xiao.error.terminal
abi.ok8:
  store %xiao.value %t19, ptr %t25
  call void @xiao_runtime_value_release_strong(ptr %t25)
  store %xiao.value zeroinitializer, ptr %t27
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t27)
  %t26 = load %xiao.value, ptr %t27
  store %xiao.value %t26, ptr %t28
  call void @xiao_runtime_value_release_strong(ptr %t28)
  br label %dynamic.if.merge7
dynamic.if.next6:
  store %xiao.value zeroinitializer, ptr %t29
  %t30 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t29)
  %t31 = icmp eq i32 %t30, 0
  br i1 %t31, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 61)
  br label %xiao.error.terminal
abi.ok10:
  %t32 = load %xiao.value, ptr %t29
  %t33 = extractvalue %xiao.value %t32, 0
  %t34 = icmp eq i32 %t33, 1
  br i1 %t34, label %dynamic.bool.ok12, label %xiao.error.terminal
dynamic.bool.ok12:
  %t35 = extractvalue %xiao.value %t32, 1
  %t36 = trunc i64 %t35 to i1
  store %xiao.value %t32, ptr %t37
  call void @xiao_runtime_value_release_strong(ptr %t37)
  %t38 = xor i1 %t36, true
  br i1 %t38, label %dynamic.elif.then13, label %dynamic.elif.next14
dynamic.elif.then13:
  store %xiao.value zeroinitializer, ptr %t40
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t40, i64 1)
  %t39 = load %xiao.value, ptr %t40
  %t42 = getelementptr inbounds %xiao.value, ptr %t41, i64 0
  store %xiao.value %t39, ptr %t42
  %t43 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t41, i64 1, i64 127)
  %t44 = icmp eq i32 %t43, 0
  br i1 %t44, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 52, i64 60)
  br label %xiao.error.terminal
abi.ok15:
  store %xiao.value %t39, ptr %t45
  call void @xiao_runtime_value_release_strong(ptr %t45)
  store %xiao.value zeroinitializer, ptr %t47
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t47)
  %t46 = load %xiao.value, ptr %t47
  store %xiao.value %t46, ptr %t48
  call void @xiao_runtime_value_release_strong(ptr %t48)
  br label %dynamic.if.merge7
dynamic.elif.next14:
  br label %dynamic.if.merge7
dynamic.if.merge7:
  %t49 = call i32 @xiao_runtime_error_class()
  %t50 = icmp eq i32 %t49, 0
  br i1 %t50, label %abi.ok17, label %abi.status.fail18
abi.status.fail18:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 61)
  br label %xiao.error.terminal
abi.ok17:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t51 = call i32 @xiao_runtime_error_class()
  %t52 = icmp eq i32 %t51, 2
  br i1 %t52, label %xiao.error.report19, label %xiao.error.unmatched20
xiao.error.unmatched20:
  br label %xiao.error.report19
xiao.error.report19:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t53 = call i32 @xiao_runtime_error_exit_code()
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

