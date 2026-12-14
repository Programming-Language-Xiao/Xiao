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

; xiao.source-map statement 0..72
; xiao.source-map if 33..62
; xiao.source-map return 49..57
; xiao.source-map return 62..70
; xiao.source-map statement 72..81
; xiao.source-map while 82..149
; xiao.source-map statement 102..126
; xiao.source-map statement 131..148
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [3 x i8] c"lt\00"
@.xiao.bytes2 = private unnamed_addr constant [3 x i8] c"gt\00"
@.xiao.bytes3 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes4 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes5 = private unnamed_addr constant [7 x i8] c"choose\00"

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
  %t9 = alloca %xiao.value
  %t10 = alloca %xiao.value
  %t15 = alloca %xiao.value
  %t19 = alloca %xiao.bytes
  %t20 = alloca %xiao.value
  %t21 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t34 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t36 = alloca %xiao.value
  %t41 = alloca %xiao.value
  %t45 = alloca %xiao.bytes
  %t46 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t52 = alloca %xiao.value
  %t53 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t55 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t60 = alloca %xiao.value, i64 1
  %t64 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t67 = alloca %xiao.value
  %t68 = alloca %xiao.value
  %t73 = alloca %xiao.value
  %t77 = alloca %xiao.bytes
  %t78 = alloca %xiao.value
  %t79 = alloca %xiao.value
  %t80 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t85 = alloca %xiao.value
  %t86 = alloca %xiao.value
  %t87 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t9
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t9, i64 0)
  %t8 = load %xiao.value, ptr %t9
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t8, ptr %slot0
  br label %dynamic.while.cond2
dynamic.while.cond2:
  store %xiao.value zeroinitializer, ptr %t10
  %t11 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t10)
  %t12 = icmp eq i32 %t11, 0
  br i1 %t12, label %abi.ok5, label %abi.status.fail6
abi.status.fail6:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.error.terminal
abi.ok5:
  %t13 = load %xiao.value, ptr %t10
  store %xiao.value zeroinitializer, ptr %t15
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t15, i64 4)
  %t14 = load %xiao.value, ptr %t15
  %t16 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t17 = insertvalue %xiao.bytes zeroinitializer, ptr %t16, 0
  %t18 = insertvalue %xiao.bytes %t17, i64 2, 1
  store %xiao.bytes %t18, ptr %t19
  store %xiao.value %t13, ptr %t20
  store %xiao.value %t14, ptr %t21
  store %xiao.value zeroinitializer, ptr %t22
  %t23 = call i32 @xiao_runtime_value_binary(ptr %t19, ptr %t20, ptr %t21, ptr %t22)
  %t24 = icmp eq i32 %t23, 0
  br i1 %t24, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 88, i64 97)
  br label %dynamic.binary.fail8
abi.ok10:
  %t25 = load %xiao.value, ptr %t22
  store %xiao.value %t13, ptr %t26
  call void @xiao_runtime_value_release_strong(ptr %t26)
  store %xiao.value %t14, ptr %t27
  call void @xiao_runtime_value_release_strong(ptr %t27)
  br label %dynamic.binary.continue9
dynamic.binary.fail8:
  store %xiao.value %t14, ptr %t28
  call void @xiao_runtime_value_release_strong(ptr %t28)
  br label %dynamic.binary.left.fail7
dynamic.binary.left.fail7:
  store %xiao.value %t13, ptr %t29
  call void @xiao_runtime_value_release_strong(ptr %t29)
  br label %xiao.error.terminal
dynamic.binary.continue9:
  %t30 = extractvalue %xiao.value %t25, 0
  %t31 = icmp eq i32 %t30, 1
  br i1 %t31, label %dynamic.bool.ok12, label %xiao.error.terminal
dynamic.bool.ok12:
  %t32 = extractvalue %xiao.value %t25, 1
  %t33 = trunc i64 %t32 to i1
  store %xiao.value %t25, ptr %t34
  call void @xiao_runtime_value_release_strong(ptr %t34)
  br i1 %t33, label %dynamic.while.body3, label %dynamic.while.end4
dynamic.while.body3:
  store %xiao.value zeroinitializer, ptr %t35
  store %xiao.value zeroinitializer, ptr %t36
  %t37 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t36)
  %t38 = icmp eq i32 %t37, 0
  br i1 %t38, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %dynamic.call.arguments.fail13
