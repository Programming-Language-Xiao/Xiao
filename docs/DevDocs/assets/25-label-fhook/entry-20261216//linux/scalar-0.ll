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

; xiao.source-map statement 32..112
; xiao.source-map if 56..93
; xiao.source-map return 73..88
; xiao.source-map return 93..111
; xiao.source-map statement 112..130
; xiao.source-map statement 131..149
; xiao.source-map statement 150..161
; xiao.source-map statement 162..173
; xiao.source-map statement 174..192
@xiao.hook.1d22ebbdbaab2717 = internal global i64 0, align 8
@xiao.hook.dd93d6e7339a65b0 = internal global i64 0, align 8
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [3 x i8] c"gt\00"
@.xiao.bytes2 = private unnamed_addr constant [4 x i8] c"sub\00"
@.xiao.bytes3 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes4 = private unnamed_addr constant [2 x i8] c"f\00"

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
  %t11 = alloca %xiao.value, i64 1
  %t15 = alloca %xiao.value
  %t17 = alloca %xiao.value
  %t20 = alloca %xiao.value, i64 1
  %t24 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t33 = alloca %xiao.value, i64 1
  %t37 = alloca %xiao.value
  %t39 = alloca %xiao.value
  %t40 = alloca %xiao.value
  %t42 = alloca %xiao.value
  %t46 = alloca %xiao.value, i64 1
  %t50 = alloca %xiao.value
  %t52 = alloca %xiao.value
  %t57 = alloca %xiao.value, i64 1
  %t61 = alloca %xiao.value
  %t63 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 193)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t7 = load atomic i64, ptr @xiao.hook.1d22ebbdbaab2717 monotonic, align 8
  %t8 = icmp ne i64 %t7, 0
  %t9 = zext i1 %t8 to i8
  %t10 = call %xiao.value @xiao_runtime_value_bool(i8 %t9)
  %t12 = getelementptr inbounds %xiao.value, ptr %t11, i64 0
  store %xiao.value %t10, ptr %t12
  %t13 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t11, i64 1, i64 127)
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 112, i64 130)
  br label %xiao.error.terminal
abi.ok2:
  store %xiao.value %t10, ptr %t15
  call void @xiao_runtime_value_release_strong(ptr %t15)
  %t16 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t16, ptr %t17
  call void @xiao_runtime_value_release_strong(ptr %t17)
  %t18 = load atomic i64, ptr @xiao.hook.dd93d6e7339a65b0 monotonic, align 8
  %t19 = call %xiao.value @xiao_runtime_value_int(i64 %t18)
  %t21 = getelementptr inbounds %xiao.value, ptr %t20, i64 0
  store %xiao.value %t19, ptr %t21
  %t22 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t20, i64 1, i64 127)
  %t23 = icmp eq i32 %t22, 0
  br i1 %t23, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 131, i64 149)
  br label %xiao.error.terminal
abi.ok4:
  store %xiao.value %t19, ptr %t24
  call void @xiao_runtime_value_release_strong(ptr %t24)
  %t25 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t25, ptr %t26
  call void @xiao_runtime_value_release_strong(ptr %t26)
  store %xiao.value zeroinitializer, ptr %t27
  %t28 = call %xiao.value @xiao_runtime_value_int(i64 2)
  store %xiao.value %t28, ptr %t27
  br label %dynamic.call.arguments.ready7
dynamic.call.arguments.fail6:
  call void @xiao_runtime_value_release_strong(ptr %t27)
  br label %xiao.error.terminal
dynamic.call.arguments.ready7:
  store %xiao.value zeroinitializer, ptr %t29
  call void @xiao.fn.a7101f5944d5fed8(ptr %t29, ptr %t27)
  call void @xiao_runtime_value_release_strong(ptr %t27)
  %t30 = call i32 @xiao_runtime_error_class()
  %t31 = icmp eq i32 %t30, 0
  br i1 %t31, label %dynamic.call.ok8, label %dynamic.call.fail9
dynamic.call.fail9:
  br label %xiao.error.terminal
dynamic.call.ok8:
  %t32 = load %xiao.value, ptr %t29
  %t34 = getelementptr inbounds %xiao.value, ptr %t33, i64 0
  store %xiao.value %t32, ptr %t34
  %t35 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t33, i64 1, i64 127)
  %t36 = icmp eq i32 %t35, 0
  br i1 %t36, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 150, i64 161)
  br label %xiao.error.terminal
abi.ok10:
  store %xiao.value %t32, ptr %t37
  call void @xiao_runtime_value_release_strong(ptr %t37)
  %t38 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t38, ptr %t39
  call void @xiao_runtime_value_release_strong(ptr %t39)
  store %xiao.value zeroinitializer, ptr %t40
  %t41 = call %xiao.value @xiao_runtime_value_int(i64 0)
  store %xiao.value %t41, ptr %t40
  br label %dynamic.call.arguments.ready13
dynamic.call.arguments.fail12:
  call void @xiao_runtime_value_release_strong(ptr %t40)
  br label %xiao.error.terminal
