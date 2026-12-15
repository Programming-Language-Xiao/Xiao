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

; xiao.source-map statement 0..4442
; xiao.source-map if 38..4442
; xiao.source-map if 55..4416
; xiao.source-map if 76..4384
; xiao.source-map if 101..4344
; xiao.source-map if 130..4296
; xiao.source-map if 163..4240
; xiao.source-map if 200..4176
; xiao.source-map if 241..4104
; xiao.source-map if 286..4024
; xiao.source-map if 335..3936
; xiao.source-map if 388..3840
; xiao.source-map if 445..3736
; xiao.source-map if 506..3624
; xiao.source-map if 571..3504
; xiao.source-map if 640..3376
; xiao.source-map if 713..3240
; xiao.source-map if 790..3096
; xiao.source-map if 871..2944
; xiao.source-map if 956..2784
; xiao.source-map if 1045..2616
; xiao.source-map if 1138..2440
; xiao.source-map if 1235..2256
; xiao.source-map if 1336..2064
; xiao.source-map if 1441..1864
; xiao.source-map return 1550..1558
; xiao.source-map return 1762..1770
; xiao.source-map return 1966..1974
; xiao.source-map return 2162..2170
; xiao.source-map return 2350..2358
; xiao.source-map return 2530..2538
; xiao.source-map return 2702..2710
; xiao.source-map return 2866..2874
; xiao.source-map return 3022..3030
; xiao.source-map return 3170..3178
; xiao.source-map return 3310..3318
; xiao.source-map return 3442..3450
; xiao.source-map return 3566..3574
; xiao.source-map return 3682..3690
; xiao.source-map return 3790..3798
; xiao.source-map return 3890..3898
; xiao.source-map return 3982..3990
; xiao.source-map return 4066..4074
; xiao.source-map return 4142..4150
; xiao.source-map return 4210..4218
; xiao.source-map return 4270..4278
; xiao.source-map return 4322..4330
; xiao.source-map return 4366..4374
; xiao.source-map return 4402..4410
; xiao.source-map return 4430..4438
; xiao.source-map for 4442..4480
; xiao.source-map statement 4465..4478
; xiao.source-map statement 4480..4504
; xiao.source-map statement 4506..4529
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [9 x i8] c"iterable\00"
@.xiao.bytes2 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes3 = private unnamed_addr constant [11 x i8] c"deep_probe\00"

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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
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
  call i32 @xiao_runtime_error_attach_span(i64 4456, i64 4459)
  br label %dynamic.for.fail4
abi.ok6:
  store %xiao.value %t15, ptr %t22
  store i64 0, ptr %t23
  %t24 = call i32 @xiao_runtime_value_iter_len(ptr %t22, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 4456, i64 4459)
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
  call i32 @xiao_runtime_error_attach_span(i64 4446, i64 4452)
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %dynamic.for.fail4
abi.ok16:
  %t38 = load %xiao.value, ptr %t35
  %t40 = getelementptr inbounds %xiao.value, ptr %t39, i64 0
  store %xiao.value %t38, ptr %t40
  %t41 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t39, i64 1, i64 127)
  %t42 = icmp eq i32 %t41, 0
  br i1 %t42, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 4465, i64 4478)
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
  call i32 @xiao_runtime_error_attach_span(i64 4442, i64 4480)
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
  call void @xiao.fn.5887be1144adb56e(ptr %t53, ptr %t51)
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
  call i32 @xiao_runtime_error_attach_span(i64 4480, i64 4504)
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
  call void @xiao.fn.5887be1144adb56e(ptr %t66, ptr %t64)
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
  call i32 @xiao_runtime_error_attach_span(i64 4506, i64 4529)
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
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

