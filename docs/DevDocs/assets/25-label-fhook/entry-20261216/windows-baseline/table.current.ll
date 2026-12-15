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

; xiao.source-map statement 0..44
; xiao.source-map statement 44..56
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.table1 = private unnamed_addr constant [2 x i8] c"T\00"
@.xiao.bytes2 = private unnamed_addr constant [8 x i8] c"ascii:f\00"
@.xiao.bytes3 = private unnamed_addr constant [8 x i8] c"ascii:f\00"
@.xiao.bytes4 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes5 = private unnamed_addr constant [2 x i8] c"f\00"
@.xiao.bytes6 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes7 = private unnamed_addr constant [16 x i8] c"#table_receiver\00"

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
  %t8 = alloca %xiao.value, i64 0
  %t12 = alloca %xiao.table.descriptor
  %t17 = alloca %xiao.table.method, i64 1
  %t38 = alloca %xiao.table.descriptor.v2
  %t39 = alloca ptr
  %t44 = alloca %xiao.value
  %t45 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value, i64 0
  %t51 = alloca %xiao.value
  %t55 = alloca %xiao.bytes
  %t59 = alloca %xiao.value, i64 1
  %t63 = alloca %xiao.value
  %t65 = alloca %xiao.value
  %t66 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t9 = getelementptr inbounds [2 x i8], ptr @.xiao.table1, i64 0, i64 0
  %t10 = insertvalue %xiao.bytes zeroinitializer, ptr %t9, 0
  %t11 = insertvalue %xiao.bytes %t10, i64 1, 1
  %t13 = insertvalue %xiao.table.descriptor zeroinitializer, %xiao.bytes %t11, 0
  %t14 = insertvalue %xiao.table.descriptor %t13, i32 0, 1
  %t15 = insertvalue %xiao.table.descriptor %t14, ptr null, 2
  %t16 = insertvalue %xiao.table.descriptor %t15, i64 0, 3
  store %xiao.table.descriptor %t16, ptr %t12
  %t18 = getelementptr inbounds [8 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t19 = insertvalue %xiao.bytes zeroinitializer, ptr %t18, 0
  %t20 = insertvalue %xiao.bytes %t19, i64 7, 1
  %t21 = insertvalue %xiao.table.method zeroinitializer, %xiao.bytes %t20, 0
  %t22 = insertvalue %xiao.table.method %t21, i64 10690710894943133111, 1
  %t23 = insertvalue %xiao.table.method %t22, ptr null, 2
  %t24 = insertvalue %xiao.table.method %t23, i64 0, 3
  %t25 = insertvalue %xiao.table.method %t24, i32 2, 4
  %t26 = insertvalue %xiao.table.method %t25, i8 1, 5
  %t27 = insertvalue %xiao.table.method %t26, ptr @xiao.table.0.method.0, 6
  %t28 = getelementptr %xiao.table.method, ptr %t17, i64 0
  store %xiao.table.method %t27, ptr %t28
  %t29 = load %xiao.table.descriptor, ptr %t12
  %t30 = insertvalue %xiao.table.descriptor.v2 zeroinitializer, i32 88, 0
  %t31 = insertvalue %xiao.table.descriptor.v2 %t30, i32 1, 1
  %t32 = insertvalue %xiao.table.descriptor.v2 %t31, %xiao.table.descriptor %t29, 2
  %t33 = insertvalue %xiao.table.descriptor.v2 %t32, ptr %t17, 3
  %t34 = insertvalue %xiao.table.descriptor.v2 %t33, i64 1, 4
  %t35 = insertvalue %xiao.table.descriptor.v2 %t34, ptr @xiao.table.0.fields, 5
  %t36 = insertvalue %xiao.table.descriptor.v2 %t35, ptr null, 6
  %t37 = insertvalue %xiao.table.descriptor.v2 %t36, ptr null, 7
  store %xiao.table.descriptor.v2 %t37, ptr %t38
  store ptr null, ptr %t39
  %t40 = call i32 @xiao_runtime_table_new_v2_with_args(ptr %t38, ptr %t8, i64 0, ptr %t39)
  %t41 = icmp eq i32 %t40, 0
  br i1 %t41, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.error.terminal
abi.ok2:
  %t42 = load ptr, ptr %t39
  store %xiao.value zeroinitializer, ptr %t44
  call void @xiao_runtime_value_table_owned(ptr sret(%xiao.value) %t44, ptr %t42)
  %t43 = load %xiao.value, ptr %t44
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t43, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t45
  %t46 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t45)
  %t47 = icmp eq i32 %t46, 0
  br i1 %t47, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.error.terminal
abi.ok4:
  %t48 = load %xiao.value, ptr %t45
  store %xiao.value zeroinitializer, ptr %t49
  store %xiao.value %t48, ptr %t49
  store %xiao.value zeroinitializer, ptr %t51
  %t52 = getelementptr inbounds [8 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t53 = insertvalue %xiao.bytes zeroinitializer, ptr %t52, 0
  %t54 = insertvalue %xiao.bytes %t53, i64 7, 1
  store %xiao.bytes %t54, ptr %t55
  %t56 = call i32 @xiao_runtime_table_call(ptr %t49, ptr %t55, i64 10690710894943133111, ptr %t50, i64 0, ptr %t51)
  %t57 = icmp eq i32 %t56, 0
  br i1 %t57, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 50, i64 55)
  br label %table.call.fail6
abi.ok8:
  call void @xiao_runtime_value_release_any(ptr %t49)
  br label %table.call.continue7
