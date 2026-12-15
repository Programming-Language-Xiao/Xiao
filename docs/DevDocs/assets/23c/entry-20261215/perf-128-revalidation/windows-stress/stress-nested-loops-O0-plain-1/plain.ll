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

; xiao.source-map statement 0..9
; xiao.source-map for 11..165
; xiao.source-map for 35..165
; xiao.source-map if 64..165
; xiao.source-map statement 94..114
; xiao.source-map statement 142..163
; xiao.source-map statement 165..177
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [9 x i8] c"iterable\00"
@.xiao.bytes2 = private unnamed_addr constant [9 x i8] c"iterable\00"
@.xiao.bytes3 = private unnamed_addr constant [3 x i8] c"eq\00"
@.xiao.bytes4 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes5 = private unnamed_addr constant [4 x i8] c"add\00"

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
  %xiao.generated.site1 = alloca %xiao.value
  %slot1 = alloca %xiao.value
  %slot2 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.bytes
  %t9 = alloca %xiao.value
  %t10 = alloca %xiao.value, i64 2
  %t12 = alloca %xiao.value
  %t15 = alloca %xiao.value
  %t17 = alloca ptr
  %t20 = alloca %xiao.value
  %t21 = alloca %xiao.value
  %t24 = alloca %xiao.value
  %t28 = alloca %xiao.bytes
  %t29 = alloca %xiao.value
  %t32 = alloca %xiao.value
  %t33 = alloca i64
  %t37 = alloca i64
  %t40 = alloca %xiao.value
  %t41 = alloca %xiao.value
  %t45 = alloca %xiao.value, i64 2
  %t47 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t52 = alloca ptr
  %t55 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t59 = alloca %xiao.value
  %t63 = alloca %xiao.bytes
  %t64 = alloca %xiao.value
  %t67 = alloca %xiao.value
  %t68 = alloca i64
  %t72 = alloca i64
  %t75 = alloca %xiao.value
  %t76 = alloca %xiao.value
  %t80 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t91 = alloca %xiao.bytes
  %t92 = alloca %xiao.value
  %t93 = alloca %xiao.value
  %t94 = alloca %xiao.value
  %t98 = alloca %xiao.value
  %t99 = alloca %xiao.value
  %t100 = alloca %xiao.value
  %t101 = alloca %xiao.value
  %t106 = alloca %xiao.value
  %t107 = alloca %xiao.value
  %t111 = alloca %xiao.value
  %t118 = alloca %xiao.bytes
  %t119 = alloca %xiao.value
  %t120 = alloca %xiao.value
  %t121 = alloca %xiao.value
  %t125 = alloca %xiao.value
  %t126 = alloca %xiao.value
  %t127 = alloca %xiao.value
  %t128 = alloca %xiao.value
  %t129 = alloca %xiao.value
  %t133 = alloca %xiao.value
  %t140 = alloca %xiao.bytes
  %t141 = alloca %xiao.value
  %t142 = alloca %xiao.value
  %t143 = alloca %xiao.value
  %t147 = alloca %xiao.value
  %t148 = alloca %xiao.value
  %t149 = alloca %xiao.value
  %t150 = alloca %xiao.value
  %t161 = alloca %xiao.value
  %t165 = alloca %xiao.value, i64 1
  %t169 = alloca %xiao.value
  %t171 = alloca %xiao.value
  %t172 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.generated.site0
  store %xiao.value zeroinitializer, ptr %xiao.generated.site1
  call void @xiao_runtime_error_checkpoint_reset()
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_release_trace_begin()
  store %xiao.value zeroinitializer, ptr %slot1
  store %xiao.value zeroinitializer, ptr %slot2
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes0, i64 0, i64 0
  %t1 = insertvalue %xiao.bytes zeroinitializer, ptr %t0, 0
  %t2 = insertvalue %xiao.bytes %t1, i64 5, 1
  store %xiao.bytes %t2, ptr %t3
  %t4 = call i32 @xiao_runtime_language_context_set(ptr %t3)
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t9
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t9, i64 0)
  %t8 = load %xiao.value, ptr %t9
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t8, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t12
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t12, i64 1)
  %t11 = load %xiao.value, ptr %t12
  %t13 = getelementptr %xiao.value, ptr %t10, i64 0
  store %xiao.value %t11, ptr %t13
  store %xiao.value zeroinitializer, ptr %t15
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t15, i64 2)
  %t14 = load %xiao.value, ptr %t15
  %t16 = getelementptr %xiao.value, ptr %t10, i64 1
  store %xiao.value %t14, ptr %t16
  store ptr null, ptr %t17
  %t18 = call i32 @xiao_runtime_array_new(ptr %t10, i64 2, ptr %t17)
  %t19 = icmp eq i32 %t18, 0
  br i1 %t19, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %xiao.error.terminal
