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

; xiao.source-map statement 0..129
; xiao.source-map statement 40..60
; xiao.source-map if 65..111
; xiao.source-map return 86..106
; xiao.source-map return 111..127
; xiao.source-map statement 129..139
; xiao.source-map statement 140..149
; xiao.source-map while 150..222
; xiao.source-map statement 170..199
; xiao.source-map statement 204..221
; xiao.source-map statement 222..234
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [6 x i8] c"minus\00"
@.xiao.bytes2 = private unnamed_addr constant [3 x i8] c"lt\00"
@.xiao.bytes3 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes4 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes5 = private unnamed_addr constant [4 x i8] c"rem\00"
@.xiao.bytes6 = private unnamed_addr constant [3 x i8] c"lt\00"
@.xiao.bytes7 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes8 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes9 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes10 = private unnamed_addr constant [4 x i8] c"mix\00"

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
  %slot1 = alloca %xiao.value
  %t11 = alloca %xiao.value
  %t12 = alloca %xiao.value
  %t16 = alloca %xiao.value
  %t17 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t33 = alloca %xiao.value
  %t34 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t36 = alloca %xiao.value
  %t41 = alloca %xiao.value
  %t42 = alloca %xiao.value
  %t46 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t53 = alloca %xiao.value
  %t60 = alloca %xiao.value
  %t61 = alloca %xiao.value
  %t62 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t67 = alloca %xiao.value
  %t68 = alloca %xiao.value
  %t69 = alloca %xiao.value
  %t70 = alloca %xiao.value
  %t78 = alloca %xiao.value
  %t79 = alloca %xiao.value
  %t80 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t85 = alloca %xiao.value
  %t86 = alloca %xiao.value
  %t87 = alloca %xiao.value
  %t88 = alloca %xiao.value
  %t92 = alloca %xiao.value, i64 1
  %t96 = alloca %xiao.value
  %t98 = alloca %xiao.value
  call void @xiao_runtime_error_checkpoint_reset()
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_release_trace_begin()
  store %xiao.value zeroinitializer, ptr %slot0
  store %xiao.value zeroinitializer, ptr %slot1
  %t0 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes0, i64 0, i64 0
  %t1 = insertvalue %xiao.bytes zeroinitializer, ptr %t0, 0
  %t2 = insertvalue %xiao.bytes %t1, i64 5, 1
  %t3 = call i32 @xiao_runtime_language_context_set(%xiao.bytes %t2)
  %t4 = icmp eq i32 %t3, 0
  br i1 %t4, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t7 = call %xiao.value @xiao_runtime_value_int(i64 3)
  %t8 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t9 = insertvalue %xiao.bytes zeroinitializer, ptr %t8, 0
  %t10 = insertvalue %xiao.bytes %t9, i64 5, 1
  store %xiao.value %t7, ptr %t11
  store %xiao.value zeroinitializer, ptr %t12
  %t13 = call i32 @xiao_runtime_value_unary(%xiao.bytes %t10, ptr %t11, ptr %t12)
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 137, i64 139)
  br label %dynamic.unary.fail2
abi.ok4:
  %t15 = load %xiao.value, ptr %t12
  store %xiao.value %t7, ptr %t16
  call void @xiao_runtime_value_release_strong(ptr %t16)
  br label %dynamic.unary.continue3
dynamic.unary.fail2:
  store %xiao.value %t7, ptr %t17
  call void @xiao_runtime_value_release_strong(ptr %t17)
  br label %xiao.error.terminal
dynamic.unary.continue3:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t15, ptr %slot0
  %t18 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_value_release_strong(ptr %slot1)
  store %xiao.value %t18, ptr %slot1
  br label %dynamic.while.cond6
dynamic.while.cond6:
  store %xiao.value zeroinitializer, ptr %t19
  %t20 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t19)
  %t21 = icmp eq i32 %t20, 0
  br i1 %t21, label %abi.ok9, label %abi.status.fail10
