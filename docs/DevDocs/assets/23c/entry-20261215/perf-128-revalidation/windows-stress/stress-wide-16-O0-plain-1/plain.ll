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
  %xiao.generated.site0 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.bytes
  %t8 = alloca %xiao.value, i64 1
  %t10 = alloca %xiao.value
  %t12 = alloca ptr
  %t15 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t22 = alloca %xiao.bytes
  %t23 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t27 = alloca i64
  %t31 = alloca i64
  %t34 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t39 = alloca %xiao.value
  %t43 = alloca %xiao.value, i64 1
  %t47 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t58 = alloca %xiao.value
  %t59 = alloca %xiao.value
  %t63 = alloca %xiao.value, i64 1
  %t67 = alloca %xiao.value
  %t69 = alloca %xiao.value
  %t70 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t73 = alloca %xiao.value
  %t74 = alloca %xiao.value
  %t78 = alloca %xiao.value, i64 1
  %t82 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t85 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.generated.site0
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t10
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t10, i64 1)
  %t9 = load %xiao.value, ptr %t10
  %t11 = getelementptr %xiao.value, ptr %t8, i64 0
  store %xiao.value %t9, ptr %t11
  store ptr null, ptr %t12
  %t13 = call i32 @xiao_runtime_array_new(ptr %t8, i64 1, ptr %t12)
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.error.terminal
abi.ok2:
  store %xiao.value %t9, ptr %t15
  call void @xiao_runtime_value_release_strong(ptr %t15)
  %t16 = load ptr, ptr %t12
  store %xiao.value zeroinitializer, ptr %t18
  call void @xiao_runtime_value_array_owned(ptr sret(%xiao.value) %t18, ptr %t16)
  %t17 = load %xiao.value, ptr %t18
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  store %xiao.value %t17, ptr %xiao.generated.site0
  %t19 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t20 = insertvalue %xiao.bytes zeroinitializer, ptr %t19, 0
  %t21 = insertvalue %xiao.bytes %t20, i64 8, 1
  store %xiao.bytes %t21, ptr %t22
  store %xiao.value %t17, ptr %t23
  %t24 = call i32 @xiao_runtime_dynamic_check(ptr %t22, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 766, i64 769)
  br label %dynamic.for.fail4
abi.ok6:
  store %xiao.value %t17, ptr %t26
  store i64 0, ptr %t27
  %t28 = call i32 @xiao_runtime_value_iter_len(ptr %t26, ptr %t27)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 766, i64 769)
  br label %dynamic.for.fail4
abi.ok8:
  %t30 = load i64, ptr %t27
  store i64 0, ptr %t31
  br label %dynamic.for.cond10
dynamic.for.cond10:
  %t32 = load i64, ptr %t31
  %t33 = icmp ult i64 %t32, %t30
  br i1 %t33, label %dynamic.for.body11, label %dynamic.for.end13
dynamic.for.body11:
  store %xiao.value %t17, ptr %t34
  store %xiao.value zeroinitializer, ptr %t35
  %t36 = call i32 @xiao_runtime_value_iter_get(ptr %t34, i64 %t32, ptr %t35)
  %t37 = icmp eq i32 %t36, 0
  br i1 %t37, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 756, i64 762)
  br label %dynamic.for.fail4
abi.ok14:
  %t38 = load %xiao.value, ptr %t35
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t38, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t39
  %t40 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t39)
  %t41 = icmp eq i32 %t40, 0
  br i1 %t41, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %dynamic.for.fail4
abi.ok16:
  %t42 = load %xiao.value, ptr %t39
  %t44 = getelementptr inbounds %xiao.value, ptr %t43, i64 0
  store %xiao.value %t42, ptr %t44
  %t45 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t43, i64 1, i64 127)
  %t46 = icmp eq i32 %t45, 0
  br i1 %t46, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 775, i64 788)
  br label %dynamic.for.fail4
abi.ok18:
  store %xiao.value %t42, ptr %t47
  call void @xiao_runtime_value_release_strong(ptr %t47)
  store %xiao.value zeroinitializer, ptr %t49
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t49)
  %t48 = load %xiao.value, ptr %t49
  store %xiao.value %t48, ptr %t50
  call void @xiao_runtime_value_release_strong(ptr %t50)
  br label %dynamic.for.advance12
dynamic.for.advance12:
  %t51 = add i64 %t32, 1
  store i64 %t51, ptr %t31
  br label %dynamic.for.cond10
dynamic.for.end13:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %dynamic.for.continue5
dynamic.for.fail4:
  %t52 = call i32 @xiao_runtime_error_class()
  %t53 = icmp eq i32 %t52, 2
  br i1 %t53, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable21
dynamic.error-cleanup.recoverable21:
  br label %dynamic.for.source-cleanup20
dynamic.for.source-cleanup20:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.terminal
dynamic.for.continue5:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t54 = call i32 @xiao_runtime_error_class()
  %t55 = icmp eq i32 %t54, 0
  br i1 %t55, label %abi.error.ok22, label %abi.error.fail23
abi.error.fail23:
  call i32 @xiao_runtime_error_attach_span(i64 752, i64 790)
  br label %xiao.error.terminal
abi.error.ok22:
  store %xiao.value zeroinitializer, ptr %t56
  store %xiao.value zeroinitializer, ptr %t58
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t58, i8 0)
  %t57 = load %xiao.value, ptr %t58
  store %xiao.value %t57, ptr %t56
  br label %dynamic.call.arguments.ready25
dynamic.call.arguments.fail24:
  call void @xiao_runtime_value_release_strong(ptr %t56)
  br label %xiao.error.terminal
dynamic.call.arguments.ready25:
  store %xiao.value zeroinitializer, ptr %t59
  call void @xiao.fn.6a2d1158669d544c(ptr %t59, ptr %t56)
  call void @xiao_runtime_value_release_strong(ptr %t56)
  %t60 = call i32 @xiao_runtime_error_class()
  %t61 = icmp eq i32 %t60, 0
  br i1 %t61, label %dynamic.call.ok26, label %dynamic.call.fail27
dynamic.call.fail27:
  br label %xiao.error.terminal
dynamic.call.ok26:
  %t62 = load %xiao.value, ptr %t59
  %t64 = getelementptr inbounds %xiao.value, ptr %t63, i64 0
  store %xiao.value %t62, ptr %t64
  %t65 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t63, i64 1, i64 127)
  %t66 = icmp eq i32 %t65, 0
  br i1 %t66, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 790, i64 816)
  br label %xiao.error.terminal
abi.ok28:
  store %xiao.value %t62, ptr %t67
  call void @xiao_runtime_value_release_strong(ptr %t67)
  store %xiao.value zeroinitializer, ptr %t69
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t69)
  %t68 = load %xiao.value, ptr %t69
  store %xiao.value %t68, ptr %t70
  call void @xiao_runtime_value_release_strong(ptr %t70)
  store %xiao.value zeroinitializer, ptr %t71
  store %xiao.value zeroinitializer, ptr %t73
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t73, i8 1)
  %t72 = load %xiao.value, ptr %t73
  store %xiao.value %t72, ptr %t71
  br label %dynamic.call.arguments.ready31
dynamic.call.arguments.fail30:
  call void @xiao_runtime_value_release_strong(ptr %t71)
  br label %xiao.error.terminal
dynamic.call.arguments.ready31:
  store %xiao.value zeroinitializer, ptr %t74
  call void @xiao.fn.6a2d1158669d544c(ptr %t74, ptr %t71)
  call void @xiao_runtime_value_release_strong(ptr %t71)
  %t75 = call i32 @xiao_runtime_error_class()
  %t76 = icmp eq i32 %t75, 0
  br i1 %t76, label %dynamic.call.ok32, label %dynamic.call.fail33
dynamic.call.fail33:
  br label %xiao.error.terminal
dynamic.call.ok32:
  %t77 = load %xiao.value, ptr %t74
  %t79 = getelementptr inbounds %xiao.value, ptr %t78, i64 0
  store %xiao.value %t77, ptr %t79
  %t80 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t78, i64 1, i64 127)
  %t81 = icmp eq i32 %t80, 0
  br i1 %t81, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 818, i64 843)
  br label %xiao.error.terminal
