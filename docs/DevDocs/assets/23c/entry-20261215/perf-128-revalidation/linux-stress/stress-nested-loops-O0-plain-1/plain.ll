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
  %xiao.generated.site1 = alloca %xiao.value
  %slot1 = alloca %xiao.value
  %slot2 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t8 = alloca %xiao.value, i64 2
  %t13 = alloca ptr
  %t16 = alloca %xiao.value
  %t17 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t27 = alloca i64
  %t31 = alloca i64
  %t34 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t39 = alloca %xiao.value, i64 2
  %t44 = alloca ptr
  %t47 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t57 = alloca %xiao.value
  %t58 = alloca i64
  %t62 = alloca i64
  %t65 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t70 = alloca %xiao.value
  %t74 = alloca %xiao.value
  %t81 = alloca %xiao.value
  %t82 = alloca %xiao.value
  %t83 = alloca %xiao.value
  %t87 = alloca %xiao.value
  %t88 = alloca %xiao.value
  %t89 = alloca %xiao.value
  %t90 = alloca %xiao.value
  %t95 = alloca %xiao.value
  %t96 = alloca %xiao.value
  %t100 = alloca %xiao.value
  %t107 = alloca %xiao.value
  %t108 = alloca %xiao.value
  %t109 = alloca %xiao.value
  %t113 = alloca %xiao.value
  %t114 = alloca %xiao.value
  %t115 = alloca %xiao.value
  %t116 = alloca %xiao.value
  %t117 = alloca %xiao.value
  %t121 = alloca %xiao.value
  %t128 = alloca %xiao.value
  %t129 = alloca %xiao.value
  %t130 = alloca %xiao.value
  %t134 = alloca %xiao.value
  %t135 = alloca %xiao.value
  %t136 = alloca %xiao.value
  %t137 = alloca %xiao.value
  %t148 = alloca %xiao.value
  %t152 = alloca %xiao.value, i64 1
  %t156 = alloca %xiao.value
  %t158 = alloca %xiao.value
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
  %t3 = call i32 @xiao_runtime_language_context_set(%xiao.bytes %t2)
  %t4 = icmp eq i32 %t3, 0
  br i1 %t4, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t7 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t7, ptr %slot0
  %t9 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t10 = getelementptr %xiao.value, ptr %t8, i64 0
  store %xiao.value %t9, ptr %t10
  %t11 = call %xiao.value @xiao_runtime_value_int(i64 2)
  %t12 = getelementptr %xiao.value, ptr %t8, i64 1
  store %xiao.value %t11, ptr %t12
  store ptr null, ptr %t13
  %t14 = call i32 @xiao_runtime_array_new(ptr %t8, i64 2, ptr %t13)
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %xiao.error.terminal
abi.ok2:
  store %xiao.value %t9, ptr %t16
  call void @xiao_runtime_value_release_strong(ptr %t16)
  store %xiao.value %t11, ptr %t17
  call void @xiao_runtime_value_release_strong(ptr %t17)
  %t18 = load ptr, ptr %t13
  %t19 = call %xiao.value @xiao_runtime_value_array_owned(ptr %t18)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  store %xiao.value %t19, ptr %xiao.generated.site0
  %t20 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t21 = insertvalue %xiao.bytes zeroinitializer, ptr %t20, 0
  %t22 = insertvalue %xiao.bytes %t21, i64 8, 1
  store %xiao.value %t19, ptr %t23
  %t24 = call i32 @xiao_runtime_dynamic_check(%xiao.bytes %t22, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 23, i64 29)
  br label %dynamic.for.fail4
abi.ok6:
  store %xiao.value %t19, ptr %t26
  store i64 0, ptr %t27
  %t28 = call i32 @xiao_runtime_value_iter_len(ptr %t26, ptr %t27)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 23, i64 29)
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
  store %xiao.value %t19, ptr %t34
  store %xiao.value zeroinitializer, ptr %t35
  %t36 = call i32 @xiao_runtime_value_iter_get(ptr %t34, i64 %t32, ptr %t35)
  %t37 = icmp eq i32 %t36, 0
  br i1 %t37, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 15, i64 19)
  br label %dynamic.for.fail4
