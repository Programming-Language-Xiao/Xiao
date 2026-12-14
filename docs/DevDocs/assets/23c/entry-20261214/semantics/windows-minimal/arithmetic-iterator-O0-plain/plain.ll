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

; xiao.source-map statement 0..129
; xiao.source-map statement 40..60
; xiao.source-map if 65..111
; xiao.source-map return 86..106
; xiao.source-map return 111..127
; xiao.source-map statement 129..138
; xiao.source-map for 139..211
; xiao.source-map statement 181..210
; xiao.source-map statement 211..223
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [6 x i8] c"minus\00"
@.xiao.bytes2 = private unnamed_addr constant [6 x i8] c"minus\00"
@.xiao.bytes3 = private unnamed_addr constant [6 x i8] c"minus\00"
@.xiao.bytes4 = private unnamed_addr constant [9 x i8] c"iterable\00"
@.xiao.bytes5 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes6 = private unnamed_addr constant [4 x i8] c"rem\00"
@.xiao.bytes7 = private unnamed_addr constant [3 x i8] c"lt\00"
@.xiao.bytes8 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes9 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes10 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes11 = private unnamed_addr constant [4 x i8] c"mix\00"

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
  %slot1 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.bytes
  %t9 = alloca %xiao.value
  %t10 = alloca %xiao.value, i64 7
  %t12 = alloca %xiao.value
  %t16 = alloca %xiao.bytes
  %t17 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t30 = alloca %xiao.bytes
  %t31 = alloca %xiao.value
  %t32 = alloca %xiao.value
  %t36 = alloca %xiao.value
  %t37 = alloca %xiao.value
  %t40 = alloca %xiao.value
  %t44 = alloca %xiao.bytes
  %t45 = alloca %xiao.value
  %t46 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t51 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t57 = alloca %xiao.value
  %t60 = alloca %xiao.value
  %t63 = alloca %xiao.value
  %t65 = alloca ptr
  %t68 = alloca %xiao.value
  %t69 = alloca %xiao.value
  %t70 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t72 = alloca %xiao.value
  %t73 = alloca %xiao.value
  %t74 = alloca %xiao.value
  %t77 = alloca %xiao.value
  %t81 = alloca %xiao.bytes
  %t82 = alloca %xiao.value
  %t85 = alloca %xiao.value
  %t86 = alloca i64
  %t90 = alloca i64
  %t93 = alloca %xiao.value
  %t94 = alloca %xiao.value
  %t98 = alloca %xiao.value
  %t102 = alloca %xiao.value
  %t103 = alloca %xiao.value
  %t104 = alloca %xiao.value
  %t109 = alloca %xiao.value
  %t110 = alloca %xiao.value
  %t117 = alloca %xiao.bytes
  %t118 = alloca %xiao.value
  %t119 = alloca %xiao.value
  %t120 = alloca %xiao.value
  %t124 = alloca %xiao.value
  %t125 = alloca %xiao.value
  %t126 = alloca %xiao.value
  %t127 = alloca %xiao.value
  %t133 = alloca %xiao.value
  %t137 = alloca %xiao.value, i64 1
  %t141 = alloca %xiao.value
  %t143 = alloca %xiao.value
  %t144 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.generated.site0
  call void @xiao_runtime_error_checkpoint_reset()
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_release_trace_begin()
  store %xiao.value zeroinitializer, ptr %slot1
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
  store %xiao.value zeroinitializer, ptr %t9
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t9, i64 0)
  %t8 = load %xiao.value, ptr %t9
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t8, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t12
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t12, i64 3)
  %t11 = load %xiao.value, ptr %t12
  %t13 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t14 = insertvalue %xiao.bytes zeroinitializer, ptr %t13, 0
  %t15 = insertvalue %xiao.bytes %t14, i64 5, 1
  store %xiao.bytes %t15, ptr %t16
  store %xiao.value %t11, ptr %t17
  store %xiao.value zeroinitializer, ptr %t18
  %t19 = call i32 @xiao_runtime_value_unary(ptr %t16, ptr %t17, ptr %t18)
  %t20 = icmp eq i32 %t19, 0
  br i1 %t20, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 153, i64 155)
  br label %dynamic.unary.fail2
abi.ok4:
  %t21 = load %xiao.value, ptr %t18
  store %xiao.value %t11, ptr %t22
  call void @xiao_runtime_value_release_strong(ptr %t22)
  br label %dynamic.unary.continue3