abi.ok34:
  store %xiao.value %t77, ptr %t82
  call void @xiao_runtime_value_release_strong(ptr %t82)
  store %xiao.value zeroinitializer, ptr %t84
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t84)
  %t83 = load %xiao.value, ptr %t84
  store %xiao.value %t83, ptr %t85
  call void @xiao_runtime_value_release_strong(ptr %t85)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t86 = call i32 @xiao_runtime_error_class()
  %t87 = icmp eq i32 %t86, 0
  br i1 %t87, label %abi.ok36, label %abi.status.fail37
abi.status.fail37:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.error.terminal
abi.ok36:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t88 = call i32 @xiao_runtime_error_class()
  %t89 = icmp eq i32 %t88, 2
  br i1 %t89, label %xiao.error.report38, label %xiao.error.unmatched39
xiao.error.unmatched39:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.report38
xiao.error.report38:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t90 = call i32 @xiao_runtime_error_exit_code()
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
  %t5 = alloca %xiao.value
  %t13 = alloca %xiao.value
  %t14 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t23 = alloca %xiao.bytes
  %t24 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t32 = alloca %xiao.value
  %t33 = alloca %xiao.value
  %t34 = alloca %xiao.value
  %t42 = alloca %xiao.value
  %t43 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t52 = alloca %xiao.bytes
  %t53 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t55 = alloca %xiao.value
  %t59 = alloca %xiao.value
  %t60 = alloca %xiao.value
  %t61 = alloca %xiao.value
  %t62 = alloca %xiao.value
  %t63 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t72 = alloca %xiao.value
  %t77 = alloca %xiao.value
  %t81 = alloca %xiao.bytes
  %t82 = alloca %xiao.value
  %t83 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t88 = alloca %xiao.value
  %t89 = alloca %xiao.value
  %t90 = alloca %xiao.value
  %t91 = alloca %xiao.value
  %t92 = alloca %xiao.value
  %t100 = alloca %xiao.value
  %t101 = alloca %xiao.value
  %t106 = alloca %xiao.value
  %t110 = alloca %xiao.bytes
  %t111 = alloca %xiao.value
  %t112 = alloca %xiao.value
  %t113 = alloca %xiao.value
  %t117 = alloca %xiao.value
  %t118 = alloca %xiao.value
  %t119 = alloca %xiao.value
  %t120 = alloca %xiao.value
  %t121 = alloca %xiao.value
  %t129 = alloca %xiao.value
  %t130 = alloca %xiao.value
  %t135 = alloca %xiao.value
  %t139 = alloca %xiao.bytes
  %t140 = alloca %xiao.value
  %t141 = alloca %xiao.value
  %t142 = alloca %xiao.value
  %t146 = alloca %xiao.value
  %t147 = alloca %xiao.value
  %t148 = alloca %xiao.value
  %t149 = alloca %xiao.value
  %t150 = alloca %xiao.value
  %t158 = alloca %xiao.value
  %t159 = alloca %xiao.value
  %t164 = alloca %xiao.value
  %t168 = alloca %xiao.bytes
  %t169 = alloca %xiao.value
  %t170 = alloca %xiao.value
  %t171 = alloca %xiao.value
  %t175 = alloca %xiao.value
  %t176 = alloca %xiao.value
  %t177 = alloca %xiao.value
  %t178 = alloca %xiao.value
  %t179 = alloca %xiao.value
  %t187 = alloca %xiao.value
  %t188 = alloca %xiao.value
  %t193 = alloca %xiao.value
  %t197 = alloca %xiao.bytes
  %t198 = alloca %xiao.value
  %t199 = alloca %xiao.value
  %t200 = alloca %xiao.value
  %t204 = alloca %xiao.value
  %t205 = alloca %xiao.value
  %t206 = alloca %xiao.value
  %t207 = alloca %xiao.value
  %t208 = alloca %xiao.value
  %t216 = alloca %xiao.value
  %t217 = alloca %xiao.value
  %t222 = alloca %xiao.value
  %t226 = alloca %xiao.bytes
  %t227 = alloca %xiao.value
  %t228 = alloca %xiao.value
  %t229 = alloca %xiao.value
  %t233 = alloca %xiao.value
  %t234 = alloca %xiao.value
  %t235 = alloca %xiao.value
  %t236 = alloca %xiao.value
  %t237 = alloca %xiao.value
  %t245 = alloca %xiao.value
  %t246 = alloca %xiao.value
  %t251 = alloca %xiao.value
  %t255 = alloca %xiao.bytes
  %t256 = alloca %xiao.value
  %t257 = alloca %xiao.value
  %t258 = alloca %xiao.value
  %t262 = alloca %xiao.value
  %t263 = alloca %xiao.value
  %t264 = alloca %xiao.value
  %t265 = alloca %xiao.value
  %t266 = alloca %xiao.value
  %t274 = alloca %xiao.value
  %t275 = alloca %xiao.value
  %t280 = alloca %xiao.value
  %t284 = alloca %xiao.bytes
  %t285 = alloca %xiao.value
  %t286 = alloca %xiao.value
  %t287 = alloca %xiao.value
  %t291 = alloca %xiao.value
  %t292 = alloca %xiao.value
  %t293 = alloca %xiao.value
  %t294 = alloca %xiao.value
  %t295 = alloca %xiao.value
  %t303 = alloca %xiao.value
  %t304 = alloca %xiao.value
  %t309 = alloca %xiao.value
  %t313 = alloca %xiao.bytes
  %t314 = alloca %xiao.value
  %t315 = alloca %xiao.value
  %t316 = alloca %xiao.value
  %t320 = alloca %xiao.value
  %t321 = alloca %xiao.value
  %t322 = alloca %xiao.value
  %t323 = alloca %xiao.value
  %t324 = alloca %xiao.value
  %t332 = alloca %xiao.value
  %t333 = alloca %xiao.value
  %t338 = alloca %xiao.value
  %t342 = alloca %xiao.bytes
  %t343 = alloca %xiao.value
  %t344 = alloca %xiao.value
  %t345 = alloca %xiao.value
  %t349 = alloca %xiao.value
  %t350 = alloca %xiao.value
  %t351 = alloca %xiao.value
  %t352 = alloca %xiao.value
  %t353 = alloca %xiao.value
  %t361 = alloca %xiao.value
  %t362 = alloca %xiao.value
  %t367 = alloca %xiao.value
  %t371 = alloca %xiao.bytes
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
  %t396 = alloca %xiao.value
  %t400 = alloca %xiao.bytes
  %t401 = alloca %xiao.value
  %t402 = alloca %xiao.value
  %t403 = alloca %xiao.value
  %t407 = alloca %xiao.value
  %t408 = alloca %xiao.value
  %t409 = alloca %xiao.value
  %t410 = alloca %xiao.value
  %t411 = alloca %xiao.value
  %t419 = alloca %xiao.value
  %t420 = alloca %xiao.value
  %t425 = alloca %xiao.value
  %t429 = alloca %xiao.bytes
  %t430 = alloca %xiao.value
  %t431 = alloca %xiao.value
  %t432 = alloca %xiao.value
  %t436 = alloca %xiao.value
  %t437 = alloca %xiao.value
  %t438 = alloca %xiao.value
  %t439 = alloca %xiao.value
  %t440 = alloca %xiao.value
  %t448 = alloca %xiao.value
  %t449 = alloca %xiao.value
  %t454 = alloca %xiao.value
  %t458 = alloca %xiao.bytes
  %t459 = alloca %xiao.value
  %t460 = alloca %xiao.value
  %t461 = alloca %xiao.value
  %t465 = alloca %xiao.value
  %t466 = alloca %xiao.value
  %t467 = alloca %xiao.value
  %t468 = alloca %xiao.value
  %t469 = alloca %xiao.value
  %t488 = alloca %xiao.bytes
  %t492 = alloca %xiao.bytes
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
  store %xiao.value zeroinitializer, ptr %t4
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t4, i64 0)
  %t3 = load %xiao.value, ptr %t4
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t3, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t5
  %t6 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t5)
  %t7 = icmp eq i32 %t6, 0
  br i1 %t7, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok2:
  %t8 = load %xiao.value, ptr %t5
  %t9 = extractvalue %xiao.value %t8, 0
  %t10 = icmp eq i32 %t9, 1
  br i1 %t10, label %dynamic.bool.ok4, label %xiao.fn.error
