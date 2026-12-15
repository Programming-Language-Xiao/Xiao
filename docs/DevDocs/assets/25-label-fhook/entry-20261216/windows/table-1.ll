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

; xiao.source-map statement 0..128
; xiao.source-map statement 128..155
; xiao.source-map statement 156..175
; xiao.source-map statement 176..195
; xiao.source-map statement 196..223
@xiao.hook.3dbc2cc7dff04f0d = internal global i64 0, align 8
@xiao.hook.5452bf8c1495a4ce = internal global i64 0, align 8
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.table1 = private unnamed_addr constant [2 x i8] c"T\00"
@.xiao.bytes2 = private unnamed_addr constant [16 x i8] c"backtick:\E5\A4\84\E7\90\86\00"
@.xiao.bytes3 = private unnamed_addr constant [16 x i8] c"backtick:\E5\A4\84\E7\90\86\00"
@.xiao.bytes4 = private unnamed_addr constant [16 x i8] c"backtick:\E5\A4\84\E7\90\86\00"
@.xiao.bytes5 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes6 = private unnamed_addr constant [7 x i8] c"\E5\A4\84\E7\90\86\00"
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
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.bytes
  %t8 = alloca %xiao.value, i64 0
  %t12 = alloca %xiao.table.descriptor
  %t17 = alloca %xiao.table.method, i64 1
  %t38 = alloca %xiao.table.descriptor.v2
  %t39 = alloca ptr
  %t44 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t48 = alloca %xiao.value, i64 1
  %t52 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t55 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t60 = alloca %xiao.value
  %t61 = alloca %xiao.value, i64 0
  %t62 = alloca %xiao.value
  %t66 = alloca %xiao.bytes
  %t70 = alloca %xiao.value, i64 1
  %t74 = alloca %xiao.value
  %t76 = alloca %xiao.value
  %t77 = alloca %xiao.value
  %t78 = alloca %xiao.value
  %t82 = alloca %xiao.value
  %t83 = alloca %xiao.value, i64 0
  %t84 = alloca %xiao.value
  %t88 = alloca %xiao.bytes
  %t92 = alloca %xiao.value, i64 1
  %t96 = alloca %xiao.value
  %t98 = alloca %xiao.value
  %t99 = alloca %xiao.value
  %t104 = alloca %xiao.value
  %t105 = alloca %xiao.value, i64 1
  %t109 = alloca %xiao.value
  %t111 = alloca %xiao.value
  %t112 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t9 = getelementptr inbounds [2 x i8], ptr @.xiao.table1, i64 0, i64 0
  %t10 = insertvalue %xiao.bytes zeroinitializer, ptr %t9, 0
  %t11 = insertvalue %xiao.bytes %t10, i64 1, 1
  %t13 = insertvalue %xiao.table.descriptor zeroinitializer, %xiao.bytes %t11, 0
  %t14 = insertvalue %xiao.table.descriptor %t13, i32 0, 1
  %t15 = insertvalue %xiao.table.descriptor %t14, ptr null, 2
  %t16 = insertvalue %xiao.table.descriptor %t15, i64 0, 3
  store %xiao.table.descriptor %t16, ptr %t12
  %t18 = getelementptr inbounds [16 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t19 = insertvalue %xiao.bytes zeroinitializer, ptr %t18, 0
  %t20 = insertvalue %xiao.bytes %t19, i64 15, 1
  %t21 = insertvalue %xiao.table.method zeroinitializer, %xiao.bytes %t20, 0
  %t22 = insertvalue %xiao.table.method %t21, i64 10690710894943133111, 1
  %t23 = insertvalue %xiao.table.method %t22, ptr null, 2
  %t24 = insertvalue %xiao.table.method %t23, i64 0, 3
  %t25 = insertvalue %xiao.table.method %t24, i32 2, 4
  %t26 = insertvalue %xiao.table.method %t25, i8 1, 5
  %t27 = insertvalue %xiao.table.method %t26, ptr @xiao.table.0.method.0, 6
  %t28 = getelementptr %xiao.table.method, ptr %t17, i64 0
  store %xiao.table.method %t27, ptr %t28
  %t29 = load %xiao.table.descriptor, ptr %t12
  %t30 = insertvalue %xiao.table.descriptor.v2 zeroinitializer, i32 88, 0
  %t31 = insertvalue %xiao.table.descriptor.v2 %t30, i32 1, 1
  %t32 = insertvalue %xiao.table.descriptor.v2 %t31, %xiao.table.descriptor %t29, 2
  %t33 = insertvalue %xiao.table.descriptor.v2 %t32, ptr %t17, 3
  %t34 = insertvalue %xiao.table.descriptor.v2 %t33, i64 1, 4
  %t35 = insertvalue %xiao.table.descriptor.v2 %t34, ptr @xiao.table.0.fields, 5
  %t36 = insertvalue %xiao.table.descriptor.v2 %t35, ptr null, 6
  %t37 = insertvalue %xiao.table.descriptor.v2 %t36, ptr null, 7
  store %xiao.table.descriptor.v2 %t37, ptr %t38
  store ptr null, ptr %t39
  %t40 = call i32 @xiao_runtime_table_new_v2_with_args(ptr %t38, ptr %t8, i64 0, ptr %t39)
  %t41 = icmp eq i32 %t40, 0
  br i1 %t41, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok2:
  %t42 = load ptr, ptr %t39
  store %xiao.value zeroinitializer, ptr %t44
  call void @xiao_runtime_value_table_owned(ptr sret(%xiao.value) %t44, ptr %t42)
  %t43 = load %xiao.value, ptr %t44
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t43, ptr %slot0
  %t45 = load atomic i64, ptr @xiao.hook.5452bf8c1495a4ce monotonic, align 8
  store %xiao.value zeroinitializer, ptr %t47
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t47, i64 %t45)
  %t46 = load %xiao.value, ptr %t47
  %t49 = getelementptr inbounds %xiao.value, ptr %t48, i64 0
  store %xiao.value %t46, ptr %t49
  %t50 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t48, i64 1, i64 127)
  %t51 = icmp eq i32 %t50, 0
  br i1 %t51, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 128, i64 155)
  br label %xiao.error.terminal