abi.status.fail10:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.error.terminal
abi.ok9:
  %t22 = load %xiao.value, ptr %t19
  %t23 = call %xiao.value @xiao_runtime_value_int(i64 4)
  %t24 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t25 = insertvalue %xiao.bytes zeroinitializer, ptr %t24, 0
  %t26 = insertvalue %xiao.bytes %t25, i64 2, 1
  store %xiao.value %t22, ptr %t27
  store %xiao.value %t23, ptr %t28
  store %xiao.value zeroinitializer, ptr %t29
  %t30 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t26, ptr %t27, ptr %t28, ptr %t29)
  %t31 = icmp eq i32 %t30, 0
  br i1 %t31, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 156, i64 165)
  br label %dynamic.binary.fail12
abi.ok14:
  %t32 = load %xiao.value, ptr %t29
  store %xiao.value %t22, ptr %t33
  call void @xiao_runtime_value_release_strong(ptr %t33)
  store %xiao.value %t23, ptr %t34
  call void @xiao_runtime_value_release_strong(ptr %t34)
  br label %dynamic.binary.continue13
dynamic.binary.fail12:
  store %xiao.value %t23, ptr %t35
  call void @xiao_runtime_value_release_strong(ptr %t35)
  br label %dynamic.binary.left.fail11
dynamic.binary.left.fail11:
  store %xiao.value %t22, ptr %t36
  call void @xiao_runtime_value_release_strong(ptr %t36)
  br label %xiao.error.terminal
dynamic.binary.continue13:
  %t37 = extractvalue %xiao.value %t32, 0
  %t38 = icmp eq i32 %t37, 1
  br i1 %t38, label %dynamic.bool.ok16, label %xiao.error.terminal
dynamic.bool.ok16:
  %t39 = extractvalue %xiao.value %t32, 1
  %t40 = trunc i64 %t39 to i1
  store %xiao.value %t32, ptr %t41
  call void @xiao_runtime_value_release_strong(ptr %t41)
  br i1 %t40, label %dynamic.while.body7, label %dynamic.while.end8
dynamic.while.body7:
  store %xiao.value zeroinitializer, ptr %t42
  %t43 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t42)
  %t44 = icmp eq i32 %t43, 0
  br i1 %t44, label %abi.ok17, label %abi.status.fail18
abi.status.fail18:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.error.terminal
abi.ok17:
  %t45 = load %xiao.value, ptr %t42
  store %xiao.value zeroinitializer, ptr %t46
  store %xiao.value zeroinitializer, ptr %t47
  store %xiao.value zeroinitializer, ptr %t48
  %t49 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t48)
  %t50 = icmp eq i32 %t49, 0
  br i1 %t50, label %abi.ok22, label %abi.status.fail23
abi.status.fail23:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %dynamic.call.arguments.fail20
abi.ok22:
  %t51 = load %xiao.value, ptr %t48
  store %xiao.value %t51, ptr %t46
  %t52 = call %xiao.value @xiao_runtime_value_int(i64 3)
  store %xiao.value %t52, ptr %t47
  br label %dynamic.call.arguments.ready21
dynamic.call.arguments.fail20:
  call void @xiao_runtime_value_release_strong(ptr %t46)
  call void @xiao_runtime_value_release_strong(ptr %t47)
  br label %dynamic.binary.left.fail19
dynamic.call.arguments.ready21:
  store %xiao.value zeroinitializer, ptr %t53
  call void @xiao.fn.53aa84e8b4de2aff(ptr %t53, ptr %t46, ptr %t47)
  call void @xiao_runtime_value_release_strong(ptr %t46)
  call void @xiao_runtime_value_release_strong(ptr %t47)
  %t54 = call i32 @xiao_runtime_error_class()
  %t55 = icmp eq i32 %t54, 0
  br i1 %t55, label %dynamic.call.ok24, label %dynamic.call.fail25
dynamic.call.fail25:
  br label %dynamic.binary.left.fail19
