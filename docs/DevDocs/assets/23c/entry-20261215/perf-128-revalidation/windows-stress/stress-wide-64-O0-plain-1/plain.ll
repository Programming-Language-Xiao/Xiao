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

; xiao.source-map statement 0..2816
; xiao.source-map statement 40..50
; xiao.source-map if 56..98
; xiao.source-map statement 73..92
; xiao.source-map if 98..140
; xiao.source-map statement 115..134
; xiao.source-map if 140..182
; xiao.source-map statement 157..176
; xiao.source-map if 182..224
; xiao.source-map statement 199..218
; xiao.source-map if 224..266
; xiao.source-map statement 241..260
; xiao.source-map if 266..308
; xiao.source-map statement 283..302
; xiao.source-map if 308..350
; xiao.source-map statement 325..344
; xiao.source-map if 350..392
; xiao.source-map statement 367..386
; xiao.source-map if 392..434
; xiao.source-map statement 409..428
; xiao.source-map if 434..477
; xiao.source-map statement 451..471
; xiao.source-map if 477..520
; xiao.source-map statement 494..514
; xiao.source-map if 520..563
; xiao.source-map statement 537..557
; xiao.source-map if 563..606
; xiao.source-map statement 580..600
; xiao.source-map if 606..649
; xiao.source-map statement 623..643
; xiao.source-map if 649..692
; xiao.source-map statement 666..686
; xiao.source-map if 692..735
; xiao.source-map statement 709..729
; xiao.source-map if 735..778
; xiao.source-map statement 752..772
; xiao.source-map if 778..821
; xiao.source-map statement 795..815
; xiao.source-map if 821..864
; xiao.source-map statement 838..858
; xiao.source-map if 864..907
; xiao.source-map statement 881..901
; xiao.source-map if 907..950
; xiao.source-map statement 924..944
; xiao.source-map if 950..993
; xiao.source-map statement 967..987
; xiao.source-map if 993..1036
; xiao.source-map statement 1010..1030
; xiao.source-map if 1036..1079
; xiao.source-map statement 1053..1073
; xiao.source-map if 1079..1122
; xiao.source-map statement 1096..1116
; xiao.source-map if 1122..1165
; xiao.source-map statement 1139..1159
; xiao.source-map if 1165..1208
; xiao.source-map statement 1182..1202
; xiao.source-map if 1208..1251
; xiao.source-map statement 1225..1245
; xiao.source-map if 1251..1294
; xiao.source-map statement 1268..1288
; xiao.source-map if 1294..1337
; xiao.source-map statement 1311..1331
; xiao.source-map if 1337..1380
; xiao.source-map statement 1354..1374
; xiao.source-map if 1380..1423
; xiao.source-map statement 1397..1417
; xiao.source-map if 1423..1466
; xiao.source-map statement 1440..1460
; xiao.source-map if 1466..1509
; xiao.source-map statement 1483..1503
; xiao.source-map if 1509..1552
; xiao.source-map statement 1526..1546
; xiao.source-map if 1552..1595
; xiao.source-map statement 1569..1589
; xiao.source-map if 1595..1638
; xiao.source-map statement 1612..1632
; xiao.source-map if 1638..1681
; xiao.source-map statement 1655..1675
; xiao.source-map if 1681..1724
; xiao.source-map statement 1698..1718
; xiao.source-map if 1724..1767
; xiao.source-map statement 1741..1761
; xiao.source-map if 1767..1810
; xiao.source-map statement 1784..1804
; xiao.source-map if 1810..1853
; xiao.source-map statement 1827..1847
; xiao.source-map if 1853..1896
; xiao.source-map statement 1870..1890
; xiao.source-map if 1896..1939
; xiao.source-map statement 1913..1933
; xiao.source-map if 1939..1982
; xiao.source-map statement 1956..1976
; xiao.source-map if 1982..2025
; xiao.source-map statement 1999..2019
; xiao.source-map if 2025..2068
; xiao.source-map statement 2042..2062
; xiao.source-map if 2068..2111
; xiao.source-map statement 2085..2105
; xiao.source-map if 2111..2154
; xiao.source-map statement 2128..2148
; xiao.source-map if 2154..2197
; xiao.source-map statement 2171..2191
; xiao.source-map if 2197..2240
; xiao.source-map statement 2214..2234
; xiao.source-map if 2240..2283
; xiao.source-map statement 2257..2277
; xiao.source-map if 2283..2326
; xiao.source-map statement 2300..2320
; xiao.source-map if 2326..2369
; xiao.source-map statement 2343..2363
; xiao.source-map if 2369..2412
; xiao.source-map statement 2386..2406
; xiao.source-map if 2412..2455
; xiao.source-map statement 2429..2449
; xiao.source-map if 2455..2498
; xiao.source-map statement 2472..2492
; xiao.source-map if 2498..2541
; xiao.source-map statement 2515..2535
; xiao.source-map if 2541..2584
; xiao.source-map statement 2558..2578
; xiao.source-map if 2584..2627
; xiao.source-map statement 2601..2621
; xiao.source-map if 2627..2670
; xiao.source-map statement 2644..2664
; xiao.source-map if 2670..2713
; xiao.source-map statement 2687..2707
; xiao.source-map if 2713..2756
; xiao.source-map statement 2730..2750
; xiao.source-map if 2756..2799
; xiao.source-map statement 2773..2793
; xiao.source-map return 2799..2812
; xiao.source-map for 2816..2854
; xiao.source-map statement 2839..2852
; xiao.source-map statement 2854..2880
; xiao.source-map statement 2882..2907
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [9 x i8] c"iterable\00"
@.xiao.bytes2 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes3 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes4 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes5 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes6 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes7 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes8 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes9 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes10 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes11 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes12 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes13 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes14 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes15 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes16 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes17 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes18 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes19 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes20 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes21 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes22 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes23 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes24 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes25 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes26 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes27 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes28 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes29 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes30 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes31 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes32 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes33 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes34 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes35 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes36 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes37 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes38 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes39 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes40 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes41 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes42 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes43 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes44 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes45 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes46 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes47 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes48 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes49 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes50 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes51 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes52 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes53 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes54 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes55 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes56 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes57 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes58 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes59 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes60 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes61 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes62 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes63 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes64 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes65 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes66 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes67 = private unnamed_addr constant [13 x i8] c"branch_probe\00"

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
  %slot0 = alloca %xiao.value
  %t3 = alloca %xiao.bytes
  %t8 = alloca %xiao.value, i64 1
  %t10 = alloca %xiao.value
  %t12 = alloca ptr
  %t15 = alloca %xiao.value
  %t18 = alloca %xiao.value
  %t22 = alloca %xiao.bytes
  %t23 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t27 = alloca i64
  %t31 = alloca i64
  %t34 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t39 = alloca %xiao.value
  %t43 = alloca %xiao.value, i64 1
  %t47 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t58 = alloca %xiao.value
  %t59 = alloca %xiao.value
  %t63 = alloca %xiao.value, i64 1
  %t67 = alloca %xiao.value
  %t69 = alloca %xiao.value
  %t70 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t73 = alloca %xiao.value
  %t74 = alloca %xiao.value
  %t78 = alloca %xiao.value, i64 1
  %t82 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t85 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.generated.site0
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.error.terminal
abi.ok0:
  %t6 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t7 = icmp eq i32 %t6, 1
  br i1 %t7, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  store %xiao.value zeroinitializer, ptr %t10
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t10, i64 1)
  %t9 = load %xiao.value, ptr %t10
  %t11 = getelementptr %xiao.value, ptr %t8, i64 0
  store %xiao.value %t9, ptr %t11
  store ptr null, ptr %t12
  %t13 = call i32 @xiao_runtime_array_new(ptr %t8, i64 1, ptr %t12)
  %t14 = icmp eq i32 %t13, 0
  br i1 %t14, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.error.terminal
abi.ok2:
  store %xiao.value %t9, ptr %t15
  call void @xiao_runtime_value_release_strong(ptr %t15)
  %t16 = load ptr, ptr %t12
  store %xiao.value zeroinitializer, ptr %t18
  call void @xiao_runtime_value_array_owned(ptr sret(%xiao.value) %t18, ptr %t16)
  %t17 = load %xiao.value, ptr %t18
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  store %xiao.value %t17, ptr %xiao.generated.site0
  %t19 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t20 = insertvalue %xiao.bytes zeroinitializer, ptr %t19, 0
  %t21 = insertvalue %xiao.bytes %t20, i64 8, 1
  store %xiao.bytes %t21, ptr %t22
  store %xiao.value %t17, ptr %t23
  %t24 = call i32 @xiao_runtime_dynamic_check(ptr %t22, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 2830, i64 2833)
  br label %dynamic.for.fail4
abi.ok6:
  store %xiao.value %t17, ptr %t26
  store i64 0, ptr %t27
  %t28 = call i32 @xiao_runtime_value_iter_len(ptr %t26, ptr %t27)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 2830, i64 2833)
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
  store %xiao.value %t17, ptr %t34
  store %xiao.value zeroinitializer, ptr %t35
  %t36 = call i32 @xiao_runtime_value_iter_get(ptr %t34, i64 %t32, ptr %t35)
  %t37 = icmp eq i32 %t36, 0
  br i1 %t37, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 2820, i64 2826)
  br label %dynamic.for.fail4
abi.ok14:
  %t38 = load %xiao.value, ptr %t35
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t38, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t39
  %t40 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t39)
  %t41 = icmp eq i32 %t40, 0
  br i1 %t41, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %dynamic.for.fail4
abi.ok16:
  %t42 = load %xiao.value, ptr %t39
  %t44 = getelementptr inbounds %xiao.value, ptr %t43, i64 0
  store %xiao.value %t42, ptr %t44
  %t45 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t43, i64 1, i64 127)
  %t46 = icmp eq i32 %t45, 0
  br i1 %t46, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 2839, i64 2852)
  br label %dynamic.for.fail4
abi.ok18:
  store %xiao.value %t42, ptr %t47
  call void @xiao_runtime_value_release_strong(ptr %t47)
  store %xiao.value zeroinitializer, ptr %t49
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t49)
  %t48 = load %xiao.value, ptr %t49
  store %xiao.value %t48, ptr %t50
  call void @xiao_runtime_value_release_strong(ptr %t50)
  br label %dynamic.for.advance12
dynamic.for.advance12:
  %t51 = add i64 %t32, 1
  store i64 %t51, ptr %t31
  br label %dynamic.for.cond10
dynamic.for.end13:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %dynamic.for.continue5
dynamic.for.fail4:
  %t52 = call i32 @xiao_runtime_error_class()
  %t53 = icmp eq i32 %t52, 2
  br i1 %t53, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable21
dynamic.error-cleanup.recoverable21:
  br label %dynamic.for.source-cleanup20
dynamic.for.source-cleanup20:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.terminal
dynamic.for.continue5:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t54 = call i32 @xiao_runtime_error_class()
  %t55 = icmp eq i32 %t54, 0
  br i1 %t55, label %abi.error.ok22, label %abi.error.fail23
abi.error.fail23:
  call i32 @xiao_runtime_error_attach_span(i64 2816, i64 2854)
  br label %xiao.error.terminal
abi.error.ok22:
  store %xiao.value zeroinitializer, ptr %t56
  store %xiao.value zeroinitializer, ptr %t58
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t58, i8 0)
  %t57 = load %xiao.value, ptr %t58
  store %xiao.value %t57, ptr %t56
  br label %dynamic.call.arguments.ready25
dynamic.call.arguments.fail24:
  call void @xiao_runtime_value_release_strong(ptr %t56)
  br label %xiao.error.terminal
dynamic.call.arguments.ready25:
  store %xiao.value zeroinitializer, ptr %t59
  call void @xiao.fn.ceeabc0ca053249f(ptr %t59, ptr %t56)
  call void @xiao_runtime_value_release_strong(ptr %t56)
  %t60 = call i32 @xiao_runtime_error_class()
  %t61 = icmp eq i32 %t60, 0
  br i1 %t61, label %dynamic.call.ok26, label %dynamic.call.fail27
dynamic.call.fail27:
  br label %xiao.error.terminal
dynamic.call.ok26:
  %t62 = load %xiao.value, ptr %t59
  %t64 = getelementptr inbounds %xiao.value, ptr %t63, i64 0
  store %xiao.value %t62, ptr %t64
  %t65 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t63, i64 1, i64 127)
  %t66 = icmp eq i32 %t65, 0
  br i1 %t66, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 2854, i64 2880)
  br label %xiao.error.terminal
abi.ok28:
  store %xiao.value %t62, ptr %t67
  call void @xiao_runtime_value_release_strong(ptr %t67)
  store %xiao.value zeroinitializer, ptr %t69
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t69)
  %t68 = load %xiao.value, ptr %t69
  store %xiao.value %t68, ptr %t70
  call void @xiao_runtime_value_release_strong(ptr %t70)
  store %xiao.value zeroinitializer, ptr %t71
  store %xiao.value zeroinitializer, ptr %t73
  call void @xiao_runtime_value_bool(ptr sret(%xiao.value) %t73, i8 1)
  %t72 = load %xiao.value, ptr %t73
  store %xiao.value %t72, ptr %t71
  br label %dynamic.call.arguments.ready31
dynamic.call.arguments.fail30:
  call void @xiao_runtime_value_release_strong(ptr %t71)
  br label %xiao.error.terminal
dynamic.call.arguments.ready31:
  store %xiao.value zeroinitializer, ptr %t74
  call void @xiao.fn.ceeabc0ca053249f(ptr %t74, ptr %t71)
  call void @xiao_runtime_value_release_strong(ptr %t71)
  %t75 = call i32 @xiao_runtime_error_class()
  %t76 = icmp eq i32 %t75, 0
  br i1 %t76, label %dynamic.call.ok32, label %dynamic.call.fail33
dynamic.call.fail33:
  br label %xiao.error.terminal
dynamic.call.ok32:
  %t77 = load %xiao.value, ptr %t74
  %t79 = getelementptr inbounds %xiao.value, ptr %t78, i64 0
  store %xiao.value %t77, ptr %t79
  %t80 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t78, i64 1, i64 127)
  %t81 = icmp eq i32 %t80, 0
  br i1 %t81, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 2882, i64 2907)
  br label %xiao.error.terminal
abi.ok34:
  store %xiao.value %t77, ptr %t82
  call void @xiao_runtime_value_release_strong(ptr %t82)
  store %xiao.value zeroinitializer, ptr %t84
  call void @xiao_runtime_value_none(ptr sret(%xiao.value) %t84)
  %t83 = load %xiao.value, ptr %t84
  store %xiao.value %t83, ptr %t85
  call void @xiao_runtime_value_release_strong(ptr %t85)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t86 = call i32 @xiao_runtime_error_class()
  %t87 = icmp eq i32 %t86, 0
  br i1 %t87, label %abi.ok36, label %abi.status.fail37
abi.status.fail37:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.error.terminal
abi.ok36:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t88 = call i32 @xiao_runtime_error_class()
  %t89 = icmp eq i32 %t88, 2
  br i1 %t89, label %xiao.error.report38, label %xiao.error.unmatched39
xiao.error.unmatched39:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.report38
xiao.error.report38:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t90 = call i32 @xiao_runtime_error_exit_code()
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