dynamic.bool.ok4:
  %t11 = extractvalue %xiao.value %t8, 1
  %t12 = trunc i64 %t11 to i1
  store %xiao.value %t8, ptr %t13
  call void @xiao_runtime_value_release_strong(ptr %t13)
  br i1 %t12, label %dynamic.if.then5, label %dynamic.if.next6
dynamic.if.then5:
  store %xiao.value zeroinitializer, ptr %t14
  %t15 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t14)
  %t16 = icmp eq i32 %t15, 0
  br i1 %t16, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok8:
  %t17 = load %xiao.value, ptr %t14
  store %xiao.value zeroinitializer, ptr %t19
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t19, i64 1)
  %t18 = load %xiao.value, ptr %t19
  %t20 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t21 = insertvalue %xiao.bytes zeroinitializer, ptr %t20, 0
  %t22 = insertvalue %xiao.bytes %t21, i64 3, 1
  store %xiao.bytes %t22, ptr %t23
  store %xiao.value %t17, ptr %t24
  store %xiao.value %t18, ptr %t25
  store %xiao.value zeroinitializer, ptr %t26
  %t27 = call i32 @xiao_runtime_value_binary(ptr %t23, ptr %t24, ptr %t25, ptr %t26)
  %t28 = icmp eq i32 %t27, 0
  br i1 %t28, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 82, i64 92)
  br label %dynamic.binary.fail11
abi.ok13:
  %t29 = load %xiao.value, ptr %t26
  store %xiao.value %t17, ptr %t30
  call void @xiao_runtime_value_release_strong(ptr %t30)
  store %xiao.value %t18, ptr %t31
  call void @xiao_runtime_value_release_strong(ptr %t31)
  br label %dynamic.binary.continue12
dynamic.binary.fail11:
  store %xiao.value %t18, ptr %t32
  call void @xiao_runtime_value_release_strong(ptr %t32)
  br label %dynamic.binary.left.fail10
dynamic.binary.left.fail10:
  store %xiao.value %t17, ptr %t33
  call void @xiao_runtime_value_release_strong(ptr %t33)
  br label %xiao.fn.error
dynamic.binary.continue12:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t29, ptr %slot0
  br label %dynamic.if.merge7
dynamic.if.next6:
  br label %dynamic.if.merge7
dynamic.if.merge7:
  store %xiao.value zeroinitializer, ptr %t34
  %t35 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t34)
  %t36 = icmp eq i32 %t35, 0
  br i1 %t36, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok15:
  %t37 = load %xiao.value, ptr %t34
  %t38 = extractvalue %xiao.value %t37, 0
  %t39 = icmp eq i32 %t38, 1
  br i1 %t39, label %dynamic.bool.ok17, label %xiao.fn.error
dynamic.bool.ok17:
  %t40 = extractvalue %xiao.value %t37, 1
  %t41 = trunc i64 %t40 to i1
  store %xiao.value %t37, ptr %t42
  call void @xiao_runtime_value_release_strong(ptr %t42)
  br i1 %t41, label %dynamic.if.then18, label %dynamic.if.next19
dynamic.if.then18:
  store %xiao.value zeroinitializer, ptr %t43
  %t44 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t43)
  %t45 = icmp eq i32 %t44, 0
  br i1 %t45, label %abi.ok21, label %abi.status.fail22
abi.status.fail22:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok21:
  %t46 = load %xiao.value, ptr %t43
  store %xiao.value zeroinitializer, ptr %t48
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t48, i64 2)
  %t47 = load %xiao.value, ptr %t48
  %t49 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t50 = insertvalue %xiao.bytes zeroinitializer, ptr %t49, 0
  %t51 = insertvalue %xiao.bytes %t50, i64 3, 1
  store %xiao.bytes %t51, ptr %t52
  store %xiao.value %t46, ptr %t53
  store %xiao.value %t47, ptr %t54
  store %xiao.value zeroinitializer, ptr %t55
  %t56 = call i32 @xiao_runtime_value_binary(ptr %t52, ptr %t53, ptr %t54, ptr %t55)
  %t57 = icmp eq i32 %t56, 0
  br i1 %t57, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 124, i64 134)
  br label %dynamic.binary.fail24
abi.ok26:
  %t58 = load %xiao.value, ptr %t55
  store %xiao.value %t46, ptr %t59
  call void @xiao_runtime_value_release_strong(ptr %t59)
  store %xiao.value %t47, ptr %t60
  call void @xiao_runtime_value_release_strong(ptr %t60)
  br label %dynamic.binary.continue25
dynamic.binary.fail24:
  store %xiao.value %t47, ptr %t61
  call void @xiao_runtime_value_release_strong(ptr %t61)
  br label %dynamic.binary.left.fail23
dynamic.binary.left.fail23:
  store %xiao.value %t46, ptr %t62
  call void @xiao_runtime_value_release_strong(ptr %t62)
  br label %xiao.fn.error
dynamic.binary.continue25:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t58, ptr %slot0
  br label %dynamic.if.merge20
dynamic.if.next19:
  br label %dynamic.if.merge20
dynamic.if.merge20:
  store %xiao.value zeroinitializer, ptr %t63
  %t64 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t63)
  %t65 = icmp eq i32 %t64, 0
  br i1 %t65, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok28:
  %t66 = load %xiao.value, ptr %t63
  %t67 = extractvalue %xiao.value %t66, 0
  %t68 = icmp eq i32 %t67, 1
  br i1 %t68, label %dynamic.bool.ok30, label %xiao.fn.error
dynamic.bool.ok30:
  %t69 = extractvalue %xiao.value %t66, 1
  %t70 = trunc i64 %t69 to i1
  store %xiao.value %t66, ptr %t71
  call void @xiao_runtime_value_release_strong(ptr %t71)
  br i1 %t70, label %dynamic.if.then31, label %dynamic.if.next32
dynamic.if.then31:
  store %xiao.value zeroinitializer, ptr %t72
  %t73 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t72)
  %t74 = icmp eq i32 %t73, 0
  br i1 %t74, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok34:
  %t75 = load %xiao.value, ptr %t72
  store %xiao.value zeroinitializer, ptr %t77
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t77, i64 3)
  %t76 = load %xiao.value, ptr %t77
  %t78 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t79 = insertvalue %xiao.bytes zeroinitializer, ptr %t78, 0
  %t80 = insertvalue %xiao.bytes %t79, i64 3, 1
  store %xiao.bytes %t80, ptr %t81
  store %xiao.value %t75, ptr %t82
  store %xiao.value %t76, ptr %t83
  store %xiao.value zeroinitializer, ptr %t84
  %t85 = call i32 @xiao_runtime_value_binary(ptr %t81, ptr %t82, ptr %t83, ptr %t84)
  %t86 = icmp eq i32 %t85, 0
  br i1 %t86, label %abi.ok39, label %abi.status.fail40
abi.status.fail40:
  call i32 @xiao_runtime_error_attach_span(i64 166, i64 176)
  br label %dynamic.binary.fail37
abi.ok39:
  %t87 = load %xiao.value, ptr %t84
  store %xiao.value %t75, ptr %t88
  call void @xiao_runtime_value_release_strong(ptr %t88)
  store %xiao.value %t76, ptr %t89
  call void @xiao_runtime_value_release_strong(ptr %t89)
  br label %dynamic.binary.continue38
dynamic.binary.fail37:
  store %xiao.value %t76, ptr %t90
  call void @xiao_runtime_value_release_strong(ptr %t90)
  br label %dynamic.binary.left.fail36
dynamic.binary.left.fail36:
  store %xiao.value %t75, ptr %t91
  call void @xiao_runtime_value_release_strong(ptr %t91)
  br label %xiao.fn.error
dynamic.binary.continue38:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t87, ptr %slot0
  br label %dynamic.if.merge33
dynamic.if.next32:
  br label %dynamic.if.merge33
dynamic.if.merge33:
  store %xiao.value zeroinitializer, ptr %t92
  %t93 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t92)
  %t94 = icmp eq i32 %t93, 0
  br i1 %t94, label %abi.ok41, label %abi.status.fail42
