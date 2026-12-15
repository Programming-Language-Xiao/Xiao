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
  %slot1 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t8 = alloca %xiao.value, i64 7
  %t13 = alloca %xiao.value
  %t14 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t37 = alloca %xiao.value
  %t38 = alloca %xiao.value
  %t42 = alloca %xiao.value
  %t43 = alloca %xiao.value
  %t53 = alloca ptr
  %t56 = alloca %xiao.value
  %t57 = alloca %xiao.value
  %t58 = alloca %xiao.value
  %t59 = alloca %xiao.value
  %t60 = alloca %xiao.value
  %t61 = alloca %xiao.value
  %t62 = alloca %xiao.value
  %t68 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t72 = alloca i64
  %t76 = alloca i64
  %t79 = alloca %xiao.value
  %t80 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t88 = alloca %xiao.value
  %t89 = alloca %xiao.value
  %t90 = alloca %xiao.value
  %t95 = alloca %xiao.value
  %t102 = alloca %xiao.value
  %t103 = alloca %xiao.value
  %t104 = alloca %xiao.value
  %t108 = alloca %xiao.value
  %t109 = alloca %xiao.value
  %t110 = alloca %xiao.value
  %t111 = alloca %xiao.value
  %t117 = alloca %xiao.value
  %t121 = alloca %xiao.value, i64 1
  %t125 = alloca %xiao.value
  %t127 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.generated.site0
  call void @xiao_runtime_error_checkpoint_reset()
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_release_trace_begin()
  store %xiao.value zeroinitializer, ptr %slot1
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes0, i64 0, i64 0
  %t1 = insertvalue %xiao.bytes zeroinitializer, ptr %t0, 0
  %t2 = insertvalue %xiao.bytes %t1, i64 5, 1
  %t3 = call i32 @xiao_runtime_language_context_set(%xiao.bytes %t2)
  %t4 = icmp eq i32 %t3, 0
  br i1 %t4, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t7 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t7, ptr %slot0
  %t9 = call %xiao.value @xiao_runtime_value_int(i64 3)
  %t10 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t11 = insertvalue %xiao.bytes zeroinitializer, ptr %t10, 0
  %t12 = insertvalue %xiao.bytes %t11, i64 5, 1
  store %xiao.value %t9, ptr %t13
  store %xiao.value zeroinitializer, ptr %t14
  %t15 = call i32 @xiao_runtime_value_unary(%xiao.bytes %t12, ptr %t13, ptr %t14)
  %t16 = icmp eq i32 %t15, 0
  br i1 %t16, label %abi.ok4, label %abi.status.fail5
abi.status.fail5:
  call i32 @xiao_runtime_error_attach_span(i64 153, i64 155)
  br label %dynamic.unary.fail2
abi.ok4:
  %t17 = load %xiao.value, ptr %t14
  store %xiao.value %t9, ptr %t18
  call void @xiao_runtime_value_release_strong(ptr %t18)
  br label %dynamic.unary.continue3
dynamic.unary.fail2:
  store %xiao.value %t9, ptr %t19
  call void @xiao_runtime_value_release_strong(ptr %t19)
  br label %xiao.error.terminal
dynamic.unary.continue3:
  %t20 = getelementptr %xiao.value, ptr %t8, i64 0
  store %xiao.value %t17, ptr %t20
  %t21 = call %xiao.value @xiao_runtime_value_int(i64 2)
  %t22 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t23 = insertvalue %xiao.bytes zeroinitializer, ptr %t22, 0
  %t24 = insertvalue %xiao.bytes %t23, i64 5, 1
  store %xiao.value %t21, ptr %t25
  store %xiao.value zeroinitializer, ptr %t26
  %t27 = call i32 @xiao_runtime_value_unary(%xiao.bytes %t24, ptr %t25, ptr %t26)
  %t28 = icmp eq i32 %t27, 0
  br i1 %t28, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 157, i64 159)
  br label %dynamic.unary.fail6
abi.ok8:
  %t29 = load %xiao.value, ptr %t26
  store %xiao.value %t21, ptr %t30
  call void @xiao_runtime_value_release_strong(ptr %t30)
  br label %dynamic.unary.continue7
dynamic.unary.fail6:
  store %xiao.value %t21, ptr %t31
  call void @xiao_runtime_value_release_strong(ptr %t31)
  br label %xiao.error.terminal