dynamic.unary.fail2:
  store %xiao.value %t11, ptr %t23
  call void @xiao_runtime_value_release_strong(ptr %t23)
  br label %xiao.error.terminal
dynamic.unary.continue3:
  %t24 = getelementptr %xiao.value, ptr %t10, i64 0
  store %xiao.value %t21, ptr %t24
  store %xiao.value zeroinitializer, ptr %t26
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t26, i64 2)
  %t25 = load %xiao.value, ptr %t26
  %t27 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t28 = insertvalue %xiao.bytes zeroinitializer, ptr %t27, 0
  %t29 = insertvalue %xiao.bytes %t28, i64 5, 1
  store %xiao.bytes %t29, ptr %t30
  store %xiao.value %t25, ptr %t31
  store %xiao.value zeroinitializer, ptr %t32
  %t33 = call i32 @xiao_runtime_value_unary(ptr %t30, ptr %t31, ptr %t32)
  %t34 = icmp eq i32 %t33, 0
  br i1 %t34, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 157, i64 159)
  br label %dynamic.unary.fail6
abi.ok8:
  %t35 = load %xiao.value, ptr %t32
  store %xiao.value %t25, ptr %t36
  call void @xiao_runtime_value_release_strong(ptr %t36)
  br label %dynamic.unary.continue7
dynamic.unary.fail6:
  store %xiao.value %t25, ptr %t37
  call void @xiao_runtime_value_release_strong(ptr %t37)
  br label %xiao.error.terminal
dynamic.unary.continue7:
  %t38 = getelementptr %xiao.value, ptr %t10, i64 1
  store %xiao.value %t35, ptr %t38
  store %xiao.value zeroinitializer, ptr %t40
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t40, i64 1)
  %t39 = load %xiao.value, ptr %t40
  %t41 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t42 = insertvalue %xiao.bytes zeroinitializer, ptr %t41, 0
  %t43 = insertvalue %xiao.bytes %t42, i64 5, 1
  store %xiao.bytes %t43, ptr %t44
  store %xiao.value %t39, ptr %t45
  store %xiao.value zeroinitializer, ptr %t46
  %t47 = call i32 @xiao_runtime_value_unary(ptr %t44, ptr %t45, ptr %t46)
  %t48 = icmp eq i32 %t47, 0
  br i1 %t48, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 161, i64 163)
  br label %dynamic.unary.fail10
abi.ok12:
  %t49 = load %xiao.value, ptr %t46
  store %xiao.value %t39, ptr %t50
  call void @xiao_runtime_value_release_strong(ptr %t50)
  br label %dynamic.unary.continue11
dynamic.unary.fail10:
  store %xiao.value %t39, ptr %t51
  call void @xiao_runtime_value_release_strong(ptr %t51)
  br label %xiao.error.terminal
dynamic.unary.continue11:
  %t52 = getelementptr %xiao.value, ptr %t10, i64 2
  store %xiao.value %t49, ptr %t52
  store %xiao.value zeroinitializer, ptr %t54
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t54, i64 0)
  %t53 = load %xiao.value, ptr %t54
  %t55 = getelementptr %xiao.value, ptr %t10, i64 3
  store %xiao.value %t53, ptr %t55
  store %xiao.value zeroinitializer, ptr %t57
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t57, i64 1)
  %t56 = load %xiao.value, ptr %t57
  %t58 = getelementptr %xiao.value, ptr %t10, i64 4
  store %xiao.value %t56, ptr %t58
  store %xiao.value zeroinitializer, ptr %t60
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t60, i64 2)
  %t59 = load %xiao.value, ptr %t60
  %t61 = getelementptr %xiao.value, ptr %t10, i64 5
  store %xiao.value %t59, ptr %t61
  store %xiao.value zeroinitializer, ptr %t63
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t63, i64 3)
  %t62 = load %xiao.value, ptr %t63
  %t64 = getelementptr %xiao.value, ptr %t10, i64 6
  store %xiao.value %t62, ptr %t64
  store ptr null, ptr %t65
  %t66 = call i32 @xiao_runtime_array_new(ptr %t10, i64 7, ptr %t65)
  %t67 = icmp eq i32 %t66, 0
  br i1 %t67, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok14:
  store %xiao.value %t21, ptr %t68
  call void @xiao_runtime_value_release_strong(ptr %t68)
  store %xiao.value %t35, ptr %t69
  call void @xiao_runtime_value_release_strong(ptr %t69)
  store %xiao.value %t49, ptr %t70
  call void @xiao_runtime_value_release_strong(ptr %t70)
  store %xiao.value %t53, ptr %t71
  call void @xiao_runtime_value_release_strong(ptr %t71)
  store %xiao.value %t56, ptr %t72
  call void @xiao_runtime_value_release_strong(ptr %t72)
  store %xiao.value %t59, ptr %t73
  call void @xiao_runtime_value_release_strong(ptr %t73)
  store %xiao.value %t62, ptr %t74
  call void @xiao_runtime_value_release_strong(ptr %t74)
  %t75 = load ptr, ptr %t65
  store %xiao.value zeroinitializer, ptr %t77
  call void @xiao_runtime_value_array_owned(ptr sret(%xiao.value) %t77, ptr %t75)
  %t76 = load %xiao.value, ptr %t77
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  store %xiao.value %t76, ptr %xiao.generated.site0
  %t78 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t79 = insertvalue %xiao.bytes zeroinitializer, ptr %t78, 0
  %t80 = insertvalue %xiao.bytes %t79, i64 8, 1
  store %xiao.bytes %t80, ptr %t81
  store %xiao.value %t76, ptr %t82
  %t83 = call i32 @xiao_runtime_dynamic_check(ptr %t81, ptr %t82)
  %t84 = icmp eq i32 %t83, 0
  br i1 %t84, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 152, i64 176)
  br label %dynamic.for.fail16
