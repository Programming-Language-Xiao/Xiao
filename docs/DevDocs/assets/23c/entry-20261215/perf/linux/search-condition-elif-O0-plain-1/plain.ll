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

; xiao.source-map statement 0..12
; xiao.source-map if 13..61
; xiao.source-map statement 25..33
; xiao.source-map statement 52..60
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"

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
  %slot0 = alloca %xiao.value
  %t8 = alloca %xiao.value
  %t16 = alloca %xiao.value
  %t18 = alloca %xiao.value, i64 1
  %t22 = alloca %xiao.value
  %t24 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t33 = alloca %xiao.value
  %t36 = alloca %xiao.value, i64 1
  %t40 = alloca %xiao.value
  %t42 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 61)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t7 = call %xiao.value @xiao_runtime_value_bool(i8 0)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t7, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t8
  %t9 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t8)
  %t10 = icmp eq i32 %t9, 0
  br i1 %t10, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 61)
  br label %xiao.error.terminal
abi.ok2:
  %t11 = load %xiao.value, ptr %t8
  %t12 = extractvalue %xiao.value %t11, 0
  %t13 = icmp eq i32 %t12, 1
  br i1 %t13, label %dynamic.bool.ok4, label %xiao.error.terminal
dynamic.bool.ok4:
  %t14 = extractvalue %xiao.value %t11, 1
  %t15 = trunc i64 %t14 to i1
  store %xiao.value %t11, ptr %t16
  call void @xiao_runtime_value_release_strong(ptr %t16)
  br i1 %t15, label %dynamic.if.then5, label %dynamic.if.next6
dynamic.if.then5:
  %t17 = call %xiao.value @xiao_runtime_value_int(i64 0)
  %t19 = getelementptr inbounds %xiao.value, ptr %t18, i64 0
  store %xiao.value %t17, ptr %t19
  %t20 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t18, i64 1, i64 127)
  %t21 = icmp eq i32 %t20, 0
  br i1 %t21, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 25, i64 33)
  br label %xiao.error.terminal
abi.ok8:
  store %xiao.value %t17, ptr %t22
  call void @xiao_runtime_value_release_strong(ptr %t22)
  %t23 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t23, ptr %t24
  call void @xiao_runtime_value_release_strong(ptr %t24)
  br label %dynamic.if.merge7
dynamic.if.next6:
  store %xiao.value zeroinitializer, ptr %t25
  %t26 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t25)
  %t27 = icmp eq i32 %t26, 0
  br i1 %t27, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 61)
  br label %xiao.error.terminal
abi.ok10:
  %t28 = load %xiao.value, ptr %t25
  %t29 = extractvalue %xiao.value %t28, 0
  %t30 = icmp eq i32 %t29, 1
  br i1 %t30, label %dynamic.bool.ok12, label %xiao.error.terminal
dynamic.bool.ok12:
  %t31 = extractvalue %xiao.value %t28, 1
  %t32 = trunc i64 %t31 to i1
  store %xiao.value %t28, ptr %t33
  call void @xiao_runtime_value_release_strong(ptr %t33)
  %t34 = xor i1 %t32, true
  br i1 %t34, label %dynamic.elif.then13, label %dynamic.elif.next14
dynamic.elif.then13:
  %t35 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t37 = getelementptr inbounds %xiao.value, ptr %t36, i64 0
  store %xiao.value %t35, ptr %t37
  %t38 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t36, i64 1, i64 127)
  %t39 = icmp eq i32 %t38, 0
  br i1 %t39, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 52, i64 60)
  br label %xiao.error.terminal
abi.ok15:
  store %xiao.value %t35, ptr %t40
  call void @xiao_runtime_value_release_strong(ptr %t40)
  %t41 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t41, ptr %t42
  call void @xiao_runtime_value_release_strong(ptr %t42)
  br label %dynamic.if.merge7
dynamic.elif.next14:
  br label %dynamic.if.merge7
dynamic.if.merge7:
  %t43 = call i32 @xiao_runtime_error_class()
  %t44 = icmp eq i32 %t43, 0
  br i1 %t44, label %abi.ok17, label %abi.status.fail18
abi.status.fail18:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 61)
  br label %xiao.error.terminal
abi.ok17:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t45 = call i32 @xiao_runtime_error_class()
  %t46 = icmp eq i32 %t45, 2
  br i1 %t46, label %xiao.error.report19, label %xiao.error.unmatched20
xiao.error.unmatched20:
  br label %xiao.error.report19
xiao.error.report19:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t47 = call i32 @xiao_runtime_error_exit_code()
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

