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
  %t18 = alloca i32, i64 1
  %t40 = alloca %xiao.table.descriptor.v2
  %t41 = alloca ptr
  %t46 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t51 = alloca %xiao.value
  %t52 = alloca %xiao.value, i64 1
  %t55 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t60 = alloca %xiao.bytes
  %t64 = alloca %xiao.value, i64 1
  %t68 = alloca %xiao.value
  %t70 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t72 = alloca %xiao.value
  %t76 = alloca %xiao.value
  %t77 = alloca %xiao.value, i64 1
  %t80 = alloca %xiao.value
  %t81 = alloca %xiao.value
  %t85 = alloca %xiao.bytes
  %t89 = alloca %xiao.value, i64 1
  %t93 = alloca %xiao.value
  %t95 = alloca %xiao.value
  %t96 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t9 = getelementptr inbounds [8 x i8], ptr @.xiao.table1, i64 0, i64 0
  %t10 = insertvalue %xiao.bytes zeroinitializer, ptr %t9, 0
  %t11 = insertvalue %xiao.bytes %t10, i64 7, 1
  %t13 = insertvalue %xiao.table.descriptor zeroinitializer, %xiao.bytes %t11, 0
  %t14 = insertvalue %xiao.table.descriptor %t13, i32 1, 1
  %t15 = insertvalue %xiao.table.descriptor %t14, ptr null, 2
  %t16 = insertvalue %xiao.table.descriptor %t15, i64 0, 3
  store %xiao.table.descriptor %t16, ptr %t12
  %t19 = getelementptr i32, ptr %t18, i64 0
  store i32 1, ptr %t19
  %t20 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t21 = insertvalue %xiao.bytes zeroinitializer, ptr %t20, 0
  %t22 = insertvalue %xiao.bytes %t21, i64 12, 1
  %t23 = insertvalue %xiao.table.method zeroinitializer, %xiao.bytes %t22, 0
  %t24 = insertvalue %xiao.table.method %t23, i64 10957865970655629159, 1
  %t25 = insertvalue %xiao.table.method %t24, ptr %t18, 2
  %t26 = insertvalue %xiao.table.method %t25, i64 1, 3
  %t27 = insertvalue %xiao.table.method %t26, i32 2, 4
  %t28 = insertvalue %xiao.table.method %t27, i8 1, 5
  %t29 = insertvalue %xiao.table.method %t28, ptr @xiao.table.0.method.0, 6
  %t30 = getelementptr %xiao.table.method, ptr %t17, i64 0
  store %xiao.table.method %t29, ptr %t30
  %t31 = load %xiao.table.descriptor, ptr %t12
  %t32 = insertvalue %xiao.table.descriptor.v2 zeroinitializer, i32 88, 0
  %t33 = insertvalue %xiao.table.descriptor.v2 %t32, i32 1, 1
  %t34 = insertvalue %xiao.table.descriptor.v2 %t33, %xiao.table.descriptor %t31, 2
  %t35 = insertvalue %xiao.table.descriptor.v2 %t34, ptr %t17, 3
  %t36 = insertvalue %xiao.table.descriptor.v2 %t35, i64 1, 4
  %t37 = insertvalue %xiao.table.descriptor.v2 %t36, ptr @xiao.table.0.fields, 5
  %t38 = insertvalue %xiao.table.descriptor.v2 %t37, ptr null, 6
  %t39 = insertvalue %xiao.table.descriptor.v2 %t38, ptr null, 7
  store %xiao.table.descriptor.v2 %t39, ptr %t40
  store ptr null, ptr %t41
  %t42 = call i32 @xiao_runtime_table_new_v2_with_args(ptr %t40, ptr %t8, i64 0, ptr %t41)
  %t43 = icmp eq i32 %t42, 0
  br i1 %t43, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.error.terminal
abi.ok2:
  %t44 = load ptr, ptr %t41
  store %xiao.value zeroinitializer, ptr %t46
  call void @xiao_runtime_value_table_owned(ptr sret(%xiao.value) %t46, ptr %t44)
  %t45 = load %xiao.value, ptr %t46
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t45, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t47
  %t48 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t47)
  %t49 = icmp eq i32 %t48, 0
  br i1 %t49, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.error.terminal