abi.ok18:
  store %xiao.value %t76, ptr %t85
  store i64 0, ptr %t86
  %t87 = call i32 @xiao_runtime_value_iter_len(ptr %t85, ptr %t86)
  %t88 = icmp eq i32 %t87, 0
  br i1 %t88, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 152, i64 176)
  br label %dynamic.for.fail16
abi.ok20:
  %t89 = load i64, ptr %t86
  store i64 0, ptr %t90
  br label %dynamic.for.cond22
dynamic.for.cond22:
  %t91 = load i64, ptr %t90
  %t92 = icmp ult i64 %t91, %t89
  br i1 %t92, label %dynamic.for.body23, label %dynamic.for.end25
dynamic.for.body23:
  store %xiao.value %t76, ptr %t93
  store %xiao.value zeroinitializer, ptr %t94
  %t95 = call i32 @xiao_runtime_value_iter_get(ptr %t93, i64 %t91, ptr %t94)
  %t96 = icmp eq i32 %t95, 0
  br i1 %t96, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 143, i64 148)
  br label %dynamic.for.fail16
abi.ok26:
  %t97 = load %xiao.value, ptr %t94
  call void @xiao_runtime_value_release_strong(ptr %slot1)
  store %xiao.value %t97, ptr %slot1
  store %xiao.value zeroinitializer, ptr %t98
  %t99 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t98)
  %t100 = icmp eq i32 %t99, 0
  br i1 %t100, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %dynamic.for.fail16
abi.ok28:
  %t101 = load %xiao.value, ptr %t98
  store %xiao.value zeroinitializer, ptr %t102
  store %xiao.value zeroinitializer, ptr %t103
  store %xiao.value zeroinitializer, ptr %t104
  %t105 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t104)
  %t106 = icmp eq i32 %t105, 0
  br i1 %t106, label %abi.ok33, label %abi.status.fail34
abi.status.fail34:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %dynamic.call.arguments.fail31
abi.ok33:
  %t107 = load %xiao.value, ptr %t104
  store %xiao.value %t107, ptr %t102
  store %xiao.value zeroinitializer, ptr %t109
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t109, i64 3)
  %t108 = load %xiao.value, ptr %t109
  store %xiao.value %t108, ptr %t103
  br label %dynamic.call.arguments.ready32
dynamic.call.arguments.fail31:
  call void @xiao_runtime_value_release_strong(ptr %t102)
  call void @xiao_runtime_value_release_strong(ptr %t103)
  br label %dynamic.binary.left.fail30
dynamic.call.arguments.ready32:
  store %xiao.value zeroinitializer, ptr %t110
  call void @xiao.fn.53aa84e8b4de2aff(ptr %t110, ptr %t102, ptr %t103)
  call void @xiao_runtime_value_release_strong(ptr %t102)
  call void @xiao_runtime_value_release_strong(ptr %t103)
  %t111 = call i32 @xiao_runtime_error_class()
  %t112 = icmp eq i32 %t111, 0
  br i1 %t112, label %dynamic.call.ok35, label %dynamic.call.fail36
