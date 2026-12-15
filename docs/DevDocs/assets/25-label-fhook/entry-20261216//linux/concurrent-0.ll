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

; xiao.source-map statement 0..55
; xiao.source-map statement 88..121
; xiao.source-map return 112..120
; xiao.source-map statement 121..143
; xiao.source-map statement 144..163
; xiao.source-map statement 164..183
; xiao.source-map statement 184..198
; xiao.source-map statement 199..213
; xiao.source-map statement 214..232
; xiao.source-map statement 233..251
@xiao.hook.2b6b3ee4313bd5a2 = internal global i64 0, align 8
@xiao.hook.150b8c1ffcc58bf1 = internal global i64 0, align 8
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [16 x i8] c"current_runtime\00"
@.xiao.bytes2 = private unnamed_addr constant [11 x i8] c"safe_point\00"
@.xiao.bytes3 = private unnamed_addr constant [6 x i8] c"spawn\00"
@.xiao.bytes4 = private unnamed_addr constant [11 x i8] c"safe_point\00"
@.xiao.bytes5 = private unnamed_addr constant [6 x i8] c"spawn\00"
@.xiao.bytes6 = private unnamed_addr constant [5 x i8] c"wait\00"
@.xiao.bytes7 = private unnamed_addr constant [5 x i8] c"join\00"
@.xiao.bytes8 = private unnamed_addr constant [5 x i8] c"wait\00"
@.xiao.bytes9 = private unnamed_addr constant [5 x i8] c"join\00"
@.xiao.bytes10 = private unnamed_addr constant [11 x i8] c"safe_point\00"
@.xiao.bytes11 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes12 = private unnamed_addr constant [2 x i8] c"f\00"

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
declare i32 @xiao_runtime_error_raise_numeric(i32, ptr, i64, ptr, i64, i64, i64)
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
  %slot4 = alloca %xiao.value
  %slot5 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %slot2 = alloca %xiao.value
  %slot3 = alloca %xiao.value
  %slot1 = alloca %xiao.value
  %t7 = alloca %xiao.value, i64 0
  %t8 = alloca %xiao.value
  %t15 = alloca %xiao.value, i64 2
  %t18 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t35 = alloca %xiao.value, i64 2
  %t38 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t55 = alloca %xiao.value, i64 1
  %t57 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t73 = alloca %xiao.value, i64 1
  %t77 = alloca %xiao.value
  %t79 = alloca %xiao.value
  %t80 = alloca %xiao.value, i64 1
  %t82 = alloca %xiao.value
  %t91 = alloca %xiao.value
  %t98 = alloca %xiao.value, i64 1
  %t102 = alloca %xiao.value
  %t104 = alloca %xiao.value
  %t109 = alloca %xiao.value, i64 1
  %t113 = alloca %xiao.value
  %t115 = alloca %xiao.value
  %t118 = alloca %xiao.value, i64 1
  %t122 = alloca %xiao.value
  %t124 = alloca %xiao.value
  call void @xiao_runtime_error_checkpoint_reset()
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_release_trace_begin()
  store %xiao.value zeroinitializer, ptr %slot4
  store %xiao.value zeroinitializer, ptr %slot5
  store %xiao.value zeroinitializer, ptr %slot0
  store %xiao.value zeroinitializer, ptr %slot2
  store %xiao.value zeroinitializer, ptr %slot3
  store %xiao.value zeroinitializer, ptr %slot1
  %t0 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes0, i64 0, i64 0
  %t1 = insertvalue %xiao.bytes zeroinitializer, ptr %t0, 0
  %t2 = insertvalue %xiao.bytes %t1, i64 5, 1
  %t3 = call i32 @xiao_runtime_language_context_set(%xiao.bytes %t2)
  %t4 = icmp eq i32 %t3, 0
  br i1 %t4, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %xiao.error.terminal