define void @xiao.fn.5887be1144adb56e(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.site1 = alloca %xiao.value
  %xiao.return.site2 = alloca %xiao.value
  %xiao.return.site3 = alloca %xiao.value
  %xiao.return.site4 = alloca %xiao.value
  %xiao.return.site5 = alloca %xiao.value
  %xiao.return.site6 = alloca %xiao.value
  %xiao.return.site7 = alloca %xiao.value
  %xiao.return.site8 = alloca %xiao.value
  %xiao.return.site9 = alloca %xiao.value
  %xiao.return.site10 = alloca %xiao.value
  %xiao.return.site11 = alloca %xiao.value
  %xiao.return.site12 = alloca %xiao.value
  %xiao.return.site13 = alloca %xiao.value
  %xiao.return.site14 = alloca %xiao.value
  %xiao.return.site15 = alloca %xiao.value
  %xiao.return.site16 = alloca %xiao.value
  %xiao.return.site17 = alloca %xiao.value
  %xiao.return.site18 = alloca %xiao.value
  %xiao.return.site19 = alloca %xiao.value
  %xiao.return.site20 = alloca %xiao.value
  %xiao.return.site21 = alloca %xiao.value
  %xiao.return.site22 = alloca %xiao.value
  %xiao.return.site23 = alloca %xiao.value
  %xiao.return.site24 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.value
  %t11 = alloca %xiao.value
  %t12 = alloca %xiao.value
  %t20 = alloca %xiao.value
  %t21 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t30 = alloca %xiao.value
  %t38 = alloca %xiao.value
  %t39 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t57 = alloca %xiao.value
  %t65 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t74 = alloca %xiao.value
  %t75 = alloca %xiao.value
  %t83 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t92 = alloca %xiao.value
  %t93 = alloca %xiao.value
  %t101 = alloca %xiao.value
  %t102 = alloca %xiao.value
  %t110 = alloca %xiao.value
  %t111 = alloca %xiao.value
  %t119 = alloca %xiao.value
  %t120 = alloca %xiao.value
  %t128 = alloca %xiao.value
  %t129 = alloca %xiao.value
  %t137 = alloca %xiao.value
  %t138 = alloca %xiao.value
  %t146 = alloca %xiao.value
  %t147 = alloca %xiao.value
  %t155 = alloca %xiao.value
  %t156 = alloca %xiao.value
  %t164 = alloca %xiao.value
  %t165 = alloca %xiao.value
  %t173 = alloca %xiao.value
  %t174 = alloca %xiao.value
  %t182 = alloca %xiao.value
  %t183 = alloca %xiao.value
  %t191 = alloca %xiao.value
  %t192 = alloca %xiao.value
  %t200 = alloca %xiao.value
  %t201 = alloca %xiao.value
  %t209 = alloca %xiao.value
  %t210 = alloca %xiao.value
  %t218 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store %xiao.value zeroinitializer, ptr %xiao.return.site1
  store %xiao.value zeroinitializer, ptr %xiao.return.site2
  store %xiao.value zeroinitializer, ptr %xiao.return.site3
  store %xiao.value zeroinitializer, ptr %xiao.return.site4
  store %xiao.value zeroinitializer, ptr %xiao.return.site5
  store %xiao.value zeroinitializer, ptr %xiao.return.site6
  store %xiao.value zeroinitializer, ptr %xiao.return.site7
  store %xiao.value zeroinitializer, ptr %xiao.return.site8
  store %xiao.value zeroinitializer, ptr %xiao.return.site9
  store %xiao.value zeroinitializer, ptr %xiao.return.site10
  store %xiao.value zeroinitializer, ptr %xiao.return.site11
  store %xiao.value zeroinitializer, ptr %xiao.return.site12
  store %xiao.value zeroinitializer, ptr %xiao.return.site13
  store %xiao.value zeroinitializer, ptr %xiao.return.site14
  store %xiao.value zeroinitializer, ptr %xiao.return.site15
  store %xiao.value zeroinitializer, ptr %xiao.return.site16
  store %xiao.value zeroinitializer, ptr %xiao.return.site17
  store %xiao.value zeroinitializer, ptr %xiao.return.site18
  store %xiao.value zeroinitializer, ptr %xiao.return.site19
  store %xiao.value zeroinitializer, ptr %xiao.return.site20
  store %xiao.value zeroinitializer, ptr %xiao.return.site21
  store %xiao.value zeroinitializer, ptr %xiao.return.site22
  store %xiao.value zeroinitializer, ptr %xiao.return.site23
  store %xiao.value zeroinitializer, ptr %xiao.return.site24
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t3
  %t4 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t3)
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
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
  store %xiao.value zeroinitializer, ptr %t12
  %t13 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t12)
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok8:
  %t15 = load %xiao.value, ptr %t12
  %t16 = extractvalue %xiao.value %t15, 0
  %t17 = icmp eq i32 %t16, 1
  br i1 %t17, label %dynamic.bool.ok10, label %xiao.fn.error