abi.ok4:
  store %xiao.value %t46, ptr %t52
  call void @xiao_runtime_value_release_strong(ptr %t52)
  store %xiao.value zeroinitializer, ptr %t54
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t54)
  %t53 = load %xiao.value, ptr %t54
  store %xiao.value %t53, ptr %t55
  call void @xiao_runtime_value_release_strong(ptr %t55)
  store %xiao.value zeroinitializer, ptr %t56
  %t57 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t56)
  %t58 = icmp eq i32 %t57, 0
  br i1 %t58, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok6:
  %t59 = load %xiao.value, ptr %t56
  store %xiao.value zeroinitializer, ptr %t60
  store %xiao.value %t59, ptr %t60
  store %xiao.value zeroinitializer, ptr %t62
  %t63 = getelementptr inbounds [16 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t64 = insertvalue %xiao.bytes zeroinitializer, ptr %t63, 0
  %t65 = insertvalue %xiao.bytes %t64, i64 15, 1
  store %xiao.bytes %t65, ptr %t66
  %t67 = call i32 @xiao_runtime_table_call(ptr %t60, ptr %t66, i64 10690710894943133111, ptr %t61, i64 0, ptr %t62)
  %t68 = icmp eq i32 %t67, 0
  br i1 %t68, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 162, i64 174)
  br label %table.call.fail8
abi.ok10:
  call void @xiao_runtime_value_release_any(ptr %t60)
  br label %table.call.continue9
table.call.fail8:
  call void @xiao_runtime_value_release_any(ptr %t60)
  br label %xiao.error.terminal
table.call.continue9:
  %t69 = load %xiao.value, ptr %t62
  %t71 = getelementptr inbounds %xiao.value, ptr %t70, i64 0
  store %xiao.value %t69, ptr %t71
  %t72 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t70, i64 1, i64 127)
  %t73 = icmp eq i32 %t72, 0
  br i1 %t73, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 156, i64 175)
  br label %xiao.error.terminal
