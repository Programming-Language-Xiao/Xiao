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
declare i32 @xiao_runtime_error_raise_numeric(i32, ptr, i64, ptr, i64, i64, i64)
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
  %slot4 = alloca %xiao.value
  %slot5 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %slot2 = alloca %xiao.value
  %slot3 = alloca %xiao.value
  %slot1 = alloca %xiao.value
  %t3 = alloca %xiao.bytes
  %t8 = alloca %xiao.value, i64 0
  %t9 = alloca %xiao.value
  %t13 = alloca %xiao.bytes
  %t17 = alloca %xiao.value, i64 2
  %t20 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t29 = alloca %xiao.bytes
  %t32 = alloca %xiao.value
  %t36 = alloca %xiao.bytes
  %t40 = alloca %xiao.value, i64 2
  %t43 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t52 = alloca %xiao.bytes
  %t55 = alloca %xiao.value
  %t59 = alloca %xiao.bytes
  %t63 = alloca %xiao.value, i64 1
  %t65 = alloca %xiao.value
  %t72 = alloca %xiao.bytes
  %t75 = alloca %xiao.value
  %t79 = alloca %xiao.bytes
  %t83 = alloca %xiao.value, i64 1
  %t87 = alloca %xiao.value
  %t89 = alloca %xiao.value
  %t90 = alloca %xiao.value
  %t91 = alloca %xiao.value, i64 1
  %t93 = alloca %xiao.value
  %t100 = alloca %xiao.bytes
  %t103 = alloca %xiao.value
  %t107 = alloca %xiao.bytes
  %t111 = alloca %xiao.value, i64 1
  %t115 = alloca %xiao.value
  %t117 = alloca %xiao.value
  %t118 = alloca %xiao.value
  %t123 = alloca %xiao.value
  %t124 = alloca %xiao.value, i64 1
  %t128 = alloca %xiao.value
  %t130 = alloca %xiao.value
  %t131 = alloca %xiao.value
  %t134 = alloca %xiao.value
  %t135 = alloca %xiao.value, i64 1
  %t139 = alloca %xiao.value
  %t141 = alloca %xiao.value
  %t142 = alloca %xiao.value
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
  store %xiao.bytes %t2, ptr %t3
  %t4 = call i32 @xiao_runtime_language_context_set(ptr %t3)
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %xiao.error.terminal
abi.ok0:
  call void @xiao_runtime_concurrency_entry_begin()
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t9
  %t10 = getelementptr inbounds [16 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t11 = insertvalue %xiao.bytes zeroinitializer, ptr %t10, 0
  %t12 = insertvalue %xiao.bytes %t11, i64 15, 1
  store %xiao.bytes %t12, ptr %t13
  %t14 = call i32 @xiao_runtime_concurrency_call(ptr %t13, ptr %t8, i64 0, ptr %t9)
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok3, label %abi.status.fail4
abi.status.fail4:
  call i32 @xiao_runtime_error_attach_span(i64 126, i64 143)
  br label %dynamic.concurrency.fail2
abi.ok3:
  br label %dynamic.concurrency.ready5
dynamic.concurrency.fail2:
  br label %xiao.error.terminal
dynamic.concurrency.ready5:
  %t16 = load %xiao.value, ptr %t9
  call void @xiao_runtime_value_release_strong(ptr %slot3)
  store %xiao.value %t16, ptr %slot3
  %t18 = getelementptr inbounds %xiao.value, ptr %t17, i64 0
  store %xiao.value zeroinitializer, ptr %t18
  %t19 = getelementptr inbounds %xiao.value, ptr %t17, i64 1
  store %xiao.value zeroinitializer, ptr %t19
  store %xiao.value zeroinitializer, ptr %t20
  %t21 = call i32 @xiao_runtime_value_copy(ptr %slot3, ptr %t20)
  %t22 = icmp eq i32 %t21, 0
  br i1 %t22, label %abi.ok7, label %abi.status.fail8
abi.status.fail8:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %dynamic.concurrency.fail6
abi.ok7:
  %t23 = load %xiao.value, ptr %t20
  store %xiao.value %t23, ptr %t18
  store %xiao.value zeroinitializer, ptr %t25
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t25, i64 1)
  %t24 = load %xiao.value, ptr %t25
  store %xiao.value %t24, ptr %t19
  %t26 = getelementptr inbounds [11 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t27 = insertvalue %xiao.bytes zeroinitializer, ptr %t26, 0
  %t28 = insertvalue %xiao.bytes %t27, i64 10, 1
  store %xiao.bytes %t28, ptr %t29
  %t30 = call i32 @xiao_runtime_concurrency_cancellation_check(ptr %t29)
  %t31 = icmp eq i32 %t30, 0
  br i1 %t31, label %abi.ok9, label %abi.status.fail10
abi.status.fail10:
  call i32 @xiao_runtime_error_attach_span(i64 148, i64 163)
  br label %dynamic.concurrency.fail6
abi.ok9:
  store %xiao.value zeroinitializer, ptr %t32
  %t33 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t34 = insertvalue %xiao.bytes zeroinitializer, ptr %t33, 0
  %t35 = insertvalue %xiao.bytes %t34, i64 5, 1
  store %xiao.bytes %t35, ptr %t36
  %t37 = call i32 @xiao_runtime_concurrency_call_with_entry(ptr %t36, ptr @xiao.concurrent.trampoline.b882196fa25d2c70, ptr null, ptr %t17, i64 2, ptr %t32)
  %t38 = icmp eq i32 %t37, 0
  br i1 %t38, label %abi.ok11, label %abi.status.fail12
abi.status.fail12:
  call i32 @xiao_runtime_error_attach_span(i64 148, i64 163)
  br label %dynamic.concurrency.fail6
abi.ok11:
  br label %dynamic.concurrency.ready13
dynamic.concurrency.fail6:
  call void @xiao_runtime_value_release_strong(ptr %t19)
  call void @xiao_runtime_value_release_strong(ptr %t18)
  br label %xiao.error.terminal
dynamic.concurrency.ready13:
  call void @xiao_runtime_value_release_strong(ptr %t18)
  call void @xiao_runtime_value_release_strong(ptr %t19)
  %t39 = load %xiao.value, ptr %t32
  call void @xiao_runtime_value_release_strong(ptr %slot4)
  store %xiao.value %t39, ptr %slot4
  %t41 = getelementptr inbounds %xiao.value, ptr %t40, i64 0
  store %xiao.value zeroinitializer, ptr %t41
  %t42 = getelementptr inbounds %xiao.value, ptr %t40, i64 1
  store %xiao.value zeroinitializer, ptr %t42
  store %xiao.value zeroinitializer, ptr %t43
  %t44 = call i32 @xiao_runtime_value_copy(ptr %slot3, ptr %t43)
  %t45 = icmp eq i32 %t44, 0
  br i1 %t45, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %dynamic.concurrency.fail14
abi.ok15:
  %t46 = load %xiao.value, ptr %t43
  store %xiao.value %t46, ptr %t41
  store %xiao.value zeroinitializer, ptr %t48
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t48, i64 2)
  %t47 = load %xiao.value, ptr %t48
  store %xiao.value %t47, ptr %t42
  %t49 = getelementptr inbounds [11 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t50 = insertvalue %xiao.bytes zeroinitializer, ptr %t49, 0
  %t51 = insertvalue %xiao.bytes %t50, i64 10, 1
  store %xiao.bytes %t51, ptr %t52
  %t53 = call i32 @xiao_runtime_concurrency_cancellation_check(ptr %t52)
  %t54 = icmp eq i32 %t53, 0
  br i1 %t54, label %abi.ok17, label %abi.status.fail18
abi.status.fail18:
  call i32 @xiao_runtime_error_attach_span(i64 168, i64 183)
  br label %dynamic.concurrency.fail14
abi.ok17:
  store %xiao.value zeroinitializer, ptr %t55
  %t56 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t57 = insertvalue %xiao.bytes zeroinitializer, ptr %t56, 0
  %t58 = insertvalue %xiao.bytes %t57, i64 5, 1
  store %xiao.bytes %t58, ptr %t59
  %t60 = call i32 @xiao_runtime_concurrency_call_with_entry(ptr %t59, ptr @xiao.concurrent.trampoline.b882196fa25d2c70, ptr null, ptr %t40, i64 2, ptr %t55)
  %t61 = icmp eq i32 %t60, 0
  br i1 %t61, label %abi.ok19, label %abi.status.fail20
abi.status.fail20:
  call i32 @xiao_runtime_error_attach_span(i64 168, i64 183)
  br label %dynamic.concurrency.fail14
abi.ok19:
  br label %dynamic.concurrency.ready21
dynamic.concurrency.fail14:
  call void @xiao_runtime_value_release_strong(ptr %t42)
  call void @xiao_runtime_value_release_strong(ptr %t41)
  br label %xiao.error.terminal
dynamic.concurrency.ready21:
  call void @xiao_runtime_value_release_strong(ptr %t41)
  call void @xiao_runtime_value_release_strong(ptr %t42)
  %t62 = load %xiao.value, ptr %t55
  call void @xiao_runtime_value_release_strong(ptr %slot5)
  store %xiao.value %t62, ptr %slot5
  %t64 = getelementptr inbounds %xiao.value, ptr %t63, i64 0
  store %xiao.value zeroinitializer, ptr %t64
  store %xiao.value zeroinitializer, ptr %t65
  %t66 = call i32 @xiao_runtime_value_copy(ptr %slot4, ptr %t65)
  %t67 = icmp eq i32 %t66, 0
  br i1 %t67, label %abi.ok23, label %abi.status.fail24
abi.status.fail24:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %dynamic.concurrency.fail22
abi.ok23:
  %t68 = load %xiao.value, ptr %t65
  store %xiao.value %t68, ptr %t64
  %t69 = getelementptr inbounds [5 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t70 = insertvalue %xiao.bytes zeroinitializer, ptr %t69, 0
  %t71 = insertvalue %xiao.bytes %t70, i64 4, 1
  store %xiao.bytes %t71, ptr %t72
  %t73 = call i32 @xiao_runtime_concurrency_cancellation_check(ptr %t72)
  %t74 = icmp eq i32 %t73, 0
  br i1 %t74, label %abi.ok25, label %abi.status.fail26
abi.status.fail26:
  call i32 @xiao_runtime_error_attach_span(i64 190, i64 197)
  br label %dynamic.concurrency.fail22
abi.ok25:
  store %xiao.value zeroinitializer, ptr %t75
  %t76 = getelementptr inbounds [5 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t77 = insertvalue %xiao.bytes zeroinitializer, ptr %t76, 0
  %t78 = insertvalue %xiao.bytes %t77, i64 4, 1
  store %xiao.bytes %t78, ptr %t79
  %t80 = call i32 @xiao_runtime_concurrency_call(ptr %t79, ptr %t63, i64 1, ptr %t75)
  %t81 = icmp eq i32 %t80, 0
  br i1 %t81, label %abi.ok27, label %abi.status.fail28
abi.status.fail28:
  call i32 @xiao_runtime_error_attach_span(i64 190, i64 197)
  br label %dynamic.concurrency.fail22
abi.ok27:
  br label %dynamic.concurrency.ready29
dynamic.concurrency.fail22:
  call void @xiao_runtime_value_release_strong(ptr %t64)
  br label %xiao.error.terminal
dynamic.concurrency.ready29:
  call void @xiao_runtime_value_release_strong(ptr %t64)
  %t82 = load %xiao.value, ptr %t75
  %t84 = getelementptr inbounds %xiao.value, ptr %t83, i64 0
  store %xiao.value %t82, ptr %t84
  %t85 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t83, i64 1, i64 127)
  %t86 = icmp eq i32 %t85, 0
  br i1 %t86, label %abi.ok30, label %abi.status.fail31
abi.status.fail31:
  call i32 @xiao_runtime_error_attach_span(i64 184, i64 198)
  br label %xiao.error.terminal
abi.ok30:
  store %xiao.value %t82, ptr %t87
  call void @xiao_runtime_value_release_strong(ptr %t87)
  store %xiao.value zeroinitializer, ptr %t89
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t89)
  %t88 = load %xiao.value, ptr %t89
  store %xiao.value %t88, ptr %t90
  call void @xiao_runtime_value_release_strong(ptr %t90)
  %t92 = getelementptr inbounds %xiao.value, ptr %t91, i64 0
  store %xiao.value zeroinitializer, ptr %t92
  store %xiao.value zeroinitializer, ptr %t93
  %t94 = call i32 @xiao_runtime_value_copy(ptr %slot5, ptr %t93)
  %t95 = icmp eq i32 %t94, 0
  br i1 %t95, label %abi.ok33, label %abi.status.fail34
abi.status.fail34:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %dynamic.concurrency.fail32
abi.ok33:
  %t96 = load %xiao.value, ptr %t93
  store %xiao.value %t96, ptr %t92
  %t97 = getelementptr inbounds [5 x i8], ptr @.xiao.bytes8, i64 0, i64 0
  %t98 = insertvalue %xiao.bytes zeroinitializer, ptr %t97, 0
  %t99 = insertvalue %xiao.bytes %t98, i64 4, 1
  store %xiao.bytes %t99, ptr %t100
  %t101 = call i32 @xiao_runtime_concurrency_cancellation_check(ptr %t100)
  %t102 = icmp eq i32 %t101, 0
  br i1 %t102, label %abi.ok35, label %abi.status.fail36
abi.status.fail36:
  call i32 @xiao_runtime_error_attach_span(i64 205, i64 212)
  br label %dynamic.concurrency.fail32
abi.ok35:
  store %xiao.value zeroinitializer, ptr %t103
  %t104 = getelementptr inbounds [5 x i8], ptr @.xiao.bytes9, i64 0, i64 0
  %t105 = insertvalue %xiao.bytes zeroinitializer, ptr %t104, 0
  %t106 = insertvalue %xiao.bytes %t105, i64 4, 1
  store %xiao.bytes %t106, ptr %t107
  %t108 = call i32 @xiao_runtime_concurrency_call(ptr %t107, ptr %t91, i64 1, ptr %t103)
  %t109 = icmp eq i32 %t108, 0
  br i1 %t109, label %abi.ok37, label %abi.status.fail38
abi.status.fail38:
  call i32 @xiao_runtime_error_attach_span(i64 205, i64 212)
  br label %dynamic.concurrency.fail32
abi.ok37:
  br label %dynamic.concurrency.ready39
dynamic.concurrency.fail32:
  call void @xiao_runtime_value_release_strong(ptr %t92)
  br label %xiao.error.terminal
dynamic.concurrency.ready39:
  call void @xiao_runtime_value_release_strong(ptr %t92)
  %t110 = load %xiao.value, ptr %t103
  %t112 = getelementptr inbounds %xiao.value, ptr %t111, i64 0
  store %xiao.value %t110, ptr %t112
  %t113 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t111, i64 1, i64 127)
  %t114 = icmp eq i32 %t113, 0
  br i1 %t114, label %abi.ok40, label %abi.status.fail41