dynamic.call.ok24:
  %t56 = load %xiao.value, ptr %t53
  %t57 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t58 = insertvalue %xiao.bytes zeroinitializer, ptr %t57, 0
  %t59 = insertvalue %xiao.bytes %t58, i64 3, 1
  store %xiao.value %t45, ptr %t60
  store %xiao.value %t56, ptr %t61
  store %xiao.value zeroinitializer, ptr %t62
  %t63 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t59, ptr %t60, ptr %t61, ptr %t62)
  %t64 = icmp eq i32 %t63, 0
  br i1 %t64, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 178, i64 199)
  br label %dynamic.binary.fail26
abi.ok28:
  %t65 = load %xiao.value, ptr %t62
  store %xiao.value %t45, ptr %t66
  call void @xiao_runtime_value_release_strong(ptr %t66)
  store %xiao.value %t56, ptr %t67
  call void @xiao_runtime_value_release_strong(ptr %t67)
  br label %dynamic.binary.continue27
dynamic.binary.fail26:
  store %xiao.value %t56, ptr %t68
  call void @xiao_runtime_value_release_strong(ptr %t68)
  br label %dynamic.binary.left.fail19
dynamic.binary.left.fail19:
  store %xiao.value %t45, ptr %t69
  call void @xiao_runtime_value_release_strong(ptr %t69)
  br label %xiao.error.terminal
dynamic.binary.continue27:
  call void @xiao_runtime_value_release_strong(ptr %slot1)
  store %xiao.value %t65, ptr %slot1
  store %xiao.value zeroinitializer, ptr %t70
  %t71 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t70)
  %t72 = icmp eq i32 %t71, 0
  br i1 %t72, label %abi.ok30, label %abi.status.fail31
abi.status.fail31:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.error.terminal
abi.ok30:
  %t73 = load %xiao.value, ptr %t70
  %t74 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t75 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t76 = insertvalue %xiao.bytes zeroinitializer, ptr %t75, 0
  %t77 = insertvalue %xiao.bytes %t76, i64 3, 1
  store %xiao.value %t73, ptr %t78
  store %xiao.value %t74, ptr %t79
  store %xiao.value zeroinitializer, ptr %t80
  %t81 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t77, ptr %t78, ptr %t79, ptr %t80)
  %t82 = icmp eq i32 %t81, 0
  br i1 %t82, label %abi.ok35, label %abi.status.fail36
abi.status.fail36:
  call i32 @xiao_runtime_error_attach_span(i64 212, i64 221)
  br label %dynamic.binary.fail33
abi.ok35:
  %t83 = load %xiao.value, ptr %t80
  store %xiao.value %t73, ptr %t84
  call void @xiao_runtime_value_release_strong(ptr %t84)
  store %xiao.value %t74, ptr %t85
  call void @xiao_runtime_value_release_strong(ptr %t85)
  br label %dynamic.binary.continue34
dynamic.binary.fail33:
  store %xiao.value %t74, ptr %t86
  call void @xiao_runtime_value_release_strong(ptr %t86)
  br label %dynamic.binary.left.fail32
dynamic.binary.left.fail32:
  store %xiao.value %t73, ptr %t87
  call void @xiao_runtime_value_release_strong(ptr %t87)
  br label %xiao.error.terminal
dynamic.binary.continue34:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t83, ptr %slot0
  br label %dynamic.while.cond6
dynamic.while.end8:
  store %xiao.value zeroinitializer, ptr %t88
  %t89 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t88)
  %t90 = icmp eq i32 %t89, 0
  br i1 %t90, label %abi.ok37, label %abi.status.fail38
abi.status.fail38:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.error.terminal
abi.ok37:
  %t91 = load %xiao.value, ptr %t88
  %t93 = getelementptr inbounds %xiao.value, ptr %t92, i64 0
  store %xiao.value %t91, ptr %t93
  %t94 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t92, i64 1, i64 127)
  %t95 = icmp eq i32 %t94, 0
  br i1 %t95, label %abi.ok39, label %abi.status.fail40
abi.status.fail40:
  call i32 @xiao_runtime_error_attach_span(i64 222, i64 234)
  br label %xiao.error.terminal
