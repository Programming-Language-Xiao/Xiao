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

; xiao.source-map statement 16..44
; xiao.source-map return 35..43
; xiao.source-map try 44..121
; xiao.source-map statement 52..55
; xiao.source-map catch 56..121
; xiao.source-map statement 77..97
; xiao.source-map statement 102..120
@xiao.hook.2927b14832e11e1e = internal global i64 9223372036854775807, align 8
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [6 x i8] c"Error\00"
@.xiao.bytes2 = private unnamed_addr constant [12 x i8] c"error_value\00"
@.xiao.str3 = private unnamed_addr constant [16 x i8] c"X06-RUNTIME-004\00"
@.xiao.bytes4 = private unnamed_addr constant [12 x i8] c"MemoryError\00"
@.xiao.bytes5 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes6 = private unnamed_addr constant [2 x i8] c"f\00"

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
  %t8 = alloca %xiao.value
  %t12 = alloca %xiao.value
  %t18 = alloca %xiao.bytes
  %t21 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t33 = alloca %xiao.bytes
  %t36 = alloca %xiao.value
  %t37 = alloca %xiao.bytes
  %t40 = alloca %xiao.value
  %t45 = alloca %xiao.bytes
  %t46 = alloca ptr
  %t51 = alloca %xiao.value
  %t52 = alloca %xiao.value
  %t56 = alloca %xiao.bytes
  %t57 = alloca %xiao.error.location
  %t62 = alloca %xiao.value
  %t63 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t67 = alloca %xiao.error.location
  %t71 = alloca %xiao.value
  %t73 = alloca %xiao.bytes
  %t74 = alloca ptr
  %t77 = alloca %xiao.value
  %t80 = alloca %xiao.value
  %t81 = alloca %xiao.value
  %t82 = alloca %xiao.value, i64 1
  %t86 = alloca %xiao.value
  %t88 = alloca %xiao.value
  %t89 = alloca %xiao.value
  %t92 = alloca %xiao.value
  %t93 = alloca %xiao.value, i64 1
  %t97 = alloca %xiao.value
  %t99 = alloca %xiao.value
  %t100 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 121)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  br label %dynamic.call.arguments.ready6
dynamic.call.arguments.fail5:
  br label %dynamic.try.dispatch2
dynamic.call.arguments.ready6:
  store %xiao.value zeroinitializer, ptr %t8
  call void @xiao.fn.92179f5254af9ac2(ptr %t8)
  %t9 = call i32 @xiao_runtime_error_class()
  %t10 = icmp eq i32 %t9, 0
  br i1 %t10, label %dynamic.call.ok7, label %dynamic.call.fail8
dynamic.call.fail8:
  br label %dynamic.try.dispatch2
dynamic.call.ok7:
  %t11 = load %xiao.value, ptr %t8
  store %xiao.value %t11, ptr %t12
  call void @xiao_runtime_value_release_strong(ptr %t12)
  br label %dynamic.try.normal3
dynamic.try.normal3:
  br label %dynamic.try.continue4
dynamic.try.dispatch2:
  %t13 = call i32 @xiao_runtime_error_class()
  %t14 = icmp eq i32 %t13, 2
  br i1 %t14, label %xiao.error.terminal, label %dynamic.try.recoverable9
dynamic.try.recoverable9:
  %t15 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t16 = insertvalue %xiao.bytes zeroinitializer, ptr %t15, 0
  %t17 = insertvalue %xiao.bytes %t16, i64 5, 1
  store %xiao.bytes %t17, ptr %t18
  %t19 = call i32 @xiao_runtime_error_matches(ptr %t18)
  %t20 = icmp eq i32 %t19, 1
  br i1 %t20, label %dynamic.try.catch011, label %dynamic.try.unmatched10
dynamic.try.unmatched10:
  br label %xiao.error.terminal
dynamic.try.catch011:
  br label %dynamic.try.catch0.body12
dynamic.try.catch0.body12:
  store %xiao.value zeroinitializer, ptr %t21
  %t22 = call i32 @xiao_runtime_error_take(ptr %t21)
  %t23 = icmp eq i32 %t22, 0
  br i1 %t23, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 56, i64 121)
  br label %xiao.error.terminal