abi.status.fail42:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok41:
  %t95 = load %xiao.value, ptr %t92
  %t96 = extractvalue %xiao.value %t95, 0
  %t97 = icmp eq i32 %t96, 1
  br i1 %t97, label %dynamic.bool.ok43, label %xiao.fn.error
dynamic.bool.ok43:
  %t98 = extractvalue %xiao.value %t95, 1
  %t99 = trunc i64 %t98 to i1
  store %xiao.value %t95, ptr %t100
  call void @xiao_runtime_value_release_strong(ptr %t100)
  br i1 %t99, label %dynamic.if.then44, label %dynamic.if.next45
dynamic.if.then44:
  store %xiao.value zeroinitializer, ptr %t101
  %t102 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t101)
  %t103 = icmp eq i32 %t102, 0
  br i1 %t103, label %abi.ok47, label %abi.status.fail48
abi.status.fail48:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok47:
  %t104 = load %xiao.value, ptr %t101
  store %xiao.value zeroinitializer, ptr %t106
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t106, i64 4)
  %t105 = load %xiao.value, ptr %t106
  %t107 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t108 = insertvalue %xiao.bytes zeroinitializer, ptr %t107, 0
  %t109 = insertvalue %xiao.bytes %t108, i64 3, 1
  store %xiao.bytes %t109, ptr %t110
  store %xiao.value %t104, ptr %t111
  store %xiao.value %t105, ptr %t112
  store %xiao.value zeroinitializer, ptr %t113
  %t114 = call i32 @xiao_runtime_value_binary(ptr %t110, ptr %t111, ptr %t112, ptr %t113)
  %t115 = icmp eq i32 %t114, 0
  br i1 %t115, label %abi.ok52, label %abi.status.fail53
abi.status.fail53:
  call i32 @xiao_runtime_error_attach_span(i64 208, i64 218)
  br label %dynamic.binary.fail50
abi.ok52:
  %t116 = load %xiao.value, ptr %t113
  store %xiao.value %t104, ptr %t117
  call void @xiao_runtime_value_release_strong(ptr %t117)
  store %xiao.value %t105, ptr %t118
  call void @xiao_runtime_value_release_strong(ptr %t118)
  br label %dynamic.binary.continue51
dynamic.binary.fail50:
  store %xiao.value %t105, ptr %t119
  call void @xiao_runtime_value_release_strong(ptr %t119)
  br label %dynamic.binary.left.fail49
dynamic.binary.left.fail49:
  store %xiao.value %t104, ptr %t120
  call void @xiao_runtime_value_release_strong(ptr %t120)
  br label %xiao.fn.error
dynamic.binary.continue51:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t116, ptr %slot0
  br label %dynamic.if.merge46
dynamic.if.next45:
  br label %dynamic.if.merge46
dynamic.if.merge46:
  store %xiao.value zeroinitializer, ptr %t121
  %t122 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t121)
  %t123 = icmp eq i32 %t122, 0
  br i1 %t123, label %abi.ok54, label %abi.status.fail55
abi.status.fail55:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok54:
  %t124 = load %xiao.value, ptr %t121
  %t125 = extractvalue %xiao.value %t124, 0
  %t126 = icmp eq i32 %t125, 1
  br i1 %t126, label %dynamic.bool.ok56, label %xiao.fn.error
dynamic.bool.ok56:
  %t127 = extractvalue %xiao.value %t124, 1
  %t128 = trunc i64 %t127 to i1
  store %xiao.value %t124, ptr %t129
  call void @xiao_runtime_value_release_strong(ptr %t129)
  br i1 %t128, label %dynamic.if.then57, label %dynamic.if.next58
dynamic.if.then57:
  store %xiao.value zeroinitializer, ptr %t130
  %t131 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t130)
  %t132 = icmp eq i32 %t131, 0
  br i1 %t132, label %abi.ok60, label %abi.status.fail61
abi.status.fail61:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok60:
  %t133 = load %xiao.value, ptr %t130
  store %xiao.value zeroinitializer, ptr %t135
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t135, i64 5)
  %t134 = load %xiao.value, ptr %t135
  %t136 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t137 = insertvalue %xiao.bytes zeroinitializer, ptr %t136, 0
  %t138 = insertvalue %xiao.bytes %t137, i64 3, 1
  store %xiao.bytes %t138, ptr %t139
  store %xiao.value %t133, ptr %t140
  store %xiao.value %t134, ptr %t141
  store %xiao.value zeroinitializer, ptr %t142
  %t143 = call i32 @xiao_runtime_value_binary(ptr %t139, ptr %t140, ptr %t141, ptr %t142)
  %t144 = icmp eq i32 %t143, 0
  br i1 %t144, label %abi.ok65, label %abi.status.fail66
abi.status.fail66:
  call i32 @xiao_runtime_error_attach_span(i64 250, i64 260)
  br label %dynamic.binary.fail63
abi.ok65:
  %t145 = load %xiao.value, ptr %t142
  store %xiao.value %t133, ptr %t146
  call void @xiao_runtime_value_release_strong(ptr %t146)
  store %xiao.value %t134, ptr %t147
  call void @xiao_runtime_value_release_strong(ptr %t147)
  br label %dynamic.binary.continue64
dynamic.binary.fail63:
  store %xiao.value %t134, ptr %t148
  call void @xiao_runtime_value_release_strong(ptr %t148)
  br label %dynamic.binary.left.fail62
dynamic.binary.left.fail62:
  store %xiao.value %t133, ptr %t149
  call void @xiao_runtime_value_release_strong(ptr %t149)
  br label %xiao.fn.error
dynamic.binary.continue64:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t145, ptr %slot0
  br label %dynamic.if.merge59
dynamic.if.next58:
  br label %dynamic.if.merge59
dynamic.if.merge59:
  store %xiao.value zeroinitializer, ptr %t150
  %t151 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t150)
  %t152 = icmp eq i32 %t151, 0
  br i1 %t152, label %abi.ok67, label %abi.status.fail68
abi.status.fail68:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok67:
  %t153 = load %xiao.value, ptr %t150
  %t154 = extractvalue %xiao.value %t153, 0
  %t155 = icmp eq i32 %t154, 1
  br i1 %t155, label %dynamic.bool.ok69, label %xiao.fn.error
dynamic.bool.ok69:
  %t156 = extractvalue %xiao.value %t153, 1
  %t157 = trunc i64 %t156 to i1
  store %xiao.value %t153, ptr %t158
  call void @xiao_runtime_value_release_strong(ptr %t158)
  br i1 %t157, label %dynamic.if.then70, label %dynamic.if.next71
dynamic.if.then70:
  store %xiao.value zeroinitializer, ptr %t159
  %t160 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t159)
  %t161 = icmp eq i32 %t160, 0
  br i1 %t161, label %abi.ok73, label %abi.status.fail74
abi.status.fail74:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok73:
  %t162 = load %xiao.value, ptr %t159
  store %xiao.value zeroinitializer, ptr %t164
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t164, i64 6)
  %t163 = load %xiao.value, ptr %t164
  %t165 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t166 = insertvalue %xiao.bytes zeroinitializer, ptr %t165, 0
  %t167 = insertvalue %xiao.bytes %t166, i64 3, 1
  store %xiao.bytes %t167, ptr %t168
  store %xiao.value %t162, ptr %t169
  store %xiao.value %t163, ptr %t170
  store %xiao.value zeroinitializer, ptr %t171
  %t172 = call i32 @xiao_runtime_value_binary(ptr %t168, ptr %t169, ptr %t170, ptr %t171)
  %t173 = icmp eq i32 %t172, 0
  br i1 %t173, label %abi.ok78, label %abi.status.fail79
abi.status.fail79:
  call i32 @xiao_runtime_error_attach_span(i64 292, i64 302)
  br label %dynamic.binary.fail76
abi.ok78:
  %t174 = load %xiao.value, ptr %t171
  store %xiao.value %t162, ptr %t175
  call void @xiao_runtime_value_release_strong(ptr %t175)
  store %xiao.value %t163, ptr %t176
  call void @xiao_runtime_value_release_strong(ptr %t176)
  br label %dynamic.binary.continue77
