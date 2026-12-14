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

; xiao.source-map statement 0..106
; xiao.source-map statement 106..129
; xiao.source-map statement 130..158
; xiao.source-map statement 159..186
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.table1 = private unnamed_addr constant [8 x i8] c"Counter\00"
@.xiao.bytes2 = private unnamed_addr constant [13 x i8] c"ascii:choose\00"
@.xiao.bytes3 = private unnamed_addr constant [13 x i8] c"ascii:choose\00"
@.xiao.bytes4 = private unnamed_addr constant [13 x i8] c"ascii:choose\00"
@.xiao.bytes5 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes6 = private unnamed_addr constant [7 x i8] c"choose\00"
@.xiao.bytes7 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes8 = private unnamed_addr constant [16 x i8] c"#table_receiver\00"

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
  %t17 = alloca i32, i64 1
  %t39 = alloca %xiao.table.descriptor.v2
  %t40 = alloca ptr
  %t45 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value, i64 1
  %t53 = alloca %xiao.value
  %t60 = alloca %xiao.value, i64 1
  %t64 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t67 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t72 = alloca %xiao.value, i64 1
  %t75 = alloca %xiao.value
  %t82 = alloca %xiao.value, i64 1
  %t86 = alloca %xiao.value
  %t88 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t8 = getelementptr inbounds [8 x i8], ptr @.xiao.table1, i64 0, i64 0
  %t9 = insertvalue %xiao.bytes zeroinitializer, ptr %t8, 0
  %t10 = insertvalue %xiao.bytes %t9, i64 7, 1
  %t12 = insertvalue %xiao.table.descriptor zeroinitializer, %xiao.bytes %t10, 0
  %t13 = insertvalue %xiao.table.descriptor %t12, i32 1, 1
  %t14 = insertvalue %xiao.table.descriptor %t13, ptr null, 2
  %t15 = insertvalue %xiao.table.descriptor %t14, i64 0, 3
  store %xiao.table.descriptor %t15, ptr %t11
  %t18 = getelementptr i32, ptr %t17, i64 0
  store i32 1, ptr %t18
  %t19 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t20 = insertvalue %xiao.bytes zeroinitializer, ptr %t19, 0
  %t21 = insertvalue %xiao.bytes %t20, i64 12, 1
  %t22 = insertvalue %xiao.table.method zeroinitializer, %xiao.bytes %t21, 0
  %t23 = insertvalue %xiao.table.method %t22, i64 10957865970655629159, 1
  %t24 = insertvalue %xiao.table.method %t23, ptr %t17, 2
  %t25 = insertvalue %xiao.table.method %t24, i64 1, 3
  %t26 = insertvalue %xiao.table.method %t25, i32 2, 4
  %t27 = insertvalue %xiao.table.method %t26, i8 1, 5
  %t28 = insertvalue %xiao.table.method %t27, ptr @xiao.table.0.method.0, 6
  %t29 = getelementptr %xiao.table.method, ptr %t16, i64 0
  store %xiao.table.method %t28, ptr %t29
  %t30 = load %xiao.table.descriptor, ptr %t11
  %t31 = insertvalue %xiao.table.descriptor.v2 zeroinitializer, i32 88, 0
  %t32 = insertvalue %xiao.table.descriptor.v2 %t31, i32 1, 1
  %t33 = insertvalue %xiao.table.descriptor.v2 %t32, %xiao.table.descriptor %t30, 2
  %t34 = insertvalue %xiao.table.descriptor.v2 %t33, ptr %t16, 3
  %t35 = insertvalue %xiao.table.descriptor.v2 %t34, i64 1, 4
  %t36 = insertvalue %xiao.table.descriptor.v2 %t35, ptr @xiao.table.0.fields, 5
  %t37 = insertvalue %xiao.table.descriptor.v2 %t36, ptr null, 6
  %t38 = insertvalue %xiao.table.descriptor.v2 %t37, ptr null, 7
  store %xiao.table.descriptor.v2 %t38, ptr %t39
  store ptr null, ptr %t40
  %t41 = call i32 @xiao_runtime_table_new_v2_with_args(ptr %t39, ptr %t7, i64 0, ptr %t40)
  %t42 = icmp eq i32 %t41, 0
  br i1 %t42, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.error.terminal
abi.ok2:
  %t43 = load ptr, ptr %t40
  %t44 = call %xiao.value @xiao_runtime_value_table_owned(ptr %t43)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t44, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t45
  %t46 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t45)
  %t47 = icmp eq i32 %t46, 0
  br i1 %t47, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.error.terminal