abi.ok2:
  store %xiao.value %t11, ptr %t20
  call void @xiao_runtime_value_release_strong(ptr %t20)
  store %xiao.value %t14, ptr %t21
  call void @xiao_runtime_value_release_strong(ptr %t21)
  %t22 = load ptr, ptr %t17
  store %xiao.value zeroinitializer, ptr %t24
  call void @xiao_runtime_value_array_owned(ptr sret(%xiao.value) %t24, ptr %t22)
  %t23 = load %xiao.value, ptr %t24
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  store %xiao.value %t23, ptr %xiao.generated.site0
  %t25 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t26 = insertvalue %xiao.bytes zeroinitializer, ptr %t25, 0
  %t27 = insertvalue %xiao.bytes %t26, i64 8, 1
  store %xiao.bytes %t27, ptr %t28
  store %xiao.value %t23, ptr %t29
  %t30 = call i32 @xiao_runtime_dynamic_check(ptr %t28, ptr %t29)
  %t31 = icmp eq i32 %t30, 0
  br i1 %t31, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 23, i64 29)
  br label %dynamic.for.fail4
abi.ok6:
  store %xiao.value %t23, ptr %t32
  store i64 0, ptr %t33
  %t34 = call i32 @xiao_runtime_value_iter_len(ptr %t32, ptr %t33)
  %t35 = icmp eq i32 %t34, 0
  br i1 %t35, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 23, i64 29)
  br label %dynamic.for.fail4
abi.ok8:
  %t36 = load i64, ptr %t33
  store i64 0, ptr %t37
  br label %dynamic.for.cond10
dynamic.for.cond10:
  %t38 = load i64, ptr %t37
  %t39 = icmp ult i64 %t38, %t36
  br i1 %t39, label %dynamic.for.body11, label %dynamic.for.end13
dynamic.for.body11:
  store %xiao.value %t23, ptr %t40
  store %xiao.value zeroinitializer, ptr %t41
  %t42 = call i32 @xiao_runtime_value_iter_get(ptr %t40, i64 %t38, ptr %t41)
  %t43 = icmp eq i32 %t42, 0
  br i1 %t43, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 15, i64 19)
  br label %dynamic.for.fail4
abi.ok14:
  %t44 = load %xiao.value, ptr %t41
  call void @xiao_runtime_value_release_strong(ptr %slot1)
  store %xiao.value %t44, ptr %slot1
  store %xiao.value zeroinitializer, ptr %t47
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t47, i64 1)
  %t46 = load %xiao.value, ptr %t47
  %t48 = getelementptr %xiao.value, ptr %t45, i64 0
  store %xiao.value %t46, ptr %t48
  store %xiao.value zeroinitializer, ptr %t50
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t50, i64 2)
  %t49 = load %xiao.value, ptr %t50
  %t51 = getelementptr %xiao.value, ptr %t45, i64 1
  store %xiao.value %t49, ptr %t51
  store ptr null, ptr %t52
  %t53 = call i32 @xiao_runtime_array_new(ptr %t45, i64 2, ptr %t52)
  %t54 = icmp eq i32 %t53, 0
  br i1 %t54, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.for.fail4
abi.ok16:
  store %xiao.value %t46, ptr %t55
  call void @xiao_runtime_value_release_strong(ptr %t55)
  store %xiao.value %t49, ptr %t56
  call void @xiao_runtime_value_release_strong(ptr %t56)
  %t57 = load ptr, ptr %t52
  store %xiao.value zeroinitializer, ptr %t59
  call void @xiao_runtime_value_array_owned(ptr sret(%xiao.value) %t59, ptr %t57)
  %t58 = load %xiao.value, ptr %t59
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  store %xiao.value %t58, ptr %xiao.generated.site1
  %t60 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t61 = insertvalue %xiao.bytes zeroinitializer, ptr %t60, 0
  %t62 = insertvalue %xiao.bytes %t61, i64 8, 1
  store %xiao.bytes %t62, ptr %t63
  store %xiao.value %t58, ptr %t64
  %t65 = call i32 @xiao_runtime_dynamic_check(ptr %t63, ptr %t64)
  %t66 = icmp eq i32 %t65, 0
  br i1 %t66, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 48, i64 54)
  br label %dynamic.for.fail18