dynamic.binary.fail76:
  store %xiao.value %t163, ptr %t177
  call void @xiao_runtime_value_release_strong(ptr %t177)
  br label %dynamic.binary.left.fail75
dynamic.binary.left.fail75:
  store %xiao.value %t162, ptr %t178
  call void @xiao_runtime_value_release_strong(ptr %t178)
  br label %xiao.fn.error
dynamic.binary.continue77:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t174, ptr %slot0
  br label %dynamic.if.merge72
dynamic.if.next71:
  br label %dynamic.if.merge72
dynamic.if.merge72:
  store %xiao.value zeroinitializer, ptr %t179
  %t180 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t179)
  %t181 = icmp eq i32 %t180, 0
  br i1 %t181, label %abi.ok80, label %abi.status.fail81
abi.status.fail81:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok80:
  %t182 = load %xiao.value, ptr %t179
  %t183 = extractvalue %xiao.value %t182, 0
  %t184 = icmp eq i32 %t183, 1
  br i1 %t184, label %dynamic.bool.ok82, label %xiao.fn.error
dynamic.bool.ok82:
  %t185 = extractvalue %xiao.value %t182, 1
  %t186 = trunc i64 %t185 to i1
  store %xiao.value %t182, ptr %t187
  call void @xiao_runtime_value_release_strong(ptr %t187)
  br i1 %t186, label %dynamic.if.then83, label %dynamic.if.next84
dynamic.if.then83:
  store %xiao.value zeroinitializer, ptr %t188
  %t189 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t188)
  %t190 = icmp eq i32 %t189, 0
  br i1 %t190, label %abi.ok86, label %abi.status.fail87
abi.status.fail87:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok86:
  %t191 = load %xiao.value, ptr %t188
  store %xiao.value zeroinitializer, ptr %t193
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t193, i64 7)
  %t192 = load %xiao.value, ptr %t193
  %t194 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes8, i64 0, i64 0
  %t195 = insertvalue %xiao.bytes zeroinitializer, ptr %t194, 0
  %t196 = insertvalue %xiao.bytes %t195, i64 3, 1
  store %xiao.bytes %t196, ptr %t197
  store %xiao.value %t191, ptr %t198
  store %xiao.value %t192, ptr %t199
  store %xiao.value zeroinitializer, ptr %t200
  %t201 = call i32 @xiao_runtime_value_binary(ptr %t197, ptr %t198, ptr %t199, ptr %t200)
  %t202 = icmp eq i32 %t201, 0
  br i1 %t202, label %abi.ok91, label %abi.status.fail92
abi.status.fail92:
  call i32 @xiao_runtime_error_attach_span(i64 334, i64 344)
  br label %dynamic.binary.fail89
abi.ok91:
  %t203 = load %xiao.value, ptr %t200
  store %xiao.value %t191, ptr %t204
  call void @xiao_runtime_value_release_strong(ptr %t204)
  store %xiao.value %t192, ptr %t205
  call void @xiao_runtime_value_release_strong(ptr %t205)
  br label %dynamic.binary.continue90
dynamic.binary.fail89:
  store %xiao.value %t192, ptr %t206
  call void @xiao_runtime_value_release_strong(ptr %t206)
  br label %dynamic.binary.left.fail88
dynamic.binary.left.fail88:
  store %xiao.value %t191, ptr %t207
  call void @xiao_runtime_value_release_strong(ptr %t207)
  br label %xiao.fn.error
dynamic.binary.continue90:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t203, ptr %slot0
  br label %dynamic.if.merge85
dynamic.if.next84:
  br label %dynamic.if.merge85
dynamic.if.merge85:
  store %xiao.value zeroinitializer, ptr %t208
  %t209 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t208)
  %t210 = icmp eq i32 %t209, 0
  br i1 %t210, label %abi.ok93, label %abi.status.fail94
abi.status.fail94:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok93:
  %t211 = load %xiao.value, ptr %t208
  %t212 = extractvalue %xiao.value %t211, 0
  %t213 = icmp eq i32 %t212, 1
  br i1 %t213, label %dynamic.bool.ok95, label %xiao.fn.error
dynamic.bool.ok95:
  %t214 = extractvalue %xiao.value %t211, 1
  %t215 = trunc i64 %t214 to i1
  store %xiao.value %t211, ptr %t216
  call void @xiao_runtime_value_release_strong(ptr %t216)
  br i1 %t215, label %dynamic.if.then96, label %dynamic.if.next97
dynamic.if.then96:
  store %xiao.value zeroinitializer, ptr %t217
  %t218 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t217)
  %t219 = icmp eq i32 %t218, 0
  br i1 %t219, label %abi.ok99, label %abi.status.fail100
abi.status.fail100:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok99:
  %t220 = load %xiao.value, ptr %t217
  store %xiao.value zeroinitializer, ptr %t222
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t222, i64 8)
  %t221 = load %xiao.value, ptr %t222
  %t223 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes9, i64 0, i64 0
  %t224 = insertvalue %xiao.bytes zeroinitializer, ptr %t223, 0
  %t225 = insertvalue %xiao.bytes %t224, i64 3, 1
  store %xiao.bytes %t225, ptr %t226
  store %xiao.value %t220, ptr %t227
  store %xiao.value %t221, ptr %t228
  store %xiao.value zeroinitializer, ptr %t229
  %t230 = call i32 @xiao_runtime_value_binary(ptr %t226, ptr %t227, ptr %t228, ptr %t229)
  %t231 = icmp eq i32 %t230, 0
  br i1 %t231, label %abi.ok104, label %abi.status.fail105
abi.status.fail105:
  call i32 @xiao_runtime_error_attach_span(i64 376, i64 386)
  br label %dynamic.binary.fail102
abi.ok104:
  %t232 = load %xiao.value, ptr %t229
  store %xiao.value %t220, ptr %t233
  call void @xiao_runtime_value_release_strong(ptr %t233)
  store %xiao.value %t221, ptr %t234
  call void @xiao_runtime_value_release_strong(ptr %t234)
  br label %dynamic.binary.continue103
dynamic.binary.fail102:
  store %xiao.value %t221, ptr %t235
  call void @xiao_runtime_value_release_strong(ptr %t235)
  br label %dynamic.binary.left.fail101
dynamic.binary.left.fail101:
  store %xiao.value %t220, ptr %t236
  call void @xiao_runtime_value_release_strong(ptr %t236)
  br label %xiao.fn.error
dynamic.binary.continue103:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t232, ptr %slot0
  br label %dynamic.if.merge98
dynamic.if.next97:
  br label %dynamic.if.merge98
dynamic.if.merge98:
  store %xiao.value zeroinitializer, ptr %t237
  %t238 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t237)
  %t239 = icmp eq i32 %t238, 0
  br i1 %t239, label %abi.ok106, label %abi.status.fail107
abi.status.fail107:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok106:
  %t240 = load %xiao.value, ptr %t237
  %t241 = extractvalue %xiao.value %t240, 0
  %t242 = icmp eq i32 %t241, 1
  br i1 %t242, label %dynamic.bool.ok108, label %xiao.fn.error
dynamic.bool.ok108:
  %t243 = extractvalue %xiao.value %t240, 1
  %t244 = trunc i64 %t243 to i1
  store %xiao.value %t240, ptr %t245
  call void @xiao_runtime_value_release_strong(ptr %t245)
  br i1 %t244, label %dynamic.if.then109, label %dynamic.if.next110
dynamic.if.then109:
  store %xiao.value zeroinitializer, ptr %t246
  %t247 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t246)
  %t248 = icmp eq i32 %t247, 0
  br i1 %t248, label %abi.ok112, label %abi.status.fail113
abi.status.fail113:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok112:
  %t249 = load %xiao.value, ptr %t246
  store %xiao.value zeroinitializer, ptr %t251
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t251, i64 9)
  %t250 = load %xiao.value, ptr %t251
  %t252 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes10, i64 0, i64 0
  %t253 = insertvalue %xiao.bytes zeroinitializer, ptr %t252, 0
  %t254 = insertvalue %xiao.bytes %t253, i64 3, 1
  store %xiao.bytes %t254, ptr %t255
  store %xiao.value %t249, ptr %t256
  store %xiao.value %t250, ptr %t257
  store %xiao.value zeroinitializer, ptr %t258
  %t259 = call i32 @xiao_runtime_value_binary(ptr %t255, ptr %t256, ptr %t257, ptr %t258)
  %t260 = icmp eq i32 %t259, 0
  br i1 %t260, label %abi.ok117, label %abi.status.fail118
