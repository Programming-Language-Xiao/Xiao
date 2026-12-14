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
; xiao.source-map if 13..56
; xiao.source-map statement 29..37
; xiao.source-map statement 47..55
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
  %t21 = alloca %xiao.value
  %t22 = alloca %xiao.value, i64 1
  %t26 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t32 = alloca %xiao.value, i64 1
  %t36 = alloca %xiao.value
  %t38 = alloca %xiao.value
  %t39 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 56)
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 56)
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
  %t19 = xor i1 %t17, true
  br i1 %t19, label %dynamic.if.then5, label %dynamic.if.next6
dynamic.if.then5:
  store %xiao.value zeroinitializer, ptr %t21
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t21, i64 1)
  %t20 = load %xiao.value, ptr %t21
  %t23 = getelementptr inbounds %xiao.value, ptr %t22, i64 0
  store %xiao.value %t20, ptr %t23
  %t24 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t22, i64 1, i64 127)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 29, i64 37)
  br label %xiao.error.terminal
abi.ok8:
  store %xiao.value %t20, ptr %t26
  call void @xiao_runtime_value_release_strong(ptr %t26)
  store %xiao.value zeroinitializer, ptr %t28
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t28)
  %t27 = load %xiao.value, ptr %t28
  store %xiao.value %t27, ptr %t29
  call void @xiao_runtime_value_release_strong(ptr %t29)
  br label %dynamic.if.merge7
dynamic.if.next6:
  store %xiao.value zeroinitializer, ptr %t31
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t31, i64 0)
  %t30 = load %xiao.value, ptr %t31
  %t33 = getelementptr inbounds %xiao.value, ptr %t32, i64 0
  store %xiao.value %t30, ptr %t33
  %t34 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t32, i64 1, i64 127)
  %t35 = icmp eq i32 %t34, 0
  br i1 %t35, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 47, i64 55)
  br label %xiao.error.terminal
abi.ok10:
  store %xiao.value %t30, ptr %t36
  call void @xiao_runtime_value_release_strong(ptr %t36)
  store %xiao.value zeroinitializer, ptr %t38
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t38)
  %t37 = load %xiao.value, ptr %t38
  store %xiao.value %t37, ptr %t39
  call void @xiao_runtime_value_release_strong(ptr %t39)
  br label %dynamic.if.merge7
dynamic.if.merge7:
  %t40 = call i32 @xiao_runtime_error_class()
  %t41 = icmp eq i32 %t40, 0
  br i1 %t41, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 56)
  br label %xiao.error.terminal
abi.ok12:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t42 = call i32 @xiao_runtime_error_class()
  %t43 = icmp eq i32 %t42, 2
  br i1 %t43, label %xiao.error.report14, label %xiao.error.unmatched15
xiao.error.unmatched15:
  br label %xiao.error.report14
xiao.error.report14:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t44 = call i32 @xiao_runtime_error_exit_code()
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