abi.ok0:
  call void @xiao_runtime_concurrency_entry_begin()
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t8
  %t9 = getelementptr inbounds [16 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t10 = insertvalue %xiao.bytes zeroinitializer, ptr %t9, 0
  %t11 = insertvalue %xiao.bytes %t10, i64 15, 1
  %t12 = call i32 @xiao_runtime_concurrency_call(%xiao.bytes %t11, ptr %t7, i64 0, ptr %t8)
  %t13 = icmp eq i32 %t12, 0
  br i1 %t13, label %abi.ok3, label %abi.status.fail4
abi.status.fail4:
  call i32 @xiao_runtime_error_attach_span(i64 126, i64 143)
  br label %dynamic.concurrency.fail2
abi.ok3:
  br label %dynamic.concurrency.ready5
dynamic.concurrency.fail2:
  br label %xiao.error.terminal
dynamic.concurrency.ready5:
  %t14 = load %xiao.value, ptr %t8
  call void @xiao_runtime_value_release_strong(ptr %slot3)
  store %xiao.value %t14, ptr %slot3
  %t16 = getelementptr inbounds %xiao.value, ptr %t15, i64 0
  store %xiao.value zeroinitializer, ptr %t16
  %t17 = getelementptr inbounds %xiao.value, ptr %t15, i64 1
  store %xiao.value zeroinitializer, ptr %t17
  store %xiao.value zeroinitializer, ptr %t18
  %t19 = call i32 @xiao_runtime_value_copy(ptr %slot3, ptr %t18)
  %t20 = icmp eq i32 %t19, 0
  br i1 %t20, label %abi.ok7, label %abi.status.fail8
abi.status.fail8:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %dynamic.concurrency.fail6
abi.ok7:
  %t21 = load %xiao.value, ptr %t18
  store %xiao.value %t21, ptr %t16
  %t22 = call %xiao.value @xiao_runtime_value_int(i64 1)
  store %xiao.value %t22, ptr %t17
  %t23 = getelementptr inbounds [11 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t24 = insertvalue %xiao.bytes zeroinitializer, ptr %t23, 0
  %t25 = insertvalue %xiao.bytes %t24, i64 10, 1
  %t26 = call i32 @xiao_runtime_concurrency_cancellation_check(%xiao.bytes %t25)
  %t27 = icmp eq i32 %t26, 0
  br i1 %t27, label %abi.ok9, label %abi.status.fail10
abi.status.fail10:
  call i32 @xiao_runtime_error_attach_span(i64 148, i64 163)
  br label %dynamic.concurrency.fail6
abi.ok9:
  store %xiao.value zeroinitializer, ptr %t28
  %t29 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t30 = insertvalue %xiao.bytes zeroinitializer, ptr %t29, 0
  %t31 = insertvalue %xiao.bytes %t30, i64 5, 1
  %t32 = call i32 @xiao_runtime_concurrency_call_with_entry(%xiao.bytes %t31, ptr @xiao.concurrent.trampoline.b882196fa25d2c70, ptr null, ptr %t15, i64 2, ptr %t28)
  %t33 = icmp eq i32 %t32, 0
  br i1 %t33, label %abi.ok11, label %abi.status.fail12
abi.status.fail12:
  call i32 @xiao_runtime_error_attach_span(i64 148, i64 163)
  br label %dynamic.concurrency.fail6
abi.ok11:
  br label %dynamic.concurrency.ready13
dynamic.concurrency.fail6:
  call void @xiao_runtime_value_release_strong(ptr %t17)
  call void @xiao_runtime_value_release_strong(ptr %t16)
  br label %xiao.error.terminal
dynamic.concurrency.ready13:
  call void @xiao_runtime_value_release_strong(ptr %t16)
  call void @xiao_runtime_value_release_strong(ptr %t17)
  %t34 = load %xiao.value, ptr %t28
  call void @xiao_runtime_value_release_strong(ptr %slot4)
  store %xiao.value %t34, ptr %slot4
  %t36 = getelementptr inbounds %xiao.value, ptr %t35, i64 0
  store %xiao.value zeroinitializer, ptr %t36
  %t37 = getelementptr inbounds %xiao.value, ptr %t35, i64 1
  store %xiao.value zeroinitializer, ptr %t37
  store %xiao.value zeroinitializer, ptr %t38
  %t39 = call i32 @xiao_runtime_value_copy(ptr %slot3, ptr %t38)
  %t40 = icmp eq i32 %t39, 0
  br i1 %t40, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %dynamic.concurrency.fail14
abi.ok15:
  %t41 = load %xiao.value, ptr %t38
  store %xiao.value %t41, ptr %t36
  %t42 = call %xiao.value @xiao_runtime_value_int(i64 2)
  store %xiao.value %t42, ptr %t37
  %t43 = getelementptr inbounds [11 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t44 = insertvalue %xiao.bytes zeroinitializer, ptr %t43, 0
  %t45 = insertvalue %xiao.bytes %t44, i64 10, 1
  %t46 = call i32 @xiao_runtime_concurrency_cancellation_check(%xiao.bytes %t45)
  %t47 = icmp eq i32 %t46, 0
  br i1 %t47, label %abi.ok17, label %abi.status.fail18
abi.status.fail18:
  call i32 @xiao_runtime_error_attach_span(i64 168, i64 183)
  br label %dynamic.concurrency.fail14
abi.ok17:
  store %xiao.value zeroinitializer, ptr %t48
  %t49 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t50 = insertvalue %xiao.bytes zeroinitializer, ptr %t49, 0
  %t51 = insertvalue %xiao.bytes %t50, i64 5, 1
  %t52 = call i32 @xiao_runtime_concurrency_call_with_entry(%xiao.bytes %t51, ptr @xiao.concurrent.trampoline.b882196fa25d2c70, ptr null, ptr %t35, i64 2, ptr %t48)
  %t53 = icmp eq i32 %t52, 0
  br i1 %t53, label %abi.ok19, label %abi.status.fail20
abi.status.fail20:
  call i32 @xiao_runtime_error_attach_span(i64 168, i64 183)
  br label %dynamic.concurrency.fail14
abi.ok19:
  br label %dynamic.concurrency.ready21
dynamic.concurrency.fail14:
  call void @xiao_runtime_value_release_strong(ptr %t37)
  call void @xiao_runtime_value_release_strong(ptr %t36)
  br label %xiao.error.terminal
dynamic.concurrency.ready21:
  call void @xiao_runtime_value_release_strong(ptr %t36)
  call void @xiao_runtime_value_release_strong(ptr %t37)
  %t54 = load %xiao.value, ptr %t48
  call void @xiao_runtime_value_release_strong(ptr %slot5)
  store %xiao.value %t54, ptr %slot5
  %t56 = getelementptr inbounds %xiao.value, ptr %t55, i64 0
  store %xiao.value zeroinitializer, ptr %t56
  store %xiao.value zeroinitializer, ptr %t57
  %t58 = call i32 @xiao_runtime_value_copy(ptr %slot4, ptr %t57)
  %t59 = icmp eq i32 %t58, 0
  br i1 %t59, label %abi.ok23, label %abi.status.fail24
abi.status.fail24:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %dynamic.concurrency.fail22
abi.ok23:
  %t60 = load %xiao.value, ptr %t57
  store %xiao.value %t60, ptr %t56
  %t61 = getelementptr inbounds [5 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t62 = insertvalue %xiao.bytes zeroinitializer, ptr %t61, 0
  %t63 = insertvalue %xiao.bytes %t62, i64 4, 1
  %t64 = call i32 @xiao_runtime_concurrency_cancellation_check(%xiao.bytes %t63)
  %t65 = icmp eq i32 %t64, 0
  br i1 %t65, label %abi.ok25, label %abi.status.fail26
abi.status.fail26:
  call i32 @xiao_runtime_error_attach_span(i64 190, i64 197)
  br label %dynamic.concurrency.fail22
abi.ok25:
  store %xiao.value zeroinitializer, ptr %t66
  %t67 = getelementptr inbounds [5 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t68 = insertvalue %xiao.bytes zeroinitializer, ptr %t67, 0
  %t69 = insertvalue %xiao.bytes %t68, i64 4, 1
  %t70 = call i32 @xiao_runtime_concurrency_call(%xiao.bytes %t69, ptr %t55, i64 1, ptr %t66)
  %t71 = icmp eq i32 %t70, 0
  br i1 %t71, label %abi.ok27, label %abi.status.fail28
abi.status.fail28:
  call i32 @xiao_runtime_error_attach_span(i64 190, i64 197)
  br label %dynamic.concurrency.fail22
abi.ok27:
  br label %dynamic.concurrency.ready29
dynamic.concurrency.fail22:
  call void @xiao_runtime_value_release_strong(ptr %t56)
  br label %xiao.error.terminal
dynamic.concurrency.ready29:
  call void @xiao_runtime_value_release_strong(ptr %t56)
  %t72 = load %xiao.value, ptr %t66
  %t74 = getelementptr inbounds %xiao.value, ptr %t73, i64 0
  store %xiao.value %t72, ptr %t74
  %t75 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t73, i64 1, i64 127)
  %t76 = icmp eq i32 %t75, 0
  br i1 %t76, label %abi.ok30, label %abi.status.fail31
abi.status.fail31:
  call i32 @xiao_runtime_error_attach_span(i64 184, i64 198)
  br label %xiao.error.terminal
abi.ok30:
  store %xiao.value %t72, ptr %t77
  call void @xiao_runtime_value_release_strong(ptr %t77)
  %t78 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t78, ptr %t79
  call void @xiao_runtime_value_release_strong(ptr %t79)
  %t81 = getelementptr inbounds %xiao.value, ptr %t80, i64 0
  store %xiao.value zeroinitializer, ptr %t81
  store %xiao.value zeroinitializer, ptr %t82
  %t83 = call i32 @xiao_runtime_value_copy(ptr %slot5, ptr %t82)
  %t84 = icmp eq i32 %t83, 0
  br i1 %t84, label %abi.ok33, label %abi.status.fail34
abi.status.fail34:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %dynamic.concurrency.fail32
abi.ok33:
  %t85 = load %xiao.value, ptr %t82
  store %xiao.value %t85, ptr %t81
  %t86 = getelementptr inbounds [5 x i8], ptr @.xiao.bytes8, i64 0, i64 0
  %t87 = insertvalue %xiao.bytes zeroinitializer, ptr %t86, 0
  %t88 = insertvalue %xiao.bytes %t87, i64 4, 1
  %t89 = call i32 @xiao_runtime_concurrency_cancellation_check(%xiao.bytes %t88)
  %t90 = icmp eq i32 %t89, 0
  br i1 %t90, label %abi.ok35, label %abi.status.fail36
abi.status.fail36:
  call i32 @xiao_runtime_error_attach_span(i64 205, i64 212)
  br label %dynamic.concurrency.fail32
abi.ok35:
  store %xiao.value zeroinitializer, ptr %t91
  %t92 = getelementptr inbounds [5 x i8], ptr @.xiao.bytes9, i64 0, i64 0
  %t93 = insertvalue %xiao.bytes zeroinitializer, ptr %t92, 0
  %t94 = insertvalue %xiao.bytes %t93, i64 4, 1
  %t95 = call i32 @xiao_runtime_concurrency_call(%xiao.bytes %t94, ptr %t80, i64 1, ptr %t91)
  %t96 = icmp eq i32 %t95, 0
  br i1 %t96, label %abi.ok37, label %abi.status.fail38
abi.status.fail38:
  call i32 @xiao_runtime_error_attach_span(i64 205, i64 212)
  br label %dynamic.concurrency.fail32
abi.ok37:
  br label %dynamic.concurrency.ready39
dynamic.concurrency.fail32:
  call void @xiao_runtime_value_release_strong(ptr %t81)
  br label %xiao.error.terminal
dynamic.concurrency.ready39:
  call void @xiao_runtime_value_release_strong(ptr %t81)
  %t97 = load %xiao.value, ptr %t91
  %t99 = getelementptr inbounds %xiao.value, ptr %t98, i64 0
  store %xiao.value %t97, ptr %t99
  %t100 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t98, i64 1, i64 127)
  %t101 = icmp eq i32 %t100, 0
  br i1 %t101, label %abi.ok40, label %abi.status.fail41
abi.status.fail41:
  call i32 @xiao_runtime_error_attach_span(i64 199, i64 213)
  br label %xiao.error.terminal
abi.ok40:
  store %xiao.value %t97, ptr %t102
  call void @xiao_runtime_value_release_strong(ptr %t102)
  %t103 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t103, ptr %t104
  call void @xiao_runtime_value_release_strong(ptr %t104)
  %t105 = load atomic i64, ptr @xiao.hook.2b6b3ee4313bd5a2 monotonic, align 8
  %t106 = icmp ne i64 %t105, 0
  %t107 = zext i1 %t106 to i8
  %t108 = call %xiao.value @xiao_runtime_value_bool(i8 %t107)
  %t110 = getelementptr inbounds %xiao.value, ptr %t109, i64 0
  store %xiao.value %t108, ptr %t110
  %t111 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t109, i64 1, i64 127)
  %t112 = icmp eq i32 %t111, 0
  br i1 %t112, label %abi.ok42, label %abi.status.fail43
abi.status.fail43:
  call i32 @xiao_runtime_error_attach_span(i64 214, i64 232)
  br label %xiao.error.terminal
abi.ok42:
  store %xiao.value %t108, ptr %t113
  call void @xiao_runtime_value_release_strong(ptr %t113)
  %t114 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t114, ptr %t115
  call void @xiao_runtime_value_release_strong(ptr %t115)
  %t116 = load atomic i64, ptr @xiao.hook.150b8c1ffcc58bf1 monotonic, align 8
  %t117 = call %xiao.value @xiao_runtime_value_int(i64 %t116)
  %t119 = getelementptr inbounds %xiao.value, ptr %t118, i64 0
  store %xiao.value %t117, ptr %t119
  %t120 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t118, i64 1, i64 127)
  %t121 = icmp eq i32 %t120, 0
  br i1 %t121, label %abi.ok44, label %abi.status.fail45
abi.status.fail45:
  call i32 @xiao_runtime_error_attach_span(i64 233, i64 251)
  br label %xiao.error.terminal
abi.ok44:
  store %xiao.value %t117, ptr %t122
  call void @xiao_runtime_value_release_strong(ptr %t122)
  %t123 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t123, ptr %t124
  call void @xiao_runtime_value_release_strong(ptr %t124)
  call void @xiao_runtime_value_release_strong(ptr %slot5)
  call void @xiao_runtime_value_release_strong(ptr %slot4)
  call void @xiao_runtime_value_release_strong(ptr %slot3)
  call i32 @xiao_runtime_concurrency_finish()
  %t125 = call i32 @xiao_runtime_error_class()
  %t126 = icmp eq i32 %t125, 0
  br i1 %t126, label %abi.ok46, label %abi.status.fail47
abi.status.fail47:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %xiao.error.terminal
abi.ok46:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t127 = call i32 @xiao_runtime_error_class()
  %t128 = icmp eq i32 %t127, 2
  br i1 %t128, label %xiao.error.report48, label %xiao.error.unmatched49
xiao.error.unmatched49:
  call void @xiao_runtime_value_release_strong(ptr %slot5)
  call void @xiao_runtime_value_release_strong(ptr %slot4)
  call void @xiao_runtime_value_release_strong(ptr %slot3)
  br label %xiao.error.report48
xiao.error.report48:
  call i32 @xiao_runtime_concurrency_finish()
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t129 = call i32 @xiao_runtime_error_exit_code()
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

define i32 @xiao.concurrent.trampoline.b882196fa25d2c70(ptr %xiao.context, ptr %xiao.arguments, i64 %xiao.argument.count, ptr %xiao.result) {
entry:
  %xiao.count.ok = icmp eq i64 %xiao.argument.count, 1
  br i1 %xiao.count.ok, label %xiao.invoke, label %xiao.invalid
xiao.invalid:
  ret i32 2
xiao.invoke:
  %xiao.arg.0 = getelementptr inbounds %xiao.value, ptr %xiao.arguments, i64 0
  call void @xiao.fn.dd59bd1d2b7d0e89(ptr %xiao.result, ptr %xiao.arg.0)
  %xiao.error.class = call i32 @xiao_runtime_error_class()
  ret i32 %xiao.error.class
}

define void @xiao.fn.dd59bd1d2b7d0e89(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %t8 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot0
  store atomic i64 1, ptr @xiao.hook.2b6b3ee4313bd5a2 monotonic, align 8
  br label %hook5.loop
hook5.loop:
  %hook5.old = load atomic i64, ptr @xiao.hook.150b8c1ffcc58bf1 monotonic, align 8
  %hook5.full = icmp eq i64 %hook5.old, 9223372036854775807
  br i1 %hook5.full, label %hook.overflow6, label %hook5.try
hook5.try:
  %hook5.next = add nsw i64 %hook5.old, 1
  %hook5.pair = cmpxchg ptr @xiao.hook.150b8c1ffcc58bf1, i64 %hook5.old, i64 %hook5.next monotonic monotonic, align 8
  %hook5.ok = extractvalue { i64, i1 } %hook5.pair, 1
  br i1 %hook5.ok, label %hook5.done, label %hook5.loop
hook5.done:
  br label %hook.continue7
hook.overflow6:
  call i32 @xiao_runtime_error_raise_numeric(i32 0, ptr null, i64 0, ptr null, i64 0, i64 88, i64 121)
  br label %xiao.fn.error
hook.continue7:
  %t3 = getelementptr inbounds [11 x i8], ptr @.xiao.bytes10, i64 0, i64 0
  %t4 = insertvalue %xiao.bytes zeroinitializer, ptr %t3, 0
  %t5 = insertvalue %xiao.bytes %t4, i64 10, 1
  %t6 = call i32 @xiao_runtime_concurrency_cancellation_check(%xiao.bytes %t5)
  %t7 = icmp eq i32 %t6, 0
  br i1 %t7, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 112, i64 120)
  br label %xiao.fn.error
abi.ok8:
  store %xiao.value zeroinitializer, ptr %t8
  %t9 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t8)
  %t10 = icmp eq i32 %t9, 0
  br i1 %t10, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %xiao.fn.error
