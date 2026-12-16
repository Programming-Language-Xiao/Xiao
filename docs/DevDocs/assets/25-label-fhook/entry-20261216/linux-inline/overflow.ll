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
  %slot0 = alloca %xiao.value
  %t7 = alloca %xiao.value
  %t11 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t33 = alloca %xiao.value
  %t34 = alloca %xiao.bytes
  %t37 = alloca %xiao.value
  %t42 = alloca ptr
  %t47 = alloca %xiao.value
  %t51 = alloca %xiao.error.location
  %t56 = alloca %xiao.value
  %t59 = alloca %xiao.value
  %t60 = alloca %xiao.error.location
  %t64 = alloca %xiao.value
  %t66 = alloca ptr
  %t69 = alloca %xiao.value
  %t72 = alloca %xiao.value
  %t73 = alloca %xiao.value, i64 1
  %t77 = alloca %xiao.value
  %t79 = alloca %xiao.value
  %t82 = alloca %xiao.value, i64 1
  %t86 = alloca %xiao.value
  %t88 = alloca %xiao.value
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 121)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  br label %dynamic.call.arguments.ready6
dynamic.call.arguments.fail5:
  br label %dynamic.try.dispatch2
dynamic.call.arguments.ready6:
  store %xiao.value zeroinitializer, ptr %t7
  call void @xiao.fn.92179f5254af9ac2(ptr %t7)
  %t8 = call i32 @xiao_runtime_error_class()
  %t9 = icmp eq i32 %t8, 0
  br i1 %t9, label %dynamic.call.ok7, label %dynamic.call.fail8
dynamic.call.fail8:
  br label %dynamic.try.dispatch2
dynamic.call.ok7:
  %t10 = load %xiao.value, ptr %t7
  store %xiao.value %t10, ptr %t11
  call void @xiao_runtime_value_release_strong(ptr %t11)
  br label %dynamic.try.normal3
dynamic.try.normal3:
  br label %dynamic.try.continue4
dynamic.try.dispatch2:
  %t12 = call i32 @xiao_runtime_error_class()
  %t13 = icmp eq i32 %t12, 2
  br i1 %t13, label %xiao.error.terminal, label %dynamic.try.recoverable9
dynamic.try.recoverable9:
  %t14 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t15 = insertvalue %xiao.bytes zeroinitializer, ptr %t14, 0
  %t16 = insertvalue %xiao.bytes %t15, i64 5, 1
  %t17 = call i32 @xiao_runtime_error_matches(%xiao.bytes %t16)
  %t18 = icmp eq i32 %t17, 1
  br i1 %t18, label %dynamic.try.catch011, label %dynamic.try.unmatched10
dynamic.try.unmatched10:
  br label %xiao.error.terminal
dynamic.try.catch011:
  br label %dynamic.try.catch0.body12
dynamic.try.catch0.body12:
  store %xiao.value zeroinitializer, ptr %t19
  %t20 = call i32 @xiao_runtime_error_take(ptr %t19)
  %t21 = icmp eq i32 %t20, 0
  br i1 %t21, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 56, i64 121)
  br label %xiao.error.terminal
abi.ok13:
  %t22 = load %xiao.value, ptr %t19
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t22, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t23
  %t24 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 121)
  br label %dynamic.try.catch0.fail15