abi.ok12:
  store %xiao.value %t69, ptr %t74
  call void @xiao_runtime_value_release_strong(ptr %t74)
  store %xiao.value zeroinitializer, ptr %t76
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t76)
  %t75 = load %xiao.value, ptr %t76
  store %xiao.value %t75, ptr %t77
  call void @xiao_runtime_value_release_strong(ptr %t77)
  store %xiao.value zeroinitializer, ptr %t78
  %t79 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t78)
  %t80 = icmp eq i32 %t79, 0
  br i1 %t80, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok14:
  %t81 = load %xiao.value, ptr %t78
  store %xiao.value zeroinitializer, ptr %t82
  store %xiao.value %t81, ptr %t82
  store %xiao.value zeroinitializer, ptr %t84
  %t85 = getelementptr inbounds [16 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t86 = insertvalue %xiao.bytes zeroinitializer, ptr %t85, 0
  %t87 = insertvalue %xiao.bytes %t86, i64 15, 1
  store %xiao.bytes %t87, ptr %t88
  %t89 = call i32 @xiao_runtime_table_call(ptr %t82, ptr %t88, i64 10690710894943133111, ptr %t83, i64 0, ptr %t84)
  %t90 = icmp eq i32 %t89, 0
  br i1 %t90, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 182, i64 194)
  br label %table.call.fail16
abi.ok18:
  call void @xiao_runtime_value_release_any(ptr %t82)
  br label %table.call.continue17
table.call.fail16:
  call void @xiao_runtime_value_release_any(ptr %t82)
  br label %xiao.error.terminal
table.call.continue17:
  %t91 = load %xiao.value, ptr %t84
  %t93 = getelementptr inbounds %xiao.value, ptr %t92, i64 0
  store %xiao.value %t91, ptr %t93
  %t94 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t92, i64 1, i64 127)
  %t95 = icmp eq i32 %t94, 0
  br i1 %t95, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 176, i64 195)
  br label %xiao.error.terminal
abi.ok20:
  store %xiao.value %t91, ptr %t96
  call void @xiao_runtime_value_release_strong(ptr %t96)
  store %xiao.value zeroinitializer, ptr %t98
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t98)
  %t97 = load %xiao.value, ptr %t98
  store %xiao.value %t97, ptr %t99
  call void @xiao_runtime_value_release_strong(ptr %t99)
  %t100 = load atomic i64, ptr @xiao.hook.3dbc2cc7dff04f0d monotonic, align 8
  %t101 = icmp ne i64 %t100, 0
  %t102 = zext i1 %t101 to i8
  store %xiao.value zeroinitializer, ptr %t104
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t104, i8 %t102)
  %t103 = load %xiao.value, ptr %t104
  %t106 = getelementptr inbounds %xiao.value, ptr %t105, i64 0
  store %xiao.value %t103, ptr %t106
  %t107 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t105, i64 1, i64 127)
  %t108 = icmp eq i32 %t107, 0
  br i1 %t108, label %abi.ok22, label %abi.status.fail23
abi.status.fail23:
  call i32 @xiao_runtime_error_attach_span(i64 196, i64 223)
  br label %xiao.error.terminal
abi.ok22:
  store %xiao.value %t103, ptr %t109
  call void @xiao_runtime_value_release_strong(ptr %t109)
  store %xiao.value zeroinitializer, ptr %t111
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t111)
  %t110 = load %xiao.value, ptr %t111
  store %xiao.value %t110, ptr %t112
  call void @xiao_runtime_value_release_strong(ptr %t112)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t113 = call i32 @xiao_runtime_error_class()
  %t114 = icmp eq i32 %t113, 0
  br i1 %t114, label %abi.ok24, label %abi.status.fail25
abi.status.fail25:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok24:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t115 = call i32 @xiao_runtime_error_class()
  %t116 = icmp eq i32 %t115, 2
  br i1 %t116, label %xiao.error.report26, label %xiao.error.unmatched27