abi.status.fail41:
  call i32 @xiao_runtime_error_attach_span(i64 199, i64 213)
  br label %xiao.error.terminal
abi.ok40:
  store %xiao.value %t110, ptr %t115
  call void @xiao_runtime_value_release_strong(ptr %t115)
  store %xiao.value zeroinitializer, ptr %t117
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t117)
  %t116 = load %xiao.value, ptr %t117
  store %xiao.value %t116, ptr %t118
  call void @xiao_runtime_value_release_strong(ptr %t118)
  %t119 = load atomic i64, ptr @xiao.hook.2b6b3ee4313bd5a2 monotonic, align 8
  %t120 = icmp ne i64 %t119, 0
  %t121 = zext i1 %t120 to i8
  store %xiao.value zeroinitializer, ptr %t123
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t123, i8 %t121)
  %t122 = load %xiao.value, ptr %t123
  %t125 = getelementptr inbounds %xiao.value, ptr %t124, i64 0
  store %xiao.value %t122, ptr %t125
  %t126 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t124, i64 1, i64 127)
  %t127 = icmp eq i32 %t126, 0
  br i1 %t127, label %abi.ok42, label %abi.status.fail43
abi.status.fail43:
  call i32 @xiao_runtime_error_attach_span(i64 214, i64 232)
  br label %xiao.error.terminal