dynamic.bool.ok10:
  %t18 = extractvalue %xiao.value %t15, 1
  %t19 = trunc i64 %t18 to i1
  store %xiao.value %t15, ptr %t20
  call void @xiao_runtime_value_release_strong(ptr %t20)
  br i1 %t19, label %dynamic.if.then11, label %dynamic.if.next12
dynamic.if.then11:
  store %xiao.value zeroinitializer, ptr %t21
  %t22 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t21)
  %t23 = icmp eq i32 %t22, 0
  br i1 %t23, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok14:
  %t24 = load %xiao.value, ptr %t21
  %t25 = extractvalue %xiao.value %t24, 0
  %t26 = icmp eq i32 %t25, 1
  br i1 %t26, label %dynamic.bool.ok16, label %xiao.fn.error
dynamic.bool.ok16:
  %t27 = extractvalue %xiao.value %t24, 1
  %t28 = trunc i64 %t27 to i1
  store %xiao.value %t24, ptr %t29
  call void @xiao_runtime_value_release_strong(ptr %t29)
  br i1 %t28, label %dynamic.if.then17, label %dynamic.if.next18
dynamic.if.then17:
  store %xiao.value zeroinitializer, ptr %t30
  %t31 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t30)
  %t32 = icmp eq i32 %t31, 0
  br i1 %t32, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok20:
  %t33 = load %xiao.value, ptr %t30
  %t34 = extractvalue %xiao.value %t33, 0
  %t35 = icmp eq i32 %t34, 1
  br i1 %t35, label %dynamic.bool.ok22, label %xiao.fn.error
dynamic.bool.ok22:
  %t36 = extractvalue %xiao.value %t33, 1
  %t37 = trunc i64 %t36 to i1
  store %xiao.value %t33, ptr %t38
  call void @xiao_runtime_value_release_strong(ptr %t38)
  br i1 %t37, label %dynamic.if.then23, label %dynamic.if.next24
dynamic.if.then23:
  store %xiao.value zeroinitializer, ptr %t39
  %t40 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t39)
  %t41 = icmp eq i32 %t40, 0
  br i1 %t41, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok26:
  %t42 = load %xiao.value, ptr %t39
  %t43 = extractvalue %xiao.value %t42, 0
  %t44 = icmp eq i32 %t43, 1
  br i1 %t44, label %dynamic.bool.ok28, label %xiao.fn.error
dynamic.bool.ok28:
  %t45 = extractvalue %xiao.value %t42, 1
  %t46 = trunc i64 %t45 to i1
  store %xiao.value %t42, ptr %t47
  call void @xiao_runtime_value_release_strong(ptr %t47)
  br i1 %t46, label %dynamic.if.then29, label %dynamic.if.next30
dynamic.if.then29:
  store %xiao.value zeroinitializer, ptr %t48
  %t49 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t48)
  %t50 = icmp eq i32 %t49, 0
  br i1 %t50, label %abi.ok32, label %abi.status.fail33
abi.status.fail33:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok32:
  %t51 = load %xiao.value, ptr %t48
  %t52 = extractvalue %xiao.value %t51, 0
  %t53 = icmp eq i32 %t52, 1
  br i1 %t53, label %dynamic.bool.ok34, label %xiao.fn.error
dynamic.bool.ok34:
  %t54 = extractvalue %xiao.value %t51, 1
  %t55 = trunc i64 %t54 to i1
  store %xiao.value %t51, ptr %t56
  call void @xiao_runtime_value_release_strong(ptr %t56)
  br i1 %t55, label %dynamic.if.then35, label %dynamic.if.next36
dynamic.if.then35:
  store %xiao.value zeroinitializer, ptr %t57
  %t58 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t57)
  %t59 = icmp eq i32 %t58, 0
  br i1 %t59, label %abi.ok38, label %abi.status.fail39
abi.status.fail39:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok38:
  %t60 = load %xiao.value, ptr %t57
  %t61 = extractvalue %xiao.value %t60, 0
  %t62 = icmp eq i32 %t61, 1
  br i1 %t62, label %dynamic.bool.ok40, label %xiao.fn.error
dynamic.bool.ok40:
  %t63 = extractvalue %xiao.value %t60, 1
  %t64 = trunc i64 %t63 to i1
  store %xiao.value %t60, ptr %t65
  call void @xiao_runtime_value_release_strong(ptr %t65)
  br i1 %t64, label %dynamic.if.then41, label %dynamic.if.next42