dynamic.unary.continue7:
  %t32 = getelementptr %xiao.value, ptr %t8, i64 1
  store %xiao.value %t29, ptr %t32
  %t33 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t34 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t35 = insertvalue %xiao.bytes zeroinitializer, ptr %t34, 0
  %t36 = insertvalue %xiao.bytes %t35, i64 5, 1
  store %xiao.value %t33, ptr %t37
  store %xiao.value zeroinitializer, ptr %t38
  %t39 = call i32 @xiao_runtime_value_unary(%xiao.bytes %t36, ptr %t37, ptr %t38)
  %t40 = icmp eq i32 %t39, 0
  br i1 %t40, label %abi.ok12, label %abi.status.fail13
abi.status.fail13:
  call i32 @xiao_runtime_error_attach_span(i64 161, i64 163)
  br label %dynamic.unary.fail10
abi.ok12:
  %t41 = load %xiao.value, ptr %t38
  store %xiao.value %t33, ptr %t42
  call void @xiao_runtime_value_release_strong(ptr %t42)
  br label %dynamic.unary.continue11
dynamic.unary.fail10:
  store %xiao.value %t33, ptr %t43
  call void @xiao_runtime_value_release_strong(ptr %t43)
  br label %xiao.error.terminal
dynamic.unary.continue11:
  %t44 = getelementptr %xiao.value, ptr %t8, i64 2
  store %xiao.value %t41, ptr %t44
  %t45 = call %xiao.value @xiao_runtime_value_int(i64 0)
  %t46 = getelementptr %xiao.value, ptr %t8, i64 3
  store %xiao.value %t45, ptr %t46
  %t47 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t48 = getelementptr %xiao.value, ptr %t8, i64 4
  store %xiao.value %t47, ptr %t48
  %t49 = call %xiao.value @xiao_runtime_value_int(i64 2)
  %t50 = getelementptr %xiao.value, ptr %t8, i64 5
  store %xiao.value %t49, ptr %t50
  %t51 = call %xiao.value @xiao_runtime_value_int(i64 3)
  %t52 = getelementptr %xiao.value, ptr %t8, i64 6
  store %xiao.value %t51, ptr %t52
  store ptr null, ptr %t53
  %t54 = call i32 @xiao_runtime_array_new(ptr %t8, i64 7, ptr %t53)
  %t55 = icmp eq i32 %t54, 0
  br i1 %t55, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok14:
  store %xiao.value %t17, ptr %t56
  call void @xiao_runtime_value_release_strong(ptr %t56)
  store %xiao.value %t29, ptr %t57
  call void @xiao_runtime_value_release_strong(ptr %t57)
  store %xiao.value %t41, ptr %t58
  call void @xiao_runtime_value_release_strong(ptr %t58)
  store %xiao.value %t45, ptr %t59
  call void @xiao_runtime_value_release_strong(ptr %t59)
  store %xiao.value %t47, ptr %t60
  call void @xiao_runtime_value_release_strong(ptr %t60)
  store %xiao.value %t49, ptr %t61
  call void @xiao_runtime_value_release_strong(ptr %t61)
  store %xiao.value %t51, ptr %t62
  call void @xiao_runtime_value_release_strong(ptr %t62)
  %t63 = load ptr, ptr %t53
  %t64 = call %xiao.value @xiao_runtime_value_array_owned(ptr %t63)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  store %xiao.value %t64, ptr %xiao.generated.site0
  %t65 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t66 = insertvalue %xiao.bytes zeroinitializer, ptr %t65, 0
  %t67 = insertvalue %xiao.bytes %t66, i64 8, 1
  store %xiao.value %t64, ptr %t68
  %t69 = call i32 @xiao_runtime_dynamic_check(%xiao.bytes %t67, ptr %t68)
  %t70 = icmp eq i32 %t69, 0
  br i1 %t70, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 152, i64 176)
  br label %dynamic.for.fail16
abi.ok18:
  store %xiao.value %t64, ptr %t71
  store i64 0, ptr %t72
  %t73 = call i32 @xiao_runtime_value_iter_len(ptr %t71, ptr %t72)
  %t74 = icmp eq i32 %t73, 0
  br i1 %t74, label %abi.ok20, label %abi.status.fail21