abi.ok16:
  %t26 = load %xiao.value, ptr %t23
  store %xiao.value %t26, ptr %t27
  %t28 = getelementptr inbounds [12 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t29 = insertvalue %xiao.bytes zeroinitializer, ptr %t28, 0
  %t30 = insertvalue %xiao.bytes %t29, i64 11, 1
  %t31 = call i32 @xiao_runtime_dynamic_check(%xiao.bytes %t30, ptr %t27)
  %t32 = icmp eq i32 %t31, 0
  br i1 %t32, label %error.code.operation.ok18, label %error.code.operation.fail19
error.code.operation.fail19:
  store %xiao.value %t26, ptr %t33
  call void @xiao_runtime_value_release_strong(ptr %t33)
  call i32 @xiao_runtime_error_attach_span(i64 83, i64 96)
  br label %dynamic.try.catch0.fail15
error.code.operation.ok18:
  store %xiao.bytes zeroinitializer, ptr %t34
  %t35 = call i32 @xiao_runtime_error_code(ptr %t27, ptr %t34)
  %t36 = icmp eq i32 %t35, 0
  br i1 %t36, label %error.code.view.ok20, label %error.code.view.fail21
error.code.view.fail21:
  store %xiao.value %t26, ptr %t37
  call void @xiao_runtime_value_release_strong(ptr %t37)
  %t38 = icmp eq i32 %t35, 3
  br i1 %t38, label %error.code.invalid.handle22, label %error.code.invalid.abi23
error.code.invalid.abi23:
  call void @xiao_runtime_fatal_abi()
  unreachable
error.code.invalid.handle22:
  %t39 = getelementptr inbounds [16 x i8], ptr @.xiao.str3, i64 0, i64 0
  %t40 = insertvalue %xiao.bytes zeroinitializer, ptr %t39, 0
  %t41 = insertvalue %xiao.bytes %t40, i64 15, 1
  store ptr null, ptr %t42
  %t43 = call i32 @xiao_runtime_string_new(%xiao.bytes %t41, ptr %t42)
  %t44 = icmp eq i32 %t43, 0
  br i1 %t44, label %abi.ok24, label %abi.status.fail25
abi.status.fail25:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 121)
  br label %dynamic.try.catch0.fail15
abi.ok24:
  %t45 = load ptr, ptr %t42
  %t46 = call %xiao.value @xiao_runtime_value_str_owned(ptr %t45)
  store %xiao.value %t46, ptr %t47
  %t48 = getelementptr inbounds [12 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t49 = insertvalue %xiao.bytes zeroinitializer, ptr %t48, 0
  %t50 = insertvalue %xiao.bytes %t49, i64 11, 1
  %t52 = insertvalue %xiao.error.location zeroinitializer, i64 83, 0
  %t53 = insertvalue %xiao.error.location %t52, i64 96, 1
  %t54 = insertvalue %xiao.error.location %t53, i8 1, 2
  store %xiao.error.location %t54, ptr %t51
  %t55 = call %xiao.value @xiao_runtime_error_new_values(%xiao.bytes %t50, ptr %t47, ptr null, ptr %t51)
  store %xiao.value %t46, ptr %t56
  call void @xiao_runtime_value_release_strong(ptr %t56)
  %t57 = call i32 @xiao_runtime_error_class()
  %t58 = icmp eq i32 %t57, 0
  br i1 %t58, label %abi.error.ok26, label %abi.error.fail27
abi.error.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 83, i64 96)
  br label %dynamic.try.catch0.fail15
abi.error.ok26:
  store %xiao.value %t55, ptr %t59
  %t61 = insertvalue %xiao.error.location zeroinitializer, i64 83, 0
  %t62 = insertvalue %xiao.error.location %t61, i64 96, 1
  %t63 = insertvalue %xiao.error.location %t62, i8 1, 2
  store %xiao.error.location %t63, ptr %t60
  call i32 @xiao_runtime_error_raise_value(ptr %t59, ptr %t60)
  store %xiao.value %t55, ptr %t64
  call void @xiao_runtime_value_release_strong(ptr %t64)
  br label %dynamic.try.catch0.fail15
error.code.view.ok20:
  %t65 = load %xiao.bytes, ptr %t34
  store ptr null, ptr %t66
  %t67 = call i32 @xiao_runtime_string_new(%xiao.bytes %t65, ptr %t66)
  %t68 = icmp eq i32 %t67, 0
  br i1 %t68, label %error.code.operation.ok28, label %error.code.operation.fail29
error.code.operation.fail29:
  store %xiao.value %t26, ptr %t69
  call void @xiao_runtime_value_release_strong(ptr %t69)
  call i32 @xiao_runtime_error_attach_span(i64 83, i64 96)
  br label %dynamic.try.catch0.fail15
error.code.operation.ok28:
  %t70 = load ptr, ptr %t66
  %t71 = call %xiao.value @xiao_runtime_value_str_owned(ptr %t70)
  store %xiao.value %t26, ptr %t72
  call void @xiao_runtime_value_release_strong(ptr %t72)
  %t74 = getelementptr inbounds %xiao.value, ptr %t73, i64 0
  store %xiao.value %t71, ptr %t74
  %t75 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t73, i64 1, i64 127)
  %t76 = icmp eq i32 %t75, 0
  br i1 %t76, label %abi.ok30, label %abi.status.fail31