dynamic.call.arguments.ready13:
  store %xiao.value zeroinitializer, ptr %t42
  call void @xiao.fn.a7101f5944d5fed8(ptr %t42, ptr %t40)
  call void @xiao_runtime_value_release_strong(ptr %t40)
  %t43 = call i32 @xiao_runtime_error_class()
  %t44 = icmp eq i32 %t43, 0
  br i1 %t44, label %dynamic.call.ok14, label %dynamic.call.fail15
dynamic.call.fail15:
  br label %xiao.error.terminal
dynamic.call.ok14:
  %t45 = load %xiao.value, ptr %t42
  %t47 = getelementptr inbounds %xiao.value, ptr %t46, i64 0
  store %xiao.value %t45, ptr %t47
  %t48 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t46, i64 1, i64 127)
  %t49 = icmp eq i32 %t48, 0
  br i1 %t49, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 162, i64 173)
  br label %xiao.error.terminal
abi.ok16:
  store %xiao.value %t45, ptr %t50
  call void @xiao_runtime_value_release_strong(ptr %t50)
  %t51 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t51, ptr %t52
  call void @xiao_runtime_value_release_strong(ptr %t52)
  %t53 = load atomic i64, ptr @xiao.hook.1d22ebbdbaab2717 monotonic, align 8
  %t54 = icmp ne i64 %t53, 0
  %t55 = zext i1 %t54 to i8
  %t56 = call %xiao.value @xiao_runtime_value_bool(i8 %t55)
  %t58 = getelementptr inbounds %xiao.value, ptr %t57, i64 0
  store %xiao.value %t56, ptr %t58
  %t59 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t57, i64 1, i64 127)
  %t60 = icmp eq i32 %t59, 0
  br i1 %t60, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 174, i64 192)
  br label %xiao.error.terminal
abi.ok18:
  store %xiao.value %t56, ptr %t61
  call void @xiao_runtime_value_release_strong(ptr %t61)
  %t62 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t62, ptr %t63
  call void @xiao_runtime_value_release_strong(ptr %t63)
  %t64 = call i32 @xiao_runtime_error_class()
  %t65 = icmp eq i32 %t64, 0
  br i1 %t65, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 193)
  br label %xiao.error.terminal
abi.ok20:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t66 = call i32 @xiao_runtime_error_class()
  %t67 = icmp eq i32 %t66, 2
  br i1 %t67, label %xiao.error.report22, label %xiao.error.unmatched23
xiao.error.unmatched23:
  br label %xiao.error.report22
xiao.error.report22:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t68 = call i32 @xiao_runtime_error_exit_code()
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

define void @xiao.fn.a7101f5944d5fed8(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.site1 = alloca %xiao.value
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
  %t25 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t36 = alloca %xiao.value
  %t37 = alloca %xiao.value
  %t41 = alloca %xiao.value
  %t42 = alloca %xiao.value
  %t43 = alloca %xiao.value
  %t44 = alloca %xiao.value
  %t45 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store %xiao.value zeroinitializer, ptr %xiao.return.site1
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 193)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot0
  store atomic i64 1, ptr @xiao.hook.1d22ebbdbaab2717 monotonic, align 8
  br label %hook5.loop
hook5.loop:
  %hook5.old = load atomic i64, ptr @xiao.hook.dd93d6e7339a65b0 monotonic, align 8
  %hook5.full = icmp eq i64 %hook5.old, 9223372036854775807
  br i1 %hook5.full, label %hook.overflow6, label %hook5.try
hook5.try:
  %hook5.next = add nsw i64 %hook5.old, 1
  %hook5.pair = cmpxchg ptr @xiao.hook.dd93d6e7339a65b0, i64 %hook5.old, i64 %hook5.next monotonic monotonic, align 8
  %hook5.ok = extractvalue { i64, i1 } %hook5.pair, 1
  br i1 %hook5.ok, label %hook5.done, label %hook5.loop
hook5.done:
  br label %hook.continue7
hook.overflow6:
  call i32 @xiao_runtime_error_raise_numeric(i32 0, ptr null, i64 0, ptr null, i64 0, i64 32, i64 112)
  br label %xiao.fn.error
hook.continue7:
  store %xiao.value zeroinitializer, ptr %t3
  %t4 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t3)
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 193)
  br label %xiao.fn.error
abi.ok8:
  %t6 = load %xiao.value, ptr %t3
  %t7 = call %xiao.value @xiao_runtime_value_int(i64 0)
  %t8 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t9 = insertvalue %xiao.bytes zeroinitializer, ptr %t8, 0
  %t10 = insertvalue %xiao.bytes %t9, i64 2, 1
  store %xiao.value %t6, ptr %t11
  store %xiao.value %t7, ptr %t12
  store %xiao.value zeroinitializer, ptr %t13
  %t14 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t10, ptr %t11, ptr %t12, ptr %t13)
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 59, i64 64)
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
  %t21 = extractvalue %xiao.value %t16, 0
  %t22 = icmp eq i32 %t21, 1
  br i1 %t22, label %dynamic.bool.ok15, label %xiao.fn.error