define void @xiao.fn.ceeabc0ca053249f(ptr %xiao.function.result, ptr %xiao.arg0) {
entry:
  %xiao.return.site0 = alloca %xiao.value
  %xiao.return.source = alloca ptr
  %xiao.return.temporary = alloca i1
  %slot1 = alloca %xiao.value
  %slot0 = alloca %xiao.value
  %t4 = alloca %xiao.value
  %t5 = alloca %xiao.value
  %t13 = alloca %xiao.value
  %t14 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t23 = alloca %xiao.bytes
  %t24 = alloca %xiao.value
  %t25 = alloca %xiao.value
  %t26 = alloca %xiao.value
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t32 = alloca %xiao.value
  %t33 = alloca %xiao.value
  %t34 = alloca %xiao.value
  %t42 = alloca %xiao.value
  %t43 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t52 = alloca %xiao.bytes
  %t53 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t55 = alloca %xiao.value
  %t59 = alloca %xiao.value
  %t60 = alloca %xiao.value
  %t61 = alloca %xiao.value
  %t62 = alloca %xiao.value
  %t63 = alloca %xiao.value
  %t71 = alloca %xiao.value
  %t72 = alloca %xiao.value
  %t77 = alloca %xiao.value
  %t81 = alloca %xiao.bytes
  %t82 = alloca %xiao.value
  %t83 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t88 = alloca %xiao.value
  %t89 = alloca %xiao.value
  %t90 = alloca %xiao.value
  %t91 = alloca %xiao.value
  %t92 = alloca %xiao.value
  %t100 = alloca %xiao.value
  %t101 = alloca %xiao.value
  %t106 = alloca %xiao.value
  %t110 = alloca %xiao.bytes
  %t111 = alloca %xiao.value
  %t112 = alloca %xiao.value
  %t113 = alloca %xiao.value
  %t117 = alloca %xiao.value
  %t118 = alloca %xiao.value
  %t119 = alloca %xiao.value
  %t120 = alloca %xiao.value
  %t121 = alloca %xiao.value
  %t129 = alloca %xiao.value
  %t130 = alloca %xiao.value
  %t135 = alloca %xiao.value
  %t139 = alloca %xiao.bytes
  %t140 = alloca %xiao.value
  %t141 = alloca %xiao.value
  %t142 = alloca %xiao.value
  %t146 = alloca %xiao.value
  %t147 = alloca %xiao.value
  %t148 = alloca %xiao.value
  %t149 = alloca %xiao.value
  %t150 = alloca %xiao.value
  %t158 = alloca %xiao.value
  %t159 = alloca %xiao.value
  %t164 = alloca %xiao.value
  %t168 = alloca %xiao.bytes
  %t169 = alloca %xiao.value
  %t170 = alloca %xiao.value
  %t171 = alloca %xiao.value
  %t175 = alloca %xiao.value
  %t176 = alloca %xiao.value
  %t177 = alloca %xiao.value
  %t178 = alloca %xiao.value
  %t179 = alloca %xiao.value
  %t187 = alloca %xiao.value
  %t188 = alloca %xiao.value
  %t193 = alloca %xiao.value
  %t197 = alloca %xiao.bytes
  %t198 = alloca %xiao.value
  %t199 = alloca %xiao.value
  %t200 = alloca %xiao.value
  %t204 = alloca %xiao.value
  %t205 = alloca %xiao.value
  %t206 = alloca %xiao.value
  %t207 = alloca %xiao.value
  %t208 = alloca %xiao.value
  %t216 = alloca %xiao.value
  %t217 = alloca %xiao.value
  %t222 = alloca %xiao.value
  %t226 = alloca %xiao.bytes
  %t227 = alloca %xiao.value
  %t228 = alloca %xiao.value
  %t229 = alloca %xiao.value
  %t233 = alloca %xiao.value
  %t234 = alloca %xiao.value
  %t235 = alloca %xiao.value
  %t236 = alloca %xiao.value
  %t237 = alloca %xiao.value
  %t245 = alloca %xiao.value
  %t246 = alloca %xiao.value
  %t251 = alloca %xiao.value
  %t255 = alloca %xiao.bytes
  %t256 = alloca %xiao.value
  %t257 = alloca %xiao.value
  %t258 = alloca %xiao.value
  %t262 = alloca %xiao.value
  %t263 = alloca %xiao.value
  %t264 = alloca %xiao.value
  %t265 = alloca %xiao.value
  %t266 = alloca %xiao.value
  %t274 = alloca %xiao.value
  %t275 = alloca %xiao.value
  %t280 = alloca %xiao.value
  %t284 = alloca %xiao.bytes
  %t285 = alloca %xiao.value
  %t286 = alloca %xiao.value
  %t287 = alloca %xiao.value
  %t291 = alloca %xiao.value
  %t292 = alloca %xiao.value
  %t293 = alloca %xiao.value
  %t294 = alloca %xiao.value
  %t295 = alloca %xiao.value
  %t303 = alloca %xiao.value
  %t304 = alloca %xiao.value
  %t309 = alloca %xiao.value
  %t313 = alloca %xiao.bytes
  %t314 = alloca %xiao.value
  %t315 = alloca %xiao.value
  %t316 = alloca %xiao.value
  %t320 = alloca %xiao.value
  %t321 = alloca %xiao.value
  %t322 = alloca %xiao.value
  %t323 = alloca %xiao.value
  %t324 = alloca %xiao.value
  %t332 = alloca %xiao.value
  %t333 = alloca %xiao.value
  %t338 = alloca %xiao.value
  %t342 = alloca %xiao.bytes
  %t343 = alloca %xiao.value
  %t344 = alloca %xiao.value
  %t345 = alloca %xiao.value
  %t349 = alloca %xiao.value
  %t350 = alloca %xiao.value
  %t351 = alloca %xiao.value
  %t352 = alloca %xiao.value
  %t353 = alloca %xiao.value
  %t361 = alloca %xiao.value
  %t362 = alloca %xiao.value
  %t367 = alloca %xiao.value
  %t371 = alloca %xiao.bytes
  %t372 = alloca %xiao.value
  %t373 = alloca %xiao.value
  %t374 = alloca %xiao.value
  %t378 = alloca %xiao.value
  %t379 = alloca %xiao.value
  %t380 = alloca %xiao.value
  %t381 = alloca %xiao.value
  %t382 = alloca %xiao.value
  %t390 = alloca %xiao.value
  %t391 = alloca %xiao.value
  %t396 = alloca %xiao.value
  %t400 = alloca %xiao.bytes
  %t401 = alloca %xiao.value
  %t402 = alloca %xiao.value
  %t403 = alloca %xiao.value
  %t407 = alloca %xiao.value
  %t408 = alloca %xiao.value
  %t409 = alloca %xiao.value
  %t410 = alloca %xiao.value
  %t411 = alloca %xiao.value
  %t419 = alloca %xiao.value
  %t420 = alloca %xiao.value
  %t425 = alloca %xiao.value
  %t429 = alloca %xiao.bytes
  %t430 = alloca %xiao.value
  %t431 = alloca %xiao.value
  %t432 = alloca %xiao.value
  %t436 = alloca %xiao.value
  %t437 = alloca %xiao.value
  %t438 = alloca %xiao.value
  %t439 = alloca %xiao.value
  %t440 = alloca %xiao.value
  %t448 = alloca %xiao.value
  %t449 = alloca %xiao.value
  %t454 = alloca %xiao.value
  %t458 = alloca %xiao.bytes
  %t459 = alloca %xiao.value
  %t460 = alloca %xiao.value
  %t461 = alloca %xiao.value
  %t465 = alloca %xiao.value
  %t466 = alloca %xiao.value
  %t467 = alloca %xiao.value
  %t468 = alloca %xiao.value
  %t469 = alloca %xiao.value
  %t477 = alloca %xiao.value
  %t478 = alloca %xiao.value
  %t483 = alloca %xiao.value
  %t487 = alloca %xiao.bytes
  %t488 = alloca %xiao.value
  %t489 = alloca %xiao.value
  %t490 = alloca %xiao.value
  %t494 = alloca %xiao.value
  %t495 = alloca %xiao.value
  %t496 = alloca %xiao.value
  %t497 = alloca %xiao.value
  %t498 = alloca %xiao.value
  %t506 = alloca %xiao.value
  %t507 = alloca %xiao.value
  %t512 = alloca %xiao.value
  %t516 = alloca %xiao.bytes
  %t517 = alloca %xiao.value
  %t518 = alloca %xiao.value
  %t519 = alloca %xiao.value
  %t523 = alloca %xiao.value
  %t524 = alloca %xiao.value
  %t525 = alloca %xiao.value
  %t526 = alloca %xiao.value
  %t527 = alloca %xiao.value
  %t535 = alloca %xiao.value
  %t536 = alloca %xiao.value
  %t541 = alloca %xiao.value
  %t545 = alloca %xiao.bytes
  %t546 = alloca %xiao.value
  %t547 = alloca %xiao.value
  %t548 = alloca %xiao.value
  %t552 = alloca %xiao.value
  %t553 = alloca %xiao.value
  %t554 = alloca %xiao.value
  %t555 = alloca %xiao.value
  %t556 = alloca %xiao.value
  %t564 = alloca %xiao.value
  %t565 = alloca %xiao.value
  %t570 = alloca %xiao.value
  %t574 = alloca %xiao.bytes
  %t575 = alloca %xiao.value
  %t576 = alloca %xiao.value
  %t577 = alloca %xiao.value
  %t581 = alloca %xiao.value
  %t582 = alloca %xiao.value
  %t583 = alloca %xiao.value
  %t584 = alloca %xiao.value
  %t585 = alloca %xiao.value
  %t593 = alloca %xiao.value
  %t594 = alloca %xiao.value
  %t599 = alloca %xiao.value
  %t603 = alloca %xiao.bytes
  %t604 = alloca %xiao.value
  %t605 = alloca %xiao.value
  %t606 = alloca %xiao.value
  %t610 = alloca %xiao.value
  %t611 = alloca %xiao.value
  %t612 = alloca %xiao.value
  %t613 = alloca %xiao.value
  %t614 = alloca %xiao.value
  %t622 = alloca %xiao.value
  %t623 = alloca %xiao.value
  %t628 = alloca %xiao.value
  %t632 = alloca %xiao.bytes
  %t633 = alloca %xiao.value
  %t634 = alloca %xiao.value
  %t635 = alloca %xiao.value
  %t639 = alloca %xiao.value
  %t640 = alloca %xiao.value
  %t641 = alloca %xiao.value
  %t642 = alloca %xiao.value
  %t643 = alloca %xiao.value
  %t651 = alloca %xiao.value
  %t652 = alloca %xiao.value
  %t657 = alloca %xiao.value
  %t661 = alloca %xiao.bytes
  %t662 = alloca %xiao.value
  %t663 = alloca %xiao.value
  %t664 = alloca %xiao.value
  %t668 = alloca %xiao.value
  %t669 = alloca %xiao.value
  %t670 = alloca %xiao.value
  %t671 = alloca %xiao.value
  %t672 = alloca %xiao.value
  %t680 = alloca %xiao.value
  %t681 = alloca %xiao.value
  %t686 = alloca %xiao.value
  %t690 = alloca %xiao.bytes
  %t691 = alloca %xiao.value
  %t692 = alloca %xiao.value
  %t693 = alloca %xiao.value
  %t697 = alloca %xiao.value
  %t698 = alloca %xiao.value
  %t699 = alloca %xiao.value
  %t700 = alloca %xiao.value
  %t701 = alloca %xiao.value
  %t709 = alloca %xiao.value
  %t710 = alloca %xiao.value
  %t715 = alloca %xiao.value
  %t719 = alloca %xiao.bytes
  %t720 = alloca %xiao.value
  %t721 = alloca %xiao.value
  %t722 = alloca %xiao.value
  %t726 = alloca %xiao.value
  %t727 = alloca %xiao.value
  %t728 = alloca %xiao.value
  %t729 = alloca %xiao.value
  %t730 = alloca %xiao.value
  %t738 = alloca %xiao.value
  %t739 = alloca %xiao.value
  %t744 = alloca %xiao.value
  %t748 = alloca %xiao.bytes
  %t749 = alloca %xiao.value
  %t750 = alloca %xiao.value
  %t751 = alloca %xiao.value
  %t755 = alloca %xiao.value
  %t756 = alloca %xiao.value
  %t757 = alloca %xiao.value
  %t758 = alloca %xiao.value
  %t759 = alloca %xiao.value
  %t767 = alloca %xiao.value
  %t768 = alloca %xiao.value
  %t773 = alloca %xiao.value
  %t777 = alloca %xiao.bytes
  %t778 = alloca %xiao.value
  %t779 = alloca %xiao.value
  %t780 = alloca %xiao.value
  %t784 = alloca %xiao.value
  %t785 = alloca %xiao.value
  %t786 = alloca %xiao.value
  %t787 = alloca %xiao.value
  %t788 = alloca %xiao.value
  %t796 = alloca %xiao.value
  %t797 = alloca %xiao.value
  %t802 = alloca %xiao.value
  %t806 = alloca %xiao.bytes
  %t807 = alloca %xiao.value
  %t808 = alloca %xiao.value
  %t809 = alloca %xiao.value
  %t813 = alloca %xiao.value
  %t814 = alloca %xiao.value
  %t815 = alloca %xiao.value
  %t816 = alloca %xiao.value
  %t817 = alloca %xiao.value
  %t825 = alloca %xiao.value
  %t826 = alloca %xiao.value
  %t831 = alloca %xiao.value
  %t835 = alloca %xiao.bytes
  %t836 = alloca %xiao.value
  %t837 = alloca %xiao.value
  %t838 = alloca %xiao.value
  %t842 = alloca %xiao.value
  %t843 = alloca %xiao.value
  %t844 = alloca %xiao.value
  %t845 = alloca %xiao.value
  %t846 = alloca %xiao.value
  %t854 = alloca %xiao.value
  %t855 = alloca %xiao.value
  %t860 = alloca %xiao.value
  %t864 = alloca %xiao.bytes
  %t865 = alloca %xiao.value
  %t866 = alloca %xiao.value
  %t867 = alloca %xiao.value
  %t871 = alloca %xiao.value
  %t872 = alloca %xiao.value
  %t873 = alloca %xiao.value
  %t874 = alloca %xiao.value
  %t875 = alloca %xiao.value
  %t883 = alloca %xiao.value
  %t884 = alloca %xiao.value
  %t889 = alloca %xiao.value
  %t893 = alloca %xiao.bytes
  %t894 = alloca %xiao.value
  %t895 = alloca %xiao.value
  %t896 = alloca %xiao.value
  %t900 = alloca %xiao.value
  %t901 = alloca %xiao.value
  %t902 = alloca %xiao.value
  %t903 = alloca %xiao.value
  %t904 = alloca %xiao.value
  %t912 = alloca %xiao.value
  %t913 = alloca %xiao.value
  %t918 = alloca %xiao.value
  %t922 = alloca %xiao.bytes
  %t923 = alloca %xiao.value
  %t924 = alloca %xiao.value
  %t925 = alloca %xiao.value
  %t929 = alloca %xiao.value
  %t930 = alloca %xiao.value
  %t931 = alloca %xiao.value
  %t932 = alloca %xiao.value
  %t933 = alloca %xiao.value
  %t941 = alloca %xiao.value
  %t942 = alloca %xiao.value
  %t947 = alloca %xiao.value
  %t951 = alloca %xiao.bytes
  %t952 = alloca %xiao.value
  %t953 = alloca %xiao.value
  %t954 = alloca %xiao.value
  %t958 = alloca %xiao.value
  %t959 = alloca %xiao.value
  %t960 = alloca %xiao.value
  %t961 = alloca %xiao.value
  %t962 = alloca %xiao.value
  %t970 = alloca %xiao.value
  %t971 = alloca %xiao.value
  %t976 = alloca %xiao.value
  %t980 = alloca %xiao.bytes
  %t981 = alloca %xiao.value
  %t982 = alloca %xiao.value
  %t983 = alloca %xiao.value
  %t987 = alloca %xiao.value
  %t988 = alloca %xiao.value
  %t989 = alloca %xiao.value
  %t990 = alloca %xiao.value
  %t991 = alloca %xiao.value
  %t999 = alloca %xiao.value
  %t1000 = alloca %xiao.value
  %t1005 = alloca %xiao.value
  %t1009 = alloca %xiao.bytes
  %t1010 = alloca %xiao.value
  %t1011 = alloca %xiao.value
  %t1012 = alloca %xiao.value
  %t1016 = alloca %xiao.value
  %t1017 = alloca %xiao.value
  %t1018 = alloca %xiao.value
  %t1019 = alloca %xiao.value
  %t1020 = alloca %xiao.value
  %t1028 = alloca %xiao.value
  %t1029 = alloca %xiao.value
  %t1034 = alloca %xiao.value
  %t1038 = alloca %xiao.bytes
  %t1039 = alloca %xiao.value
  %t1040 = alloca %xiao.value
  %t1041 = alloca %xiao.value
  %t1045 = alloca %xiao.value
  %t1046 = alloca %xiao.value
  %t1047 = alloca %xiao.value
  %t1048 = alloca %xiao.value
  %t1049 = alloca %xiao.value
  %t1057 = alloca %xiao.value
  %t1058 = alloca %xiao.value
  %t1063 = alloca %xiao.value
  %t1067 = alloca %xiao.bytes
  %t1068 = alloca %xiao.value
  %t1069 = alloca %xiao.value
  %t1070 = alloca %xiao.value
  %t1074 = alloca %xiao.value
  %t1075 = alloca %xiao.value
  %t1076 = alloca %xiao.value
  %t1077 = alloca %xiao.value
  %t1078 = alloca %xiao.value
  %t1086 = alloca %xiao.value
  %t1087 = alloca %xiao.value
  %t1092 = alloca %xiao.value
  %t1096 = alloca %xiao.bytes
  %t1097 = alloca %xiao.value
  %t1098 = alloca %xiao.value
  %t1099 = alloca %xiao.value
  %t1103 = alloca %xiao.value
  %t1104 = alloca %xiao.value
  %t1105 = alloca %xiao.value
  %t1106 = alloca %xiao.value
  %t1107 = alloca %xiao.value
  %t1115 = alloca %xiao.value
  %t1116 = alloca %xiao.value
  %t1121 = alloca %xiao.value
  %t1125 = alloca %xiao.bytes
  %t1126 = alloca %xiao.value
  %t1127 = alloca %xiao.value
  %t1128 = alloca %xiao.value
  %t1132 = alloca %xiao.value
  %t1133 = alloca %xiao.value
  %t1134 = alloca %xiao.value
  %t1135 = alloca %xiao.value
  %t1136 = alloca %xiao.value
  %t1144 = alloca %xiao.value
  %t1145 = alloca %xiao.value
  %t1150 = alloca %xiao.value
  %t1154 = alloca %xiao.bytes
  %t1155 = alloca %xiao.value
  %t1156 = alloca %xiao.value
  %t1157 = alloca %xiao.value
  %t1161 = alloca %xiao.value
  %t1162 = alloca %xiao.value
  %t1163 = alloca %xiao.value
  %t1164 = alloca %xiao.value
  %t1165 = alloca %xiao.value
  %t1173 = alloca %xiao.value
  %t1174 = alloca %xiao.value
  %t1179 = alloca %xiao.value
  %t1183 = alloca %xiao.bytes
  %t1184 = alloca %xiao.value
  %t1185 = alloca %xiao.value
  %t1186 = alloca %xiao.value
  %t1190 = alloca %xiao.value
  %t1191 = alloca %xiao.value
  %t1192 = alloca %xiao.value
  %t1193 = alloca %xiao.value
  %t1194 = alloca %xiao.value
  %t1202 = alloca %xiao.value
  %t1203 = alloca %xiao.value
  %t1208 = alloca %xiao.value
  %t1212 = alloca %xiao.bytes
  %t1213 = alloca %xiao.value
  %t1214 = alloca %xiao.value
  %t1215 = alloca %xiao.value
  %t1219 = alloca %xiao.value
  %t1220 = alloca %xiao.value
  %t1221 = alloca %xiao.value
  %t1222 = alloca %xiao.value
  %t1223 = alloca %xiao.value
  %t1231 = alloca %xiao.value
  %t1232 = alloca %xiao.value
  %t1237 = alloca %xiao.value
  %t1241 = alloca %xiao.bytes
  %t1242 = alloca %xiao.value
  %t1243 = alloca %xiao.value
  %t1244 = alloca %xiao.value
  %t1248 = alloca %xiao.value
  %t1249 = alloca %xiao.value
  %t1250 = alloca %xiao.value
  %t1251 = alloca %xiao.value
  %t1252 = alloca %xiao.value
  %t1260 = alloca %xiao.value
  %t1261 = alloca %xiao.value
  %t1266 = alloca %xiao.value
  %t1270 = alloca %xiao.bytes
  %t1271 = alloca %xiao.value
  %t1272 = alloca %xiao.value
  %t1273 = alloca %xiao.value
  %t1277 = alloca %xiao.value
  %t1278 = alloca %xiao.value
  %t1279 = alloca %xiao.value
  %t1280 = alloca %xiao.value
  %t1281 = alloca %xiao.value
  %t1289 = alloca %xiao.value
  %t1290 = alloca %xiao.value
  %t1295 = alloca %xiao.value
  %t1299 = alloca %xiao.bytes
  %t1300 = alloca %xiao.value
  %t1301 = alloca %xiao.value
  %t1302 = alloca %xiao.value
  %t1306 = alloca %xiao.value
  %t1307 = alloca %xiao.value
  %t1308 = alloca %xiao.value
  %t1309 = alloca %xiao.value
  %t1310 = alloca %xiao.value
  %t1318 = alloca %xiao.value
  %t1319 = alloca %xiao.value
  %t1324 = alloca %xiao.value
  %t1328 = alloca %xiao.bytes
  %t1329 = alloca %xiao.value
  %t1330 = alloca %xiao.value
  %t1331 = alloca %xiao.value
  %t1335 = alloca %xiao.value
  %t1336 = alloca %xiao.value
  %t1337 = alloca %xiao.value
  %t1338 = alloca %xiao.value
  %t1339 = alloca %xiao.value
  %t1347 = alloca %xiao.value
  %t1348 = alloca %xiao.value
  %t1353 = alloca %xiao.value
  %t1357 = alloca %xiao.bytes
  %t1358 = alloca %xiao.value
  %t1359 = alloca %xiao.value
  %t1360 = alloca %xiao.value
  %t1364 = alloca %xiao.value
  %t1365 = alloca %xiao.value
  %t1366 = alloca %xiao.value
  %t1367 = alloca %xiao.value
  %t1368 = alloca %xiao.value
  %t1376 = alloca %xiao.value
  %t1377 = alloca %xiao.value
  %t1382 = alloca %xiao.value
  %t1386 = alloca %xiao.bytes
  %t1387 = alloca %xiao.value
  %t1388 = alloca %xiao.value
  %t1389 = alloca %xiao.value
  %t1393 = alloca %xiao.value
  %t1394 = alloca %xiao.value
  %t1395 = alloca %xiao.value
  %t1396 = alloca %xiao.value
  %t1397 = alloca %xiao.value
  %t1405 = alloca %xiao.value
  %t1406 = alloca %xiao.value
  %t1411 = alloca %xiao.value
  %t1415 = alloca %xiao.bytes
  %t1416 = alloca %xiao.value
  %t1417 = alloca %xiao.value
  %t1418 = alloca %xiao.value
  %t1422 = alloca %xiao.value
  %t1423 = alloca %xiao.value
  %t1424 = alloca %xiao.value
  %t1425 = alloca %xiao.value
  %t1426 = alloca %xiao.value
  %t1434 = alloca %xiao.value
  %t1435 = alloca %xiao.value
  %t1440 = alloca %xiao.value
  %t1444 = alloca %xiao.bytes
  %t1445 = alloca %xiao.value
  %t1446 = alloca %xiao.value
  %t1447 = alloca %xiao.value
  %t1451 = alloca %xiao.value
  %t1452 = alloca %xiao.value
  %t1453 = alloca %xiao.value
  %t1454 = alloca %xiao.value
  %t1455 = alloca %xiao.value
  %t1463 = alloca %xiao.value
  %t1464 = alloca %xiao.value
  %t1469 = alloca %xiao.value
  %t1473 = alloca %xiao.bytes
  %t1474 = alloca %xiao.value
  %t1475 = alloca %xiao.value
  %t1476 = alloca %xiao.value
  %t1480 = alloca %xiao.value
  %t1481 = alloca %xiao.value
  %t1482 = alloca %xiao.value
  %t1483 = alloca %xiao.value
  %t1484 = alloca %xiao.value
  %t1492 = alloca %xiao.value
  %t1493 = alloca %xiao.value
  %t1498 = alloca %xiao.value
  %t1502 = alloca %xiao.bytes
  %t1503 = alloca %xiao.value
  %t1504 = alloca %xiao.value
  %t1505 = alloca %xiao.value
  %t1509 = alloca %xiao.value
  %t1510 = alloca %xiao.value
  %t1511 = alloca %xiao.value
  %t1512 = alloca %xiao.value
  %t1513 = alloca %xiao.value
  %t1521 = alloca %xiao.value
  %t1522 = alloca %xiao.value
  %t1527 = alloca %xiao.value
  %t1531 = alloca %xiao.bytes
  %t1532 = alloca %xiao.value
  %t1533 = alloca %xiao.value
  %t1534 = alloca %xiao.value
  %t1538 = alloca %xiao.value
  %t1539 = alloca %xiao.value
  %t1540 = alloca %xiao.value
  %t1541 = alloca %xiao.value
  %t1542 = alloca %xiao.value
  %t1550 = alloca %xiao.value
  %t1551 = alloca %xiao.value
  %t1556 = alloca %xiao.value
  %t1560 = alloca %xiao.bytes
  %t1561 = alloca %xiao.value
  %t1562 = alloca %xiao.value
  %t1563 = alloca %xiao.value
  %t1567 = alloca %xiao.value
  %t1568 = alloca %xiao.value
  %t1569 = alloca %xiao.value
  %t1570 = alloca %xiao.value
  %t1571 = alloca %xiao.value
  %t1579 = alloca %xiao.value
  %t1580 = alloca %xiao.value
  %t1585 = alloca %xiao.value
  %t1589 = alloca %xiao.bytes
  %t1590 = alloca %xiao.value
  %t1591 = alloca %xiao.value
  %t1592 = alloca %xiao.value
  %t1596 = alloca %xiao.value
  %t1597 = alloca %xiao.value
  %t1598 = alloca %xiao.value
  %t1599 = alloca %xiao.value
  %t1600 = alloca %xiao.value
  %t1608 = alloca %xiao.value
  %t1609 = alloca %xiao.value
  %t1614 = alloca %xiao.value
  %t1618 = alloca %xiao.bytes
  %t1619 = alloca %xiao.value
  %t1620 = alloca %xiao.value
  %t1621 = alloca %xiao.value
  %t1625 = alloca %xiao.value
  %t1626 = alloca %xiao.value
  %t1627 = alloca %xiao.value
  %t1628 = alloca %xiao.value
  %t1629 = alloca %xiao.value
  %t1637 = alloca %xiao.value
  %t1638 = alloca %xiao.value
  %t1643 = alloca %xiao.value
  %t1647 = alloca %xiao.bytes
  %t1648 = alloca %xiao.value
  %t1649 = alloca %xiao.value
  %t1650 = alloca %xiao.value
  %t1654 = alloca %xiao.value
  %t1655 = alloca %xiao.value
  %t1656 = alloca %xiao.value
  %t1657 = alloca %xiao.value
  %t1658 = alloca %xiao.value
  %t1666 = alloca %xiao.value
  %t1667 = alloca %xiao.value
  %t1672 = alloca %xiao.value
  %t1676 = alloca %xiao.bytes
  %t1677 = alloca %xiao.value
  %t1678 = alloca %xiao.value
  %t1679 = alloca %xiao.value
  %t1683 = alloca %xiao.value
  %t1684 = alloca %xiao.value
  %t1685 = alloca %xiao.value
  %t1686 = alloca %xiao.value
  %t1687 = alloca %xiao.value
  %t1695 = alloca %xiao.value
  %t1696 = alloca %xiao.value
  %t1701 = alloca %xiao.value
  %t1705 = alloca %xiao.bytes
  %t1706 = alloca %xiao.value
  %t1707 = alloca %xiao.value
  %t1708 = alloca %xiao.value
  %t1712 = alloca %xiao.value
  %t1713 = alloca %xiao.value
  %t1714 = alloca %xiao.value
  %t1715 = alloca %xiao.value
  %t1716 = alloca %xiao.value
  %t1724 = alloca %xiao.value
  %t1725 = alloca %xiao.value
  %t1730 = alloca %xiao.value
  %t1734 = alloca %xiao.bytes
  %t1735 = alloca %xiao.value
  %t1736 = alloca %xiao.value
  %t1737 = alloca %xiao.value
  %t1741 = alloca %xiao.value
  %t1742 = alloca %xiao.value
  %t1743 = alloca %xiao.value
  %t1744 = alloca %xiao.value
  %t1745 = alloca %xiao.value
  %t1753 = alloca %xiao.value
  %t1754 = alloca %xiao.value
  %t1759 = alloca %xiao.value
  %t1763 = alloca %xiao.bytes
  %t1764 = alloca %xiao.value
  %t1765 = alloca %xiao.value
  %t1766 = alloca %xiao.value
  %t1770 = alloca %xiao.value
  %t1771 = alloca %xiao.value
  %t1772 = alloca %xiao.value
  %t1773 = alloca %xiao.value
  %t1774 = alloca %xiao.value
  %t1782 = alloca %xiao.value
  %t1783 = alloca %xiao.value
  %t1788 = alloca %xiao.value
  %t1792 = alloca %xiao.bytes
  %t1793 = alloca %xiao.value
  %t1794 = alloca %xiao.value
  %t1795 = alloca %xiao.value
  %t1799 = alloca %xiao.value
  %t1800 = alloca %xiao.value
  %t1801 = alloca %xiao.value
  %t1802 = alloca %xiao.value
  %t1803 = alloca %xiao.value
  %t1811 = alloca %xiao.value
  %t1812 = alloca %xiao.value
  %t1817 = alloca %xiao.value
  %t1821 = alloca %xiao.bytes
  %t1822 = alloca %xiao.value
  %t1823 = alloca %xiao.value
  %t1824 = alloca %xiao.value
  %t1828 = alloca %xiao.value
  %t1829 = alloca %xiao.value
  %t1830 = alloca %xiao.value
  %t1831 = alloca %xiao.value
  %t1832 = alloca %xiao.value
  %t1840 = alloca %xiao.value
  %t1841 = alloca %xiao.value
  %t1846 = alloca %xiao.value
  %t1850 = alloca %xiao.bytes
  %t1851 = alloca %xiao.value
  %t1852 = alloca %xiao.value
  %t1853 = alloca %xiao.value
  %t1857 = alloca %xiao.value
  %t1858 = alloca %xiao.value
  %t1859 = alloca %xiao.value
  %t1860 = alloca %xiao.value
  %t1861 = alloca %xiao.value
  %t1880 = alloca %xiao.bytes
  %t1884 = alloca %xiao.bytes
  store %xiao.value zeroinitializer, ptr %xiao.return.site0
  store ptr null, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  store %xiao.value zeroinitializer, ptr %slot1
  store %xiao.value zeroinitializer, ptr %slot0
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr %slot1)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %abi.ok0, label %abi.status.fail1
abi.status.fail1:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok0:
  %t2 = load %xiao.value, ptr %slot1
  store %xiao.value zeroinitializer, ptr %t4
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t4, i64 0)
  %t3 = load %xiao.value, ptr %t4
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t3, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t5
  %t6 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t5)
  %t7 = icmp eq i32 %t6, 0
  br i1 %t7, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok2:
  %t8 = load %xiao.value, ptr %t5
  %t9 = extractvalue %xiao.value %t8, 0
  %t10 = icmp eq i32 %t9, 1
  br i1 %t10, label %dynamic.bool.ok4, label %xiao.fn.error
dynamic.bool.ok4:
  %t11 = extractvalue %xiao.value %t8, 1
  %t12 = trunc i64 %t11 to i1
  store %xiao.value %t8, ptr %t13
  call void @xiao_runtime_value_release_strong(ptr %t13)
  br i1 %t12, label %dynamic.if.then5, label %dynamic.if.next6
dynamic.if.then5:
  store %xiao.value zeroinitializer, ptr %t14
  %t15 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t14)
  %t16 = icmp eq i32 %t15, 0
  br i1 %t16, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok8:
  %t17 = load %xiao.value, ptr %t14
  store %xiao.value zeroinitializer, ptr %t19
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t19, i64 1)
  %t18 = load %xiao.value, ptr %t19
  %t20 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t21 = insertvalue %xiao.bytes zeroinitializer, ptr %t20, 0
  %t22 = insertvalue %xiao.bytes %t21, i64 3, 1
  store %xiao.bytes %t22, ptr %t23
  store %xiao.value %t17, ptr %t24
  store %xiao.value %t18, ptr %t25
  store %xiao.value zeroinitializer, ptr %t26
  %t27 = call i32 @xiao_runtime_value_binary(ptr %t23, ptr %t24, ptr %t25, ptr %t26)
  %t28 = icmp eq i32 %t27, 0
  br i1 %t28, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 82, i64 92)
  br label %dynamic.binary.fail11
abi.ok13:
  %t29 = load %xiao.value, ptr %t26
  store %xiao.value %t17, ptr %t30
  call void @xiao_runtime_value_release_strong(ptr %t30)
  store %xiao.value %t18, ptr %t31
  call void @xiao_runtime_value_release_strong(ptr %t31)
  br label %dynamic.binary.continue12
dynamic.binary.fail11:
  store %xiao.value %t18, ptr %t32
  call void @xiao_runtime_value_release_strong(ptr %t32)
  br label %dynamic.binary.left.fail10
dynamic.binary.left.fail10:
  store %xiao.value %t17, ptr %t33
  call void @xiao_runtime_value_release_strong(ptr %t33)
  br label %xiao.fn.error
dynamic.binary.continue12:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t29, ptr %slot0
  br label %dynamic.if.merge7
dynamic.if.next6:
  br label %dynamic.if.merge7
dynamic.if.merge7:
  store %xiao.value zeroinitializer, ptr %t34
  %t35 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t34)
  %t36 = icmp eq i32 %t35, 0
  br i1 %t36, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok15:
  %t37 = load %xiao.value, ptr %t34
  %t38 = extractvalue %xiao.value %t37, 0
  %t39 = icmp eq i32 %t38, 1
  br i1 %t39, label %dynamic.bool.ok17, label %xiao.fn.error
dynamic.bool.ok17:
  %t40 = extractvalue %xiao.value %t37, 1
  %t41 = trunc i64 %t40 to i1
  store %xiao.value %t37, ptr %t42
  call void @xiao_runtime_value_release_strong(ptr %t42)
  br i1 %t41, label %dynamic.if.then18, label %dynamic.if.next19
dynamic.if.then18:
  store %xiao.value zeroinitializer, ptr %t43
  %t44 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t43)
  %t45 = icmp eq i32 %t44, 0
  br i1 %t45, label %abi.ok21, label %abi.status.fail22
abi.status.fail22:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok21:
  %t46 = load %xiao.value, ptr %t43
  store %xiao.value zeroinitializer, ptr %t48
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t48, i64 2)
  %t47 = load %xiao.value, ptr %t48
  %t49 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t50 = insertvalue %xiao.bytes zeroinitializer, ptr %t49, 0
  %t51 = insertvalue %xiao.bytes %t50, i64 3, 1
  store %xiao.bytes %t51, ptr %t52
  store %xiao.value %t46, ptr %t53
  store %xiao.value %t47, ptr %t54
  store %xiao.value zeroinitializer, ptr %t55
  %t56 = call i32 @xiao_runtime_value_binary(ptr %t52, ptr %t53, ptr %t54, ptr %t55)
  %t57 = icmp eq i32 %t56, 0
  br i1 %t57, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 124, i64 134)
  br label %dynamic.binary.fail24
abi.ok26:
  %t58 = load %xiao.value, ptr %t55
  store %xiao.value %t46, ptr %t59
  call void @xiao_runtime_value_release_strong(ptr %t59)
  store %xiao.value %t47, ptr %t60
  call void @xiao_runtime_value_release_strong(ptr %t60)
  br label %dynamic.binary.continue25
dynamic.binary.fail24:
  store %xiao.value %t47, ptr %t61
  call void @xiao_runtime_value_release_strong(ptr %t61)
  br label %dynamic.binary.left.fail23
dynamic.binary.left.fail23:
  store %xiao.value %t46, ptr %t62
  call void @xiao_runtime_value_release_strong(ptr %t62)
  br label %xiao.fn.error
dynamic.binary.continue25:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t58, ptr %slot0
  br label %dynamic.if.merge20
dynamic.if.next19:
  br label %dynamic.if.merge20
dynamic.if.merge20:
  store %xiao.value zeroinitializer, ptr %t63
  %t64 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t63)
  %t65 = icmp eq i32 %t64, 0
  br i1 %t65, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok28:
  %t66 = load %xiao.value, ptr %t63
  %t67 = extractvalue %xiao.value %t66, 0
  %t68 = icmp eq i32 %t67, 1
  br i1 %t68, label %dynamic.bool.ok30, label %xiao.fn.error
dynamic.bool.ok30:
  %t69 = extractvalue %xiao.value %t66, 1
  %t70 = trunc i64 %t69 to i1
  store %xiao.value %t66, ptr %t71
  call void @xiao_runtime_value_release_strong(ptr %t71)
  br i1 %t70, label %dynamic.if.then31, label %dynamic.if.next32
dynamic.if.then31:
  store %xiao.value zeroinitializer, ptr %t72
  %t73 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t72)
  %t74 = icmp eq i32 %t73, 0
  br i1 %t74, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok34:
  %t75 = load %xiao.value, ptr %t72
  store %xiao.value zeroinitializer, ptr %t77
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t77, i64 3)
  %t76 = load %xiao.value, ptr %t77
  %t78 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t79 = insertvalue %xiao.bytes zeroinitializer, ptr %t78, 0
  %t80 = insertvalue %xiao.bytes %t79, i64 3, 1
  store %xiao.bytes %t80, ptr %t81
  store %xiao.value %t75, ptr %t82
  store %xiao.value %t76, ptr %t83
  store %xiao.value zeroinitializer, ptr %t84
  %t85 = call i32 @xiao_runtime_value_binary(ptr %t81, ptr %t82, ptr %t83, ptr %t84)
  %t86 = icmp eq i32 %t85, 0
  br i1 %t86, label %abi.ok39, label %abi.status.fail40
abi.status.fail40:
  call i32 @xiao_runtime_error_attach_span(i64 166, i64 176)
  br label %dynamic.binary.fail37
abi.ok39:
  %t87 = load %xiao.value, ptr %t84
  store %xiao.value %t75, ptr %t88
  call void @xiao_runtime_value_release_strong(ptr %t88)
  store %xiao.value %t76, ptr %t89
  call void @xiao_runtime_value_release_strong(ptr %t89)
  br label %dynamic.binary.continue38
dynamic.binary.fail37:
  store %xiao.value %t76, ptr %t90
  call void @xiao_runtime_value_release_strong(ptr %t90)
  br label %dynamic.binary.left.fail36
dynamic.binary.left.fail36:
  store %xiao.value %t75, ptr %t91
  call void @xiao_runtime_value_release_strong(ptr %t91)
  br label %xiao.fn.error
dynamic.binary.continue38:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t87, ptr %slot0
  br label %dynamic.if.merge33
dynamic.if.next32:
  br label %dynamic.if.merge33
dynamic.if.merge33:
  store %xiao.value zeroinitializer, ptr %t92
  %t93 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t92)
  %t94 = icmp eq i32 %t93, 0
  br i1 %t94, label %abi.ok41, label %abi.status.fail42
abi.status.fail42:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok41:
  %t95 = load %xiao.value, ptr %t92
  %t96 = extractvalue %xiao.value %t95, 0
  %t97 = icmp eq i32 %t96, 1
  br i1 %t97, label %dynamic.bool.ok43, label %xiao.fn.error
dynamic.bool.ok43:
  %t98 = extractvalue %xiao.value %t95, 1
  %t99 = trunc i64 %t98 to i1
  store %xiao.value %t95, ptr %t100
  call void @xiao_runtime_value_release_strong(ptr %t100)
  br i1 %t99, label %dynamic.if.then44, label %dynamic.if.next45
dynamic.if.then44:
  store %xiao.value zeroinitializer, ptr %t101
  %t102 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t101)
  %t103 = icmp eq i32 %t102, 0
  br i1 %t103, label %abi.ok47, label %abi.status.fail48
abi.status.fail48:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok47:
  %t104 = load %xiao.value, ptr %t101
  store %xiao.value zeroinitializer, ptr %t106
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t106, i64 4)
  %t105 = load %xiao.value, ptr %t106
  %t107 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t108 = insertvalue %xiao.bytes zeroinitializer, ptr %t107, 0
  %t109 = insertvalue %xiao.bytes %t108, i64 3, 1
  store %xiao.bytes %t109, ptr %t110
  store %xiao.value %t104, ptr %t111
  store %xiao.value %t105, ptr %t112
  store %xiao.value zeroinitializer, ptr %t113
  %t114 = call i32 @xiao_runtime_value_binary(ptr %t110, ptr %t111, ptr %t112, ptr %t113)
  %t115 = icmp eq i32 %t114, 0
  br i1 %t115, label %abi.ok52, label %abi.status.fail53
abi.status.fail53:
  call i32 @xiao_runtime_error_attach_span(i64 208, i64 218)
  br label %dynamic.binary.fail50
abi.ok52:
  %t116 = load %xiao.value, ptr %t113
  store %xiao.value %t104, ptr %t117
  call void @xiao_runtime_value_release_strong(ptr %t117)
  store %xiao.value %t105, ptr %t118
  call void @xiao_runtime_value_release_strong(ptr %t118)
  br label %dynamic.binary.continue51
dynamic.binary.fail50:
  store %xiao.value %t105, ptr %t119
  call void @xiao_runtime_value_release_strong(ptr %t119)
  br label %dynamic.binary.left.fail49
dynamic.binary.left.fail49:
  store %xiao.value %t104, ptr %t120
  call void @xiao_runtime_value_release_strong(ptr %t120)
  br label %xiao.fn.error
dynamic.binary.continue51:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t116, ptr %slot0
  br label %dynamic.if.merge46
dynamic.if.next45:
  br label %dynamic.if.merge46
dynamic.if.merge46:
  store %xiao.value zeroinitializer, ptr %t121
  %t122 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t121)
  %t123 = icmp eq i32 %t122, 0
  br i1 %t123, label %abi.ok54, label %abi.status.fail55
abi.status.fail55:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok54:
  %t124 = load %xiao.value, ptr %t121
  %t125 = extractvalue %xiao.value %t124, 0
  %t126 = icmp eq i32 %t125, 1
  br i1 %t126, label %dynamic.bool.ok56, label %xiao.fn.error
dynamic.bool.ok56:
  %t127 = extractvalue %xiao.value %t124, 1
  %t128 = trunc i64 %t127 to i1
  store %xiao.value %t124, ptr %t129
  call void @xiao_runtime_value_release_strong(ptr %t129)
  br i1 %t128, label %dynamic.if.then57, label %dynamic.if.next58
dynamic.if.then57:
  store %xiao.value zeroinitializer, ptr %t130
  %t131 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t130)
  %t132 = icmp eq i32 %t131, 0
  br i1 %t132, label %abi.ok60, label %abi.status.fail61
abi.status.fail61:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok60:
  %t133 = load %xiao.value, ptr %t130
  store %xiao.value zeroinitializer, ptr %t135
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t135, i64 5)
  %t134 = load %xiao.value, ptr %t135
  %t136 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t137 = insertvalue %xiao.bytes zeroinitializer, ptr %t136, 0
  %t138 = insertvalue %xiao.bytes %t137, i64 3, 1
  store %xiao.bytes %t138, ptr %t139
  store %xiao.value %t133, ptr %t140
  store %xiao.value %t134, ptr %t141
  store %xiao.value zeroinitializer, ptr %t142
  %t143 = call i32 @xiao_runtime_value_binary(ptr %t139, ptr %t140, ptr %t141, ptr %t142)
  %t144 = icmp eq i32 %t143, 0
  br i1 %t144, label %abi.ok65, label %abi.status.fail66
abi.status.fail66:
  call i32 @xiao_runtime_error_attach_span(i64 250, i64 260)
  br label %dynamic.binary.fail63
abi.ok65:
  %t145 = load %xiao.value, ptr %t142
  store %xiao.value %t133, ptr %t146
  call void @xiao_runtime_value_release_strong(ptr %t146)
  store %xiao.value %t134, ptr %t147
  call void @xiao_runtime_value_release_strong(ptr %t147)
  br label %dynamic.binary.continue64
dynamic.binary.fail63:
  store %xiao.value %t134, ptr %t148
  call void @xiao_runtime_value_release_strong(ptr %t148)
  br label %dynamic.binary.left.fail62
dynamic.binary.left.fail62:
  store %xiao.value %t133, ptr %t149
  call void @xiao_runtime_value_release_strong(ptr %t149)
  br label %xiao.fn.error