abi.ok4:
  %t50 = load %xiao.value, ptr %t47
  store %xiao.value zeroinitializer, ptr %t51
  store %xiao.value %t50, ptr %t51
  %t53 = getelementptr %xiao.value, ptr %t52, i64 0
  store %xiao.value zeroinitializer, ptr %t53
  store %xiao.value zeroinitializer, ptr %t55
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t55, i8 0)
  %t54 = load %xiao.value, ptr %t55
  store %xiao.value %t54, ptr %t53
  store %xiao.value zeroinitializer, ptr %t56
  %t57 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t58 = insertvalue %xiao.bytes zeroinitializer, ptr %t57, 0
  %t59 = insertvalue %xiao.bytes %t58, i64 12, 1
  store %xiao.bytes %t59, ptr %t60
  %t61 = call i32 @xiao_runtime_table_call(ptr %t51, ptr %t60, i64 10957865970655629159, ptr %t52, i64 1, ptr %t56)
  %t62 = icmp eq i32 %t61, 0
  br i1 %t62, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 136, i64 157)
  br label %table.call.fail6
abi.ok8:
  call void @xiao_runtime_value_release_any(ptr %t51)
  call void @xiao_runtime_value_release_any(ptr %t53)
  br label %table.call.continue7
table.call.fail6:
  call void @xiao_runtime_value_release_any(ptr %t51)
  call void @xiao_runtime_value_release_any(ptr %t53)
  br label %xiao.error.terminal
table.call.continue7:
  %t63 = load %xiao.value, ptr %t56
  %t65 = getelementptr inbounds %xiao.value, ptr %t64, i64 0
  store %xiao.value %t63, ptr %t65
  %t66 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t64, i64 1, i64 127)
  %t67 = icmp eq i32 %t66, 0
  br i1 %t67, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 130, i64 158)
  br label %xiao.error.terminal
abi.ok10:
  store %xiao.value %t63, ptr %t68
  call void @xiao_runtime_value_release_strong(ptr %t68)
  store %xiao.value zeroinitializer, ptr %t70
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t70)
  %t69 = load %xiao.value, ptr %t70
  store %xiao.value %t69, ptr %t71
  call void @xiao_runtime_value_release_strong(ptr %t71)
  store %xiao.value zeroinitializer, ptr %t72
  %t73 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t72)
  %t74 = icmp eq i32 %t73, 0
  br i1 %t74, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.error.terminal
abi.ok12:
  %t75 = load %xiao.value, ptr %t72
  store %xiao.value zeroinitializer, ptr %t76
  store %xiao.value %t75, ptr %t76
  %t78 = getelementptr %xiao.value, ptr %t77, i64 0
  store %xiao.value zeroinitializer, ptr %t78
  store %xiao.value zeroinitializer, ptr %t80
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t80, i8 1)
  %t79 = load %xiao.value, ptr %t80
  store %xiao.value %t79, ptr %t78
  store %xiao.value zeroinitializer, ptr %t81
  %t82 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t83 = insertvalue %xiao.bytes zeroinitializer, ptr %t82, 0
  %t84 = insertvalue %xiao.bytes %t83, i64 12, 1
  store %xiao.bytes %t84, ptr %t85
  %t86 = call i32 @xiao_runtime_table_call(ptr %t76, ptr %t85, i64 10957865970655629159, ptr %t77, i64 1, ptr %t81)
  %t87 = icmp eq i32 %t86, 0
  br i1 %t87, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 165, i64 185)
  br label %table.call.fail14
abi.ok16:
  call void @xiao_runtime_value_release_any(ptr %t76)
  call void @xiao_runtime_value_release_any(ptr %t78)
  br label %table.call.continue15
table.call.fail14:
  call void @xiao_runtime_value_release_any(ptr %t76)
  call void @xiao_runtime_value_release_any(ptr %t78)
  br label %xiao.error.terminal
table.call.continue15:
  %t88 = load %xiao.value, ptr %t81
  %t90 = getelementptr inbounds %xiao.value, ptr %t89, i64 0
  store %xiao.value %t88, ptr %t90
  %t91 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t89, i64 1, i64 127)
  %t92 = icmp eq i32 %t91, 0
  br i1 %t92, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 159, i64 186)
  br label %xiao.error.terminal
