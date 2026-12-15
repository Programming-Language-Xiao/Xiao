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

; xiao.source-map statement 0..752
; xiao.source-map statement 40..50
; xiao.source-map if 56..98
; xiao.source-map statement 73..92
; xiao.source-map if 98..140
; xiao.source-map statement 115..134
; xiao.source-map if 140..182
; xiao.source-map statement 157..176
; xiao.source-map if 182..224
; xiao.source-map statement 199..218
; xiao.source-map if 224..266
; xiao.source-map statement 241..260
; xiao.source-map if 266..308
; xiao.source-map statement 283..302
; xiao.source-map if 308..350
; xiao.source-map statement 325..344
; xiao.source-map if 350..392
; xiao.source-map statement 367..386
; xiao.source-map if 392..434
; xiao.source-map statement 409..428
; xiao.source-map if 434..477
; xiao.source-map statement 451..471
; xiao.source-map if 477..520
; xiao.source-map statement 494..514
; xiao.source-map if 520..563
; xiao.source-map statement 537..557
; xiao.source-map if 563..606
; xiao.source-map statement 580..600
; xiao.source-map if 606..649
; xiao.source-map statement 623..643
; xiao.source-map if 649..692
; xiao.source-map statement 666..686
; xiao.source-map if 692..735
; xiao.source-map statement 709..729
; xiao.source-map return 735..748
; xiao.source-map for 752..790
; xiao.source-map statement 775..788
; xiao.source-map statement 790..816
; xiao.source-map statement 818..843
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [9 x i8] c"iterable\00"
@.xiao.bytes2 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes3 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes4 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes5 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes6 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes7 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes8 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes9 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes10 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes11 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes12 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes13 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes14 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes15 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes16 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes17 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes18 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes19 = private unnamed_addr constant [13 x i8] c"branch_probe\00"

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
  %xiao.generated.site0 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t7 = alloca %xiao.value, i64 1
  %t10 = alloca ptr
  %t13 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t23 = alloca i64
  %t27 = alloca i64
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t39 = alloca %xiao.value, i64 1
  %t43 = alloca %xiao.value
  %t45 = alloca %xiao.value
  %t51 = alloca %xiao.value
  %t53 = alloca %xiao.value
  %t57 = alloca %xiao.value, i64 1
  %t61 = alloca %xiao.value
  %t63 = alloca %xiao.value
  %t64 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t70 = alloca %xiao.value, i64 1
  %t74 = alloca %xiao.value
  %t76 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.generated.site0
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t8 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t9 = getelementptr %xiao.value, ptr %t7, i64 0
  store %xiao.value %t8, ptr %t9
  store ptr null, ptr %t10
  %t11 = call i32 @xiao_runtime_array_new(ptr %t7, i64 1, ptr %t10)
  %t12 = icmp eq i32 %t11, 0
  br i1 %t12, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.error.terminal
abi.ok2:
  store %xiao.value %t8, ptr %t13
  call void @xiao_runtime_value_release_strong(ptr %t13)
  %t14 = load ptr, ptr %t10
  %t15 = call %xiao.value @xiao_runtime_value_array_owned(ptr %t14)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  store %xiao.value %t15, ptr %xiao.generated.site0
  %t16 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t17 = insertvalue %xiao.bytes zeroinitializer, ptr %t16, 0
  %t18 = insertvalue %xiao.bytes %t17, i64 8, 1
  store %xiao.value %t15, ptr %t19
  %t20 = call i32 @xiao_runtime_dynamic_check(%xiao.bytes %t18, ptr %t19)
  %t21 = icmp eq i32 %t20, 0
  br i1 %t21, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 766, i64 769)
  br label %dynamic.for.fail4
abi.ok6:
  store %xiao.value %t15, ptr %t22
  store i64 0, ptr %t23
  %t24 = call i32 @xiao_runtime_value_iter_len(ptr %t22, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 766, i64 769)
  br label %dynamic.for.fail4
abi.ok8:
  %t26 = load i64, ptr %t23
  store i64 0, ptr %t27
  br label %dynamic.for.cond10
dynamic.for.cond10:
  %t28 = load i64, ptr %t27
  %t29 = icmp ult i64 %t28, %t26
  br i1 %t29, label %dynamic.for.body11, label %dynamic.for.end13
dynamic.for.body11:
  store %xiao.value %t15, ptr %t30
  store %xiao.value zeroinitializer, ptr %t31
  %t32 = call i32 @xiao_runtime_value_iter_get(ptr %t30, i64 %t28, ptr %t31)
  %t33 = icmp eq i32 %t32, 0
  br i1 %t33, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 756, i64 762)
  br label %dynamic.for.fail4
abi.ok14:
  %t34 = load %xiao.value, ptr %t31
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t34, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t35
  %t36 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t35)
  %t37 = icmp eq i32 %t36, 0
  br i1 %t37, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %dynamic.for.fail4
abi.ok16:
  %t38 = load %xiao.value, ptr %t35
  %t40 = getelementptr inbounds %xiao.value, ptr %t39, i64 0
  store %xiao.value %t38, ptr %t40
  %t41 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t39, i64 1, i64 127)
  %t42 = icmp eq i32 %t41, 0
  br i1 %t42, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 775, i64 788)
  br label %dynamic.for.fail4
abi.ok18:
  store %xiao.value %t38, ptr %t43
  call void @xiao_runtime_value_release_strong(ptr %t43)
  %t44 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t44, ptr %t45
  call void @xiao_runtime_value_release_strong(ptr %t45)
  br label %dynamic.for.advance12
dynamic.for.advance12:
  %t46 = add i64 %t28, 1
  store i64 %t46, ptr %t27
  br label %dynamic.for.cond10
dynamic.for.end13:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %dynamic.for.continue5
dynamic.for.fail4:
  %t47 = call i32 @xiao_runtime_error_class()
  %t48 = icmp eq i32 %t47, 2
  br i1 %t48, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable21
dynamic.error-cleanup.recoverable21:
  br label %dynamic.for.source-cleanup20
dynamic.for.source-cleanup20:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.terminal
dynamic.for.continue5:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t49 = call i32 @xiao_runtime_error_class()
  %t50 = icmp eq i32 %t49, 0
  br i1 %t50, label %abi.error.ok22, label %abi.error.fail23
abi.error.fail23:
  call i32 @xiao_runtime_error_attach_span(i64 752, i64 790)
  br label %xiao.error.terminal
abi.error.ok22:
  store %xiao.value zeroinitializer, ptr %t51
  %t52 = call %xiao.value @xiao_runtime_value_bool(i8 0)
  store %xiao.value %t52, ptr %t51
  br label %dynamic.call.arguments.ready25
dynamic.call.arguments.fail24:
  call void @xiao_runtime_value_release_strong(ptr %t51)
  br label %xiao.error.terminal
dynamic.call.arguments.ready25:
  store %xiao.value zeroinitializer, ptr %t53
  call void @xiao.fn.6a2d1158669d544c(ptr %t53, ptr %t51)
  call void @xiao_runtime_value_release_strong(ptr %t51)
  %t54 = call i32 @xiao_runtime_error_class()
  %t55 = icmp eq i32 %t54, 0
  br i1 %t55, label %dynamic.call.ok26, label %dynamic.call.fail27
dynamic.call.fail27:
  br label %xiao.error.terminal
dynamic.call.ok26:
  %t56 = load %xiao.value, ptr %t53
  %t58 = getelementptr inbounds %xiao.value, ptr %t57, i64 0
  store %xiao.value %t56, ptr %t58
  %t59 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t57, i64 1, i64 127)
  %t60 = icmp eq i32 %t59, 0
  br i1 %t60, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 790, i64 816)
  br label %xiao.error.terminal
