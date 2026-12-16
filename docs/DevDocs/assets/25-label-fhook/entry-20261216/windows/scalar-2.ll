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
  %t12 = alloca %xiao.value
  %t13 = alloca %xiao.value, i64 1
  %t17 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t20 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t24 = alloca %xiao.value, i64 1
  %t28 = alloca %xiao.value
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t32 = alloca %xiao.value
  %t34 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t39 = alloca %xiao.value, i64 1
  %t43 = alloca %xiao.value
  %t45 = alloca %xiao.value
  %t46 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t54 = alloca %xiao.value, i64 1
  %t58 = alloca %xiao.value
  %t60 = alloca %xiao.value
  %t61 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t67 = alloca %xiao.value, i64 1
  %t71 = alloca %xiao.value
  %t73 = alloca %xiao.value
  %t74 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 193)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t8 = load atomic i64, ptr @xiao.hook.1d22ebbdbaab2717 monotonic, align 8
  %t9 = icmp ne i64 %t8, 0
  %t10 = zext i1 %t9 to i8
  store %xiao.value zeroinitializer, ptr %t12
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t12, i8 %t10)
  %t11 = load %xiao.value, ptr %t12
  %t14 = getelementptr inbounds %xiao.value, ptr %t13, i64 0
  store %xiao.value %t11, ptr %t14
  %t15 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t13, i64 1, i64 127)
  %t16 = icmp eq i32 %t15, 0
  br i1 %t16, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 112, i64 130)
  br label %xiao.error.terminal
abi.ok2:
  store %xiao.value %t11, ptr %t17
  call void @xiao_runtime_value_release_strong(ptr %t17)
  store %xiao.value zeroinitializer, ptr %t19
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t19)
  %t18 = load %xiao.value, ptr %t19
  store %xiao.value %t18, ptr %t20
  call void @xiao_runtime_value_release_strong(ptr %t20)
  %t21 = load atomic i64, ptr @xiao.hook.dd93d6e7339a65b0 monotonic, align 8
  store %xiao.value zeroinitializer, ptr %t23
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t23, i64 %t21)
  %t22 = load %xiao.value, ptr %t23
  %t25 = getelementptr inbounds %xiao.value, ptr %t24, i64 0
  store %xiao.value %t22, ptr %t25
  %t26 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t24, i64 1, i64 127)
  %t27 = icmp eq i32 %t26, 0
  br i1 %t27, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 131, i64 149)
  br label %xiao.error.terminal
abi.ok4:
  store %xiao.value %t22, ptr %t28
  call void @xiao_runtime_value_release_strong(ptr %t28)
  store %xiao.value zeroinitializer, ptr %t30
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t30)
  %t29 = load %xiao.value, ptr %t30
  store %xiao.value %t29, ptr %t31
  call void @xiao_runtime_value_release_strong(ptr %t31)
  store %xiao.value zeroinitializer, ptr %t32
  store %xiao.value zeroinitializer, ptr %t34
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t34, i64 2)
  %t33 = load %xiao.value, ptr %t34
  store %xiao.value %t33, ptr %t32
  br label %dynamic.call.arguments.ready7
dynamic.call.arguments.fail6:
  call void @xiao_runtime_value_release_strong(ptr %t32)
  br label %xiao.error.terminal
dynamic.call.arguments.ready7:
  store %xiao.value zeroinitializer, ptr %t35
  call void @xiao.fn.a7101f5944d5fed8(ptr %t35, ptr %t32)
  call void @xiao_runtime_value_release_strong(ptr %t32)
  %t36 = call i32 @xiao_runtime_error_class()
  %t37 = icmp eq i32 %t36, 0
  br i1 %t37, label %dynamic.call.ok8, label %dynamic.call.fail9
dynamic.call.fail9:
  br label %xiao.error.terminal
dynamic.call.ok8:
  %t38 = load %xiao.value, ptr %t35
  %t40 = getelementptr inbounds %xiao.value, ptr %t39, i64 0
  store %xiao.value %t38, ptr %t40
  %t41 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t39, i64 1, i64 127)
  %t42 = icmp eq i32 %t41, 0
  br i1 %t42, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 150, i64 161)
  br label %xiao.error.terminal
abi.ok10:
  store %xiao.value %t38, ptr %t43
  call void @xiao_runtime_value_release_strong(ptr %t43)
  store %xiao.value zeroinitializer, ptr %t45
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t45)
  %t44 = load %xiao.value, ptr %t45
  store %xiao.value %t44, ptr %t46
  call void @xiao_runtime_value_release_strong(ptr %t46)
  store %xiao.value zeroinitializer, ptr %t47
  store %xiao.value zeroinitializer, ptr %t49
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t49, i64 0)
  %t48 = load %xiao.value, ptr %t49
  store %xiao.value %t48, ptr %t47
  br label %dynamic.call.arguments.ready13
dynamic.call.arguments.fail12:
  call void @xiao_runtime_value_release_strong(ptr %t47)
  br label %xiao.error.terminal
