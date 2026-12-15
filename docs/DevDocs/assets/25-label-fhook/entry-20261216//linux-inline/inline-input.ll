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

; xiao.source-map statement 32..69
; xiao.source-map return 56..68
; xiao.source-map statement 69..80
; xiao.source-map statement 81..92
; xiao.source-map statement 93..111
@xiao.hook.94538f798e0ff420 = internal global i64 0, align 8
@xiao.hook.4d006cd378cb749f = internal global i64 0, align 8
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes2 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes3 = private unnamed_addr constant [2 x i8] c"f\00"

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
  %t7 = alloca %xiao.value
  %t9 = alloca %xiao.value
  %t13 = alloca %xiao.value, i64 1
  %t17 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t20 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t26 = alloca %xiao.value, i64 1
  %t30 = alloca %xiao.value
  %t32 = alloca %xiao.value
  %t35 = alloca %xiao.value, i64 1
  %t39 = alloca %xiao.value
  %t41 = alloca %xiao.value
  call void @xiao_runtime_error_checkpoint_reset()
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_release_trace_begin()
  %t0 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes0, i64 0, i64 0
  %t1 = insertvalue %xiao.bytes zeroinitializer, ptr %t0, 0
  %t2 = insertvalue %xiao.bytes %t1, i64 5, 1
  %t3 = call i32 @xiao_runtime_language_context_set(%xiao.bytes %t2)
  %t4 = icmp eq i32 %t3, 0
  br i1 %t4, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t7
  %t8 = call %xiao.value @xiao_runtime_value_int(i64 1)
  store %xiao.value %t8, ptr %t7
  br label %dynamic.call.arguments.ready3
dynamic.call.arguments.fail2:
  call void @xiao_runtime_value_release_strong(ptr %t7)
  br label %xiao.error.terminal
dynamic.call.arguments.ready3:
  store %xiao.value zeroinitializer, ptr %t9
  call void @xiao.fn.33b787352bacc7dd(ptr %t9, ptr %t7)
  call void @xiao_runtime_value_release_strong(ptr %t7)
  %t10 = call i32 @xiao_runtime_error_class()
  %t11 = icmp eq i32 %t10, 0
  br i1 %t11, label %dynamic.call.ok4, label %dynamic.call.fail5
dynamic.call.fail5:
  br label %xiao.error.terminal
dynamic.call.ok4:
  %t12 = load %xiao.value, ptr %t9
  %t14 = getelementptr inbounds %xiao.value, ptr %t13, i64 0
  store %xiao.value %t12, ptr %t14
  %t15 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t13, i64 1, i64 127)
  %t16 = icmp eq i32 %t15, 0
  br i1 %t16, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 69, i64 80)
  br label %xiao.error.terminal
abi.ok6:
  store %xiao.value %t12, ptr %t17
  call void @xiao_runtime_value_release_strong(ptr %t17)
  %t18 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t18, ptr %t19
  call void @xiao_runtime_value_release_strong(ptr %t19)
  store %xiao.value zeroinitializer, ptr %t20
  %t21 = call %xiao.value @xiao_runtime_value_int(i64 2)
  store %xiao.value %t21, ptr %t20
  br label %dynamic.call.arguments.ready9
dynamic.call.arguments.fail8:
  call void @xiao_runtime_value_release_strong(ptr %t20)
  br label %xiao.error.terminal
dynamic.call.arguments.ready9:
  store %xiao.value zeroinitializer, ptr %t22
  call void @xiao.fn.33b787352bacc7dd(ptr %t22, ptr %t20)
  call void @xiao_runtime_value_release_strong(ptr %t20)
  %t23 = call i32 @xiao_runtime_error_class()
  %t24 = icmp eq i32 %t23, 0
  br i1 %t24, label %dynamic.call.ok10, label %dynamic.call.fail11
dynamic.call.fail11:
  br label %xiao.error.terminal
dynamic.call.ok10:
  %t25 = load %xiao.value, ptr %t22
  %t27 = getelementptr inbounds %xiao.value, ptr %t26, i64 0
  store %xiao.value %t25, ptr %t27
  %t28 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t26, i64 1, i64 127)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 81, i64 92)
  br label %xiao.error.terminal
abi.ok12:
  store %xiao.value %t25, ptr %t30
  call void @xiao_runtime_value_release_strong(ptr %t30)
  %t31 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t31, ptr %t32
  call void @xiao_runtime_value_release_strong(ptr %t32)
  %t33 = load atomic i64, ptr @xiao.hook.4d006cd378cb749f monotonic, align 8
  %t34 = call %xiao.value @xiao_runtime_value_int(i64 %t33)
  %t36 = getelementptr inbounds %xiao.value, ptr %t35, i64 0
  store %xiao.value %t34, ptr %t36
  %t37 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t35, i64 1, i64 127)
  %t38 = icmp eq i32 %t37, 0
  br i1 %t38, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 93, i64 111)
  br label %xiao.error.terminal