abi.ok20:
  store %xiao.value %t58, ptr %t67
  store i64 0, ptr %t68
  %t69 = call i32 @xiao_runtime_value_iter_len(ptr %t67, ptr %t68)
  %t70 = icmp eq i32 %t69, 0
  br i1 %t70, label %abi.ok22, label %abi.status.fail23
abi.status.fail23:
  call i32 @xiao_runtime_error_attach_span(i64 48, i64 54)
  br label %dynamic.for.fail18
abi.ok22:
  %t71 = load i64, ptr %t68
  store i64 0, ptr %t72
  br label %dynamic.for.cond24
dynamic.for.cond24:
  %t73 = load i64, ptr %t72
  %t74 = icmp ult i64 %t73, %t71
  br i1 %t74, label %dynamic.for.body25, label %dynamic.for.end27
dynamic.for.body25:
  store %xiao.value %t58, ptr %t75
  store %xiao.value zeroinitializer, ptr %t76
  %t77 = call i32 @xiao_runtime_value_iter_get(ptr %t75, i64 %t73, ptr %t76)
  %t78 = icmp eq i32 %t77, 0
  br i1 %t78, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 39, i64 44)
  br label %dynamic.for.fail18
abi.ok28:
  %t79 = load %xiao.value, ptr %t76
  call void @xiao_runtime_value_release_strong(ptr %slot2)
  store %xiao.value %t79, ptr %slot2
  store %xiao.value zeroinitializer, ptr %t80
  %t81 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t80)
  %t82 = icmp eq i32 %t81, 0
  br i1 %t82, label %abi.ok30, label %abi.status.fail31
abi.status.fail31:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.for.fail18
abi.ok30:
  %t83 = load %xiao.value, ptr %t80
  store %xiao.value zeroinitializer, ptr %t84
  %t85 = call i32 @xiao_runtime_value_copy(ptr %slot2, ptr %t84)
  %t86 = icmp eq i32 %t85, 0
  br i1 %t86, label %abi.ok33, label %abi.status.fail34
abi.status.fail34:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.binary.left.fail32
abi.ok33:
  %t87 = load %xiao.value, ptr %t84
  %t88 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t89 = insertvalue %xiao.bytes zeroinitializer, ptr %t88, 0
  %t90 = insertvalue %xiao.bytes %t89, i64 2, 1
  store %xiao.bytes %t90, ptr %t91
  store %xiao.value %t83, ptr %t92
  store %xiao.value %t87, ptr %t93
  store %xiao.value zeroinitializer, ptr %t94
  %t95 = call i32 @xiao_runtime_value_binary(ptr %t91, ptr %t92, ptr %t93, ptr %t94)
  %t96 = icmp eq i32 %t95, 0
  br i1 %t96, label %abi.ok37, label %abi.status.fail38
abi.status.fail38:
  call i32 @xiao_runtime_error_attach_span(i64 67, i64 80)
  br label %dynamic.binary.fail35
abi.ok37:
  %t97 = load %xiao.value, ptr %t94
  store %xiao.value %t83, ptr %t98
  call void @xiao_runtime_value_release_strong(ptr %t98)
  store %xiao.value %t87, ptr %t99
  call void @xiao_runtime_value_release_strong(ptr %t99)
  br label %dynamic.binary.continue36
dynamic.binary.fail35:
  store %xiao.value %t87, ptr %t100
  call void @xiao_runtime_value_release_strong(ptr %t100)
  br label %dynamic.binary.left.fail32
dynamic.binary.left.fail32:
  store %xiao.value %t83, ptr %t101
  call void @xiao_runtime_value_release_strong(ptr %t101)
  br label %dynamic.for.fail18
dynamic.binary.continue36:
  %t102 = extractvalue %xiao.value %t97, 0
  %t103 = icmp eq i32 %t102, 1
  br i1 %t103, label %dynamic.bool.ok39, label %dynamic.for.fail18