dynamic.if.then41:
  store %xiao.value zeroinitializer, ptr %t66
  %t67 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t66)
  %t68 = icmp eq i32 %t67, 0
  br i1 %t68, label %abi.ok44, label %abi.status.fail45
abi.status.fail45:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok44:
  %t69 = load %xiao.value, ptr %t66
  %t70 = extractvalue %xiao.value %t69, 0
  %t71 = icmp eq i32 %t70, 1
  br i1 %t71, label %dynamic.bool.ok46, label %xiao.fn.error
dynamic.bool.ok46:
  %t72 = extractvalue %xiao.value %t69, 1
  %t73 = trunc i64 %t72 to i1
  store %xiao.value %t69, ptr %t74
  call void @xiao_runtime_value_release_strong(ptr %t74)
  br i1 %t73, label %dynamic.if.then47, label %dynamic.if.next48
dynamic.if.then47:
  store %xiao.value zeroinitializer, ptr %t75
  %t76 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t75)
  %t77 = icmp eq i32 %t76, 0
  br i1 %t77, label %abi.ok50, label %abi.status.fail51
abi.status.fail51:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok50:
  %t78 = load %xiao.value, ptr %t75
  %t79 = extractvalue %xiao.value %t78, 0
  %t80 = icmp eq i32 %t79, 1
  br i1 %t80, label %dynamic.bool.ok52, label %xiao.fn.error
dynamic.bool.ok52:
  %t81 = extractvalue %xiao.value %t78, 1
  %t82 = trunc i64 %t81 to i1
  store %xiao.value %t78, ptr %t83
  call void @xiao_runtime_value_release_strong(ptr %t83)
  br i1 %t82, label %dynamic.if.then53, label %dynamic.if.next54
dynamic.if.then53:
  store %xiao.value zeroinitializer, ptr %t84
  %t85 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t84)
  %t86 = icmp eq i32 %t85, 0
  br i1 %t86, label %abi.ok56, label %abi.status.fail57
abi.status.fail57:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok56:
  %t87 = load %xiao.value, ptr %t84
  %t88 = extractvalue %xiao.value %t87, 0
  %t89 = icmp eq i32 %t88, 1
  br i1 %t89, label %dynamic.bool.ok58, label %xiao.fn.error
dynamic.bool.ok58:
  %t90 = extractvalue %xiao.value %t87, 1
  %t91 = trunc i64 %t90 to i1
  store %xiao.value %t87, ptr %t92
  call void @xiao_runtime_value_release_strong(ptr %t92)
  br i1 %t91, label %dynamic.if.then59, label %dynamic.if.next60
dynamic.if.then59:
  store %xiao.value zeroinitializer, ptr %t93
  %t94 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t93)
  %t95 = icmp eq i32 %t94, 0
  br i1 %t95, label %abi.ok62, label %abi.status.fail63
abi.status.fail63:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok62:
  %t96 = load %xiao.value, ptr %t93
  %t97 = extractvalue %xiao.value %t96, 0
  %t98 = icmp eq i32 %t97, 1
  br i1 %t98, label %dynamic.bool.ok64, label %xiao.fn.error
dynamic.bool.ok64:
  %t99 = extractvalue %xiao.value %t96, 1
  %t100 = trunc i64 %t99 to i1
  store %xiao.value %t96, ptr %t101
  call void @xiao_runtime_value_release_strong(ptr %t101)
  br i1 %t100, label %dynamic.if.then65, label %dynamic.if.next66
dynamic.if.then65:
  store %xiao.value zeroinitializer, ptr %t102
  %t103 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t102)
  %t104 = icmp eq i32 %t103, 0
  br i1 %t104, label %abi.ok68, label %abi.status.fail69
abi.status.fail69:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok68:
  %t105 = load %xiao.value, ptr %t102
  %t106 = extractvalue %xiao.value %t105, 0
  %t107 = icmp eq i32 %t106, 1
  br i1 %t107, label %dynamic.bool.ok70, label %xiao.fn.error
dynamic.bool.ok70:
  %t108 = extractvalue %xiao.value %t105, 1
  %t109 = trunc i64 %t108 to i1
  store %xiao.value %t105, ptr %t110
  call void @xiao_runtime_value_release_strong(ptr %t110)
  br i1 %t109, label %dynamic.if.then71, label %dynamic.if.next72
dynamic.if.then71:
  store %xiao.value zeroinitializer, ptr %t111
  %t112 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t111)
  %t113 = icmp eq i32 %t112, 0
  br i1 %t113, label %abi.ok74, label %abi.status.fail75