abi.ok13:
  %t24 = load %xiao.value, ptr %t21
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t24, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t25
  %t26 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t25)
  %t27 = icmp eq i32 %t26, 0
  br i1 %t27, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 121)
  br label %dynamic.try.catch0.fail15
abi.ok16:
  %t28 = load %xiao.value, ptr %t25
  store %xiao.value %t28, ptr %t29
  %t30 = getelementptr inbounds [12 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t31 = insertvalue %xiao.bytes zeroinitializer, ptr %t30, 0
  %t32 = insertvalue %xiao.bytes %t31, i64 11, 1
  store %xiao.bytes %t32, ptr %t33
  %t34 = call i32 @xiao_runtime_dynamic_check(ptr %t33, ptr %t29)
  %t35 = icmp eq i32 %t34, 0
  br i1 %t35, label %error.code.operation.ok18, label %error.code.operation.fail19
error.code.operation.fail19:
  store %xiao.value %t28, ptr %t36
  call void @xiao_runtime_value_release_strong(ptr %t36)
  call i32 @xiao_runtime_error_attach_span(i64 83, i64 96)
  br label %dynamic.try.catch0.fail15
error.code.operation.ok18:
  store %xiao.bytes zeroinitializer, ptr %t37
  %t38 = call i32 @xiao_runtime_error_code(ptr %t29, ptr %t37)
  %t39 = icmp eq i32 %t38, 0
  br i1 %t39, label %error.code.view.ok20, label %error.code.view.fail21
error.code.view.fail21:
  store %xiao.value %t28, ptr %t40
  call void @xiao_runtime_value_release_strong(ptr %t40)
  %t41 = icmp eq i32 %t38, 3
  br i1 %t41, label %error.code.invalid.handle22, label %error.code.invalid.abi23
error.code.invalid.abi23:
  call void @xiao_runtime_fatal_abi()
  unreachable
error.code.invalid.handle22:
  %t42 = getelementptr inbounds [16 x i8], ptr @.xiao.str3, i64 0, i64 0
  %t43 = insertvalue %xiao.bytes zeroinitializer, ptr %t42, 0
  %t44 = insertvalue %xiao.bytes %t43, i64 15, 1
  store %xiao.bytes %t44, ptr %t45
  store ptr null, ptr %t46
  %t47 = call i32 @xiao_runtime_string_new(ptr %t45, ptr %t46)
  %t48 = icmp eq i32 %t47, 0
  br i1 %t48, label %abi.ok24, label %abi.status.fail25
abi.status.fail25:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 121)
  br label %dynamic.try.catch0.fail15
abi.ok24:
  %t49 = load ptr, ptr %t46
  store %xiao.value zeroinitializer, ptr %t51
  call void @xiao_runtime_value_str_owned(ptr sret(%xiao.value) %t51, ptr %t49)
  %t50 = load %xiao.value, ptr %t51
  store %xiao.value %t50, ptr %t52
  %t53 = getelementptr inbounds [12 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t54 = insertvalue %xiao.bytes zeroinitializer, ptr %t53, 0
  %t55 = insertvalue %xiao.bytes %t54, i64 11, 1
  store %xiao.bytes %t55, ptr %t56
  %t58 = insertvalue %xiao.error.location zeroinitializer, i64 83, 0
  %t59 = insertvalue %xiao.error.location %t58, i64 96, 1
  %t60 = insertvalue %xiao.error.location %t59, i8 1, 2
  store %xiao.error.location %t60, ptr %t57
  store %xiao.value zeroinitializer, ptr %t62
  call void @xiao_runtime_error_new_values(ptr sret(%xiao.value) %t62, ptr %t56, ptr %t52, ptr null, ptr %t57)
  %t61 = load %xiao.value, ptr %t62
  store %xiao.value %t50, ptr %t63
  call void @xiao_runtime_value_release_strong(ptr %t63)
  %t64 = call i32 @xiao_runtime_error_class()
  %t65 = icmp eq i32 %t64, 0
  br i1 %t65, label %abi.error.ok26, label %abi.error.fail27
abi.error.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 83, i64 96)
  br label %dynamic.try.catch0.fail15