dynamic.binary.continue64:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t145, ptr %slot0
  br label %dynamic.if.merge59
dynamic.if.next58:
  br label %dynamic.if.merge59
dynamic.if.merge59:
  store %xiao.value zeroinitializer, ptr %t150
  %t151 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t150)
  %t152 = icmp eq i32 %t151, 0
  br i1 %t152, label %abi.ok67, label %abi.status.fail68
abi.status.fail68:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok67:
  %t153 = load %xiao.value, ptr %t150
  %t154 = extractvalue %xiao.value %t153, 0
  %t155 = icmp eq i32 %t154, 1
  br i1 %t155, label %dynamic.bool.ok69, label %xiao.fn.error
dynamic.bool.ok69:
  %t156 = extractvalue %xiao.value %t153, 1
  %t157 = trunc i64 %t156 to i1
  store %xiao.value %t153, ptr %t158
  call void @xiao_runtime_value_release_strong(ptr %t158)
  br i1 %t157, label %dynamic.if.then70, label %dynamic.if.next71
dynamic.if.then70:
  store %xiao.value zeroinitializer, ptr %t159
  %t160 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t159)
  %t161 = icmp eq i32 %t160, 0
  br i1 %t161, label %abi.ok73, label %abi.status.fail74
abi.status.fail74:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok73:
  %t162 = load %xiao.value, ptr %t159
  store %xiao.value zeroinitializer, ptr %t164
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t164, i64 6)
  %t163 = load %xiao.value, ptr %t164
  %t165 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t166 = insertvalue %xiao.bytes zeroinitializer, ptr %t165, 0
  %t167 = insertvalue %xiao.bytes %t166, i64 3, 1
  store %xiao.bytes %t167, ptr %t168
  store %xiao.value %t162, ptr %t169
  store %xiao.value %t163, ptr %t170
  store %xiao.value zeroinitializer, ptr %t171
  %t172 = call i32 @xiao_runtime_value_binary(ptr %t168, ptr %t169, ptr %t170, ptr %t171)
  %t173 = icmp eq i32 %t172, 0
  br i1 %t173, label %abi.ok78, label %abi.status.fail79
abi.status.fail79:
  call i32 @xiao_runtime_error_attach_span(i64 292, i64 302)
  br label %dynamic.binary.fail76
abi.ok78:
  %t174 = load %xiao.value, ptr %t171
  store %xiao.value %t162, ptr %t175
  call void @xiao_runtime_value_release_strong(ptr %t175)
  store %xiao.value %t163, ptr %t176
  call void @xiao_runtime_value_release_strong(ptr %t176)
  br label %dynamic.binary.continue77
dynamic.binary.fail76:
  store %xiao.value %t163, ptr %t177
  call void @xiao_runtime_value_release_strong(ptr %t177)
  br label %dynamic.binary.left.fail75
dynamic.binary.left.fail75:
  store %xiao.value %t162, ptr %t178
  call void @xiao_runtime_value_release_strong(ptr %t178)
  br label %xiao.fn.error
dynamic.binary.continue77:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t174, ptr %slot0
  br label %dynamic.if.merge72
dynamic.if.next71:
  br label %dynamic.if.merge72
dynamic.if.merge72:
  store %xiao.value zeroinitializer, ptr %t179
  %t180 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t179)
  %t181 = icmp eq i32 %t180, 0
  br i1 %t181, label %abi.ok80, label %abi.status.fail81
abi.status.fail81:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok80:
  %t182 = load %xiao.value, ptr %t179
  %t183 = extractvalue %xiao.value %t182, 0
  %t184 = icmp eq i32 %t183, 1
  br i1 %t184, label %dynamic.bool.ok82, label %xiao.fn.error
dynamic.bool.ok82:
  %t185 = extractvalue %xiao.value %t182, 1
  %t186 = trunc i64 %t185 to i1
  store %xiao.value %t182, ptr %t187
  call void @xiao_runtime_value_release_strong(ptr %t187)
  br i1 %t186, label %dynamic.if.then83, label %dynamic.if.next84
dynamic.if.then83:
  store %xiao.value zeroinitializer, ptr %t188
  %t189 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t188)
  %t190 = icmp eq i32 %t189, 0
  br i1 %t190, label %abi.ok86, label %abi.status.fail87
abi.status.fail87:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok86:
  %t191 = load %xiao.value, ptr %t188
  store %xiao.value zeroinitializer, ptr %t193
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t193, i64 7)
  %t192 = load %xiao.value, ptr %t193
  %t194 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes8, i64 0, i64 0
  %t195 = insertvalue %xiao.bytes zeroinitializer, ptr %t194, 0
  %t196 = insertvalue %xiao.bytes %t195, i64 3, 1
  store %xiao.bytes %t196, ptr %t197
  store %xiao.value %t191, ptr %t198
  store %xiao.value %t192, ptr %t199
  store %xiao.value zeroinitializer, ptr %t200
  %t201 = call i32 @xiao_runtime_value_binary(ptr %t197, ptr %t198, ptr %t199, ptr %t200)
  %t202 = icmp eq i32 %t201, 0
  br i1 %t202, label %abi.ok91, label %abi.status.fail92
abi.status.fail92:
  call i32 @xiao_runtime_error_attach_span(i64 334, i64 344)
  br label %dynamic.binary.fail89
abi.ok91:
  %t203 = load %xiao.value, ptr %t200
  store %xiao.value %t191, ptr %t204
  call void @xiao_runtime_value_release_strong(ptr %t204)
  store %xiao.value %t192, ptr %t205
  call void @xiao_runtime_value_release_strong(ptr %t205)
  br label %dynamic.binary.continue90
dynamic.binary.fail89:
  store %xiao.value %t192, ptr %t206
  call void @xiao_runtime_value_release_strong(ptr %t206)
  br label %dynamic.binary.left.fail88
dynamic.binary.left.fail88:
  store %xiao.value %t191, ptr %t207
  call void @xiao_runtime_value_release_strong(ptr %t207)
  br label %xiao.fn.error
dynamic.binary.continue90:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t203, ptr %slot0
  br label %dynamic.if.merge85
dynamic.if.next84:
  br label %dynamic.if.merge85
dynamic.if.merge85:
  store %xiao.value zeroinitializer, ptr %t208
  %t209 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t208)
  %t210 = icmp eq i32 %t209, 0
  br i1 %t210, label %abi.ok93, label %abi.status.fail94
abi.status.fail94:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok93:
  %t211 = load %xiao.value, ptr %t208
  %t212 = extractvalue %xiao.value %t211, 0
  %t213 = icmp eq i32 %t212, 1
  br i1 %t213, label %dynamic.bool.ok95, label %xiao.fn.error
dynamic.bool.ok95:
  %t214 = extractvalue %xiao.value %t211, 1
  %t215 = trunc i64 %t214 to i1
  store %xiao.value %t211, ptr %t216
  call void @xiao_runtime_value_release_strong(ptr %t216)
  br i1 %t215, label %dynamic.if.then96, label %dynamic.if.next97
dynamic.if.then96:
  store %xiao.value zeroinitializer, ptr %t217
  %t218 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t217)
  %t219 = icmp eq i32 %t218, 0
  br i1 %t219, label %abi.ok99, label %abi.status.fail100
abi.status.fail100:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok99:
  %t220 = load %xiao.value, ptr %t217
  store %xiao.value zeroinitializer, ptr %t222
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t222, i64 8)
  %t221 = load %xiao.value, ptr %t222
  %t223 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes9, i64 0, i64 0
  %t224 = insertvalue %xiao.bytes zeroinitializer, ptr %t223, 0
  %t225 = insertvalue %xiao.bytes %t224, i64 3, 1
  store %xiao.bytes %t225, ptr %t226
  store %xiao.value %t220, ptr %t227
  store %xiao.value %t221, ptr %t228
  store %xiao.value zeroinitializer, ptr %t229
  %t230 = call i32 @xiao_runtime_value_binary(ptr %t226, ptr %t227, ptr %t228, ptr %t229)
  %t231 = icmp eq i32 %t230, 0
  br i1 %t231, label %abi.ok104, label %abi.status.fail105
abi.status.fail105:
  call i32 @xiao_runtime_error_attach_span(i64 376, i64 386)
  br label %dynamic.binary.fail102
abi.ok104:
  %t232 = load %xiao.value, ptr %t229
  store %xiao.value %t220, ptr %t233
  call void @xiao_runtime_value_release_strong(ptr %t233)
  store %xiao.value %t221, ptr %t234
  call void @xiao_runtime_value_release_strong(ptr %t234)
  br label %dynamic.binary.continue103
dynamic.binary.fail102:
  store %xiao.value %t221, ptr %t235
  call void @xiao_runtime_value_release_strong(ptr %t235)
  br label %dynamic.binary.left.fail101
dynamic.binary.left.fail101:
  store %xiao.value %t220, ptr %t236
  call void @xiao_runtime_value_release_strong(ptr %t236)
  br label %xiao.fn.error
dynamic.binary.continue103:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t232, ptr %slot0
  br label %dynamic.if.merge98
dynamic.if.next97:
  br label %dynamic.if.merge98
dynamic.if.merge98:
  store %xiao.value zeroinitializer, ptr %t237
  %t238 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t237)
  %t239 = icmp eq i32 %t238, 0
  br i1 %t239, label %abi.ok106, label %abi.status.fail107
abi.status.fail107:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok106:
  %t240 = load %xiao.value, ptr %t237
  %t241 = extractvalue %xiao.value %t240, 0
  %t242 = icmp eq i32 %t241, 1
  br i1 %t242, label %dynamic.bool.ok108, label %xiao.fn.error
dynamic.bool.ok108:
  %t243 = extractvalue %xiao.value %t240, 1
  %t244 = trunc i64 %t243 to i1
  store %xiao.value %t240, ptr %t245
  call void @xiao_runtime_value_release_strong(ptr %t245)
  br i1 %t244, label %dynamic.if.then109, label %dynamic.if.next110
dynamic.if.then109:
  store %xiao.value zeroinitializer, ptr %t246
  %t247 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t246)
  %t248 = icmp eq i32 %t247, 0
  br i1 %t248, label %abi.ok112, label %abi.status.fail113
abi.status.fail113:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok112:
  %t249 = load %xiao.value, ptr %t246
  store %xiao.value zeroinitializer, ptr %t251
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t251, i64 9)
  %t250 = load %xiao.value, ptr %t251
  %t252 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes10, i64 0, i64 0
  %t253 = insertvalue %xiao.bytes zeroinitializer, ptr %t252, 0
  %t254 = insertvalue %xiao.bytes %t253, i64 3, 1
  store %xiao.bytes %t254, ptr %t255
  store %xiao.value %t249, ptr %t256
  store %xiao.value %t250, ptr %t257
  store %xiao.value zeroinitializer, ptr %t258
  %t259 = call i32 @xiao_runtime_value_binary(ptr %t255, ptr %t256, ptr %t257, ptr %t258)
  %t260 = icmp eq i32 %t259, 0
  br i1 %t260, label %abi.ok117, label %abi.status.fail118
abi.status.fail118:
  call i32 @xiao_runtime_error_attach_span(i64 418, i64 428)
  br label %dynamic.binary.fail115
abi.ok117:
  %t261 = load %xiao.value, ptr %t258
  store %xiao.value %t249, ptr %t262
  call void @xiao_runtime_value_release_strong(ptr %t262)
  store %xiao.value %t250, ptr %t263
  call void @xiao_runtime_value_release_strong(ptr %t263)
  br label %dynamic.binary.continue116
dynamic.binary.fail115:
  store %xiao.value %t250, ptr %t264
  call void @xiao_runtime_value_release_strong(ptr %t264)
  br label %dynamic.binary.left.fail114
dynamic.binary.left.fail114:
  store %xiao.value %t249, ptr %t265
  call void @xiao_runtime_value_release_strong(ptr %t265)
  br label %xiao.fn.error
dynamic.binary.continue116:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t261, ptr %slot0
  br label %dynamic.if.merge111
dynamic.if.next110:
  br label %dynamic.if.merge111
dynamic.if.merge111:
  store %xiao.value zeroinitializer, ptr %t266
  %t267 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t266)
  %t268 = icmp eq i32 %t267, 0
  br i1 %t268, label %abi.ok119, label %abi.status.fail120
abi.status.fail120:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok119:
  %t269 = load %xiao.value, ptr %t266
  %t270 = extractvalue %xiao.value %t269, 0
  %t271 = icmp eq i32 %t270, 1
  br i1 %t271, label %dynamic.bool.ok121, label %xiao.fn.error
dynamic.bool.ok121:
  %t272 = extractvalue %xiao.value %t269, 1
  %t273 = trunc i64 %t272 to i1
  store %xiao.value %t269, ptr %t274
  call void @xiao_runtime_value_release_strong(ptr %t274)
  br i1 %t273, label %dynamic.if.then122, label %dynamic.if.next123
dynamic.if.then122:
  store %xiao.value zeroinitializer, ptr %t275
  %t276 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t275)
  %t277 = icmp eq i32 %t276, 0
  br i1 %t277, label %abi.ok125, label %abi.status.fail126
abi.status.fail126:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok125:
  %t278 = load %xiao.value, ptr %t275
  store %xiao.value zeroinitializer, ptr %t280
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t280, i64 10)
  %t279 = load %xiao.value, ptr %t280
  %t281 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes11, i64 0, i64 0
  %t282 = insertvalue %xiao.bytes zeroinitializer, ptr %t281, 0
  %t283 = insertvalue %xiao.bytes %t282, i64 3, 1
  store %xiao.bytes %t283, ptr %t284
  store %xiao.value %t278, ptr %t285
  store %xiao.value %t279, ptr %t286
  store %xiao.value zeroinitializer, ptr %t287
  %t288 = call i32 @xiao_runtime_value_binary(ptr %t284, ptr %t285, ptr %t286, ptr %t287)
  %t289 = icmp eq i32 %t288, 0
  br i1 %t289, label %abi.ok130, label %abi.status.fail131
abi.status.fail131:
  call i32 @xiao_runtime_error_attach_span(i64 460, i64 471)
  br label %dynamic.binary.fail128
abi.ok130:
  %t290 = load %xiao.value, ptr %t287
  store %xiao.value %t278, ptr %t291
  call void @xiao_runtime_value_release_strong(ptr %t291)
  store %xiao.value %t279, ptr %t292
  call void @xiao_runtime_value_release_strong(ptr %t292)
  br label %dynamic.binary.continue129
dynamic.binary.fail128:
  store %xiao.value %t279, ptr %t293
  call void @xiao_runtime_value_release_strong(ptr %t293)
  br label %dynamic.binary.left.fail127
dynamic.binary.left.fail127:
  store %xiao.value %t278, ptr %t294
  call void @xiao_runtime_value_release_strong(ptr %t294)
  br label %xiao.fn.error
dynamic.binary.continue129:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t290, ptr %slot0
  br label %dynamic.if.merge124
dynamic.if.next123:
  br label %dynamic.if.merge124
dynamic.if.merge124:
  store %xiao.value zeroinitializer, ptr %t295
  %t296 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t295)
  %t297 = icmp eq i32 %t296, 0
  br i1 %t297, label %abi.ok132, label %abi.status.fail133
abi.status.fail133:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok132:
  %t298 = load %xiao.value, ptr %t295
  %t299 = extractvalue %xiao.value %t298, 0
  %t300 = icmp eq i32 %t299, 1
  br i1 %t300, label %dynamic.bool.ok134, label %xiao.fn.error
dynamic.bool.ok134:
  %t301 = extractvalue %xiao.value %t298, 1
  %t302 = trunc i64 %t301 to i1
  store %xiao.value %t298, ptr %t303
  call void @xiao_runtime_value_release_strong(ptr %t303)
  br i1 %t302, label %dynamic.if.then135, label %dynamic.if.next136
dynamic.if.then135:
  store %xiao.value zeroinitializer, ptr %t304
  %t305 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t304)
  %t306 = icmp eq i32 %t305, 0
  br i1 %t306, label %abi.ok138, label %abi.status.fail139
abi.status.fail139:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok138:
  %t307 = load %xiao.value, ptr %t304
  store %xiao.value zeroinitializer, ptr %t309
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t309, i64 11)
  %t308 = load %xiao.value, ptr %t309
  %t310 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes12, i64 0, i64 0
  %t311 = insertvalue %xiao.bytes zeroinitializer, ptr %t310, 0
  %t312 = insertvalue %xiao.bytes %t311, i64 3, 1
  store %xiao.bytes %t312, ptr %t313
  store %xiao.value %t307, ptr %t314
  store %xiao.value %t308, ptr %t315
  store %xiao.value zeroinitializer, ptr %t316
  %t317 = call i32 @xiao_runtime_value_binary(ptr %t313, ptr %t314, ptr %t315, ptr %t316)
  %t318 = icmp eq i32 %t317, 0
  br i1 %t318, label %abi.ok143, label %abi.status.fail144
abi.status.fail144:
  call i32 @xiao_runtime_error_attach_span(i64 503, i64 514)
  br label %dynamic.binary.fail141
abi.ok143:
  %t319 = load %xiao.value, ptr %t316
  store %xiao.value %t307, ptr %t320
  call void @xiao_runtime_value_release_strong(ptr %t320)
  store %xiao.value %t308, ptr %t321
  call void @xiao_runtime_value_release_strong(ptr %t321)
  br label %dynamic.binary.continue142
dynamic.binary.fail141:
  store %xiao.value %t308, ptr %t322
  call void @xiao_runtime_value_release_strong(ptr %t322)
  br label %dynamic.binary.left.fail140
dynamic.binary.left.fail140:
  store %xiao.value %t307, ptr %t323
  call void @xiao_runtime_value_release_strong(ptr %t323)
  br label %xiao.fn.error
dynamic.binary.continue142:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t319, ptr %slot0
  br label %dynamic.if.merge137
dynamic.if.next136:
  br label %dynamic.if.merge137
dynamic.if.merge137:
  store %xiao.value zeroinitializer, ptr %t324
  %t325 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t324)
  %t326 = icmp eq i32 %t325, 0
  br i1 %t326, label %abi.ok145, label %abi.status.fail146
abi.status.fail146:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok145:
  %t327 = load %xiao.value, ptr %t324
  %t328 = extractvalue %xiao.value %t327, 0
  %t329 = icmp eq i32 %t328, 1
  br i1 %t329, label %dynamic.bool.ok147, label %xiao.fn.error
dynamic.bool.ok147:
  %t330 = extractvalue %xiao.value %t327, 1
  %t331 = trunc i64 %t330 to i1
  store %xiao.value %t327, ptr %t332
  call void @xiao_runtime_value_release_strong(ptr %t332)
  br i1 %t331, label %dynamic.if.then148, label %dynamic.if.next149
dynamic.if.then148:
  store %xiao.value zeroinitializer, ptr %t333
  %t334 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t333)
  %t335 = icmp eq i32 %t334, 0
  br i1 %t335, label %abi.ok151, label %abi.status.fail152
abi.status.fail152:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok151:
  %t336 = load %xiao.value, ptr %t333
  store %xiao.value zeroinitializer, ptr %t338
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t338, i64 12)
  %t337 = load %xiao.value, ptr %t338
  %t339 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes13, i64 0, i64 0
  %t340 = insertvalue %xiao.bytes zeroinitializer, ptr %t339, 0
  %t341 = insertvalue %xiao.bytes %t340, i64 3, 1
  store %xiao.bytes %t341, ptr %t342
  store %xiao.value %t336, ptr %t343
  store %xiao.value %t337, ptr %t344
  store %xiao.value zeroinitializer, ptr %t345
  %t346 = call i32 @xiao_runtime_value_binary(ptr %t342, ptr %t343, ptr %t344, ptr %t345)
  %t347 = icmp eq i32 %t346, 0
  br i1 %t347, label %abi.ok156, label %abi.status.fail157
abi.status.fail157:
  call i32 @xiao_runtime_error_attach_span(i64 546, i64 557)
  br label %dynamic.binary.fail154
abi.ok156:
  %t348 = load %xiao.value, ptr %t345
  store %xiao.value %t336, ptr %t349
  call void @xiao_runtime_value_release_strong(ptr %t349)
  store %xiao.value %t337, ptr %t350
  call void @xiao_runtime_value_release_strong(ptr %t350)
  br label %dynamic.binary.continue155
dynamic.binary.fail154:
  store %xiao.value %t337, ptr %t351
  call void @xiao_runtime_value_release_strong(ptr %t351)
  br label %dynamic.binary.left.fail153
dynamic.binary.left.fail153:
  store %xiao.value %t336, ptr %t352
  call void @xiao_runtime_value_release_strong(ptr %t352)
  br label %xiao.fn.error
dynamic.binary.continue155:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t348, ptr %slot0
  br label %dynamic.if.merge150
dynamic.if.next149:
  br label %dynamic.if.merge150
dynamic.if.merge150:
  store %xiao.value zeroinitializer, ptr %t353
  %t354 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t353)
  %t355 = icmp eq i32 %t354, 0
  br i1 %t355, label %abi.ok158, label %abi.status.fail159
abi.status.fail159:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok158:
  %t356 = load %xiao.value, ptr %t353
  %t357 = extractvalue %xiao.value %t356, 0
  %t358 = icmp eq i32 %t357, 1
  br i1 %t358, label %dynamic.bool.ok160, label %xiao.fn.error
dynamic.bool.ok160:
  %t359 = extractvalue %xiao.value %t356, 1
  %t360 = trunc i64 %t359 to i1
  store %xiao.value %t356, ptr %t361
  call void @xiao_runtime_value_release_strong(ptr %t361)
  br i1 %t360, label %dynamic.if.then161, label %dynamic.if.next162
dynamic.if.then161:
  store %xiao.value zeroinitializer, ptr %t362
  %t363 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t362)
  %t364 = icmp eq i32 %t363, 0
  br i1 %t364, label %abi.ok164, label %abi.status.fail165
abi.status.fail165:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok164:
  %t365 = load %xiao.value, ptr %t362
  store %xiao.value zeroinitializer, ptr %t367
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t367, i64 13)
  %t366 = load %xiao.value, ptr %t367
  %t368 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes14, i64 0, i64 0
  %t369 = insertvalue %xiao.bytes zeroinitializer, ptr %t368, 0
  %t370 = insertvalue %xiao.bytes %t369, i64 3, 1
  store %xiao.bytes %t370, ptr %t371
  store %xiao.value %t365, ptr %t372
  store %xiao.value %t366, ptr %t373
  store %xiao.value zeroinitializer, ptr %t374
  %t375 = call i32 @xiao_runtime_value_binary(ptr %t371, ptr %t372, ptr %t373, ptr %t374)
  %t376 = icmp eq i32 %t375, 0
  br i1 %t376, label %abi.ok169, label %abi.status.fail170
abi.status.fail170:
  call i32 @xiao_runtime_error_attach_span(i64 589, i64 600)
  br label %dynamic.binary.fail167
abi.ok169:
  %t377 = load %xiao.value, ptr %t374
  store %xiao.value %t365, ptr %t378
  call void @xiao_runtime_value_release_strong(ptr %t378)
  store %xiao.value %t366, ptr %t379
  call void @xiao_runtime_value_release_strong(ptr %t379)
  br label %dynamic.binary.continue168
dynamic.binary.fail167:
  store %xiao.value %t366, ptr %t380
  call void @xiao_runtime_value_release_strong(ptr %t380)
  br label %dynamic.binary.left.fail166
dynamic.binary.left.fail166:
  store %xiao.value %t365, ptr %t381
  call void @xiao_runtime_value_release_strong(ptr %t381)
  br label %xiao.fn.error
dynamic.binary.continue168:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t377, ptr %slot0
  br label %dynamic.if.merge163
dynamic.if.next162:
  br label %dynamic.if.merge163
dynamic.if.merge163:
  store %xiao.value zeroinitializer, ptr %t382
  %t383 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t382)
  %t384 = icmp eq i32 %t383, 0
  br i1 %t384, label %abi.ok171, label %abi.status.fail172
abi.status.fail172:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok171:
  %t385 = load %xiao.value, ptr %t382
  %t386 = extractvalue %xiao.value %t385, 0
  %t387 = icmp eq i32 %t386, 1
  br i1 %t387, label %dynamic.bool.ok173, label %xiao.fn.error
dynamic.bool.ok173:
  %t388 = extractvalue %xiao.value %t385, 1
  %t389 = trunc i64 %t388 to i1
  store %xiao.value %t385, ptr %t390
  call void @xiao_runtime_value_release_strong(ptr %t390)
  br i1 %t389, label %dynamic.if.then174, label %dynamic.if.next175
dynamic.if.then174:
  store %xiao.value zeroinitializer, ptr %t391
  %t392 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t391)
  %t393 = icmp eq i32 %t392, 0
  br i1 %t393, label %abi.ok177, label %abi.status.fail178
abi.status.fail178:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok177:
  %t394 = load %xiao.value, ptr %t391
  store %xiao.value zeroinitializer, ptr %t396
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t396, i64 14)
  %t395 = load %xiao.value, ptr %t396
  %t397 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes15, i64 0, i64 0
  %t398 = insertvalue %xiao.bytes zeroinitializer, ptr %t397, 0
  %t399 = insertvalue %xiao.bytes %t398, i64 3, 1
  store %xiao.bytes %t399, ptr %t400
  store %xiao.value %t394, ptr %t401
  store %xiao.value %t395, ptr %t402
  store %xiao.value zeroinitializer, ptr %t403
  %t404 = call i32 @xiao_runtime_value_binary(ptr %t400, ptr %t401, ptr %t402, ptr %t403)
  %t405 = icmp eq i32 %t404, 0
  br i1 %t405, label %abi.ok182, label %abi.status.fail183
abi.status.fail183:
  call i32 @xiao_runtime_error_attach_span(i64 632, i64 643)
  br label %dynamic.binary.fail180
abi.ok182:
  %t406 = load %xiao.value, ptr %t403
  store %xiao.value %t394, ptr %t407
  call void @xiao_runtime_value_release_strong(ptr %t407)
  store %xiao.value %t395, ptr %t408
  call void @xiao_runtime_value_release_strong(ptr %t408)
  br label %dynamic.binary.continue181
dynamic.binary.fail180:
  store %xiao.value %t395, ptr %t409
  call void @xiao_runtime_value_release_strong(ptr %t409)
  br label %dynamic.binary.left.fail179
dynamic.binary.left.fail179:
  store %xiao.value %t394, ptr %t410
  call void @xiao_runtime_value_release_strong(ptr %t410)
  br label %xiao.fn.error
dynamic.binary.continue181:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t406, ptr %slot0
  br label %dynamic.if.merge176
dynamic.if.next175:
  br label %dynamic.if.merge176
dynamic.if.merge176:
  store %xiao.value zeroinitializer, ptr %t411
  %t412 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t411)
  %t413 = icmp eq i32 %t412, 0
  br i1 %t413, label %abi.ok184, label %abi.status.fail185
abi.status.fail185:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok184:
  %t414 = load %xiao.value, ptr %t411
  %t415 = extractvalue %xiao.value %t414, 0
  %t416 = icmp eq i32 %t415, 1
  br i1 %t416, label %dynamic.bool.ok186, label %xiao.fn.error
dynamic.bool.ok186:
  %t417 = extractvalue %xiao.value %t414, 1
  %t418 = trunc i64 %t417 to i1
  store %xiao.value %t414, ptr %t419
  call void @xiao_runtime_value_release_strong(ptr %t419)
  br i1 %t418, label %dynamic.if.then187, label %dynamic.if.next188
dynamic.if.then187:
  store %xiao.value zeroinitializer, ptr %t420
  %t421 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t420)
  %t422 = icmp eq i32 %t421, 0
  br i1 %t422, label %abi.ok190, label %abi.status.fail191
abi.status.fail191:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok190:
  %t423 = load %xiao.value, ptr %t420
  store %xiao.value zeroinitializer, ptr %t425
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t425, i64 15)
  %t424 = load %xiao.value, ptr %t425
  %t426 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes16, i64 0, i64 0
  %t427 = insertvalue %xiao.bytes zeroinitializer, ptr %t426, 0
  %t428 = insertvalue %xiao.bytes %t427, i64 3, 1
  store %xiao.bytes %t428, ptr %t429
  store %xiao.value %t423, ptr %t430
  store %xiao.value %t424, ptr %t431
  store %xiao.value zeroinitializer, ptr %t432
  %t433 = call i32 @xiao_runtime_value_binary(ptr %t429, ptr %t430, ptr %t431, ptr %t432)
  %t434 = icmp eq i32 %t433, 0
  br i1 %t434, label %abi.ok195, label %abi.status.fail196
abi.status.fail196:
  call i32 @xiao_runtime_error_attach_span(i64 675, i64 686)
  br label %dynamic.binary.fail193
abi.ok195:
  %t435 = load %xiao.value, ptr %t432
  store %xiao.value %t423, ptr %t436
  call void @xiao_runtime_value_release_strong(ptr %t436)
  store %xiao.value %t424, ptr %t437
  call void @xiao_runtime_value_release_strong(ptr %t437)
  br label %dynamic.binary.continue194
dynamic.binary.fail193:
  store %xiao.value %t424, ptr %t438
  call void @xiao_runtime_value_release_strong(ptr %t438)
  br label %dynamic.binary.left.fail192
dynamic.binary.left.fail192:
  store %xiao.value %t423, ptr %t439
  call void @xiao_runtime_value_release_strong(ptr %t439)
  br label %xiao.fn.error
dynamic.binary.continue194:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t435, ptr %slot0
  br label %dynamic.if.merge189
dynamic.if.next188:
  br label %dynamic.if.merge189
dynamic.if.merge189:
  store %xiao.value zeroinitializer, ptr %t440
  %t441 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t440)
  %t442 = icmp eq i32 %t441, 0
  br i1 %t442, label %abi.ok197, label %abi.status.fail198
abi.status.fail198:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok197:
  %t443 = load %xiao.value, ptr %t440
  %t444 = extractvalue %xiao.value %t443, 0
  %t445 = icmp eq i32 %t444, 1
  br i1 %t445, label %dynamic.bool.ok199, label %xiao.fn.error
