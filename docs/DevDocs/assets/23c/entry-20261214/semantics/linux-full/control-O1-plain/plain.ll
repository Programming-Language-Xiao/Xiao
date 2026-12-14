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
  %t8 = alloca %xiao.value
  %t16 = alloca %xiao.value
  %t17 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t24 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t32 = alloca %xiao.value
  %t40 = alloca %xiao.value
  %t41 = alloca %xiao.value
  %t42 = alloca %xiao.value
  %t46 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t54 = alloca %xiao.value, i64 1
  %t58 = alloca %xiao.value
  %t60 = alloca %xiao.value
  %t61 = alloca %xiao.value
  %t69 = alloca %xiao.value
  %t70 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t75 = alloca %xiao.value
  %t76 = alloca %xiao.value
  %t77 = alloca %xiao.value
  %t78 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t7 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t7, ptr %slot0
  br label %dynamic.while.cond2
dynamic.while.cond2:
  store %xiao.value zeroinitializer, ptr %t8
  %t9 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t8)
  %t10 = icmp eq i32 %t9, 0
  br i1 %t10, label %abi.ok5, label %abi.status.fail6
abi.status.fail6:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.error.terminal
abi.ok5:
  %t11 = load %xiao.value, ptr %t8
  %t12 = call %xiao.value @xiao_runtime_value_int(i64 4)
  %t13 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t14 = insertvalue %xiao.bytes zeroinitializer, ptr %t13, 0
  %t15 = insertvalue %xiao.bytes %t14, i64 2, 1
  store %xiao.value %t11, ptr %t16
  store %xiao.value %t12, ptr %t17
  store %xiao.value zeroinitializer, ptr %t18
  %t19 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t15, ptr %t16, ptr %t17, ptr %t18)
  %t20 = icmp eq i32 %t19, 0
  br i1 %t20, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 88, i64 97)
  br label %dynamic.binary.fail8
abi.ok10:
  %t21 = load %xiao.value, ptr %t18
  store %xiao.value %t11, ptr %t22
  call void @xiao_runtime_value_release_strong(ptr %t22)
  store %xiao.value %t12, ptr %t23
  call void @xiao_runtime_value_release_strong(ptr %t23)
  br label %dynamic.binary.continue9
dynamic.binary.fail8:
  store %xiao.value %t12, ptr %t24
  call void @xiao_runtime_value_release_strong(ptr %t24)
  br label %dynamic.binary.left.fail7
dynamic.binary.left.fail7:
  store %xiao.value %t11, ptr %t25
  call void @xiao_runtime_value_release_strong(ptr %t25)
  br label %xiao.error.terminal
dynamic.binary.continue9:
  %t26 = extractvalue %xiao.value %t21, 0
  %t27 = icmp eq i32 %t26, 1
  br i1 %t27, label %dynamic.bool.ok12, label %xiao.error.terminal
dynamic.bool.ok12:
  %t28 = extractvalue %xiao.value %t21, 1
  %t29 = trunc i64 %t28 to i1
  store %xiao.value %t21, ptr %t30
  call void @xiao_runtime_value_release_strong(ptr %t30)
  br i1 %t29, label %dynamic.while.body3, label %dynamic.while.end4
dynamic.while.body3:
  store %xiao.value zeroinitializer, ptr %t31
  store %xiao.value zeroinitializer, ptr %t32
  %t33 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t32)
  %t34 = icmp eq i32 %t33, 0
  br i1 %t34, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %dynamic.call.arguments.fail13
abi.ok15:
  %t35 = load %xiao.value, ptr %t32
  %t36 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t37 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t38 = insertvalue %xiao.bytes zeroinitializer, ptr %t37, 0
  %t39 = insertvalue %xiao.bytes %t38, i64 2, 1
  store %xiao.value %t35, ptr %t40
  store %xiao.value %t36, ptr %t41
  store %xiao.value zeroinitializer, ptr %t42
  %t43 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t39, ptr %t40, ptr %t41, ptr %t42)
  %t44 = icmp eq i32 %t43, 0
  br i1 %t44, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 115, i64 124)
  br label %dynamic.binary.fail18
abi.ok20:
  %t45 = load %xiao.value, ptr %t42
  store %xiao.value %t35, ptr %t46
  call void @xiao_runtime_value_release_strong(ptr %t46)
  store %xiao.value %t36, ptr %t47
  call void @xiao_runtime_value_release_strong(ptr %t47)
  br label %dynamic.binary.continue19
dynamic.binary.fail18:
  store %xiao.value %t36, ptr %t48
  call void @xiao_runtime_value_release_strong(ptr %t48)
  br label %dynamic.binary.left.fail17
dynamic.binary.left.fail17:
  store %xiao.value %t35, ptr %t49
  call void @xiao_runtime_value_release_strong(ptr %t49)
  br label %dynamic.call.arguments.fail13
dynamic.binary.continue19:
  store %xiao.value %t45, ptr %t31
  br label %dynamic.call.arguments.ready14
dynamic.call.arguments.fail13:
  call void @xiao_runtime_value_release_strong(ptr %t31)
  br label %xiao.error.terminal