abi.ok28:
  store %xiao.value %t56, ptr %t61
  call void @xiao_runtime_value_release_strong(ptr %t61)
  %t62 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t62, ptr %t63
  call void @xiao_runtime_value_release_strong(ptr %t63)
  store %xiao.value zeroinitializer, ptr %t64
  %t65 = call %xiao.value @xiao_runtime_value_bool(i8 1)
  store %xiao.value %t65, ptr %t64
  br label %dynamic.call.arguments.ready31
dynamic.call.arguments.fail30:
  call void @xiao_runtime_value_release_strong(ptr %t64)
  br label %xiao.error.terminal
dynamic.call.arguments.ready31:
  store %xiao.value zeroinitializer, ptr %t66
  call void @xiao.fn.6a2d1158669d544c(ptr %t66, ptr %t64)
  call void @xiao_runtime_value_release_strong(ptr %t64)
  %t67 = call i32 @xiao_runtime_error_class()
  %t68 = icmp eq i32 %t67, 0
  br i1 %t68, label %dynamic.call.ok32, label %dynamic.call.fail33
dynamic.call.fail33:
  br label %xiao.error.terminal
dynamic.call.ok32:
  %t69 = load %xiao.value, ptr %t66
  %t71 = getelementptr inbounds %xiao.value, ptr %t70, i64 0
  store %xiao.value %t69, ptr %t71
  %t72 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t70, i64 1, i64 127)
  %t73 = icmp eq i32 %t72, 0
  br i1 %t73, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 818, i64 843)
  br label %xiao.error.terminal
abi.ok34:
  store %xiao.value %t69, ptr %t74
  call void @xiao_runtime_value_release_strong(ptr %t74)
  %t75 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t75, ptr %t76
  call void @xiao_runtime_value_release_strong(ptr %t76)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t77 = call i32 @xiao_runtime_error_class()
  %t78 = icmp eq i32 %t77, 0
  br i1 %t78, label %abi.ok36, label %abi.status.fail37
abi.status.fail37:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.error.terminal
abi.ok36:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t79 = call i32 @xiao_runtime_error_class()
  %t80 = icmp eq i32 %t79, 2
  br i1 %t80, label %xiao.error.report38, label %xiao.error.unmatched39
xiao.error.unmatched39:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.report38
xiao.error.report38:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t81 = call i32 @xiao_runtime_error_exit_code()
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

define void @xiao.fn.6a2d1158669d544c(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot1 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t4 = alloca %xiao.value
  %t12 = alloca %xiao.value
  %t13 = alloca %xiao.value
  %t21 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t39 = alloca %xiao.value
  %t40 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t55 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t57 = alloca %xiao.value
  %t58 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t67 = alloca %xiao.value
  %t75 = alloca %xiao.value
  %t76 = alloca %xiao.value
  %t77 = alloca %xiao.value
  %t81 = alloca %xiao.value
  %t82 = alloca %xiao.value
  %t83 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t85 = alloca %xiao.value
  %t93 = alloca %xiao.value
  %t94 = alloca %xiao.value
  %t102 = alloca %xiao.value
  %t103 = alloca %xiao.value
  %t104 = alloca %xiao.value
  %t108 = alloca %xiao.value
  %t109 = alloca %xiao.value
  %t110 = alloca %xiao.value
  %t111 = alloca %xiao.value
  %t112 = alloca %xiao.value
  %t120 = alloca %xiao.value
  %t121 = alloca %xiao.value
  %t129 = alloca %xiao.value
  %t130 = alloca %xiao.value
  %t131 = alloca %xiao.value
  %t135 = alloca %xiao.value
  %t136 = alloca %xiao.value
  %t137 = alloca %xiao.value
  %t138 = alloca %xiao.value
  %t139 = alloca %xiao.value
  %t147 = alloca %xiao.value
  %t148 = alloca %xiao.value
  %t156 = alloca %xiao.value
  %t157 = alloca %xiao.value
  %t158 = alloca %xiao.value
  %t162 = alloca %xiao.value
  %t163 = alloca %xiao.value
  %t164 = alloca %xiao.value
  %t165 = alloca %xiao.value
  %t166 = alloca %xiao.value
  %t174 = alloca %xiao.value
  %t175 = alloca %xiao.value
  %t183 = alloca %xiao.value
  %t184 = alloca %xiao.value
  %t185 = alloca %xiao.value
  %t189 = alloca %xiao.value
  %t190 = alloca %xiao.value
  %t191 = alloca %xiao.value
  %t192 = alloca %xiao.value
  %t193 = alloca %xiao.value
  %t201 = alloca %xiao.value
  %t202 = alloca %xiao.value
  %t210 = alloca %xiao.value
  %t211 = alloca %xiao.value
  %t212 = alloca %xiao.value
  %t216 = alloca %xiao.value
  %t217 = alloca %xiao.value
  %t218 = alloca %xiao.value
  %t219 = alloca %xiao.value
  %t220 = alloca %xiao.value
  %t228 = alloca %xiao.value
  %t229 = alloca %xiao.value
  %t237 = alloca %xiao.value
  %t238 = alloca %xiao.value
  %t239 = alloca %xiao.value
  %t243 = alloca %xiao.value
  %t244 = alloca %xiao.value
  %t245 = alloca %xiao.value
  %t246 = alloca %xiao.value
  %t247 = alloca %xiao.value
  %t255 = alloca %xiao.value
  %t256 = alloca %xiao.value
  %t264 = alloca %xiao.value
  %t265 = alloca %xiao.value
  %t266 = alloca %xiao.value
  %t270 = alloca %xiao.value
  %t271 = alloca %xiao.value
  %t272 = alloca %xiao.value
  %t273 = alloca %xiao.value
  %t274 = alloca %xiao.value
  %t282 = alloca %xiao.value
  %t283 = alloca %xiao.value
  %t291 = alloca %xiao.value
  %t292 = alloca %xiao.value
  %t293 = alloca %xiao.value
  %t297 = alloca %xiao.value
  %t298 = alloca %xiao.value
  %t299 = alloca %xiao.value
  %t300 = alloca %xiao.value
  %t301 = alloca %xiao.value
  %t309 = alloca %xiao.value
  %t310 = alloca %xiao.value
  %t318 = alloca %xiao.value
  %t319 = alloca %xiao.value
  %t320 = alloca %xiao.value
  %t324 = alloca %xiao.value
  %t325 = alloca %xiao.value
  %t326 = alloca %xiao.value
  %t327 = alloca %xiao.value
  %t328 = alloca %xiao.value
  %t336 = alloca %xiao.value
  %t337 = alloca %xiao.value
  %t345 = alloca %xiao.value
  %t346 = alloca %xiao.value
  %t347 = alloca %xiao.value
  %t351 = alloca %xiao.value
  %t352 = alloca %xiao.value
  %t353 = alloca %xiao.value
  %t354 = alloca %xiao.value
  %t355 = alloca %xiao.value
  %t363 = alloca %xiao.value
  %t364 = alloca %xiao.value
  %t372 = alloca %xiao.value
  %t373 = alloca %xiao.value
  %t374 = alloca %xiao.value
  %t378 = alloca %xiao.value
  %t379 = alloca %xiao.value
  %t380 = alloca %xiao.value
  %t381 = alloca %xiao.value
  %t382 = alloca %xiao.value
  %t390 = alloca %xiao.value
  %t391 = alloca %xiao.value
  %t399 = alloca %xiao.value
  %t400 = alloca %xiao.value
  %t401 = alloca %xiao.value
  %t405 = alloca %xiao.value
  %t406 = alloca %xiao.value
  %t407 = alloca %xiao.value
  %t408 = alloca %xiao.value
  %t409 = alloca %xiao.value
  %t417 = alloca %xiao.value
  %t418 = alloca %xiao.value
  %t426 = alloca %xiao.value
  %t427 = alloca %xiao.value
  %t428 = alloca %xiao.value
  %t432 = alloca %xiao.value
  %t433 = alloca %xiao.value
  %t434 = alloca %xiao.value
  %t435 = alloca %xiao.value
  %t436 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot1
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot1)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot1
  %t3 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t3, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t4
  %t5 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t4)
  %t6 = icmp eq i32 %t5, 0
  br i1 %t6, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok2:
  %t7 = load %xiao.value, ptr %t4
  %t8 = extractvalue %xiao.value %t7, 0
  %t9 = icmp eq i32 %t8, 1
  br i1 %t9, label %dynamic.bool.ok4, label %xiao.fn.error