abi.ok4:
  %t48 = load %xiao.value, ptr %t45
  store %xiao.value zeroinitializer, ptr %t49
  store %xiao.value %t48, ptr %t49
  %t51 = getelementptr %xiao.value, ptr %t50, i64 0
  store %xiao.value zeroinitializer, ptr %t51
  %t52 = call %xiao.value @xiao_runtime_value_bool(i8 0)
  store %xiao.value %t52, ptr %t51
  store %xiao.value zeroinitializer, ptr %t53
  %t54 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t55 = insertvalue %xiao.bytes zeroinitializer, ptr %t54, 0
  %t56 = insertvalue %xiao.bytes %t55, i64 12, 1
  %t57 = call i32 @xiao_runtime_table_call(ptr %t49, %xiao.bytes %t56, i64 10957865970655629159, ptr %t50, i64 1, ptr %t53)
  %t58 = icmp eq i32 %t57, 0
  br i1 %t58, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 136, i64 157)
  br label %table.call.fail6
abi.ok8:
  call void @xiao_runtime_value_release_any(ptr %t49)
  call void @xiao_runtime_value_release_any(ptr %t51)
  br label %table.call.continue7
table.call.fail6:
  call void @xiao_runtime_value_release_any(ptr %t49)
  call void @xiao_runtime_value_release_any(ptr %t51)
  br label %xiao.error.terminal
table.call.continue7:
  %t59 = load %xiao.value, ptr %t53
  %t61 = getelementptr inbounds %xiao.value, ptr %t60, i64 0
  store %xiao.value %t59, ptr %t61
  %t62 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t60, i64 1, i64 127)
  %t63 = icmp eq i32 %t62, 0
  br i1 %t63, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 130, i64 158)
  br label %xiao.error.terminal
abi.ok10:
  store %xiao.value %t59, ptr %t64
  call void @xiao_runtime_value_release_strong(ptr %t64)
  %t65 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t65, ptr %t66
  call void @xiao_runtime_value_release_strong(ptr %t66)
  store %xiao.value zeroinitializer, ptr %t67
  %t68 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t67)
  %t69 = icmp eq i32 %t68, 0
  br i1 %t69, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.error.terminal
abi.ok12:
  %t70 = load %xiao.value, ptr %t67
  store %xiao.value zeroinitializer, ptr %t71
  store %xiao.value %t70, ptr %t71
  %t73 = getelementptr %xiao.value, ptr %t72, i64 0
  store %xiao.value zeroinitializer, ptr %t73
  %t74 = call %xiao.value @xiao_runtime_value_bool(i8 1)
  store %xiao.value %t74, ptr %t73
  store %xiao.value zeroinitializer, ptr %t75
  %t76 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t77 = insertvalue %xiao.bytes zeroinitializer, ptr %t76, 0
  %t78 = insertvalue %xiao.bytes %t77, i64 12, 1
  %t79 = call i32 @xiao_runtime_table_call(ptr %t71, %xiao.bytes %t78, i64 10957865970655629159, ptr %t72, i64 1, ptr %t75)
  %t80 = icmp eq i32 %t79, 0
  br i1 %t80, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 165, i64 185)
  br label %table.call.fail14
abi.ok16:
  call void @xiao_runtime_value_release_any(ptr %t71)
  call void @xiao_runtime_value_release_any(ptr %t73)
  br label %table.call.continue15
table.call.fail14:
  call void @xiao_runtime_value_release_any(ptr %t71)
  call void @xiao_runtime_value_release_any(ptr %t73)
  br label %xiao.error.terminal
table.call.continue15:
  %t81 = load %xiao.value, ptr %t75
  %t83 = getelementptr inbounds %xiao.value, ptr %t82, i64 0
  store %xiao.value %t81, ptr %t83
  %t84 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t82, i64 1, i64 127)
  %t85 = icmp eq i32 %t84, 0
  br i1 %t85, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 159, i64 186)
  br label %xiao.error.terminal
abi.ok18:
  store %xiao.value %t81, ptr %t86
  call void @xiao_runtime_value_release_strong(ptr %t86)
  %t87 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t87, ptr %t88
  call void @xiao_runtime_value_release_strong(ptr %t88)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t89 = call i32 @xiao_runtime_error_class()
  %t90 = icmp eq i32 %t89, 0
  br i1 %t90, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.error.terminal
abi.ok20:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t91 = call i32 @xiao_runtime_error_class()
  %t92 = icmp eq i32 %t91, 2
  br i1 %t92, label %xiao.error.report22, label %xiao.error.unmatched23