abi.status.fail118:
  call i32 @xiao_runtime_error_attach_span(i64 418, i64 428)
  br label %dynamic.binary.fail115
abi.ok117:
  %t261 = load %xiao.value, ptr %t258
  store %xiao.value %t249, ptr %t262
  call void @xiao_runtime_value_release_strong(ptr %t262)
  store %xiao.value %t250, ptr %t263
  call void @xiao_runtime_value_release_strong(ptr %t263)
  br label %dynamic.binary.continue116
dynamic.binary.fail115:
  store %xiao.value %t250, ptr %t264
  call void @xiao_runtime_value_release_strong(ptr %t264)
  br label %dynamic.binary.left.fail114
dynamic.binary.left.fail114:
  store %xiao.value %t249, ptr %t265
  call void @xiao_runtime_value_release_strong(ptr %t265)
  br label %xiao.fn.error
dynamic.binary.continue116:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t261, ptr %slot0
  br label %dynamic.if.merge111
dynamic.if.next110:
  br label %dynamic.if.merge111
dynamic.if.merge111:
  store %xiao.value zeroinitializer, ptr %t266
  %t267 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t266)
  %t268 = icmp eq i32 %t267, 0
  br i1 %t268, label %abi.ok119, label %abi.status.fail120
abi.status.fail120:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok119:
  %t269 = load %xiao.value, ptr %t266
  %t270 = extractvalue %xiao.value %t269, 0
  %t271 = icmp eq i32 %t270, 1
  br i1 %t271, label %dynamic.bool.ok121, label %xiao.fn.error
dynamic.bool.ok121:
  %t272 = extractvalue %xiao.value %t269, 1
  %t273 = trunc i64 %t272 to i1
  store %xiao.value %t269, ptr %t274
  call void @xiao_runtime_value_release_strong(ptr %t274)
  br i1 %t273, label %dynamic.if.then122, label %dynamic.if.next123
dynamic.if.then122:
  store %xiao.value zeroinitializer, ptr %t275
  %t276 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t275)
  %t277 = icmp eq i32 %t276, 0
  br i1 %t277, label %abi.ok125, label %abi.status.fail126
abi.status.fail126:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok125:
  %t278 = load %xiao.value, ptr %t275
  store %xiao.value zeroinitializer, ptr %t280
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t280, i64 10)
  %t279 = load %xiao.value, ptr %t280
  %t281 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes11, i64 0, i64 0
  %t282 = insertvalue %xiao.bytes zeroinitializer, ptr %t281, 0
  %t283 = insertvalue %xiao.bytes %t282, i64 3, 1
  store %xiao.bytes %t283, ptr %t284
  store %xiao.value %t278, ptr %t285
  store %xiao.value %t279, ptr %t286
  store %xiao.value zeroinitializer, ptr %t287
  %t288 = call i32 @xiao_runtime_value_binary(ptr %t284, ptr %t285, ptr %t286, ptr %t287)
  %t289 = icmp eq i32 %t288, 0
  br i1 %t289, label %abi.ok130, label %abi.status.fail131
abi.status.fail131:
  call i32 @xiao_runtime_error_attach_span(i64 460, i64 471)
  br label %dynamic.binary.fail128
abi.ok130:
  %t290 = load %xiao.value, ptr %t287
  store %xiao.value %t278, ptr %t291
  call void @xiao_runtime_value_release_strong(ptr %t291)
  store %xiao.value %t279, ptr %t292
  call void @xiao_runtime_value_release_strong(ptr %t292)
  br label %dynamic.binary.continue129
dynamic.binary.fail128:
  store %xiao.value %t279, ptr %t293
  call void @xiao_runtime_value_release_strong(ptr %t293)
  br label %dynamic.binary.left.fail127
dynamic.binary.left.fail127:
  store %xiao.value %t278, ptr %t294
  call void @xiao_runtime_value_release_strong(ptr %t294)
  br label %xiao.fn.error
dynamic.binary.continue129:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t290, ptr %slot0
  br label %dynamic.if.merge124
dynamic.if.next123:
  br label %dynamic.if.merge124
dynamic.if.merge124:
  store %xiao.value zeroinitializer, ptr %t295
  %t296 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t295)
  %t297 = icmp eq i32 %t296, 0
  br i1 %t297, label %abi.ok132, label %abi.status.fail133
abi.status.fail133:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok132:
  %t298 = load %xiao.value, ptr %t295
  %t299 = extractvalue %xiao.value %t298, 0
  %t300 = icmp eq i32 %t299, 1
  br i1 %t300, label %dynamic.bool.ok134, label %xiao.fn.error
dynamic.bool.ok134:
  %t301 = extractvalue %xiao.value %t298, 1
  %t302 = trunc i64 %t301 to i1
  store %xiao.value %t298, ptr %t303
  call void @xiao_runtime_value_release_strong(ptr %t303)
  br i1 %t302, label %dynamic.if.then135, label %dynamic.if.next136
dynamic.if.then135:
  store %xiao.value zeroinitializer, ptr %t304
  %t305 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t304)
  %t306 = icmp eq i32 %t305, 0
  br i1 %t306, label %abi.ok138, label %abi.status.fail139
abi.status.fail139:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok138:
  %t307 = load %xiao.value, ptr %t304
  store %xiao.value zeroinitializer, ptr %t309
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t309, i64 11)
  %t308 = load %xiao.value, ptr %t309
  %t310 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes12, i64 0, i64 0
  %t311 = insertvalue %xiao.bytes zeroinitializer, ptr %t310, 0
  %t312 = insertvalue %xiao.bytes %t311, i64 3, 1
  store %xiao.bytes %t312, ptr %t313
  store %xiao.value %t307, ptr %t314
  store %xiao.value %t308, ptr %t315
  store %xiao.value zeroinitializer, ptr %t316
  %t317 = call i32 @xiao_runtime_value_binary(ptr %t313, ptr %t314, ptr %t315, ptr %t316)
  %t318 = icmp eq i32 %t317, 0
  br i1 %t318, label %abi.ok143, label %abi.status.fail144
abi.status.fail144:
  call i32 @xiao_runtime_error_attach_span(i64 503, i64 514)
  br label %dynamic.binary.fail141
abi.ok143:
  %t319 = load %xiao.value, ptr %t316
  store %xiao.value %t307, ptr %t320
  call void @xiao_runtime_value_release_strong(ptr %t320)
  store %xiao.value %t308, ptr %t321
  call void @xiao_runtime_value_release_strong(ptr %t321)
  br label %dynamic.binary.continue142
dynamic.binary.fail141:
  store %xiao.value %t308, ptr %t322
  call void @xiao_runtime_value_release_strong(ptr %t322)
  br label %dynamic.binary.left.fail140
dynamic.binary.left.fail140:
  store %xiao.value %t307, ptr %t323
  call void @xiao_runtime_value_release_strong(ptr %t323)
  br label %xiao.fn.error
dynamic.binary.continue142:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t319, ptr %slot0
  br label %dynamic.if.merge137
dynamic.if.next136:
  br label %dynamic.if.merge137
dynamic.if.merge137:
  store %xiao.value zeroinitializer, ptr %t324
  %t325 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t324)
  %t326 = icmp eq i32 %t325, 0
  br i1 %t326, label %abi.ok145, label %abi.status.fail146
abi.status.fail146:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok145:
  %t327 = load %xiao.value, ptr %t324
  %t328 = extractvalue %xiao.value %t327, 0
  %t329 = icmp eq i32 %t328, 1
  br i1 %t329, label %dynamic.bool.ok147, label %xiao.fn.error
dynamic.bool.ok147:
  %t330 = extractvalue %xiao.value %t327, 1
  %t331 = trunc i64 %t330 to i1
  store %xiao.value %t327, ptr %t332
  call void @xiao_runtime_value_release_strong(ptr %t332)
  br i1 %t331, label %dynamic.if.then148, label %dynamic.if.next149
