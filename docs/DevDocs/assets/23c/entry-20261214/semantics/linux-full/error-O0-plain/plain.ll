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

; xiao.source-map statement 0..9
; xiao.source-map statement 10..28
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [10 x i8] c"floor_div\00"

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
  %t9 = alloca %xiao.value
  %t16 = alloca %xiao.value
  %t17 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t24 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t26 = alloca %xiao.value, i64 1
  %t30 = alloca %xiao.value
  %t32 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 29)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t7 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t7, ptr %slot0
  %t8 = call %xiao.value @xiao_runtime_value_int(i64 10)
  store %xiao.value zeroinitializer, ptr %t9
  %t10 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t9)
  %t11 = icmp eq i32 %t10, 0
  br i1 %t11, label %abi.ok3, label %abi.status.fail4
abi.status.fail4:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 29)
  br label %dynamic.binary.left.fail2
abi.ok3:
  %t12 = load %xiao.value, ptr %t9
  %t13 = getelementptr inbounds [10 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t14 = insertvalue %xiao.bytes zeroinitializer, ptr %t13, 0
  %t15 = insertvalue %xiao.bytes %t14, i64 9, 1
  store %xiao.value %t8, ptr %t16
  store %xiao.value %t12, ptr %t17
  store %xiao.value zeroinitializer, ptr %t18
  %t19 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t15, ptr %t16, ptr %t17, ptr %t18)
  %t20 = icmp eq i32 %t19, 0
  br i1 %t20, label %abi.ok7, label %abi.status.fail8
abi.status.fail8:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 27)
  br label %dynamic.binary.fail5
abi.ok7:
  %t21 = load %xiao.value, ptr %t18
  store %xiao.value %t8, ptr %t22
  call void @xiao_runtime_value_release_strong(ptr %t22)
  store %xiao.value %t12, ptr %t23
  call void @xiao_runtime_value_release_strong(ptr %t23)
  br label %dynamic.binary.continue6
dynamic.binary.fail5:
  store %xiao.value %t12, ptr %t24
  call void @xiao_runtime_value_release_strong(ptr %t24)
  br label %dynamic.binary.left.fail2
dynamic.binary.left.fail2:
  store %xiao.value %t8, ptr %t25
  call void @xiao_runtime_value_release_strong(ptr %t25)
  br label %xiao.error.terminal
dynamic.binary.continue6:
  %t27 = getelementptr inbounds %xiao.value, ptr %t26, i64 0
  store %xiao.value %t21, ptr %t27
  %t28 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t26, i64 1, i64 127)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok9, label %abi.status.fail10
abi.status.fail10:
  call i32 @xiao_runtime_error_attach_span(i64 10, i64 28)
  br label %xiao.error.terminal
abi.ok9:
  store %xiao.value %t21, ptr %t30
  call void @xiao_runtime_value_release_strong(ptr %t30)
  %t31 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t31, ptr %t32
  call void @xiao_runtime_value_release_strong(ptr %t32)
  %t33 = call i32 @xiao_runtime_error_class()
  %t34 = icmp eq i32 %t33, 0
  br i1 %t34, label %abi.ok11, label %abi.status.fail12
abi.status.fail12:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 29)
  br label %xiao.error.terminal
abi.ok11:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t35 = call i32 @xiao_runtime_error_class()
  %t36 = icmp eq i32 %t35, 2
  br i1 %t36, label %xiao.error.report13, label %xiao.error.unmatched14
xiao.error.unmatched14:
  br label %xiao.error.report13
xiao.error.report13:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t37 = call i32 @xiao_runtime_error_exit_code()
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