dynamic.bool.ok199:
  %t446 = extractvalue %xiao.value %t443, 1
  %t447 = trunc i64 %t446 to i1
  store %xiao.value %t443, ptr %t448
  call void @xiao_runtime_value_release_strong(ptr %t448)
  br i1 %t447, label %dynamic.if.then200, label %dynamic.if.next201
dynamic.if.then200:
  store %xiao.value zeroinitializer, ptr %t449
  %t450 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t449)
  %t451 = icmp eq i32 %t450, 0
  br i1 %t451, label %abi.ok203, label %abi.status.fail204
abi.status.fail204:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok203:
  %t452 = load %xiao.value, ptr %t449
  store %xiao.value zeroinitializer, ptr %t454
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t454, i64 16)
  %t453 = load %xiao.value, ptr %t454
  %t455 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes17, i64 0, i64 0
  %t456 = insertvalue %xiao.bytes zeroinitializer, ptr %t455, 0
  %t457 = insertvalue %xiao.bytes %t456, i64 3, 1
  store %xiao.bytes %t457, ptr %t458
  store %xiao.value %t452, ptr %t459
  store %xiao.value %t453, ptr %t460
  store %xiao.value zeroinitializer, ptr %t461
  %t462 = call i32 @xiao_runtime_value_binary(ptr %t458, ptr %t459, ptr %t460, ptr %t461)
  %t463 = icmp eq i32 %t462, 0
  br i1 %t463, label %abi.ok208, label %abi.status.fail209
abi.status.fail209:
  call i32 @xiao_runtime_error_attach_span(i64 718, i64 729)
  br label %dynamic.binary.fail206
abi.ok208:
  %t464 = load %xiao.value, ptr %t461
  store %xiao.value %t452, ptr %t465
  call void @xiao_runtime_value_release_strong(ptr %t465)
  store %xiao.value %t453, ptr %t466
  call void @xiao_runtime_value_release_strong(ptr %t466)
  br label %dynamic.binary.continue207
dynamic.binary.fail206:
  store %xiao.value %t453, ptr %t467
  call void @xiao_runtime_value_release_strong(ptr %t467)
  br label %dynamic.binary.left.fail205
dynamic.binary.left.fail205:
  store %xiao.value %t452, ptr %t468
  call void @xiao_runtime_value_release_strong(ptr %t468)
  br label %xiao.fn.error
dynamic.binary.continue207:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t464, ptr %slot0
  br label %dynamic.if.merge202
dynamic.if.next201:
  br label %dynamic.if.merge202
dynamic.if.merge202:
  store %xiao.value zeroinitializer, ptr %t469
  %t470 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t469)
  %t471 = icmp eq i32 %t470, 0
  br i1 %t471, label %abi.ok210, label %abi.status.fail211
abi.status.fail211:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok210:
  %t472 = load %xiao.value, ptr %t469
  %t473 = extractvalue %xiao.value %t472, 0
  %t474 = icmp eq i32 %t473, 1
  br i1 %t474, label %dynamic.bool.ok212, label %xiao.fn.error
dynamic.bool.ok212:
  %t475 = extractvalue %xiao.value %t472, 1
  %t476 = trunc i64 %t475 to i1
  store %xiao.value %t472, ptr %t477
  call void @xiao_runtime_value_release_strong(ptr %t477)
  br i1 %t476, label %dynamic.if.then213, label %dynamic.if.next214
dynamic.if.then213:
  store %xiao.value zeroinitializer, ptr %t478
  %t479 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t478)
  %t480 = icmp eq i32 %t479, 0
  br i1 %t480, label %abi.ok216, label %abi.status.fail217
abi.status.fail217:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok216:
  %t481 = load %xiao.value, ptr %t478
  store %xiao.value zeroinitializer, ptr %t483
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t483, i64 17)
  %t482 = load %xiao.value, ptr %t483
  %t484 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes18, i64 0, i64 0
  %t485 = insertvalue %xiao.bytes zeroinitializer, ptr %t484, 0
  %t486 = insertvalue %xiao.bytes %t485, i64 3, 1
  store %xiao.bytes %t486, ptr %t487
  store %xiao.value %t481, ptr %t488
  store %xiao.value %t482, ptr %t489
  store %xiao.value zeroinitializer, ptr %t490
  %t491 = call i32 @xiao_runtime_value_binary(ptr %t487, ptr %t488, ptr %t489, ptr %t490)
  %t492 = icmp eq i32 %t491, 0
  br i1 %t492, label %abi.ok221, label %abi.status.fail222
abi.status.fail222:
  call i32 @xiao_runtime_error_attach_span(i64 761, i64 772)
  br label %dynamic.binary.fail219
abi.ok221:
  %t493 = load %xiao.value, ptr %t490
  store %xiao.value %t481, ptr %t494
  call void @xiao_runtime_value_release_strong(ptr %t494)
  store %xiao.value %t482, ptr %t495
  call void @xiao_runtime_value_release_strong(ptr %t495)
  br label %dynamic.binary.continue220
dynamic.binary.fail219:
  store %xiao.value %t482, ptr %t496
  call void @xiao_runtime_value_release_strong(ptr %t496)
  br label %dynamic.binary.left.fail218
dynamic.binary.left.fail218:
  store %xiao.value %t481, ptr %t497
  call void @xiao_runtime_value_release_strong(ptr %t497)
  br label %xiao.fn.error
dynamic.binary.continue220:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t493, ptr %slot0
  br label %dynamic.if.merge215
dynamic.if.next214:
  br label %dynamic.if.merge215
dynamic.if.merge215:
  store %xiao.value zeroinitializer, ptr %t498
  %t499 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t498)
  %t500 = icmp eq i32 %t499, 0
  br i1 %t500, label %abi.ok223, label %abi.status.fail224
abi.status.fail224:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok223:
  %t501 = load %xiao.value, ptr %t498
  %t502 = extractvalue %xiao.value %t501, 0
  %t503 = icmp eq i32 %t502, 1
  br i1 %t503, label %dynamic.bool.ok225, label %xiao.fn.error
dynamic.bool.ok225:
  %t504 = extractvalue %xiao.value %t501, 1
  %t505 = trunc i64 %t504 to i1
  store %xiao.value %t501, ptr %t506
  call void @xiao_runtime_value_release_strong(ptr %t506)
  br i1 %t505, label %dynamic.if.then226, label %dynamic.if.next227
dynamic.if.then226:
  store %xiao.value zeroinitializer, ptr %t507
  %t508 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t507)
  %t509 = icmp eq i32 %t508, 0
  br i1 %t509, label %abi.ok229, label %abi.status.fail230
abi.status.fail230:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok229:
  %t510 = load %xiao.value, ptr %t507
  store %xiao.value zeroinitializer, ptr %t512
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t512, i64 18)
  %t511 = load %xiao.value, ptr %t512
  %t513 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes19, i64 0, i64 0
  %t514 = insertvalue %xiao.bytes zeroinitializer, ptr %t513, 0
  %t515 = insertvalue %xiao.bytes %t514, i64 3, 1
  store %xiao.bytes %t515, ptr %t516
  store %xiao.value %t510, ptr %t517
  store %xiao.value %t511, ptr %t518
  store %xiao.value zeroinitializer, ptr %t519
  %t520 = call i32 @xiao_runtime_value_binary(ptr %t516, ptr %t517, ptr %t518, ptr %t519)
  %t521 = icmp eq i32 %t520, 0
  br i1 %t521, label %abi.ok234, label %abi.status.fail235
abi.status.fail235:
  call i32 @xiao_runtime_error_attach_span(i64 804, i64 815)
  br label %dynamic.binary.fail232
abi.ok234:
  %t522 = load %xiao.value, ptr %t519
  store %xiao.value %t510, ptr %t523
  call void @xiao_runtime_value_release_strong(ptr %t523)
  store %xiao.value %t511, ptr %t524
  call void @xiao_runtime_value_release_strong(ptr %t524)
  br label %dynamic.binary.continue233
dynamic.binary.fail232:
  store %xiao.value %t511, ptr %t525
  call void @xiao_runtime_value_release_strong(ptr %t525)
  br label %dynamic.binary.left.fail231
dynamic.binary.left.fail231:
  store %xiao.value %t510, ptr %t526
  call void @xiao_runtime_value_release_strong(ptr %t526)
  br label %xiao.fn.error
dynamic.binary.continue233:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t522, ptr %slot0
  br label %dynamic.if.merge228
dynamic.if.next227:
  br label %dynamic.if.merge228
dynamic.if.merge228:
  store %xiao.value zeroinitializer, ptr %t527
  %t528 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t527)
  %t529 = icmp eq i32 %t528, 0
  br i1 %t529, label %abi.ok236, label %abi.status.fail237
abi.status.fail237:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok236:
  %t530 = load %xiao.value, ptr %t527
  %t531 = extractvalue %xiao.value %t530, 0
  %t532 = icmp eq i32 %t531, 1
  br i1 %t532, label %dynamic.bool.ok238, label %xiao.fn.error
dynamic.bool.ok238:
  %t533 = extractvalue %xiao.value %t530, 1
  %t534 = trunc i64 %t533 to i1
  store %xiao.value %t530, ptr %t535
  call void @xiao_runtime_value_release_strong(ptr %t535)
  br i1 %t534, label %dynamic.if.then239, label %dynamic.if.next240
dynamic.if.then239:
  store %xiao.value zeroinitializer, ptr %t536
  %t537 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t536)
  %t538 = icmp eq i32 %t537, 0
  br i1 %t538, label %abi.ok242, label %abi.status.fail243
abi.status.fail243:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok242:
  %t539 = load %xiao.value, ptr %t536
  store %xiao.value zeroinitializer, ptr %t541
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t541, i64 19)
  %t540 = load %xiao.value, ptr %t541
  %t542 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes20, i64 0, i64 0
  %t543 = insertvalue %xiao.bytes zeroinitializer, ptr %t542, 0
  %t544 = insertvalue %xiao.bytes %t543, i64 3, 1
  store %xiao.bytes %t544, ptr %t545
  store %xiao.value %t539, ptr %t546
  store %xiao.value %t540, ptr %t547
  store %xiao.value zeroinitializer, ptr %t548
  %t549 = call i32 @xiao_runtime_value_binary(ptr %t545, ptr %t546, ptr %t547, ptr %t548)
  %t550 = icmp eq i32 %t549, 0
  br i1 %t550, label %abi.ok247, label %abi.status.fail248
abi.status.fail248:
  call i32 @xiao_runtime_error_attach_span(i64 847, i64 858)
  br label %dynamic.binary.fail245
abi.ok247:
  %t551 = load %xiao.value, ptr %t548
  store %xiao.value %t539, ptr %t552
  call void @xiao_runtime_value_release_strong(ptr %t552)
  store %xiao.value %t540, ptr %t553
  call void @xiao_runtime_value_release_strong(ptr %t553)
  br label %dynamic.binary.continue246
dynamic.binary.fail245:
  store %xiao.value %t540, ptr %t554
  call void @xiao_runtime_value_release_strong(ptr %t554)
  br label %dynamic.binary.left.fail244
dynamic.binary.left.fail244:
  store %xiao.value %t539, ptr %t555
  call void @xiao_runtime_value_release_strong(ptr %t555)
  br label %xiao.fn.error
dynamic.binary.continue246:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t551, ptr %slot0
  br label %dynamic.if.merge241
dynamic.if.next240:
  br label %dynamic.if.merge241
dynamic.if.merge241:
  store %xiao.value zeroinitializer, ptr %t556
  %t557 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t556)
  %t558 = icmp eq i32 %t557, 0
  br i1 %t558, label %abi.ok249, label %abi.status.fail250
abi.status.fail250:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok249:
  %t559 = load %xiao.value, ptr %t556
  %t560 = extractvalue %xiao.value %t559, 0
  %t561 = icmp eq i32 %t560, 1
  br i1 %t561, label %dynamic.bool.ok251, label %xiao.fn.error
dynamic.bool.ok251:
  %t562 = extractvalue %xiao.value %t559, 1
  %t563 = trunc i64 %t562 to i1
  store %xiao.value %t559, ptr %t564
  call void @xiao_runtime_value_release_strong(ptr %t564)
  br i1 %t563, label %dynamic.if.then252, label %dynamic.if.next253
dynamic.if.then252:
  store %xiao.value zeroinitializer, ptr %t565
  %t566 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t565)
  %t567 = icmp eq i32 %t566, 0
  br i1 %t567, label %abi.ok255, label %abi.status.fail256
abi.status.fail256:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok255:
  %t568 = load %xiao.value, ptr %t565
  store %xiao.value zeroinitializer, ptr %t570
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t570, i64 20)
  %t569 = load %xiao.value, ptr %t570
  %t571 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes21, i64 0, i64 0
  %t572 = insertvalue %xiao.bytes zeroinitializer, ptr %t571, 0
  %t573 = insertvalue %xiao.bytes %t572, i64 3, 1
  store %xiao.bytes %t573, ptr %t574
  store %xiao.value %t568, ptr %t575
  store %xiao.value %t569, ptr %t576
  store %xiao.value zeroinitializer, ptr %t577
  %t578 = call i32 @xiao_runtime_value_binary(ptr %t574, ptr %t575, ptr %t576, ptr %t577)
  %t579 = icmp eq i32 %t578, 0
  br i1 %t579, label %abi.ok260, label %abi.status.fail261
abi.status.fail261:
  call i32 @xiao_runtime_error_attach_span(i64 890, i64 901)
  br label %dynamic.binary.fail258
abi.ok260:
  %t580 = load %xiao.value, ptr %t577
  store %xiao.value %t568, ptr %t581
  call void @xiao_runtime_value_release_strong(ptr %t581)
  store %xiao.value %t569, ptr %t582
  call void @xiao_runtime_value_release_strong(ptr %t582)
  br label %dynamic.binary.continue259
dynamic.binary.fail258:
  store %xiao.value %t569, ptr %t583
  call void @xiao_runtime_value_release_strong(ptr %t583)
  br label %dynamic.binary.left.fail257
dynamic.binary.left.fail257:
  store %xiao.value %t568, ptr %t584
  call void @xiao_runtime_value_release_strong(ptr %t584)
  br label %xiao.fn.error
dynamic.binary.continue259:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t580, ptr %slot0
  br label %dynamic.if.merge254
dynamic.if.next253:
  br label %dynamic.if.merge254
dynamic.if.merge254:
  store %xiao.value zeroinitializer, ptr %t585
  %t586 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t585)
  %t587 = icmp eq i32 %t586, 0
  br i1 %t587, label %abi.ok262, label %abi.status.fail263
abi.status.fail263:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok262:
  %t588 = load %xiao.value, ptr %t585
  %t589 = extractvalue %xiao.value %t588, 0
  %t590 = icmp eq i32 %t589, 1
  br i1 %t590, label %dynamic.bool.ok264, label %xiao.fn.error
dynamic.bool.ok264:
  %t591 = extractvalue %xiao.value %t588, 1
  %t592 = trunc i64 %t591 to i1
  store %xiao.value %t588, ptr %t593
  call void @xiao_runtime_value_release_strong(ptr %t593)
  br i1 %t592, label %dynamic.if.then265, label %dynamic.if.next266
dynamic.if.then265:
  store %xiao.value zeroinitializer, ptr %t594
  %t595 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t594)
  %t596 = icmp eq i32 %t595, 0
  br i1 %t596, label %abi.ok268, label %abi.status.fail269
abi.status.fail269:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok268:
  %t597 = load %xiao.value, ptr %t594
  store %xiao.value zeroinitializer, ptr %t599
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t599, i64 21)
  %t598 = load %xiao.value, ptr %t599
  %t600 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes22, i64 0, i64 0
  %t601 = insertvalue %xiao.bytes zeroinitializer, ptr %t600, 0
  %t602 = insertvalue %xiao.bytes %t601, i64 3, 1
  store %xiao.bytes %t602, ptr %t603
  store %xiao.value %t597, ptr %t604
  store %xiao.value %t598, ptr %t605
  store %xiao.value zeroinitializer, ptr %t606
  %t607 = call i32 @xiao_runtime_value_binary(ptr %t603, ptr %t604, ptr %t605, ptr %t606)
  %t608 = icmp eq i32 %t607, 0
  br i1 %t608, label %abi.ok273, label %abi.status.fail274
abi.status.fail274:
  call i32 @xiao_runtime_error_attach_span(i64 933, i64 944)
  br label %dynamic.binary.fail271
abi.ok273:
  %t609 = load %xiao.value, ptr %t606
  store %xiao.value %t597, ptr %t610
  call void @xiao_runtime_value_release_strong(ptr %t610)
  store %xiao.value %t598, ptr %t611
  call void @xiao_runtime_value_release_strong(ptr %t611)
  br label %dynamic.binary.continue272
dynamic.binary.fail271:
  store %xiao.value %t598, ptr %t612
  call void @xiao_runtime_value_release_strong(ptr %t612)
  br label %dynamic.binary.left.fail270
dynamic.binary.left.fail270:
  store %xiao.value %t597, ptr %t613
  call void @xiao_runtime_value_release_strong(ptr %t613)
  br label %xiao.fn.error
dynamic.binary.continue272:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t609, ptr %slot0
  br label %dynamic.if.merge267
dynamic.if.next266:
  br label %dynamic.if.merge267
dynamic.if.merge267:
  store %xiao.value zeroinitializer, ptr %t614
  %t615 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t614)
  %t616 = icmp eq i32 %t615, 0
  br i1 %t616, label %abi.ok275, label %abi.status.fail276
abi.status.fail276:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok275:
  %t617 = load %xiao.value, ptr %t614
  %t618 = extractvalue %xiao.value %t617, 0
  %t619 = icmp eq i32 %t618, 1
  br i1 %t619, label %dynamic.bool.ok277, label %xiao.fn.error
dynamic.bool.ok277:
  %t620 = extractvalue %xiao.value %t617, 1
  %t621 = trunc i64 %t620 to i1
  store %xiao.value %t617, ptr %t622
  call void @xiao_runtime_value_release_strong(ptr %t622)
  br i1 %t621, label %dynamic.if.then278, label %dynamic.if.next279
dynamic.if.then278:
  store %xiao.value zeroinitializer, ptr %t623
  %t624 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t623)
  %t625 = icmp eq i32 %t624, 0
  br i1 %t625, label %abi.ok281, label %abi.status.fail282
abi.status.fail282:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok281:
  %t626 = load %xiao.value, ptr %t623
  store %xiao.value zeroinitializer, ptr %t628
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t628, i64 22)
  %t627 = load %xiao.value, ptr %t628
  %t629 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes23, i64 0, i64 0
  %t630 = insertvalue %xiao.bytes zeroinitializer, ptr %t629, 0
  %t631 = insertvalue %xiao.bytes %t630, i64 3, 1
  store %xiao.bytes %t631, ptr %t632
  store %xiao.value %t626, ptr %t633
  store %xiao.value %t627, ptr %t634
  store %xiao.value zeroinitializer, ptr %t635
  %t636 = call i32 @xiao_runtime_value_binary(ptr %t632, ptr %t633, ptr %t634, ptr %t635)
  %t637 = icmp eq i32 %t636, 0
  br i1 %t637, label %abi.ok286, label %abi.status.fail287
abi.status.fail287:
  call i32 @xiao_runtime_error_attach_span(i64 976, i64 987)
  br label %dynamic.binary.fail284
abi.ok286:
  %t638 = load %xiao.value, ptr %t635
  store %xiao.value %t626, ptr %t639
  call void @xiao_runtime_value_release_strong(ptr %t639)
  store %xiao.value %t627, ptr %t640
  call void @xiao_runtime_value_release_strong(ptr %t640)
  br label %dynamic.binary.continue285
dynamic.binary.fail284:
  store %xiao.value %t627, ptr %t641
  call void @xiao_runtime_value_release_strong(ptr %t641)
  br label %dynamic.binary.left.fail283
dynamic.binary.left.fail283:
  store %xiao.value %t626, ptr %t642
  call void @xiao_runtime_value_release_strong(ptr %t642)
  br label %xiao.fn.error
dynamic.binary.continue285:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t638, ptr %slot0
  br label %dynamic.if.merge280
dynamic.if.next279:
  br label %dynamic.if.merge280
dynamic.if.merge280:
  store %xiao.value zeroinitializer, ptr %t643
  %t644 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t643)
  %t645 = icmp eq i32 %t644, 0
  br i1 %t645, label %abi.ok288, label %abi.status.fail289
abi.status.fail289:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok288:
  %t646 = load %xiao.value, ptr %t643
  %t647 = extractvalue %xiao.value %t646, 0
  %t648 = icmp eq i32 %t647, 1
  br i1 %t648, label %dynamic.bool.ok290, label %xiao.fn.error
dynamic.bool.ok290:
  %t649 = extractvalue %xiao.value %t646, 1
  %t650 = trunc i64 %t649 to i1
  store %xiao.value %t646, ptr %t651
  call void @xiao_runtime_value_release_strong(ptr %t651)
  br i1 %t650, label %dynamic.if.then291, label %dynamic.if.next292
dynamic.if.then291:
  store %xiao.value zeroinitializer, ptr %t652
  %t653 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t652)
  %t654 = icmp eq i32 %t653, 0
  br i1 %t654, label %abi.ok294, label %abi.status.fail295
abi.status.fail295:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok294:
  %t655 = load %xiao.value, ptr %t652
  store %xiao.value zeroinitializer, ptr %t657
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t657, i64 23)
  %t656 = load %xiao.value, ptr %t657
  %t658 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes24, i64 0, i64 0
  %t659 = insertvalue %xiao.bytes zeroinitializer, ptr %t658, 0
  %t660 = insertvalue %xiao.bytes %t659, i64 3, 1
  store %xiao.bytes %t660, ptr %t661
  store %xiao.value %t655, ptr %t662
  store %xiao.value %t656, ptr %t663
  store %xiao.value zeroinitializer, ptr %t664
  %t665 = call i32 @xiao_runtime_value_binary(ptr %t661, ptr %t662, ptr %t663, ptr %t664)
  %t666 = icmp eq i32 %t665, 0
  br i1 %t666, label %abi.ok299, label %abi.status.fail300
abi.status.fail300:
  call i32 @xiao_runtime_error_attach_span(i64 1019, i64 1030)
  br label %dynamic.binary.fail297
abi.ok299:
  %t667 = load %xiao.value, ptr %t664
  store %xiao.value %t655, ptr %t668
  call void @xiao_runtime_value_release_strong(ptr %t668)
  store %xiao.value %t656, ptr %t669
  call void @xiao_runtime_value_release_strong(ptr %t669)
  br label %dynamic.binary.continue298
dynamic.binary.fail297:
  store %xiao.value %t656, ptr %t670
  call void @xiao_runtime_value_release_strong(ptr %t670)
  br label %dynamic.binary.left.fail296
dynamic.binary.left.fail296:
  store %xiao.value %t655, ptr %t671
  call void @xiao_runtime_value_release_strong(ptr %t671)
  br label %xiao.fn.error
dynamic.binary.continue298:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t667, ptr %slot0
  br label %dynamic.if.merge293
dynamic.if.next292:
  br label %dynamic.if.merge293
dynamic.if.merge293:
  store %xiao.value zeroinitializer, ptr %t672
  %t673 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t672)
  %t674 = icmp eq i32 %t673, 0
  br i1 %t674, label %abi.ok301, label %abi.status.fail302
abi.status.fail302:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok301:
  %t675 = load %xiao.value, ptr %t672
  %t676 = extractvalue %xiao.value %t675, 0
  %t677 = icmp eq i32 %t676, 1
  br i1 %t677, label %dynamic.bool.ok303, label %xiao.fn.error
dynamic.bool.ok303:
  %t678 = extractvalue %xiao.value %t675, 1
  %t679 = trunc i64 %t678 to i1
  store %xiao.value %t675, ptr %t680
  call void @xiao_runtime_value_release_strong(ptr %t680)
  br i1 %t679, label %dynamic.if.then304, label %dynamic.if.next305
dynamic.if.then304:
  store %xiao.value zeroinitializer, ptr %t681
  %t682 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t681)
  %t683 = icmp eq i32 %t682, 0
  br i1 %t683, label %abi.ok307, label %abi.status.fail308
abi.status.fail308:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok307:
  %t684 = load %xiao.value, ptr %t681
  store %xiao.value zeroinitializer, ptr %t686
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t686, i64 24)
  %t685 = load %xiao.value, ptr %t686
  %t687 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes25, i64 0, i64 0
  %t688 = insertvalue %xiao.bytes zeroinitializer, ptr %t687, 0
  %t689 = insertvalue %xiao.bytes %t688, i64 3, 1
  store %xiao.bytes %t689, ptr %t690
  store %xiao.value %t684, ptr %t691
  store %xiao.value %t685, ptr %t692
  store %xiao.value zeroinitializer, ptr %t693
  %t694 = call i32 @xiao_runtime_value_binary(ptr %t690, ptr %t691, ptr %t692, ptr %t693)
  %t695 = icmp eq i32 %t694, 0
  br i1 %t695, label %abi.ok312, label %abi.status.fail313
abi.status.fail313:
  call i32 @xiao_runtime_error_attach_span(i64 1062, i64 1073)
  br label %dynamic.binary.fail310
abi.ok312:
  %t696 = load %xiao.value, ptr %t693
  store %xiao.value %t684, ptr %t697
  call void @xiao_runtime_value_release_strong(ptr %t697)
  store %xiao.value %t685, ptr %t698
  call void @xiao_runtime_value_release_strong(ptr %t698)
  br label %dynamic.binary.continue311
dynamic.binary.fail310:
  store %xiao.value %t685, ptr %t699
  call void @xiao_runtime_value_release_strong(ptr %t699)
  br label %dynamic.binary.left.fail309
dynamic.binary.left.fail309:
  store %xiao.value %t684, ptr %t700
  call void @xiao_runtime_value_release_strong(ptr %t700)
  br label %xiao.fn.error
dynamic.binary.continue311:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t696, ptr %slot0
  br label %dynamic.if.merge306
dynamic.if.next305:
  br label %dynamic.if.merge306
dynamic.if.merge306:
  store %xiao.value zeroinitializer, ptr %t701
  %t702 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t701)
  %t703 = icmp eq i32 %t702, 0
  br i1 %t703, label %abi.ok314, label %abi.status.fail315
abi.status.fail315:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok314:
  %t704 = load %xiao.value, ptr %t701
  %t705 = extractvalue %xiao.value %t704, 0
  %t706 = icmp eq i32 %t705, 1
  br i1 %t706, label %dynamic.bool.ok316, label %xiao.fn.error
dynamic.bool.ok316:
  %t707 = extractvalue %xiao.value %t704, 1
  %t708 = trunc i64 %t707 to i1
  store %xiao.value %t704, ptr %t709
  call void @xiao_runtime_value_release_strong(ptr %t709)
  br i1 %t708, label %dynamic.if.then317, label %dynamic.if.next318
dynamic.if.then317:
  store %xiao.value zeroinitializer, ptr %t710
  %t711 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t710)
  %t712 = icmp eq i32 %t711, 0
  br i1 %t712, label %abi.ok320, label %abi.status.fail321
abi.status.fail321:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok320:
  %t713 = load %xiao.value, ptr %t710
  store %xiao.value zeroinitializer, ptr %t715
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t715, i64 25)
  %t714 = load %xiao.value, ptr %t715
  %t716 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes26, i64 0, i64 0
  %t717 = insertvalue %xiao.bytes zeroinitializer, ptr %t716, 0
  %t718 = insertvalue %xiao.bytes %t717, i64 3, 1
  store %xiao.bytes %t718, ptr %t719
  store %xiao.value %t713, ptr %t720
  store %xiao.value %t714, ptr %t721
  store %xiao.value zeroinitializer, ptr %t722
  %t723 = call i32 @xiao_runtime_value_binary(ptr %t719, ptr %t720, ptr %t721, ptr %t722)
  %t724 = icmp eq i32 %t723, 0
  br i1 %t724, label %abi.ok325, label %abi.status.fail326
abi.status.fail326:
  call i32 @xiao_runtime_error_attach_span(i64 1105, i64 1116)
  br label %dynamic.binary.fail323
abi.ok325:
  %t725 = load %xiao.value, ptr %t722
  store %xiao.value %t713, ptr %t726
  call void @xiao_runtime_value_release_strong(ptr %t726)
  store %xiao.value %t714, ptr %t727
  call void @xiao_runtime_value_release_strong(ptr %t727)
  br label %dynamic.binary.continue324
dynamic.binary.fail323:
  store %xiao.value %t714, ptr %t728
  call void @xiao_runtime_value_release_strong(ptr %t728)
  br label %dynamic.binary.left.fail322
dynamic.binary.left.fail322:
  store %xiao.value %t713, ptr %t729
  call void @xiao_runtime_value_release_strong(ptr %t729)
  br label %xiao.fn.error
dynamic.binary.continue324:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t725, ptr %slot0
  br label %dynamic.if.merge319
dynamic.if.next318:
  br label %dynamic.if.merge319
dynamic.if.merge319:
  store %xiao.value zeroinitializer, ptr %t730
  %t731 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t730)
  %t732 = icmp eq i32 %t731, 0
  br i1 %t732, label %abi.ok327, label %abi.status.fail328
abi.status.fail328:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok327:
  %t733 = load %xiao.value, ptr %t730
  %t734 = extractvalue %xiao.value %t733, 0
  %t735 = icmp eq i32 %t734, 1
  br i1 %t735, label %dynamic.bool.ok329, label %xiao.fn.error
dynamic.bool.ok329:
  %t736 = extractvalue %xiao.value %t733, 1
  %t737 = trunc i64 %t736 to i1
  store %xiao.value %t733, ptr %t738
  call void @xiao_runtime_value_release_strong(ptr %t738)
  br i1 %t737, label %dynamic.if.then330, label %dynamic.if.next331
dynamic.if.then330:
  store %xiao.value zeroinitializer, ptr %t739
  %t740 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t739)
  %t741 = icmp eq i32 %t740, 0
  br i1 %t741, label %abi.ok333, label %abi.status.fail334