abi.error.ok26:
  store %xiao.value %t61, ptr %t66
  %t68 = insertvalue %xiao.error.location zeroinitializer, i64 83, 0
  %t69 = insertvalue %xiao.error.location %t68, i64 96, 1
  %t70 = insertvalue %xiao.error.location %t69, i8 1, 2
  store %xiao.error.location %t70, ptr %t67
  call i32 @xiao_runtime_error_raise_value(ptr %t66, ptr %t67)
  store %xiao.value %t61, ptr %t71
  call void @xiao_runtime_value_release_strong(ptr %t71)
  br label %dynamic.try.catch0.fail15
error.code.view.ok20:
  %t72 = load %xiao.bytes, ptr %t37
  store %xiao.bytes %t72, ptr %t73
  store ptr null, ptr %t74
  %t75 = call i32 @xiao_runtime_string_new(ptr %t73, ptr %t74)
  %t76 = icmp eq i32 %t75, 0
  br i1 %t76, label %error.code.operation.ok28, label %error.code.operation.fail29
error.code.operation.fail29:
  store %xiao.value %t28, ptr %t77
  call void @xiao_runtime_value_release_strong(ptr %t77)
  call i32 @xiao_runtime_error_attach_span(i64 83, i64 96)
  br label %dynamic.try.catch0.fail15
error.code.operation.ok28:
  %t78 = load ptr, ptr %t74
  store %xiao.value zeroinitializer, ptr %t80
  call void @xiao_runtime_value_str_owned(ptr sret(%xiao.value) %t80, ptr %t78)
  %t79 = load %xiao.value, ptr %t80
  store %xiao.value %t28, ptr %t81
  call void @xiao_runtime_value_release_strong(ptr %t81)
  %t83 = getelementptr inbounds %xiao.value, ptr %t82, i64 0
  store %xiao.value %t79, ptr %t83
  %t84 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t82, i64 1, i64 127)
  %t85 = icmp eq i32 %t84, 0
  br i1 %t85, label %abi.ok30, label %abi.status.fail31
abi.status.fail31:
  call i32 @xiao_runtime_error_attach_span(i64 77, i64 97)
  br label %dynamic.try.catch0.fail15
abi.ok30:
  store %xiao.value %t79, ptr %t86
  call void @xiao_runtime_value_release_strong(ptr %t86)
  store %xiao.value zeroinitializer, ptr %t88
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t88)
  %t87 = load %xiao.value, ptr %t88
  store %xiao.value %t87, ptr %t89
  call void @xiao_runtime_value_release_strong(ptr %t89)
  %t90 = load atomic i64, ptr @xiao.hook.2927b14832e11e1e monotonic, align 8
  store %xiao.value zeroinitializer, ptr %t92
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t92, i64 %t90)
  %t91 = load %xiao.value, ptr %t92
  %t94 = getelementptr inbounds %xiao.value, ptr %t93, i64 0
  store %xiao.value %t91, ptr %t94
  %t95 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t93, i64 1, i64 127)
  %t96 = icmp eq i32 %t95, 0
  br i1 %t96, label %abi.ok32, label %abi.status.fail33
abi.status.fail33:
  call i32 @xiao_runtime_error_attach_span(i64 102, i64 120)
  br label %dynamic.try.catch0.fail15
abi.ok32:
  store %xiao.value %t91, ptr %t97
  call void @xiao_runtime_value_release_strong(ptr %t97)
  store %xiao.value zeroinitializer, ptr %t99
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t99)
  %t98 = load %xiao.value, ptr %t99
  store %xiao.value %t98, ptr %t100
  call void @xiao_runtime_value_release_strong(ptr %t100)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  br label %dynamic.try.continue4
dynamic.try.catch0.fail15:
  %t101 = call i32 @xiao_runtime_error_class()
  %t102 = icmp eq i32 %t101, 2
  br i1 %t102, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable34
