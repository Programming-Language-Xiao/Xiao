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

; xiao.source-map statement 0..9
; xiao.source-map statement 10..28
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [10 x i8] c"floor_div\00"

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
  %t11 = alloca %xiao.value
  %t12 = alloca %xiao.value
  %t19 = alloca %xiao.bytes
  %t20 = alloca %xiao.value
  %t21 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t30 = alloca %xiao.value, i64 1
  %t34 = alloca %xiao.value
  %t36 = alloca %xiao.value
  %t37 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 29)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t9
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t9, i64 0)
  %t8 = load %xiao.value, ptr %t9
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t8, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t11
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t11, i64 10)
  %t10 = load %xiao.value, ptr %t11
  store %xiao.value zeroinitializer, ptr %t12
  %t13 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t12)
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok3, label %abi.status.fail4
abi.status.fail4:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 29)
  br label %dynamic.binary.left.fail2
abi.ok3:
  %t15 = load %xiao.value, ptr %t12
  %t16 = getelementptr inbounds [10 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t17 = insertvalue %xiao.bytes zeroinitializer, ptr %t16, 0
  %t18 = insertvalue %xiao.bytes %t17, i64 9, 1
  store %xiao.bytes %t18, ptr %t19
  store %xiao.value %t10, ptr %t20
  store %xiao.value %t15, ptr %t21
  store %xiao.value zeroinitializer, ptr %t22
  %t23 = call i32 @xiao_runtime_value_binary(ptr %t19, ptr %t20, ptr %t21, ptr %t22)
  %t24 = icmp eq i32 %t23, 0
  br i1 %t24, label %abi.ok7, label %abi.status.fail8
abi.status.fail8:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 27)
  br label %dynamic.binary.fail5
abi.ok7:
  %t25 = load %xiao.value, ptr %t22
  store %xiao.value %t10, ptr %t26
  call void @xiao_runtime_value_release_strong(ptr %t26)
  store %xiao.value %t15, ptr %t27
  call void @xiao_runtime_value_release_strong(ptr %t27)
  br label %dynamic.binary.continue6
dynamic.binary.fail5:
  store %xiao.value %t15, ptr %t28
  call void @xiao_runtime_value_release_strong(ptr %t28)
  br label %dynamic.binary.left.fail2
dynamic.binary.left.fail2:
  store %xiao.value %t10, ptr %t29
  call void @xiao_runtime_value_release_strong(ptr %t29)
  br label %xiao.error.terminal
dynamic.binary.continue6:
  %t31 = getelementptr inbounds %xiao.value, ptr %t30, i64 0
  store %xiao.value %t25, ptr %t31
  %t32 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t30, i64 1, i64 127)
  %t33 = icmp eq i32 %t32, 0
  br i1 %t33, label %abi.ok9, label %abi.status.fail10
abi.status.fail10:
  call i32 @xiao_runtime_error_attach_span(i64 10, i64 28)
  br label %xiao.error.terminal
abi.ok9:
  store %xiao.value %t25, ptr %t34
  call void @xiao_runtime_value_release_strong(ptr %t34)
  store %xiao.value zeroinitializer, ptr %t36
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t36)
  %t35 = load %xiao.value, ptr %t36
  store %xiao.value %t35, ptr %t37
  call void @xiao_runtime_value_release_strong(ptr %t37)
  %t38 = call i32 @xiao_runtime_error_class()
  %t39 = icmp eq i32 %t38, 0
  br i1 %t39, label %abi.ok11, label %abi.status.fail12
abi.status.fail12:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 29)
  br label %xiao.error.terminal
abi.ok11:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t40 = call i32 @xiao_runtime_error_class()
  %t41 = icmp eq i32 %t40, 2
  br i1 %t41, label %xiao.error.report13, label %xiao.error.unmatched14
xiao.error.unmatched14:
  br label %xiao.error.report13
xiao.error.report13:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t42 = call i32 @xiao_runtime_error_exit_code()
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