abi.status.fail75:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok74:
  %t114 = load %xiao.value, ptr %t111
  %t115 = extractvalue %xiao.value %t114, 0
  %t116 = icmp eq i32 %t115, 1
  br i1 %t116, label %dynamic.bool.ok76, label %xiao.fn.error
dynamic.bool.ok76:
  %t117 = extractvalue %xiao.value %t114, 1
  %t118 = trunc i64 %t117 to i1
  store %xiao.value %t114, ptr %t119
  call void @xiao_runtime_value_release_strong(ptr %t119)
  br i1 %t118, label %dynamic.if.then77, label %dynamic.if.next78
dynamic.if.then77:
  store %xiao.value zeroinitializer, ptr %t120
  %t121 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t120)
  %t122 = icmp eq i32 %t121, 0
  br i1 %t122, label %abi.ok80, label %abi.status.fail81
abi.status.fail81:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok80:
  %t123 = load %xiao.value, ptr %t120
  %t124 = extractvalue %xiao.value %t123, 0
  %t125 = icmp eq i32 %t124, 1
  br i1 %t125, label %dynamic.bool.ok82, label %xiao.fn.error
dynamic.bool.ok82:
  %t126 = extractvalue %xiao.value %t123, 1
  %t127 = trunc i64 %t126 to i1
  store %xiao.value %t123, ptr %t128
  call void @xiao_runtime_value_release_strong(ptr %t128)
  br i1 %t127, label %dynamic.if.then83, label %dynamic.if.next84
dynamic.if.then83:
  store %xiao.value zeroinitializer, ptr %t129
  %t130 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t129)
  %t131 = icmp eq i32 %t130, 0
  br i1 %t131, label %abi.ok86, label %abi.status.fail87
abi.status.fail87:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok86:
  %t132 = load %xiao.value, ptr %t129
  %t133 = extractvalue %xiao.value %t132, 0
  %t134 = icmp eq i32 %t133, 1
  br i1 %t134, label %dynamic.bool.ok88, label %xiao.fn.error
dynamic.bool.ok88:
  %t135 = extractvalue %xiao.value %t132, 1
  %t136 = trunc i64 %t135 to i1
  store %xiao.value %t132, ptr %t137
  call void @xiao_runtime_value_release_strong(ptr %t137)
  br i1 %t136, label %dynamic.if.then89, label %dynamic.if.next90
dynamic.if.then89:
  store %xiao.value zeroinitializer, ptr %t138
  %t139 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t138)
  %t140 = icmp eq i32 %t139, 0
  br i1 %t140, label %abi.ok92, label %abi.status.fail93
abi.status.fail93:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok92:
  %t141 = load %xiao.value, ptr %t138
  %t142 = extractvalue %xiao.value %t141, 0
  %t143 = icmp eq i32 %t142, 1
  br i1 %t143, label %dynamic.bool.ok94, label %xiao.fn.error
dynamic.bool.ok94:
  %t144 = extractvalue %xiao.value %t141, 1
  %t145 = trunc i64 %t144 to i1
  store %xiao.value %t141, ptr %t146
  call void @xiao_runtime_value_release_strong(ptr %t146)
  br i1 %t145, label %dynamic.if.then95, label %dynamic.if.next96
dynamic.if.then95:
  store %xiao.value zeroinitializer, ptr %t147
  %t148 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t147)
  %t149 = icmp eq i32 %t148, 0
  br i1 %t149, label %abi.ok98, label %abi.status.fail99
abi.status.fail99:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok98:
  %t150 = load %xiao.value, ptr %t147
  %t151 = extractvalue %xiao.value %t150, 0
  %t152 = icmp eq i32 %t151, 1
  br i1 %t152, label %dynamic.bool.ok100, label %xiao.fn.error
dynamic.bool.ok100:
  %t153 = extractvalue %xiao.value %t150, 1
  %t154 = trunc i64 %t153 to i1
  store %xiao.value %t150, ptr %t155
  call void @xiao_runtime_value_release_strong(ptr %t155)
  br i1 %t154, label %dynamic.if.then101, label %dynamic.if.next102
dynamic.if.then101:
  store %xiao.value zeroinitializer, ptr %t156
  %t157 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t156)
  %t158 = icmp eq i32 %t157, 0
  br i1 %t158, label %abi.ok104, label %abi.status.fail105