abi.ok14:
  %t38 = load %xiao.value, ptr %t35
  call void @xiao_runtime_value_release_strong(ptr %slot1)
  store %xiao.value %t38, ptr %slot1
  %t40 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t41 = getelementptr %xiao.value, ptr %t39, i64 0
  store %xiao.value %t40, ptr %t41
  %t42 = call %xiao.value @xiao_runtime_value_int(i64 2)
  %t43 = getelementptr %xiao.value, ptr %t39, i64 1
  store %xiao.value %t42, ptr %t43
  store ptr null, ptr %t44
  %t45 = call i32 @xiao_runtime_array_new(ptr %t39, i64 2, ptr %t44)
  %t46 = icmp eq i32 %t45, 0
  br i1 %t46, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.for.fail4
abi.ok16:
  store %xiao.value %t40, ptr %t47
  call void @xiao_runtime_value_release_strong(ptr %t47)
  store %xiao.value %t42, ptr %t48
  call void @xiao_runtime_value_release_strong(ptr %t48)
  %t49 = load ptr, ptr %t44
  %t50 = call %xiao.value @xiao_runtime_value_array_owned(ptr %t49)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  store %xiao.value %t50, ptr %xiao.generated.site1
  %t51 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t52 = insertvalue %xiao.bytes zeroinitializer, ptr %t51, 0
  %t53 = insertvalue %xiao.bytes %t52, i64 8, 1
  store %xiao.value %t50, ptr %t54
  %t55 = call i32 @xiao_runtime_dynamic_check(%xiao.bytes %t53, ptr %t54)
  %t56 = icmp eq i32 %t55, 0
  br i1 %t56, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 48, i64 54)
  br label %dynamic.for.fail18
abi.ok20:
  store %xiao.value %t50, ptr %t57
  store i64 0, ptr %t58
  %t59 = call i32 @xiao_runtime_value_iter_len(ptr %t57, ptr %t58)
  %t60 = icmp eq i32 %t59, 0
  br i1 %t60, label %abi.ok22, label %abi.status.fail23
abi.status.fail23:
  call i32 @xiao_runtime_error_attach_span(i64 48, i64 54)
  br label %dynamic.for.fail18
abi.ok22:
  %t61 = load i64, ptr %t58
  store i64 0, ptr %t62
  br label %dynamic.for.cond24
dynamic.for.cond24:
  %t63 = load i64, ptr %t62
  %t64 = icmp ult i64 %t63, %t61
  br i1 %t64, label %dynamic.for.body25, label %dynamic.for.end27
dynamic.for.body25:
  store %xiao.value %t50, ptr %t65
  store %xiao.value zeroinitializer, ptr %t66
  %t67 = call i32 @xiao_runtime_value_iter_get(ptr %t65, i64 %t63, ptr %t66)
  %t68 = icmp eq i32 %t67, 0
  br i1 %t68, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 39, i64 44)
  br label %dynamic.for.fail18
abi.ok28:
  %t69 = load %xiao.value, ptr %t66
  call void @xiao_runtime_value_release_strong(ptr %slot2)
  store %xiao.value %t69, ptr %slot2
  store %xiao.value zeroinitializer, ptr %t70
  %t71 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t70)
  %t72 = icmp eq i32 %t71, 0
  br i1 %t72, label %abi.ok30, label %abi.status.fail31
abi.status.fail31:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.for.fail18
abi.ok30:
  %t73 = load %xiao.value, ptr %t70
  store %xiao.value zeroinitializer, ptr %t74
  %t75 = call i32 @xiao_runtime_value_copy(ptr %slot2, ptr %t74)
  %t76 = icmp eq i32 %t75, 0
  br i1 %t76, label %abi.ok33, label %abi.status.fail34
abi.status.fail34:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.binary.left.fail32
abi.ok33:
  %t77 = load %xiao.value, ptr %t74
  %t78 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t79 = insertvalue %xiao.bytes zeroinitializer, ptr %t78, 0
  %t80 = insertvalue %xiao.bytes %t79, i64 2, 1
  store %xiao.value %t73, ptr %t81
  store %xiao.value %t77, ptr %t82
  store %xiao.value zeroinitializer, ptr %t83
  %t84 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t80, ptr %t81, ptr %t82, ptr %t83)
  %t85 = icmp eq i32 %t84, 0
  br i1 %t85, label %abi.ok37, label %abi.status.fail38
abi.status.fail38:
  call i32 @xiao_runtime_error_attach_span(i64 67, i64 80)
  br label %dynamic.binary.fail35
abi.ok37:
  %t86 = load %xiao.value, ptr %t83
  store %xiao.value %t73, ptr %t87
  call void @xiao_runtime_value_release_strong(ptr %t87)
  store %xiao.value %t77, ptr %t88
  call void @xiao_runtime_value_release_strong(ptr %t88)
  br label %dynamic.binary.continue36