abi.ok10:
  %t11 = load %xiao.value, ptr %t8
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t11, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t12 = call i32 @xiao_runtime_error_class()
  %t13 = icmp eq i32 %t12, 0
  br i1 %t13, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 88, i64 121)
  br label %xiao.fn.error
abi.ok12:
  %t14 = load ptr, ptr %xiao.return.source
  %t15 = icmp ne ptr %t14, null
  br i1 %t15, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t16 = load i1, ptr %xiao.return.temporary
  br i1 %t16, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t17 = call i32 @xiao_runtime_value_copy(ptr %t14, ptr %xiao.function.result)
  %t18 = icmp eq i32 %t17, 0
  br i1 %t18, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %xiao.fn.error
abi.ok14:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t19 = load %xiao.value, ptr %t14
  store %xiao.value %t19, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t14
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t20 = call i32 @xiao_runtime_error_class()
  %t21 = icmp eq i32 %t20, 0
  br i1 %t21, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 88, i64 121)
  br label %xiao.fn.error
abi.ok16:
  ret void
xiao.fn.error:
  %t22 = call i32 @xiao_runtime_error_class()
  %t23 = icmp eq i32 %t22, 2
  br i1 %t23, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t24 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes11, i64 0, i64 0
  %t25 = insertvalue %xiao.bytes zeroinitializer, ptr %t24, 0
  %t26 = insertvalue %xiao.bytes %t25, i64 5, 1
  %t27 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes12, i64 0, i64 0
  %t28 = insertvalue %xiao.bytes zeroinitializer, ptr %t27, 0
  %t29 = insertvalue %xiao.bytes %t28, i64 1, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t26, %xiao.bytes %t29, i64 88, i64 121)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}


@xiao_native_metadata = constant [132 x i8] c"\05\00\00\00\6D\00\00\00\01\00\00\00\58\49\41\4F\00\00\00\00\58\49\41\4F\4D\45\54\41\01\00\00\00\6D\00\00\00\19\00\01\00\00\00\00\00\19\00\01\00\00\00\00\00\62\00\00\00\00\00\00\00\21\00\00\00\40\00\00\00\01\00\00\00\19\00\01\00\00\00\00\00\18\00\00\00\78\38\36\5F\36\34\2D\75\6E\6B\6E\6F\77\6E\2D\6C\69\6E\75\78\2D\67\6E\75\05\00\00\00\30\2E\31\2E\30\08\00\00\00\70\6F\72\74\61\62\6C\65\00\00\00", section ".note.xiao", align 4
@llvm.used = appending global [1 x ptr] [ptr @xiao_native_metadata], section "llvm.metadata"