abi.status.fail334:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok333:
  %t742 = load %xiao.value, ptr %t739
  store %xiao.value zeroinitializer, ptr %t744
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t744, i64 26)
  %t743 = load %xiao.value, ptr %t744
  %t745 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes27, i64 0, i64 0
  %t746 = insertvalue %xiao.bytes zeroinitializer, ptr %t745, 0
  %t747 = insertvalue %xiao.bytes %t746, i64 3, 1
  store %xiao.bytes %t747, ptr %t748
  store %xiao.value %t742, ptr %t749
  store %xiao.value %t743, ptr %t750
  store %xiao.value zeroinitializer, ptr %t751
  %t752 = call i32 @xiao_runtime_value_binary(ptr %t748, ptr %t749, ptr %t750, ptr %t751)
  %t753 = icmp eq i32 %t752, 0
  br i1 %t753, label %abi.ok338, label %abi.status.fail339
abi.status.fail339:
  call i32 @xiao_runtime_error_attach_span(i64 1148, i64 1159)
  br label %dynamic.binary.fail336
abi.ok338:
  %t754 = load %xiao.value, ptr %t751
  store %xiao.value %t742, ptr %t755
  call void @xiao_runtime_value_release_strong(ptr %t755)
  store %xiao.value %t743, ptr %t756
  call void @xiao_runtime_value_release_strong(ptr %t756)
  br label %dynamic.binary.continue337
dynamic.binary.fail336:
  store %xiao.value %t743, ptr %t757
  call void @xiao_runtime_value_release_strong(ptr %t757)
  br label %dynamic.binary.left.fail335
dynamic.binary.left.fail335:
  store %xiao.value %t742, ptr %t758
  call void @xiao_runtime_value_release_strong(ptr %t758)
  br label %xiao.fn.error
dynamic.binary.continue337:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t754, ptr %slot0
  br label %dynamic.if.merge332
dynamic.if.next331:
  br label %dynamic.if.merge332
dynamic.if.merge332:
  store %xiao.value zeroinitializer, ptr %t759
  %t760 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t759)
  %t761 = icmp eq i32 %t760, 0
  br i1 %t761, label %abi.ok340, label %abi.status.fail341
abi.status.fail341:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok340:
  %t762 = load %xiao.value, ptr %t759
  %t763 = extractvalue %xiao.value %t762, 0
  %t764 = icmp eq i32 %t763, 1
  br i1 %t764, label %dynamic.bool.ok342, label %xiao.fn.error
dynamic.bool.ok342:
  %t765 = extractvalue %xiao.value %t762, 1
  %t766 = trunc i64 %t765 to i1
  store %xiao.value %t762, ptr %t767
  call void @xiao_runtime_value_release_strong(ptr %t767)
  br i1 %t766, label %dynamic.if.then343, label %dynamic.if.next344
dynamic.if.then343:
  store %xiao.value zeroinitializer, ptr %t768
  %t769 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t768)
  %t770 = icmp eq i32 %t769, 0
  br i1 %t770, label %abi.ok346, label %abi.status.fail347
abi.status.fail347:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok346:
  %t771 = load %xiao.value, ptr %t768
  store %xiao.value zeroinitializer, ptr %t773
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t773, i64 27)
  %t772 = load %xiao.value, ptr %t773
  %t774 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes28, i64 0, i64 0
  %t775 = insertvalue %xiao.bytes zeroinitializer, ptr %t774, 0
  %t776 = insertvalue %xiao.bytes %t775, i64 3, 1
  store %xiao.bytes %t776, ptr %t777
  store %xiao.value %t771, ptr %t778
  store %xiao.value %t772, ptr %t779
  store %xiao.value zeroinitializer, ptr %t780
  %t781 = call i32 @xiao_runtime_value_binary(ptr %t777, ptr %t778, ptr %t779, ptr %t780)
  %t782 = icmp eq i32 %t781, 0
  br i1 %t782, label %abi.ok351, label %abi.status.fail352
abi.status.fail352:
  call i32 @xiao_runtime_error_attach_span(i64 1191, i64 1202)
  br label %dynamic.binary.fail349
abi.ok351:
  %t783 = load %xiao.value, ptr %t780
  store %xiao.value %t771, ptr %t784
  call void @xiao_runtime_value_release_strong(ptr %t784)
  store %xiao.value %t772, ptr %t785
  call void @xiao_runtime_value_release_strong(ptr %t785)
  br label %dynamic.binary.continue350
dynamic.binary.fail349:
  store %xiao.value %t772, ptr %t786
  call void @xiao_runtime_value_release_strong(ptr %t786)
  br label %dynamic.binary.left.fail348
dynamic.binary.left.fail348:
  store %xiao.value %t771, ptr %t787
  call void @xiao_runtime_value_release_strong(ptr %t787)
  br label %xiao.fn.error
dynamic.binary.continue350:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t783, ptr %slot0
  br label %dynamic.if.merge345
dynamic.if.next344:
  br label %dynamic.if.merge345
dynamic.if.merge345:
  store %xiao.value zeroinitializer, ptr %t788
  %t789 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t788)
  %t790 = icmp eq i32 %t789, 0
  br i1 %t790, label %abi.ok353, label %abi.status.fail354
abi.status.fail354:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok353:
  %t791 = load %xiao.value, ptr %t788
  %t792 = extractvalue %xiao.value %t791, 0
  %t793 = icmp eq i32 %t792, 1
  br i1 %t793, label %dynamic.bool.ok355, label %xiao.fn.error
dynamic.bool.ok355:
  %t794 = extractvalue %xiao.value %t791, 1
  %t795 = trunc i64 %t794 to i1
  store %xiao.value %t791, ptr %t796
  call void @xiao_runtime_value_release_strong(ptr %t796)
  br i1 %t795, label %dynamic.if.then356, label %dynamic.if.next357
dynamic.if.then356:
  store %xiao.value zeroinitializer, ptr %t797
  %t798 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t797)
  %t799 = icmp eq i32 %t798, 0
  br i1 %t799, label %abi.ok359, label %abi.status.fail360
abi.status.fail360:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok359:
  %t800 = load %xiao.value, ptr %t797
  store %xiao.value zeroinitializer, ptr %t802
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t802, i64 28)
  %t801 = load %xiao.value, ptr %t802
  %t803 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes29, i64 0, i64 0
  %t804 = insertvalue %xiao.bytes zeroinitializer, ptr %t803, 0
  %t805 = insertvalue %xiao.bytes %t804, i64 3, 1
  store %xiao.bytes %t805, ptr %t806
  store %xiao.value %t800, ptr %t807
  store %xiao.value %t801, ptr %t808
  store %xiao.value zeroinitializer, ptr %t809
  %t810 = call i32 @xiao_runtime_value_binary(ptr %t806, ptr %t807, ptr %t808, ptr %t809)
  %t811 = icmp eq i32 %t810, 0
  br i1 %t811, label %abi.ok364, label %abi.status.fail365
abi.status.fail365:
  call i32 @xiao_runtime_error_attach_span(i64 1234, i64 1245)
  br label %dynamic.binary.fail362
abi.ok364:
  %t812 = load %xiao.value, ptr %t809
  store %xiao.value %t800, ptr %t813
  call void @xiao_runtime_value_release_strong(ptr %t813)
  store %xiao.value %t801, ptr %t814
  call void @xiao_runtime_value_release_strong(ptr %t814)
  br label %dynamic.binary.continue363
dynamic.binary.fail362:
  store %xiao.value %t801, ptr %t815
  call void @xiao_runtime_value_release_strong(ptr %t815)
  br label %dynamic.binary.left.fail361
dynamic.binary.left.fail361:
  store %xiao.value %t800, ptr %t816
  call void @xiao_runtime_value_release_strong(ptr %t816)
  br label %xiao.fn.error
dynamic.binary.continue363:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t812, ptr %slot0
  br label %dynamic.if.merge358
dynamic.if.next357:
  br label %dynamic.if.merge358
dynamic.if.merge358:
  store %xiao.value zeroinitializer, ptr %t817
  %t818 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t817)
  %t819 = icmp eq i32 %t818, 0
  br i1 %t819, label %abi.ok366, label %abi.status.fail367
abi.status.fail367:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok366:
  %t820 = load %xiao.value, ptr %t817
  %t821 = extractvalue %xiao.value %t820, 0
  %t822 = icmp eq i32 %t821, 1
  br i1 %t822, label %dynamic.bool.ok368, label %xiao.fn.error
dynamic.bool.ok368:
  %t823 = extractvalue %xiao.value %t820, 1
  %t824 = trunc i64 %t823 to i1
  store %xiao.value %t820, ptr %t825
  call void @xiao_runtime_value_release_strong(ptr %t825)
  br i1 %t824, label %dynamic.if.then369, label %dynamic.if.next370
dynamic.if.then369:
  store %xiao.value zeroinitializer, ptr %t826
  %t827 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t826)
  %t828 = icmp eq i32 %t827, 0
  br i1 %t828, label %abi.ok372, label %abi.status.fail373
abi.status.fail373:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok372:
  %t829 = load %xiao.value, ptr %t826
  store %xiao.value zeroinitializer, ptr %t831
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t831, i64 29)
  %t830 = load %xiao.value, ptr %t831
  %t832 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes30, i64 0, i64 0
  %t833 = insertvalue %xiao.bytes zeroinitializer, ptr %t832, 0
  %t834 = insertvalue %xiao.bytes %t833, i64 3, 1
  store %xiao.bytes %t834, ptr %t835
  store %xiao.value %t829, ptr %t836
  store %xiao.value %t830, ptr %t837
  store %xiao.value zeroinitializer, ptr %t838
  %t839 = call i32 @xiao_runtime_value_binary(ptr %t835, ptr %t836, ptr %t837, ptr %t838)
  %t840 = icmp eq i32 %t839, 0
  br i1 %t840, label %abi.ok377, label %abi.status.fail378
abi.status.fail378:
  call i32 @xiao_runtime_error_attach_span(i64 1277, i64 1288)
  br label %dynamic.binary.fail375
abi.ok377:
  %t841 = load %xiao.value, ptr %t838
  store %xiao.value %t829, ptr %t842
  call void @xiao_runtime_value_release_strong(ptr %t842)
  store %xiao.value %t830, ptr %t843
  call void @xiao_runtime_value_release_strong(ptr %t843)
  br label %dynamic.binary.continue376
dynamic.binary.fail375:
  store %xiao.value %t830, ptr %t844
  call void @xiao_runtime_value_release_strong(ptr %t844)
  br label %dynamic.binary.left.fail374
dynamic.binary.left.fail374:
  store %xiao.value %t829, ptr %t845
  call void @xiao_runtime_value_release_strong(ptr %t845)
  br label %xiao.fn.error
dynamic.binary.continue376:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t841, ptr %slot0
  br label %dynamic.if.merge371
dynamic.if.next370:
  br label %dynamic.if.merge371
dynamic.if.merge371:
  store %xiao.value zeroinitializer, ptr %t846
  %t847 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t846)
  %t848 = icmp eq i32 %t847, 0
  br i1 %t848, label %abi.ok379, label %abi.status.fail380
abi.status.fail380:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok379:
  %t849 = load %xiao.value, ptr %t846
  %t850 = extractvalue %xiao.value %t849, 0
  %t851 = icmp eq i32 %t850, 1
  br i1 %t851, label %dynamic.bool.ok381, label %xiao.fn.error
dynamic.bool.ok381:
  %t852 = extractvalue %xiao.value %t849, 1
  %t853 = trunc i64 %t852 to i1
  store %xiao.value %t849, ptr %t854
  call void @xiao_runtime_value_release_strong(ptr %t854)
  br i1 %t853, label %dynamic.if.then382, label %dynamic.if.next383
dynamic.if.then382:
  store %xiao.value zeroinitializer, ptr %t855
  %t856 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t855)
  %t857 = icmp eq i32 %t856, 0
  br i1 %t857, label %abi.ok385, label %abi.status.fail386
abi.status.fail386:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok385:
  %t858 = load %xiao.value, ptr %t855
  store %xiao.value zeroinitializer, ptr %t860
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t860, i64 30)
  %t859 = load %xiao.value, ptr %t860
  %t861 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes31, i64 0, i64 0
  %t862 = insertvalue %xiao.bytes zeroinitializer, ptr %t861, 0
  %t863 = insertvalue %xiao.bytes %t862, i64 3, 1
  store %xiao.bytes %t863, ptr %t864
  store %xiao.value %t858, ptr %t865
  store %xiao.value %t859, ptr %t866
  store %xiao.value zeroinitializer, ptr %t867
  %t868 = call i32 @xiao_runtime_value_binary(ptr %t864, ptr %t865, ptr %t866, ptr %t867)
  %t869 = icmp eq i32 %t868, 0
  br i1 %t869, label %abi.ok390, label %abi.status.fail391
abi.status.fail391:
  call i32 @xiao_runtime_error_attach_span(i64 1320, i64 1331)
  br label %dynamic.binary.fail388
abi.ok390:
  %t870 = load %xiao.value, ptr %t867
  store %xiao.value %t858, ptr %t871
  call void @xiao_runtime_value_release_strong(ptr %t871)
  store %xiao.value %t859, ptr %t872
  call void @xiao_runtime_value_release_strong(ptr %t872)
  br label %dynamic.binary.continue389
dynamic.binary.fail388:
  store %xiao.value %t859, ptr %t873
  call void @xiao_runtime_value_release_strong(ptr %t873)
  br label %dynamic.binary.left.fail387
dynamic.binary.left.fail387:
  store %xiao.value %t858, ptr %t874
  call void @xiao_runtime_value_release_strong(ptr %t874)
  br label %xiao.fn.error
dynamic.binary.continue389:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t870, ptr %slot0
  br label %dynamic.if.merge384
dynamic.if.next383:
  br label %dynamic.if.merge384
dynamic.if.merge384:
  store %xiao.value zeroinitializer, ptr %t875
  %t876 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t875)
  %t877 = icmp eq i32 %t876, 0
  br i1 %t877, label %abi.ok392, label %abi.status.fail393
abi.status.fail393:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok392:
  %t878 = load %xiao.value, ptr %t875
  %t879 = extractvalue %xiao.value %t878, 0
  %t880 = icmp eq i32 %t879, 1
  br i1 %t880, label %dynamic.bool.ok394, label %xiao.fn.error
dynamic.bool.ok394:
  %t881 = extractvalue %xiao.value %t878, 1
  %t882 = trunc i64 %t881 to i1
  store %xiao.value %t878, ptr %t883
  call void @xiao_runtime_value_release_strong(ptr %t883)
  br i1 %t882, label %dynamic.if.then395, label %dynamic.if.next396
dynamic.if.then395:
  store %xiao.value zeroinitializer, ptr %t884
  %t885 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t884)
  %t886 = icmp eq i32 %t885, 0
  br i1 %t886, label %abi.ok398, label %abi.status.fail399
abi.status.fail399:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok398:
  %t887 = load %xiao.value, ptr %t884
  store %xiao.value zeroinitializer, ptr %t889
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t889, i64 31)
  %t888 = load %xiao.value, ptr %t889
  %t890 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes32, i64 0, i64 0
  %t891 = insertvalue %xiao.bytes zeroinitializer, ptr %t890, 0
  %t892 = insertvalue %xiao.bytes %t891, i64 3, 1
  store %xiao.bytes %t892, ptr %t893
  store %xiao.value %t887, ptr %t894
  store %xiao.value %t888, ptr %t895
  store %xiao.value zeroinitializer, ptr %t896
  %t897 = call i32 @xiao_runtime_value_binary(ptr %t893, ptr %t894, ptr %t895, ptr %t896)
  %t898 = icmp eq i32 %t897, 0
  br i1 %t898, label %abi.ok403, label %abi.status.fail404
abi.status.fail404:
  call i32 @xiao_runtime_error_attach_span(i64 1363, i64 1374)
  br label %dynamic.binary.fail401
abi.ok403:
  %t899 = load %xiao.value, ptr %t896
  store %xiao.value %t887, ptr %t900
  call void @xiao_runtime_value_release_strong(ptr %t900)
  store %xiao.value %t888, ptr %t901
  call void @xiao_runtime_value_release_strong(ptr %t901)
  br label %dynamic.binary.continue402
dynamic.binary.fail401:
  store %xiao.value %t888, ptr %t902
  call void @xiao_runtime_value_release_strong(ptr %t902)
  br label %dynamic.binary.left.fail400
dynamic.binary.left.fail400:
  store %xiao.value %t887, ptr %t903
  call void @xiao_runtime_value_release_strong(ptr %t903)
  br label %xiao.fn.error
dynamic.binary.continue402:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t899, ptr %slot0
  br label %dynamic.if.merge397
dynamic.if.next396:
  br label %dynamic.if.merge397
dynamic.if.merge397:
  store %xiao.value zeroinitializer, ptr %t904
  %t905 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t904)
  %t906 = icmp eq i32 %t905, 0
  br i1 %t906, label %abi.ok405, label %abi.status.fail406
abi.status.fail406:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok405:
  %t907 = load %xiao.value, ptr %t904
  %t908 = extractvalue %xiao.value %t907, 0
  %t909 = icmp eq i32 %t908, 1
  br i1 %t909, label %dynamic.bool.ok407, label %xiao.fn.error
dynamic.bool.ok407:
  %t910 = extractvalue %xiao.value %t907, 1
  %t911 = trunc i64 %t910 to i1
  store %xiao.value %t907, ptr %t912
  call void @xiao_runtime_value_release_strong(ptr %t912)
  br i1 %t911, label %dynamic.if.then408, label %dynamic.if.next409
dynamic.if.then408:
  store %xiao.value zeroinitializer, ptr %t913
  %t914 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t913)
  %t915 = icmp eq i32 %t914, 0
  br i1 %t915, label %abi.ok411, label %abi.status.fail412
abi.status.fail412:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok411:
  %t916 = load %xiao.value, ptr %t913
  store %xiao.value zeroinitializer, ptr %t918
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t918, i64 32)
  %t917 = load %xiao.value, ptr %t918
  %t919 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes33, i64 0, i64 0
  %t920 = insertvalue %xiao.bytes zeroinitializer, ptr %t919, 0
  %t921 = insertvalue %xiao.bytes %t920, i64 3, 1
  store %xiao.bytes %t921, ptr %t922
  store %xiao.value %t916, ptr %t923
  store %xiao.value %t917, ptr %t924
  store %xiao.value zeroinitializer, ptr %t925
  %t926 = call i32 @xiao_runtime_value_binary(ptr %t922, ptr %t923, ptr %t924, ptr %t925)
  %t927 = icmp eq i32 %t926, 0
  br i1 %t927, label %abi.ok416, label %abi.status.fail417
abi.status.fail417:
  call i32 @xiao_runtime_error_attach_span(i64 1406, i64 1417)
  br label %dynamic.binary.fail414
abi.ok416:
  %t928 = load %xiao.value, ptr %t925
  store %xiao.value %t916, ptr %t929
  call void @xiao_runtime_value_release_strong(ptr %t929)
  store %xiao.value %t917, ptr %t930
  call void @xiao_runtime_value_release_strong(ptr %t930)
  br label %dynamic.binary.continue415
dynamic.binary.fail414:
  store %xiao.value %t917, ptr %t931
  call void @xiao_runtime_value_release_strong(ptr %t931)
  br label %dynamic.binary.left.fail413
dynamic.binary.left.fail413:
  store %xiao.value %t916, ptr %t932
  call void @xiao_runtime_value_release_strong(ptr %t932)
  br label %xiao.fn.error
dynamic.binary.continue415:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t928, ptr %slot0
  br label %dynamic.if.merge410
dynamic.if.next409:
  br label %dynamic.if.merge410
dynamic.if.merge410:
  store %xiao.value zeroinitializer, ptr %t933
  %t934 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t933)
  %t935 = icmp eq i32 %t934, 0
  br i1 %t935, label %abi.ok418, label %abi.status.fail419
abi.status.fail419:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok418:
  %t936 = load %xiao.value, ptr %t933
  %t937 = extractvalue %xiao.value %t936, 0
  %t938 = icmp eq i32 %t937, 1
  br i1 %t938, label %dynamic.bool.ok420, label %xiao.fn.error
dynamic.bool.ok420:
  %t939 = extractvalue %xiao.value %t936, 1
  %t940 = trunc i64 %t939 to i1
  store %xiao.value %t936, ptr %t941
  call void @xiao_runtime_value_release_strong(ptr %t941)
  br i1 %t940, label %dynamic.if.then421, label %dynamic.if.next422
dynamic.if.then421:
  store %xiao.value zeroinitializer, ptr %t942
  %t943 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t942)
  %t944 = icmp eq i32 %t943, 0
  br i1 %t944, label %abi.ok424, label %abi.status.fail425
abi.status.fail425:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok424:
  %t945 = load %xiao.value, ptr %t942
  store %xiao.value zeroinitializer, ptr %t947
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t947, i64 33)
  %t946 = load %xiao.value, ptr %t947
  %t948 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes34, i64 0, i64 0
  %t949 = insertvalue %xiao.bytes zeroinitializer, ptr %t948, 0
  %t950 = insertvalue %xiao.bytes %t949, i64 3, 1
  store %xiao.bytes %t950, ptr %t951
  store %xiao.value %t945, ptr %t952
  store %xiao.value %t946, ptr %t953
  store %xiao.value zeroinitializer, ptr %t954
  %t955 = call i32 @xiao_runtime_value_binary(ptr %t951, ptr %t952, ptr %t953, ptr %t954)
  %t956 = icmp eq i32 %t955, 0
  br i1 %t956, label %abi.ok429, label %abi.status.fail430
abi.status.fail430:
  call i32 @xiao_runtime_error_attach_span(i64 1449, i64 1460)
  br label %dynamic.binary.fail427
abi.ok429:
  %t957 = load %xiao.value, ptr %t954
  store %xiao.value %t945, ptr %t958
  call void @xiao_runtime_value_release_strong(ptr %t958)
  store %xiao.value %t946, ptr %t959
  call void @xiao_runtime_value_release_strong(ptr %t959)
  br label %dynamic.binary.continue428
dynamic.binary.fail427:
  store %xiao.value %t946, ptr %t960
  call void @xiao_runtime_value_release_strong(ptr %t960)
  br label %dynamic.binary.left.fail426
dynamic.binary.left.fail426:
  store %xiao.value %t945, ptr %t961
  call void @xiao_runtime_value_release_strong(ptr %t961)
  br label %xiao.fn.error
dynamic.binary.continue428:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t957, ptr %slot0
  br label %dynamic.if.merge423
dynamic.if.next422:
  br label %dynamic.if.merge423
dynamic.if.merge423:
  store %xiao.value zeroinitializer, ptr %t962
  %t963 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t962)
  %t964 = icmp eq i32 %t963, 0
  br i1 %t964, label %abi.ok431, label %abi.status.fail432
abi.status.fail432:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok431:
  %t965 = load %xiao.value, ptr %t962
  %t966 = extractvalue %xiao.value %t965, 0
  %t967 = icmp eq i32 %t966, 1
  br i1 %t967, label %dynamic.bool.ok433, label %xiao.fn.error
dynamic.bool.ok433:
  %t968 = extractvalue %xiao.value %t965, 1
  %t969 = trunc i64 %t968 to i1
  store %xiao.value %t965, ptr %t970
  call void @xiao_runtime_value_release_strong(ptr %t970)
  br i1 %t969, label %dynamic.if.then434, label %dynamic.if.next435
dynamic.if.then434:
  store %xiao.value zeroinitializer, ptr %t971
  %t972 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t971)
  %t973 = icmp eq i32 %t972, 0
  br i1 %t973, label %abi.ok437, label %abi.status.fail438
abi.status.fail438:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok437:
  %t974 = load %xiao.value, ptr %t971
  store %xiao.value zeroinitializer, ptr %t976
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t976, i64 34)
  %t975 = load %xiao.value, ptr %t976
  %t977 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes35, i64 0, i64 0
  %t978 = insertvalue %xiao.bytes zeroinitializer, ptr %t977, 0
  %t979 = insertvalue %xiao.bytes %t978, i64 3, 1
  store %xiao.bytes %t979, ptr %t980
  store %xiao.value %t974, ptr %t981
  store %xiao.value %t975, ptr %t982
  store %xiao.value zeroinitializer, ptr %t983
  %t984 = call i32 @xiao_runtime_value_binary(ptr %t980, ptr %t981, ptr %t982, ptr %t983)
  %t985 = icmp eq i32 %t984, 0
  br i1 %t985, label %abi.ok442, label %abi.status.fail443
abi.status.fail443:
  call i32 @xiao_runtime_error_attach_span(i64 1492, i64 1503)
  br label %dynamic.binary.fail440
abi.ok442:
  %t986 = load %xiao.value, ptr %t983
  store %xiao.value %t974, ptr %t987
  call void @xiao_runtime_value_release_strong(ptr %t987)
  store %xiao.value %t975, ptr %t988
  call void @xiao_runtime_value_release_strong(ptr %t988)
  br label %dynamic.binary.continue441
dynamic.binary.fail440:
  store %xiao.value %t975, ptr %t989
  call void @xiao_runtime_value_release_strong(ptr %t989)
  br label %dynamic.binary.left.fail439
dynamic.binary.left.fail439:
  store %xiao.value %t974, ptr %t990
  call void @xiao_runtime_value_release_strong(ptr %t990)
  br label %xiao.fn.error
dynamic.binary.continue441:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t986, ptr %slot0
  br label %dynamic.if.merge436
dynamic.if.next435:
  br label %dynamic.if.merge436
dynamic.if.merge436:
  store %xiao.value zeroinitializer, ptr %t991
  %t992 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t991)
  %t993 = icmp eq i32 %t992, 0
  br i1 %t993, label %abi.ok444, label %abi.status.fail445
abi.status.fail445:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok444:
  %t994 = load %xiao.value, ptr %t991
  %t995 = extractvalue %xiao.value %t994, 0
  %t996 = icmp eq i32 %t995, 1
  br i1 %t996, label %dynamic.bool.ok446, label %xiao.fn.error
dynamic.bool.ok446:
  %t997 = extractvalue %xiao.value %t994, 1
  %t998 = trunc i64 %t997 to i1
  store %xiao.value %t994, ptr %t999
  call void @xiao_runtime_value_release_strong(ptr %t999)
  br i1 %t998, label %dynamic.if.then447, label %dynamic.if.next448
dynamic.if.then447:
  store %xiao.value zeroinitializer, ptr %t1000
  %t1001 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1000)
  %t1002 = icmp eq i32 %t1001, 0
  br i1 %t1002, label %abi.ok450, label %abi.status.fail451
abi.status.fail451:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok450:
  %t1003 = load %xiao.value, ptr %t1000
  store %xiao.value zeroinitializer, ptr %t1005
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1005, i64 35)
  %t1004 = load %xiao.value, ptr %t1005
  %t1006 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes36, i64 0, i64 0
  %t1007 = insertvalue %xiao.bytes zeroinitializer, ptr %t1006, 0
  %t1008 = insertvalue %xiao.bytes %t1007, i64 3, 1
  store %xiao.bytes %t1008, ptr %t1009
  store %xiao.value %t1003, ptr %t1010
  store %xiao.value %t1004, ptr %t1011
  store %xiao.value zeroinitializer, ptr %t1012
  %t1013 = call i32 @xiao_runtime_value_binary(ptr %t1009, ptr %t1010, ptr %t1011, ptr %t1012)
  %t1014 = icmp eq i32 %t1013, 0
  br i1 %t1014, label %abi.ok455, label %abi.status.fail456
abi.status.fail456:
  call i32 @xiao_runtime_error_attach_span(i64 1535, i64 1546)
  br label %dynamic.binary.fail453
abi.ok455:
  %t1015 = load %xiao.value, ptr %t1012
  store %xiao.value %t1003, ptr %t1016
  call void @xiao_runtime_value_release_strong(ptr %t1016)
  store %xiao.value %t1004, ptr %t1017
  call void @xiao_runtime_value_release_strong(ptr %t1017)
  br label %dynamic.binary.continue454
dynamic.binary.fail453:
  store %xiao.value %t1004, ptr %t1018
  call void @xiao_runtime_value_release_strong(ptr %t1018)
  br label %dynamic.binary.left.fail452
dynamic.binary.left.fail452:
  store %xiao.value %t1003, ptr %t1019
  call void @xiao_runtime_value_release_strong(ptr %t1019)
  br label %xiao.fn.error
dynamic.binary.continue454:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1015, ptr %slot0
  br label %dynamic.if.merge449
dynamic.if.next448:
  br label %dynamic.if.merge449
dynamic.if.merge449:
  store %xiao.value zeroinitializer, ptr %t1020
  %t1021 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1020)
  %t1022 = icmp eq i32 %t1021, 0
  br i1 %t1022, label %abi.ok457, label %abi.status.fail458
abi.status.fail458:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok457:
  %t1023 = load %xiao.value, ptr %t1020
  %t1024 = extractvalue %xiao.value %t1023, 0
  %t1025 = icmp eq i32 %t1024, 1
  br i1 %t1025, label %dynamic.bool.ok459, label %xiao.fn.error
dynamic.bool.ok459:
  %t1026 = extractvalue %xiao.value %t1023, 1
  %t1027 = trunc i64 %t1026 to i1
  store %xiao.value %t1023, ptr %t1028
  call void @xiao_runtime_value_release_strong(ptr %t1028)
  br i1 %t1027, label %dynamic.if.then460, label %dynamic.if.next461
dynamic.if.then460:
  store %xiao.value zeroinitializer, ptr %t1029
  %t1030 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1029)
  %t1031 = icmp eq i32 %t1030, 0
  br i1 %t1031, label %abi.ok463, label %abi.status.fail464
abi.status.fail464:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok463:
  %t1032 = load %xiao.value, ptr %t1029
  store %xiao.value zeroinitializer, ptr %t1034
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1034, i64 36)
  %t1033 = load %xiao.value, ptr %t1034
  %t1035 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes37, i64 0, i64 0
  %t1036 = insertvalue %xiao.bytes zeroinitializer, ptr %t1035, 0
  %t1037 = insertvalue %xiao.bytes %t1036, i64 3, 1
  store %xiao.bytes %t1037, ptr %t1038
  store %xiao.value %t1032, ptr %t1039
  store %xiao.value %t1033, ptr %t1040
  store %xiao.value zeroinitializer, ptr %t1041
  %t1042 = call i32 @xiao_runtime_value_binary(ptr %t1038, ptr %t1039, ptr %t1040, ptr %t1041)
  %t1043 = icmp eq i32 %t1042, 0
  br i1 %t1043, label %abi.ok468, label %abi.status.fail469