abi.status.fail31:
  call i32 @xiao_runtime_error_attach_span(i64 77, i64 97)
  br label %dynamic.try.catch0.fail15
abi.ok30:
  store %xiao.value %t71, ptr %t77
  call void @xiao_runtime_value_release_strong(ptr %t77)
  %t78 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t78, ptr %t79
  call void @xiao_runtime_value_release_strong(ptr %t79)
  %t80 = load atomic i64, ptr @xiao.hook.2927b14832e11e1e monotonic, align 8
  %t81 = call %xiao.value @xiao_runtime_value_int(i64 %t80)
  %t83 = getelementptr inbounds %xiao.value, ptr %t82, i64 0
  store %xiao.value %t81, ptr %t83
  %t84 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t82, i64 1, i64 127)
  %t85 = icmp eq i32 %t84, 0
  br i1 %t85, label %abi.ok32, label %abi.status.fail33
abi.status.fail33:
  call i32 @xiao_runtime_error_attach_span(i64 102, i64 120)
  br label %dynamic.try.catch0.fail15
abi.ok32:
  store %xiao.value %t81, ptr %t86
  call void @xiao_runtime_value_release_strong(ptr %t86)
  %t87 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t87, ptr %t88
  call void @xiao_runtime_value_release_strong(ptr %t88)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  br label %dynamic.try.continue4
dynamic.try.catch0.fail15:
  %t89 = call i32 @xiao_runtime_error_class()
  %t90 = icmp eq i32 %t89, 2
  br i1 %t90, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable34
dynamic.error-cleanup.recoverable34:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  br label %xiao.error.terminal
dynamic.try.continue4:
  %t91 = call i32 @xiao_runtime_error_class()
  %t92 = icmp eq i32 %t91, 0
  br i1 %t92, label %abi.ok35, label %abi.status.fail36
abi.status.fail36:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 121)
  br label %xiao.error.terminal
abi.ok35:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t93 = call i32 @xiao_runtime_error_class()
  %t94 = icmp eq i32 %t93, 2
  br i1 %t94, label %xiao.error.report37, label %xiao.error.unmatched38
xiao.error.unmatched38:
  br label %xiao.error.report37
xiao.error.report37:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t95 = call i32 @xiao_runtime_error_exit_code()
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
  %t0 = call %xiao.value @xiao_runtime_value_int(i64 1)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t0, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t1 = call i32 @xiao_runtime_error_class()
  %t2 = icmp eq i32 %t1, 0
  br i1 %t2, label %abi.ok3, label %abi.status.fail4
abi.status.fail4:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 44)
  br label %xiao.fn.error
abi.ok3:
  %t3 = load ptr, ptr %xiao.return.source
  %t4 = icmp ne ptr %t3, null
  br i1 %t4, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t5 = load i1, ptr %xiao.return.temporary
  br i1 %t5, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t6 = call i32 @xiao_runtime_value_copy(ptr %t3, ptr %xiao.function.result)
  %t7 = icmp eq i32 %t6, 0
  br i1 %t7, label %abi.ok5, label %abi.status.fail6
abi.status.fail6:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 121)
  br label %xiao.fn.error
abi.ok5:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t8 = load %xiao.value, ptr %t3
  store %xiao.value %t8, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t3
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t9 = call i32 @xiao_runtime_error_class()
  %t10 = icmp eq i32 %t9, 0
  br i1 %t10, label %abi.ok7, label %abi.status.fail8
abi.status.fail8:
  call i32 @xiao_runtime_error_attach_span(i64 16, i64 44)
  br label %xiao.fn.error
abi.ok7:
  ret void
xiao.fn.error:
  %t11 = call i32 @xiao_runtime_error_class()
  %t12 = icmp eq i32 %t11, 2
  br i1 %t12, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t13 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t14 = insertvalue %xiao.bytes zeroinitializer, ptr %t13, 0
  %t15 = insertvalue %xiao.bytes %t14, i64 5, 1
  %t16 = getelementptr inbounds [2 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t17 = insertvalue %xiao.bytes zeroinitializer, ptr %t16, 0
  %t18 = insertvalue %xiao.bytes %t17, i64 1, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t15, %xiao.bytes %t18, i64 16, i64 44)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