dynamic.bool.ok15:
  %t23 = extractvalue %xiao.value %t16, 1
  %t24 = trunc i64 %t23 to i1
  store %xiao.value %t16, ptr %t25
  call void @xiao_runtime_value_release_strong(ptr %t25)
  br i1 %t24, label %dynamic.if.then16, label %dynamic.if.next17
dynamic.if.then16:
  store %xiao.value zeroinitializer, ptr %t26
  store %xiao.value zeroinitializer, ptr %t27
  %t28 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t27)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok21, label %abi.status.fail22
abi.status.fail22:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 193)
  br label %dynamic.call.arguments.fail19
abi.ok21:
  %t30 = load %xiao.value, ptr %t27
  %t31 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t32 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t33 = insertvalue %xiao.bytes zeroinitializer, ptr %t32, 0
  %t34 = insertvalue %xiao.bytes %t33, i64 3, 1
  store %xiao.value %t30, ptr %t35
  store %xiao.value %t31, ptr %t36
  store %xiao.value zeroinitializer, ptr %t37
  %t38 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t34, ptr %t35, ptr %t36, ptr %t37)
  %t39 = icmp eq i32 %t38, 0
  br i1 %t39, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 82, i64 87)
  br label %dynamic.binary.fail24
abi.ok26:
  %t40 = load %xiao.value, ptr %t37
  store %xiao.value %t30, ptr %t41
  call void @xiao_runtime_value_release_strong(ptr %t41)
  store %xiao.value %t31, ptr %t42
  call void @xiao_runtime_value_release_strong(ptr %t42)
  br label %dynamic.binary.continue25
dynamic.binary.fail24:
  store %xiao.value %t31, ptr %t43
  call void @xiao_runtime_value_release_strong(ptr %t43)
  br label %dynamic.binary.left.fail23
dynamic.binary.left.fail23:
  store %xiao.value %t30, ptr %t44
  call void @xiao_runtime_value_release_strong(ptr %t44)
  br label %dynamic.call.arguments.fail19
dynamic.binary.continue25:
  store %xiao.value %t40, ptr %t26
  br label %dynamic.call.arguments.ready20
dynamic.call.arguments.fail19:
  call void @xiao_runtime_value_release_strong(ptr %t26)
  br label %xiao.fn.error
dynamic.call.arguments.ready20:
  store %xiao.value zeroinitializer, ptr %t45
  call void @xiao.fn.a7101f5944d5fed8(ptr %t45, ptr %t26)
  call void @xiao_runtime_value_release_strong(ptr %t26)
  %t46 = call i32 @xiao_runtime_error_class()
  %t47 = icmp eq i32 %t46, 0
  br i1 %t47, label %dynamic.call.ok28, label %dynamic.call.fail29
dynamic.call.fail29:
  br label %xiao.fn.error
dynamic.call.ok28:
  %t48 = load %xiao.value, ptr %t45
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t48, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.next17:
  br label %dynamic.if.merge18
dynamic.if.merge18:
  %t49 = load atomic i64, ptr @xiao.hook.dd93d6e7339a65b0 monotonic, align 8
  %t50 = call %xiao.value @xiao_runtime_value_int(i64 %t49)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  store %xiao.value %t50, ptr %xiao.return.site1
  store ptr %xiao.return.site1, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t51 = call i32 @xiao_runtime_error_class()
  %t52 = icmp eq i32 %t51, 0
  br i1 %t52, label %abi.ok30, label %abi.status.fail31
abi.status.fail31:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 112)
  br label %xiao.fn.error
abi.ok30:
  %t53 = load ptr, ptr %xiao.return.source
  %t54 = icmp ne ptr %t53, null
  br i1 %t54, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t55 = load i1, ptr %xiao.return.temporary
  br i1 %t55, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t56 = call i32 @xiao_runtime_value_copy(ptr %t53, ptr %xiao.function.result)
  %t57 = icmp eq i32 %t56, 0
  br i1 %t57, label %abi.ok32, label %abi.status.fail33
abi.status.fail33:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 193)
  br label %xiao.fn.error
abi.ok32:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t58 = load %xiao.value, ptr %t53
  store %xiao.value %t58, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t53
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  %t59 = call i32 @xiao_runtime_error_class()
  %t60 = icmp eq i32 %t59, 0
  br i1 %t60, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 112)
  br label %xiao.fn.error
abi.ok34:
  ret void
xiao.fn.error:
  %t61 = call i32 @xiao_runtime_error_class()
  %t62 = icmp eq i32 %t61, 2
  br i1 %t62, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t63 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t64 = insertvalue %xiao.bytes zeroinitializer, ptr %t63, 0
  %t65 = insertvalue %xiao.bytes %t64, i64 5, 1
  %t66 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t67 = insertvalue %xiao.bytes zeroinitializer, ptr %t66, 0
  %t68 = insertvalue %xiao.bytes %t67, i64 1, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t65, %xiao.bytes %t68, i64 32, i64 112)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