dynamic.call.arguments.ready13:
  store %xiao.value zeroinitializer, ptr %t50
  call void @xiao.fn.a7101f5944d5fed8(ptr %t50, ptr %t47)
  call void @xiao_runtime_value_release_strong(ptr %t47)
  %t51 = call i32 @xiao_runtime_error_class()
  %t52 = icmp eq i32 %t51, 0
  br i1 %t52, label %dynamic.call.ok14, label %dynamic.call.fail15
dynamic.call.fail15:
  br label %xiao.error.terminal
dynamic.call.ok14:
  %t53 = load %xiao.value, ptr %t50
  %t55 = getelementptr inbounds %xiao.value, ptr %t54, i64 0
  store %xiao.value %t53, ptr %t55
  %t56 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t54, i64 1, i64 127)
  %t57 = icmp eq i32 %t56, 0
  br i1 %t57, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 162, i64 173)
  br label %xiao.error.terminal
abi.ok16:
  store %xiao.value %t53, ptr %t58
  call void @xiao_runtime_value_release_strong(ptr %t58)
  store %xiao.value zeroinitializer, ptr %t60
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t60)
  %t59 = load %xiao.value, ptr %t60
  store %xiao.value %t59, ptr %t61
  call void @xiao_runtime_value_release_strong(ptr %t61)
  %t62 = load atomic i64, ptr @xiao.hook.1d22ebbdbaab2717 monotonic, align 8
  %t63 = icmp ne i64 %t62, 0
  %t64 = zext i1 %t63 to i8
  store %xiao.value zeroinitializer, ptr %t66
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t66, i8 %t64)
  %t65 = load %xiao.value, ptr %t66
  %t68 = getelementptr inbounds %xiao.value, ptr %t67, i64 0
  store %xiao.value %t65, ptr %t68
  %t69 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t67, i64 1, i64 127)
  %t70 = icmp eq i32 %t69, 0
  br i1 %t70, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 174, i64 192)
  br label %xiao.error.terminal
abi.ok18:
  store %xiao.value %t65, ptr %t71
  call void @xiao_runtime_value_release_strong(ptr %t71)
  store %xiao.value zeroinitializer, ptr %t73
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t73)
  %t72 = load %xiao.value, ptr %t73
  store %xiao.value %t72, ptr %t74
  call void @xiao_runtime_value_release_strong(ptr %t74)
  %t75 = call i32 @xiao_runtime_error_class()
  %t76 = icmp eq i32 %t75, 0
  br i1 %t76, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 193)
  br label %xiao.error.terminal
abi.ok20:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t77 = call i32 @xiao_runtime_error_class()
  %t78 = icmp eq i32 %t77, 2
  br i1 %t78, label %xiao.error.report22, label %xiao.error.unmatched23
xiao.error.unmatched23:
  br label %xiao.error.report22
xiao.error.report22:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t79 = call i32 @xiao_runtime_error_exit_code()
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
  %t8 = alloca %xiao.value
  %t12 = alloca %xiao.bytes
  %t13 = alloca %xiao.value
  %t14 = alloca %xiao.value
  %t15 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t20 = alloca %xiao.value
  %t21 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t34 = alloca %xiao.value
  %t38 = alloca %xiao.bytes
  %t39 = alloca %xiao.value
  %t40 = alloca %xiao.value
  %t41 = alloca %xiao.value
  %t45 = alloca %xiao.value
  %t46 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t55 = alloca %xiao.value
  %t71 = alloca %xiao.bytes
  %t75 = alloca %xiao.bytes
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
  store %xiao.value zeroinitializer, ptr %t8
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t8, i64 0)
  %t7 = load %xiao.value, ptr %t8
  %t9 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t10 = insertvalue %xiao.bytes zeroinitializer, ptr %t9, 0
  %t11 = insertvalue %xiao.bytes %t10, i64 2, 1
  store %xiao.bytes %t11, ptr %t12
  store %xiao.value %t6, ptr %t13
  store %xiao.value %t7, ptr %t14
  store %xiao.value zeroinitializer, ptr %t15
  %t16 = call i32 @xiao_runtime_value_binary(ptr %t12, ptr %t13, ptr %t14, ptr %t15)
  %t17 = icmp eq i32 %t16, 0
  br i1 %t17, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 59, i64 64)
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
  %t23 = extractvalue %xiao.value %t18, 0
  %t24 = icmp eq i32 %t23, 1
  br i1 %t24, label %dynamic.bool.ok15, label %xiao.fn.error
dynamic.bool.ok15:
  %t25 = extractvalue %xiao.value %t18, 1
  %t26 = trunc i64 %t25 to i1
  store %xiao.value %t18, ptr %t27
  call void @xiao_runtime_value_release_strong(ptr %t27)
  br i1 %t26, label %dynamic.if.then16, label %dynamic.if.next17
dynamic.if.then16:
  store %xiao.value zeroinitializer, ptr %t28
  store %xiao.value zeroinitializer, ptr %t29
  %t30 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t29)
  %t31 = icmp eq i32 %t30, 0
  br i1 %t31, label %abi.ok21, label %abi.status.fail22