abi.status.fail469:
  call i32 @xiao_runtime_error_attach_span(i64 1578, i64 1589)
  br label %dynamic.binary.fail466
abi.ok468:
  %t1044 = load %xiao.value, ptr %t1041
  store %xiao.value %t1032, ptr %t1045
  call void @xiao_runtime_value_release_strong(ptr %t1045)
  store %xiao.value %t1033, ptr %t1046
  call void @xiao_runtime_value_release_strong(ptr %t1046)
  br label %dynamic.binary.continue467
dynamic.binary.fail466:
  store %xiao.value %t1033, ptr %t1047
  call void @xiao_runtime_value_release_strong(ptr %t1047)
  br label %dynamic.binary.left.fail465
dynamic.binary.left.fail465:
  store %xiao.value %t1032, ptr %t1048
  call void @xiao_runtime_value_release_strong(ptr %t1048)
  br label %xiao.fn.error
dynamic.binary.continue467:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1044, ptr %slot0
  br label %dynamic.if.merge462
dynamic.if.next461:
  br label %dynamic.if.merge462
dynamic.if.merge462:
  store %xiao.value zeroinitializer, ptr %t1049
  %t1050 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1049)
  %t1051 = icmp eq i32 %t1050, 0
  br i1 %t1051, label %abi.ok470, label %abi.status.fail471
abi.status.fail471:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok470:
  %t1052 = load %xiao.value, ptr %t1049
  %t1053 = extractvalue %xiao.value %t1052, 0
  %t1054 = icmp eq i32 %t1053, 1
  br i1 %t1054, label %dynamic.bool.ok472, label %xiao.fn.error
dynamic.bool.ok472:
  %t1055 = extractvalue %xiao.value %t1052, 1
  %t1056 = trunc i64 %t1055 to i1
  store %xiao.value %t1052, ptr %t1057
  call void @xiao_runtime_value_release_strong(ptr %t1057)
  br i1 %t1056, label %dynamic.if.then473, label %dynamic.if.next474
dynamic.if.then473:
  store %xiao.value zeroinitializer, ptr %t1058
  %t1059 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1058)
  %t1060 = icmp eq i32 %t1059, 0
  br i1 %t1060, label %abi.ok476, label %abi.status.fail477
abi.status.fail477:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok476:
  %t1061 = load %xiao.value, ptr %t1058
  store %xiao.value zeroinitializer, ptr %t1063
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1063, i64 37)
  %t1062 = load %xiao.value, ptr %t1063
  %t1064 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes38, i64 0, i64 0
  %t1065 = insertvalue %xiao.bytes zeroinitializer, ptr %t1064, 0
  %t1066 = insertvalue %xiao.bytes %t1065, i64 3, 1
  store %xiao.bytes %t1066, ptr %t1067
  store %xiao.value %t1061, ptr %t1068
  store %xiao.value %t1062, ptr %t1069
  store %xiao.value zeroinitializer, ptr %t1070
  %t1071 = call i32 @xiao_runtime_value_binary(ptr %t1067, ptr %t1068, ptr %t1069, ptr %t1070)
  %t1072 = icmp eq i32 %t1071, 0
  br i1 %t1072, label %abi.ok481, label %abi.status.fail482
abi.status.fail482:
  call i32 @xiao_runtime_error_attach_span(i64 1621, i64 1632)
  br label %dynamic.binary.fail479
abi.ok481:
  %t1073 = load %xiao.value, ptr %t1070
  store %xiao.value %t1061, ptr %t1074
  call void @xiao_runtime_value_release_strong(ptr %t1074)
  store %xiao.value %t1062, ptr %t1075
  call void @xiao_runtime_value_release_strong(ptr %t1075)
  br label %dynamic.binary.continue480
dynamic.binary.fail479:
  store %xiao.value %t1062, ptr %t1076
  call void @xiao_runtime_value_release_strong(ptr %t1076)
  br label %dynamic.binary.left.fail478
dynamic.binary.left.fail478:
  store %xiao.value %t1061, ptr %t1077
  call void @xiao_runtime_value_release_strong(ptr %t1077)
  br label %xiao.fn.error
dynamic.binary.continue480:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1073, ptr %slot0
  br label %dynamic.if.merge475
dynamic.if.next474:
  br label %dynamic.if.merge475
dynamic.if.merge475:
  store %xiao.value zeroinitializer, ptr %t1078
  %t1079 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1078)
  %t1080 = icmp eq i32 %t1079, 0
  br i1 %t1080, label %abi.ok483, label %abi.status.fail484
abi.status.fail484:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok483:
  %t1081 = load %xiao.value, ptr %t1078
  %t1082 = extractvalue %xiao.value %t1081, 0
  %t1083 = icmp eq i32 %t1082, 1
  br i1 %t1083, label %dynamic.bool.ok485, label %xiao.fn.error
dynamic.bool.ok485:
  %t1084 = extractvalue %xiao.value %t1081, 1
  %t1085 = trunc i64 %t1084 to i1
  store %xiao.value %t1081, ptr %t1086
  call void @xiao_runtime_value_release_strong(ptr %t1086)
  br i1 %t1085, label %dynamic.if.then486, label %dynamic.if.next487
dynamic.if.then486:
  store %xiao.value zeroinitializer, ptr %t1087
  %t1088 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1087)
  %t1089 = icmp eq i32 %t1088, 0
  br i1 %t1089, label %abi.ok489, label %abi.status.fail490
abi.status.fail490:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok489:
  %t1090 = load %xiao.value, ptr %t1087
  store %xiao.value zeroinitializer, ptr %t1092
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1092, i64 38)
  %t1091 = load %xiao.value, ptr %t1092
  %t1093 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes39, i64 0, i64 0
  %t1094 = insertvalue %xiao.bytes zeroinitializer, ptr %t1093, 0
  %t1095 = insertvalue %xiao.bytes %t1094, i64 3, 1
  store %xiao.bytes %t1095, ptr %t1096
  store %xiao.value %t1090, ptr %t1097
  store %xiao.value %t1091, ptr %t1098
  store %xiao.value zeroinitializer, ptr %t1099
  %t1100 = call i32 @xiao_runtime_value_binary(ptr %t1096, ptr %t1097, ptr %t1098, ptr %t1099)
  %t1101 = icmp eq i32 %t1100, 0
  br i1 %t1101, label %abi.ok494, label %abi.status.fail495
abi.status.fail495:
  call i32 @xiao_runtime_error_attach_span(i64 1664, i64 1675)
  br label %dynamic.binary.fail492
abi.ok494:
  %t1102 = load %xiao.value, ptr %t1099
  store %xiao.value %t1090, ptr %t1103
  call void @xiao_runtime_value_release_strong(ptr %t1103)
  store %xiao.value %t1091, ptr %t1104
  call void @xiao_runtime_value_release_strong(ptr %t1104)
  br label %dynamic.binary.continue493
dynamic.binary.fail492:
  store %xiao.value %t1091, ptr %t1105
  call void @xiao_runtime_value_release_strong(ptr %t1105)
  br label %dynamic.binary.left.fail491
dynamic.binary.left.fail491:
  store %xiao.value %t1090, ptr %t1106
  call void @xiao_runtime_value_release_strong(ptr %t1106)
  br label %xiao.fn.error
dynamic.binary.continue493:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1102, ptr %slot0
  br label %dynamic.if.merge488
dynamic.if.next487:
  br label %dynamic.if.merge488
dynamic.if.merge488:
  store %xiao.value zeroinitializer, ptr %t1107
  %t1108 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1107)
  %t1109 = icmp eq i32 %t1108, 0
  br i1 %t1109, label %abi.ok496, label %abi.status.fail497
abi.status.fail497:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok496:
  %t1110 = load %xiao.value, ptr %t1107
  %t1111 = extractvalue %xiao.value %t1110, 0
  %t1112 = icmp eq i32 %t1111, 1
  br i1 %t1112, label %dynamic.bool.ok498, label %xiao.fn.error
dynamic.bool.ok498:
  %t1113 = extractvalue %xiao.value %t1110, 1
  %t1114 = trunc i64 %t1113 to i1
  store %xiao.value %t1110, ptr %t1115
  call void @xiao_runtime_value_release_strong(ptr %t1115)
  br i1 %t1114, label %dynamic.if.then499, label %dynamic.if.next500
dynamic.if.then499:
  store %xiao.value zeroinitializer, ptr %t1116
  %t1117 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1116)
  %t1118 = icmp eq i32 %t1117, 0
  br i1 %t1118, label %abi.ok502, label %abi.status.fail503
abi.status.fail503:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok502:
  %t1119 = load %xiao.value, ptr %t1116
  store %xiao.value zeroinitializer, ptr %t1121
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1121, i64 39)
  %t1120 = load %xiao.value, ptr %t1121
  %t1122 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes40, i64 0, i64 0
  %t1123 = insertvalue %xiao.bytes zeroinitializer, ptr %t1122, 0
  %t1124 = insertvalue %xiao.bytes %t1123, i64 3, 1
  store %xiao.bytes %t1124, ptr %t1125
  store %xiao.value %t1119, ptr %t1126
  store %xiao.value %t1120, ptr %t1127
  store %xiao.value zeroinitializer, ptr %t1128
  %t1129 = call i32 @xiao_runtime_value_binary(ptr %t1125, ptr %t1126, ptr %t1127, ptr %t1128)
  %t1130 = icmp eq i32 %t1129, 0
  br i1 %t1130, label %abi.ok507, label %abi.status.fail508
abi.status.fail508:
  call i32 @xiao_runtime_error_attach_span(i64 1707, i64 1718)
  br label %dynamic.binary.fail505
abi.ok507:
  %t1131 = load %xiao.value, ptr %t1128
  store %xiao.value %t1119, ptr %t1132
  call void @xiao_runtime_value_release_strong(ptr %t1132)
  store %xiao.value %t1120, ptr %t1133
  call void @xiao_runtime_value_release_strong(ptr %t1133)
  br label %dynamic.binary.continue506
dynamic.binary.fail505:
  store %xiao.value %t1120, ptr %t1134
  call void @xiao_runtime_value_release_strong(ptr %t1134)
  br label %dynamic.binary.left.fail504
dynamic.binary.left.fail504:
  store %xiao.value %t1119, ptr %t1135
  call void @xiao_runtime_value_release_strong(ptr %t1135)
  br label %xiao.fn.error
dynamic.binary.continue506:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1131, ptr %slot0
  br label %dynamic.if.merge501
dynamic.if.next500:
  br label %dynamic.if.merge501
dynamic.if.merge501:
  store %xiao.value zeroinitializer, ptr %t1136
  %t1137 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1136)
  %t1138 = icmp eq i32 %t1137, 0
  br i1 %t1138, label %abi.ok509, label %abi.status.fail510
abi.status.fail510:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok509:
  %t1139 = load %xiao.value, ptr %t1136
  %t1140 = extractvalue %xiao.value %t1139, 0
  %t1141 = icmp eq i32 %t1140, 1
  br i1 %t1141, label %dynamic.bool.ok511, label %xiao.fn.error
dynamic.bool.ok511:
  %t1142 = extractvalue %xiao.value %t1139, 1
  %t1143 = trunc i64 %t1142 to i1
  store %xiao.value %t1139, ptr %t1144
  call void @xiao_runtime_value_release_strong(ptr %t1144)
  br i1 %t1143, label %dynamic.if.then512, label %dynamic.if.next513
dynamic.if.then512:
  store %xiao.value zeroinitializer, ptr %t1145
  %t1146 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1145)
  %t1147 = icmp eq i32 %t1146, 0
  br i1 %t1147, label %abi.ok515, label %abi.status.fail516
abi.status.fail516:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok515:
  %t1148 = load %xiao.value, ptr %t1145
  store %xiao.value zeroinitializer, ptr %t1150
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1150, i64 40)
  %t1149 = load %xiao.value, ptr %t1150
  %t1151 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes41, i64 0, i64 0
  %t1152 = insertvalue %xiao.bytes zeroinitializer, ptr %t1151, 0
  %t1153 = insertvalue %xiao.bytes %t1152, i64 3, 1
  store %xiao.bytes %t1153, ptr %t1154
  store %xiao.value %t1148, ptr %t1155
  store %xiao.value %t1149, ptr %t1156
  store %xiao.value zeroinitializer, ptr %t1157
  %t1158 = call i32 @xiao_runtime_value_binary(ptr %t1154, ptr %t1155, ptr %t1156, ptr %t1157)
  %t1159 = icmp eq i32 %t1158, 0
  br i1 %t1159, label %abi.ok520, label %abi.status.fail521
abi.status.fail521:
  call i32 @xiao_runtime_error_attach_span(i64 1750, i64 1761)
  br label %dynamic.binary.fail518
abi.ok520:
  %t1160 = load %xiao.value, ptr %t1157
  store %xiao.value %t1148, ptr %t1161
  call void @xiao_runtime_value_release_strong(ptr %t1161)
  store %xiao.value %t1149, ptr %t1162
  call void @xiao_runtime_value_release_strong(ptr %t1162)
  br label %dynamic.binary.continue519
dynamic.binary.fail518:
  store %xiao.value %t1149, ptr %t1163
  call void @xiao_runtime_value_release_strong(ptr %t1163)
  br label %dynamic.binary.left.fail517
dynamic.binary.left.fail517:
  store %xiao.value %t1148, ptr %t1164
  call void @xiao_runtime_value_release_strong(ptr %t1164)
  br label %xiao.fn.error
dynamic.binary.continue519:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1160, ptr %slot0
  br label %dynamic.if.merge514
dynamic.if.next513:
  br label %dynamic.if.merge514
dynamic.if.merge514:
  store %xiao.value zeroinitializer, ptr %t1165
  %t1166 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1165)
  %t1167 = icmp eq i32 %t1166, 0
  br i1 %t1167, label %abi.ok522, label %abi.status.fail523
abi.status.fail523:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok522:
  %t1168 = load %xiao.value, ptr %t1165
  %t1169 = extractvalue %xiao.value %t1168, 0
  %t1170 = icmp eq i32 %t1169, 1
  br i1 %t1170, label %dynamic.bool.ok524, label %xiao.fn.error
dynamic.bool.ok524:
  %t1171 = extractvalue %xiao.value %t1168, 1
  %t1172 = trunc i64 %t1171 to i1
  store %xiao.value %t1168, ptr %t1173
  call void @xiao_runtime_value_release_strong(ptr %t1173)
  br i1 %t1172, label %dynamic.if.then525, label %dynamic.if.next526
dynamic.if.then525:
  store %xiao.value zeroinitializer, ptr %t1174
  %t1175 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1174)
  %t1176 = icmp eq i32 %t1175, 0
  br i1 %t1176, label %abi.ok528, label %abi.status.fail529
abi.status.fail529:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok528:
  %t1177 = load %xiao.value, ptr %t1174
  store %xiao.value zeroinitializer, ptr %t1179
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1179, i64 41)
  %t1178 = load %xiao.value, ptr %t1179
  %t1180 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes42, i64 0, i64 0
  %t1181 = insertvalue %xiao.bytes zeroinitializer, ptr %t1180, 0
  %t1182 = insertvalue %xiao.bytes %t1181, i64 3, 1
  store %xiao.bytes %t1182, ptr %t1183
  store %xiao.value %t1177, ptr %t1184
  store %xiao.value %t1178, ptr %t1185
  store %xiao.value zeroinitializer, ptr %t1186
  %t1187 = call i32 @xiao_runtime_value_binary(ptr %t1183, ptr %t1184, ptr %t1185, ptr %t1186)
  %t1188 = icmp eq i32 %t1187, 0
  br i1 %t1188, label %abi.ok533, label %abi.status.fail534
abi.status.fail534:
  call i32 @xiao_runtime_error_attach_span(i64 1793, i64 1804)
  br label %dynamic.binary.fail531
abi.ok533:
  %t1189 = load %xiao.value, ptr %t1186
  store %xiao.value %t1177, ptr %t1190
  call void @xiao_runtime_value_release_strong(ptr %t1190)
  store %xiao.value %t1178, ptr %t1191
  call void @xiao_runtime_value_release_strong(ptr %t1191)
  br label %dynamic.binary.continue532
dynamic.binary.fail531:
  store %xiao.value %t1178, ptr %t1192
  call void @xiao_runtime_value_release_strong(ptr %t1192)
  br label %dynamic.binary.left.fail530
dynamic.binary.left.fail530:
  store %xiao.value %t1177, ptr %t1193
  call void @xiao_runtime_value_release_strong(ptr %t1193)
  br label %xiao.fn.error
dynamic.binary.continue532:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1189, ptr %slot0
  br label %dynamic.if.merge527
dynamic.if.next526:
  br label %dynamic.if.merge527
dynamic.if.merge527:
  store %xiao.value zeroinitializer, ptr %t1194
  %t1195 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1194)
  %t1196 = icmp eq i32 %t1195, 0
  br i1 %t1196, label %abi.ok535, label %abi.status.fail536
abi.status.fail536:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok535:
  %t1197 = load %xiao.value, ptr %t1194
  %t1198 = extractvalue %xiao.value %t1197, 0
  %t1199 = icmp eq i32 %t1198, 1
  br i1 %t1199, label %dynamic.bool.ok537, label %xiao.fn.error
dynamic.bool.ok537:
  %t1200 = extractvalue %xiao.value %t1197, 1
  %t1201 = trunc i64 %t1200 to i1
  store %xiao.value %t1197, ptr %t1202
  call void @xiao_runtime_value_release_strong(ptr %t1202)
  br i1 %t1201, label %dynamic.if.then538, label %dynamic.if.next539
dynamic.if.then538:
  store %xiao.value zeroinitializer, ptr %t1203
  %t1204 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1203)
  %t1205 = icmp eq i32 %t1204, 0
  br i1 %t1205, label %abi.ok541, label %abi.status.fail542
abi.status.fail542:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok541:
  %t1206 = load %xiao.value, ptr %t1203
  store %xiao.value zeroinitializer, ptr %t1208
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1208, i64 42)
  %t1207 = load %xiao.value, ptr %t1208
  %t1209 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes43, i64 0, i64 0
  %t1210 = insertvalue %xiao.bytes zeroinitializer, ptr %t1209, 0
  %t1211 = insertvalue %xiao.bytes %t1210, i64 3, 1
  store %xiao.bytes %t1211, ptr %t1212
  store %xiao.value %t1206, ptr %t1213
  store %xiao.value %t1207, ptr %t1214
  store %xiao.value zeroinitializer, ptr %t1215
  %t1216 = call i32 @xiao_runtime_value_binary(ptr %t1212, ptr %t1213, ptr %t1214, ptr %t1215)
  %t1217 = icmp eq i32 %t1216, 0
  br i1 %t1217, label %abi.ok546, label %abi.status.fail547
abi.status.fail547:
  call i32 @xiao_runtime_error_attach_span(i64 1836, i64 1847)
  br label %dynamic.binary.fail544
abi.ok546:
  %t1218 = load %xiao.value, ptr %t1215
  store %xiao.value %t1206, ptr %t1219
  call void @xiao_runtime_value_release_strong(ptr %t1219)
  store %xiao.value %t1207, ptr %t1220
  call void @xiao_runtime_value_release_strong(ptr %t1220)
  br label %dynamic.binary.continue545
dynamic.binary.fail544:
  store %xiao.value %t1207, ptr %t1221
  call void @xiao_runtime_value_release_strong(ptr %t1221)
  br label %dynamic.binary.left.fail543
dynamic.binary.left.fail543:
  store %xiao.value %t1206, ptr %t1222
  call void @xiao_runtime_value_release_strong(ptr %t1222)
  br label %xiao.fn.error
dynamic.binary.continue545:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1218, ptr %slot0
  br label %dynamic.if.merge540
dynamic.if.next539:
  br label %dynamic.if.merge540
dynamic.if.merge540:
  store %xiao.value zeroinitializer, ptr %t1223
  %t1224 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1223)
  %t1225 = icmp eq i32 %t1224, 0
  br i1 %t1225, label %abi.ok548, label %abi.status.fail549
abi.status.fail549:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok548:
  %t1226 = load %xiao.value, ptr %t1223
  %t1227 = extractvalue %xiao.value %t1226, 0
  %t1228 = icmp eq i32 %t1227, 1
  br i1 %t1228, label %dynamic.bool.ok550, label %xiao.fn.error
dynamic.bool.ok550:
  %t1229 = extractvalue %xiao.value %t1226, 1
  %t1230 = trunc i64 %t1229 to i1
  store %xiao.value %t1226, ptr %t1231
  call void @xiao_runtime_value_release_strong(ptr %t1231)
  br i1 %t1230, label %dynamic.if.then551, label %dynamic.if.next552
dynamic.if.then551:
  store %xiao.value zeroinitializer, ptr %t1232
  %t1233 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1232)
  %t1234 = icmp eq i32 %t1233, 0
  br i1 %t1234, label %abi.ok554, label %abi.status.fail555
abi.status.fail555:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok554:
  %t1235 = load %xiao.value, ptr %t1232
  store %xiao.value zeroinitializer, ptr %t1237
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1237, i64 43)
  %t1236 = load %xiao.value, ptr %t1237
  %t1238 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes44, i64 0, i64 0
  %t1239 = insertvalue %xiao.bytes zeroinitializer, ptr %t1238, 0
  %t1240 = insertvalue %xiao.bytes %t1239, i64 3, 1
  store %xiao.bytes %t1240, ptr %t1241
  store %xiao.value %t1235, ptr %t1242
  store %xiao.value %t1236, ptr %t1243
  store %xiao.value zeroinitializer, ptr %t1244
  %t1245 = call i32 @xiao_runtime_value_binary(ptr %t1241, ptr %t1242, ptr %t1243, ptr %t1244)
  %t1246 = icmp eq i32 %t1245, 0
  br i1 %t1246, label %abi.ok559, label %abi.status.fail560
abi.status.fail560:
  call i32 @xiao_runtime_error_attach_span(i64 1879, i64 1890)
  br label %dynamic.binary.fail557
abi.ok559:
  %t1247 = load %xiao.value, ptr %t1244
  store %xiao.value %t1235, ptr %t1248
  call void @xiao_runtime_value_release_strong(ptr %t1248)
  store %xiao.value %t1236, ptr %t1249
  call void @xiao_runtime_value_release_strong(ptr %t1249)
  br label %dynamic.binary.continue558
dynamic.binary.fail557:
  store %xiao.value %t1236, ptr %t1250
  call void @xiao_runtime_value_release_strong(ptr %t1250)
  br label %dynamic.binary.left.fail556
dynamic.binary.left.fail556:
  store %xiao.value %t1235, ptr %t1251
  call void @xiao_runtime_value_release_strong(ptr %t1251)
  br label %xiao.fn.error
dynamic.binary.continue558:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1247, ptr %slot0
  br label %dynamic.if.merge553
dynamic.if.next552:
  br label %dynamic.if.merge553
dynamic.if.merge553:
  store %xiao.value zeroinitializer, ptr %t1252
  %t1253 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1252)
  %t1254 = icmp eq i32 %t1253, 0
  br i1 %t1254, label %abi.ok561, label %abi.status.fail562
abi.status.fail562:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok561:
  %t1255 = load %xiao.value, ptr %t1252
  %t1256 = extractvalue %xiao.value %t1255, 0
  %t1257 = icmp eq i32 %t1256, 1
  br i1 %t1257, label %dynamic.bool.ok563, label %xiao.fn.error
dynamic.bool.ok563:
  %t1258 = extractvalue %xiao.value %t1255, 1
  %t1259 = trunc i64 %t1258 to i1
  store %xiao.value %t1255, ptr %t1260
  call void @xiao_runtime_value_release_strong(ptr %t1260)
  br i1 %t1259, label %dynamic.if.then564, label %dynamic.if.next565
dynamic.if.then564:
  store %xiao.value zeroinitializer, ptr %t1261
  %t1262 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1261)
  %t1263 = icmp eq i32 %t1262, 0
  br i1 %t1263, label %abi.ok567, label %abi.status.fail568
abi.status.fail568:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok567:
  %t1264 = load %xiao.value, ptr %t1261
  store %xiao.value zeroinitializer, ptr %t1266
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1266, i64 44)
  %t1265 = load %xiao.value, ptr %t1266
  %t1267 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes45, i64 0, i64 0
  %t1268 = insertvalue %xiao.bytes zeroinitializer, ptr %t1267, 0
  %t1269 = insertvalue %xiao.bytes %t1268, i64 3, 1
  store %xiao.bytes %t1269, ptr %t1270
  store %xiao.value %t1264, ptr %t1271
  store %xiao.value %t1265, ptr %t1272
  store %xiao.value zeroinitializer, ptr %t1273
  %t1274 = call i32 @xiao_runtime_value_binary(ptr %t1270, ptr %t1271, ptr %t1272, ptr %t1273)
  %t1275 = icmp eq i32 %t1274, 0
  br i1 %t1275, label %abi.ok572, label %abi.status.fail573
abi.status.fail573:
  call i32 @xiao_runtime_error_attach_span(i64 1922, i64 1933)
  br label %dynamic.binary.fail570
abi.ok572:
  %t1276 = load %xiao.value, ptr %t1273
  store %xiao.value %t1264, ptr %t1277
  call void @xiao_runtime_value_release_strong(ptr %t1277)
  store %xiao.value %t1265, ptr %t1278
  call void @xiao_runtime_value_release_strong(ptr %t1278)
  br label %dynamic.binary.continue571
dynamic.binary.fail570:
  store %xiao.value %t1265, ptr %t1279
  call void @xiao_runtime_value_release_strong(ptr %t1279)
  br label %dynamic.binary.left.fail569
dynamic.binary.left.fail569:
  store %xiao.value %t1264, ptr %t1280
  call void @xiao_runtime_value_release_strong(ptr %t1280)
  br label %xiao.fn.error
dynamic.binary.continue571:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1276, ptr %slot0
  br label %dynamic.if.merge566
dynamic.if.next565:
  br label %dynamic.if.merge566
dynamic.if.merge566:
  store %xiao.value zeroinitializer, ptr %t1281
  %t1282 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1281)
  %t1283 = icmp eq i32 %t1282, 0
  br i1 %t1283, label %abi.ok574, label %abi.status.fail575
abi.status.fail575:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok574:
  %t1284 = load %xiao.value, ptr %t1281
  %t1285 = extractvalue %xiao.value %t1284, 0
  %t1286 = icmp eq i32 %t1285, 1
  br i1 %t1286, label %dynamic.bool.ok576, label %xiao.fn.error
dynamic.bool.ok576:
  %t1287 = extractvalue %xiao.value %t1284, 1
  %t1288 = trunc i64 %t1287 to i1
  store %xiao.value %t1284, ptr %t1289
  call void @xiao_runtime_value_release_strong(ptr %t1289)
  br i1 %t1288, label %dynamic.if.then577, label %dynamic.if.next578
dynamic.if.then577:
  store %xiao.value zeroinitializer, ptr %t1290
  %t1291 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1290)
  %t1292 = icmp eq i32 %t1291, 0
  br i1 %t1292, label %abi.ok580, label %abi.status.fail581
abi.status.fail581:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok580:
  %t1293 = load %xiao.value, ptr %t1290
  store %xiao.value zeroinitializer, ptr %t1295
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1295, i64 45)
  %t1294 = load %xiao.value, ptr %t1295
  %t1296 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes46, i64 0, i64 0
  %t1297 = insertvalue %xiao.bytes zeroinitializer, ptr %t1296, 0
  %t1298 = insertvalue %xiao.bytes %t1297, i64 3, 1
  store %xiao.bytes %t1298, ptr %t1299
  store %xiao.value %t1293, ptr %t1300
  store %xiao.value %t1294, ptr %t1301
  store %xiao.value zeroinitializer, ptr %t1302
  %t1303 = call i32 @xiao_runtime_value_binary(ptr %t1299, ptr %t1300, ptr %t1301, ptr %t1302)
  %t1304 = icmp eq i32 %t1303, 0
  br i1 %t1304, label %abi.ok585, label %abi.status.fail586
abi.status.fail586:
  call i32 @xiao_runtime_error_attach_span(i64 1965, i64 1976)
  br label %dynamic.binary.fail583
abi.ok585:
  %t1305 = load %xiao.value, ptr %t1302
  store %xiao.value %t1293, ptr %t1306
  call void @xiao_runtime_value_release_strong(ptr %t1306)
  store %xiao.value %t1294, ptr %t1307
  call void @xiao_runtime_value_release_strong(ptr %t1307)
  br label %dynamic.binary.continue584
dynamic.binary.fail583:
  store %xiao.value %t1294, ptr %t1308
  call void @xiao_runtime_value_release_strong(ptr %t1308)
  br label %dynamic.binary.left.fail582
dynamic.binary.left.fail582:
  store %xiao.value %t1293, ptr %t1309
  call void @xiao_runtime_value_release_strong(ptr %t1309)
  br label %xiao.fn.error
dynamic.binary.continue584:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1305, ptr %slot0
  br label %dynamic.if.merge579
dynamic.if.next578:
  br label %dynamic.if.merge579
dynamic.if.merge579:
  store %xiao.value zeroinitializer, ptr %t1310
  %t1311 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1310)
  %t1312 = icmp eq i32 %t1311, 0
  br i1 %t1312, label %abi.ok587, label %abi.status.fail588
abi.status.fail588:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok587:
  %t1313 = load %xiao.value, ptr %t1310
  %t1314 = extractvalue %xiao.value %t1313, 0
  %t1315 = icmp eq i32 %t1314, 1
  br i1 %t1315, label %dynamic.bool.ok589, label %xiao.fn.error
dynamic.bool.ok589:
  %t1316 = extractvalue %xiao.value %t1313, 1
  %t1317 = trunc i64 %t1316 to i1
  store %xiao.value %t1313, ptr %t1318
  call void @xiao_runtime_value_release_strong(ptr %t1318)
  br i1 %t1317, label %dynamic.if.then590, label %dynamic.if.next591
dynamic.if.then590:
  store %xiao.value zeroinitializer, ptr %t1319
  %t1320 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1319)
  %t1321 = icmp eq i32 %t1320, 0
  br i1 %t1321, label %abi.ok593, label %abi.status.fail594
