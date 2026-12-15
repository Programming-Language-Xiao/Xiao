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
  %t7 = alloca %xiao.value, i64 0
  %t11 = alloca %xiao.table.descriptor
  %t16 = alloca %xiao.table.method, i64 1
  %t37 = alloca %xiao.table.descriptor.v2
  %t38 = alloca ptr
  %t43 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t48 = alloca %xiao.value, i64 0
  %t49 = alloca %xiao.value
  %t56 = alloca %xiao.value, i64 1
  %t60 = alloca %xiao.value
  %t62 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t8 = getelementptr inbounds [2 x i8], ptr @.xiao.table1, i64 0, i64 0
  %t9 = insertvalue %xiao.bytes zeroinitializer, ptr %t8, 0
  %t10 = insertvalue %xiao.bytes %t9, i64 1, 1
  %t12 = insertvalue %xiao.table.descriptor zeroinitializer, %xiao.bytes %t10, 0
  %t13 = insertvalue %xiao.table.descriptor %t12, i32 0, 1
  %t14 = insertvalue %xiao.table.descriptor %t13, ptr null, 2
  %t15 = insertvalue %xiao.table.descriptor %t14, i64 0, 3
  store %xiao.table.descriptor %t15, ptr %t11
  %t17 = getelementptr inbounds [8 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t18 = insertvalue %xiao.bytes zeroinitializer, ptr %t17, 0
  %t19 = insertvalue %xiao.bytes %t18, i64 7, 1
  %t20 = insertvalue %xiao.table.method zeroinitializer, %xiao.bytes %t19, 0
  %t21 = insertvalue %xiao.table.method %t20, i64 10690710894943133111, 1
  %t22 = insertvalue %xiao.table.method %t21, ptr null, 2
  %t23 = insertvalue %xiao.table.method %t22, i64 0, 3
  %t24 = insertvalue %xiao.table.method %t23, i32 2, 4
  %t25 = insertvalue %xiao.table.method %t24, i8 1, 5
  %t26 = insertvalue %xiao.table.method %t25, ptr @xiao.table.0.method.0, 6
  %t27 = getelementptr %xiao.table.method, ptr %t16, i64 0
  store %xiao.table.method %t26, ptr %t27
  %t28 = load %xiao.table.descriptor, ptr %t11
  %t29 = insertvalue %xiao.table.descriptor.v2 zeroinitializer, i32 88, 0
  %t30 = insertvalue %xiao.table.descriptor.v2 %t29, i32 1, 1
  %t31 = insertvalue %xiao.table.descriptor.v2 %t30, %xiao.table.descriptor %t28, 2
  %t32 = insertvalue %xiao.table.descriptor.v2 %t31, ptr %t16, 3
  %t33 = insertvalue %xiao.table.descriptor.v2 %t32, i64 1, 4
  %t34 = insertvalue %xiao.table.descriptor.v2 %t33, ptr @xiao.table.0.fields, 5
  %t35 = insertvalue %xiao.table.descriptor.v2 %t34, ptr null, 6
  %t36 = insertvalue %xiao.table.descriptor.v2 %t35, ptr null, 7
  store %xiao.table.descriptor.v2 %t36, ptr %t37
  store ptr null, ptr %t38
  %t39 = call i32 @xiao_runtime_table_new_v2_with_args(ptr %t37, ptr %t7, i64 0, ptr %t38)
  %t40 = icmp eq i32 %t39, 0
  br i1 %t40, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.error.terminal
abi.ok2:
  %t41 = load ptr, ptr %t38
  %t42 = call %xiao.value @xiao_runtime_value_table_owned(ptr %t41)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t42, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t43
  %t44 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t43)
  %t45 = icmp eq i32 %t44, 0
  br i1 %t45, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.error.terminal
abi.ok4:
  %t46 = load %xiao.value, ptr %t43
  store %xiao.value zeroinitializer, ptr %t47
  store %xiao.value %t46, ptr %t47
  store %xiao.value zeroinitializer, ptr %t49
  %t50 = getelementptr inbounds [8 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t51 = insertvalue %xiao.bytes zeroinitializer, ptr %t50, 0
  %t52 = insertvalue %xiao.bytes %t51, i64 7, 1
  %t53 = call i32 @xiao_runtime_table_call(ptr %t47, %xiao.bytes %t52, i64 10690710894943133111, ptr %t48, i64 0, ptr %t49)
  %t54 = icmp eq i32 %t53, 0
  br i1 %t54, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 50, i64 55)
  br label %table.call.fail6