abi.status.fail21:
  call i32 @xiao_runtime_error_attach_span(i64 152, i64 176)
  br label %dynamic.for.fail16
abi.ok20:
  %t75 = load i64, ptr %t72
  store i64 0, ptr %t76
  br label %dynamic.for.cond22
dynamic.for.cond22:
  %t77 = load i64, ptr %t76
  %t78 = icmp ult i64 %t77, %t75
  br i1 %t78, label %dynamic.for.body23, label %dynamic.for.end25
dynamic.for.body23:
  store %xiao.value %t64, ptr %t79
  store %xiao.value zeroinitializer, ptr %t80
  %t81 = call i32 @xiao_runtime_value_iter_get(ptr %t79, i64 %t77, ptr %t80)
  %t82 = icmp eq i32 %t81, 0
  br i1 %t82, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 143, i64 148)
  br label %dynamic.for.fail16
abi.ok26:
  %t83 = load %xiao.value, ptr %t80
  call void @xiao_runtime_value_release_strong(ptr %slot1)
  store %xiao.value %t83, ptr %slot1
  store %xiao.value zeroinitializer, ptr %t84
  %t85 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t84)
  %t86 = icmp eq i32 %t85, 0
  br i1 %t86, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %dynamic.for.fail16
abi.ok28:
  %t87 = load %xiao.value, ptr %t84
  store %xiao.value zeroinitializer, ptr %t88
  store %xiao.value zeroinitializer, ptr %t89
  store %xiao.value zeroinitializer, ptr %t90
  %t91 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t90)
  %t92 = icmp eq i32 %t91, 0
  br i1 %t92, label %abi.ok33, label %abi.status.fail34
abi.status.fail34:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %dynamic.call.arguments.fail31
abi.ok33:
  %t93 = load %xiao.value, ptr %t90
  store %xiao.value %t93, ptr %t88
  %t94 = call %xiao.value @xiao_runtime_value_int(i64 3)
  store %xiao.value %t94, ptr %t89
  br label %dynamic.call.arguments.ready32
dynamic.call.arguments.fail31:
  call void @xiao_runtime_value_release_strong(ptr %t88)
  call void @xiao_runtime_value_release_strong(ptr %t89)
  br label %dynamic.binary.left.fail30
dynamic.call.arguments.ready32:
  store %xiao.value zeroinitializer, ptr %t95
  call void @xiao.fn.53aa84e8b4de2aff(ptr %t95, ptr %t88, ptr %t89)
  call void @xiao_runtime_value_release_strong(ptr %t88)
  call void @xiao_runtime_value_release_strong(ptr %t89)
  %t96 = call i32 @xiao_runtime_error_class()
  %t97 = icmp eq i32 %t96, 0
  br i1 %t97, label %dynamic.call.ok35, label %dynamic.call.fail36
dynamic.call.fail36:
  br label %dynamic.binary.left.fail30
dynamic.call.ok35:
  %t98 = load %xiao.value, ptr %t95
  %t99 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t100 = insertvalue %xiao.bytes zeroinitializer, ptr %t99, 0
  %t101 = insertvalue %xiao.bytes %t100, i64 3, 1
  store %xiao.value %t87, ptr %t102
  store %xiao.value %t98, ptr %t103
  store %xiao.value zeroinitializer, ptr %t104
  %t105 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t101, ptr %t102, ptr %t103, ptr %t104)
  %t106 = icmp eq i32 %t105, 0
  br i1 %t106, label %abi.ok39, label %abi.status.fail40
abi.status.fail40:
  call i32 @xiao_runtime_error_attach_span(i64 189, i64 210)
  br label %dynamic.binary.fail37
abi.ok39:
  %t107 = load %xiao.value, ptr %t104
  store %xiao.value %t87, ptr %t108
  call void @xiao_runtime_value_release_strong(ptr %t108)
  store %xiao.value %t98, ptr %t109
  call void @xiao_runtime_value_release_strong(ptr %t109)
  br label %dynamic.binary.continue38
dynamic.binary.fail37:
  store %xiao.value %t98, ptr %t110
  call void @xiao_runtime_value_release_strong(ptr %t110)
  br label %dynamic.binary.left.fail30
dynamic.binary.left.fail30:
  store %xiao.value %t87, ptr %t111
  call void @xiao_runtime_value_release_strong(ptr %t111)
  br label %dynamic.for.fail16