abi.status.fail22:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 193)
  br label %dynamic.call.arguments.fail19
abi.ok21:
  %t32 = load %xiao.value, ptr %t29
  store %xiao.value zeroinitializer, ptr %t34
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t34, i64 1)
  %t33 = load %xiao.value, ptr %t34
  %t35 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t36 = insertvalue %xiao.bytes zeroinitializer, ptr %t35, 0
  %t37 = insertvalue %xiao.bytes %t36, i64 3, 1
  store %xiao.bytes %t37, ptr %t38
  store %xiao.value %t32, ptr %t39
  store %xiao.value %t33, ptr %t40
  store %xiao.value zeroinitializer, ptr %t41
  %t42 = call i32 @xiao_runtime_value_binary(ptr %t38, ptr %t39, ptr %t40, ptr %t41)
  %t43 = icmp eq i32 %t42, 0
  br i1 %t43, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 82, i64 87)
  br label %dynamic.binary.fail24
abi.ok26:
  %t44 = load %xiao.value, ptr %t41
  store %xiao.value %t32, ptr %t45
  call void @xiao_runtime_value_release_strong(ptr %t45)
  store %xiao.value %t33, ptr %t46
  call void @xiao_runtime_value_release_strong(ptr %t46)
  br label %dynamic.binary.continue25
dynamic.binary.fail24:
  store %xiao.value %t33, ptr %t47
  call void @xiao_runtime_value_release_strong(ptr %t47)
  br label %dynamic.binary.left.fail23
dynamic.binary.left.fail23:
  store %xiao.value %t32, ptr %t48
  call void @xiao_runtime_value_release_strong(ptr %t48)
  br label %dynamic.call.arguments.fail19
dynamic.binary.continue25:
  store %xiao.value %t44, ptr %t28
  br label %dynamic.call.arguments.ready20
dynamic.call.arguments.fail19:
  call void @xiao_runtime_value_release_strong(ptr %t28)
  br label %xiao.fn.error
dynamic.call.arguments.ready20:
  store %xiao.value zeroinitializer, ptr %t49
  call void @xiao.fn.a7101f5944d5fed8(ptr %t49, ptr %t28)
  call void @xiao_runtime_value_release_strong(ptr %t28)
  %t50 = call i32 @xiao_runtime_error_class()
  %t51 = icmp eq i32 %t50, 0
  br i1 %t51, label %dynamic.call.ok28, label %dynamic.call.fail29
dynamic.call.fail29:
  br label %xiao.fn.error
dynamic.call.ok28:
  %t52 = load %xiao.value, ptr %t49
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t52, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.next17:
  br label %dynamic.if.merge18
dynamic.if.merge18:
  %t53 = load atomic i64, ptr @xiao.hook.dd93d6e7339a65b0 monotonic, align 8
  store %xiao.value zeroinitializer, ptr %t55
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t55, i64 %t53)
  %t54 = load %xiao.value, ptr %t55
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  store %xiao.value %t54, ptr %xiao.return.site1
  store ptr %xiao.return.site1, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t56 = call i32 @xiao_runtime_error_class()
  %t57 = icmp eq i32 %t56, 0
  br i1 %t57, label %abi.ok30, label %abi.status.fail31
abi.status.fail31:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 112)
  br label %xiao.fn.error
abi.ok30:
  %t58 = load ptr, ptr %xiao.return.source
  %t59 = icmp ne ptr %t58, null
  br i1 %t59, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t60 = load i1, ptr %xiao.return.temporary
  br i1 %t60, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t61 = call i32 @xiao_runtime_value_copy(ptr %t58, ptr %xiao.function.result)
  %t62 = icmp eq i32 %t61, 0
  br i1 %t62, label %abi.ok32, label %abi.status.fail33
abi.status.fail33:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 193)
  br label %xiao.fn.error
abi.ok32:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t63 = load %xiao.value, ptr %t58
  store %xiao.value %t63, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t58
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  %t64 = call i32 @xiao_runtime_error_class()
  %t65 = icmp eq i32 %t64, 0
  br i1 %t65, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 32, i64 112)
  br label %xiao.fn.error
abi.ok34:
  ret void
xiao.fn.error:
  %t66 = call i32 @xiao_runtime_error_class()
  %t67 = icmp eq i32 %t66, 2
  br i1 %t67, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t68 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t69 = insertvalue %xiao.bytes zeroinitializer, ptr %t68, 0
  %t70 = insertvalue %xiao.bytes %t69, i64 5, 1
  store %xiao.bytes %t70, ptr %t71
  %t72 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t73 = insertvalue %xiao.bytes zeroinitializer, ptr %t72, 0
  %t74 = insertvalue %xiao.bytes %t73, i64 1, 1
  store %xiao.bytes %t74, ptr %t75
  call void @xiao_runtime_error_push_native_frame(ptr %t71, ptr %t75, i64 32, i64 112)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}


@llvm.used = appending global [1 x ptr] [ptr @xiao_runtime_value_release_weak], section "llvm.metadata"