dynamic.bool.ok39:
  %t104 = extractvalue %xiao.value %t97, 1
  %t105 = trunc i64 %t104 to i1
  store %xiao.value %t97, ptr %t106
  call void @xiao_runtime_value_release_strong(ptr %t106)
  br i1 %t105, label %dynamic.if.then40, label %dynamic.if.next41
dynamic.if.then40:
  store %xiao.value zeroinitializer, ptr %t107
  %t108 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t107)
  %t109 = icmp eq i32 %t108, 0
  br i1 %t109, label %abi.ok43, label %abi.status.fail44
abi.status.fail44:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.for.fail18
abi.ok43:
  %t110 = load %xiao.value, ptr %t107
  store %xiao.value zeroinitializer, ptr %t111
  %t112 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t111)
  %t113 = icmp eq i32 %t112, 0
  br i1 %t113, label %abi.ok46, label %abi.status.fail47
abi.status.fail47:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.binary.left.fail45
abi.ok46:
  %t114 = load %xiao.value, ptr %t111
  %t115 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t116 = insertvalue %xiao.bytes zeroinitializer, ptr %t115, 0
  %t117 = insertvalue %xiao.bytes %t116, i64 3, 1
  store %xiao.bytes %t117, ptr %t118
  store %xiao.value %t110, ptr %t119
  store %xiao.value %t114, ptr %t120
  store %xiao.value zeroinitializer, ptr %t121
  %t122 = call i32 @xiao_runtime_value_binary(ptr %t118, ptr %t119, ptr %t120, ptr %t121)
  %t123 = icmp eq i32 %t122, 0
  br i1 %t123, label %abi.ok50, label %abi.status.fail51
abi.status.fail51:
  call i32 @xiao_runtime_error_attach_span(i64 102, i64 114)
  br label %dynamic.binary.fail48
abi.ok50:
  %t124 = load %xiao.value, ptr %t121
  store %xiao.value %t110, ptr %t125
  call void @xiao_runtime_value_release_strong(ptr %t125)
  store %xiao.value %t114, ptr %t126
  call void @xiao_runtime_value_release_strong(ptr %t126)
  br label %dynamic.binary.continue49
dynamic.binary.fail48:
  store %xiao.value %t114, ptr %t127
  call void @xiao_runtime_value_release_strong(ptr %t127)
  br label %dynamic.binary.left.fail45
dynamic.binary.left.fail45:
  store %xiao.value %t110, ptr %t128
  call void @xiao_runtime_value_release_strong(ptr %t128)
  br label %dynamic.for.fail18
dynamic.binary.continue49:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t124, ptr %slot0
  br label %dynamic.if.merge42
dynamic.if.next41:
  store %xiao.value zeroinitializer, ptr %t129
  %t130 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t129)
  %t131 = icmp eq i32 %t130, 0
  br i1 %t131, label %abi.ok52, label %abi.status.fail53
abi.status.fail53:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.for.fail18
abi.ok52:
  %t132 = load %xiao.value, ptr %t129
  store %xiao.value zeroinitializer, ptr %t133
  %t134 = call i32 @xiao_runtime_value_copy(ptr %slot2, ptr %t133)
  %t135 = icmp eq i32 %t134, 0
  br i1 %t135, label %abi.ok55, label %abi.status.fail56
abi.status.fail56:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.binary.left.fail54
abi.ok55:
  %t136 = load %xiao.value, ptr %t133
  %t137 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t138 = insertvalue %xiao.bytes zeroinitializer, ptr %t137, 0
  %t139 = insertvalue %xiao.bytes %t138, i64 3, 1
  store %xiao.bytes %t139, ptr %t140
  store %xiao.value %t132, ptr %t141
  store %xiao.value %t136, ptr %t142
  store %xiao.value zeroinitializer, ptr %t143
  %t144 = call i32 @xiao_runtime_value_binary(ptr %t140, ptr %t141, ptr %t142, ptr %t143)
  %t145 = icmp eq i32 %t144, 0
  br i1 %t145, label %abi.ok59, label %abi.status.fail60
abi.status.fail60:
  call i32 @xiao_runtime_error_attach_span(i64 150, i64 163)
  br label %dynamic.binary.fail57
abi.ok59:
  %t146 = load %xiao.value, ptr %t143
  store %xiao.value %t132, ptr %t147
  call void @xiao_runtime_value_release_strong(ptr %t147)
  store %xiao.value %t136, ptr %t148
  call void @xiao_runtime_value_release_strong(ptr %t148)
  br label %dynamic.binary.continue58
