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

; xiao.source-map statement 0..23
; xiao.source-map statement 24..45
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.str1 = private unnamed_addr constant [15 x i8] c"XIAO_23B_PROBE\00"
@.xiao.bytes2 = private unnamed_addr constant [11 x i8] c"stdlib.env\00"
@.xiao.bytes3 = private unnamed_addr constant [4 x i8] c"get\00"
@.xiao.bytes4 = private unnamed_addr constant [11 x i8] c"stdlib.env\00"
@.xiao.bytes5 = private unnamed_addr constant [4 x i8] c"set\00"
@.xiao.bytes6 = private unnamed_addr constant [11 x i8] c"stdlib.env\00"
@.xiao.bytes7 = private unnamed_addr constant [6 x i8] c"unset\00"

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
declare i32 @xiao_runtime_env_get(ptr, ptr, i64)
declare i32 @xiao_runtime_env_set(ptr, ptr, i64)
declare i32 @xiao_runtime_env_unset(ptr, ptr, i64)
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
  %xiao.statement.site0 = alloca %xiao.value
  %xiao.statement.site1 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.bytes
  %t8 = alloca %xiao.value
  %t12 = alloca %xiao.bytes
  %t13 = alloca ptr
  %t18 = alloca %xiao.value
  %t21 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.statement.site0
  store %xiao.value zeroinitializer, ptr %xiao.statement.site1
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t8
  %t9 = getelementptr inbounds [15 x i8], ptr @.xiao.str1, i64 0, i64 0
  %t10 = insertvalue %xiao.bytes zeroinitializer, ptr %t9, 0
  %t11 = insertvalue %xiao.bytes %t10, i64 14, 1
  store %xiao.bytes %t11, ptr %t12
  store ptr null, ptr %t13
  %t14 = call i32 @xiao_runtime_string_new(ptr %t12, ptr %t13)
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %dynamic.call.arguments.fail2
abi.ok4:
  %t16 = load ptr, ptr %t13
  store %xiao.value zeroinitializer, ptr %t18
  call void @xiao_runtime_value_str_owned(ptr sret(%xiao.value) %t18, ptr %t16)
  %t17 = load %xiao.value, ptr %t18
  call void @xiao_runtime_value_release_strong(ptr %xiao.statement.site0)
  store %xiao.value %t17, ptr %xiao.statement.site0
  %t19 = call i32 @xiao_runtime_value_copy(ptr %xiao.statement.site0, ptr %t8)
  %t20 = icmp eq i32 %t19, 0
  br i1 %t20, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 28, i64 44)
  br label %dynamic.call.arguments.fail2
abi.ok6:
  br label %dynamic.call.arguments.ready3
dynamic.call.arguments.fail2:
  call void @xiao_runtime_value_release_strong(ptr %t8)
  br label %xiao.error.terminal
dynamic.call.arguments.ready3:
  store %xiao.value zeroinitializer, ptr %t21
  call void @xiao.fn.51c4a47363907fbb(ptr %t21, ptr %t8)
  call void @xiao_runtime_value_release_strong(ptr %t8)
  %t22 = call i32 @xiao_runtime_error_class()
  %t23 = icmp eq i32 %t22, 0
  br i1 %t23, label %dynamic.call.ok8, label %dynamic.call.fail9
dynamic.call.fail9:
  br label %xiao.error.terminal
dynamic.call.ok8:
  %t24 = load %xiao.value, ptr %t21
  call void @xiao_runtime_value_release_strong(ptr %xiao.statement.site1)
  store %xiao.value %t24, ptr %xiao.statement.site1
  call void @xiao_runtime_value_release_strong(ptr %xiao.statement.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.statement.site1)
  %t25 = call i32 @xiao_runtime_error_class()
  %t26 = icmp eq i32 %t25, 0
  br i1 %t26, label %abi.error.ok10, label %abi.error.fail11
abi.error.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 24, i64 45)
  br label %xiao.error.terminal
abi.error.ok10:
  call void @xiao_runtime_value_release_strong(ptr %xiao.statement.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.statement.site1)
  %t27 = call i32 @xiao_runtime_error_class()
  %t28 = icmp eq i32 %t27, 0
  br i1 %t28, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %xiao.error.terminal