abi.status.fail594:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok593:
  %t1322 = load %xiao.value, ptr %t1319
  store %xiao.value zeroinitializer, ptr %t1324
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1324, i64 46)
  %t1323 = load %xiao.value, ptr %t1324
  %t1325 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes47, i64 0, i64 0
  %t1326 = insertvalue %xiao.bytes zeroinitializer, ptr %t1325, 0
  %t1327 = insertvalue %xiao.bytes %t1326, i64 3, 1
  store %xiao.bytes %t1327, ptr %t1328
  store %xiao.value %t1322, ptr %t1329
  store %xiao.value %t1323, ptr %t1330
  store %xiao.value zeroinitializer, ptr %t1331
  %t1332 = call i32 @xiao_runtime_value_binary(ptr %t1328, ptr %t1329, ptr %t1330, ptr %t1331)
  %t1333 = icmp eq i32 %t1332, 0
  br i1 %t1333, label %abi.ok598, label %abi.status.fail599
abi.status.fail599:
  call i32 @xiao_runtime_error_attach_span(i64 2008, i64 2019)
  br label %dynamic.binary.fail596
abi.ok598:
  %t1334 = load %xiao.value, ptr %t1331
  store %xiao.value %t1322, ptr %t1335
  call void @xiao_runtime_value_release_strong(ptr %t1335)
  store %xiao.value %t1323, ptr %t1336
  call void @xiao_runtime_value_release_strong(ptr %t1336)
  br label %dynamic.binary.continue597
dynamic.binary.fail596:
  store %xiao.value %t1323, ptr %t1337
  call void @xiao_runtime_value_release_strong(ptr %t1337)
  br label %dynamic.binary.left.fail595
dynamic.binary.left.fail595:
  store %xiao.value %t1322, ptr %t1338
  call void @xiao_runtime_value_release_strong(ptr %t1338)
  br label %xiao.fn.error
dynamic.binary.continue597:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1334, ptr %slot0
  br label %dynamic.if.merge592
dynamic.if.next591:
  br label %dynamic.if.merge592
dynamic.if.merge592:
  store %xiao.value zeroinitializer, ptr %t1339
  %t1340 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1339)
  %t1341 = icmp eq i32 %t1340, 0
  br i1 %t1341, label %abi.ok600, label %abi.status.fail601
abi.status.fail601:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok600:
  %t1342 = load %xiao.value, ptr %t1339
  %t1343 = extractvalue %xiao.value %t1342, 0
  %t1344 = icmp eq i32 %t1343, 1
  br i1 %t1344, label %dynamic.bool.ok602, label %xiao.fn.error
dynamic.bool.ok602:
  %t1345 = extractvalue %xiao.value %t1342, 1
  %t1346 = trunc i64 %t1345 to i1
  store %xiao.value %t1342, ptr %t1347
  call void @xiao_runtime_value_release_strong(ptr %t1347)
  br i1 %t1346, label %dynamic.if.then603, label %dynamic.if.next604
dynamic.if.then603:
  store %xiao.value zeroinitializer, ptr %t1348
  %t1349 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1348)
  %t1350 = icmp eq i32 %t1349, 0
  br i1 %t1350, label %abi.ok606, label %abi.status.fail607
abi.status.fail607:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok606:
  %t1351 = load %xiao.value, ptr %t1348
  store %xiao.value zeroinitializer, ptr %t1353
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1353, i64 47)
  %t1352 = load %xiao.value, ptr %t1353
  %t1354 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes48, i64 0, i64 0
  %t1355 = insertvalue %xiao.bytes zeroinitializer, ptr %t1354, 0
  %t1356 = insertvalue %xiao.bytes %t1355, i64 3, 1
  store %xiao.bytes %t1356, ptr %t1357
  store %xiao.value %t1351, ptr %t1358
  store %xiao.value %t1352, ptr %t1359
  store %xiao.value zeroinitializer, ptr %t1360
  %t1361 = call i32 @xiao_runtime_value_binary(ptr %t1357, ptr %t1358, ptr %t1359, ptr %t1360)
  %t1362 = icmp eq i32 %t1361, 0
  br i1 %t1362, label %abi.ok611, label %abi.status.fail612
abi.status.fail612:
  call i32 @xiao_runtime_error_attach_span(i64 2051, i64 2062)
  br label %dynamic.binary.fail609
abi.ok611:
  %t1363 = load %xiao.value, ptr %t1360
  store %xiao.value %t1351, ptr %t1364
  call void @xiao_runtime_value_release_strong(ptr %t1364)
  store %xiao.value %t1352, ptr %t1365
  call void @xiao_runtime_value_release_strong(ptr %t1365)
  br label %dynamic.binary.continue610
dynamic.binary.fail609:
  store %xiao.value %t1352, ptr %t1366
  call void @xiao_runtime_value_release_strong(ptr %t1366)
  br label %dynamic.binary.left.fail608
dynamic.binary.left.fail608:
  store %xiao.value %t1351, ptr %t1367
  call void @xiao_runtime_value_release_strong(ptr %t1367)
  br label %xiao.fn.error
dynamic.binary.continue610:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1363, ptr %slot0
  br label %dynamic.if.merge605
dynamic.if.next604:
  br label %dynamic.if.merge605
dynamic.if.merge605:
  store %xiao.value zeroinitializer, ptr %t1368
  %t1369 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1368)
  %t1370 = icmp eq i32 %t1369, 0
  br i1 %t1370, label %abi.ok613, label %abi.status.fail614
abi.status.fail614:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok613:
  %t1371 = load %xiao.value, ptr %t1368
  %t1372 = extractvalue %xiao.value %t1371, 0
  %t1373 = icmp eq i32 %t1372, 1
  br i1 %t1373, label %dynamic.bool.ok615, label %xiao.fn.error
dynamic.bool.ok615:
  %t1374 = extractvalue %xiao.value %t1371, 1
  %t1375 = trunc i64 %t1374 to i1
  store %xiao.value %t1371, ptr %t1376
  call void @xiao_runtime_value_release_strong(ptr %t1376)
  br i1 %t1375, label %dynamic.if.then616, label %dynamic.if.next617
dynamic.if.then616:
  store %xiao.value zeroinitializer, ptr %t1377
  %t1378 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1377)
  %t1379 = icmp eq i32 %t1378, 0
  br i1 %t1379, label %abi.ok619, label %abi.status.fail620
abi.status.fail620:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok619:
  %t1380 = load %xiao.value, ptr %t1377
  store %xiao.value zeroinitializer, ptr %t1382
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1382, i64 48)
  %t1381 = load %xiao.value, ptr %t1382
  %t1383 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes49, i64 0, i64 0
  %t1384 = insertvalue %xiao.bytes zeroinitializer, ptr %t1383, 0
  %t1385 = insertvalue %xiao.bytes %t1384, i64 3, 1
  store %xiao.bytes %t1385, ptr %t1386
  store %xiao.value %t1380, ptr %t1387
  store %xiao.value %t1381, ptr %t1388
  store %xiao.value zeroinitializer, ptr %t1389
  %t1390 = call i32 @xiao_runtime_value_binary(ptr %t1386, ptr %t1387, ptr %t1388, ptr %t1389)
  %t1391 = icmp eq i32 %t1390, 0
  br i1 %t1391, label %abi.ok624, label %abi.status.fail625
abi.status.fail625:
  call i32 @xiao_runtime_error_attach_span(i64 2094, i64 2105)
  br label %dynamic.binary.fail622
abi.ok624:
  %t1392 = load %xiao.value, ptr %t1389
  store %xiao.value %t1380, ptr %t1393
  call void @xiao_runtime_value_release_strong(ptr %t1393)
  store %xiao.value %t1381, ptr %t1394
  call void @xiao_runtime_value_release_strong(ptr %t1394)
  br label %dynamic.binary.continue623
dynamic.binary.fail622:
  store %xiao.value %t1381, ptr %t1395
  call void @xiao_runtime_value_release_strong(ptr %t1395)
  br label %dynamic.binary.left.fail621
dynamic.binary.left.fail621:
  store %xiao.value %t1380, ptr %t1396
  call void @xiao_runtime_value_release_strong(ptr %t1396)
  br label %xiao.fn.error
dynamic.binary.continue623:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1392, ptr %slot0
  br label %dynamic.if.merge618
dynamic.if.next617:
  br label %dynamic.if.merge618
dynamic.if.merge618:
  store %xiao.value zeroinitializer, ptr %t1397
  %t1398 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1397)
  %t1399 = icmp eq i32 %t1398, 0
  br i1 %t1399, label %abi.ok626, label %abi.status.fail627
abi.status.fail627:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok626:
  %t1400 = load %xiao.value, ptr %t1397
  %t1401 = extractvalue %xiao.value %t1400, 0
  %t1402 = icmp eq i32 %t1401, 1
  br i1 %t1402, label %dynamic.bool.ok628, label %xiao.fn.error
dynamic.bool.ok628:
  %t1403 = extractvalue %xiao.value %t1400, 1
  %t1404 = trunc i64 %t1403 to i1
  store %xiao.value %t1400, ptr %t1405
  call void @xiao_runtime_value_release_strong(ptr %t1405)
  br i1 %t1404, label %dynamic.if.then629, label %dynamic.if.next630
dynamic.if.then629:
  store %xiao.value zeroinitializer, ptr %t1406
  %t1407 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1406)
  %t1408 = icmp eq i32 %t1407, 0
  br i1 %t1408, label %abi.ok632, label %abi.status.fail633
abi.status.fail633:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok632:
  %t1409 = load %xiao.value, ptr %t1406
  store %xiao.value zeroinitializer, ptr %t1411
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1411, i64 49)
  %t1410 = load %xiao.value, ptr %t1411
  %t1412 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes50, i64 0, i64 0
  %t1413 = insertvalue %xiao.bytes zeroinitializer, ptr %t1412, 0
  %t1414 = insertvalue %xiao.bytes %t1413, i64 3, 1
  store %xiao.bytes %t1414, ptr %t1415
  store %xiao.value %t1409, ptr %t1416
  store %xiao.value %t1410, ptr %t1417
  store %xiao.value zeroinitializer, ptr %t1418
  %t1419 = call i32 @xiao_runtime_value_binary(ptr %t1415, ptr %t1416, ptr %t1417, ptr %t1418)
  %t1420 = icmp eq i32 %t1419, 0
  br i1 %t1420, label %abi.ok637, label %abi.status.fail638
abi.status.fail638:
  call i32 @xiao_runtime_error_attach_span(i64 2137, i64 2148)
  br label %dynamic.binary.fail635
abi.ok637:
  %t1421 = load %xiao.value, ptr %t1418
  store %xiao.value %t1409, ptr %t1422
  call void @xiao_runtime_value_release_strong(ptr %t1422)
  store %xiao.value %t1410, ptr %t1423
  call void @xiao_runtime_value_release_strong(ptr %t1423)
  br label %dynamic.binary.continue636
dynamic.binary.fail635:
  store %xiao.value %t1410, ptr %t1424
  call void @xiao_runtime_value_release_strong(ptr %t1424)
  br label %dynamic.binary.left.fail634
dynamic.binary.left.fail634:
  store %xiao.value %t1409, ptr %t1425
  call void @xiao_runtime_value_release_strong(ptr %t1425)
  br label %xiao.fn.error
dynamic.binary.continue636:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1421, ptr %slot0
  br label %dynamic.if.merge631
dynamic.if.next630:
  br label %dynamic.if.merge631
dynamic.if.merge631:
  store %xiao.value zeroinitializer, ptr %t1426
  %t1427 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1426)
  %t1428 = icmp eq i32 %t1427, 0
  br i1 %t1428, label %abi.ok639, label %abi.status.fail640
abi.status.fail640:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok639:
  %t1429 = load %xiao.value, ptr %t1426
  %t1430 = extractvalue %xiao.value %t1429, 0
  %t1431 = icmp eq i32 %t1430, 1
  br i1 %t1431, label %dynamic.bool.ok641, label %xiao.fn.error
dynamic.bool.ok641:
  %t1432 = extractvalue %xiao.value %t1429, 1
  %t1433 = trunc i64 %t1432 to i1
  store %xiao.value %t1429, ptr %t1434
  call void @xiao_runtime_value_release_strong(ptr %t1434)
  br i1 %t1433, label %dynamic.if.then642, label %dynamic.if.next643
dynamic.if.then642:
  store %xiao.value zeroinitializer, ptr %t1435
  %t1436 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1435)
  %t1437 = icmp eq i32 %t1436, 0
  br i1 %t1437, label %abi.ok645, label %abi.status.fail646
abi.status.fail646:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok645:
  %t1438 = load %xiao.value, ptr %t1435
  store %xiao.value zeroinitializer, ptr %t1440
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1440, i64 50)
  %t1439 = load %xiao.value, ptr %t1440
  %t1441 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes51, i64 0, i64 0
  %t1442 = insertvalue %xiao.bytes zeroinitializer, ptr %t1441, 0
  %t1443 = insertvalue %xiao.bytes %t1442, i64 3, 1
  store %xiao.bytes %t1443, ptr %t1444
  store %xiao.value %t1438, ptr %t1445
  store %xiao.value %t1439, ptr %t1446
  store %xiao.value zeroinitializer, ptr %t1447
  %t1448 = call i32 @xiao_runtime_value_binary(ptr %t1444, ptr %t1445, ptr %t1446, ptr %t1447)
  %t1449 = icmp eq i32 %t1448, 0
  br i1 %t1449, label %abi.ok650, label %abi.status.fail651
abi.status.fail651:
  call i32 @xiao_runtime_error_attach_span(i64 2180, i64 2191)
  br label %dynamic.binary.fail648
abi.ok650:
  %t1450 = load %xiao.value, ptr %t1447
  store %xiao.value %t1438, ptr %t1451
  call void @xiao_runtime_value_release_strong(ptr %t1451)
  store %xiao.value %t1439, ptr %t1452
  call void @xiao_runtime_value_release_strong(ptr %t1452)
  br label %dynamic.binary.continue649
dynamic.binary.fail648:
  store %xiao.value %t1439, ptr %t1453
  call void @xiao_runtime_value_release_strong(ptr %t1453)
  br label %dynamic.binary.left.fail647
dynamic.binary.left.fail647:
  store %xiao.value %t1438, ptr %t1454
  call void @xiao_runtime_value_release_strong(ptr %t1454)
  br label %xiao.fn.error
dynamic.binary.continue649:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1450, ptr %slot0
  br label %dynamic.if.merge644
dynamic.if.next643:
  br label %dynamic.if.merge644
dynamic.if.merge644:
  store %xiao.value zeroinitializer, ptr %t1455
  %t1456 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1455)
  %t1457 = icmp eq i32 %t1456, 0
  br i1 %t1457, label %abi.ok652, label %abi.status.fail653
abi.status.fail653:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok652:
  %t1458 = load %xiao.value, ptr %t1455
  %t1459 = extractvalue %xiao.value %t1458, 0
  %t1460 = icmp eq i32 %t1459, 1
  br i1 %t1460, label %dynamic.bool.ok654, label %xiao.fn.error
dynamic.bool.ok654:
  %t1461 = extractvalue %xiao.value %t1458, 1
  %t1462 = trunc i64 %t1461 to i1
  store %xiao.value %t1458, ptr %t1463
  call void @xiao_runtime_value_release_strong(ptr %t1463)
  br i1 %t1462, label %dynamic.if.then655, label %dynamic.if.next656
dynamic.if.then655:
  store %xiao.value zeroinitializer, ptr %t1464
  %t1465 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1464)
  %t1466 = icmp eq i32 %t1465, 0
  br i1 %t1466, label %abi.ok658, label %abi.status.fail659
abi.status.fail659:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok658:
  %t1467 = load %xiao.value, ptr %t1464
  store %xiao.value zeroinitializer, ptr %t1469
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1469, i64 51)
  %t1468 = load %xiao.value, ptr %t1469
  %t1470 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes52, i64 0, i64 0
  %t1471 = insertvalue %xiao.bytes zeroinitializer, ptr %t1470, 0
  %t1472 = insertvalue %xiao.bytes %t1471, i64 3, 1
  store %xiao.bytes %t1472, ptr %t1473
  store %xiao.value %t1467, ptr %t1474
  store %xiao.value %t1468, ptr %t1475
  store %xiao.value zeroinitializer, ptr %t1476
  %t1477 = call i32 @xiao_runtime_value_binary(ptr %t1473, ptr %t1474, ptr %t1475, ptr %t1476)
  %t1478 = icmp eq i32 %t1477, 0
  br i1 %t1478, label %abi.ok663, label %abi.status.fail664
abi.status.fail664:
  call i32 @xiao_runtime_error_attach_span(i64 2223, i64 2234)
  br label %dynamic.binary.fail661
abi.ok663:
  %t1479 = load %xiao.value, ptr %t1476
  store %xiao.value %t1467, ptr %t1480
  call void @xiao_runtime_value_release_strong(ptr %t1480)
  store %xiao.value %t1468, ptr %t1481
  call void @xiao_runtime_value_release_strong(ptr %t1481)
  br label %dynamic.binary.continue662
dynamic.binary.fail661:
  store %xiao.value %t1468, ptr %t1482
  call void @xiao_runtime_value_release_strong(ptr %t1482)
  br label %dynamic.binary.left.fail660
dynamic.binary.left.fail660:
  store %xiao.value %t1467, ptr %t1483
  call void @xiao_runtime_value_release_strong(ptr %t1483)
  br label %xiao.fn.error
dynamic.binary.continue662:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1479, ptr %slot0
  br label %dynamic.if.merge657
dynamic.if.next656:
  br label %dynamic.if.merge657
dynamic.if.merge657:
  store %xiao.value zeroinitializer, ptr %t1484
  %t1485 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1484)
  %t1486 = icmp eq i32 %t1485, 0
  br i1 %t1486, label %abi.ok665, label %abi.status.fail666
abi.status.fail666:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok665:
  %t1487 = load %xiao.value, ptr %t1484
  %t1488 = extractvalue %xiao.value %t1487, 0
  %t1489 = icmp eq i32 %t1488, 1
  br i1 %t1489, label %dynamic.bool.ok667, label %xiao.fn.error
dynamic.bool.ok667:
  %t1490 = extractvalue %xiao.value %t1487, 1
  %t1491 = trunc i64 %t1490 to i1
  store %xiao.value %t1487, ptr %t1492
  call void @xiao_runtime_value_release_strong(ptr %t1492)
  br i1 %t1491, label %dynamic.if.then668, label %dynamic.if.next669
dynamic.if.then668:
  store %xiao.value zeroinitializer, ptr %t1493
  %t1494 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1493)
  %t1495 = icmp eq i32 %t1494, 0
  br i1 %t1495, label %abi.ok671, label %abi.status.fail672
abi.status.fail672:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok671:
  %t1496 = load %xiao.value, ptr %t1493
  store %xiao.value zeroinitializer, ptr %t1498
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1498, i64 52)
  %t1497 = load %xiao.value, ptr %t1498
  %t1499 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes53, i64 0, i64 0
  %t1500 = insertvalue %xiao.bytes zeroinitializer, ptr %t1499, 0
  %t1501 = insertvalue %xiao.bytes %t1500, i64 3, 1
  store %xiao.bytes %t1501, ptr %t1502
  store %xiao.value %t1496, ptr %t1503
  store %xiao.value %t1497, ptr %t1504
  store %xiao.value zeroinitializer, ptr %t1505
  %t1506 = call i32 @xiao_runtime_value_binary(ptr %t1502, ptr %t1503, ptr %t1504, ptr %t1505)
  %t1507 = icmp eq i32 %t1506, 0
  br i1 %t1507, label %abi.ok676, label %abi.status.fail677
abi.status.fail677:
  call i32 @xiao_runtime_error_attach_span(i64 2266, i64 2277)
  br label %dynamic.binary.fail674
abi.ok676:
  %t1508 = load %xiao.value, ptr %t1505
  store %xiao.value %t1496, ptr %t1509
  call void @xiao_runtime_value_release_strong(ptr %t1509)
  store %xiao.value %t1497, ptr %t1510
  call void @xiao_runtime_value_release_strong(ptr %t1510)
  br label %dynamic.binary.continue675
dynamic.binary.fail674:
  store %xiao.value %t1497, ptr %t1511
  call void @xiao_runtime_value_release_strong(ptr %t1511)
  br label %dynamic.binary.left.fail673
dynamic.binary.left.fail673:
  store %xiao.value %t1496, ptr %t1512
  call void @xiao_runtime_value_release_strong(ptr %t1512)
  br label %xiao.fn.error
dynamic.binary.continue675:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1508, ptr %slot0
  br label %dynamic.if.merge670
dynamic.if.next669:
  br label %dynamic.if.merge670
dynamic.if.merge670:
  store %xiao.value zeroinitializer, ptr %t1513
  %t1514 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1513)
  %t1515 = icmp eq i32 %t1514, 0
  br i1 %t1515, label %abi.ok678, label %abi.status.fail679
abi.status.fail679:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok678:
  %t1516 = load %xiao.value, ptr %t1513
  %t1517 = extractvalue %xiao.value %t1516, 0
  %t1518 = icmp eq i32 %t1517, 1
  br i1 %t1518, label %dynamic.bool.ok680, label %xiao.fn.error
dynamic.bool.ok680:
  %t1519 = extractvalue %xiao.value %t1516, 1
  %t1520 = trunc i64 %t1519 to i1
  store %xiao.value %t1516, ptr %t1521
  call void @xiao_runtime_value_release_strong(ptr %t1521)
  br i1 %t1520, label %dynamic.if.then681, label %dynamic.if.next682
dynamic.if.then681:
  store %xiao.value zeroinitializer, ptr %t1522
  %t1523 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1522)
  %t1524 = icmp eq i32 %t1523, 0
  br i1 %t1524, label %abi.ok684, label %abi.status.fail685
abi.status.fail685:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok684:
  %t1525 = load %xiao.value, ptr %t1522
  store %xiao.value zeroinitializer, ptr %t1527
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1527, i64 53)
  %t1526 = load %xiao.value, ptr %t1527
  %t1528 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes54, i64 0, i64 0
  %t1529 = insertvalue %xiao.bytes zeroinitializer, ptr %t1528, 0
  %t1530 = insertvalue %xiao.bytes %t1529, i64 3, 1
  store %xiao.bytes %t1530, ptr %t1531
  store %xiao.value %t1525, ptr %t1532
  store %xiao.value %t1526, ptr %t1533
  store %xiao.value zeroinitializer, ptr %t1534
  %t1535 = call i32 @xiao_runtime_value_binary(ptr %t1531, ptr %t1532, ptr %t1533, ptr %t1534)
  %t1536 = icmp eq i32 %t1535, 0
  br i1 %t1536, label %abi.ok689, label %abi.status.fail690
abi.status.fail690:
  call i32 @xiao_runtime_error_attach_span(i64 2309, i64 2320)
  br label %dynamic.binary.fail687
abi.ok689:
  %t1537 = load %xiao.value, ptr %t1534
  store %xiao.value %t1525, ptr %t1538
  call void @xiao_runtime_value_release_strong(ptr %t1538)
  store %xiao.value %t1526, ptr %t1539
  call void @xiao_runtime_value_release_strong(ptr %t1539)
  br label %dynamic.binary.continue688
dynamic.binary.fail687:
  store %xiao.value %t1526, ptr %t1540
  call void @xiao_runtime_value_release_strong(ptr %t1540)
  br label %dynamic.binary.left.fail686
dynamic.binary.left.fail686:
  store %xiao.value %t1525, ptr %t1541
  call void @xiao_runtime_value_release_strong(ptr %t1541)
  br label %xiao.fn.error
dynamic.binary.continue688:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1537, ptr %slot0
  br label %dynamic.if.merge683
dynamic.if.next682:
  br label %dynamic.if.merge683
dynamic.if.merge683:
  store %xiao.value zeroinitializer, ptr %t1542
  %t1543 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1542)
  %t1544 = icmp eq i32 %t1543, 0
  br i1 %t1544, label %abi.ok691, label %abi.status.fail692
abi.status.fail692:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok691:
  %t1545 = load %xiao.value, ptr %t1542
  %t1546 = extractvalue %xiao.value %t1545, 0
  %t1547 = icmp eq i32 %t1546, 1
  br i1 %t1547, label %dynamic.bool.ok693, label %xiao.fn.error
dynamic.bool.ok693:
  %t1548 = extractvalue %xiao.value %t1545, 1
  %t1549 = trunc i64 %t1548 to i1
  store %xiao.value %t1545, ptr %t1550
  call void @xiao_runtime_value_release_strong(ptr %t1550)
  br i1 %t1549, label %dynamic.if.then694, label %dynamic.if.next695
dynamic.if.then694:
  store %xiao.value zeroinitializer, ptr %t1551
  %t1552 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1551)
  %t1553 = icmp eq i32 %t1552, 0
  br i1 %t1553, label %abi.ok697, label %abi.status.fail698
abi.status.fail698:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok697:
  %t1554 = load %xiao.value, ptr %t1551
  store %xiao.value zeroinitializer, ptr %t1556
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1556, i64 54)
  %t1555 = load %xiao.value, ptr %t1556
  %t1557 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes55, i64 0, i64 0
  %t1558 = insertvalue %xiao.bytes zeroinitializer, ptr %t1557, 0
  %t1559 = insertvalue %xiao.bytes %t1558, i64 3, 1
  store %xiao.bytes %t1559, ptr %t1560
  store %xiao.value %t1554, ptr %t1561
  store %xiao.value %t1555, ptr %t1562
  store %xiao.value zeroinitializer, ptr %t1563
  %t1564 = call i32 @xiao_runtime_value_binary(ptr %t1560, ptr %t1561, ptr %t1562, ptr %t1563)
  %t1565 = icmp eq i32 %t1564, 0
  br i1 %t1565, label %abi.ok702, label %abi.status.fail703
abi.status.fail703:
  call i32 @xiao_runtime_error_attach_span(i64 2352, i64 2363)
  br label %dynamic.binary.fail700
abi.ok702:
  %t1566 = load %xiao.value, ptr %t1563
  store %xiao.value %t1554, ptr %t1567
  call void @xiao_runtime_value_release_strong(ptr %t1567)
  store %xiao.value %t1555, ptr %t1568
  call void @xiao_runtime_value_release_strong(ptr %t1568)
  br label %dynamic.binary.continue701
dynamic.binary.fail700:
  store %xiao.value %t1555, ptr %t1569
  call void @xiao_runtime_value_release_strong(ptr %t1569)
  br label %dynamic.binary.left.fail699
dynamic.binary.left.fail699:
  store %xiao.value %t1554, ptr %t1570
  call void @xiao_runtime_value_release_strong(ptr %t1570)
  br label %xiao.fn.error
dynamic.binary.continue701:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1566, ptr %slot0
  br label %dynamic.if.merge696
dynamic.if.next695:
  br label %dynamic.if.merge696
dynamic.if.merge696:
  store %xiao.value zeroinitializer, ptr %t1571
  %t1572 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1571)
  %t1573 = icmp eq i32 %t1572, 0
  br i1 %t1573, label %abi.ok704, label %abi.status.fail705
abi.status.fail705:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok704:
  %t1574 = load %xiao.value, ptr %t1571
  %t1575 = extractvalue %xiao.value %t1574, 0
  %t1576 = icmp eq i32 %t1575, 1
  br i1 %t1576, label %dynamic.bool.ok706, label %xiao.fn.error
dynamic.bool.ok706:
  %t1577 = extractvalue %xiao.value %t1574, 1
  %t1578 = trunc i64 %t1577 to i1
  store %xiao.value %t1574, ptr %t1579
  call void @xiao_runtime_value_release_strong(ptr %t1579)
  br i1 %t1578, label %dynamic.if.then707, label %dynamic.if.next708
dynamic.if.then707:
  store %xiao.value zeroinitializer, ptr %t1580
  %t1581 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1580)
  %t1582 = icmp eq i32 %t1581, 0
  br i1 %t1582, label %abi.ok710, label %abi.status.fail711
abi.status.fail711:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok710:
  %t1583 = load %xiao.value, ptr %t1580
  store %xiao.value zeroinitializer, ptr %t1585
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1585, i64 55)
  %t1584 = load %xiao.value, ptr %t1585
  %t1586 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes56, i64 0, i64 0
  %t1587 = insertvalue %xiao.bytes zeroinitializer, ptr %t1586, 0
  %t1588 = insertvalue %xiao.bytes %t1587, i64 3, 1
  store %xiao.bytes %t1588, ptr %t1589
  store %xiao.value %t1583, ptr %t1590
  store %xiao.value %t1584, ptr %t1591
  store %xiao.value zeroinitializer, ptr %t1592
  %t1593 = call i32 @xiao_runtime_value_binary(ptr %t1589, ptr %t1590, ptr %t1591, ptr %t1592)
  %t1594 = icmp eq i32 %t1593, 0
  br i1 %t1594, label %abi.ok715, label %abi.status.fail716
abi.status.fail716:
  call i32 @xiao_runtime_error_attach_span(i64 2395, i64 2406)
  br label %dynamic.binary.fail713
abi.ok715:
  %t1595 = load %xiao.value, ptr %t1592
  store %xiao.value %t1583, ptr %t1596
  call void @xiao_runtime_value_release_strong(ptr %t1596)
  store %xiao.value %t1584, ptr %t1597
  call void @xiao_runtime_value_release_strong(ptr %t1597)
  br label %dynamic.binary.continue714
dynamic.binary.fail713:
  store %xiao.value %t1584, ptr %t1598
  call void @xiao_runtime_value_release_strong(ptr %t1598)
  br label %dynamic.binary.left.fail712
dynamic.binary.left.fail712:
  store %xiao.value %t1583, ptr %t1599
  call void @xiao_runtime_value_release_strong(ptr %t1599)
  br label %xiao.fn.error
dynamic.binary.continue714:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1595, ptr %slot0
  br label %dynamic.if.merge709
dynamic.if.next708:
  br label %dynamic.if.merge709
dynamic.if.merge709:
  store %xiao.value zeroinitializer, ptr %t1600
  %t1601 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1600)
  %t1602 = icmp eq i32 %t1601, 0
  br i1 %t1602, label %abi.ok717, label %abi.status.fail718