abi.ok42:
  store %xiao.value %t122, ptr %t128
  call void @xiao_runtime_value_release_strong(ptr %t128)
  store %xiao.value zeroinitializer, ptr %t130
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t130)
  %t129 = load %xiao.value, ptr %t130
  store %xiao.value %t129, ptr %t131
  call void @xiao_runtime_value_release_strong(ptr %t131)
  %t132 = load atomic i64, ptr @xiao.hook.150b8c1ffcc58bf1 monotonic, align 8
  store %xiao.value zeroinitializer, ptr %t134
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t134, i64 %t132)
  %t133 = load %xiao.value, ptr %t134
  %t136 = getelementptr inbounds %xiao.value, ptr %t135, i64 0
  store %xiao.value %t133, ptr %t136
  %t137 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t135, i64 1, i64 127)
  %t138 = icmp eq i32 %t137, 0
  br i1 %t138, label %abi.ok44, label %abi.status.fail45
abi.status.fail45:
  call i32 @xiao_runtime_error_attach_span(i64 233, i64 251)
  br label %xiao.error.terminal
abi.ok44:
  store %xiao.value %t133, ptr %t139
  call void @xiao_runtime_value_release_strong(ptr %t139)
  store %xiao.value zeroinitializer, ptr %t141
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t141)
  %t140 = load %xiao.value, ptr %t141
  store %xiao.value %t140, ptr %t142
  call void @xiao_runtime_value_release_strong(ptr %t142)
  call void @xiao_runtime_value_release_strong(ptr %slot5)
  call void @xiao_runtime_value_release_strong(ptr %slot4)
  call void @xiao_runtime_value_release_strong(ptr %slot3)
  call i32 @xiao_runtime_concurrency_finish()
  %t143 = call i32 @xiao_runtime_error_class()
  %t144 = icmp eq i32 %t143, 0
  br i1 %t144, label %abi.ok46, label %abi.status.fail47