abi.ok12:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t29 = call i32 @xiao_runtime_error_class()
  %t30 = icmp eq i32 %t29, 2
  br i1 %t30, label %xiao.error.report14, label %xiao.error.unmatched15
xiao.error.unmatched15:
  call void @xiao_runtime_value_release_strong(ptr %xiao.statement.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.statement.site1)
  br label %xiao.error.report14
xiao.error.report14:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t31 = call i32 @xiao_runtime_error_exit_code()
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

define void @xiao.fn.51c4a47363907fbb(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.value
  %t4 = alloca %xiao.value
  %t8 = alloca %xiao.value
  %t26 = alloca %xiao.bytes
  %t30 = alloca %xiao.bytes
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t3
  store %xiao.value zeroinitializer, ptr %t4
  %t5 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t4)
  %t6 = icmp eq i32 %t5, 0
  br i1 %t6, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %env.arguments.fail2
abi.ok4:
  %t7 = load %xiao.value, ptr %t4
  store %xiao.value %t7, ptr %t3
  br label %env.arguments.ready3
env.arguments.fail2:
  call void @xiao_runtime_value_release_strong(ptr %t3)
  br label %xiao.fn.error
env.arguments.ready3:
  store %xiao.value zeroinitializer, ptr %t8
  %t9 = call i32 @xiao_runtime_env_get(ptr %t3, ptr %t8, i64 127)
  call void @xiao_runtime_value_release_strong(ptr %t3)
  switch i32 %t9, label %env.abi.failure8 [ i32 0, label %env.ok6 i32 6, label %env.error7 i32 8, label %env.error7 ]
env.abi.failure8:
  call void @xiao_runtime_value_release_strong(ptr %t8)
  call void @xiao_runtime_fatal_abi()
  unreachable
env.error7:
  call void @xiao_runtime_value_release_strong(ptr %t8)
  call i32 @xiao_runtime_error_attach_span(i64 38, i64 54)
  br label %xiao.fn.error
env.ok6:
  %t10 = load %xiao.value, ptr %t8
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t10, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t11 = call i32 @xiao_runtime_error_class()
  %t12 = icmp eq i32 %t11, 0
  br i1 %t12, label %abi.ok9, label %abi.status.fail10
abi.status.fail10:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 56)
  br label %xiao.fn.error
abi.ok9:
  %t13 = load ptr, ptr %xiao.return.source
  %t14 = icmp ne ptr %t13, null
  br i1 %t14, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t15 = load i1, ptr %xiao.return.temporary
  br i1 %t15, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t16 = call i32 @xiao_runtime_value_copy(ptr %t13, ptr %xiao.function.result)
  %t17 = icmp eq i32 %t16, 0
  br i1 %t17, label %abi.ok11, label %abi.status.fail12
abi.status.fail12:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %xiao.fn.error
abi.ok11:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t18 = load %xiao.value, ptr %t13
  store %xiao.value %t18, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t13
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t19 = call i32 @xiao_runtime_error_class()
  %t20 = icmp eq i32 %t19, 0
  br i1 %t20, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 56)
  br label %xiao.fn.error
abi.ok13:
  ret void