dynamic.binary.continue38:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t107, ptr %slot0
  br label %dynamic.for.advance24
dynamic.for.advance24:
  %t112 = add i64 %t77, 1
  store i64 %t112, ptr %t76
  br label %dynamic.for.cond22
dynamic.for.end25:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %dynamic.for.continue17
dynamic.for.fail16:
  %t113 = call i32 @xiao_runtime_error_class()
  %t114 = icmp eq i32 %t113, 2
  br i1 %t114, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable42
dynamic.error-cleanup.recoverable42:
  br label %dynamic.for.source-cleanup41
dynamic.for.source-cleanup41:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.terminal
dynamic.for.continue17:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t115 = call i32 @xiao_runtime_error_class()
  %t116 = icmp eq i32 %t115, 0
  br i1 %t116, label %abi.error.ok43, label %abi.error.fail44
abi.error.fail44:
  call i32 @xiao_runtime_error_attach_span(i64 139, i64 211)
  br label %xiao.error.terminal
abi.error.ok43:
  store %xiao.value zeroinitializer, ptr %t117
  %t118 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t117)
  %t119 = icmp eq i32 %t118, 0
  br i1 %t119, label %abi.ok45, label %abi.status.fail46
abi.status.fail46:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok45:
  %t120 = load %xiao.value, ptr %t117
  %t122 = getelementptr inbounds %xiao.value, ptr %t121, i64 0
  store %xiao.value %t120, ptr %t122
  %t123 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t121, i64 1, i64 127)
  %t124 = icmp eq i32 %t123, 0
  br i1 %t124, label %abi.ok47, label %abi.status.fail48
abi.status.fail48:
  call i32 @xiao_runtime_error_attach_span(i64 211, i64 223)
  br label %xiao.error.terminal
abi.ok47:
  store %xiao.value %t120, ptr %t125
  call void @xiao_runtime_value_release_strong(ptr %t125)
  %t126 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t126, ptr %t127
  call void @xiao_runtime_value_release_strong(ptr %t127)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t128 = call i32 @xiao_runtime_error_class()
  %t129 = icmp eq i32 %t128, 0
  br i1 %t129, label %abi.ok49, label %abi.status.fail50
abi.status.fail50:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.error.terminal
abi.ok49:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t130 = call i32 @xiao_runtime_error_class()
  %t131 = icmp eq i32 %t130, 2
  br i1 %t131, label %xiao.error.report51, label %xiao.error.unmatched52
xiao.error.unmatched52:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.report51
xiao.error.report51:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t132 = call i32 @xiao_runtime_error_exit_code()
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
  %t17 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t24 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t36 = alloca %xiao.value
  %t37 = alloca %xiao.value
  %t41 = alloca %xiao.value
  %t42 = alloca %xiao.value
  %t43 = alloca %xiao.value
  %t44 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t61 = alloca %xiao.value
  %t62 = alloca %xiao.value
  %t63 = alloca %xiao.value
  %t67 = alloca %xiao.value
  %t68 = alloca %xiao.value
  %t69 = alloca %xiao.value
  %t70 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t79 = alloca %xiao.value
  %t80 = alloca %xiao.value
  %t81 = alloca %xiao.value
  %t85 = alloca %xiao.value
  %t86 = alloca %xiao.value
  %t87 = alloca %xiao.value
  %t88 = alloca %xiao.value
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
  store %xiao.value %t9, ptr %t17
  store %xiao.value %t13, ptr %t18
  store %xiao.value zeroinitializer, ptr %t19
  %t20 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t16, ptr %t17, ptr %t18, ptr %t19)
  %t21 = icmp eq i32 %t20, 0
  br i1 %t21, label %abi.ok11, label %abi.status.fail12
abi.status.fail12:
  call i32 @xiao_runtime_error_attach_span(i64 48, i64 60)
  br label %dynamic.binary.fail9
abi.ok11:
  %t22 = load %xiao.value, ptr %t19
  store %xiao.value %t9, ptr %t23
  call void @xiao_runtime_value_release_strong(ptr %t23)
  store %xiao.value %t13, ptr %t24
  call void @xiao_runtime_value_release_strong(ptr %t24)
  br label %dynamic.binary.continue10