abi.ok18:
  store %xiao.value %t88, ptr %t93
  call void @xiao_runtime_value_release_strong(ptr %t93)
  store %xiao.value zeroinitializer, ptr %t95
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t95)
  %t94 = load %xiao.value, ptr %t95
  store %xiao.value %t94, ptr %t96
  call void @xiao_runtime_value_release_strong(ptr %t96)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t97 = call i32 @xiao_runtime_error_class()
  %t98 = icmp eq i32 %t97, 0
  br i1 %t98, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.error.terminal
abi.ok20:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t99 = call i32 @xiao_runtime_error_class()
  %t100 = icmp eq i32 %t99, 2
  br i1 %t100, label %xiao.error.report22, label %xiao.error.unmatched23
xiao.error.unmatched23:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  br label %xiao.error.report22
xiao.error.report22:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t101 = call i32 @xiao_runtime_error_exit_code()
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
  %t17 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t35 = alloca %xiao.bytes
  %t39 = alloca %xiao.bytes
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
  store %xiao.value zeroinitializer, ptr %t17
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t17, i64 7)
  %t16 = load %xiao.value, ptr %t17
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  store %xiao.value %t16, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.next8:
  br label %dynamic.if.merge9
dynamic.if.merge9:
  store %xiao.value zeroinitializer, ptr %t19
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t19, i64 2)
  %t18 = load %xiao.value, ptr %t19
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site1)
  store %xiao.value %t18, ptr %xiao.return.site1
  store ptr %xiao.return.site1, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  %t20 = call i32 @xiao_runtime_error_class()
  %t21 = icmp eq i32 %t20, 0
  br i1 %t21, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 106)
  br label %xiao.fn.error
abi.ok10:
  %t22 = load ptr, ptr %xiao.return.source
  %t23 = icmp ne ptr %t22, null
  br i1 %t23, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t24 = load i1, ptr %xiao.return.temporary
  br i1 %t24, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t25 = call i32 @xiao_runtime_value_copy(ptr %t22, ptr %xiao.function.result)
  %t26 = icmp eq i32 %t25, 0
  br i1 %t26, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
  br label %xiao.fn.error
abi.ok12:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t27 = load %xiao.value, ptr %t22
  store %xiao.value %t27, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t22
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site1)
  %t28 = call i32 @xiao_runtime_error_class()
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 106)
  br label %xiao.fn.error
abi.ok14:
  ret i32 0
xiao.fn.error:
  %t30 = call i32 @xiao_runtime_error_class()
  %t31 = icmp eq i32 %t30, 2
  br i1 %t31, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_any(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t32 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t33 = insertvalue %xiao.bytes zeroinitializer, ptr %t32, 0
  %t34 = insertvalue %xiao.bytes %t33, i64 5, 1
  store %xiao.bytes %t34, ptr %t35
  %t36 = getelementptr inbounds [7 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t37 = insertvalue %xiao.bytes zeroinitializer, ptr %t36, 0
  %t38 = insertvalue %xiao.bytes %t37, i64 6, 1
  store %xiao.bytes %t38, ptr %t39
  call void @xiao_runtime_error_push_native_frame(ptr %t35, ptr %t39, i64 16, i64 106)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  %t40 = call i32 @xiao_runtime_error_class()
  ret i32 %t40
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 187)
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 106)
  br label %xiao.fn.error
abi.ok2:
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  %t7 = call i32 @xiao_runtime_error_class()
  %t8 = icmp eq i32 %t7, 0
  br i1 %t8, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 106)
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
  %t11 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t12 = insertvalue %xiao.bytes zeroinitializer, ptr %t11, 0
  %t13 = insertvalue %xiao.bytes %t12, i64 5, 1
  store %xiao.bytes %t13, ptr %t14
  %t15 = getelementptr inbounds [16 x i8], ptr @.xiao.bytes8, i64 0, i64 0
  %t16 = insertvalue %xiao.bytes zeroinitializer, ptr %t15, 0
  %t17 = insertvalue %xiao.bytes %t16, i64 15, 1
  store %xiao.bytes %t17, ptr %t18
  call void @xiao_runtime_error_push_native_frame(ptr %t14, ptr %t18, i64 0, i64 106)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  %t19 = call i32 @xiao_runtime_error_class()
  ret i32 %t19
}