abi.ok15:
  %t39 = load %xiao.value, ptr %t36
  store %xiao.value zeroinitializer, ptr %t41
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t41, i64 1)
  %t40 = load %xiao.value, ptr %t41
  %t42 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t43 = insertvalue %xiao.bytes zeroinitializer, ptr %t42, 0
  %t44 = insertvalue %xiao.bytes %t43, i64 2, 1
  store %xiao.bytes %t44, ptr %t45
  store %xiao.value %t39, ptr %t46
  store %xiao.value %t40, ptr %t47
  store %xiao.value zeroinitializer, ptr %t48
  %t49 = call i32 @xiao_runtime_value_binary(ptr %t45, ptr %t46, ptr %t47, ptr %t48)
  %t50 = icmp eq i32 %t49, 0
  br i1 %t50, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 115, i64 124)
  br label %dynamic.binary.fail18
abi.ok20:
  %t51 = load %xiao.value, ptr %t48
  store %xiao.value %t39, ptr %t52
  call void @xiao_runtime_value_release_strong(ptr %t52)
  store %xiao.value %t40, ptr %t53
  call void @xiao_runtime_value_release_strong(ptr %t53)
  br label %dynamic.binary.continue19
dynamic.binary.fail18:
  store %xiao.value %t40, ptr %t54
  call void @xiao_runtime_value_release_strong(ptr %t54)
  br label %dynamic.binary.left.fail17
dynamic.binary.left.fail17:
  store %xiao.value %t39, ptr %t55
  call void @xiao_runtime_value_release_strong(ptr %t55)
  br label %dynamic.call.arguments.fail13
dynamic.binary.continue19:
  store %xiao.value %t51, ptr %t35
  br label %dynamic.call.arguments.ready14
dynamic.call.arguments.fail13:
  call void @xiao_runtime_value_release_strong(ptr %t35)
  br label %xiao.error.terminal
dynamic.call.arguments.ready14:
  store %xiao.value zeroinitializer, ptr %t56
  call void @xiao.fn.54270e5fc7c10a07(ptr %t56, ptr %t35)
  call void @xiao_runtime_value_release_strong(ptr %t35)
  %t57 = call i32 @xiao_runtime_error_class()
  %t58 = icmp eq i32 %t57, 0
  br i1 %t58, label %dynamic.call.ok22, label %dynamic.call.fail23
dynamic.call.fail23:
  br label %xiao.error.terminal
dynamic.call.ok22:
  %t59 = load %xiao.value, ptr %t56
  %t61 = getelementptr inbounds %xiao.value, ptr %t60, i64 0
  store %xiao.value %t59, ptr %t61
  %t62 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t60, i64 1, i64 127)
  %t63 = icmp eq i32 %t62, 0
  br i1 %t63, label %abi.ok24, label %abi.status.fail25
abi.status.fail25:
  call i32 @xiao_runtime_error_attach_span(i64 102, i64 126)
  br label %xiao.error.terminal
abi.ok24:
  store %xiao.value %t59, ptr %t64
  call void @xiao_runtime_value_release_strong(ptr %t64)
  store %xiao.value zeroinitializer, ptr %t66
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t66)
  %t65 = load %xiao.value, ptr %t66
  store %xiao.value %t65, ptr %t67
  call void @xiao_runtime_value_release_strong(ptr %t67)
  store %xiao.value zeroinitializer, ptr %t68
  %t69 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t68)
  %t70 = icmp eq i32 %t69, 0
  br i1 %t70, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.error.terminal
abi.ok26:
  %t71 = load %xiao.value, ptr %t68
  store %xiao.value zeroinitializer, ptr %t73
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t73, i64 1)
  %t72 = load %xiao.value, ptr %t73
  %t74 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t75 = insertvalue %xiao.bytes zeroinitializer, ptr %t74, 0
  %t76 = insertvalue %xiao.bytes %t75, i64 3, 1
  store %xiao.bytes %t76, ptr %t77
  store %xiao.value %t71, ptr %t78
  store %xiao.value %t72, ptr %t79
  store %xiao.value zeroinitializer, ptr %t80
  %t81 = call i32 @xiao_runtime_value_binary(ptr %t77, ptr %t78, ptr %t79, ptr %t80)
  %t82 = icmp eq i32 %t81, 0
  br i1 %t82, label %abi.ok31, label %abi.status.fail32
abi.status.fail32:
  call i32 @xiao_runtime_error_attach_span(i64 139, i64 148)
  br label %dynamic.binary.fail29