dynamic.call.fail36:
  br label %dynamic.binary.left.fail30
dynamic.call.ok35:
  %t113 = load %xiao.value, ptr %t110
  %t114 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t115 = insertvalue %xiao.bytes zeroinitializer, ptr %t114, 0
  %t116 = insertvalue %xiao.bytes %t115, i64 3, 1
  store %xiao.bytes %t116, ptr %t117
  store %xiao.value %t101, ptr %t118
  store %xiao.value %t113, ptr %t119
  store %xiao.value zeroinitializer, ptr %t120
  %t121 = call i32 @xiao_runtime_value_binary(ptr %t117, ptr %t118, ptr %t119, ptr %t120)
  %t122 = icmp eq i32 %t121, 0
  br i1 %t122, label %abi.ok39, label %abi.status.fail40
abi.status.fail40:
  call i32 @xiao_runtime_error_attach_span(i64 189, i64 210)
  br label %dynamic.binary.fail37
abi.ok39:
  %t123 = load %xiao.value, ptr %t120
  store %xiao.value %t101, ptr %t124
  call void @xiao_runtime_value_release_strong(ptr %t124)
  store %xiao.value %t113, ptr %t125
  call void @xiao_runtime_value_release_strong(ptr %t125)
  br label %dynamic.binary.continue38
dynamic.binary.fail37:
  store %xiao.value %t113, ptr %t126
  call void @xiao_runtime_value_release_strong(ptr %t126)
  br label %dynamic.binary.left.fail30
dynamic.binary.left.fail30:
  store %xiao.value %t101, ptr %t127
  call void @xiao_runtime_value_release_strong(ptr %t127)
  br label %dynamic.for.fail16
dynamic.binary.continue38:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t123, ptr %slot0
  br label %dynamic.for.advance24
dynamic.for.advance24:
  %t128 = add i64 %t91, 1
  store i64 %t128, ptr %t90
  br label %dynamic.for.cond22
dynamic.for.end25:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %dynamic.for.continue17
dynamic.for.fail16:
  %t129 = call i32 @xiao_runtime_error_class()
  %t130 = icmp eq i32 %t129, 2
  br i1 %t130, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable42
dynamic.error-cleanup.recoverable42:
  br label %dynamic.for.source-cleanup41
dynamic.for.source-cleanup41:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.terminal
dynamic.for.continue17:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t131 = call i32 @xiao_runtime_error_class()
  %t132 = icmp eq i32 %t131, 0
  br i1 %t132, label %abi.error.ok43, label %abi.error.fail44
abi.error.fail44:
  call i32 @xiao_runtime_error_attach_span(i64 139, i64 211)
  br label %xiao.error.terminal
abi.error.ok43:
  store %xiao.value zeroinitializer, ptr %t133
  %t134 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t133)
  %t135 = icmp eq i32 %t134, 0
  br i1 %t135, label %abi.ok45, label %abi.status.fail46
abi.status.fail46:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok45:
  %t136 = load %xiao.value, ptr %t133
  %t138 = getelementptr inbounds %xiao.value, ptr %t137, i64 0
  store %xiao.value %t136, ptr %t138
  %t139 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t137, i64 1, i64 127)
  %t140 = icmp eq i32 %t139, 0
  br i1 %t140, label %abi.ok47, label %abi.status.fail48
abi.status.fail48:
  call i32 @xiao_runtime_error_attach_span(i64 211, i64 223)
  br label %xiao.error.terminal
abi.ok47:
  store %xiao.value %t136, ptr %t141
  call void @xiao_runtime_value_release_strong(ptr %t141)
  store %xiao.value zeroinitializer, ptr %t143
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t143)
  %t142 = load %xiao.value, ptr %t143
  store %xiao.value %t142, ptr %t144
  call void @xiao_runtime_value_release_strong(ptr %t144)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t145 = call i32 @xiao_runtime_error_class()
  %t146 = icmp eq i32 %t145, 0
  br i1 %t146, label %abi.ok49, label %abi.status.fail50
abi.status.fail50:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok49:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t147 = call i32 @xiao_runtime_error_class()
  %t148 = icmp eq i32 %t147, 2
  br i1 %t148, label %xiao.error.report51, label %xiao.error.unmatched52