dynamic.bool.ok4:
  %t10 = extractvalue %xiao.value %t7, 1
  %t11 = trunc i64 %t10 to i1
  store %xiao.value %t7, ptr %t12
  call void @xiao_runtime_value_release_strong(ptr %t12)
  br i1 %t11, label %dynamic.if.then5, label %dynamic.if.next6
dynamic.if.then5:
  store %xiao.value zeroinitializer, ptr %t13
  %t14 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t13)
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok8:
  %t16 = load %xiao.value, ptr %t13
  %t17 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t18 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t19 = insertvalue %xiao.bytes zeroinitializer, ptr %t18, 0
  %t20 = insertvalue %xiao.bytes %t19, i64 3, 1
  store %xiao.value %t16, ptr %t21
  store %xiao.value %t17, ptr %t22
  store %xiao.value zeroinitializer, ptr %t23
  %t24 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t20, ptr %t21, ptr %t22, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 82, i64 92)
  br label %dynamic.binary.fail11
abi.ok13:
  %t26 = load %xiao.value, ptr %t23
  store %xiao.value %t16, ptr %t27
  call void @xiao_runtime_value_release_strong(ptr %t27)
  store %xiao.value %t17, ptr %t28
  call void @xiao_runtime_value_release_strong(ptr %t28)
  br label %dynamic.binary.continue12
dynamic.binary.fail11:
  store %xiao.value %t17, ptr %t29
  call void @xiao_runtime_value_release_strong(ptr %t29)
  br label %dynamic.binary.left.fail10
dynamic.binary.left.fail10:
  store %xiao.value %t16, ptr %t30
  call void @xiao_runtime_value_release_strong(ptr %t30)
  br label %xiao.fn.error
dynamic.binary.continue12:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t26, ptr %slot0
  br label %dynamic.if.merge7
dynamic.if.next6:
  br label %dynamic.if.merge7
dynamic.if.merge7:
  store %xiao.value zeroinitializer, ptr %t31
  %t32 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t31)
  %t33 = icmp eq i32 %t32, 0
  br i1 %t33, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok15:
  %t34 = load %xiao.value, ptr %t31
  %t35 = extractvalue %xiao.value %t34, 0
  %t36 = icmp eq i32 %t35, 1
  br i1 %t36, label %dynamic.bool.ok17, label %xiao.fn.error
dynamic.bool.ok17:
  %t37 = extractvalue %xiao.value %t34, 1
  %t38 = trunc i64 %t37 to i1
  store %xiao.value %t34, ptr %t39
  call void @xiao_runtime_value_release_strong(ptr %t39)
  br i1 %t38, label %dynamic.if.then18, label %dynamic.if.next19
dynamic.if.then18:
  store %xiao.value zeroinitializer, ptr %t40
  %t41 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t40)
  %t42 = icmp eq i32 %t41, 0
  br i1 %t42, label %abi.ok21, label %abi.status.fail22
abi.status.fail22:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok21:
  %t43 = load %xiao.value, ptr %t40
  %t44 = call %xiao.value @xiao_runtime_value_int(i64 2)
  %t45 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t46 = insertvalue %xiao.bytes zeroinitializer, ptr %t45, 0
  %t47 = insertvalue %xiao.bytes %t46, i64 3, 1
  store %xiao.value %t43, ptr %t48
  store %xiao.value %t44, ptr %t49
  store %xiao.value zeroinitializer, ptr %t50
  %t51 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t47, ptr %t48, ptr %t49, ptr %t50)
  %t52 = icmp eq i32 %t51, 0
  br i1 %t52, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 124, i64 134)
  br label %dynamic.binary.fail24
abi.ok26:
  %t53 = load %xiao.value, ptr %t50
  store %xiao.value %t43, ptr %t54
  call void @xiao_runtime_value_release_strong(ptr %t54)
  store %xiao.value %t44, ptr %t55
  call void @xiao_runtime_value_release_strong(ptr %t55)
  br label %dynamic.binary.continue25
dynamic.binary.fail24:
  store %xiao.value %t44, ptr %t56
  call void @xiao_runtime_value_release_strong(ptr %t56)
  br label %dynamic.binary.left.fail23
dynamic.binary.left.fail23:
  store %xiao.value %t43, ptr %t57
  call void @xiao_runtime_value_release_strong(ptr %t57)
  br label %xiao.fn.error
dynamic.binary.continue25:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t53, ptr %slot0
  br label %dynamic.if.merge20
dynamic.if.next19:
  br label %dynamic.if.merge20
dynamic.if.merge20:
  store %xiao.value zeroinitializer, ptr %t58
  %t59 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t58)
  %t60 = icmp eq i32 %t59, 0
  br i1 %t60, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok28:
  %t61 = load %xiao.value, ptr %t58
  %t62 = extractvalue %xiao.value %t61, 0
  %t63 = icmp eq i32 %t62, 1
  br i1 %t63, label %dynamic.bool.ok30, label %xiao.fn.error
dynamic.bool.ok30:
  %t64 = extractvalue %xiao.value %t61, 1
  %t65 = trunc i64 %t64 to i1
  store %xiao.value %t61, ptr %t66
  call void @xiao_runtime_value_release_strong(ptr %t66)
  br i1 %t65, label %dynamic.if.then31, label %dynamic.if.next32
dynamic.if.then31:
  store %xiao.value zeroinitializer, ptr %t67
  %t68 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t67)
  %t69 = icmp eq i32 %t68, 0
  br i1 %t69, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok34:
  %t70 = load %xiao.value, ptr %t67
  %t71 = call %xiao.value @xiao_runtime_value_int(i64 3)
  %t72 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t73 = insertvalue %xiao.bytes zeroinitializer, ptr %t72, 0
  %t74 = insertvalue %xiao.bytes %t73, i64 3, 1
  store %xiao.value %t70, ptr %t75
  store %xiao.value %t71, ptr %t76
  store %xiao.value zeroinitializer, ptr %t77
  %t78 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t74, ptr %t75, ptr %t76, ptr %t77)
  %t79 = icmp eq i32 %t78, 0
  br i1 %t79, label %abi.ok39, label %abi.status.fail40
abi.status.fail40:
  call i32 @xiao_runtime_error_attach_span(i64 166, i64 176)
  br label %dynamic.binary.fail37
abi.ok39:
  %t80 = load %xiao.value, ptr %t77
  store %xiao.value %t70, ptr %t81
  call void @xiao_runtime_value_release_strong(ptr %t81)
  store %xiao.value %t71, ptr %t82
  call void @xiao_runtime_value_release_strong(ptr %t82)
  br label %dynamic.binary.continue38
dynamic.binary.fail37:
  store %xiao.value %t71, ptr %t83
  call void @xiao_runtime_value_release_strong(ptr %t83)
  br label %dynamic.binary.left.fail36
dynamic.binary.left.fail36:
  store %xiao.value %t70, ptr %t84
  call void @xiao_runtime_value_release_strong(ptr %t84)
  br label %xiao.fn.error
dynamic.binary.continue38:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t80, ptr %slot0
  br label %dynamic.if.merge33
dynamic.if.next32:
  br label %dynamic.if.merge33