abi.ok8:
  call void @xiao_runtime_value_release_any(ptr %t47)
  br label %table.call.continue7
table.call.fail6:
  call void @xiao_runtime_value_release_any(ptr %t47)
  br label %xiao.error.terminal
table.call.continue7:
  %t55 = load %xiao.value, ptr %t49
  %t57 = getelementptr inbounds %xiao.value, ptr %t56, i64 0
  store %xiao.value %t55, ptr %t57
  %t58 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t56, i64 1, i64 127)
  %t59 = icmp eq i32 %t58, 0
  br i1 %t59, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 44, i64 56)
  br label %xiao.error.terminal
abi.ok10:
  store %xiao.value %t55, ptr %t60
  call void @xiao_runtime_value_release_strong(ptr %t60)
  %t61 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t61, ptr %t62
  call void @xiao_runtime_value_release_strong(ptr %t62)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t63 = call i32 @xiao_runtime_error_class()
  %t64 = icmp eq i32 %t63, 0
  br i1 %t64, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.error.terminal
abi.ok12:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t65 = call i32 @xiao_runtime_error_class()
  %t66 = icmp eq i32 %t65, 2
  br i1 %t66, label %xiao.error.report14, label %xiao.error.unmatched15
xiao.error.unmatched15:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  br label %xiao.error.report14
xiao.error.report14:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t67 = call i32 @xiao_runtime_error_exit_code()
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
  %t3 = call %xiao.value @xiao_runtime_value_int(i64 7)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  store %xiao.value %t3, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  %t4 = call i32 @xiao_runtime_error_class()
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 8, i64 44)
  br label %xiao.fn.error
abi.ok2:
  %t6 = load ptr, ptr %xiao.return.source
  %t7 = icmp ne ptr %t6, null
  br i1 %t7, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t8 = load i1, ptr %xiao.return.temporary
  br i1 %t8, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t9 = call i32 @xiao_runtime_value_copy(ptr %t6, ptr %xiao.function.result)
  %t10 = icmp eq i32 %t9, 0
  br i1 %t10, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 57)
  br label %xiao.fn.error
abi.ok4:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t11 = load %xiao.value, ptr %t6
  store %xiao.value %t11, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t6
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  %t12 = call i32 @xiao_runtime_error_class()
  %t13 = icmp eq i32 %t12, 0
  br i1 %t13, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 8, i64 44)
  br label %xiao.fn.error
abi.ok6:
  ret i32 0
xiao.fn.error:
  %t14 = call i32 @xiao_runtime_error_class()
  %t15 = icmp eq i32 %t14, 2
  br i1 %t15, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_any(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t16 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t17 = insertvalue %xiao.bytes zeroinitializer, ptr %t16, 0
  %t18 = insertvalue %xiao.bytes %t17, i64 5, 1
  %t19 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t20 = insertvalue %xiao.bytes zeroinitializer, ptr %t19, 0
  %t21 = insertvalue %xiao.bytes %t20, i64 1, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t18, %xiao.bytes %t21, i64 8, i64 44)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  %t22 = call i32 @xiao_runtime_error_class()
  ret i32 %t22
}

define i32 @xiao.table.0.fields(ptr %xiao.receiver, ptr %xiao.arguments, i64 %xiao.argument.count, ptr %xiao.function.result) {
entry:
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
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
  %t3 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t3, ptr %xiao.function.result
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  %t4 = call i32 @xiao_runtime_error_class()
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 44)
  br label %xiao.fn.error
abi.ok2:
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  %t6 = call i32 @xiao_runtime_error_class()
  %t7 = icmp eq i32 %t6, 0
  br i1 %t7, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 44)
  br label %xiao.fn.error
abi.ok4:
  ret i32 0
xiao.fn.error:
  %t8 = call i32 @xiao_runtime_error_class()
  %t9 = icmp eq i32 %t8, 2
  br i1 %t9, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  call void @xiao_runtime_value_release_any(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t10 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t11 = insertvalue %xiao.bytes zeroinitializer, ptr %t10, 0
  %t12 = insertvalue %xiao.bytes %t11, i64 5, 1
  %t13 = getelementptr inbounds [16 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t14 = insertvalue %xiao.bytes zeroinitializer, ptr %t13, 0
  %t15 = insertvalue %xiao.bytes %t14, i64 15, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t12, %xiao.bytes %t15, i64 0, i64 44)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  %t16 = call i32 @xiao_runtime_error_class()
  ret i32 %t16
}