dynamic.binary.fail9:
  store %xiao.value %t13, ptr %t25
  call void @xiao_runtime_value_release_strong(ptr %t25)
  br label %dynamic.binary.left.fail6
dynamic.binary.left.fail6:
  store %xiao.value %t9, ptr %t26
  call void @xiao_runtime_value_release_strong(ptr %t26)
  br label %xiao.fn.error
dynamic.binary.continue10:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t22, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t27
  %t28 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t27)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok13:
  %t30 = load %xiao.value, ptr %t27
  %t31 = call %xiao.value @xiao_runtime_value_int(i64 0)
  %t32 = getelementptr inbounds [3 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t33 = insertvalue %xiao.bytes zeroinitializer, ptr %t32, 0
  %t34 = insertvalue %xiao.bytes %t33, i64 2, 1
  store %xiao.value %t30, ptr %t35
  store %xiao.value %t31, ptr %t36
  store %xiao.value zeroinitializer, ptr %t37
  %t38 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t34, ptr %t35, ptr %t36, ptr %t37)
  %t39 = icmp eq i32 %t38, 0
  br i1 %t39, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 68, i64 77)
  br label %dynamic.binary.fail16
abi.ok18:
  %t40 = load %xiao.value, ptr %t37
  store %xiao.value %t30, ptr %t41
  call void @xiao_runtime_value_release_strong(ptr %t41)
  store %xiao.value %t31, ptr %t42
  call void @xiao_runtime_value_release_strong(ptr %t42)
  br label %dynamic.binary.continue17
dynamic.binary.fail16:
  store %xiao.value %t31, ptr %t43
  call void @xiao_runtime_value_release_strong(ptr %t43)
  br label %dynamic.binary.left.fail15
dynamic.binary.left.fail15:
  store %xiao.value %t30, ptr %t44
  call void @xiao_runtime_value_release_strong(ptr %t44)
  br label %xiao.fn.error
dynamic.binary.continue17:
  %t45 = extractvalue %xiao.value %t40, 0
  %t46 = icmp eq i32 %t45, 1
  br i1 %t46, label %dynamic.bool.ok20, label %xiao.fn.error
dynamic.bool.ok20:
  %t47 = extractvalue %xiao.value %t40, 1
  %t48 = trunc i64 %t47 to i1
  store %xiao.value %t40, ptr %t49
  call void @xiao_runtime_value_release_strong(ptr %t49)
  br i1 %t48, label %dynamic.if.then21, label %dynamic.if.next22
dynamic.if.then21:
  store %xiao.value zeroinitializer, ptr %t50
  %t51 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t50)
  %t52 = icmp eq i32 %t51, 0
  br i1 %t52, label %abi.ok24, label %abi.status.fail25
abi.status.fail25:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok24:
  %t53 = load %xiao.value, ptr %t50
  store %xiao.value zeroinitializer, ptr %t54
  %t55 = call i32 @xiao_runtime_value_copy(ptr %slot2, ptr %t54)
  %t56 = icmp eq i32 %t55, 0
  br i1 %t56, label %abi.ok27, label %abi.status.fail28
abi.status.fail28:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %dynamic.binary.left.fail26
abi.ok27:
  %t57 = load %xiao.value, ptr %t54
  %t58 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes8, i64 0, i64 0
  %t59 = insertvalue %xiao.bytes zeroinitializer, ptr %t58, 0
  %t60 = insertvalue %xiao.bytes %t59, i64 3, 1
  store %xiao.value %t53, ptr %t61
  store %xiao.value %t57, ptr %t62
  store %xiao.value zeroinitializer, ptr %t63
  %t64 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t60, ptr %t61, ptr %t62, ptr %t63)
  %t65 = icmp eq i32 %t64, 0
  br i1 %t65, label %abi.ok31, label %abi.status.fail32
abi.status.fail32:
  call i32 @xiao_runtime_error_attach_span(i64 93, i64 106)
  br label %dynamic.binary.fail29
abi.ok31:
  %t66 = load %xiao.value, ptr %t63
  store %xiao.value %t53, ptr %t67
  call void @xiao_runtime_value_release_strong(ptr %t67)
  store %xiao.value %t57, ptr %t68
  call void @xiao_runtime_value_release_strong(ptr %t68)
  br label %dynamic.binary.continue30