abi.ok31:
  %t83 = load %xiao.value, ptr %t80
  store %xiao.value %t71, ptr %t84
  call void @xiao_runtime_value_release_strong(ptr %t84)
  store %xiao.value %t72, ptr %t85
  call void @xiao_runtime_value_release_strong(ptr %t85)
  br label %dynamic.binary.continue30
dynamic.binary.fail29:
  store %xiao.value %t72, ptr %t86
  call void @xiao_runtime_value_release_strong(ptr %t86)
  br label %dynamic.binary.left.fail28
dynamic.binary.left.fail28:
  store %xiao.value %t71, ptr %t87
  call void @xiao_runtime_value_release_strong(ptr %t87)
  br label %xiao.error.terminal
dynamic.binary.continue30:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t83, ptr %slot0
  br label %dynamic.while.cond2
dynamic.while.end4:
  %t88 = call i32 @xiao_runtime_error_class()
  %t89 = icmp eq i32 %t88, 0
  br i1 %t89, label %abi.ok33, label %abi.status.fail34
abi.status.fail34:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.error.terminal
abi.ok33:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t90 = call i32 @xiao_runtime_error_class()
  %t91 = icmp eq i32 %t90, 2
  br i1 %t91, label %xiao.error.report35, label %xiao.error.unmatched36
xiao.error.unmatched36:
  br label %xiao.error.report35
xiao.error.report35:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t92 = call i32 @xiao_runtime_error_exit_code()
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

define void @xiao.fn.54270e5fc7c10a07(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.site1 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.value
  %t11 = alloca %xiao.value
  %t13 = alloca %xiao.value
  %t15 = alloca %xiao.value
  %t31 = alloca %xiao.bytes
  %t35 = alloca %xiao.bytes
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store %xiao.value zeroinitializer, ptr %xiao.return.site1
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t3
  %t4 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t3)
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.fn.error
abi.ok2:
  %t6 = load %xiao.value, ptr %t3
  %t7 = extractvalue %xiao.value %t6, 0
  %t8 = icmp eq i32 %t7, 1
  br i1 %t8, label %dynamic.bool.ok4, label %xiao.fn.error
dynamic.bool.ok4:
  %t9 = extractvalue %xiao.value %t6, 1
  %t10 = trunc i64 %t9 to i1
  store %xiao.value %t6, ptr %t11
  call void @xiao_runtime_value_release_strong(ptr %t11)
  br i1 %t10, label %dynamic.if.then5, label %dynamic.if.next6
dynamic.if.then5:
  store %xiao.value zeroinitializer, ptr %t13
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t13, i64 1)
  %t12 = load %xiao.value, ptr %t13
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t12, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.next6:
  br label %dynamic.if.merge7
dynamic.if.merge7:
  store %xiao.value zeroinitializer, ptr %t15
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t15, i64 0)
  %t14 = load %xiao.value, ptr %t15
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  store %xiao.value %t14, ptr %xiao.return.site1
  store ptr %xiao.return.site1, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t16 = call i32 @xiao_runtime_error_class()
  %t17 = icmp eq i32 %t16, 0
  br i1 %t17, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 72)
  br label %xiao.fn.error
abi.ok8:
  %t18 = load ptr, ptr %xiao.return.source
  %t19 = icmp ne ptr %t18, null
  br i1 %t19, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t20 = load i1, ptr %xiao.return.temporary
  br i1 %t20, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t21 = call i32 @xiao_runtime_value_copy(ptr %t18, ptr %xiao.function.result)
  %t22 = icmp eq i32 %t21, 0
  br i1 %t22, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.fn.error
abi.ok10:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t23 = load %xiao.value, ptr %t18
  store %xiao.value %t23, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t18
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  %t24 = call i32 @xiao_runtime_error_class()
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 72)
  br label %xiao.fn.error
abi.ok12:
  ret void
xiao.fn.error:
  %t26 = call i32 @xiao_runtime_error_class()
  %t27 = icmp eq i32 %t26, 2
  br i1 %t27, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t28 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t29 = insertvalue %xiao.bytes zeroinitializer, ptr %t28, 0
  %t30 = insertvalue %xiao.bytes %t29, i64 5, 1
  store %xiao.bytes %t30, ptr %t31
  %t32 = getelementptr inbounds [7 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t33 = insertvalue %xiao.bytes zeroinitializer, ptr %t32, 0
  %t34 = insertvalue %xiao.bytes %t33, i64 6, 1
  store %xiao.bytes %t34, ptr %t35
  call void @xiao_runtime_error_push_native_frame(ptr %t31, ptr %t35, i64 0, i64 72)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