dynamic.binary.fail57:
  store %xiao.value %t136, ptr %t149
  call void @xiao_runtime_value_release_strong(ptr %t149)
  br label %dynamic.binary.left.fail54
dynamic.binary.left.fail54:
  store %xiao.value %t132, ptr %t150
  call void @xiao_runtime_value_release_strong(ptr %t150)
  br label %dynamic.for.fail18
dynamic.binary.continue58:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t146, ptr %slot0
  br label %dynamic.if.merge42
dynamic.if.merge42:
  br label %dynamic.for.advance26
dynamic.for.advance26:
  %t151 = add i64 %t73, 1
  store i64 %t151, ptr %t72
  br label %dynamic.for.cond24
dynamic.for.end27:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  br label %dynamic.for.continue19
dynamic.for.fail18:
  %t152 = call i32 @xiao_runtime_error_class()
  %t153 = icmp eq i32 %t152, 2
  br i1 %t153, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable62
dynamic.error-cleanup.recoverable62:
  br label %dynamic.for.source-cleanup61
dynamic.for.source-cleanup61:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  br label %dynamic.for.fail4
dynamic.for.continue19:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  %t154 = call i32 @xiao_runtime_error_class()
  %t155 = icmp eq i32 %t154, 0
  br i1 %t155, label %abi.error.ok63, label %abi.error.fail64
abi.error.fail64:
  call i32 @xiao_runtime_error_attach_span(i64 35, i64 165)
  br label %dynamic.for.fail4
abi.error.ok63:
  br label %dynamic.for.advance12
dynamic.for.advance12:
  %t156 = add i64 %t38, 1
  store i64 %t156, ptr %t37
  br label %dynamic.for.cond10
dynamic.for.end13:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %dynamic.for.continue5
dynamic.for.fail4:
  %t157 = call i32 @xiao_runtime_error_class()
  %t158 = icmp eq i32 %t157, 2
  br i1 %t158, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable66
dynamic.error-cleanup.recoverable66:
  br label %dynamic.for.source-cleanup65
dynamic.for.source-cleanup65:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.terminal
dynamic.for.continue5:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t159 = call i32 @xiao_runtime_error_class()
  %t160 = icmp eq i32 %t159, 0
  br i1 %t160, label %abi.error.ok67, label %abi.error.fail68
abi.error.fail68:
  call i32 @xiao_runtime_error_attach_span(i64 11, i64 165)
  br label %xiao.error.terminal
abi.error.ok67:
  store %xiao.value zeroinitializer, ptr %t161
  %t162 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t161)
  %t163 = icmp eq i32 %t162, 0
  br i1 %t163, label %abi.ok69, label %abi.status.fail70
abi.status.fail70:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %xiao.error.terminal
abi.ok69:
  %t164 = load %xiao.value, ptr %t161
  %t166 = getelementptr inbounds %xiao.value, ptr %t165, i64 0
  store %xiao.value %t164, ptr %t166
  %t167 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t165, i64 1, i64 127)
  %t168 = icmp eq i32 %t167, 0
  br i1 %t168, label %abi.ok71, label %abi.status.fail72
abi.status.fail72:
  call i32 @xiao_runtime_error_attach_span(i64 165, i64 177)
  br label %xiao.error.terminal
abi.ok71:
  store %xiao.value %t164, ptr %t169
  call void @xiao_runtime_value_release_strong(ptr %t169)
  store %xiao.value zeroinitializer, ptr %t171
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t171)
  %t170 = load %xiao.value, ptr %t171
  store %xiao.value %t170, ptr %t172
  call void @xiao_runtime_value_release_strong(ptr %t172)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  %t173 = call i32 @xiao_runtime_error_class()
  %t174 = icmp eq i32 %t173, 0
  br i1 %t174, label %abi.ok73, label %abi.status.fail74
abi.status.fail74:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %xiao.error.terminal
abi.ok73:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t175 = call i32 @xiao_runtime_error_class()
  %t176 = icmp eq i32 %t175, 2
  br i1 %t176, label %xiao.error.report75, label %xiao.error.unmatched76
xiao.error.unmatched76:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  br label %xiao.error.report75
xiao.error.report75:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t177 = call i32 @xiao_runtime_error_exit_code()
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