dynamic.if.merge33:
  store %xiao.value zeroinitializer, ptr %t85
  %t86 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t85)
  %t87 = icmp eq i32 %t86, 0
  br i1 %t87, label %abi.ok41, label %abi.status.fail42
abi.status.fail42:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok41:
  %t88 = load %xiao.value, ptr %t85
  %t89 = extractvalue %xiao.value %t88, 0
  %t90 = icmp eq i32 %t89, 1
  br i1 %t90, label %dynamic.bool.ok43, label %xiao.fn.error
dynamic.bool.ok43:
  %t91 = extractvalue %xiao.value %t88, 1
  %t92 = trunc i64 %t91 to i1
  store %xiao.value %t88, ptr %t93
  call void @xiao_runtime_value_release_strong(ptr %t93)
  br i1 %t92, label %dynamic.if.then44, label %dynamic.if.next45
dynamic.if.then44:
  store %xiao.value zeroinitializer, ptr %t94
  %t95 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t94)
  %t96 = icmp eq i32 %t95, 0
  br i1 %t96, label %abi.ok47, label %abi.status.fail48
abi.status.fail48:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok47:
  %t97 = load %xiao.value, ptr %t94
  %t98 = call %xiao.value @xiao_runtime_value_int(i64 4)
  %t99 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t100 = insertvalue %xiao.bytes zeroinitializer, ptr %t99, 0
  %t101 = insertvalue %xiao.bytes %t100, i64 3, 1
  store %xiao.value %t97, ptr %t102
  store %xiao.value %t98, ptr %t103
  store %xiao.value zeroinitializer, ptr %t104
  %t105 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t101, ptr %t102, ptr %t103, ptr %t104)
  %t106 = icmp eq i32 %t105, 0
  br i1 %t106, label %abi.ok52, label %abi.status.fail53
abi.status.fail53:
  call i32 @xiao_runtime_error_attach_span(i64 208, i64 218)
  br label %dynamic.binary.fail50
abi.ok52:
  %t107 = load %xiao.value, ptr %t104
  store %xiao.value %t97, ptr %t108
  call void @xiao_runtime_value_release_strong(ptr %t108)
  store %xiao.value %t98, ptr %t109
  call void @xiao_runtime_value_release_strong(ptr %t109)
  br label %dynamic.binary.continue51
dynamic.binary.fail50:
  store %xiao.value %t98, ptr %t110
  call void @xiao_runtime_value_release_strong(ptr %t110)
  br label %dynamic.binary.left.fail49
dynamic.binary.left.fail49:
  store %xiao.value %t97, ptr %t111
  call void @xiao_runtime_value_release_strong(ptr %t111)
  br label %xiao.fn.error
dynamic.binary.continue51:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t107, ptr %slot0
  br label %dynamic.if.merge46
dynamic.if.next45:
  br label %dynamic.if.merge46
dynamic.if.merge46:
  store %xiao.value zeroinitializer, ptr %t112
  %t113 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t112)
  %t114 = icmp eq i32 %t113, 0
  br i1 %t114, label %abi.ok54, label %abi.status.fail55
abi.status.fail55:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok54:
  %t115 = load %xiao.value, ptr %t112
  %t116 = extractvalue %xiao.value %t115, 0
  %t117 = icmp eq i32 %t116, 1
  br i1 %t117, label %dynamic.bool.ok56, label %xiao.fn.error
dynamic.bool.ok56:
  %t118 = extractvalue %xiao.value %t115, 1
  %t119 = trunc i64 %t118 to i1
  store %xiao.value %t115, ptr %t120
  call void @xiao_runtime_value_release_strong(ptr %t120)
  br i1 %t119, label %dynamic.if.then57, label %dynamic.if.next58
dynamic.if.then57:
  store %xiao.value zeroinitializer, ptr %t121
  %t122 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t121)
  %t123 = icmp eq i32 %t122, 0
  br i1 %t123, label %abi.ok60, label %abi.status.fail61
abi.status.fail61:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok60:
  %t124 = load %xiao.value, ptr %t121
  %t125 = call %xiao.value @xiao_runtime_value_int(i64 5)
  %t126 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t127 = insertvalue %xiao.bytes zeroinitializer, ptr %t126, 0
  %t128 = insertvalue %xiao.bytes %t127, i64 3, 1
  store %xiao.value %t124, ptr %t129
  store %xiao.value %t125, ptr %t130
  store %xiao.value zeroinitializer, ptr %t131
  %t132 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t128, ptr %t129, ptr %t130, ptr %t131)
  %t133 = icmp eq i32 %t132, 0
  br i1 %t133, label %abi.ok65, label %abi.status.fail66
abi.status.fail66:
  call i32 @xiao_runtime_error_attach_span(i64 250, i64 260)
  br label %dynamic.binary.fail63
abi.ok65:
  %t134 = load %xiao.value, ptr %t131
  store %xiao.value %t124, ptr %t135
  call void @xiao_runtime_value_release_strong(ptr %t135)
  store %xiao.value %t125, ptr %t136
  call void @xiao_runtime_value_release_strong(ptr %t136)
  br label %dynamic.binary.continue64
dynamic.binary.fail63:
  store %xiao.value %t125, ptr %t137
  call void @xiao_runtime_value_release_strong(ptr %t137)
  br label %dynamic.binary.left.fail62
dynamic.binary.left.fail62:
  store %xiao.value %t124, ptr %t138
  call void @xiao_runtime_value_release_strong(ptr %t138)
  br label %xiao.fn.error
dynamic.binary.continue64:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t134, ptr %slot0
  br label %dynamic.if.merge59
dynamic.if.next58:
  br label %dynamic.if.merge59
dynamic.if.merge59:
  store %xiao.value zeroinitializer, ptr %t139
  %t140 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t139)
  %t141 = icmp eq i32 %t140, 0
  br i1 %t141, label %abi.ok67, label %abi.status.fail68
abi.status.fail68:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok67:
  %t142 = load %xiao.value, ptr %t139
  %t143 = extractvalue %xiao.value %t142, 0
  %t144 = icmp eq i32 %t143, 1
  br i1 %t144, label %dynamic.bool.ok69, label %xiao.fn.error
dynamic.bool.ok69:
  %t145 = extractvalue %xiao.value %t142, 1
  %t146 = trunc i64 %t145 to i1
  store %xiao.value %t142, ptr %t147
  call void @xiao_runtime_value_release_strong(ptr %t147)
  br i1 %t146, label %dynamic.if.then70, label %dynamic.if.next71
dynamic.if.then70:
  store %xiao.value zeroinitializer, ptr %t148
  %t149 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t148)
  %t150 = icmp eq i32 %t149, 0
  br i1 %t150, label %abi.ok73, label %abi.status.fail74
abi.status.fail74:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok73:
  %t151 = load %xiao.value, ptr %t148
  %t152 = call %xiao.value @xiao_runtime_value_int(i64 6)
  %t153 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t154 = insertvalue %xiao.bytes zeroinitializer, ptr %t153, 0
  %t155 = insertvalue %xiao.bytes %t154, i64 3, 1
  store %xiao.value %t151, ptr %t156
  store %xiao.value %t152, ptr %t157
  store %xiao.value zeroinitializer, ptr %t158
  %t159 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t155, ptr %t156, ptr %t157, ptr %t158)
  %t160 = icmp eq i32 %t159, 0
  br i1 %t160, label %abi.ok78, label %abi.status.fail79
abi.status.fail79:
  call i32 @xiao_runtime_error_attach_span(i64 292, i64 302)
  br label %dynamic.binary.fail76
abi.ok78:
  %t161 = load %xiao.value, ptr %t158
  store %xiao.value %t151, ptr %t162
  call void @xiao_runtime_value_release_strong(ptr %t162)
  store %xiao.value %t152, ptr %t163
  call void @xiao_runtime_value_release_strong(ptr %t163)
  br label %dynamic.binary.continue77