abi.status.fail47:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %xiao.error.terminal
abi.ok46:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t145 = call i32 @xiao_runtime_error_class()
  %t146 = icmp eq i32 %t145, 2
  br i1 %t146, label %xiao.error.report48, label %xiao.error.unmatched49
xiao.error.unmatched49:
  call void @xiao_runtime_value_release_strong(ptr %slot5)
  call void @xiao_runtime_value_release_strong(ptr %slot4)
  call void @xiao_runtime_value_release_strong(ptr %slot3)
  br label %xiao.error.report48
xiao.error.report48:
  call i32 @xiao_runtime_concurrency_finish()
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t147 = call i32 @xiao_runtime_error_exit_code()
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
  %t6 = alloca %xiao.bytes
  %t9 = alloca %xiao.value
  %t28 = alloca %xiao.bytes
  %t32 = alloca %xiao.bytes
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
  store %xiao.bytes %t5, ptr %t6
  %t7 = call i32 @xiao_runtime_concurrency_cancellation_check(ptr %t6)
  %t8 = icmp eq i32 %t7, 0
  br i1 %t8, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 112, i64 120)
  br label %xiao.fn.error
abi.ok8:
  store %xiao.value zeroinitializer, ptr %t9
  %t10 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t9)
  %t11 = icmp eq i32 %t10, 0
  br i1 %t11, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %xiao.fn.error