abi.status.fail105:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok104:
  %t159 = load %xiao.value, ptr %t156
  %t160 = extractvalue %xiao.value %t159, 0
  %t161 = icmp eq i32 %t160, 1
  br i1 %t161, label %dynamic.bool.ok106, label %xiao.fn.error
dynamic.bool.ok106:
  %t162 = extractvalue %xiao.value %t159, 1
  %t163 = trunc i64 %t162 to i1
  store %xiao.value %t159, ptr %t164
  call void @xiao_runtime_value_release_strong(ptr %t164)
  br i1 %t163, label %dynamic.if.then107, label %dynamic.if.next108
dynamic.if.then107:
  store %xiao.value zeroinitializer, ptr %t165
  %t166 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t165)
  %t167 = icmp eq i32 %t166, 0
  br i1 %t167, label %abi.ok110, label %abi.status.fail111
abi.status.fail111:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok110:
  %t168 = load %xiao.value, ptr %t165
  %t169 = extractvalue %xiao.value %t168, 0
  %t170 = icmp eq i32 %t169, 1
  br i1 %t170, label %dynamic.bool.ok112, label %xiao.fn.error
dynamic.bool.ok112:
  %t171 = extractvalue %xiao.value %t168, 1
  %t172 = trunc i64 %t171 to i1
  store %xiao.value %t168, ptr %t173
  call void @xiao_runtime_value_release_strong(ptr %t173)
  br i1 %t172, label %dynamic.if.then113, label %dynamic.if.next114
dynamic.if.then113:
  store %xiao.value zeroinitializer, ptr %t174
  %t175 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t174)
  %t176 = icmp eq i32 %t175, 0
  br i1 %t176, label %abi.ok116, label %abi.status.fail117
abi.status.fail117:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok116:
  %t177 = load %xiao.value, ptr %t174
  %t178 = extractvalue %xiao.value %t177, 0
  %t179 = icmp eq i32 %t178, 1
  br i1 %t179, label %dynamic.bool.ok118, label %xiao.fn.error
dynamic.bool.ok118:
  %t180 = extractvalue %xiao.value %t177, 1
  %t181 = trunc i64 %t180 to i1
  store %xiao.value %t177, ptr %t182
  call void @xiao_runtime_value_release_strong(ptr %t182)
  br i1 %t181, label %dynamic.if.then119, label %dynamic.if.next120
dynamic.if.then119:
  store %xiao.value zeroinitializer, ptr %t183
  %t184 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t183)
  %t185 = icmp eq i32 %t184, 0
  br i1 %t185, label %abi.ok122, label %abi.status.fail123
abi.status.fail123:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok122:
  %t186 = load %xiao.value, ptr %t183
  %t187 = extractvalue %xiao.value %t186, 0
  %t188 = icmp eq i32 %t187, 1
  br i1 %t188, label %dynamic.bool.ok124, label %xiao.fn.error
dynamic.bool.ok124:
  %t189 = extractvalue %xiao.value %t186, 1
  %t190 = trunc i64 %t189 to i1
  store %xiao.value %t186, ptr %t191
  call void @xiao_runtime_value_release_strong(ptr %t191)
  br i1 %t190, label %dynamic.if.then125, label %dynamic.if.next126
dynamic.if.then125:
  store %xiao.value zeroinitializer, ptr %t192
  %t193 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t192)
  %t194 = icmp eq i32 %t193, 0
  br i1 %t194, label %abi.ok128, label %abi.status.fail129
abi.status.fail129:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok128:
  %t195 = load %xiao.value, ptr %t192
  %t196 = extractvalue %xiao.value %t195, 0
  %t197 = icmp eq i32 %t196, 1
  br i1 %t197, label %dynamic.bool.ok130, label %xiao.fn.error
dynamic.bool.ok130:
  %t198 = extractvalue %xiao.value %t195, 1
  %t199 = trunc i64 %t198 to i1
  store %xiao.value %t195, ptr %t200
  call void @xiao_runtime_value_release_strong(ptr %t200)
  br i1 %t199, label %dynamic.if.then131, label %dynamic.if.next132
dynamic.if.then131:
  store %xiao.value zeroinitializer, ptr %t201
  %t202 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t201)
  %t203 = icmp eq i32 %t202, 0
  br i1 %t203, label %abi.ok134, label %abi.status.fail135