abi.ok39:
  store %xiao.value %t91, ptr %t96
  call void @xiao_runtime_value_release_strong(ptr %t96)
  %t97 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t97, ptr %t98
  call void @xiao_runtime_value_release_strong(ptr %t98)
  %t99 = call i32 @xiao_runtime_error_class()
  %t100 = icmp eq i32 %t99, 0
  br i1 %t100, label %abi.ok41, label %abi.status.fail42
abi.status.fail42:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.error.terminal
abi.ok41:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t101 = call i32 @xiao_runtime_error_class()
  %t102 = icmp eq i32 %t101, 2
  br i1 %t102, label %xiao.error.report43, label %xiao.error.unmatched44
xiao.error.unmatched44:
  br label %xiao.error.report43
xiao.error.report43:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t103 = call i32 @xiao_runtime_error_exit_code()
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

define void @xiao.fn.53aa84e8b4de2aff(ptr %xiao.function.result, ptr %xiao.arg0, ptr %xiao.arg1) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.site1 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot1 = alloca %xiao.value
  %slot2 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t6 = alloca %xiao.value
  %t10 = alloca %xiao.value
  %t17 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t24 = alloca %xiao.value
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
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t61 = alloca %xiao.value
  %t62 = alloca %xiao.value
  %t63 = alloca %xiao.value
  %t67 = alloca %xiao.value
  %t68 = alloca %xiao.value
  %t69 = alloca %xiao.value
  %t70 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t79 = alloca %xiao.value
  %t80 = alloca %xiao.value
  %t81 = alloca %xiao.value
  %t85 = alloca %xiao.value
  %t86 = alloca %xiao.value
  %t87 = alloca %xiao.value
  %t88 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store %xiao.value zeroinitializer, ptr %xiao.return.site1
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot1
  store %xiao.value zeroinitializer, ptr %slot2
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot1)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.fn.error
abi.ok0:
  %t2 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg1, ptr %slot2)
  %t3 = icmp eq i32 %t2, 0
  br i1 %t3, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.fn.error
abi.ok2:
  %t4 = load %xiao.value, ptr %slot1
  %t5 = load %xiao.value, ptr %slot2
  store %xiao.value zeroinitializer, ptr %t6
  %t7 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t6)
  %t8 = icmp eq i32 %t7, 0
  br i1 %t8, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.fn.error
abi.ok4:
  %t9 = load %xiao.value, ptr %t6
  store %xiao.value zeroinitializer, ptr %t10
  %t11 = call i32 @xiao_runtime_value_copy(ptr %slot2, ptr %t10)
  %t12 = icmp eq i32 %t11, 0
  br i1 %t12, label %abi.ok7, label %abi.status.fail8
abi.status.fail8:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %dynamic.binary.left.fail6
abi.ok7:
  %t13 = load %xiao.value, ptr %t10
  %t14 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t15 = insertvalue %xiao.bytes zeroinitializer, ptr %t14, 0
  %t16 = insertvalue %xiao.bytes %t15, i64 3, 1
  store %xiao.value %t9, ptr %t17
  store %xiao.value %t13, ptr %t18
  store %xiao.value zeroinitializer, ptr %t19
  %t20 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t16, ptr %t17, ptr %t18, ptr %t19)
  %t21 = icmp eq i32 %t20, 0
  br i1 %t21, label %abi.ok11, label %abi.status.fail12
abi.status.fail12:
  call i32 @xiao_runtime_error_attach_span(i64 48, i64 60)
  br label %dynamic.binary.fail9
abi.ok11:
  %t22 = load %xiao.value, ptr %t19
  store %xiao.value %t9, ptr %t23
  call void @xiao_runtime_value_release_strong(ptr %t23)
  store %xiao.value %t13, ptr %t24
  call void @xiao_runtime_value_release_strong(ptr %t24)
  br label %dynamic.binary.continue10
dynamic.binary.fail9:
  store %xiao.value %t13, ptr %t25
  call void @xiao_runtime_value_release_strong(ptr %t25)
  br label %dynamic.binary.left.fail6
dynamic.binary.left.fail6:
  store %xiao.value %t9, ptr %t26
  call void @xiao_runtime_value_release_strong(ptr %t26)
  br label %xiao.fn.error