dynamic.binary.fail35:
  store %xiao.value %t77, ptr %t89
  call void @xiao_runtime_value_release_strong(ptr %t89)
  br label %dynamic.binary.left.fail32
dynamic.binary.left.fail32:
  store %xiao.value %t73, ptr %t90
  call void @xiao_runtime_value_release_strong(ptr %t90)
  br label %dynamic.for.fail18
dynamic.binary.continue36:
  %t91 = extractvalue %xiao.value %t86, 0
  %t92 = icmp eq i32 %t91, 1
  br i1 %t92, label %dynamic.bool.ok39, label %dynamic.for.fail18
dynamic.bool.ok39:
  %t93 = extractvalue %xiao.value %t86, 1
  %t94 = trunc i64 %t93 to i1
  store %xiao.value %t86, ptr %t95
  call void @xiao_runtime_value_release_strong(ptr %t95)
  br i1 %t94, label %dynamic.if.then40, label %dynamic.if.next41
dynamic.if.then40:
  store %xiao.value zeroinitializer, ptr %t96
  %t97 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t96)
  %t98 = icmp eq i32 %t97, 0
  br i1 %t98, label %abi.ok43, label %abi.status.fail44
abi.status.fail44:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.for.fail18
abi.ok43:
  %t99 = load %xiao.value, ptr %t96
  store %xiao.value zeroinitializer, ptr %t100
  %t101 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t100)
  %t102 = icmp eq i32 %t101, 0
  br i1 %t102, label %abi.ok46, label %abi.status.fail47
abi.status.fail47:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.binary.left.fail45
abi.ok46:
  %t103 = load %xiao.value, ptr %t100
  %t104 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t105 = insertvalue %xiao.bytes zeroinitializer, ptr %t104, 0
  %t106 = insertvalue %xiao.bytes %t105, i64 3, 1
  store %xiao.value %t99, ptr %t107
  store %xiao.value %t103, ptr %t108
  store %xiao.value zeroinitializer, ptr %t109
  %t110 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t106, ptr %t107, ptr %t108, ptr %t109)
  %t111 = icmp eq i32 %t110, 0
  br i1 %t111, label %abi.ok50, label %abi.status.fail51
abi.status.fail51:
  call i32 @xiao_runtime_error_attach_span(i64 102, i64 114)
  br label %dynamic.binary.fail48
abi.ok50:
  %t112 = load %xiao.value, ptr %t109
  store %xiao.value %t99, ptr %t113
  call void @xiao_runtime_value_release_strong(ptr %t113)
  store %xiao.value %t103, ptr %t114
  call void @xiao_runtime_value_release_strong(ptr %t114)
  br label %dynamic.binary.continue49
dynamic.binary.fail48:
  store %xiao.value %t103, ptr %t115
  call void @xiao_runtime_value_release_strong(ptr %t115)
  br label %dynamic.binary.left.fail45
dynamic.binary.left.fail45:
  store %xiao.value %t99, ptr %t116
  call void @xiao_runtime_value_release_strong(ptr %t116)
  br label %dynamic.for.fail18
dynamic.binary.continue49:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t112, ptr %slot0
  br label %dynamic.if.merge42
dynamic.if.next41:
  store %xiao.value zeroinitializer, ptr %t117
  %t118 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t117)
  %t119 = icmp eq i32 %t118, 0
  br i1 %t119, label %abi.ok52, label %abi.status.fail53
abi.status.fail53:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.for.fail18
abi.ok52:
  %t120 = load %xiao.value, ptr %t117
  store %xiao.value zeroinitializer, ptr %t121
  %t122 = call i32 @xiao_runtime_value_copy(ptr %slot2, ptr %t121)
  %t123 = icmp eq i32 %t122, 0
  br i1 %t123, label %abi.ok55, label %abi.status.fail56
abi.status.fail56:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %dynamic.binary.left.fail54
abi.ok55:
  %t124 = load %xiao.value, ptr %t121
  %t125 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t126 = insertvalue %xiao.bytes zeroinitializer, ptr %t125, 0
  %t127 = insertvalue %xiao.bytes %t126, i64 3, 1
  store %xiao.value %t120, ptr %t128
  store %xiao.value %t124, ptr %t129
  store %xiao.value zeroinitializer, ptr %t130
  %t131 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t127, ptr %t128, ptr %t129, ptr %t130)
  %t132 = icmp eq i32 %t131, 0
  br i1 %t132, label %abi.ok59, label %abi.status.fail60
abi.status.fail60:
  call i32 @xiao_runtime_error_attach_span(i64 150, i64 163)
  br label %dynamic.binary.fail57