abi.status.fail135:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok134:
  %t204 = load %xiao.value, ptr %t201
  %t205 = extractvalue %xiao.value %t204, 0
  %t206 = icmp eq i32 %t205, 1
  br i1 %t206, label %dynamic.bool.ok136, label %xiao.fn.error
dynamic.bool.ok136:
  %t207 = extractvalue %xiao.value %t204, 1
  %t208 = trunc i64 %t207 to i1
  store %xiao.value %t204, ptr %t209
  call void @xiao_runtime_value_release_strong(ptr %t209)
  br i1 %t208, label %dynamic.if.then137, label %dynamic.if.next138
dynamic.if.then137:
  store %xiao.value zeroinitializer, ptr %t210
  %t211 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t210)
  %t212 = icmp eq i32 %t211, 0
  br i1 %t212, label %abi.ok140, label %abi.status.fail141
abi.status.fail141:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok140:
  %t213 = load %xiao.value, ptr %t210
  %t214 = extractvalue %xiao.value %t213, 0
  %t215 = icmp eq i32 %t214, 1
  br i1 %t215, label %dynamic.bool.ok142, label %xiao.fn.error
dynamic.bool.ok142:
  %t216 = extractvalue %xiao.value %t213, 1
  %t217 = trunc i64 %t216 to i1
  store %xiao.value %t213, ptr %t218
  call void @xiao_runtime_value_release_strong(ptr %t218)
  br i1 %t217, label %dynamic.if.then143, label %dynamic.if.next144
dynamic.if.then143:
  %t219 = call %xiao.value @xiao_runtime_value_int(i64 1)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t219, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.next144:
  %t220 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  store %xiao.value %t220, ptr %xiao.return.site1
  store ptr %xiao.return.site1, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge145:
  br label %dynamic.if.merge139
dynamic.if.next138:
  %t221 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site2)
  store %xiao.value %t221, ptr %xiao.return.site2
  store ptr %xiao.return.site2, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge139:
  br label %dynamic.if.merge133
dynamic.if.next132:
  %t222 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site3)
  store %xiao.value %t222, ptr %xiao.return.site3
  store ptr %xiao.return.site3, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge133:
  br label %dynamic.if.merge127
dynamic.if.next126:
  %t223 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site4)
  store %xiao.value %t223, ptr %xiao.return.site4
  store ptr %xiao.return.site4, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge127:
  br label %dynamic.if.merge121
dynamic.if.next120:
  %t224 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site5)
  store %xiao.value %t224, ptr %xiao.return.site5
  store ptr %xiao.return.site5, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge121:
  br label %dynamic.if.merge115
dynamic.if.next114:
  %t225 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site6)
  store %xiao.value %t225, ptr %xiao.return.site6
  store ptr %xiao.return.site6, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge115:
  br label %dynamic.if.merge109
dynamic.if.next108:
  %t226 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site7)
  store %xiao.value %t226, ptr %xiao.return.site7
  store ptr %xiao.return.site7, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge109:
  br label %dynamic.if.merge103
dynamic.if.next102:
  %t227 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site8)
  store %xiao.value %t227, ptr %xiao.return.site8
  store ptr %xiao.return.site8, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge103:
  br label %dynamic.if.merge97
dynamic.if.next96:
  %t228 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site9)
  store %xiao.value %t228, ptr %xiao.return.site9
  store ptr %xiao.return.site9, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge97:
  br label %dynamic.if.merge91
dynamic.if.next90:
  %t229 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site10)
  store %xiao.value %t229, ptr %xiao.return.site10
  store ptr %xiao.return.site10, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge91:
  br label %dynamic.if.merge85
dynamic.if.next84:
  %t230 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site11)
  store %xiao.value %t230, ptr %xiao.return.site11
  store ptr %xiao.return.site11, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge85:
  br label %dynamic.if.merge79
dynamic.if.next78:
  %t231 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site12)
  store %xiao.value %t231, ptr %xiao.return.site12
  store ptr %xiao.return.site12, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge79:
  br label %dynamic.if.merge73
dynamic.if.next72:
  %t232 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site13)
  store %xiao.value %t232, ptr %xiao.return.site13
  store ptr %xiao.return.site13, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge73:
  br label %dynamic.if.merge67
dynamic.if.next66:
  %t233 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site14)
  store %xiao.value %t233, ptr %xiao.return.site14
  store ptr %xiao.return.site14, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge67:
  br label %dynamic.if.merge61