xiao.fn.error:
  %t21 = call i32 @xiao_runtime_error_class()
  %t22 = icmp eq i32 %t21, 2
  br i1 %t22, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t23 = getelementptr inbounds [11 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t24 = insertvalue %xiao.bytes zeroinitializer, ptr %t23, 0
  %t25 = insertvalue %xiao.bytes %t24, i64 10, 1
  store %xiao.bytes %t25, ptr %t26
  %t27 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t28 = insertvalue %xiao.bytes zeroinitializer, ptr %t27, 0
  %t29 = insertvalue %xiao.bytes %t28, i64 3, 1
  store %xiao.bytes %t29, ptr %t30
  call void @xiao_runtime_error_push_native_frame(ptr %t26, ptr %t30, i64 0, i64 56)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

define void @xiao.fn.ba738cf33d4de362(ptr %xiao.function.result, ptr %xiao.arg0, ptr %xiao.arg1) {
entry:
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %slot1 = alloca %xiao.value
  %t6 = alloca %xiao.value
  %t7 = alloca %xiao.value
  %t8 = alloca %xiao.value
  %t12 = alloca %xiao.value
  %t17 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t29 = alloca %xiao.bytes
  %t33 = alloca %xiao.bytes
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  store %xiao.value zeroinitializer, ptr %slot1
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %xiao.fn.error
abi.ok0:
  %t2 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg1, ptr %slot1)
  %t3 = icmp eq i32 %t2, 0
  br i1 %t3, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %xiao.fn.error
abi.ok2:
  %t4 = load %xiao.value, ptr %slot0
  %t5 = load %xiao.value, ptr %slot1
  store %xiao.value zeroinitializer, ptr %t6
  store %xiao.value zeroinitializer, ptr %t7
  store %xiao.value zeroinitializer, ptr %t8
  %t9 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t8)
  %t10 = icmp eq i32 %t9, 0
  br i1 %t10, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %env.arguments.fail4
abi.ok6:
  %t11 = load %xiao.value, ptr %t8
  store %xiao.value %t11, ptr %t6
  store %xiao.value zeroinitializer, ptr %t12
  %t13 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t12)
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %env.arguments.fail4
abi.ok8:
  %t15 = load %xiao.value, ptr %t12
  store %xiao.value %t15, ptr %t7
  br label %env.arguments.ready5
env.arguments.fail4:
  call void @xiao_runtime_value_release_strong(ptr %t7)
  call void @xiao_runtime_value_release_strong(ptr %t6)
  br label %xiao.fn.error
env.arguments.ready5:
  %t16 = call i32 @xiao_runtime_env_set(ptr %t6, ptr %t7, i64 127)
  call void @xiao_runtime_value_release_strong(ptr %t7)
  call void @xiao_runtime_value_release_strong(ptr %t6)
  switch i32 %t16, label %env.abi.failure12 [ i32 0, label %env.ok10 i32 6, label %env.error11 i32 8, label %env.error11 ]
env.abi.failure12:
  call void @xiao_runtime_fatal_abi()
  unreachable
env.error11:
  call i32 @xiao_runtime_error_attach_span(i64 97, i64 120)
  br label %xiao.fn.error
env.ok10:
  store %xiao.value zeroinitializer, ptr %t17
  call void @xiao_runtime_value_release_strong(ptr %t17)
  store ptr null, ptr %xiao.return.source
  store %xiao.value zeroinitializer, ptr %t19
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t19)
  %t18 = load %xiao.value, ptr %t19
  store %xiao.value %t18, ptr %xiao.function.result
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_strong(ptr %slot1)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t20 = call i32 @xiao_runtime_error_class()
  %t21 = icmp eq i32 %t20, 0
  br i1 %t21, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 56, i64 122)
  br label %xiao.fn.error
abi.ok13:
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  %t22 = call i32 @xiao_runtime_error_class()
  %t23 = icmp eq i32 %t22, 0
  br i1 %t23, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 56, i64 122)
  br label %xiao.fn.error
abi.ok15:
  ret void