dynamic.binary.fail76:
  store %xiao.value %t152, ptr %t164
  call void @xiao_runtime_value_release_strong(ptr %t164)
  br label %dynamic.binary.left.fail75
dynamic.binary.left.fail75:
  store %xiao.value %t151, ptr %t165
  call void @xiao_runtime_value_release_strong(ptr %t165)
  br label %xiao.fn.error
dynamic.binary.continue77:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t161, ptr %slot0
  br label %dynamic.if.merge72
dynamic.if.next71:
  br label %dynamic.if.merge72
dynamic.if.merge72:
  store %xiao.value zeroinitializer, ptr %t166
  %t167 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t166)
  %t168 = icmp eq i32 %t167, 0
  br i1 %t168, label %abi.ok80, label %abi.status.fail81
abi.status.fail81:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok80:
  %t169 = load %xiao.value, ptr %t166
  %t170 = extractvalue %xiao.value %t169, 0
  %t171 = icmp eq i32 %t170, 1
  br i1 %t171, label %dynamic.bool.ok82, label %xiao.fn.error
dynamic.bool.ok82:
  %t172 = extractvalue %xiao.value %t169, 1
  %t173 = trunc i64 %t172 to i1
  store %xiao.value %t169, ptr %t174
  call void @xiao_runtime_value_release_strong(ptr %t174)
  br i1 %t173, label %dynamic.if.then83, label %dynamic.if.next84
dynamic.if.then83:
  store %xiao.value zeroinitializer, ptr %t175
  %t176 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t175)
  %t177 = icmp eq i32 %t176, 0
  br i1 %t177, label %abi.ok86, label %abi.status.fail87
abi.status.fail87:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok86:
  %t178 = load %xiao.value, ptr %t175
  %t179 = call %xiao.value @xiao_runtime_value_int(i64 7)
  %t180 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes8, i64 0, i64 0
  %t181 = insertvalue %xiao.bytes zeroinitializer, ptr %t180, 0
  %t182 = insertvalue %xiao.bytes %t181, i64 3, 1
  store %xiao.value %t178, ptr %t183
  store %xiao.value %t179, ptr %t184
  store %xiao.value zeroinitializer, ptr %t185
  %t186 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t182, ptr %t183, ptr %t184, ptr %t185)
  %t187 = icmp eq i32 %t186, 0
  br i1 %t187, label %abi.ok91, label %abi.status.fail92
abi.status.fail92:
  call i32 @xiao_runtime_error_attach_span(i64 334, i64 344)
  br label %dynamic.binary.fail89
abi.ok91:
  %t188 = load %xiao.value, ptr %t185
  store %xiao.value %t178, ptr %t189
  call void @xiao_runtime_value_release_strong(ptr %t189)
  store %xiao.value %t179, ptr %t190
  call void @xiao_runtime_value_release_strong(ptr %t190)
  br label %dynamic.binary.continue90
dynamic.binary.fail89:
  store %xiao.value %t179, ptr %t191
  call void @xiao_runtime_value_release_strong(ptr %t191)
  br label %dynamic.binary.left.fail88
dynamic.binary.left.fail88:
  store %xiao.value %t178, ptr %t192
  call void @xiao_runtime_value_release_strong(ptr %t192)
  br label %xiao.fn.error
dynamic.binary.continue90:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t188, ptr %slot0
  br label %dynamic.if.merge85
dynamic.if.next84:
  br label %dynamic.if.merge85
dynamic.if.merge85:
  store %xiao.value zeroinitializer, ptr %t193
  %t194 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t193)
  %t195 = icmp eq i32 %t194, 0
  br i1 %t195, label %abi.ok93, label %abi.status.fail94
abi.status.fail94:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok93:
  %t196 = load %xiao.value, ptr %t193
  %t197 = extractvalue %xiao.value %t196, 0
  %t198 = icmp eq i32 %t197, 1
  br i1 %t198, label %dynamic.bool.ok95, label %xiao.fn.error
dynamic.bool.ok95:
  %t199 = extractvalue %xiao.value %t196, 1
  %t200 = trunc i64 %t199 to i1
  store %xiao.value %t196, ptr %t201
  call void @xiao_runtime_value_release_strong(ptr %t201)
  br i1 %t200, label %dynamic.if.then96, label %dynamic.if.next97
dynamic.if.then96:
  store %xiao.value zeroinitializer, ptr %t202
  %t203 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t202)
  %t204 = icmp eq i32 %t203, 0
  br i1 %t204, label %abi.ok99, label %abi.status.fail100
abi.status.fail100:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok99:
  %t205 = load %xiao.value, ptr %t202
  %t206 = call %xiao.value @xiao_runtime_value_int(i64 8)
  %t207 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes9, i64 0, i64 0
  %t208 = insertvalue %xiao.bytes zeroinitializer, ptr %t207, 0
  %t209 = insertvalue %xiao.bytes %t208, i64 3, 1
  store %xiao.value %t205, ptr %t210
  store %xiao.value %t206, ptr %t211
  store %xiao.value zeroinitializer, ptr %t212
  %t213 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t209, ptr %t210, ptr %t211, ptr %t212)
  %t214 = icmp eq i32 %t213, 0
  br i1 %t214, label %abi.ok104, label %abi.status.fail105
abi.status.fail105:
  call i32 @xiao_runtime_error_attach_span(i64 376, i64 386)
  br label %dynamic.binary.fail102
abi.ok104:
  %t215 = load %xiao.value, ptr %t212
  store %xiao.value %t205, ptr %t216
  call void @xiao_runtime_value_release_strong(ptr %t216)
  store %xiao.value %t206, ptr %t217
  call void @xiao_runtime_value_release_strong(ptr %t217)
  br label %dynamic.binary.continue103
dynamic.binary.fail102:
  store %xiao.value %t206, ptr %t218
  call void @xiao_runtime_value_release_strong(ptr %t218)
  br label %dynamic.binary.left.fail101
dynamic.binary.left.fail101:
  store %xiao.value %t205, ptr %t219
  call void @xiao_runtime_value_release_strong(ptr %t219)
  br label %xiao.fn.error
dynamic.binary.continue103:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t215, ptr %slot0
  br label %dynamic.if.merge98
dynamic.if.next97:
  br label %dynamic.if.merge98
dynamic.if.merge98:
  store %xiao.value zeroinitializer, ptr %t220
  %t221 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t220)
  %t222 = icmp eq i32 %t221, 0
  br i1 %t222, label %abi.ok106, label %abi.status.fail107
abi.status.fail107:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok106:
  %t223 = load %xiao.value, ptr %t220
  %t224 = extractvalue %xiao.value %t223, 0
  %t225 = icmp eq i32 %t224, 1
  br i1 %t225, label %dynamic.bool.ok108, label %xiao.fn.error
dynamic.bool.ok108:
  %t226 = extractvalue %xiao.value %t223, 1
  %t227 = trunc i64 %t226 to i1
  store %xiao.value %t223, ptr %t228
  call void @xiao_runtime_value_release_strong(ptr %t228)
  br i1 %t227, label %dynamic.if.then109, label %dynamic.if.next110
dynamic.if.then109:
  store %xiao.value zeroinitializer, ptr %t229
  %t230 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t229)
  %t231 = icmp eq i32 %t230, 0
  br i1 %t231, label %abi.ok112, label %abi.status.fail113
abi.status.fail113:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok112:
  %t232 = load %xiao.value, ptr %t229
  %t233 = call %xiao.value @xiao_runtime_value_int(i64 9)
  %t234 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes10, i64 0, i64 0
  %t235 = insertvalue %xiao.bytes zeroinitializer, ptr %t234, 0
  %t236 = insertvalue %xiao.bytes %t235, i64 3, 1
  store %xiao.value %t232, ptr %t237
  store %xiao.value %t233, ptr %t238
  store %xiao.value zeroinitializer, ptr %t239
  %t240 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t236, ptr %t237, ptr %t238, ptr %t239)
  %t241 = icmp eq i32 %t240, 0
  br i1 %t241, label %abi.ok117, label %abi.status.fail118