dynamic.binary.continue10:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t22, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t27
  %t28 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t27)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.fn.error
abi.ok13:
  %t30 = load %xiao.value, ptr %t27
  %t31 = call %xiao.value @xiao_runtime_value_int(i64 0)
  %t32 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t33 = insertvalue %xiao.bytes zeroinitializer, ptr %t32, 0
  %t34 = insertvalue %xiao.bytes %t33, i64 2, 1
  store %xiao.value %t30, ptr %t35
  store %xiao.value %t31, ptr %t36
  store %xiao.value zeroinitializer, ptr %t37
  %t38 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t34, ptr %t35, ptr %t36, ptr %t37)
  %t39 = icmp eq i32 %t38, 0
  br i1 %t39, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 68, i64 77)
  br label %dynamic.binary.fail16
abi.ok18:
  %t40 = load %xiao.value, ptr %t37
  store %xiao.value %t30, ptr %t41
  call void @xiao_runtime_value_release_strong(ptr %t41)
  store %xiao.value %t31, ptr %t42
  call void @xiao_runtime_value_release_strong(ptr %t42)
  br label %dynamic.binary.continue17
dynamic.binary.fail16:
  store %xiao.value %t31, ptr %t43
  call void @xiao_runtime_value_release_strong(ptr %t43)
  br label %dynamic.binary.left.fail15
dynamic.binary.left.fail15:
  store %xiao.value %t30, ptr %t44
  call void @xiao_runtime_value_release_strong(ptr %t44)
  br label %xiao.fn.error
dynamic.binary.continue17:
  %t45 = extractvalue %xiao.value %t40, 0
  %t46 = icmp eq i32 %t45, 1
  br i1 %t46, label %dynamic.bool.ok20, label %xiao.fn.error
dynamic.bool.ok20:
  %t47 = extractvalue %xiao.value %t40, 1
  %t48 = trunc i64 %t47 to i1
  store %xiao.value %t40, ptr %t49
  call void @xiao_runtime_value_release_strong(ptr %t49)
  br i1 %t48, label %dynamic.if.then21, label %dynamic.if.next22
dynamic.if.then21:
  store %xiao.value zeroinitializer, ptr %t50
  %t51 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t50)
  %t52 = icmp eq i32 %t51, 0
  br i1 %t52, label %abi.ok24, label %abi.status.fail25
abi.status.fail25:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.fn.error
abi.ok24:
  %t53 = load %xiao.value, ptr %t50
  store %xiao.value zeroinitializer, ptr %t54
  %t55 = call i32 @xiao_runtime_value_copy(ptr %slot2, ptr %t54)
  %t56 = icmp eq i32 %t55, 0
  br i1 %t56, label %abi.ok27, label %abi.status.fail28
abi.status.fail28:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %dynamic.binary.left.fail26
abi.ok27:
  %t57 = load %xiao.value, ptr %t54
  %t58 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t59 = insertvalue %xiao.bytes zeroinitializer, ptr %t58, 0
  %t60 = insertvalue %xiao.bytes %t59, i64 3, 1
  store %xiao.value %t53, ptr %t61
  store %xiao.value %t57, ptr %t62
  store %xiao.value zeroinitializer, ptr %t63
  %t64 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t60, ptr %t61, ptr %t62, ptr %t63)
  %t65 = icmp eq i32 %t64, 0
  br i1 %t65, label %abi.ok31, label %abi.status.fail32
abi.status.fail32:
  call i32 @xiao_runtime_error_attach_span(i64 93, i64 106)
  br label %dynamic.binary.fail29
abi.ok31:
  %t66 = load %xiao.value, ptr %t63
  store %xiao.value %t53, ptr %t67
  call void @xiao_runtime_value_release_strong(ptr %t67)
  store %xiao.value %t57, ptr %t68
  call void @xiao_runtime_value_release_strong(ptr %t68)
  br label %dynamic.binary.continue30
dynamic.binary.fail29:
  store %xiao.value %t57, ptr %t69
  call void @xiao_runtime_value_release_strong(ptr %t69)
  br label %dynamic.binary.left.fail26