abi.status.fail718:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok717:
  %t1603 = load %xiao.value, ptr %t1600
  %t1604 = extractvalue %xiao.value %t1603, 0
  %t1605 = icmp eq i32 %t1604, 1
  br i1 %t1605, label %dynamic.bool.ok719, label %xiao.fn.error
dynamic.bool.ok719:
  %t1606 = extractvalue %xiao.value %t1603, 1
  %t1607 = trunc i64 %t1606 to i1
  store %xiao.value %t1603, ptr %t1608
  call void @xiao_runtime_value_release_strong(ptr %t1608)
  br i1 %t1607, label %dynamic.if.then720, label %dynamic.if.next721
dynamic.if.then720:
  store %xiao.value zeroinitializer, ptr %t1609
  %t1610 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1609)
  %t1611 = icmp eq i32 %t1610, 0
  br i1 %t1611, label %abi.ok723, label %abi.status.fail724
abi.status.fail724:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok723:
  %t1612 = load %xiao.value, ptr %t1609
  store %xiao.value zeroinitializer, ptr %t1614
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1614, i64 56)
  %t1613 = load %xiao.value, ptr %t1614
  %t1615 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes57, i64 0, i64 0
  %t1616 = insertvalue %xiao.bytes zeroinitializer, ptr %t1615, 0
  %t1617 = insertvalue %xiao.bytes %t1616, i64 3, 1
  store %xiao.bytes %t1617, ptr %t1618
  store %xiao.value %t1612, ptr %t1619
  store %xiao.value %t1613, ptr %t1620
  store %xiao.value zeroinitializer, ptr %t1621
  %t1622 = call i32 @xiao_runtime_value_binary(ptr %t1618, ptr %t1619, ptr %t1620, ptr %t1621)
  %t1623 = icmp eq i32 %t1622, 0
  br i1 %t1623, label %abi.ok728, label %abi.status.fail729
abi.status.fail729:
  call i32 @xiao_runtime_error_attach_span(i64 2438, i64 2449)
  br label %dynamic.binary.fail726
abi.ok728:
  %t1624 = load %xiao.value, ptr %t1621
  store %xiao.value %t1612, ptr %t1625
  call void @xiao_runtime_value_release_strong(ptr %t1625)
  store %xiao.value %t1613, ptr %t1626
  call void @xiao_runtime_value_release_strong(ptr %t1626)
  br label %dynamic.binary.continue727
dynamic.binary.fail726:
  store %xiao.value %t1613, ptr %t1627
  call void @xiao_runtime_value_release_strong(ptr %t1627)
  br label %dynamic.binary.left.fail725
dynamic.binary.left.fail725:
  store %xiao.value %t1612, ptr %t1628
  call void @xiao_runtime_value_release_strong(ptr %t1628)
  br label %xiao.fn.error
dynamic.binary.continue727:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1624, ptr %slot0
  br label %dynamic.if.merge722
dynamic.if.next721:
  br label %dynamic.if.merge722
dynamic.if.merge722:
  store %xiao.value zeroinitializer, ptr %t1629
  %t1630 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1629)
  %t1631 = icmp eq i32 %t1630, 0
  br i1 %t1631, label %abi.ok730, label %abi.status.fail731
abi.status.fail731:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok730:
  %t1632 = load %xiao.value, ptr %t1629
  %t1633 = extractvalue %xiao.value %t1632, 0
  %t1634 = icmp eq i32 %t1633, 1
  br i1 %t1634, label %dynamic.bool.ok732, label %xiao.fn.error
dynamic.bool.ok732:
  %t1635 = extractvalue %xiao.value %t1632, 1
  %t1636 = trunc i64 %t1635 to i1
  store %xiao.value %t1632, ptr %t1637
  call void @xiao_runtime_value_release_strong(ptr %t1637)
  br i1 %t1636, label %dynamic.if.then733, label %dynamic.if.next734
dynamic.if.then733:
  store %xiao.value zeroinitializer, ptr %t1638
  %t1639 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1638)
  %t1640 = icmp eq i32 %t1639, 0
  br i1 %t1640, label %abi.ok736, label %abi.status.fail737
abi.status.fail737:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok736:
  %t1641 = load %xiao.value, ptr %t1638
  store %xiao.value zeroinitializer, ptr %t1643
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1643, i64 57)
  %t1642 = load %xiao.value, ptr %t1643
  %t1644 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes58, i64 0, i64 0
  %t1645 = insertvalue %xiao.bytes zeroinitializer, ptr %t1644, 0
  %t1646 = insertvalue %xiao.bytes %t1645, i64 3, 1
  store %xiao.bytes %t1646, ptr %t1647
  store %xiao.value %t1641, ptr %t1648
  store %xiao.value %t1642, ptr %t1649
  store %xiao.value zeroinitializer, ptr %t1650
  %t1651 = call i32 @xiao_runtime_value_binary(ptr %t1647, ptr %t1648, ptr %t1649, ptr %t1650)
  %t1652 = icmp eq i32 %t1651, 0
  br i1 %t1652, label %abi.ok741, label %abi.status.fail742
abi.status.fail742:
  call i32 @xiao_runtime_error_attach_span(i64 2481, i64 2492)
  br label %dynamic.binary.fail739
abi.ok741:
  %t1653 = load %xiao.value, ptr %t1650
  store %xiao.value %t1641, ptr %t1654
  call void @xiao_runtime_value_release_strong(ptr %t1654)
  store %xiao.value %t1642, ptr %t1655
  call void @xiao_runtime_value_release_strong(ptr %t1655)
  br label %dynamic.binary.continue740
dynamic.binary.fail739:
  store %xiao.value %t1642, ptr %t1656
  call void @xiao_runtime_value_release_strong(ptr %t1656)
  br label %dynamic.binary.left.fail738
dynamic.binary.left.fail738:
  store %xiao.value %t1641, ptr %t1657
  call void @xiao_runtime_value_release_strong(ptr %t1657)
  br label %xiao.fn.error
dynamic.binary.continue740:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1653, ptr %slot0
  br label %dynamic.if.merge735
dynamic.if.next734:
  br label %dynamic.if.merge735
dynamic.if.merge735:
  store %xiao.value zeroinitializer, ptr %t1658
  %t1659 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1658)
  %t1660 = icmp eq i32 %t1659, 0
  br i1 %t1660, label %abi.ok743, label %abi.status.fail744
abi.status.fail744:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok743:
  %t1661 = load %xiao.value, ptr %t1658
  %t1662 = extractvalue %xiao.value %t1661, 0
  %t1663 = icmp eq i32 %t1662, 1
  br i1 %t1663, label %dynamic.bool.ok745, label %xiao.fn.error
dynamic.bool.ok745:
  %t1664 = extractvalue %xiao.value %t1661, 1
  %t1665 = trunc i64 %t1664 to i1
  store %xiao.value %t1661, ptr %t1666
  call void @xiao_runtime_value_release_strong(ptr %t1666)
  br i1 %t1665, label %dynamic.if.then746, label %dynamic.if.next747
dynamic.if.then746:
  store %xiao.value zeroinitializer, ptr %t1667
  %t1668 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1667)
  %t1669 = icmp eq i32 %t1668, 0
  br i1 %t1669, label %abi.ok749, label %abi.status.fail750
abi.status.fail750:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok749:
  %t1670 = load %xiao.value, ptr %t1667
  store %xiao.value zeroinitializer, ptr %t1672
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1672, i64 58)
  %t1671 = load %xiao.value, ptr %t1672
  %t1673 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes59, i64 0, i64 0
  %t1674 = insertvalue %xiao.bytes zeroinitializer, ptr %t1673, 0
  %t1675 = insertvalue %xiao.bytes %t1674, i64 3, 1
  store %xiao.bytes %t1675, ptr %t1676
  store %xiao.value %t1670, ptr %t1677
  store %xiao.value %t1671, ptr %t1678
  store %xiao.value zeroinitializer, ptr %t1679
  %t1680 = call i32 @xiao_runtime_value_binary(ptr %t1676, ptr %t1677, ptr %t1678, ptr %t1679)
  %t1681 = icmp eq i32 %t1680, 0
  br i1 %t1681, label %abi.ok754, label %abi.status.fail755
abi.status.fail755:
  call i32 @xiao_runtime_error_attach_span(i64 2524, i64 2535)
  br label %dynamic.binary.fail752
abi.ok754:
  %t1682 = load %xiao.value, ptr %t1679
  store %xiao.value %t1670, ptr %t1683
  call void @xiao_runtime_value_release_strong(ptr %t1683)
  store %xiao.value %t1671, ptr %t1684
  call void @xiao_runtime_value_release_strong(ptr %t1684)
  br label %dynamic.binary.continue753
dynamic.binary.fail752:
  store %xiao.value %t1671, ptr %t1685
  call void @xiao_runtime_value_release_strong(ptr %t1685)
  br label %dynamic.binary.left.fail751
dynamic.binary.left.fail751:
  store %xiao.value %t1670, ptr %t1686
  call void @xiao_runtime_value_release_strong(ptr %t1686)
  br label %xiao.fn.error
dynamic.binary.continue753:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1682, ptr %slot0
  br label %dynamic.if.merge748
dynamic.if.next747:
  br label %dynamic.if.merge748
dynamic.if.merge748:
  store %xiao.value zeroinitializer, ptr %t1687
  %t1688 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1687)
  %t1689 = icmp eq i32 %t1688, 0
  br i1 %t1689, label %abi.ok756, label %abi.status.fail757
abi.status.fail757:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok756:
  %t1690 = load %xiao.value, ptr %t1687
  %t1691 = extractvalue %xiao.value %t1690, 0
  %t1692 = icmp eq i32 %t1691, 1
  br i1 %t1692, label %dynamic.bool.ok758, label %xiao.fn.error
dynamic.bool.ok758:
  %t1693 = extractvalue %xiao.value %t1690, 1
  %t1694 = trunc i64 %t1693 to i1
  store %xiao.value %t1690, ptr %t1695
  call void @xiao_runtime_value_release_strong(ptr %t1695)
  br i1 %t1694, label %dynamic.if.then759, label %dynamic.if.next760
dynamic.if.then759:
  store %xiao.value zeroinitializer, ptr %t1696
  %t1697 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1696)
  %t1698 = icmp eq i32 %t1697, 0
  br i1 %t1698, label %abi.ok762, label %abi.status.fail763
abi.status.fail763:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok762:
  %t1699 = load %xiao.value, ptr %t1696
  store %xiao.value zeroinitializer, ptr %t1701
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1701, i64 59)
  %t1700 = load %xiao.value, ptr %t1701
  %t1702 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes60, i64 0, i64 0
  %t1703 = insertvalue %xiao.bytes zeroinitializer, ptr %t1702, 0
  %t1704 = insertvalue %xiao.bytes %t1703, i64 3, 1
  store %xiao.bytes %t1704, ptr %t1705
  store %xiao.value %t1699, ptr %t1706
  store %xiao.value %t1700, ptr %t1707
  store %xiao.value zeroinitializer, ptr %t1708
  %t1709 = call i32 @xiao_runtime_value_binary(ptr %t1705, ptr %t1706, ptr %t1707, ptr %t1708)
  %t1710 = icmp eq i32 %t1709, 0
  br i1 %t1710, label %abi.ok767, label %abi.status.fail768
abi.status.fail768:
  call i32 @xiao_runtime_error_attach_span(i64 2567, i64 2578)
  br label %dynamic.binary.fail765
abi.ok767:
  %t1711 = load %xiao.value, ptr %t1708
  store %xiao.value %t1699, ptr %t1712
  call void @xiao_runtime_value_release_strong(ptr %t1712)
  store %xiao.value %t1700, ptr %t1713
  call void @xiao_runtime_value_release_strong(ptr %t1713)
  br label %dynamic.binary.continue766
dynamic.binary.fail765:
  store %xiao.value %t1700, ptr %t1714
  call void @xiao_runtime_value_release_strong(ptr %t1714)
  br label %dynamic.binary.left.fail764
dynamic.binary.left.fail764:
  store %xiao.value %t1699, ptr %t1715
  call void @xiao_runtime_value_release_strong(ptr %t1715)
  br label %xiao.fn.error
dynamic.binary.continue766:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1711, ptr %slot0
  br label %dynamic.if.merge761
dynamic.if.next760:
  br label %dynamic.if.merge761
dynamic.if.merge761:
  store %xiao.value zeroinitializer, ptr %t1716
  %t1717 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1716)
  %t1718 = icmp eq i32 %t1717, 0
  br i1 %t1718, label %abi.ok769, label %abi.status.fail770
abi.status.fail770:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok769:
  %t1719 = load %xiao.value, ptr %t1716
  %t1720 = extractvalue %xiao.value %t1719, 0
  %t1721 = icmp eq i32 %t1720, 1
  br i1 %t1721, label %dynamic.bool.ok771, label %xiao.fn.error
dynamic.bool.ok771:
  %t1722 = extractvalue %xiao.value %t1719, 1
  %t1723 = trunc i64 %t1722 to i1
  store %xiao.value %t1719, ptr %t1724
  call void @xiao_runtime_value_release_strong(ptr %t1724)
  br i1 %t1723, label %dynamic.if.then772, label %dynamic.if.next773
dynamic.if.then772:
  store %xiao.value zeroinitializer, ptr %t1725
  %t1726 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1725)
  %t1727 = icmp eq i32 %t1726, 0
  br i1 %t1727, label %abi.ok775, label %abi.status.fail776
abi.status.fail776:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok775:
  %t1728 = load %xiao.value, ptr %t1725
  store %xiao.value zeroinitializer, ptr %t1730
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1730, i64 60)
  %t1729 = load %xiao.value, ptr %t1730
  %t1731 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes61, i64 0, i64 0
  %t1732 = insertvalue %xiao.bytes zeroinitializer, ptr %t1731, 0
  %t1733 = insertvalue %xiao.bytes %t1732, i64 3, 1
  store %xiao.bytes %t1733, ptr %t1734
  store %xiao.value %t1728, ptr %t1735
  store %xiao.value %t1729, ptr %t1736
  store %xiao.value zeroinitializer, ptr %t1737
  %t1738 = call i32 @xiao_runtime_value_binary(ptr %t1734, ptr %t1735, ptr %t1736, ptr %t1737)
  %t1739 = icmp eq i32 %t1738, 0
  br i1 %t1739, label %abi.ok780, label %abi.status.fail781
abi.status.fail781:
  call i32 @xiao_runtime_error_attach_span(i64 2610, i64 2621)
  br label %dynamic.binary.fail778
abi.ok780:
  %t1740 = load %xiao.value, ptr %t1737
  store %xiao.value %t1728, ptr %t1741
  call void @xiao_runtime_value_release_strong(ptr %t1741)
  store %xiao.value %t1729, ptr %t1742
  call void @xiao_runtime_value_release_strong(ptr %t1742)
  br label %dynamic.binary.continue779
dynamic.binary.fail778:
  store %xiao.value %t1729, ptr %t1743
  call void @xiao_runtime_value_release_strong(ptr %t1743)
  br label %dynamic.binary.left.fail777
dynamic.binary.left.fail777:
  store %xiao.value %t1728, ptr %t1744
  call void @xiao_runtime_value_release_strong(ptr %t1744)
  br label %xiao.fn.error
dynamic.binary.continue779:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1740, ptr %slot0
  br label %dynamic.if.merge774
dynamic.if.next773:
  br label %dynamic.if.merge774
dynamic.if.merge774:
  store %xiao.value zeroinitializer, ptr %t1745
  %t1746 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1745)
  %t1747 = icmp eq i32 %t1746, 0
  br i1 %t1747, label %abi.ok782, label %abi.status.fail783
abi.status.fail783:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok782:
  %t1748 = load %xiao.value, ptr %t1745
  %t1749 = extractvalue %xiao.value %t1748, 0
  %t1750 = icmp eq i32 %t1749, 1
  br i1 %t1750, label %dynamic.bool.ok784, label %xiao.fn.error
dynamic.bool.ok784:
  %t1751 = extractvalue %xiao.value %t1748, 1
  %t1752 = trunc i64 %t1751 to i1
  store %xiao.value %t1748, ptr %t1753
  call void @xiao_runtime_value_release_strong(ptr %t1753)
  br i1 %t1752, label %dynamic.if.then785, label %dynamic.if.next786
dynamic.if.then785:
  store %xiao.value zeroinitializer, ptr %t1754
  %t1755 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1754)
  %t1756 = icmp eq i32 %t1755, 0
  br i1 %t1756, label %abi.ok788, label %abi.status.fail789
abi.status.fail789:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok788:
  %t1757 = load %xiao.value, ptr %t1754
  store %xiao.value zeroinitializer, ptr %t1759
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1759, i64 61)
  %t1758 = load %xiao.value, ptr %t1759
  %t1760 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes62, i64 0, i64 0
  %t1761 = insertvalue %xiao.bytes zeroinitializer, ptr %t1760, 0
  %t1762 = insertvalue %xiao.bytes %t1761, i64 3, 1
  store %xiao.bytes %t1762, ptr %t1763
  store %xiao.value %t1757, ptr %t1764
  store %xiao.value %t1758, ptr %t1765
  store %xiao.value zeroinitializer, ptr %t1766
  %t1767 = call i32 @xiao_runtime_value_binary(ptr %t1763, ptr %t1764, ptr %t1765, ptr %t1766)
  %t1768 = icmp eq i32 %t1767, 0
  br i1 %t1768, label %abi.ok793, label %abi.status.fail794
abi.status.fail794:
  call i32 @xiao_runtime_error_attach_span(i64 2653, i64 2664)
  br label %dynamic.binary.fail791
abi.ok793:
  %t1769 = load %xiao.value, ptr %t1766
  store %xiao.value %t1757, ptr %t1770
  call void @xiao_runtime_value_release_strong(ptr %t1770)
  store %xiao.value %t1758, ptr %t1771
  call void @xiao_runtime_value_release_strong(ptr %t1771)
  br label %dynamic.binary.continue792
dynamic.binary.fail791:
  store %xiao.value %t1758, ptr %t1772
  call void @xiao_runtime_value_release_strong(ptr %t1772)
  br label %dynamic.binary.left.fail790
dynamic.binary.left.fail790:
  store %xiao.value %t1757, ptr %t1773
  call void @xiao_runtime_value_release_strong(ptr %t1773)
  br label %xiao.fn.error
dynamic.binary.continue792:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1769, ptr %slot0
  br label %dynamic.if.merge787
dynamic.if.next786:
  br label %dynamic.if.merge787
dynamic.if.merge787:
  store %xiao.value zeroinitializer, ptr %t1774
  %t1775 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1774)
  %t1776 = icmp eq i32 %t1775, 0
  br i1 %t1776, label %abi.ok795, label %abi.status.fail796
abi.status.fail796:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok795:
  %t1777 = load %xiao.value, ptr %t1774
  %t1778 = extractvalue %xiao.value %t1777, 0
  %t1779 = icmp eq i32 %t1778, 1
  br i1 %t1779, label %dynamic.bool.ok797, label %xiao.fn.error
dynamic.bool.ok797:
  %t1780 = extractvalue %xiao.value %t1777, 1
  %t1781 = trunc i64 %t1780 to i1
  store %xiao.value %t1777, ptr %t1782
  call void @xiao_runtime_value_release_strong(ptr %t1782)
  br i1 %t1781, label %dynamic.if.then798, label %dynamic.if.next799
dynamic.if.then798:
  store %xiao.value zeroinitializer, ptr %t1783
  %t1784 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1783)
  %t1785 = icmp eq i32 %t1784, 0
  br i1 %t1785, label %abi.ok801, label %abi.status.fail802
abi.status.fail802:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok801:
  %t1786 = load %xiao.value, ptr %t1783
  store %xiao.value zeroinitializer, ptr %t1788
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1788, i64 62)
  %t1787 = load %xiao.value, ptr %t1788
  %t1789 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes63, i64 0, i64 0
  %t1790 = insertvalue %xiao.bytes zeroinitializer, ptr %t1789, 0
  %t1791 = insertvalue %xiao.bytes %t1790, i64 3, 1
  store %xiao.bytes %t1791, ptr %t1792
  store %xiao.value %t1786, ptr %t1793
  store %xiao.value %t1787, ptr %t1794
  store %xiao.value zeroinitializer, ptr %t1795
  %t1796 = call i32 @xiao_runtime_value_binary(ptr %t1792, ptr %t1793, ptr %t1794, ptr %t1795)
  %t1797 = icmp eq i32 %t1796, 0
  br i1 %t1797, label %abi.ok806, label %abi.status.fail807
abi.status.fail807:
  call i32 @xiao_runtime_error_attach_span(i64 2696, i64 2707)
  br label %dynamic.binary.fail804
abi.ok806:
  %t1798 = load %xiao.value, ptr %t1795
  store %xiao.value %t1786, ptr %t1799
  call void @xiao_runtime_value_release_strong(ptr %t1799)
  store %xiao.value %t1787, ptr %t1800
  call void @xiao_runtime_value_release_strong(ptr %t1800)
  br label %dynamic.binary.continue805
dynamic.binary.fail804:
  store %xiao.value %t1787, ptr %t1801
  call void @xiao_runtime_value_release_strong(ptr %t1801)
  br label %dynamic.binary.left.fail803
dynamic.binary.left.fail803:
  store %xiao.value %t1786, ptr %t1802
  call void @xiao_runtime_value_release_strong(ptr %t1802)
  br label %xiao.fn.error
dynamic.binary.continue805:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1798, ptr %slot0
  br label %dynamic.if.merge800
dynamic.if.next799:
  br label %dynamic.if.merge800
dynamic.if.merge800:
  store %xiao.value zeroinitializer, ptr %t1803
  %t1804 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1803)
  %t1805 = icmp eq i32 %t1804, 0
  br i1 %t1805, label %abi.ok808, label %abi.status.fail809
abi.status.fail809:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok808:
  %t1806 = load %xiao.value, ptr %t1803
  %t1807 = extractvalue %xiao.value %t1806, 0
  %t1808 = icmp eq i32 %t1807, 1
  br i1 %t1808, label %dynamic.bool.ok810, label %xiao.fn.error
dynamic.bool.ok810:
  %t1809 = extractvalue %xiao.value %t1806, 1
  %t1810 = trunc i64 %t1809 to i1
  store %xiao.value %t1806, ptr %t1811
  call void @xiao_runtime_value_release_strong(ptr %t1811)
  br i1 %t1810, label %dynamic.if.then811, label %dynamic.if.next812
dynamic.if.then811:
  store %xiao.value zeroinitializer, ptr %t1812
  %t1813 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1812)
  %t1814 = icmp eq i32 %t1813, 0
  br i1 %t1814, label %abi.ok814, label %abi.status.fail815
abi.status.fail815:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok814:
  %t1815 = load %xiao.value, ptr %t1812
  store %xiao.value zeroinitializer, ptr %t1817
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1817, i64 63)
  %t1816 = load %xiao.value, ptr %t1817
  %t1818 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes64, i64 0, i64 0
  %t1819 = insertvalue %xiao.bytes zeroinitializer, ptr %t1818, 0
  %t1820 = insertvalue %xiao.bytes %t1819, i64 3, 1
  store %xiao.bytes %t1820, ptr %t1821
  store %xiao.value %t1815, ptr %t1822
  store %xiao.value %t1816, ptr %t1823
  store %xiao.value zeroinitializer, ptr %t1824
  %t1825 = call i32 @xiao_runtime_value_binary(ptr %t1821, ptr %t1822, ptr %t1823, ptr %t1824)
  %t1826 = icmp eq i32 %t1825, 0
  br i1 %t1826, label %abi.ok819, label %abi.status.fail820
abi.status.fail820:
  call i32 @xiao_runtime_error_attach_span(i64 2739, i64 2750)
  br label %dynamic.binary.fail817
abi.ok819:
  %t1827 = load %xiao.value, ptr %t1824
  store %xiao.value %t1815, ptr %t1828
  call void @xiao_runtime_value_release_strong(ptr %t1828)
  store %xiao.value %t1816, ptr %t1829
  call void @xiao_runtime_value_release_strong(ptr %t1829)
  br label %dynamic.binary.continue818
dynamic.binary.fail817:
  store %xiao.value %t1816, ptr %t1830
  call void @xiao_runtime_value_release_strong(ptr %t1830)
  br label %dynamic.binary.left.fail816
dynamic.binary.left.fail816:
  store %xiao.value %t1815, ptr %t1831
  call void @xiao_runtime_value_release_strong(ptr %t1831)
  br label %xiao.fn.error
dynamic.binary.continue818:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1827, ptr %slot0
  br label %dynamic.if.merge813
dynamic.if.next812:
  br label %dynamic.if.merge813
dynamic.if.merge813:
  store %xiao.value zeroinitializer, ptr %t1832
  %t1833 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1832)
  %t1834 = icmp eq i32 %t1833, 0
  br i1 %t1834, label %abi.ok821, label %abi.status.fail822
abi.status.fail822:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok821:
  %t1835 = load %xiao.value, ptr %t1832
  %t1836 = extractvalue %xiao.value %t1835, 0
  %t1837 = icmp eq i32 %t1836, 1
  br i1 %t1837, label %dynamic.bool.ok823, label %xiao.fn.error
dynamic.bool.ok823:
  %t1838 = extractvalue %xiao.value %t1835, 1
  %t1839 = trunc i64 %t1838 to i1
  store %xiao.value %t1835, ptr %t1840
  call void @xiao_runtime_value_release_strong(ptr %t1840)
  br i1 %t1839, label %dynamic.if.then824, label %dynamic.if.next825
dynamic.if.then824:
  store %xiao.value zeroinitializer, ptr %t1841
  %t1842 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1841)
  %t1843 = icmp eq i32 %t1842, 0
  br i1 %t1843, label %abi.ok827, label %abi.status.fail828
abi.status.fail828:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok827:
  %t1844 = load %xiao.value, ptr %t1841
  store %xiao.value zeroinitializer, ptr %t1846
  call void @xiao_runtime_value_int(ptr sret(%xiao.value) %t1846, i64 64)
  %t1845 = load %xiao.value, ptr %t1846
  %t1847 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes65, i64 0, i64 0
  %t1848 = insertvalue %xiao.bytes zeroinitializer, ptr %t1847, 0
  %t1849 = insertvalue %xiao.bytes %t1848, i64 3, 1
  store %xiao.bytes %t1849, ptr %t1850
  store %xiao.value %t1844, ptr %t1851
  store %xiao.value %t1845, ptr %t1852
  store %xiao.value zeroinitializer, ptr %t1853
  %t1854 = call i32 @xiao_runtime_value_binary(ptr %t1850, ptr %t1851, ptr %t1852, ptr %t1853)
  %t1855 = icmp eq i32 %t1854, 0
  br i1 %t1855, label %abi.ok832, label %abi.status.fail833
abi.status.fail833:
  call i32 @xiao_runtime_error_attach_span(i64 2782, i64 2793)
  br label %dynamic.binary.fail830
abi.ok832:
  %t1856 = load %xiao.value, ptr %t1853
  store %xiao.value %t1844, ptr %t1857
  call void @xiao_runtime_value_release_strong(ptr %t1857)
  store %xiao.value %t1845, ptr %t1858
  call void @xiao_runtime_value_release_strong(ptr %t1858)
  br label %dynamic.binary.continue831
dynamic.binary.fail830:
  store %xiao.value %t1845, ptr %t1859
  call void @xiao_runtime_value_release_strong(ptr %t1859)
  br label %dynamic.binary.left.fail829
dynamic.binary.left.fail829:
  store %xiao.value %t1844, ptr %t1860
  call void @xiao_runtime_value_release_strong(ptr %t1860)
  br label %xiao.fn.error
dynamic.binary.continue831:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1856, ptr %slot0
  br label %dynamic.if.merge826
dynamic.if.next825:
  br label %dynamic.if.merge826
dynamic.if.merge826:
  store %xiao.value zeroinitializer, ptr %t1861
  %t1862 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1861)
  %t1863 = icmp eq i32 %t1862, 0
  br i1 %t1863, label %abi.ok834, label %abi.status.fail835
abi.status.fail835:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok834:
  %t1864 = load %xiao.value, ptr %t1861
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t1864, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t1865 = call i32 @xiao_runtime_error_class()
  %t1866 = icmp eq i32 %t1865, 0
  br i1 %t1866, label %abi.ok836, label %abi.status.fail837
abi.status.fail837:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2816)
  br label %xiao.fn.error
abi.ok836:
  %t1867 = load ptr, ptr %xiao.return.source
  %t1868 = icmp ne ptr %t1867, null
  br i1 %t1868, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t1869 = load i1, ptr %xiao.return.temporary
  br i1 %t1869, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t1870 = call i32 @xiao_runtime_value_copy(ptr %t1867, ptr %xiao.function.result)
  %t1871 = icmp eq i32 %t1870, 0
  br i1 %t1871, label %abi.ok838, label %abi.status.fail839
abi.status.fail839:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok838:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t1872 = load %xiao.value, ptr %t1867
  store %xiao.value %t1872, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t1867
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t1873 = call i32 @xiao_runtime_error_class()
  %t1874 = icmp eq i32 %t1873, 0
  br i1 %t1874, label %abi.ok840, label %abi.status.fail841
abi.status.fail841:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2816)
  br label %xiao.fn.error
abi.ok840:
  ret void
xiao.fn.error:
  %t1875 = call i32 @xiao_runtime_error_class()
  %t1876 = icmp eq i32 %t1875, 2
  br i1 %t1876, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t1877 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes66, i64 0, i64 0
  %t1878 = insertvalue %xiao.bytes zeroinitializer, ptr %t1877, 0
  %t1879 = insertvalue %xiao.bytes %t1878, i64 5, 1
  store %xiao.bytes %t1879, ptr %t1880
  %t1881 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes67, i64 0, i64 0
  %t1882 = insertvalue %xiao.bytes zeroinitializer, ptr %t1881, 0
  %t1883 = insertvalue %xiao.bytes %t1882, i64 12, 1
  store %xiao.bytes %t1883, ptr %t1884
  call void @xiao_runtime_error_push_native_frame(ptr %t1880, ptr %t1884, i64 0, i64 2816)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