dynamic.if.then148:
  store %xiao.value zeroinitializer, ptr %t333
  %t334 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t333)
  %t335 = icmp eq i32 %t334, 0
  br i1 %t335, label %abi.ok151, label %abi.status.fail152
abi.status.fail152:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok151:
  %t336 = load %xiao.value, ptr %t333
  store %xiao.value zeroinitializer, ptr %t338
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t338, i64 12)
  %t337 = load %xiao.value, ptr %t338
  %t339 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes13, i64 0, i64 0
  %t340 = insertvalue %xiao.bytes zeroinitializer, ptr %t339, 0
  %t341 = insertvalue %xiao.bytes %t340, i64 3, 1
  store %xiao.bytes %t341, ptr %t342
  store %xiao.value %t336, ptr %t343
  store %xiao.value %t337, ptr %t344
  store %xiao.value zeroinitializer, ptr %t345
  %t346 = call i32 @xiao_runtime_value_binary(ptr %t342, ptr %t343, ptr %t344, ptr %t345)
  %t347 = icmp eq i32 %t346, 0
  br i1 %t347, label %abi.ok156, label %abi.status.fail157
abi.status.fail157:
  call i32 @xiao_runtime_error_attach_span(i64 546, i64 557)
  br label %dynamic.binary.fail154
abi.ok156:
  %t348 = load %xiao.value, ptr %t345
  store %xiao.value %t336, ptr %t349
  call void @xiao_runtime_value_release_strong(ptr %t349)
  store %xiao.value %t337, ptr %t350
  call void @xiao_runtime_value_release_strong(ptr %t350)
  br label %dynamic.binary.continue155
dynamic.binary.fail154:
  store %xiao.value %t337, ptr %t351
  call void @xiao_runtime_value_release_strong(ptr %t351)
  br label %dynamic.binary.left.fail153
dynamic.binary.left.fail153:
  store %xiao.value %t336, ptr %t352
  call void @xiao_runtime_value_release_strong(ptr %t352)
  br label %xiao.fn.error
dynamic.binary.continue155:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t348, ptr %slot0
  br label %dynamic.if.merge150
dynamic.if.next149:
  br label %dynamic.if.merge150
dynamic.if.merge150:
  store %xiao.value zeroinitializer, ptr %t353
  %t354 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t353)
  %t355 = icmp eq i32 %t354, 0
  br i1 %t355, label %abi.ok158, label %abi.status.fail159
abi.status.fail159:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok158:
  %t356 = load %xiao.value, ptr %t353
  %t357 = extractvalue %xiao.value %t356, 0
  %t358 = icmp eq i32 %t357, 1
  br i1 %t358, label %dynamic.bool.ok160, label %xiao.fn.error
dynamic.bool.ok160:
  %t359 = extractvalue %xiao.value %t356, 1
  %t360 = trunc i64 %t359 to i1
  store %xiao.value %t356, ptr %t361
  call void @xiao_runtime_value_release_strong(ptr %t361)
  br i1 %t360, label %dynamic.if.then161, label %dynamic.if.next162
dynamic.if.then161:
  store %xiao.value zeroinitializer, ptr %t362
  %t363 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t362)
  %t364 = icmp eq i32 %t363, 0
  br i1 %t364, label %abi.ok164, label %abi.status.fail165
abi.status.fail165:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok164:
  %t365 = load %xiao.value, ptr %t362
  store %xiao.value zeroinitializer, ptr %t367
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t367, i64 13)
  %t366 = load %xiao.value, ptr %t367
  %t368 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes14, i64 0, i64 0
  %t369 = insertvalue %xiao.bytes zeroinitializer, ptr %t368, 0
  %t370 = insertvalue %xiao.bytes %t369, i64 3, 1
  store %xiao.bytes %t370, ptr %t371
  store %xiao.value %t365, ptr %t372
  store %xiao.value %t366, ptr %t373
  store %xiao.value zeroinitializer, ptr %t374
  %t375 = call i32 @xiao_runtime_value_binary(ptr %t371, ptr %t372, ptr %t373, ptr %t374)
  %t376 = icmp eq i32 %t375, 0
  br i1 %t376, label %abi.ok169, label %abi.status.fail170
abi.status.fail170:
  call i32 @xiao_runtime_error_attach_span(i64 589, i64 600)
  br label %dynamic.binary.fail167
abi.ok169:
  %t377 = load %xiao.value, ptr %t374
  store %xiao.value %t365, ptr %t378
  call void @xiao_runtime_value_release_strong(ptr %t378)
  store %xiao.value %t366, ptr %t379
  call void @xiao_runtime_value_release_strong(ptr %t379)
  br label %dynamic.binary.continue168
dynamic.binary.fail167:
  store %xiao.value %t366, ptr %t380
  call void @xiao_runtime_value_release_strong(ptr %t380)
  br label %dynamic.binary.left.fail166
dynamic.binary.left.fail166:
  store %xiao.value %t365, ptr %t381
  call void @xiao_runtime_value_release_strong(ptr %t381)
  br label %xiao.fn.error
dynamic.binary.continue168:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t377, ptr %slot0
  br label %dynamic.if.merge163
dynamic.if.next162:
  br label %dynamic.if.merge163
dynamic.if.merge163:
  store %xiao.value zeroinitializer, ptr %t382
  %t383 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t382)
  %t384 = icmp eq i32 %t383, 0
  br i1 %t384, label %abi.ok171, label %abi.status.fail172
abi.status.fail172:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok171:
  %t385 = load %xiao.value, ptr %t382
  %t386 = extractvalue %xiao.value %t385, 0
  %t387 = icmp eq i32 %t386, 1
  br i1 %t387, label %dynamic.bool.ok173, label %xiao.fn.error
dynamic.bool.ok173:
  %t388 = extractvalue %xiao.value %t385, 1
  %t389 = trunc i64 %t388 to i1
  store %xiao.value %t385, ptr %t390
  call void @xiao_runtime_value_release_strong(ptr %t390)
  br i1 %t389, label %dynamic.if.then174, label %dynamic.if.next175
dynamic.if.then174:
  store %xiao.value zeroinitializer, ptr %t391
  %t392 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t391)
  %t393 = icmp eq i32 %t392, 0
  br i1 %t393, label %abi.ok177, label %abi.status.fail178
abi.status.fail178:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok177:
  %t394 = load %xiao.value, ptr %t391
  store %xiao.value zeroinitializer, ptr %t396
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t396, i64 14)
  %t395 = load %xiao.value, ptr %t396
  %t397 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes15, i64 0, i64 0
  %t398 = insertvalue %xiao.bytes zeroinitializer, ptr %t397, 0
  %t399 = insertvalue %xiao.bytes %t398, i64 3, 1
  store %xiao.bytes %t399, ptr %t400
  store %xiao.value %t394, ptr %t401
  store %xiao.value %t395, ptr %t402
  store %xiao.value zeroinitializer, ptr %t403
  %t404 = call i32 @xiao_runtime_value_binary(ptr %t400, ptr %t401, ptr %t402, ptr %t403)
  %t405 = icmp eq i32 %t404, 0
  br i1 %t405, label %abi.ok182, label %abi.status.fail183
abi.status.fail183:
  call i32 @xiao_runtime_error_attach_span(i64 632, i64 643)
  br label %dynamic.binary.fail180
abi.ok182:
  %t406 = load %xiao.value, ptr %t403
  store %xiao.value %t394, ptr %t407
  call void @xiao_runtime_value_release_strong(ptr %t407)
  store %xiao.value %t395, ptr %t408
  call void @xiao_runtime_value_release_strong(ptr %t408)
  br label %dynamic.binary.continue181
dynamic.binary.fail180:
  store %xiao.value %t395, ptr %t409
  call void @xiao_runtime_value_release_strong(ptr %t409)
  br label %dynamic.binary.left.fail179
dynamic.binary.left.fail179:
  store %xiao.value %t394, ptr %t410
  call void @xiao_runtime_value_release_strong(ptr %t410)
  br label %xiao.fn.error
dynamic.binary.continue181:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t406, ptr %slot0
  br label %dynamic.if.merge176
dynamic.if.next175:
  br label %dynamic.if.merge176