dynamic.binary.left.fail26:
  store %xiao.value %t53, ptr %t70
  call void @xiao_runtime_value_release_strong(ptr %t70)
  br label %xiao.fn.error
dynamic.binary.continue30:
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t66, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.next22:
  br label %dynamic.if.merge23
dynamic.if.merge23:
  store %xiao.value zeroinitializer, ptr %t71
  %t72 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t71)
  %t73 = icmp eq i32 %t72, 0
  br i1 %t73, label %abi.ok33, label %abi.status.fail34
abi.status.fail34:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.fn.error
abi.ok33:
  %t74 = load %xiao.value, ptr %t71
  %t75 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t76 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes8, i64 0, i64 0
  %t77 = insertvalue %xiao.bytes zeroinitializer, ptr %t76, 0
  %t78 = insertvalue %xiao.bytes %t77, i64 3, 1
  store %xiao.value %t74, ptr %t79
  store %xiao.value %t75, ptr %t80
  store %xiao.value zeroinitializer, ptr %t81
  %t82 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t78, ptr %t79, ptr %t80, ptr %t81)
  %t83 = icmp eq i32 %t82, 0
  br i1 %t83, label %abi.ok38, label %abi.status.fail39
abi.status.fail39:
  call i32 @xiao_runtime_error_attach_span(i64 118, i64 127)
  br label %dynamic.binary.fail36
abi.ok38:
  %t84 = load %xiao.value, ptr %t81
  store %xiao.value %t74, ptr %t85
  call void @xiao_runtime_value_release_strong(ptr %t85)
  store %xiao.value %t75, ptr %t86
  call void @xiao_runtime_value_release_strong(ptr %t86)
  br label %dynamic.binary.continue37
dynamic.binary.fail36:
  store %xiao.value %t75, ptr %t87
  call void @xiao_runtime_value_release_strong(ptr %t87)
  br label %dynamic.binary.left.fail35
dynamic.binary.left.fail35:
  store %xiao.value %t74, ptr %t88
  call void @xiao_runtime_value_release_strong(ptr %t88)
  br label %xiao.fn.error
dynamic.binary.continue37:
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  store %xiao.value %t84, ptr %xiao.return.site1
  store ptr %xiao.return.site1, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t89 = call i32 @xiao_runtime_error_class()
  %t90 = icmp eq i32 %t89, 0
  br i1 %t90, label %abi.ok40, label %abi.status.fail41
abi.status.fail41:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 129)
  br label %xiao.fn.error
abi.ok40:
  %t91 = load ptr, ptr %xiao.return.source
  %t92 = icmp ne ptr %t91, null
  br i1 %t92, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t93 = load i1, ptr %xiao.return.temporary
  br i1 %t93, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t94 = call i32 @xiao_runtime_value_copy(ptr %t91, ptr %xiao.function.result)
  %t95 = icmp eq i32 %t94, 0
  br i1 %t95, label %abi.ok42, label %abi.status.fail43
abi.status.fail43:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 235)
  br label %xiao.fn.error
abi.ok42:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t96 = load %xiao.value, ptr %t91
  store %xiao.value %t96, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t91
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  %t97 = call i32 @xiao_runtime_error_class()
  %t98 = icmp eq i32 %t97, 0
  br i1 %t98, label %abi.ok44, label %abi.status.fail45
abi.status.fail45:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 129)
  br label %xiao.fn.error
abi.ok44:
  ret void
xiao.fn.error:
  %t99 = call i32 @xiao_runtime_error_class()
  %t100 = icmp eq i32 %t99, 2
  br i1 %t100, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t101 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes9, i64 0, i64 0
  %t102 = insertvalue %xiao.bytes zeroinitializer, ptr %t101, 0
  %t103 = insertvalue %xiao.bytes %t102, i64 5, 1
  %t104 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes10, i64 0, i64 0
  %t105 = insertvalue %xiao.bytes zeroinitializer, ptr %t104, 0
  %t106 = insertvalue %xiao.bytes %t105, i64 3, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t103, %xiao.bytes %t106, i64 0, i64 129)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