xiao.error.unmatched27:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  br label %xiao.error.report26
xiao.error.report26:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t117 = call i32 @xiao_runtime_error_exit_code()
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
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot0 = alloca %xiao.value
  %t5 = alloca %xiao.value
  %t21 = alloca %xiao.bytes
  %t25 = alloca %xiao.bytes
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.receiver, ptr %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot0
  store atomic i64 1, ptr @xiao.hook.3dbc2cc7dff04f0d monotonic, align 8
  br label %hook5.loop
hook5.loop:
  %hook5.old = load atomic i64, ptr @xiao.hook.5452bf8c1495a4ce monotonic, align 8
  %hook5.full = icmp eq i64 %hook5.old, 9223372036854775807
  br i1 %hook5.full, label %hook.overflow6, label %hook5.try
hook5.try:
  %hook5.next = add nsw i64 %hook5.old, 1
  %hook5.pair = cmpxchg ptr @xiao.hook.5452bf8c1495a4ce, i64 %hook5.old, i64 %hook5.next monotonic monotonic, align 8
  %hook5.ok = extractvalue { i64, i1 } %hook5.pair, 1
  br i1 %hook5.ok, label %hook5.done, label %hook5.loop
hook5.done:
  br label %hook.continue7
hook.overflow6:
  call i32 @xiao_runtime_error_raise_numeric(i32 0, ptr null, i64 0, ptr null, i64 0, i64 68, i64 128)
  br label %xiao.fn.error
hook.continue7:
  %t3 = load atomic i64, ptr @xiao.hook.5452bf8c1495a4ce monotonic, align 8
  store %xiao.value zeroinitializer, ptr %t5
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t5, i64 %t3)
  %t4 = load %xiao.value, ptr %t5
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  store %xiao.value %t4, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  %t6 = call i32 @xiao_runtime_error_class()
  %t7 = icmp eq i32 %t6, 0
  br i1 %t7, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 68, i64 128)
  br label %xiao.fn.error
abi.ok8:
  %t8 = load ptr, ptr %xiao.return.source
  %t9 = icmp ne ptr %t8, null
  br i1 %t9, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t10 = load i1, ptr %xiao.return.temporary
  br i1 %t10, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t11 = call i32 @xiao_runtime_value_copy(ptr %t8, ptr %xiao.function.result)
  %t12 = icmp eq i32 %t11, 0
  br i1 %t12, label %abi.ok10, label %abi.status.fail11
abi.status.fail11:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok10:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t13 = load %xiao.value, ptr %t8
  store %xiao.value %t13, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t8
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  %t14 = call i32 @xiao_runtime_error_class()
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 68, i64 128)
  br label %xiao.fn.error
abi.ok12:
  ret i32 0
xiao.fn.error:
  %t16 = call i32 @xiao_runtime_error_class()
  %t17 = icmp eq i32 %t16, 2
  br i1 %t17, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_any(ptr %slot0)
  call void @xiao_runtime_value_release_any(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_any(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t18 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t19 = insertvalue %xiao.bytes zeroinitializer, ptr %t18, 0
  %t20 = insertvalue %xiao.bytes %t19, i64 5, 1
  store %xiao.bytes %t20, ptr %t21
  %t22 = getelementptr inbounds [7 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t23 = insertvalue %xiao.bytes zeroinitializer, ptr %t22, 0
  %t24 = insertvalue %xiao.bytes %t23, i64 6, 1
  store %xiao.bytes %t24, ptr %t25
  call void @xiao_runtime_error_push_native_frame(ptr %t21, ptr %t25, i64 68, i64 128)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  %t26 = call i32 @xiao_runtime_error_class()
  ret i32 %t26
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 128)
  br label %xiao.fn.error
abi.ok2:
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  %t7 = call i32 @xiao_runtime_error_class()
  %t8 = icmp eq i32 %t7, 0
  br i1 %t8, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 128)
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
  call void @xiao_runtime_error_push_native_frame(ptr %t14, ptr %t18, i64 0, i64 128)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  %t19 = call i32 @xiao_runtime_error_class()
  ret i32 %t19
}


@llvm.used = appending global [1 x ptr] [ptr @xiao_runtime_value_release_weak], section "llvm.metadata"