table.call.fail6:
  call void @xiao_runtime_value_release_any(ptr %t49)
  br label %xiao.error.terminal
table.call.continue7:
  %t58 = load %xiao.value, ptr %t51
  %t60 = getelementptr inbounds %xiao.value, ptr %t59, i64 0
  store %xiao.value %t58, ptr %t60
  %t61 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t59, i64 1, i64 127)
  %t62 = icmp eq i32 %t61, 0
  br i1 %t62, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 44, i64 56)
  br label %xiao.error.terminal
abi.ok10:
  store %xiao.value %t58, ptr %t63
  call void @xiao_runtime_value_release_strong(ptr %t63)
  store %xiao.value zeroinitializer, ptr %t65
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t65)
  %t64 = load %xiao.value, ptr %t65
  store %xiao.value %t64, ptr %t66
  call void @xiao_runtime_value_release_strong(ptr %t66)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t67 = call i32 @xiao_runtime_error_class()
  %t68 = icmp eq i32 %t67, 0
  br i1 %t68, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.error.terminal
abi.ok12:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t69 = call i32 @xiao_runtime_error_class()
  %t70 = icmp eq i32 %t69, 2
  br i1 %t70, label %xiao.error.report14, label %xiao.error.unmatched15
xiao.error.unmatched15:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  br label %xiao.error.report14
xiao.error.report14:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t71 = call i32 @xiao_runtime_error_exit_code()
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

define i32 @xiao.table.0.method.0(ptr %xiao.receiver, ptr %xiao.arguments, i64 %xiao.argument.count, ptr %xiao.function.result) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %t4 = alloca %xiao.value
  %t20 = alloca %xiao.bytes
  %t24 = alloca %xiao.bytes
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.receiver, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t4
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t4, i64 7)
  %t3 = load %xiao.value, ptr %t4
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  store %xiao.value %t3, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  %t5 = call i32 @xiao_runtime_error_class()
  %t6 = icmp eq i32 %t5, 0
  br i1 %t6, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 8, i64 44)
  br label %xiao.fn.error
abi.ok2:
  %t7 = load ptr, ptr %xiao.return.source
  %t8 = icmp ne ptr %t7, null
  br i1 %t8, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t9 = load i1, ptr %xiao.return.temporary
  br i1 %t9, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t10 = call i32 @xiao_runtime_value_copy(ptr %t7, ptr %xiao.function.result)
  %t11 = icmp eq i32 %t10, 0
  br i1 %t11, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.fn.error
abi.ok4:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t12 = load %xiao.value, ptr %t7
  store %xiao.value %t12, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t7
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  %t13 = call i32 @xiao_runtime_error_class()
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 8, i64 44)
  br label %xiao.fn.error
abi.ok6:
  ret i32 0
xiao.fn.error:
  %t15 = call i32 @xiao_runtime_error_class()
  %t16 = icmp eq i32 %t15, 2
  br i1 %t16, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_any(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t17 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t18 = insertvalue %xiao.bytes zeroinitializer, ptr %t17, 0
  %t19 = insertvalue %xiao.bytes %t18, i64 5, 1
  store %xiao.bytes %t19, ptr %t20
  %t21 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t22 = insertvalue %xiao.bytes zeroinitializer, ptr %t21, 0
  %t23 = insertvalue %xiao.bytes %t22, i64 1, 1
  store %xiao.bytes %t23, ptr %t24
  call void @xiao_runtime_error_push_native_frame(ptr %t20, ptr %t24, i64 8, i64 44)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  %t25 = call i32 @xiao_runtime_error_class()
  ret i32 %t25
}

define i32 @xiao.table.0.fields(ptr %xiao.receiver, ptr %xiao.arguments, i64 %xiao.argument.count, ptr %xiao.function.result) {
entry:
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %t4 = alloca %xiao.value
  %t14 = alloca %xiao.bytes
  %t18 = alloca %xiao.bytes
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.receiver, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot0
  store ptr null, ptr %xiao.return.source
  store %xiao.value zeroinitializer, ptr %t4
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t4)
  %t3 = load %xiao.value, ptr %t4
  store %xiao.value %t3, ptr %xiao.function.result
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  %t5 = call i32 @xiao_runtime_error_class()
  %t6 = icmp eq i32 %t5, 0
  br i1 %t6, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 44)
  br label %xiao.fn.error
abi.ok2:
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  %t7 = call i32 @xiao_runtime_error_class()
  %t8 = icmp eq i32 %t7, 0
  br i1 %t8, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 44)
  br label %xiao.fn.error
abi.ok4:
  ret i32 0
xiao.fn.error:
  %t9 = call i32 @xiao_runtime_error_class()
  %t10 = icmp eq i32 %t9, 2
  br i1 %t10, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  call void @xiao_runtime_value_release_any(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t11 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t12 = insertvalue %xiao.bytes zeroinitializer, ptr %t11, 0
  %t13 = insertvalue %xiao.bytes %t12, i64 5, 1
  store %xiao.bytes %t13, ptr %t14
  %t15 = getelementptr inbounds [16 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t16 = insertvalue %xiao.bytes zeroinitializer, ptr %t15, 0
  %t17 = insertvalue %xiao.bytes %t16, i64 15, 1
  store %xiao.bytes %t17, ptr %t18
  call void @xiao_runtime_error_push_native_frame(ptr %t14, ptr %t18, i64 0, i64 44)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  %t19 = call i32 @xiao_runtime_error_class()
  ret i32 %t19
}