abi.ok14:
  store %xiao.value %t34, ptr %t39
  call void @xiao_runtime_value_release_strong(ptr %t39)
  %t40 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t40, ptr %t41
  call void @xiao_runtime_value_release_strong(ptr %t41)
  %t42 = call i32 @xiao_runtime_error_class()
  %t43 = icmp eq i32 %t42, 0
  br i1 %t43, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.error.terminal
abi.ok16:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t44 = call i32 @xiao_runtime_error_class()
  %t45 = icmp eq i32 %t44, 2
  br i1 %t45, label %xiao.error.report18, label %xiao.error.unmatched19
xiao.error.unmatched19:
  br label %xiao.error.report18
xiao.error.report18:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t46 = call i32 @xiao_runtime_error_exit_code()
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

define void @xiao.fn.33b787352bacc7dd(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.value
  %t11 = alloca %xiao.value
  %t12 = alloca %xiao.value
  %t13 = alloca %xiao.value
  %t17 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t20 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot0
  store atomic i64 1, ptr @xiao.hook.94538f798e0ff420 monotonic, align 8
  br label %hook5.loop
hook5.loop:
  %hook5.old = load atomic i64, ptr @xiao.hook.4d006cd378cb749f monotonic, align 8
  %hook5.full = icmp eq i64 %hook5.old, 9223372036854775807
  br i1 %hook5.full, label %hook.overflow6, label %hook5.try
hook5.try:
  %hook5.next = add nsw i64 %hook5.old, 1
  %hook5.pair = cmpxchg ptr @xiao.hook.4d006cd378cb749f, i64 %hook5.old, i64 %hook5.next monotonic monotonic, align 8
  %hook5.ok = extractvalue { i64, i1 } %hook5.pair, 1
  br i1 %hook5.ok, label %hook5.done, label %hook5.loop
hook5.done:
  br label %hook.continue7
hook.overflow6:
  call i32 @xiao_runtime_error_raise_numeric(i32 0, ptr null, i64 0, ptr null, i64 0, i64 32, i64 69)
  br label %xiao.fn.error
hook.continue7:
  store %xiao.value zeroinitializer, ptr %t3
  %t4 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t3)
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.fn.error
abi.ok8:
  %t6 = load %xiao.value, ptr %t3
  %t7 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t8 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t9 = insertvalue %xiao.bytes zeroinitializer, ptr %t8, 0
  %t10 = insertvalue %xiao.bytes %t9, i64 3, 1
  store %xiao.value %t6, ptr %t11
  store %xiao.value %t7, ptr %t12
  store %xiao.value zeroinitializer, ptr %t13
  %t14 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t10, ptr %t11, ptr %t12, ptr %t13)
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 63, i64 68)
  br label %dynamic.binary.fail11
abi.ok13:
  %t16 = load %xiao.value, ptr %t13
  store %xiao.value %t6, ptr %t17
  call void @xiao_runtime_value_release_strong(ptr %t17)
  store %xiao.value %t7, ptr %t18
  call void @xiao_runtime_value_release_strong(ptr %t18)
  br label %dynamic.binary.continue12
dynamic.binary.fail11:
  store %xiao.value %t7, ptr %t19
  call void @xiao_runtime_value_release_strong(ptr %t19)
  br label %dynamic.binary.left.fail10
dynamic.binary.left.fail10:
  store %xiao.value %t6, ptr %t20
  call void @xiao_runtime_value_release_strong(ptr %t20)
  br label %xiao.fn.error
dynamic.binary.continue12:
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t16, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t21 = call i32 @xiao_runtime_error_class()
  %t22 = icmp eq i32 %t21, 0
  br i1 %t22, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 69)
  br label %xiao.fn.error
abi.ok15:
  %t23 = load ptr, ptr %xiao.return.source
  %t24 = icmp ne ptr %t23, null
  br i1 %t24, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t25 = load i1, ptr %xiao.return.temporary
  br i1 %t25, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t26 = call i32 @xiao_runtime_value_copy(ptr %t23, ptr %xiao.function.result)
  %t27 = icmp eq i32 %t26, 0
  br i1 %t27, label %abi.ok17, label %abi.status.fail18
abi.status.fail18:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.fn.error
abi.ok17:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t28 = load %xiao.value, ptr %t23
  store %xiao.value %t28, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t23
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t29 = call i32 @xiao_runtime_error_class()
  %t30 = icmp eq i32 %t29, 0
  br i1 %t30, label %abi.ok19, label %abi.status.fail20
abi.status.fail20:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 69)
  br label %xiao.fn.error
abi.ok19:
  ret void
xiao.fn.error:
  %t31 = call i32 @xiao_runtime_error_class()
  %t32 = icmp eq i32 %t31, 2
  br i1 %t32, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t33 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t34 = insertvalue %xiao.bytes zeroinitializer, ptr %t33, 0
  %t35 = insertvalue %xiao.bytes %t34, i64 5, 1
  %t36 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t37 = insertvalue %xiao.bytes zeroinitializer, ptr %t36, 0
  %t38 = insertvalue %xiao.bytes %t37, i64 1, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t35, %xiao.bytes %t38, i64 32, i64 69)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}