dynamic.if.next60:
  %t234 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site15)
  store %xiao.value %t234, ptr %xiao.return.site15
  store ptr %xiao.return.site15, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge61:
  br label %dynamic.if.merge55
dynamic.if.next54:
  %t235 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site16)
  store %xiao.value %t235, ptr %xiao.return.site16
  store ptr %xiao.return.site16, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge55:
  br label %dynamic.if.merge49
dynamic.if.next48:
  %t236 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site17)
  store %xiao.value %t236, ptr %xiao.return.site17
  store ptr %xiao.return.site17, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge49:
  br label %dynamic.if.merge43
dynamic.if.next42:
  %t237 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site18)
  store %xiao.value %t237, ptr %xiao.return.site18
  store ptr %xiao.return.site18, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge43:
  br label %dynamic.if.merge37
dynamic.if.next36:
  %t238 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site19)
  store %xiao.value %t238, ptr %xiao.return.site19
  store ptr %xiao.return.site19, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge37:
  br label %dynamic.if.merge31
dynamic.if.next30:
  %t239 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site20)
  store %xiao.value %t239, ptr %xiao.return.site20
  store ptr %xiao.return.site20, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge31:
  br label %dynamic.if.merge25
dynamic.if.next24:
  %t240 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site21)
  store %xiao.value %t240, ptr %xiao.return.site21
  store ptr %xiao.return.site21, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge25:
  br label %dynamic.if.merge19
dynamic.if.next18:
  %t241 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site22)
  store %xiao.value %t241, ptr %xiao.return.site22
  store ptr %xiao.return.site22, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge19:
  br label %dynamic.if.merge13
dynamic.if.next12:
  %t242 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site23)
  store %xiao.value %t242, ptr %xiao.return.site23
  store ptr %xiao.return.site23, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge13:
  br label %dynamic.if.merge7
dynamic.if.next6:
  %t243 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site24)
  store %xiao.value %t243, ptr %xiao.return.site24
  store ptr %xiao.return.site24, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.merge7:
  store ptr null, ptr %xiao.return.source
  %t244 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t244, ptr %xiao.function.result
  br label %xiao.fn.return
xiao.fn.return:
  %t245 = call i32 @xiao_runtime_error_class()
  %t246 = icmp eq i32 %t245, 0
  br i1 %t246, label %abi.ok146, label %abi.status.fail147
abi.status.fail147:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4442)
  br label %xiao.fn.error
abi.ok146:
  %t247 = load ptr, ptr %xiao.return.source
  %t248 = icmp ne ptr %t247, null
  br i1 %t248, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t249 = load i1, ptr %xiao.return.temporary
  br i1 %t249, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t250 = call i32 @xiao_runtime_value_copy(ptr %t247, ptr %xiao.function.result)
  %t251 = icmp eq i32 %t250, 0
  br i1 %t251, label %abi.ok148, label %abi.status.fail149
abi.status.fail149:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4531)
  br label %xiao.fn.error
abi.ok148:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t252 = load %xiao.value, ptr %t247
  store %xiao.value %t252, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t247
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site2)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site3)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site4)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site5)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site6)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site7)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site8)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site9)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site10)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site11)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site12)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site13)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site14)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site15)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site16)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site17)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site18)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site19)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site20)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site21)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site22)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site23)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site24)
  %t253 = call i32 @xiao_runtime_error_class()
  %t254 = icmp eq i32 %t253, 0
  br i1 %t254, label %abi.ok150, label %abi.status.fail151
abi.status.fail151:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 4442)
  br label %xiao.fn.error
abi.ok150:
  ret void
xiao.fn.error:
  %t255 = call i32 @xiao_runtime_error_class()
  %t256 = icmp eq i32 %t255, 2
  br i1 %t256, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site2)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site3)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site4)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site5)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site6)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site7)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site8)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site9)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site10)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site11)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site12)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site13)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site14)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site15)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site16)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site17)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site18)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site19)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site20)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site21)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site22)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site23)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site24)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t257 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t258 = insertvalue %xiao.bytes zeroinitializer, ptr %t257, 0
  %t259 = insertvalue %xiao.bytes %t258, i64 5, 1
  %t260 = getelementptr inbounds [11 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t261 = insertvalue %xiao.bytes zeroinitializer, ptr %t260, 0
  %t262 = insertvalue %xiao.bytes %t261, i64 10, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t259, %xiao.bytes %t262, i64 0, i64 4442)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