xiao.error.unmatched23:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  br label %xiao.error.report22
xiao.error.report22:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t93 = call i32 @xiao_runtime_error_exit_code()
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
  %xiao.return.site1 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot1 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t7 = alloca %xiao.value
  %t15 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store %xiao.value zeroinitializer, ptr %xiao.return.site1
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot1
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.receiver, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.fn.error
abi.ok0:
  %t2 = getelementptr %xiao.value, ptr %xiao.arguments, i64 0
  %t3 = call i32 @xiao_runtime_value_copy(ptr %t2, ptr %slot1)
  %t4 = icmp eq i32 %t3, 0
  br i1 %t4, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.fn.error
abi.ok2:
  %t5 = load %xiao.value, ptr %slot0
  %t6 = load %xiao.value, ptr %slot1
  store %xiao.value zeroinitializer, ptr %t7
  %t8 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t7)
  %t9 = icmp eq i32 %t8, 0
  br i1 %t9, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.fn.error
abi.ok4:
  %t10 = load %xiao.value, ptr %t7
  %t11 = extractvalue %xiao.value %t10, 0
  %t12 = icmp eq i32 %t11, 1
  br i1 %t12, label %dynamic.bool.ok6, label %xiao.fn.error
dynamic.bool.ok6:
  %t13 = extractvalue %xiao.value %t10, 1
  %t14 = trunc i64 %t13 to i1
  store %xiao.value %t10, ptr %t15
  call void @xiao_runtime_value_release_any(ptr %t15)
  br i1 %t14, label %dynamic.if.then7, label %dynamic.if.next8
dynamic.if.then7:
  %t16 = call %xiao.value @xiao_runtime_value_int(i64 7)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  store %xiao.value %t16, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.next8:
  br label %dynamic.if.merge9
dynamic.if.merge9:
  %t17 = call %xiao.value @xiao_runtime_value_int(i64 2)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site1)
  store %xiao.value %t17, ptr %xiao.return.site1
  store ptr %xiao.return.site1, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  %t18 = call i32 @xiao_runtime_error_class()
  %t19 = icmp eq i32 %t18, 0
  br i1 %t19, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 106)
  br label %xiao.fn.error
abi.ok10:
  %t20 = load ptr, ptr %xiao.return.source
  %t21 = icmp ne ptr %t20, null
  br i1 %t21, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t22 = load i1, ptr %xiao.return.temporary
  br i1 %t22, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t23 = call i32 @xiao_runtime_value_copy(ptr %t20, ptr %xiao.function.result)
  %t24 = icmp eq i32 %t23, 0
  br i1 %t24, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.fn.error
abi.ok12:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t25 = load %xiao.value, ptr %t20
  store %xiao.value %t25, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t20
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site1)
  %t26 = call i32 @xiao_runtime_error_class()
  %t27 = icmp eq i32 %t26, 0
  br i1 %t27, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 106)
  br label %xiao.fn.error
abi.ok14:
  ret i32 0
xiao.fn.error:
  %t28 = call i32 @xiao_runtime_error_class()
  %t29 = icmp eq i32 %t28, 2
  br i1 %t29, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_any(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t30 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t31 = insertvalue %xiao.bytes zeroinitializer, ptr %t30, 0
  %t32 = insertvalue %xiao.bytes %t31, i64 5, 1
  %t33 = getelementptr inbounds [7 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t34 = insertvalue %xiao.bytes zeroinitializer, ptr %t33, 0
  %t35 = insertvalue %xiao.bytes %t34, i64 6, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t32, %xiao.bytes %t35, i64 16, i64 106)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  %t36 = call i32 @xiao_runtime_error_class()
  ret i32 %t36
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 106)
  br label %xiao.fn.error
abi.ok2:
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  %t6 = call i32 @xiao_runtime_error_class()
  %t7 = icmp eq i32 %t6, 0
  br i1 %t7, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 106)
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
  %t10 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t11 = insertvalue %xiao.bytes zeroinitializer, ptr %t10, 0
  %t12 = insertvalue %xiao.bytes %t11, i64 5, 1
  %t13 = getelementptr inbounds [16 x i8], ptr @.xiao.bytes8, i64 0, i64 0
  %t14 = insertvalue %xiao.bytes zeroinitializer, ptr %t13, 0
  %t15 = insertvalue %xiao.bytes %t14, i64 15, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t12, %xiao.bytes %t15, i64 0, i64 106)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  %t16 = call i32 @xiao_runtime_error_class()
  ret i32 %t16
}