abi.status.fail118:
  call i32 @xiao_runtime_error_attach_span(i64 418, i64 428)
  br label %dynamic.binary.fail115
abi.ok117:
  %t242 = load %xiao.value, ptr %t239
  store %xiao.value %t232, ptr %t243
  call void @xiao_runtime_value_release_strong(ptr %t243)
  store %xiao.value %t233, ptr %t244
  call void @xiao_runtime_value_release_strong(ptr %t244)
  br label %dynamic.binary.continue116
dynamic.binary.fail115:
  store %xiao.value %t233, ptr %t245
  call void @xiao_runtime_value_release_strong(ptr %t245)
  br label %dynamic.binary.left.fail114
dynamic.binary.left.fail114:
  store %xiao.value %t232, ptr %t246
  call void @xiao_runtime_value_release_strong(ptr %t246)
  br label %xiao.fn.error
dynamic.binary.continue116:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t242, ptr %slot0
  br label %dynamic.if.merge111
dynamic.if.next110:
  br label %dynamic.if.merge111
dynamic.if.merge111:
  store %xiao.value zeroinitializer, ptr %t247
  %t248 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t247)
  %t249 = icmp eq i32 %t248, 0
  br i1 %t249, label %abi.ok119, label %abi.status.fail120
abi.status.fail120:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok119:
  %t250 = load %xiao.value, ptr %t247
  %t251 = extractvalue %xiao.value %t250, 0
  %t252 = icmp eq i32 %t251, 1
  br i1 %t252, label %dynamic.bool.ok121, label %xiao.fn.error
dynamic.bool.ok121:
  %t253 = extractvalue %xiao.value %t250, 1
  %t254 = trunc i64 %t253 to i1
  store %xiao.value %t250, ptr %t255
  call void @xiao_runtime_value_release_strong(ptr %t255)
  br i1 %t254, label %dynamic.if.then122, label %dynamic.if.next123
dynamic.if.then122:
  store %xiao.value zeroinitializer, ptr %t256
  %t257 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t256)
  %t258 = icmp eq i32 %t257, 0
  br i1 %t258, label %abi.ok125, label %abi.status.fail126
abi.status.fail126:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok125:
  %t259 = load %xiao.value, ptr %t256
  %t260 = call %xiao.value @xiao_runtime_value_int(i64 10)
  %t261 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes11, i64 0, i64 0
  %t262 = insertvalue %xiao.bytes zeroinitializer, ptr %t261, 0
  %t263 = insertvalue %xiao.bytes %t262, i64 3, 1
  store %xiao.value %t259, ptr %t264
  store %xiao.value %t260, ptr %t265
  store %xiao.value zeroinitializer, ptr %t266
  %t267 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t263, ptr %t264, ptr %t265, ptr %t266)
  %t268 = icmp eq i32 %t267, 0
  br i1 %t268, label %abi.ok130, label %abi.status.fail131
abi.status.fail131:
  call i32 @xiao_runtime_error_attach_span(i64 460, i64 471)
  br label %dynamic.binary.fail128
abi.ok130:
  %t269 = load %xiao.value, ptr %t266
  store %xiao.value %t259, ptr %t270
  call void @xiao_runtime_value_release_strong(ptr %t270)
  store %xiao.value %t260, ptr %t271
  call void @xiao_runtime_value_release_strong(ptr %t271)
  br label %dynamic.binary.continue129
dynamic.binary.fail128:
  store %xiao.value %t260, ptr %t272
  call void @xiao_runtime_value_release_strong(ptr %t272)
  br label %dynamic.binary.left.fail127
dynamic.binary.left.fail127:
  store %xiao.value %t259, ptr %t273
  call void @xiao_runtime_value_release_strong(ptr %t273)
  br label %xiao.fn.error
dynamic.binary.continue129:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t269, ptr %slot0
  br label %dynamic.if.merge124
dynamic.if.next123:
  br label %dynamic.if.merge124
dynamic.if.merge124:
  store %xiao.value zeroinitializer, ptr %t274
  %t275 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t274)
  %t276 = icmp eq i32 %t275, 0
  br i1 %t276, label %abi.ok132, label %abi.status.fail133
abi.status.fail133:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok132:
  %t277 = load %xiao.value, ptr %t274
  %t278 = extractvalue %xiao.value %t277, 0
  %t279 = icmp eq i32 %t278, 1
  br i1 %t279, label %dynamic.bool.ok134, label %xiao.fn.error
dynamic.bool.ok134:
  %t280 = extractvalue %xiao.value %t277, 1
  %t281 = trunc i64 %t280 to i1
  store %xiao.value %t277, ptr %t282
  call void @xiao_runtime_value_release_strong(ptr %t282)
  br i1 %t281, label %dynamic.if.then135, label %dynamic.if.next136
dynamic.if.then135:
  store %xiao.value zeroinitializer, ptr %t283
  %t284 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t283)
  %t285 = icmp eq i32 %t284, 0
  br i1 %t285, label %abi.ok138, label %abi.status.fail139
abi.status.fail139:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok138:
  %t286 = load %xiao.value, ptr %t283
  %t287 = call %xiao.value @xiao_runtime_value_int(i64 11)
  %t288 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes12, i64 0, i64 0
  %t289 = insertvalue %xiao.bytes zeroinitializer, ptr %t288, 0
  %t290 = insertvalue %xiao.bytes %t289, i64 3, 1
  store %xiao.value %t286, ptr %t291
  store %xiao.value %t287, ptr %t292
  store %xiao.value zeroinitializer, ptr %t293
  %t294 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t290, ptr %t291, ptr %t292, ptr %t293)
  %t295 = icmp eq i32 %t294, 0
  br i1 %t295, label %abi.ok143, label %abi.status.fail144
abi.status.fail144:
  call i32 @xiao_runtime_error_attach_span(i64 503, i64 514)
  br label %dynamic.binary.fail141
abi.ok143:
  %t296 = load %xiao.value, ptr %t293
  store %xiao.value %t286, ptr %t297
  call void @xiao_runtime_value_release_strong(ptr %t297)
  store %xiao.value %t287, ptr %t298
  call void @xiao_runtime_value_release_strong(ptr %t298)
  br label %dynamic.binary.continue142
dynamic.binary.fail141:
  store %xiao.value %t287, ptr %t299
  call void @xiao_runtime_value_release_strong(ptr %t299)
  br label %dynamic.binary.left.fail140
dynamic.binary.left.fail140:
  store %xiao.value %t286, ptr %t300
  call void @xiao_runtime_value_release_strong(ptr %t300)
  br label %xiao.fn.error
dynamic.binary.continue142:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t296, ptr %slot0
  br label %dynamic.if.merge137
dynamic.if.next136:
  br label %dynamic.if.merge137
dynamic.if.merge137:
  store %xiao.value zeroinitializer, ptr %t301
  %t302 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t301)
  %t303 = icmp eq i32 %t302, 0
  br i1 %t303, label %abi.ok145, label %abi.status.fail146
abi.status.fail146:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok145:
  %t304 = load %xiao.value, ptr %t301
  %t305 = extractvalue %xiao.value %t304, 0
  %t306 = icmp eq i32 %t305, 1
  br i1 %t306, label %dynamic.bool.ok147, label %xiao.fn.error
dynamic.bool.ok147:
  %t307 = extractvalue %xiao.value %t304, 1
  %t308 = trunc i64 %t307 to i1
  store %xiao.value %t304, ptr %t309
  call void @xiao_runtime_value_release_strong(ptr %t309)
  br i1 %t308, label %dynamic.if.then148, label %dynamic.if.next149