abi.ok59:
  %t133 = load %xiao.value, ptr %t130
  store %xiao.value %t120, ptr %t134
  call void @xiao_runtime_value_release_strong(ptr %t134)
  store %xiao.value %t124, ptr %t135
  call void @xiao_runtime_value_release_strong(ptr %t135)
  br label %dynamic.binary.continue58
dynamic.binary.fail57:
  store %xiao.value %t124, ptr %t136
  call void @xiao_runtime_value_release_strong(ptr %t136)
  br label %dynamic.binary.left.fail54
dynamic.binary.left.fail54:
  store %xiao.value %t120, ptr %t137
  call void @xiao_runtime_value_release_strong(ptr %t137)
  br label %dynamic.for.fail18
dynamic.binary.continue58:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t133, ptr %slot0
  br label %dynamic.if.merge42
dynamic.if.merge42:
  br label %dynamic.for.advance26
dynamic.for.advance26:
  %t138 = add i64 %t63, 1
  store i64 %t138, ptr %t62
  br label %dynamic.for.cond24
dynamic.for.end27:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  br label %dynamic.for.continue19
dynamic.for.fail18:
  %t139 = call i32 @xiao_runtime_error_class()
  %t140 = icmp eq i32 %t139, 2
  br i1 %t140, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable62
dynamic.error-cleanup.recoverable62:
  br label %dynamic.for.source-cleanup61
dynamic.for.source-cleanup61:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  br label %dynamic.for.fail4
dynamic.for.continue19:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  %t141 = call i32 @xiao_runtime_error_class()
  %t142 = icmp eq i32 %t141, 0
  br i1 %t142, label %abi.error.ok63, label %abi.error.fail64
abi.error.fail64:
  call i32 @xiao_runtime_error_attach_span(i64 35, i64 165)
  br label %dynamic.for.fail4
abi.error.ok63:
  br label %dynamic.for.advance12
dynamic.for.advance12:
  %t143 = add i64 %t32, 1
  store i64 %t143, ptr %t31
  br label %dynamic.for.cond10
dynamic.for.end13:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %dynamic.for.continue5
dynamic.for.fail4:
  %t144 = call i32 @xiao_runtime_error_class()
  %t145 = icmp eq i32 %t144, 2
  br i1 %t145, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable66
dynamic.error-cleanup.recoverable66:
  br label %dynamic.for.source-cleanup65
dynamic.for.source-cleanup65:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.terminal
dynamic.for.continue5:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t146 = call i32 @xiao_runtime_error_class()
  %t147 = icmp eq i32 %t146, 0
  br i1 %t147, label %abi.error.ok67, label %abi.error.fail68
abi.error.fail68:
  call i32 @xiao_runtime_error_attach_span(i64 11, i64 165)
  br label %xiao.error.terminal
abi.error.ok67:
  store %xiao.value zeroinitializer, ptr %t148
  %t149 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t148)
  %t150 = icmp eq i32 %t149, 0
  br i1 %t150, label %abi.ok69, label %abi.status.fail70
abi.status.fail70:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %xiao.error.terminal
abi.ok69:
  %t151 = load %xiao.value, ptr %t148
  %t153 = getelementptr inbounds %xiao.value, ptr %t152, i64 0
  store %xiao.value %t151, ptr %t153
  %t154 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t152, i64 1, i64 127)
  %t155 = icmp eq i32 %t154, 0
  br i1 %t155, label %abi.ok71, label %abi.status.fail72
abi.status.fail72:
  call i32 @xiao_runtime_error_attach_span(i64 165, i64 177)
  br label %xiao.error.terminal
abi.ok71:
  store %xiao.value %t151, ptr %t156
  call void @xiao_runtime_value_release_strong(ptr %t156)
  %t157 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t157, ptr %t158
  call void @xiao_runtime_value_release_strong(ptr %t158)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  %t159 = call i32 @xiao_runtime_error_class()
  %t160 = icmp eq i32 %t159, 0
  br i1 %t160, label %abi.ok73, label %abi.status.fail74
abi.status.fail74:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 179)
  br label %xiao.error.terminal
abi.ok73:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t161 = call i32 @xiao_runtime_error_class()
  %t162 = icmp eq i32 %t161, 2
  br i1 %t162, label %xiao.error.report75, label %xiao.error.unmatched76
xiao.error.unmatched76:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site1)
  br label %xiao.error.report75
xiao.error.report75:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t163 = call i32 @xiao_runtime_error_exit_code()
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

