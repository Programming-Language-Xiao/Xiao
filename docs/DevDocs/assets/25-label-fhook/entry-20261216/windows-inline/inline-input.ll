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
  %t3 = alloca %xiao.bytes
  %t8 = alloca %xiao.value
  %t10 = alloca %xiao.value
  %t11 = alloca %xiao.value
  %t15 = alloca %xiao.value, i64 1
  %t19 = alloca %xiao.value
  %t21 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t30 = alloca %xiao.value, i64 1
  %t34 = alloca %xiao.value
  %t36 = alloca %xiao.value
  %t37 = alloca %xiao.value
  %t40 = alloca %xiao.value
  %t41 = alloca %xiao.value, i64 1
  %t45 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t48 = alloca %xiao.value
  call void @xiao_runtime_error_checkpoint_reset()
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_release_trace_begin()
  %t0 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes0, i64 0, i64 0
  %t1 = insertvalue %xiao.bytes zeroinitializer, ptr %t0, 0
  %t2 = insertvalue %xiao.bytes %t1, i64 5, 1
  store %xiao.bytes %t2, ptr %t3
  %t4 = call i32 @xiao_runtime_language_context_set(ptr %t3)
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t8
  store %xiao.value zeroinitializer, ptr %t10
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t10, i64 1)
  %t9 = load %xiao.value, ptr %t10
  store %xiao.value %t9, ptr %t8
  br label %dynamic.call.arguments.ready3
dynamic.call.arguments.fail2:
  call void @xiao_runtime_value_release_strong(ptr %t8)
  br label %xiao.error.terminal
dynamic.call.arguments.ready3:
  store %xiao.value zeroinitializer, ptr %t11
  call void @xiao.fn.33b787352bacc7dd(ptr %t11, ptr %t8)
  call void @xiao_runtime_value_release_strong(ptr %t8)
  %t12 = call i32 @xiao_runtime_error_class()
  %t13 = icmp eq i32 %t12, 0
  br i1 %t13, label %dynamic.call.ok4, label %dynamic.call.fail5
dynamic.call.fail5:
  br label %xiao.error.terminal
dynamic.call.ok4:
  %t14 = load %xiao.value, ptr %t11
  %t16 = getelementptr inbounds %xiao.value, ptr %t15, i64 0
  store %xiao.value %t14, ptr %t16
  %t17 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t15, i64 1, i64 127)
  %t18 = icmp eq i32 %t17, 0
  br i1 %t18, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 69, i64 80)
  br label %xiao.error.terminal
abi.ok6:
  store %xiao.value %t14, ptr %t19
  call void @xiao_runtime_value_release_strong(ptr %t19)
  store %xiao.value zeroinitializer, ptr %t21
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t21)
  %t20 = load %xiao.value, ptr %t21
  store %xiao.value %t20, ptr %t22
  call void @xiao_runtime_value_release_strong(ptr %t22)
  store %xiao.value zeroinitializer, ptr %t23
  store %xiao.value zeroinitializer, ptr %t25
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t25, i64 2)
  %t24 = load %xiao.value, ptr %t25
  store %xiao.value %t24, ptr %t23
  br label %dynamic.call.arguments.ready9
dynamic.call.arguments.fail8:
  call void @xiao_runtime_value_release_strong(ptr %t23)
  br label %xiao.error.terminal
dynamic.call.arguments.ready9:
  store %xiao.value zeroinitializer, ptr %t26
  call void @xiao.fn.33b787352bacc7dd(ptr %t26, ptr %t23)
  call void @xiao_runtime_value_release_strong(ptr %t23)
  %t27 = call i32 @xiao_runtime_error_class()
  %t28 = icmp eq i32 %t27, 0
  br i1 %t28, label %dynamic.call.ok10, label %dynamic.call.fail11
dynamic.call.fail11:
  br label %xiao.error.terminal
dynamic.call.ok10:
  %t29 = load %xiao.value, ptr %t26
  %t31 = getelementptr inbounds %xiao.value, ptr %t30, i64 0
  store %xiao.value %t29, ptr %t31
  %t32 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t30, i64 1, i64 127)
  %t33 = icmp eq i32 %t32, 0
  br i1 %t33, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 81, i64 92)
  br label %xiao.error.terminal
abi.ok12:
  store %xiao.value %t29, ptr %t34
  call void @xiao_runtime_value_release_strong(ptr %t34)
  store %xiao.value zeroinitializer, ptr %t36
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t36)
  %t35 = load %xiao.value, ptr %t36
  store %xiao.value %t35, ptr %t37
  call void @xiao_runtime_value_release_strong(ptr %t37)
  %t38 = load atomic i64, ptr @xiao.hook.4d006cd378cb749f monotonic, align 8
  store %xiao.value zeroinitializer, ptr %t40
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t40, i64 %t38)
  %t39 = load %xiao.value, ptr %t40
  %t42 = getelementptr inbounds %xiao.value, ptr %t41, i64 0
  store %xiao.value %t39, ptr %t42
  %t43 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t41, i64 1, i64 127)
  %t44 = icmp eq i32 %t43, 0
  br i1 %t44, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 93, i64 111)
  br label %xiao.error.terminal