dynamic.if.then148:
  store %xiao.value zeroinitializer, ptr %t310
  %t311 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t310)
  %t312 = icmp eq i32 %t311, 0
  br i1 %t312, label %abi.ok151, label %abi.status.fail152
abi.status.fail152:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok151:
  %t313 = load %xiao.value, ptr %t310
  %t314 = call %xiao.value @xiao_runtime_value_int(i64 12)
  %t315 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes13, i64 0, i64 0
  %t316 = insertvalue %xiao.bytes zeroinitializer, ptr %t315, 0
  %t317 = insertvalue %xiao.bytes %t316, i64 3, 1
  store %xiao.value %t313, ptr %t318
  store %xiao.value %t314, ptr %t319
  store %xiao.value zeroinitializer, ptr %t320
  %t321 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t317, ptr %t318, ptr %t319, ptr %t320)
  %t322 = icmp eq i32 %t321, 0
  br i1 %t322, label %abi.ok156, label %abi.status.fail157
abi.status.fail157:
  call i32 @xiao_runtime_error_attach_span(i64 546, i64 557)
  br label %dynamic.binary.fail154
abi.ok156:
  %t323 = load %xiao.value, ptr %t320
  store %xiao.value %t313, ptr %t324
  call void @xiao_runtime_value_release_strong(ptr %t324)
  store %xiao.value %t314, ptr %t325
  call void @xiao_runtime_value_release_strong(ptr %t325)
  br label %dynamic.binary.continue155
dynamic.binary.fail154:
  store %xiao.value %t314, ptr %t326
  call void @xiao_runtime_value_release_strong(ptr %t326)
  br label %dynamic.binary.left.fail153
dynamic.binary.left.fail153:
  store %xiao.value %t313, ptr %t327
  call void @xiao_runtime_value_release_strong(ptr %t327)
  br label %xiao.fn.error
dynamic.binary.continue155:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t323, ptr %slot0
  br label %dynamic.if.merge150
dynamic.if.next149:
  br label %dynamic.if.merge150
dynamic.if.merge150:
  store %xiao.value zeroinitializer, ptr %t328
  %t329 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t328)
  %t330 = icmp eq i32 %t329, 0
  br i1 %t330, label %abi.ok158, label %abi.status.fail159
abi.status.fail159:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok158:
  %t331 = load %xiao.value, ptr %t328
  %t332 = extractvalue %xiao.value %t331, 0
  %t333 = icmp eq i32 %t332, 1
  br i1 %t333, label %dynamic.bool.ok160, label %xiao.fn.error
dynamic.bool.ok160:
  %t334 = extractvalue %xiao.value %t331, 1
  %t335 = trunc i64 %t334 to i1
  store %xiao.value %t331, ptr %t336
  call void @xiao_runtime_value_release_strong(ptr %t336)
  br i1 %t335, label %dynamic.if.then161, label %dynamic.if.next162
dynamic.if.then161:
  store %xiao.value zeroinitializer, ptr %t337
  %t338 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t337)
  %t339 = icmp eq i32 %t338, 0
  br i1 %t339, label %abi.ok164, label %abi.status.fail165
abi.status.fail165:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok164:
  %t340 = load %xiao.value, ptr %t337
  %t341 = call %xiao.value @xiao_runtime_value_int(i64 13)
  %t342 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes14, i64 0, i64 0
  %t343 = insertvalue %xiao.bytes zeroinitializer, ptr %t342, 0
  %t344 = insertvalue %xiao.bytes %t343, i64 3, 1
  store %xiao.value %t340, ptr %t345
  store %xiao.value %t341, ptr %t346
  store %xiao.value zeroinitializer, ptr %t347
  %t348 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t344, ptr %t345, ptr %t346, ptr %t347)
  %t349 = icmp eq i32 %t348, 0
  br i1 %t349, label %abi.ok169, label %abi.status.fail170
abi.status.fail170:
  call i32 @xiao_runtime_error_attach_span(i64 589, i64 600)
  br label %dynamic.binary.fail167
abi.ok169:
  %t350 = load %xiao.value, ptr %t347
  store %xiao.value %t340, ptr %t351
  call void @xiao_runtime_value_release_strong(ptr %t351)
  store %xiao.value %t341, ptr %t352
  call void @xiao_runtime_value_release_strong(ptr %t352)
  br label %dynamic.binary.continue168
dynamic.binary.fail167:
  store %xiao.value %t341, ptr %t353
  call void @xiao_runtime_value_release_strong(ptr %t353)
  br label %dynamic.binary.left.fail166
dynamic.binary.left.fail166:
  store %xiao.value %t340, ptr %t354
  call void @xiao_runtime_value_release_strong(ptr %t354)
  br label %xiao.fn.error
dynamic.binary.continue168:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t350, ptr %slot0
  br label %dynamic.if.merge163
dynamic.if.next162:
  br label %dynamic.if.merge163
dynamic.if.merge163:
  store %xiao.value zeroinitializer, ptr %t355
  %t356 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t355)
  %t357 = icmp eq i32 %t356, 0
  br i1 %t357, label %abi.ok171, label %abi.status.fail172
abi.status.fail172:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok171:
  %t358 = load %xiao.value, ptr %t355
  %t359 = extractvalue %xiao.value %t358, 0
  %t360 = icmp eq i32 %t359, 1
  br i1 %t360, label %dynamic.bool.ok173, label %xiao.fn.error
dynamic.bool.ok173:
  %t361 = extractvalue %xiao.value %t358, 1
  %t362 = trunc i64 %t361 to i1
  store %xiao.value %t358, ptr %t363
  call void @xiao_runtime_value_release_strong(ptr %t363)
  br i1 %t362, label %dynamic.if.then174, label %dynamic.if.next175
dynamic.if.then174:
  store %xiao.value zeroinitializer, ptr %t364
  %t365 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t364)
  %t366 = icmp eq i32 %t365, 0
  br i1 %t366, label %abi.ok177, label %abi.status.fail178
abi.status.fail178:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok177:
  %t367 = load %xiao.value, ptr %t364
  %t368 = call %xiao.value @xiao_runtime_value_int(i64 14)
  %t369 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes15, i64 0, i64 0
  %t370 = insertvalue %xiao.bytes zeroinitializer, ptr %t369, 0
  %t371 = insertvalue %xiao.bytes %t370, i64 3, 1
  store %xiao.value %t367, ptr %t372
  store %xiao.value %t368, ptr %t373
  store %xiao.value zeroinitializer, ptr %t374
  %t375 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t371, ptr %t372, ptr %t373, ptr %t374)
  %t376 = icmp eq i32 %t375, 0
  br i1 %t376, label %abi.ok182, label %abi.status.fail183
abi.status.fail183:
  call i32 @xiao_runtime_error_attach_span(i64 632, i64 643)
  br label %dynamic.binary.fail180
abi.ok182:
  %t377 = load %xiao.value, ptr %t374
  store %xiao.value %t367, ptr %t378
  call void @xiao_runtime_value_release_strong(ptr %t378)
  store %xiao.value %t368, ptr %t379
  call void @xiao_runtime_value_release_strong(ptr %t379)
  br label %dynamic.binary.continue181
dynamic.binary.fail180:
  store %xiao.value %t368, ptr %t380
  call void @xiao_runtime_value_release_strong(ptr %t380)
  br label %dynamic.binary.left.fail179
dynamic.binary.left.fail179:
  store %xiao.value %t367, ptr %t381
  call void @xiao_runtime_value_release_strong(ptr %t381)
  br label %xiao.fn.error
dynamic.binary.continue181:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t377, ptr %slot0
  br label %dynamic.if.merge176
dynamic.if.next175:
  br label %dynamic.if.merge176