dynamic.call.arguments.ready14:
  store %xiao.value zeroinitializer, ptr %t50
  call void @xiao.fn.54270e5fc7c10a07(ptr %t50, ptr %t31)
  call void @xiao_runtime_value_release_strong(ptr %t31)
  %t51 = call i32 @xiao_runtime_error_class()
  %t52 = icmp eq i32 %t51, 0
  br i1 %t52, label %dynamic.call.ok22, label %dynamic.call.fail23
dynamic.call.fail23:
  br label %xiao.error.terminal
dynamic.call.ok22:
  %t53 = load %xiao.value, ptr %t50
  %t55 = getelementptr inbounds %xiao.value, ptr %t54, i64 0
  store %xiao.value %t53, ptr %t55
  %t56 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t54, i64 1, i64 127)
  %t57 = icmp eq i32 %t56, 0
  br i1 %t57, label %abi.ok24, label %abi.status.fail25
abi.status.fail25:
  call i32 @xiao_runtime_error_attach_span(i64 102, i64 126)
  br label %xiao.error.terminal
abi.ok24:
  store %xiao.value %t53, ptr %t58
  call void @xiao_runtime_value_release_strong(ptr %t58)
  %t59 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t59, ptr %t60
  call void @xiao_runtime_value_release_strong(ptr %t60)
  store %xiao.value zeroinitializer, ptr %t61
  %t62 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t61)
  %t63 = icmp eq i32 %t62, 0
  br i1 %t63, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.error.terminal
abi.ok26:
  %t64 = load %xiao.value, ptr %t61
  %t65 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t66 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t67 = insertvalue %xiao.bytes zeroinitializer, ptr %t66, 0
  %t68 = insertvalue %xiao.bytes %t67, i64 3, 1
  store %xiao.value %t64, ptr %t69
  store %xiao.value %t65, ptr %t70
  store %xiao.value zeroinitializer, ptr %t71
  %t72 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t68, ptr %t69, ptr %t70, ptr %t71)
  %t73 = icmp eq i32 %t72, 0
  br i1 %t73, label %abi.ok31, label %abi.status.fail32
abi.status.fail32:
  call i32 @xiao_runtime_error_attach_span(i64 139, i64 148)
  br label %dynamic.binary.fail29
abi.ok31:
  %t74 = load %xiao.value, ptr %t71
  store %xiao.value %t64, ptr %t75
  call void @xiao_runtime_value_release_strong(ptr %t75)
  store %xiao.value %t65, ptr %t76
  call void @xiao_runtime_value_release_strong(ptr %t76)
  br label %dynamic.binary.continue30
dynamic.binary.fail29:
  store %xiao.value %t65, ptr %t77
  call void @xiao_runtime_value_release_strong(ptr %t77)
  br label %dynamic.binary.left.fail28
dynamic.binary.left.fail28:
  store %xiao.value %t64, ptr %t78
  call void @xiao_runtime_value_release_strong(ptr %t78)
  br label %xiao.error.terminal
dynamic.binary.continue30:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t74, ptr %slot0
  br label %dynamic.while.cond2
dynamic.while.end4:
  %t79 = call i32 @xiao_runtime_error_class()
  %t80 = icmp eq i32 %t79, 0
  br i1 %t80, label %abi.ok33, label %abi.status.fail34
abi.status.fail34:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.error.terminal
abi.ok33:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t81 = call i32 @xiao_runtime_error_class()
  %t82 = icmp eq i32 %t81, 2
  br i1 %t82, label %xiao.error.report35, label %xiao.error.unmatched36
xiao.error.unmatched36:
  br label %xiao.error.report35
xiao.error.report35:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t83 = call i32 @xiao_runtime_error_exit_code()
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
  %t12 = call %xiao.value @xiao_runtime_value_int(i64 1)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t12, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.next6:
  br label %dynamic.if.merge7
dynamic.if.merge7:
  %t13 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  store %xiao.value %t13, ptr %xiao.return.site1
  store ptr %xiao.return.site1, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t14 = call i32 @xiao_runtime_error_class()
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 72)
  br label %xiao.fn.error
abi.ok8:
  %t16 = load ptr, ptr %xiao.return.source
  %t17 = icmp ne ptr %t16, null
  br i1 %t17, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t18 = load i1, ptr %xiao.return.temporary
  br i1 %t18, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t19 = call i32 @xiao_runtime_value_copy(ptr %t16, ptr %xiao.function.result)
  %t20 = icmp eq i32 %t19, 0
  br i1 %t20, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 149)
  br label %xiao.fn.error
abi.ok10:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t21 = load %xiao.value, ptr %t16
  store %xiao.value %t21, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t16
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  %t22 = call i32 @xiao_runtime_error_class()
  %t23 = icmp eq i32 %t22, 0
  br i1 %t23, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 72)
  br label %xiao.fn.error
abi.ok12:
  ret void
xiao.fn.error:
  %t24 = call i32 @xiao_runtime_error_class()
  %t25 = icmp eq i32 %t24, 2
  br i1 %t25, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t26 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t27 = insertvalue %xiao.bytes zeroinitializer, ptr %t26, 0
  %t28 = insertvalue %xiao.bytes %t27, i64 5, 1
  %t29 = getelementptr inbounds [7 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t30 = insertvalue %xiao.bytes zeroinitializer, ptr %t29, 0
  %t31 = insertvalue %xiao.bytes %t30, i64 6, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t28, %xiao.bytes %t31, i64 0, i64 72)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