xiao.fn.error:
  %t24 = call i32 @xiao_runtime_error_class()
  %t25 = icmp eq i32 %t24, 2
  br i1 %t25, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %slot1)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t26 = getelementptr inbounds [11 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t27 = insertvalue %xiao.bytes zeroinitializer, ptr %t26, 0
  %t28 = insertvalue %xiao.bytes %t27, i64 10, 1
  store %xiao.bytes %t28, ptr %t29
  %t30 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t31 = insertvalue %xiao.bytes zeroinitializer, ptr %t30, 0
  %t32 = insertvalue %xiao.bytes %t31, i64 3, 1
  store %xiao.bytes %t32, ptr %t33
  call void @xiao_runtime_error_push_native_frame(ptr %t29, ptr %t33, i64 56, i64 122)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

define void @xiao.fn.cc6b9669b8715a4d(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.value
  %t4 = alloca %xiao.value
  %t8 = alloca %xiao.value
  %t26 = alloca %xiao.bytes
  %t30 = alloca %xiao.bytes
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t3
  store %xiao.value zeroinitializer, ptr %t4
  %t5 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t4)
  %t6 = icmp eq i32 %t5, 0
  br i1 %t6, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %env.arguments.fail2
abi.ok4:
  %t7 = load %xiao.value, ptr %t4
  store %xiao.value %t7, ptr %t3
  br label %env.arguments.ready3
env.arguments.fail2:
  call void @xiao_runtime_value_release_strong(ptr %t3)
  br label %xiao.fn.error
env.arguments.ready3:
  store %xiao.value zeroinitializer, ptr %t8
  %t9 = call i32 @xiao_runtime_env_unset(ptr %t3, ptr %t8, i64 127)
  call void @xiao_runtime_value_release_strong(ptr %t3)
  switch i32 %t9, label %env.abi.failure8 [ i32 0, label %env.ok6 i32 6, label %env.error7 i32 8, label %env.error7 ]
env.abi.failure8:
  call void @xiao_runtime_value_release_strong(ptr %t8)
  call void @xiao_runtime_fatal_abi()
  unreachable
env.error7:
  call void @xiao_runtime_value_release_strong(ptr %t8)
  call i32 @xiao_runtime_error_attach_span(i64 161, i64 179)
  br label %xiao.fn.error
env.ok6:
  %t10 = load %xiao.value, ptr %t8
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t10, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t11 = call i32 @xiao_runtime_error_class()
  %t12 = icmp eq i32 %t11, 0
  br i1 %t12, label %abi.ok9, label %abi.status.fail10
abi.status.fail10:
  call i32 @xiao_runtime_error_attach_span(i64 122, i64 180)
  br label %xiao.fn.error
abi.ok9:
  %t13 = load ptr, ptr %xiao.return.source
  %t14 = icmp ne ptr %t13, null
  br i1 %t14, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t15 = load i1, ptr %xiao.return.temporary
  br i1 %t15, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t16 = call i32 @xiao_runtime_value_copy(ptr %t13, ptr %xiao.function.result)
  %t17 = icmp eq i32 %t16, 0
  br i1 %t17, label %abi.ok11, label %abi.status.fail12
abi.status.fail12:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 46)
  br label %xiao.fn.error
abi.ok11:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t18 = load %xiao.value, ptr %t13
  store %xiao.value %t18, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t13
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t19 = call i32 @xiao_runtime_error_class()
  %t20 = icmp eq i32 %t19, 0
  br i1 %t20, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 122, i64 180)
  br label %xiao.fn.error
abi.ok13:
  ret void
xiao.fn.error:
  %t21 = call i32 @xiao_runtime_error_class()
  %t22 = icmp eq i32 %t21, 2
  br i1 %t22, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t23 = getelementptr inbounds [11 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t24 = insertvalue %xiao.bytes zeroinitializer, ptr %t23, 0
  %t25 = insertvalue %xiao.bytes %t24, i64 10, 1
  store %xiao.bytes %t25, ptr %t26
  %t27 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t28 = insertvalue %xiao.bytes zeroinitializer, ptr %t27, 0
  %t29 = insertvalue %xiao.bytes %t28, i64 5, 1
  store %xiao.bytes %t29, ptr %t30
  call void @xiao_runtime_error_push_native_frame(ptr %t26, ptr %t30, i64 122, i64 180)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}


@xiao_native_metadata = constant [107 x i8] c"\58\49\41\4F\4D\45\54\41\01\00\00\00\6B\00\00\00\19\00\01\00\00\00\00\00\19\00\01\00\00\00\00\00\00\00\00\00\00\00\00\00\21\00\00\00\40\00\00\00\01\00\00\00\19\00\01\00\00\00\00\00\16\00\00\00\78\38\36\5F\36\34\2D\70\63\2D\77\69\6E\64\6F\77\73\2D\6D\73\76\63\05\00\00\00\30\2E\31\2E\30\08\00\00\00\70\6F\72\74\61\62\6C\65", section ".xiaomta", align 4
@llvm.used = appending global [1 x ptr] [ptr @xiao_native_metadata], section "llvm.metadata"