dynamic.if.merge176:
  store %xiao.value zeroinitializer, ptr %t382
  %t383 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t382)
  %t384 = icmp eq i32 %t383, 0
  br i1 %t384, label %abi.ok184, label %abi.status.fail185
abi.status.fail185:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok184:
  %t385 = load %xiao.value, ptr %t382
  %t386 = extractvalue %xiao.value %t385, 0
  %t387 = icmp eq i32 %t386, 1
  br i1 %t387, label %dynamic.bool.ok186, label %xiao.fn.error
dynamic.bool.ok186:
  %t388 = extractvalue %xiao.value %t385, 1
  %t389 = trunc i64 %t388 to i1
  store %xiao.value %t385, ptr %t390
  call void @xiao_runtime_value_release_strong(ptr %t390)
  br i1 %t389, label %dynamic.if.then187, label %dynamic.if.next188
dynamic.if.then187:
  store %xiao.value zeroinitializer, ptr %t391
  %t392 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t391)
  %t393 = icmp eq i32 %t392, 0
  br i1 %t393, label %abi.ok190, label %abi.status.fail191
abi.status.fail191:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok190:
  %t394 = load %xiao.value, ptr %t391
  %t395 = call %xiao.value @xiao_runtime_value_int(i64 15)
  %t396 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes16, i64 0, i64 0
  %t397 = insertvalue %xiao.bytes zeroinitializer, ptr %t396, 0
  %t398 = insertvalue %xiao.bytes %t397, i64 3, 1
  store %xiao.value %t394, ptr %t399
  store %xiao.value %t395, ptr %t400
  store %xiao.value zeroinitializer, ptr %t401
  %t402 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t398, ptr %t399, ptr %t400, ptr %t401)
  %t403 = icmp eq i32 %t402, 0
  br i1 %t403, label %abi.ok195, label %abi.status.fail196
abi.status.fail196:
  call i32 @xiao_runtime_error_attach_span(i64 675, i64 686)
  br label %dynamic.binary.fail193
abi.ok195:
  %t404 = load %xiao.value, ptr %t401
  store %xiao.value %t394, ptr %t405
  call void @xiao_runtime_value_release_strong(ptr %t405)
  store %xiao.value %t395, ptr %t406
  call void @xiao_runtime_value_release_strong(ptr %t406)
  br label %dynamic.binary.continue194
dynamic.binary.fail193:
  store %xiao.value %t395, ptr %t407
  call void @xiao_runtime_value_release_strong(ptr %t407)
  br label %dynamic.binary.left.fail192
dynamic.binary.left.fail192:
  store %xiao.value %t394, ptr %t408
  call void @xiao_runtime_value_release_strong(ptr %t408)
  br label %xiao.fn.error
dynamic.binary.continue194:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t404, ptr %slot0
  br label %dynamic.if.merge189
dynamic.if.next188:
  br label %dynamic.if.merge189
dynamic.if.merge189:
  store %xiao.value zeroinitializer, ptr %t409
  %t410 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t409)
  %t411 = icmp eq i32 %t410, 0
  br i1 %t411, label %abi.ok197, label %abi.status.fail198
abi.status.fail198:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok197:
  %t412 = load %xiao.value, ptr %t409
  %t413 = extractvalue %xiao.value %t412, 0
  %t414 = icmp eq i32 %t413, 1
  br i1 %t414, label %dynamic.bool.ok199, label %xiao.fn.error
dynamic.bool.ok199:
  %t415 = extractvalue %xiao.value %t412, 1
  %t416 = trunc i64 %t415 to i1
  store %xiao.value %t412, ptr %t417
  call void @xiao_runtime_value_release_strong(ptr %t417)
  br i1 %t416, label %dynamic.if.then200, label %dynamic.if.next201
dynamic.if.then200:
  store %xiao.value zeroinitializer, ptr %t418
  %t419 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t418)
  %t420 = icmp eq i32 %t419, 0
  br i1 %t420, label %abi.ok203, label %abi.status.fail204
abi.status.fail204:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok203:
  %t421 = load %xiao.value, ptr %t418
  %t422 = call %xiao.value @xiao_runtime_value_int(i64 16)
  %t423 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes17, i64 0, i64 0
  %t424 = insertvalue %xiao.bytes zeroinitializer, ptr %t423, 0
  %t425 = insertvalue %xiao.bytes %t424, i64 3, 1
  store %xiao.value %t421, ptr %t426
  store %xiao.value %t422, ptr %t427
  store %xiao.value zeroinitializer, ptr %t428
  %t429 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t425, ptr %t426, ptr %t427, ptr %t428)
  %t430 = icmp eq i32 %t429, 0
  br i1 %t430, label %abi.ok208, label %abi.status.fail209
abi.status.fail209:
  call i32 @xiao_runtime_error_attach_span(i64 718, i64 729)
  br label %dynamic.binary.fail206
abi.ok208:
  %t431 = load %xiao.value, ptr %t428
  store %xiao.value %t421, ptr %t432
  call void @xiao_runtime_value_release_strong(ptr %t432)
  store %xiao.value %t422, ptr %t433
  call void @xiao_runtime_value_release_strong(ptr %t433)
  br label %dynamic.binary.continue207
dynamic.binary.fail206:
  store %xiao.value %t422, ptr %t434
  call void @xiao_runtime_value_release_strong(ptr %t434)
  br label %dynamic.binary.left.fail205
dynamic.binary.left.fail205:
  store %xiao.value %t421, ptr %t435
  call void @xiao_runtime_value_release_strong(ptr %t435)
  br label %xiao.fn.error
dynamic.binary.continue207:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t431, ptr %slot0
  br label %dynamic.if.merge202
dynamic.if.next201:
  br label %dynamic.if.merge202
dynamic.if.merge202:
  store %xiao.value zeroinitializer, ptr %t436
  %t437 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t436)
  %t438 = icmp eq i32 %t437, 0
  br i1 %t438, label %abi.ok210, label %abi.status.fail211
abi.status.fail211:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok210:
  %t439 = load %xiao.value, ptr %t436
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t439, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t440 = call i32 @xiao_runtime_error_class()
  %t441 = icmp eq i32 %t440, 0
  br i1 %t441, label %abi.ok212, label %abi.status.fail213
abi.status.fail213:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 752)
  br label %xiao.fn.error
abi.ok212:
  %t442 = load ptr, ptr %xiao.return.source
  %t443 = icmp ne ptr %t442, null
  br i1 %t443, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t444 = load i1, ptr %xiao.return.temporary
  br i1 %t444, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t445 = call i32 @xiao_runtime_value_copy(ptr %t442, ptr %xiao.function.result)
  %t446 = icmp eq i32 %t445, 0
  br i1 %t446, label %abi.ok214, label %abi.status.fail215
abi.status.fail215:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok214:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t447 = load %xiao.value, ptr %t442
  store %xiao.value %t447, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t442
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t448 = call i32 @xiao_runtime_error_class()
  %t449 = icmp eq i32 %t448, 0
  br i1 %t449, label %abi.ok216, label %abi.status.fail217
abi.status.fail217:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 752)
  br label %xiao.fn.error
abi.ok216:
  ret void
xiao.fn.error:
  %t450 = call i32 @xiao_runtime_error_class()
  %t451 = icmp eq i32 %t450, 2
  br i1 %t451, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t452 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes18, i64 0, i64 0
  %t453 = insertvalue %xiao.bytes zeroinitializer, ptr %t452, 0
  %t454 = insertvalue %xiao.bytes %t453, i64 5, 1
  %t455 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes19, i64 0, i64 0
  %t456 = insertvalue %xiao.bytes zeroinitializer, ptr %t455, 0
  %t457 = insertvalue %xiao.bytes %t456, i64 12, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t454, %xiao.bytes %t457, i64 0, i64 752)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