xiao.error.unmatched52:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.report51
xiao.error.report51:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t149 = call i32 @xiao_runtime_error_exit_code()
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

define void @xiao.fn.53aa84e8b4de2aff(ptr %xiao.function.result, ptr %xiao.arg0, ptr %xiao.arg1) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.site1 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot1 = alloca %xiao.value
  %slot2 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t6 = alloca %xiao.value
  %t10 = alloca %xiao.value
  %t17 = alloca %xiao.bytes
  %t18 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t20 = alloca %xiao.value
  %t24 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t33 = alloca %xiao.value
  %t37 = alloca %xiao.bytes
  %t38 = alloca %xiao.value
  %t39 = alloca %xiao.value
  %t40 = alloca %xiao.value
  %t44 = alloca %xiao.value
  %t45 = alloca %xiao.value
  %t46 = alloca %xiao.value
  %t47 = alloca %xiao.value
  %t52 = alloca %xiao.value
  %t53 = alloca %xiao.value
  %t57 = alloca %xiao.value
  %t64 = alloca %xiao.bytes
  %t65 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t67 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t72 = alloca %xiao.value
  %t73 = alloca %xiao.value
  %t74 = alloca %xiao.value
  %t75 = alloca %xiao.value
  %t80 = alloca %xiao.value
  %t84 = alloca %xiao.bytes
  %t85 = alloca %xiao.value
  %t86 = alloca %xiao.value
  %t87 = alloca %xiao.value
  %t91 = alloca %xiao.value
  %t92 = alloca %xiao.value
  %t93 = alloca %xiao.value
  %t94 = alloca %xiao.value
  %t110 = alloca %xiao.bytes
  %t114 = alloca %xiao.bytes
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store %xiao.value zeroinitializer, ptr %xiao.return.site1
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot1
  store %xiao.value zeroinitializer, ptr %slot2
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot1)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok0:
  %t2 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg1, ptr %slot2)
  %t3 = icmp eq i32 %t2, 0
  br i1 %t3, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok2:
  %t4 = load %xiao.value, ptr %slot1
  %t5 = load %xiao.value, ptr %slot2
  store %xiao.value zeroinitializer, ptr %t6
  %t7 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t6)
  %t8 = icmp eq i32 %t7, 0
  br i1 %t8, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok4:
  %t9 = load %xiao.value, ptr %t6
  store %xiao.value zeroinitializer, ptr %t10
  %t11 = call i32 @xiao_runtime_value_copy(ptr %slot2, ptr %t10)
  %t12 = icmp eq i32 %t11, 0
  br i1 %t12, label %abi.ok7, label %abi.status.fail8
abi.status.fail8:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %dynamic.binary.left.fail6
abi.ok7:
  %t13 = load %xiao.value, ptr %t10
  %t14 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t15 = insertvalue %xiao.bytes zeroinitializer, ptr %t14, 0
  %t16 = insertvalue %xiao.bytes %t15, i64 3, 1
  store %xiao.bytes %t16, ptr %t17
  store %xiao.value %t9, ptr %t18
  store %xiao.value %t13, ptr %t19
  store %xiao.value zeroinitializer, ptr %t20
  %t21 = call i32 @xiao_runtime_value_binary(ptr %t17, ptr %t18, ptr %t19, ptr %t20)
  %t22 = icmp eq i32 %t21, 0
  br i1 %t22, label %abi.ok11, label %abi.status.fail12
abi.status.fail12:
  call i32 @xiao_runtime_error_attach_span(i64 48, i64 60)
  br label %dynamic.binary.fail9
abi.ok11:
  %t23 = load %xiao.value, ptr %t20
  store %xiao.value %t9, ptr %t24
  call void @xiao_runtime_value_release_strong(ptr %t24)
  store %xiao.value %t13, ptr %t25
  call void @xiao_runtime_value_release_strong(ptr %t25)
  br label %dynamic.binary.continue10
dynamic.binary.fail9:
  store %xiao.value %t13, ptr %t26
  call void @xiao_runtime_value_release_strong(ptr %t26)
  br label %dynamic.binary.left.fail6
dynamic.binary.left.fail6:
  store %xiao.value %t9, ptr %t27
  call void @xiao_runtime_value_release_strong(ptr %t27)
  br label %xiao.fn.error