dynamic.binary.fail29:
  store %xiao.value %t57, ptr %t69
  call void @xiao_runtime_value_release_strong(ptr %t69)
  br label %dynamic.binary.left.fail26
dynamic.binary.left.fail26:
  store %xiao.value %t53, ptr %t70
  call void @xiao_runtime_value_release_strong(ptr %t70)
  br label %xiao.fn.error
dynamic.binary.continue30:
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t66, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
dynamic.if.next22:
  br label %dynamic.if.merge23
dynamic.if.merge23:
  store %xiao.value zeroinitializer, ptr %t71
  %t72 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t71)
  %t73 = icmp eq i32 %t72, 0
  br i1 %t73, label %abi.ok33, label %abi.status.fail34
abi.status.fail34:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok33:
  %t74 = load %xiao.value, ptr %t71
  %t75 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t76 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes9, i64 0, i64 0
  %t77 = insertvalue %xiao.bytes zeroinitializer, ptr %t76, 0
  %t78 = insertvalue %xiao.bytes %t77, i64 3, 1
  store %xiao.value %t74, ptr %t79
  store %xiao.value %t75, ptr %t80
  store %xiao.value zeroinitializer, ptr %t81
  %t82 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t78, ptr %t79, ptr %t80, ptr %t81)
  %t83 = icmp eq i32 %t82, 0
  br i1 %t83, label %abi.ok38, label %abi.status.fail39
abi.status.fail39:
  call i32 @xiao_runtime_error_attach_span(i64 118, i64 127)
  br label %dynamic.binary.fail36
abi.ok38:
  %t84 = load %xiao.value, ptr %t81
  store %xiao.value %t74, ptr %t85
  call void @xiao_runtime_value_release_strong(ptr %t85)
  store %xiao.value %t75, ptr %t86
  call void @xiao_runtime_value_release_strong(ptr %t86)
  br label %dynamic.binary.continue37
dynamic.binary.fail36:
  store %xiao.value %t75, ptr %t87
  call void @xiao_runtime_value_release_strong(ptr %t87)
  br label %dynamic.binary.left.fail35
dynamic.binary.left.fail35:
  store %xiao.value %t74, ptr %t88
  call void @xiao_runtime_value_release_strong(ptr %t88)
  br label %xiao.fn.error
dynamic.binary.continue37:
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  store %xiao.value %t84, ptr %xiao.return.site1
  store ptr %xiao.return.site1, ptr %xiao.return.source
  store i1 true, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  %t89 = call i32 @xiao_runtime_error_class()
  %t90 = icmp eq i32 %t89, 0
  br i1 %t90, label %abi.ok40, label %abi.status.fail41
abi.status.fail41:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 129)
  br label %xiao.fn.error
abi.ok40:
  %t91 = load ptr, ptr %xiao.return.source
  %t92 = icmp ne ptr %t91, null
  br i1 %t92, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t93 = load i1, ptr %xiao.return.temporary
  br i1 %t93, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t94 = call i32 @xiao_runtime_value_copy(ptr %t91, ptr %xiao.function.result)
  %t95 = icmp eq i32 %t94, 0
  br i1 %t95, label %abi.ok42, label %abi.status.fail43
abi.status.fail43:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 224)
  br label %xiao.fn.error
abi.ok42:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t96 = load %xiao.value, ptr %t91
  store %xiao.value %t96, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t91
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  %t97 = call i32 @xiao_runtime_error_class()
  %t98 = icmp eq i32 %t97, 0
  br i1 %t98, label %abi.ok44, label %abi.status.fail45
abi.status.fail45:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 129)
  br label %xiao.fn.error
abi.ok44:
  ret void
xiao.fn.error:
  %t99 = call i32 @xiao_runtime_error_class()
  %t100 = icmp eq i32 %t99, 2
  br i1 %t100, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site1)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t101 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes10, i64 0, i64 0
  %t102 = insertvalue %xiao.bytes zeroinitializer, ptr %t101, 0
  %t103 = insertvalue %xiao.bytes %t102, i64 5, 1
  %t104 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes11, i64 0, i64 0
  %t105 = insertvalue %xiao.bytes zeroinitializer, ptr %t104, 0
  %t106 = insertvalue %xiao.bytes %t105, i64 3, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t103, %xiao.bytes %t106, i64 0, i64 129)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