dynamic.error-cleanup.recoverable34:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  br label %xiao.error.terminal
dynamic.try.continue4:
  %t103 = call i32 @xiao_runtime_error_class()
  %t104 = icmp eq i32 %t103, 0
  br i1 %t104, label %abi.ok35, label %abi.status.fail36
abi.status.fail36:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 121)
  br label %xiao.error.terminal
abi.ok35:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t105 = call i32 @xiao_runtime_error_class()
  %t106 = icmp eq i32 %t105, 2
  br i1 %t106, label %xiao.error.report37, label %xiao.error.unmatched38
xiao.error.unmatched38:
  br label %xiao.error.report37
xiao.error.report37:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t107 = call i32 @xiao_runtime_error_exit_code()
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

define void @xiao.fn.92179f5254af9ac2(ptr %xiao.function.result) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %t1 = alloca %xiao.value
  %t17 = alloca %xiao.bytes
  %t21 = alloca %xiao.bytes
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %hook0.loop
hook0.loop:
  %hook0.old = load atomic i64, ptr @xiao.hook.2927b14832e11e1e monotonic, align 8
  %hook0.full = icmp eq i64 %hook0.old, 9223372036854775807
  br i1 %hook0.full, label %hook.overflow1, label %hook0.try
hook0.try:
  %hook0.next = add nsw i64 %hook0.old, 1
  %hook0.pair = cmpxchg ptr @xiao.hook.2927b14832e11e1e, i64 %hook0.old, i64 %hook0.next monotonic monotonic, align 8
  %hook0.ok = extractvalue { i64, i1 } %hook0.pair, 1
  br i1 %hook0.ok, label %hook0.done, label %hook0.loop
hook0.done:
  br label %hook.continue2
hook.overflow1:
  call i32 @xiao_runtime_error_raise_numeric(i32 0, ptr null, i64 0, ptr null, i64 0, i64 16, i64 44)
  br label %xiao.fn.error
hook.continue2:
  store %xiao.value zeroinitializer, ptr %t1
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1, i64 1)
  %t0 = load %xiao.value, ptr %t1
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t0, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t2 = call i32 @xiao_runtime_error_class()
  %t3 = icmp eq i32 %t2, 0
  br i1 %t3, label %abi.ok3, label %abi.status.fail4
abi.status.fail4:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 44)
  br label %xiao.fn.error
abi.ok3:
  %t4 = load ptr, ptr %xiao.return.source
  %t5 = icmp ne ptr %t4, null
  br i1 %t5, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t6 = load i1, ptr %xiao.return.temporary
  br i1 %t6, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t7 = call i32 @xiao_runtime_value_copy(ptr %t4, ptr %xiao.function.result)
  %t8 = icmp eq i32 %t7, 0
  br i1 %t8, label %abi.ok5, label %abi.status.fail6
abi.status.fail6:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 121)
  br label %xiao.fn.error
abi.ok5:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t9 = load %xiao.value, ptr %t4
  store %xiao.value %t9, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t4
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t10 = call i32 @xiao_runtime_error_class()
  %t11 = icmp eq i32 %t10, 0
  br i1 %t11, label %abi.ok7, label %abi.status.fail8
abi.status.fail8:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 44)
  br label %xiao.fn.error
abi.ok7:
  ret void
xiao.fn.error:
  %t12 = call i32 @xiao_runtime_error_class()
  %t13 = icmp eq i32 %t12, 2
  br i1 %t13, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t14 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t15 = insertvalue %xiao.bytes zeroinitializer, ptr %t14, 0
  %t16 = insertvalue %xiao.bytes %t15, i64 5, 1
  store %xiao.bytes %t16, ptr %t17
  %t18 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t19 = insertvalue %xiao.bytes zeroinitializer, ptr %t18, 0
  %t20 = insertvalue %xiao.bytes %t19, i64 1, 1
  store %xiao.bytes %t20, ptr %t21
  call void @xiao_runtime_error_push_native_frame(ptr %t17, ptr %t21, i64 16, i64 44)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}


@llvm.used = appending global [1 x ptr] [ptr @xiao_runtime_value_release_weak], section "llvm.metadata"