dynamic.binary.continue10:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t23, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t28
  %t29 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t28)
  %t30 = icmp eq i32 %t29, 0
  br i1 %t30, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok13:
  %t31 = load %xiao.value, ptr %t28
  store %xiao.value zeroinitializer, ptr %t33
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t33, i64 0)
  %t32 = load %xiao.value, ptr %t33
  %t34 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t35 = insertvalue %xiao.bytes zeroinitializer, ptr %t34, 0
  %t36 = insertvalue %xiao.bytes %t35, i64 2, 1
  store %xiao.bytes %t36, ptr %t37
  store %xiao.value %t31, ptr %t38
  store %xiao.value %t32, ptr %t39
  store %xiao.value zeroinitializer, ptr %t40
  %t41 = call i32 @xiao_runtime_value_binary(ptr %t37, ptr %t38, ptr %t39, ptr %t40)
  %t42 = icmp eq i32 %t41, 0
  br i1 %t42, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 68, i64 77)
  br label %dynamic.binary.fail16
abi.ok18:
  %t43 = load %xiao.value, ptr %t40
  store %xiao.value %t31, ptr %t44
  call void @xiao_runtime_value_release_strong(ptr %t44)
  store %xiao.value %t32, ptr %t45
  call void @xiao_runtime_value_release_strong(ptr %t45)
  br label %dynamic.binary.continue17
dynamic.binary.fail16:
  store %xiao.value %t32, ptr %t46
  call void @xiao_runtime_value_release_strong(ptr %t46)
  br label %dynamic.binary.left.fail15
dynamic.binary.left.fail15:
  store %xiao.value %t31, ptr %t47
  call void @xiao_runtime_value_release_strong(ptr %t47)
  br label %xiao.fn.error
dynamic.binary.continue17:
  %t48 = extractvalue %xiao.value %t43, 0
  %t49 = icmp eq i32 %t48, 1
  br i1 %t49, label %dynamic.bool.ok20, label %xiao.fn.error
dynamic.bool.ok20:
  %t50 = extractvalue %xiao.value %t43, 1
  %t51 = trunc i64 %t50 to i1
  store %xiao.value %t43, ptr %t52
  call void @xiao_runtime_value_release_strong(ptr %t52)
  br i1 %t51, label %dynamic.if.then21, label %dynamic.if.next22
dynamic.if.then21:
  store %xiao.value zeroinitializer, ptr %t53
  %t54 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t53)
  %t55 = icmp eq i32 %t54, 0
  br i1 %t55, label %abi.ok24, label %abi.status.fail25
abi.status.fail25:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok24:
  %t56 = load %xiao.value, ptr %t53
  store %xiao.value zeroinitializer, ptr %t57
  %t58 = call i32 @xiao_runtime_value_copy(ptr %slot2, ptr %t57)
  %t59 = icmp eq i32 %t58, 0
  br i1 %t59, label %abi.ok27, label %abi.status.fail28
abi.status.fail28:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %dynamic.binary.left.fail26
abi.ok27:
  %t60 = load %xiao.value, ptr %t57
  %t61 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes8, i64 0, i64 0
  %t62 = insertvalue %xiao.bytes zeroinitializer, ptr %t61, 0
  %t63 = insertvalue %xiao.bytes %t62, i64 3, 1
  store %xiao.bytes %t63, ptr %t64
  store %xiao.value %t56, ptr %t65
  store %xiao.value %t60, ptr %t66
  store %xiao.value zeroinitializer, ptr %t67
  %t68 = call i32 @xiao_runtime_value_binary(ptr %t64, ptr %t65, ptr %t66, ptr %t67)
  %t69 = icmp eq i32 %t68, 0
  br i1 %t69, label %abi.ok31, label %abi.status.fail32
abi.status.fail32:
  call i32 @xiao_runtime_error_attach_span(i64 93, i64 106)
  br label %dynamic.binary.fail29
abi.ok31:
  %t70 = load %xiao.value, ptr %t67
  store %xiao.value %t56, ptr %t71
  call void @xiao_runtime_value_release_strong(ptr %t71)
  store %xiao.value %t60, ptr %t72
  call void @xiao_runtime_value_release_strong(ptr %t72)
  br label %dynamic.binary.continue30
dynamic.binary.fail29:
  store %xiao.value %t60, ptr %t73
  call void @xiao_runtime_value_release_strong(ptr %t73)
  br label %dynamic.binary.left.fail26