abi.ok14:
  store %xiao.value %t39, ptr %t45
  call void @xiao_runtime_value_release_strong(ptr %t45)
  store %xiao.value zeroinitializer, ptr %t47
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t47)
  %t46 = load %xiao.value, ptr %t47
  store %xiao.value %t46, ptr %t48
  call void @xiao_runtime_value_release_strong(ptr %t48)
  %t49 = call i32 @xiao_runtime_error_class()
  %t50 = icmp eq i32 %t49, 0
  br i1 %t50, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.error.terminal
abi.ok16:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t51 = call i32 @xiao_runtime_error_class()
  %t52 = icmp eq i32 %t51, 2
  br i1 %t52, label %xiao.error.report18, label %xiao.error.unmatched19
xiao.error.unmatched19:
  br label %xiao.error.report18
xiao.error.report18:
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

define void @xiao.fn.33b787352bacc7dd(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.value
  %t8 = alloca %xiao.value
  %t12 = alloca %xiao.bytes
  %t13 = alloca %xiao.value
  %t14 = alloca %xiao.value
  %t15 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t20 = alloca %xiao.value
  %t21 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t38 = alloca %xiao.bytes
  %t42 = alloca %xiao.bytes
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
  store %xiao.value zeroinitializer, ptr %t8
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t8, i64 1)
  %t7 = load %xiao.value, ptr %t8
  %t9 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t10 = insertvalue %xiao.bytes zeroinitializer, ptr %t9, 0
  %t11 = insertvalue %xiao.bytes %t10, i64 3, 1
  store %xiao.bytes %t11, ptr %t12
  store %xiao.value %t6, ptr %t13
  store %xiao.value %t7, ptr %t14
  store %xiao.value zeroinitializer, ptr %t15
  %t16 = call i32 @xiao_runtime_value_binary(ptr %t12, ptr %t13, ptr %t14, ptr %t15)
  %t17 = icmp eq i32 %t16, 0
  br i1 %t17, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 63, i64 68)
  br label %dynamic.binary.fail11
abi.ok13:
  %t18 = load %xiao.value, ptr %t15
  store %xiao.value %t6, ptr %t19
  call void @xiao_runtime_value_release_strong(ptr %t19)
  store %xiao.value %t7, ptr %t20
  call void @xiao_runtime_value_release_strong(ptr %t20)
  br label %dynamic.binary.continue12
dynamic.binary.fail11:
  store %xiao.value %t7, ptr %t21
  call void @xiao_runtime_value_release_strong(ptr %t21)
  br label %dynamic.binary.left.fail10
dynamic.binary.left.fail10:
  store %xiao.value %t6, ptr %t22
  call void @xiao_runtime_value_release_strong(ptr %t22)
  br label %xiao.fn.error
dynamic.binary.continue12:
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t18, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t23 = call i32 @xiao_runtime_error_class()
  %t24 = icmp eq i32 %t23, 0
  br i1 %t24, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 69)
  br label %xiao.fn.error
abi.ok15:
  %t25 = load ptr, ptr %xiao.return.source
  %t26 = icmp ne ptr %t25, null
  br i1 %t26, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t27 = load i1, ptr %xiao.return.temporary
  br i1 %t27, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t28 = call i32 @xiao_runtime_value_copy(ptr %t25, ptr %xiao.function.result)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok17, label %abi.status.fail18
abi.status.fail18:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.fn.error
abi.ok17:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t30 = load %xiao.value, ptr %t25
  store %xiao.value %t30, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t25
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t31 = call i32 @xiao_runtime_error_class()
  %t32 = icmp eq i32 %t31, 0
  br i1 %t32, label %abi.ok19, label %abi.status.fail20
abi.status.fail20:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 69)
  br label %xiao.fn.error
abi.ok19:
  ret void
xiao.fn.error:
  %t33 = call i32 @xiao_runtime_error_class()
  %t34 = icmp eq i32 %t33, 2
  br i1 %t34, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t35 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t36 = insertvalue %xiao.bytes zeroinitializer, ptr %t35, 0
  %t37 = insertvalue %xiao.bytes %t36, i64 5, 1
  store %xiao.bytes %t37, ptr %t38
  %t39 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t40 = insertvalue %xiao.bytes zeroinitializer, ptr %t39, 0
  %t41 = insertvalue %xiao.bytes %t40, i64 1, 1
  store %xiao.bytes %t41, ptr %t42
  call void @xiao_runtime_error_push_native_frame(ptr %t38, ptr %t42, i64 32, i64 69)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}


@llvm.used = appending global [1 x ptr] [ptr @xiao_runtime_value_release_weak], section "llvm.metadata"