dynamic.if.merge176:
  store %xiao.value zeroinitializer, ptr %t411
  %t412 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t411)
  %t413 = icmp eq i32 %t412, 0
  br i1 %t413, label %abi.ok184, label %abi.status.fail185
abi.status.fail185:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok184:
  %t414 = load %xiao.value, ptr %t411
  %t415 = extractvalue %xiao.value %t414, 0
  %t416 = icmp eq i32 %t415, 1
  br i1 %t416, label %dynamic.bool.ok186, label %xiao.fn.error
dynamic.bool.ok186:
  %t417 = extractvalue %xiao.value %t414, 1
  %t418 = trunc i64 %t417 to i1
  store %xiao.value %t414, ptr %t419
  call void @xiao_runtime_value_release_strong(ptr %t419)
  br i1 %t418, label %dynamic.if.then187, label %dynamic.if.next188
dynamic.if.then187:
  store %xiao.value zeroinitializer, ptr %t420
  %t421 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t420)
  %t422 = icmp eq i32 %t421, 0
  br i1 %t422, label %abi.ok190, label %abi.status.fail191
abi.status.fail191:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok190:
  %t423 = load %xiao.value, ptr %t420
  store %xiao.value zeroinitializer, ptr %t425
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t425, i64 15)
  %t424 = load %xiao.value, ptr %t425
  %t426 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes16, i64 0, i64 0
  %t427 = insertvalue %xiao.bytes zeroinitializer, ptr %t426, 0
  %t428 = insertvalue %xiao.bytes %t427, i64 3, 1
  store %xiao.bytes %t428, ptr %t429
  store %xiao.value %t423, ptr %t430
  store %xiao.value %t424, ptr %t431
  store %xiao.value zeroinitializer, ptr %t432
  %t433 = call i32 @xiao_runtime_value_binary(ptr %t429, ptr %t430, ptr %t431, ptr %t432)
  %t434 = icmp eq i32 %t433, 0
  br i1 %t434, label %abi.ok195, label %abi.status.fail196
abi.status.fail196:
  call i32 @xiao_runtime_error_attach_span(i64 675, i64 686)
  br label %dynamic.binary.fail193
abi.ok195:
  %t435 = load %xiao.value, ptr %t432
  store %xiao.value %t423, ptr %t436
  call void @xiao_runtime_value_release_strong(ptr %t436)
  store %xiao.value %t424, ptr %t437
  call void @xiao_runtime_value_release_strong(ptr %t437)
  br label %dynamic.binary.continue194
dynamic.binary.fail193:
  store %xiao.value %t424, ptr %t438
  call void @xiao_runtime_value_release_strong(ptr %t438)
  br label %dynamic.binary.left.fail192
dynamic.binary.left.fail192:
  store %xiao.value %t423, ptr %t439
  call void @xiao_runtime_value_release_strong(ptr %t439)
  br label %xiao.fn.error
dynamic.binary.continue194:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t435, ptr %slot0
  br label %dynamic.if.merge189
dynamic.if.next188:
  br label %dynamic.if.merge189
dynamic.if.merge189:
  store %xiao.value zeroinitializer, ptr %t440
  %t441 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t440)
  %t442 = icmp eq i32 %t441, 0
  br i1 %t442, label %abi.ok197, label %abi.status.fail198
abi.status.fail198:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok197:
  %t443 = load %xiao.value, ptr %t440
  %t444 = extractvalue %xiao.value %t443, 0
  %t445 = icmp eq i32 %t444, 1
  br i1 %t445, label %dynamic.bool.ok199, label %xiao.fn.error
dynamic.bool.ok199:
  %t446 = extractvalue %xiao.value %t443, 1
  %t447 = trunc i64 %t446 to i1
  store %xiao.value %t443, ptr %t448
  call void @xiao_runtime_value_release_strong(ptr %t448)
  br i1 %t447, label %dynamic.if.then200, label %dynamic.if.next201
dynamic.if.then200:
  store %xiao.value zeroinitializer, ptr %t449
  %t450 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t449)
  %t451 = icmp eq i32 %t450, 0
  br i1 %t451, label %abi.ok203, label %abi.status.fail204
abi.status.fail204:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok203:
  %t452 = load %xiao.value, ptr %t449
  store %xiao.value zeroinitializer, ptr %t454
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t454, i64 16)
  %t453 = load %xiao.value, ptr %t454
  %t455 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes17, i64 0, i64 0
  %t456 = insertvalue %xiao.bytes zeroinitializer, ptr %t455, 0
  %t457 = insertvalue %xiao.bytes %t456, i64 3, 1
  store %xiao.bytes %t457, ptr %t458
  store %xiao.value %t452, ptr %t459
  store %xiao.value %t453, ptr %t460
  store %xiao.value zeroinitializer, ptr %t461
  %t462 = call i32 @xiao_runtime_value_binary(ptr %t458, ptr %t459, ptr %t460, ptr %t461)
  %t463 = icmp eq i32 %t462, 0
  br i1 %t463, label %abi.ok208, label %abi.status.fail209
abi.status.fail209:
  call i32 @xiao_runtime_error_attach_span(i64 718, i64 729)
  br label %dynamic.binary.fail206
abi.ok208:
  %t464 = load %xiao.value, ptr %t461
  store %xiao.value %t452, ptr %t465
  call void @xiao_runtime_value_release_strong(ptr %t465)
  store %xiao.value %t453, ptr %t466
  call void @xiao_runtime_value_release_strong(ptr %t466)
  br label %dynamic.binary.continue207
dynamic.binary.fail206:
  store %xiao.value %t453, ptr %t467
  call void @xiao_runtime_value_release_strong(ptr %t467)
  br label %dynamic.binary.left.fail205
dynamic.binary.left.fail205:
  store %xiao.value %t452, ptr %t468
  call void @xiao_runtime_value_release_strong(ptr %t468)
  br label %xiao.fn.error
dynamic.binary.continue207:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t464, ptr %slot0
  br label %dynamic.if.merge202
dynamic.if.next201:
  br label %dynamic.if.merge202
dynamic.if.merge202:
  store %xiao.value zeroinitializer, ptr %t469
  %t470 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t469)
  %t471 = icmp eq i32 %t470, 0
  br i1 %t471, label %abi.ok210, label %abi.status.fail211
abi.status.fail211:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok210:
  %t472 = load %xiao.value, ptr %t469
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t472, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t473 = call i32 @xiao_runtime_error_class()
  %t474 = icmp eq i32 %t473, 0
  br i1 %t474, label %abi.ok212, label %abi.status.fail213
abi.status.fail213:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 752)
  br label %xiao.fn.error
abi.ok212:
  %t475 = load ptr, ptr %xiao.return.source
  %t476 = icmp ne ptr %t475, null
  br i1 %t476, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t477 = load i1, ptr %xiao.return.temporary
  br i1 %t477, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t478 = call i32 @xiao_runtime_value_copy(ptr %t475, ptr %xiao.function.result)
  %t479 = icmp eq i32 %t478, 0
  br i1 %t479, label %abi.ok214, label %abi.status.fail215
abi.status.fail215:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 845)
  br label %xiao.fn.error
abi.ok214:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t480 = load %xiao.value, ptr %t475
  store %xiao.value %t480, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t475
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t481 = call i32 @xiao_runtime_error_class()
  %t482 = icmp eq i32 %t481, 0
  br i1 %t482, label %abi.ok216, label %abi.status.fail217
abi.status.fail217:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 752)
  br label %xiao.fn.error
abi.ok216:
  ret void
xiao.fn.error:
  %t483 = call i32 @xiao_runtime_error_class()
  %t484 = icmp eq i32 %t483, 2
  br i1 %t484, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t485 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes18, i64 0, i64 0
  %t486 = insertvalue %xiao.bytes zeroinitializer, ptr %t485, 0
  %t487 = insertvalue %xiao.bytes %t486, i64 5, 1
  store %xiao.bytes %t487, ptr %t488
  %t489 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes19, i64 0, i64 0
  %t490 = insertvalue %xiao.bytes zeroinitializer, ptr %t489, 0
  %t491 = insertvalue %xiao.bytes %t490, i64 12, 1
  store %xiao.bytes %t491, ptr %t492
  call void @xiao_runtime_error_push_native_frame(ptr %t488, ptr %t492, i64 0, i64 752)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