dynamic.binary.left.fail26:
  store %xiao.value %t56, ptr %t74
  call void @xiao_runtime_value_release_strong(ptr %t74)
  br label %xiao.fn.error
dynamic.binary.continue30:
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t70, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.next22:
  br label %dynamic.if.merge23
dynamic.if.merge23:
  store %xiao.value zeroinitializer, ptr %t75
  %t76 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t75)
  %t77 = icmp eq i32 %t76, 0
  br i1 %t77, label %abi.ok33, label %abi.status.fail34
abi.status.fail34:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok33:
  %t78 = load %xiao.value, ptr %t75
  store %xiao.value zeroinitializer, ptr %t80
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t80, i64 1)
  %t79 = load %xiao.value, ptr %t80
  %t81 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes9, i64 0, i64 0
  %t82 = insertvalue %xiao.bytes zeroinitializer, ptr %t81, 0
  %t83 = insertvalue %xiao.bytes %t82, i64 3, 1
  store %xiao.bytes %t83, ptr %t84
  store %xiao.value %t78, ptr %t85
  store %xiao.value %t79, ptr %t86
  store %xiao.value zeroinitializer, ptr %t87
  %t88 = call i32 @xiao_runtime_value_binary(ptr %t84, ptr %t85, ptr %t86, ptr %t87)
  %t89 = icmp eq i32 %t88, 0
  br i1 %t89, label %abi.ok38, label %abi.status.fail39
abi.status.fail39:
  call i32 @xiao_runtime_error_attach_span(i64 118, i64 127)
  br label %dynamic.binary.fail36
abi.ok38:
  %t90 = load %xiao.value, ptr %t87
  store %xiao.value %t78, ptr %t91
  call void @xiao_runtime_value_release_strong(ptr %t91)
  store %xiao.value %t79, ptr %t92
  call void @xiao_runtime_value_release_strong(ptr %t92)
  br label %dynamic.binary.continue37
dynamic.binary.fail36:
  store %xiao.value %t79, ptr %t93
  call void @xiao_runtime_value_release_strong(ptr %t93)
  br label %dynamic.binary.left.fail35
dynamic.binary.left.fail35:
  store %xiao.value %t78, ptr %t94
  call void @xiao_runtime_value_release_strong(ptr %t94)
  br label %xiao.fn.error
dynamic.binary.continue37:
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  store %xiao.value %t90, ptr %xiao.return.site1
  store ptr %xiao.return.site1, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t95 = call i32 @xiao_runtime_error_class()
  %t96 = icmp eq i32 %t95, 0
  br i1 %t96, label %abi.ok40, label %abi.status.fail41
abi.status.fail41:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 129)
  br label %xiao.fn.error
abi.ok40:
  %t97 = load ptr, ptr %xiao.return.source
  %t98 = icmp ne ptr %t97, null
  br i1 %t98, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t99 = load i1, ptr %xiao.return.temporary
  br i1 %t99, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t100 = call i32 @xiao_runtime_value_copy(ptr %t97, ptr %xiao.function.result)
  %t101 = icmp eq i32 %t100, 0
  br i1 %t101, label %abi.ok42, label %abi.status.fail43
abi.status.fail43:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok42:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t102 = load %xiao.value, ptr %t97
  store %xiao.value %t102, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t97
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  %t103 = call i32 @xiao_runtime_error_class()
  %t104 = icmp eq i32 %t103, 0
  br i1 %t104, label %abi.ok44, label %abi.status.fail45
abi.status.fail45:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 129)
  br label %xiao.fn.error
abi.ok44:
  ret void
xiao.fn.error:
  %t105 = call i32 @xiao_runtime_error_class()
  %t106 = icmp eq i32 %t105, 2
  br i1 %t106, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t107 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes10, i64 0, i64 0
  %t108 = insertvalue %xiao.bytes zeroinitializer, ptr %t107, 0
  %t109 = insertvalue %xiao.bytes %t108, i64 5, 1
  store %xiao.bytes %t109, ptr %t110
  %t111 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes11, i64 0, i64 0
  %t112 = insertvalue %xiao.bytes zeroinitializer, ptr %t111, 0
  %t113 = insertvalue %xiao.bytes %t112, i64 3, 1
  store %xiao.bytes %t113, ptr %t114
  call void @xiao_runtime_error_push_native_frame(ptr %t110, ptr %t114, i64 0, i64 129)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