abi.ok10:
  %t12 = load %xiao.value, ptr %t9
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t12, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t13 = call i32 @xiao_runtime_error_class()
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 88, i64 121)
  br label %xiao.fn.error
abi.ok12:
  %t15 = load ptr, ptr %xiao.return.source
  %t16 = icmp ne ptr %t15, null
  br i1 %t16, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t17 = load i1, ptr %xiao.return.temporary
  br i1 %t17, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t18 = call i32 @xiao_runtime_value_copy(ptr %t15, ptr %xiao.function.result)
  %t19 = icmp eq i32 %t18, 0
  br i1 %t19, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 252)
  br label %xiao.fn.error
abi.ok14:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t20 = load %xiao.value, ptr %t15
  store %xiao.value %t20, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t15
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t21 = call i32 @xiao_runtime_error_class()
  %t22 = icmp eq i32 %t21, 0
  br i1 %t22, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 88, i64 121)
  br label %xiao.fn.error
abi.ok16:
  ret void
xiao.fn.error:
  %t23 = call i32 @xiao_runtime_error_class()
  %t24 = icmp eq i32 %t23, 2
  br i1 %t24, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t25 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes11, i64 0, i64 0
  %t26 = insertvalue %xiao.bytes zeroinitializer, ptr %t25, 0
  %t27 = insertvalue %xiao.bytes %t26, i64 5, 1
  store %xiao.bytes %t27, ptr %t28
  %t29 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes12, i64 0, i64 0
  %t30 = insertvalue %xiao.bytes zeroinitializer, ptr %t29, 0
  %t31 = insertvalue %xiao.bytes %t30, i64 1, 1
  store %xiao.bytes %t31, ptr %t32
  call void @xiao_runtime_error_push_native_frame(ptr %t28, ptr %t32, i64 88, i64 121)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}


@xiao_native_metadata = constant [107 x i8] c"\58\49\41\4F\4D\45\54\41\01\00\00\00\6B\00\00\00\19\00\01\00\00\00\00\00\19\00\01\00\00\00\00\00\62\00\00\00\00\00\00\00\21\00\00\00\40\00\00\00\01\00\00\00\19\00\01\00\00\00\00\00\16\00\00\00\78\38\36\5F\36\34\2D\70\63\2D\77\69\6E\64\6F\77\73\2D\6D\73\76\63\05\00\00\00\30\2E\31\2E\30\08\00\00\00\70\6F\72\74\61\62\6C\65", section ".xiaomta", align 4
@llvm.used = appending global [2 x ptr] [ptr @xiao_native_metadata, ptr @xiao_runtime_value_release_weak], section "llvm.metadata"
