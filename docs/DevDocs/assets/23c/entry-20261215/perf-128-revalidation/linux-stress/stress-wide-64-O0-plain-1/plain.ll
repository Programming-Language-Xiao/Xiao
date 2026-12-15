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
  %slot0 = alloca %xiao.value
  %t7 = alloca %xiao.value, i64 1
  %t10 = alloca ptr
  %t13 = alloca %xiao.value
  %t19 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t23 = alloca i64
  %t27 = alloca i64
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t35 = alloca %xiao.value
  %t39 = alloca %xiao.value, i64 1
  %t43 = alloca %xiao.value
  %t45 = alloca %xiao.value
  %t51 = alloca %xiao.value
  %t53 = alloca %xiao.value
  %t57 = alloca %xiao.value, i64 1
  %t61 = alloca %xiao.value
  %t63 = alloca %xiao.value
  %t64 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t70 = alloca %xiao.value, i64 1
  %t74 = alloca %xiao.value
  %t76 = alloca %xiao.value
  store %xiao.value zeroinitializer, ptr %xiao.generated.site0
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
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.error.terminal
abi.ok0:
  %t5 = call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail
abi.entry.ok:
  %t8 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t9 = getelementptr %xiao.value, ptr %t7, i64 0
  store %xiao.value %t8, ptr %t9
  store ptr null, ptr %t10
  %t11 = call i32 @xiao_runtime_array_new(ptr %t7, i64 1, ptr %t10)
  %t12 = icmp eq i32 %t11, 0
  br i1 %t12, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.error.terminal
abi.ok2:
  store %xiao.value %t8, ptr %t13
  call void @xiao_runtime_value_release_strong(ptr %t13)
  %t14 = load ptr, ptr %t10
  %t15 = call %xiao.value @xiao_runtime_value_array_owned(ptr %t14)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  store %xiao.value %t15, ptr %xiao.generated.site0
  %t16 = getelementptr inbounds [9 x i8], ptr @.xiao.bytes1, i64 0, i64 0
  %t17 = insertvalue %xiao.bytes zeroinitializer, ptr %t16, 0
  %t18 = insertvalue %xiao.bytes %t17, i64 8, 1
  store %xiao.value %t15, ptr %t19
  %t20 = call i32 @xiao_runtime_dynamic_check(%xiao.bytes %t18, ptr %t19)
  %t21 = icmp eq i32 %t20, 0
  br i1 %t21, label %abi.ok6, label %abi.status.fail7
abi.status.fail7:
  call i32 @xiao_runtime_error_attach_span(i64 2830, i64 2833)
  br label %dynamic.for.fail4
abi.ok6:
  store %xiao.value %t15, ptr %t22
  store i64 0, ptr %t23
  %t24 = call i32 @xiao_runtime_value_iter_len(ptr %t22, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 2830, i64 2833)
  br label %dynamic.for.fail4
abi.ok8:
  %t26 = load i64, ptr %t23
  store i64 0, ptr %t27
  br label %dynamic.for.cond10
dynamic.for.cond10:
  %t28 = load i64, ptr %t27
  %t29 = icmp ult i64 %t28, %t26
  br i1 %t29, label %dynamic.for.body11, label %dynamic.for.end13
dynamic.for.body11:
  store %xiao.value %t15, ptr %t30
  store %xiao.value zeroinitializer, ptr %t31
  %t32 = call i32 @xiao_runtime_value_iter_get(ptr %t30, i64 %t28, ptr %t31)
  %t33 = icmp eq i32 %t32, 0
  br i1 %t33, label %abi.ok14, label %abi.status.fail15
abi.status.fail15:
  call i32 @xiao_runtime_error_attach_span(i64 2820, i64 2826)
  br label %dynamic.for.fail4
abi.ok14:
  %t34 = load %xiao.value, ptr %t31
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t34, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t35
  %t36 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t35)
  %t37 = icmp eq i32 %t36, 0
  br i1 %t37, label %abi.ok16, label %abi.status.fail17
abi.status.fail17:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %dynamic.for.fail4
abi.ok16:
  %t38 = load %xiao.value, ptr %t35
  %t40 = getelementptr inbounds %xiao.value, ptr %t39, i64 0
  store %xiao.value %t38, ptr %t40
  %t41 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t39, i64 1, i64 127)
  %t42 = icmp eq i32 %t41, 0
  br i1 %t42, label %abi.ok18, label %abi.status.fail19
abi.status.fail19:
  call i32 @xiao_runtime_error_attach_span(i64 2839, i64 2852)
  br label %dynamic.for.fail4
abi.ok18:
  store %xiao.value %t38, ptr %t43
  call void @xiao_runtime_value_release_strong(ptr %t43)
  %t44 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t44, ptr %t45
  call void @xiao_runtime_value_release_strong(ptr %t45)
  br label %dynamic.for.advance12
dynamic.for.advance12:
  %t46 = add i64 %t28, 1
  store i64 %t46, ptr %t27
  br label %dynamic.for.cond10
dynamic.for.end13:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %dynamic.for.continue5
dynamic.for.fail4:
  %t47 = call i32 @xiao_runtime_error_class()
  %t48 = icmp eq i32 %t47, 2
  br i1 %t48, label %xiao.error.terminal, label %dynamic.error-cleanup.recoverable21
dynamic.error-cleanup.recoverable21:
  br label %dynamic.for.source-cleanup20
dynamic.for.source-cleanup20:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.terminal
dynamic.for.continue5:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t49 = call i32 @xiao_runtime_error_class()
  %t50 = icmp eq i32 %t49, 0
  br i1 %t50, label %abi.error.ok22, label %abi.error.fail23
abi.error.fail23:
  call i32 @xiao_runtime_error_attach_span(i64 2816, i64 2854)
  br label %xiao.error.terminal
abi.error.ok22:
  store %xiao.value zeroinitializer, ptr %t51
  %t52 = call %xiao.value @xiao_runtime_value_bool(i8 0)
  store %xiao.value %t52, ptr %t51
  br label %dynamic.call.arguments.ready25
dynamic.call.arguments.fail24:
  call void @xiao_runtime_value_release_strong(ptr %t51)
  br label %xiao.error.terminal
dynamic.call.arguments.ready25:
  store %xiao.value zeroinitializer, ptr %t53
  call void @xiao.fn.ceeabc0ca053249f(ptr %t53, ptr %t51)
  call void @xiao_runtime_value_release_strong(ptr %t51)
  %t54 = call i32 @xiao_runtime_error_class()
  %t55 = icmp eq i32 %t54, 0
  br i1 %t55, label %dynamic.call.ok26, label %dynamic.call.fail27
dynamic.call.fail27:
  br label %xiao.error.terminal
dynamic.call.ok26:
  %t56 = load %xiao.value, ptr %t53
  %t58 = getelementptr inbounds %xiao.value, ptr %t57, i64 0
  store %xiao.value %t56, ptr %t58
  %t59 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t57, i64 1, i64 127)
  %t60 = icmp eq i32 %t59, 0
  br i1 %t60, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 2854, i64 2880)
  br label %xiao.error.terminal
abi.ok28:
  store %xiao.value %t56, ptr %t61
  call void @xiao_runtime_value_release_strong(ptr %t61)
  %t62 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t62, ptr %t63
  call void @xiao_runtime_value_release_strong(ptr %t63)
  store %xiao.value zeroinitializer, ptr %t64
  %t65 = call %xiao.value @xiao_runtime_value_bool(i8 1)
  store %xiao.value %t65, ptr %t64
  br label %dynamic.call.arguments.ready31
dynamic.call.arguments.fail30:
  call void @xiao_runtime_value_release_strong(ptr %t64)
  br label %xiao.error.terminal
dynamic.call.arguments.ready31:
  store %xiao.value zeroinitializer, ptr %t66
  call void @xiao.fn.ceeabc0ca053249f(ptr %t66, ptr %t64)
  call void @xiao_runtime_value_release_strong(ptr %t64)
  %t67 = call i32 @xiao_runtime_error_class()
  %t68 = icmp eq i32 %t67, 0
  br i1 %t68, label %dynamic.call.ok32, label %dynamic.call.fail33
dynamic.call.fail33:
  br label %xiao.error.terminal
dynamic.call.ok32:
  %t69 = load %xiao.value, ptr %t66
  %t71 = getelementptr inbounds %xiao.value, ptr %t70, i64 0
  store %xiao.value %t69, ptr %t71
  %t72 = call i32 @xiao_runtime_print_values_with_capabilities(ptr %t70, i64 1, i64 127)
  %t73 = icmp eq i32 %t72, 0
  br i1 %t73, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 2882, i64 2907)
  br label %xiao.error.terminal
abi.ok34:
  store %xiao.value %t69, ptr %t74
  call void @xiao_runtime_value_release_strong(ptr %t74)
  %t75 = call %xiao.value @xiao_runtime_value_none()
  store %xiao.value %t75, ptr %t76
  call void @xiao_runtime_value_release_strong(ptr %t76)
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  %t77 = call i32 @xiao_runtime_error_class()
  %t78 = icmp eq i32 %t77, 0
  br i1 %t78, label %abi.ok36, label %abi.status.fail37
abi.status.fail37:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.error.terminal
abi.ok36:
  call void @xiao_runtime_release_trace_flush()
  ret void
xiao.error.terminal:
  %t79 = call i32 @xiao_runtime_error_class()
  %t80 = icmp eq i32 %t79, 2
  br i1 %t80, label %xiao.error.report38, label %xiao.error.unmatched39
xiao.error.unmatched39:
  call void @xiao_runtime_value_release_strong(ptr %xiao.generated.site0)
  br label %xiao.error.report38
xiao.error.report38:
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t81 = call i32 @xiao_runtime_error_exit_code()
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
  %t12 = alloca %xiao.value
  %t13 = alloca %xiao.value
  %t21 = alloca %xiao.value
  %t22 = alloca %xiao.value
  %t23 = alloca %xiao.value
  %t27 = alloca %xiao.value
  %t28 = alloca %xiao.value
  %t29 = alloca %xiao.value
  %t30 = alloca %xiao.value
  %t31 = alloca %xiao.value
  %t39 = alloca %xiao.value
  %t40 = alloca %xiao.value
  %t48 = alloca %xiao.value
  %t49 = alloca %xiao.value
  %t50 = alloca %xiao.value
  %t54 = alloca %xiao.value
  %t55 = alloca %xiao.value
  %t56 = alloca %xiao.value
  %t57 = alloca %xiao.value
  %t58 = alloca %xiao.value
  %t66 = alloca %xiao.value
  %t67 = alloca %xiao.value
  %t75 = alloca %xiao.value
  %t76 = alloca %xiao.value
  %t77 = alloca %xiao.value
  %t81 = alloca %xiao.value
  %t82 = alloca %xiao.value
  %t83 = alloca %xiao.value
  %t84 = alloca %xiao.value
  %t85 = alloca %xiao.value
  %t93 = alloca %xiao.value
  %t94 = alloca %xiao.value
  %t102 = alloca %xiao.value
  %t103 = alloca %xiao.value
  %t104 = alloca %xiao.value
  %t108 = alloca %xiao.value
  %t109 = alloca %xiao.value
  %t110 = alloca %xiao.value
  %t111 = alloca %xiao.value
  %t112 = alloca %xiao.value
  %t120 = alloca %xiao.value
  %t121 = alloca %xiao.value
  %t129 = alloca %xiao.value
  %t130 = alloca %xiao.value
  %t131 = alloca %xiao.value
  %t135 = alloca %xiao.value
  %t136 = alloca %xiao.value
  %t137 = alloca %xiao.value
  %t138 = alloca %xiao.value
  %t139 = alloca %xiao.value
  %t147 = alloca %xiao.value
  %t148 = alloca %xiao.value
  %t156 = alloca %xiao.value
  %t157 = alloca %xiao.value
  %t158 = alloca %xiao.value
  %t162 = alloca %xiao.value
  %t163 = alloca %xiao.value
  %t164 = alloca %xiao.value
  %t165 = alloca %xiao.value
  %t166 = alloca %xiao.value
  %t174 = alloca %xiao.value
  %t175 = alloca %xiao.value
  %t183 = alloca %xiao.value
  %t184 = alloca %xiao.value
  %t185 = alloca %xiao.value
  %t189 = alloca %xiao.value
  %t190 = alloca %xiao.value
  %t191 = alloca %xiao.value
  %t192 = alloca %xiao.value
  %t193 = alloca %xiao.value
  %t201 = alloca %xiao.value
  %t202 = alloca %xiao.value
  %t210 = alloca %xiao.value
  %t211 = alloca %xiao.value
  %t212 = alloca %xiao.value
  %t216 = alloca %xiao.value
  %t217 = alloca %xiao.value
  %t218 = alloca %xiao.value
  %t219 = alloca %xiao.value
  %t220 = alloca %xiao.value
  %t228 = alloca %xiao.value
  %t229 = alloca %xiao.value
  %t237 = alloca %xiao.value
  %t238 = alloca %xiao.value
  %t239 = alloca %xiao.value
  %t243 = alloca %xiao.value
  %t244 = alloca %xiao.value
  %t245 = alloca %xiao.value
  %t246 = alloca %xiao.value
  %t247 = alloca %xiao.value
  %t255 = alloca %xiao.value
  %t256 = alloca %xiao.value
  %t264 = alloca %xiao.value
  %t265 = alloca %xiao.value
  %t266 = alloca %xiao.value
  %t270 = alloca %xiao.value
  %t271 = alloca %xiao.value
  %t272 = alloca %xiao.value
  %t273 = alloca %xiao.value
  %t274 = alloca %xiao.value
  %t282 = alloca %xiao.value
  %t283 = alloca %xiao.value
  %t291 = alloca %xiao.value
  %t292 = alloca %xiao.value
  %t293 = alloca %xiao.value
  %t297 = alloca %xiao.value
  %t298 = alloca %xiao.value
  %t299 = alloca %xiao.value
  %t300 = alloca %xiao.value
  %t301 = alloca %xiao.value
  %t309 = alloca %xiao.value
  %t310 = alloca %xiao.value
  %t318 = alloca %xiao.value
  %t319 = alloca %xiao.value
  %t320 = alloca %xiao.value
  %t324 = alloca %xiao.value
  %t325 = alloca %xiao.value
  %t326 = alloca %xiao.value
  %t327 = alloca %xiao.value
  %t328 = alloca %xiao.value
  %t336 = alloca %xiao.value
  %t337 = alloca %xiao.value
  %t345 = alloca %xiao.value
  %t346 = alloca %xiao.value
  %t347 = alloca %xiao.value
  %t351 = alloca %xiao.value
  %t352 = alloca %xiao.value
  %t353 = alloca %xiao.value
  %t354 = alloca %xiao.value
  %t355 = alloca %xiao.value
  %t363 = alloca %xiao.value
  %t364 = alloca %xiao.value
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
  %t399 = alloca %xiao.value
  %t400 = alloca %xiao.value
  %t401 = alloca %xiao.value
  %t405 = alloca %xiao.value
  %t406 = alloca %xiao.value
  %t407 = alloca %xiao.value
  %t408 = alloca %xiao.value
  %t409 = alloca %xiao.value
  %t417 = alloca %xiao.value
  %t418 = alloca %xiao.value
  %t426 = alloca %xiao.value
  %t427 = alloca %xiao.value
  %t428 = alloca %xiao.value
  %t432 = alloca %xiao.value
  %t433 = alloca %xiao.value
  %t434 = alloca %xiao.value
  %t435 = alloca %xiao.value
  %t436 = alloca %xiao.value
  %t444 = alloca %xiao.value
  %t445 = alloca %xiao.value
  %t453 = alloca %xiao.value
  %t454 = alloca %xiao.value
  %t455 = alloca %xiao.value
  %t459 = alloca %xiao.value
  %t460 = alloca %xiao.value
  %t461 = alloca %xiao.value
  %t462 = alloca %xiao.value
  %t463 = alloca %xiao.value
  %t471 = alloca %xiao.value
  %t472 = alloca %xiao.value
  %t480 = alloca %xiao.value
  %t481 = alloca %xiao.value
  %t482 = alloca %xiao.value
  %t486 = alloca %xiao.value
  %t487 = alloca %xiao.value
  %t488 = alloca %xiao.value
  %t489 = alloca %xiao.value
  %t490 = alloca %xiao.value
  %t498 = alloca %xiao.value
  %t499 = alloca %xiao.value
  %t507 = alloca %xiao.value
  %t508 = alloca %xiao.value
  %t509 = alloca %xiao.value
  %t513 = alloca %xiao.value
  %t514 = alloca %xiao.value
  %t515 = alloca %xiao.value
  %t516 = alloca %xiao.value
  %t517 = alloca %xiao.value
  %t525 = alloca %xiao.value
  %t526 = alloca %xiao.value
  %t534 = alloca %xiao.value
  %t535 = alloca %xiao.value
  %t536 = alloca %xiao.value
  %t540 = alloca %xiao.value
  %t541 = alloca %xiao.value
  %t542 = alloca %xiao.value
  %t543 = alloca %xiao.value
  %t544 = alloca %xiao.value
  %t552 = alloca %xiao.value
  %t553 = alloca %xiao.value
  %t561 = alloca %xiao.value
  %t562 = alloca %xiao.value
  %t563 = alloca %xiao.value
  %t567 = alloca %xiao.value
  %t568 = alloca %xiao.value
  %t569 = alloca %xiao.value
  %t570 = alloca %xiao.value
  %t571 = alloca %xiao.value
  %t579 = alloca %xiao.value
  %t580 = alloca %xiao.value
  %t588 = alloca %xiao.value
  %t589 = alloca %xiao.value
  %t590 = alloca %xiao.value
  %t594 = alloca %xiao.value
  %t595 = alloca %xiao.value
  %t596 = alloca %xiao.value
  %t597 = alloca %xiao.value
  %t598 = alloca %xiao.value
  %t606 = alloca %xiao.value
  %t607 = alloca %xiao.value
  %t615 = alloca %xiao.value
  %t616 = alloca %xiao.value
  %t617 = alloca %xiao.value
  %t621 = alloca %xiao.value
  %t622 = alloca %xiao.value
  %t623 = alloca %xiao.value
  %t624 = alloca %xiao.value
  %t625 = alloca %xiao.value
  %t633 = alloca %xiao.value
  %t634 = alloca %xiao.value
  %t642 = alloca %xiao.value
  %t643 = alloca %xiao.value
  %t644 = alloca %xiao.value
  %t648 = alloca %xiao.value
  %t649 = alloca %xiao.value
  %t650 = alloca %xiao.value
  %t651 = alloca %xiao.value
  %t652 = alloca %xiao.value
  %t660 = alloca %xiao.value
  %t661 = alloca %xiao.value
  %t669 = alloca %xiao.value
  %t670 = alloca %xiao.value
  %t671 = alloca %xiao.value
  %t675 = alloca %xiao.value
  %t676 = alloca %xiao.value
  %t677 = alloca %xiao.value
  %t678 = alloca %xiao.value
  %t679 = alloca %xiao.value
  %t687 = alloca %xiao.value
  %t688 = alloca %xiao.value
  %t696 = alloca %xiao.value
  %t697 = alloca %xiao.value
  %t698 = alloca %xiao.value
  %t702 = alloca %xiao.value
  %t703 = alloca %xiao.value
  %t704 = alloca %xiao.value
  %t705 = alloca %xiao.value
  %t706 = alloca %xiao.value
  %t714 = alloca %xiao.value
  %t715 = alloca %xiao.value
  %t723 = alloca %xiao.value
  %t724 = alloca %xiao.value
  %t725 = alloca %xiao.value
  %t729 = alloca %xiao.value
  %t730 = alloca %xiao.value
  %t731 = alloca %xiao.value
  %t732 = alloca %xiao.value
  %t733 = alloca %xiao.value
  %t741 = alloca %xiao.value
  %t742 = alloca %xiao.value
  %t750 = alloca %xiao.value
  %t751 = alloca %xiao.value
  %t752 = alloca %xiao.value
  %t756 = alloca %xiao.value
  %t757 = alloca %xiao.value
  %t758 = alloca %xiao.value
  %t759 = alloca %xiao.value
  %t760 = alloca %xiao.value
  %t768 = alloca %xiao.value
  %t769 = alloca %xiao.value
  %t777 = alloca %xiao.value
  %t778 = alloca %xiao.value
  %t779 = alloca %xiao.value
  %t783 = alloca %xiao.value
  %t784 = alloca %xiao.value
  %t785 = alloca %xiao.value
  %t786 = alloca %xiao.value
  %t787 = alloca %xiao.value
  %t795 = alloca %xiao.value
  %t796 = alloca %xiao.value
  %t804 = alloca %xiao.value
  %t805 = alloca %xiao.value
  %t806 = alloca %xiao.value
  %t810 = alloca %xiao.value
  %t811 = alloca %xiao.value
  %t812 = alloca %xiao.value
  %t813 = alloca %xiao.value
  %t814 = alloca %xiao.value
  %t822 = alloca %xiao.value
  %t823 = alloca %xiao.value
  %t831 = alloca %xiao.value
  %t832 = alloca %xiao.value
  %t833 = alloca %xiao.value
  %t837 = alloca %xiao.value
  %t838 = alloca %xiao.value
  %t839 = alloca %xiao.value
  %t840 = alloca %xiao.value
  %t841 = alloca %xiao.value
  %t849 = alloca %xiao.value
  %t850 = alloca %xiao.value
  %t858 = alloca %xiao.value
  %t859 = alloca %xiao.value
  %t860 = alloca %xiao.value
  %t864 = alloca %xiao.value
  %t865 = alloca %xiao.value
  %t866 = alloca %xiao.value
  %t867 = alloca %xiao.value
  %t868 = alloca %xiao.value
  %t876 = alloca %xiao.value
  %t877 = alloca %xiao.value
  %t885 = alloca %xiao.value
  %t886 = alloca %xiao.value
  %t887 = alloca %xiao.value
  %t891 = alloca %xiao.value
  %t892 = alloca %xiao.value
  %t893 = alloca %xiao.value
  %t894 = alloca %xiao.value
  %t895 = alloca %xiao.value
  %t903 = alloca %xiao.value
  %t904 = alloca %xiao.value
  %t912 = alloca %xiao.value
  %t913 = alloca %xiao.value
  %t914 = alloca %xiao.value
  %t918 = alloca %xiao.value
  %t919 = alloca %xiao.value
  %t920 = alloca %xiao.value
  %t921 = alloca %xiao.value
  %t922 = alloca %xiao.value
  %t930 = alloca %xiao.value
  %t931 = alloca %xiao.value
  %t939 = alloca %xiao.value
  %t940 = alloca %xiao.value
  %t941 = alloca %xiao.value
  %t945 = alloca %xiao.value
  %t946 = alloca %xiao.value
  %t947 = alloca %xiao.value
  %t948 = alloca %xiao.value
  %t949 = alloca %xiao.value
  %t957 = alloca %xiao.value
  %t958 = alloca %xiao.value
  %t966 = alloca %xiao.value
  %t967 = alloca %xiao.value
  %t968 = alloca %xiao.value
  %t972 = alloca %xiao.value
  %t973 = alloca %xiao.value
  %t974 = alloca %xiao.value
  %t975 = alloca %xiao.value
  %t976 = alloca %xiao.value
  %t984 = alloca %xiao.value
  %t985 = alloca %xiao.value
  %t993 = alloca %xiao.value
  %t994 = alloca %xiao.value
  %t995 = alloca %xiao.value
  %t999 = alloca %xiao.value
  %t1000 = alloca %xiao.value
  %t1001 = alloca %xiao.value
  %t1002 = alloca %xiao.value
  %t1003 = alloca %xiao.value
  %t1011 = alloca %xiao.value
  %t1012 = alloca %xiao.value
  %t1020 = alloca %xiao.value
  %t1021 = alloca %xiao.value
  %t1022 = alloca %xiao.value
  %t1026 = alloca %xiao.value
  %t1027 = alloca %xiao.value
  %t1028 = alloca %xiao.value
  %t1029 = alloca %xiao.value
  %t1030 = alloca %xiao.value
  %t1038 = alloca %xiao.value
  %t1039 = alloca %xiao.value
  %t1047 = alloca %xiao.value
  %t1048 = alloca %xiao.value
  %t1049 = alloca %xiao.value
  %t1053 = alloca %xiao.value
  %t1054 = alloca %xiao.value
  %t1055 = alloca %xiao.value
  %t1056 = alloca %xiao.value
  %t1057 = alloca %xiao.value
  %t1065 = alloca %xiao.value
  %t1066 = alloca %xiao.value
  %t1074 = alloca %xiao.value
  %t1075 = alloca %xiao.value
  %t1076 = alloca %xiao.value
  %t1080 = alloca %xiao.value
  %t1081 = alloca %xiao.value
  %t1082 = alloca %xiao.value
  %t1083 = alloca %xiao.value
  %t1084 = alloca %xiao.value
  %t1092 = alloca %xiao.value
  %t1093 = alloca %xiao.value
  %t1101 = alloca %xiao.value
  %t1102 = alloca %xiao.value
  %t1103 = alloca %xiao.value
  %t1107 = alloca %xiao.value
  %t1108 = alloca %xiao.value
  %t1109 = alloca %xiao.value
  %t1110 = alloca %xiao.value
  %t1111 = alloca %xiao.value
  %t1119 = alloca %xiao.value
  %t1120 = alloca %xiao.value
  %t1128 = alloca %xiao.value
  %t1129 = alloca %xiao.value
  %t1130 = alloca %xiao.value
  %t1134 = alloca %xiao.value
  %t1135 = alloca %xiao.value
  %t1136 = alloca %xiao.value
  %t1137 = alloca %xiao.value
  %t1138 = alloca %xiao.value
  %t1146 = alloca %xiao.value
  %t1147 = alloca %xiao.value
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
  %t1182 = alloca %xiao.value
  %t1183 = alloca %xiao.value
  %t1184 = alloca %xiao.value
  %t1188 = alloca %xiao.value
  %t1189 = alloca %xiao.value
  %t1190 = alloca %xiao.value
  %t1191 = alloca %xiao.value
  %t1192 = alloca %xiao.value
  %t1200 = alloca %xiao.value
  %t1201 = alloca %xiao.value
  %t1209 = alloca %xiao.value
  %t1210 = alloca %xiao.value
  %t1211 = alloca %xiao.value
  %t1215 = alloca %xiao.value
  %t1216 = alloca %xiao.value
  %t1217 = alloca %xiao.value
  %t1218 = alloca %xiao.value
  %t1219 = alloca %xiao.value
  %t1227 = alloca %xiao.value
  %t1228 = alloca %xiao.value
  %t1236 = alloca %xiao.value
  %t1237 = alloca %xiao.value
  %t1238 = alloca %xiao.value
  %t1242 = alloca %xiao.value
  %t1243 = alloca %xiao.value
  %t1244 = alloca %xiao.value
  %t1245 = alloca %xiao.value
  %t1246 = alloca %xiao.value
  %t1254 = alloca %xiao.value
  %t1255 = alloca %xiao.value
  %t1263 = alloca %xiao.value
  %t1264 = alloca %xiao.value
  %t1265 = alloca %xiao.value
  %t1269 = alloca %xiao.value
  %t1270 = alloca %xiao.value
  %t1271 = alloca %xiao.value
  %t1272 = alloca %xiao.value
  %t1273 = alloca %xiao.value
  %t1281 = alloca %xiao.value
  %t1282 = alloca %xiao.value
  %t1290 = alloca %xiao.value
  %t1291 = alloca %xiao.value
  %t1292 = alloca %xiao.value
  %t1296 = alloca %xiao.value
  %t1297 = alloca %xiao.value
  %t1298 = alloca %xiao.value
  %t1299 = alloca %xiao.value
  %t1300 = alloca %xiao.value
  %t1308 = alloca %xiao.value
  %t1309 = alloca %xiao.value
  %t1317 = alloca %xiao.value
  %t1318 = alloca %xiao.value
  %t1319 = alloca %xiao.value
  %t1323 = alloca %xiao.value
  %t1324 = alloca %xiao.value
  %t1325 = alloca %xiao.value
  %t1326 = alloca %xiao.value
  %t1327 = alloca %xiao.value
  %t1335 = alloca %xiao.value
  %t1336 = alloca %xiao.value
  %t1344 = alloca %xiao.value
  %t1345 = alloca %xiao.value
  %t1346 = alloca %xiao.value
  %t1350 = alloca %xiao.value
  %t1351 = alloca %xiao.value
  %t1352 = alloca %xiao.value
  %t1353 = alloca %xiao.value
  %t1354 = alloca %xiao.value
  %t1362 = alloca %xiao.value
  %t1363 = alloca %xiao.value
  %t1371 = alloca %xiao.value
  %t1372 = alloca %xiao.value
  %t1373 = alloca %xiao.value
  %t1377 = alloca %xiao.value
  %t1378 = alloca %xiao.value
  %t1379 = alloca %xiao.value
  %t1380 = alloca %xiao.value
  %t1381 = alloca %xiao.value
  %t1389 = alloca %xiao.value
  %t1390 = alloca %xiao.value
  %t1398 = alloca %xiao.value
  %t1399 = alloca %xiao.value
  %t1400 = alloca %xiao.value
  %t1404 = alloca %xiao.value
  %t1405 = alloca %xiao.value
  %t1406 = alloca %xiao.value
  %t1407 = alloca %xiao.value
  %t1408 = alloca %xiao.value
  %t1416 = alloca %xiao.value
  %t1417 = alloca %xiao.value
  %t1425 = alloca %xiao.value
  %t1426 = alloca %xiao.value
  %t1427 = alloca %xiao.value
  %t1431 = alloca %xiao.value
  %t1432 = alloca %xiao.value
  %t1433 = alloca %xiao.value
  %t1434 = alloca %xiao.value
  %t1435 = alloca %xiao.value
  %t1443 = alloca %xiao.value
  %t1444 = alloca %xiao.value
  %t1452 = alloca %xiao.value
  %t1453 = alloca %xiao.value
  %t1454 = alloca %xiao.value
  %t1458 = alloca %xiao.value
  %t1459 = alloca %xiao.value
  %t1460 = alloca %xiao.value
  %t1461 = alloca %xiao.value
  %t1462 = alloca %xiao.value
  %t1470 = alloca %xiao.value
  %t1471 = alloca %xiao.value
  %t1479 = alloca %xiao.value
  %t1480 = alloca %xiao.value
  %t1481 = alloca %xiao.value
  %t1485 = alloca %xiao.value
  %t1486 = alloca %xiao.value
  %t1487 = alloca %xiao.value
  %t1488 = alloca %xiao.value
  %t1489 = alloca %xiao.value
  %t1497 = alloca %xiao.value
  %t1498 = alloca %xiao.value
  %t1506 = alloca %xiao.value
  %t1507 = alloca %xiao.value
  %t1508 = alloca %xiao.value
  %t1512 = alloca %xiao.value
  %t1513 = alloca %xiao.value
  %t1514 = alloca %xiao.value
  %t1515 = alloca %xiao.value
  %t1516 = alloca %xiao.value
  %t1524 = alloca %xiao.value
  %t1525 = alloca %xiao.value
  %t1533 = alloca %xiao.value
  %t1534 = alloca %xiao.value
  %t1535 = alloca %xiao.value
  %t1539 = alloca %xiao.value
  %t1540 = alloca %xiao.value
  %t1541 = alloca %xiao.value
  %t1542 = alloca %xiao.value
  %t1543 = alloca %xiao.value
  %t1551 = alloca %xiao.value
  %t1552 = alloca %xiao.value
  %t1560 = alloca %xiao.value
  %t1561 = alloca %xiao.value
  %t1562 = alloca %xiao.value
  %t1566 = alloca %xiao.value
  %t1567 = alloca %xiao.value
  %t1568 = alloca %xiao.value
  %t1569 = alloca %xiao.value
  %t1570 = alloca %xiao.value
  %t1578 = alloca %xiao.value
  %t1579 = alloca %xiao.value
  %t1587 = alloca %xiao.value
  %t1588 = alloca %xiao.value
  %t1589 = alloca %xiao.value
  %t1593 = alloca %xiao.value
  %t1594 = alloca %xiao.value
  %t1595 = alloca %xiao.value
  %t1596 = alloca %xiao.value
  %t1597 = alloca %xiao.value
  %t1605 = alloca %xiao.value
  %t1606 = alloca %xiao.value
  %t1614 = alloca %xiao.value
  %t1615 = alloca %xiao.value
  %t1616 = alloca %xiao.value
  %t1620 = alloca %xiao.value
  %t1621 = alloca %xiao.value
  %t1622 = alloca %xiao.value
  %t1623 = alloca %xiao.value
  %t1624 = alloca %xiao.value
  %t1632 = alloca %xiao.value
  %t1633 = alloca %xiao.value
  %t1641 = alloca %xiao.value
  %t1642 = alloca %xiao.value
  %t1643 = alloca %xiao.value
  %t1647 = alloca %xiao.value
  %t1648 = alloca %xiao.value
  %t1649 = alloca %xiao.value
  %t1650 = alloca %xiao.value
  %t1651 = alloca %xiao.value
  %t1659 = alloca %xiao.value
  %t1660 = alloca %xiao.value
  %t1668 = alloca %xiao.value
  %t1669 = alloca %xiao.value
  %t1670 = alloca %xiao.value
  %t1674 = alloca %xiao.value
  %t1675 = alloca %xiao.value
  %t1676 = alloca %xiao.value
  %t1677 = alloca %xiao.value
  %t1678 = alloca %xiao.value
  %t1686 = alloca %xiao.value
  %t1687 = alloca %xiao.value
  %t1695 = alloca %xiao.value
  %t1696 = alloca %xiao.value
  %t1697 = alloca %xiao.value
  %t1701 = alloca %xiao.value
  %t1702 = alloca %xiao.value
  %t1703 = alloca %xiao.value
  %t1704 = alloca %xiao.value
  %t1705 = alloca %xiao.value
  %t1713 = alloca %xiao.value
  %t1714 = alloca %xiao.value
  %t1722 = alloca %xiao.value
  %t1723 = alloca %xiao.value
  %t1724 = alloca %xiao.value
  %t1728 = alloca %xiao.value
  %t1729 = alloca %xiao.value
  %t1730 = alloca %xiao.value
  %t1731 = alloca %xiao.value
  %t1732 = alloca %xiao.value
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
  %t3 = call %xiao.value @xiao_runtime_value_int(i64 0)
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t3, ptr %slot0
  store %xiao.value zeroinitializer, ptr %t4
  %t5 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t4)
  %t6 = icmp eq i32 %t5, 0
  br i1 %t6, label %abi.ok2, label %abi.status.fail3
abi.status.fail3:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok2:
  %t7 = load %xiao.value, ptr %t4
  %t8 = extractvalue %xiao.value %t7, 0
  %t9 = icmp eq i32 %t8, 1
  br i1 %t9, label %dynamic.bool.ok4, label %xiao.fn.error
dynamic.bool.ok4:
  %t10 = extractvalue %xiao.value %t7, 1
  %t11 = trunc i64 %t10 to i1
  store %xiao.value %t7, ptr %t12
  call void @xiao_runtime_value_release_strong(ptr %t12)
  br i1 %t11, label %dynamic.if.then5, label %dynamic.if.next6
dynamic.if.then5:
  store %xiao.value zeroinitializer, ptr %t13
  %t14 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t13)
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok8, label %abi.status.fail9
abi.status.fail9:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok8:
  %t16 = load %xiao.value, ptr %t13
  %t17 = call %xiao.value @xiao_runtime_value_int(i64 1)
  %t18 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes2, i64 0, i64 0
  %t19 = insertvalue %xiao.bytes zeroinitializer, ptr %t18, 0
  %t20 = insertvalue %xiao.bytes %t19, i64 3, 1
  store %xiao.value %t16, ptr %t21
  store %xiao.value %t17, ptr %t22
  store %xiao.value zeroinitializer, ptr %t23
  %t24 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t20, ptr %t21, ptr %t22, ptr %t23)
  %t25 = icmp eq i32 %t24, 0
  br i1 %t25, label %abi.ok13, label %abi.status.fail14
abi.status.fail14:
  call i32 @xiao_runtime_error_attach_span(i64 82, i64 92)
  br label %dynamic.binary.fail11
abi.ok13:
  %t26 = load %xiao.value, ptr %t23
  store %xiao.value %t16, ptr %t27
  call void @xiao_runtime_value_release_strong(ptr %t27)
  store %xiao.value %t17, ptr %t28
  call void @xiao_runtime_value_release_strong(ptr %t28)
  br label %dynamic.binary.continue12
dynamic.binary.fail11:
  store %xiao.value %t17, ptr %t29
  call void @xiao_runtime_value_release_strong(ptr %t29)
  br label %dynamic.binary.left.fail10
dynamic.binary.left.fail10:
  store %xiao.value %t16, ptr %t30
  call void @xiao_runtime_value_release_strong(ptr %t30)
  br label %xiao.fn.error
dynamic.binary.continue12:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t26, ptr %slot0
  br label %dynamic.if.merge7
dynamic.if.next6:
  br label %dynamic.if.merge7
dynamic.if.merge7:
  store %xiao.value zeroinitializer, ptr %t31
  %t32 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t31)
  %t33 = icmp eq i32 %t32, 0
  br i1 %t33, label %abi.ok15, label %abi.status.fail16
abi.status.fail16:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok15:
  %t34 = load %xiao.value, ptr %t31
  %t35 = extractvalue %xiao.value %t34, 0
  %t36 = icmp eq i32 %t35, 1
  br i1 %t36, label %dynamic.bool.ok17, label %xiao.fn.error
dynamic.bool.ok17:
  %t37 = extractvalue %xiao.value %t34, 1
  %t38 = trunc i64 %t37 to i1
  store %xiao.value %t34, ptr %t39
  call void @xiao_runtime_value_release_strong(ptr %t39)
  br i1 %t38, label %dynamic.if.then18, label %dynamic.if.next19
dynamic.if.then18:
  store %xiao.value zeroinitializer, ptr %t40
  %t41 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t40)
  %t42 = icmp eq i32 %t41, 0
  br i1 %t42, label %abi.ok21, label %abi.status.fail22
abi.status.fail22:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok21:
  %t43 = load %xiao.value, ptr %t40
  %t44 = call %xiao.value @xiao_runtime_value_int(i64 2)
  %t45 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes3, i64 0, i64 0
  %t46 = insertvalue %xiao.bytes zeroinitializer, ptr %t45, 0
  %t47 = insertvalue %xiao.bytes %t46, i64 3, 1
  store %xiao.value %t43, ptr %t48
  store %xiao.value %t44, ptr %t49
  store %xiao.value zeroinitializer, ptr %t50
  %t51 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t47, ptr %t48, ptr %t49, ptr %t50)
  %t52 = icmp eq i32 %t51, 0
  br i1 %t52, label %abi.ok26, label %abi.status.fail27
abi.status.fail27:
  call i32 @xiao_runtime_error_attach_span(i64 124, i64 134)
  br label %dynamic.binary.fail24
abi.ok26:
  %t53 = load %xiao.value, ptr %t50
  store %xiao.value %t43, ptr %t54
  call void @xiao_runtime_value_release_strong(ptr %t54)
  store %xiao.value %t44, ptr %t55
  call void @xiao_runtime_value_release_strong(ptr %t55)
  br label %dynamic.binary.continue25
dynamic.binary.fail24:
  store %xiao.value %t44, ptr %t56
  call void @xiao_runtime_value_release_strong(ptr %t56)
  br label %dynamic.binary.left.fail23
dynamic.binary.left.fail23:
  store %xiao.value %t43, ptr %t57
  call void @xiao_runtime_value_release_strong(ptr %t57)
  br label %xiao.fn.error
dynamic.binary.continue25:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t53, ptr %slot0
  br label %dynamic.if.merge20
dynamic.if.next19:
  br label %dynamic.if.merge20
dynamic.if.merge20:
  store %xiao.value zeroinitializer, ptr %t58
  %t59 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t58)
  %t60 = icmp eq i32 %t59, 0
  br i1 %t60, label %abi.ok28, label %abi.status.fail29
abi.status.fail29:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok28:
  %t61 = load %xiao.value, ptr %t58
  %t62 = extractvalue %xiao.value %t61, 0
  %t63 = icmp eq i32 %t62, 1
  br i1 %t63, label %dynamic.bool.ok30, label %xiao.fn.error
dynamic.bool.ok30:
  %t64 = extractvalue %xiao.value %t61, 1
  %t65 = trunc i64 %t64 to i1
  store %xiao.value %t61, ptr %t66
  call void @xiao_runtime_value_release_strong(ptr %t66)
  br i1 %t65, label %dynamic.if.then31, label %dynamic.if.next32
dynamic.if.then31:
  store %xiao.value zeroinitializer, ptr %t67
  %t68 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t67)
  %t69 = icmp eq i32 %t68, 0
  br i1 %t69, label %abi.ok34, label %abi.status.fail35
abi.status.fail35:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok34:
  %t70 = load %xiao.value, ptr %t67
  %t71 = call %xiao.value @xiao_runtime_value_int(i64 3)
  %t72 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes4, i64 0, i64 0
  %t73 = insertvalue %xiao.bytes zeroinitializer, ptr %t72, 0
  %t74 = insertvalue %xiao.bytes %t73, i64 3, 1
  store %xiao.value %t70, ptr %t75
  store %xiao.value %t71, ptr %t76
  store %xiao.value zeroinitializer, ptr %t77
  %t78 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t74, ptr %t75, ptr %t76, ptr %t77)
  %t79 = icmp eq i32 %t78, 0
  br i1 %t79, label %abi.ok39, label %abi.status.fail40
abi.status.fail40:
  call i32 @xiao_runtime_error_attach_span(i64 166, i64 176)
  br label %dynamic.binary.fail37
abi.ok39:
  %t80 = load %xiao.value, ptr %t77
  store %xiao.value %t70, ptr %t81
  call void @xiao_runtime_value_release_strong(ptr %t81)
  store %xiao.value %t71, ptr %t82
  call void @xiao_runtime_value_release_strong(ptr %t82)
  br label %dynamic.binary.continue38
dynamic.binary.fail37:
  store %xiao.value %t71, ptr %t83
  call void @xiao_runtime_value_release_strong(ptr %t83)
  br label %dynamic.binary.left.fail36
dynamic.binary.left.fail36:
  store %xiao.value %t70, ptr %t84
  call void @xiao_runtime_value_release_strong(ptr %t84)
  br label %xiao.fn.error
dynamic.binary.continue38:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t80, ptr %slot0
  br label %dynamic.if.merge33
dynamic.if.next32:
  br label %dynamic.if.merge33
dynamic.if.merge33:
  store %xiao.value zeroinitializer, ptr %t85
  %t86 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t85)
  %t87 = icmp eq i32 %t86, 0
  br i1 %t87, label %abi.ok41, label %abi.status.fail42
abi.status.fail42:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok41:
  %t88 = load %xiao.value, ptr %t85
  %t89 = extractvalue %xiao.value %t88, 0
  %t90 = icmp eq i32 %t89, 1
  br i1 %t90, label %dynamic.bool.ok43, label %xiao.fn.error
dynamic.bool.ok43:
  %t91 = extractvalue %xiao.value %t88, 1
  %t92 = trunc i64 %t91 to i1
  store %xiao.value %t88, ptr %t93
  call void @xiao_runtime_value_release_strong(ptr %t93)
  br i1 %t92, label %dynamic.if.then44, label %dynamic.if.next45
dynamic.if.then44:
  store %xiao.value zeroinitializer, ptr %t94
  %t95 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t94)
  %t96 = icmp eq i32 %t95, 0
  br i1 %t96, label %abi.ok47, label %abi.status.fail48
abi.status.fail48:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok47:
  %t97 = load %xiao.value, ptr %t94
  %t98 = call %xiao.value @xiao_runtime_value_int(i64 4)
  %t99 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes5, i64 0, i64 0
  %t100 = insertvalue %xiao.bytes zeroinitializer, ptr %t99, 0
  %t101 = insertvalue %xiao.bytes %t100, i64 3, 1
  store %xiao.value %t97, ptr %t102
  store %xiao.value %t98, ptr %t103
  store %xiao.value zeroinitializer, ptr %t104
  %t105 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t101, ptr %t102, ptr %t103, ptr %t104)
  %t106 = icmp eq i32 %t105, 0
  br i1 %t106, label %abi.ok52, label %abi.status.fail53
abi.status.fail53:
  call i32 @xiao_runtime_error_attach_span(i64 208, i64 218)
  br label %dynamic.binary.fail50
abi.ok52:
  %t107 = load %xiao.value, ptr %t104
  store %xiao.value %t97, ptr %t108
  call void @xiao_runtime_value_release_strong(ptr %t108)
  store %xiao.value %t98, ptr %t109
  call void @xiao_runtime_value_release_strong(ptr %t109)
  br label %dynamic.binary.continue51
dynamic.binary.fail50:
  store %xiao.value %t98, ptr %t110
  call void @xiao_runtime_value_release_strong(ptr %t110)
  br label %dynamic.binary.left.fail49
dynamic.binary.left.fail49:
  store %xiao.value %t97, ptr %t111
  call void @xiao_runtime_value_release_strong(ptr %t111)
  br label %xiao.fn.error
dynamic.binary.continue51:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t107, ptr %slot0
  br label %dynamic.if.merge46
dynamic.if.next45:
  br label %dynamic.if.merge46
dynamic.if.merge46:
  store %xiao.value zeroinitializer, ptr %t112
  %t113 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t112)
  %t114 = icmp eq i32 %t113, 0
  br i1 %t114, label %abi.ok54, label %abi.status.fail55
abi.status.fail55:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok54:
  %t115 = load %xiao.value, ptr %t112
  %t116 = extractvalue %xiao.value %t115, 0
  %t117 = icmp eq i32 %t116, 1
  br i1 %t117, label %dynamic.bool.ok56, label %xiao.fn.error
dynamic.bool.ok56:
  %t118 = extractvalue %xiao.value %t115, 1
  %t119 = trunc i64 %t118 to i1
  store %xiao.value %t115, ptr %t120
  call void @xiao_runtime_value_release_strong(ptr %t120)
  br i1 %t119, label %dynamic.if.then57, label %dynamic.if.next58
dynamic.if.then57:
  store %xiao.value zeroinitializer, ptr %t121
  %t122 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t121)
  %t123 = icmp eq i32 %t122, 0
  br i1 %t123, label %abi.ok60, label %abi.status.fail61
abi.status.fail61:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok60:
  %t124 = load %xiao.value, ptr %t121
  %t125 = call %xiao.value @xiao_runtime_value_int(i64 5)
  %t126 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes6, i64 0, i64 0
  %t127 = insertvalue %xiao.bytes zeroinitializer, ptr %t126, 0
  %t128 = insertvalue %xiao.bytes %t127, i64 3, 1
  store %xiao.value %t124, ptr %t129
  store %xiao.value %t125, ptr %t130
  store %xiao.value zeroinitializer, ptr %t131
  %t132 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t128, ptr %t129, ptr %t130, ptr %t131)
  %t133 = icmp eq i32 %t132, 0
  br i1 %t133, label %abi.ok65, label %abi.status.fail66
abi.status.fail66:
  call i32 @xiao_runtime_error_attach_span(i64 250, i64 260)
  br label %dynamic.binary.fail63
abi.ok65:
  %t134 = load %xiao.value, ptr %t131
  store %xiao.value %t124, ptr %t135
  call void @xiao_runtime_value_release_strong(ptr %t135)
  store %xiao.value %t125, ptr %t136
  call void @xiao_runtime_value_release_strong(ptr %t136)
  br label %dynamic.binary.continue64
dynamic.binary.fail63:
  store %xiao.value %t125, ptr %t137
  call void @xiao_runtime_value_release_strong(ptr %t137)
  br label %dynamic.binary.left.fail62
dynamic.binary.left.fail62:
  store %xiao.value %t124, ptr %t138
  call void @xiao_runtime_value_release_strong(ptr %t138)
  br label %xiao.fn.error
dynamic.binary.continue64:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t134, ptr %slot0
  br label %dynamic.if.merge59
dynamic.if.next58:
  br label %dynamic.if.merge59
dynamic.if.merge59:
  store %xiao.value zeroinitializer, ptr %t139
  %t140 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t139)
  %t141 = icmp eq i32 %t140, 0
  br i1 %t141, label %abi.ok67, label %abi.status.fail68
abi.status.fail68:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok67:
  %t142 = load %xiao.value, ptr %t139
  %t143 = extractvalue %xiao.value %t142, 0
  %t144 = icmp eq i32 %t143, 1
  br i1 %t144, label %dynamic.bool.ok69, label %xiao.fn.error
dynamic.bool.ok69:
  %t145 = extractvalue %xiao.value %t142, 1
  %t146 = trunc i64 %t145 to i1
  store %xiao.value %t142, ptr %t147
  call void @xiao_runtime_value_release_strong(ptr %t147)
  br i1 %t146, label %dynamic.if.then70, label %dynamic.if.next71
dynamic.if.then70:
  store %xiao.value zeroinitializer, ptr %t148
  %t149 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t148)
  %t150 = icmp eq i32 %t149, 0
  br i1 %t150, label %abi.ok73, label %abi.status.fail74
abi.status.fail74:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok73:
  %t151 = load %xiao.value, ptr %t148
  %t152 = call %xiao.value @xiao_runtime_value_int(i64 6)
  %t153 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes7, i64 0, i64 0
  %t154 = insertvalue %xiao.bytes zeroinitializer, ptr %t153, 0
  %t155 = insertvalue %xiao.bytes %t154, i64 3, 1
  store %xiao.value %t151, ptr %t156
  store %xiao.value %t152, ptr %t157
  store %xiao.value zeroinitializer, ptr %t158
  %t159 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t155, ptr %t156, ptr %t157, ptr %t158)
  %t160 = icmp eq i32 %t159, 0
  br i1 %t160, label %abi.ok78, label %abi.status.fail79
abi.status.fail79:
  call i32 @xiao_runtime_error_attach_span(i64 292, i64 302)
  br label %dynamic.binary.fail76
abi.ok78:
  %t161 = load %xiao.value, ptr %t158
  store %xiao.value %t151, ptr %t162
  call void @xiao_runtime_value_release_strong(ptr %t162)
  store %xiao.value %t152, ptr %t163
  call void @xiao_runtime_value_release_strong(ptr %t163)
  br label %dynamic.binary.continue77
dynamic.binary.fail76:
  store %xiao.value %t152, ptr %t164
  call void @xiao_runtime_value_release_strong(ptr %t164)
  br label %dynamic.binary.left.fail75
dynamic.binary.left.fail75:
  store %xiao.value %t151, ptr %t165
  call void @xiao_runtime_value_release_strong(ptr %t165)
  br label %xiao.fn.error
dynamic.binary.continue77:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t161, ptr %slot0
  br label %dynamic.if.merge72
dynamic.if.next71:
  br label %dynamic.if.merge72
dynamic.if.merge72:
  store %xiao.value zeroinitializer, ptr %t166
  %t167 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t166)
  %t168 = icmp eq i32 %t167, 0
  br i1 %t168, label %abi.ok80, label %abi.status.fail81
abi.status.fail81:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok80:
  %t169 = load %xiao.value, ptr %t166
  %t170 = extractvalue %xiao.value %t169, 0
  %t171 = icmp eq i32 %t170, 1
  br i1 %t171, label %dynamic.bool.ok82, label %xiao.fn.error
dynamic.bool.ok82:
  %t172 = extractvalue %xiao.value %t169, 1
  %t173 = trunc i64 %t172 to i1
  store %xiao.value %t169, ptr %t174
  call void @xiao_runtime_value_release_strong(ptr %t174)
  br i1 %t173, label %dynamic.if.then83, label %dynamic.if.next84
dynamic.if.then83:
  store %xiao.value zeroinitializer, ptr %t175
  %t176 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t175)
  %t177 = icmp eq i32 %t176, 0
  br i1 %t177, label %abi.ok86, label %abi.status.fail87
abi.status.fail87:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok86:
  %t178 = load %xiao.value, ptr %t175
  %t179 = call %xiao.value @xiao_runtime_value_int(i64 7)
  %t180 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes8, i64 0, i64 0
  %t181 = insertvalue %xiao.bytes zeroinitializer, ptr %t180, 0
  %t182 = insertvalue %xiao.bytes %t181, i64 3, 1
  store %xiao.value %t178, ptr %t183
  store %xiao.value %t179, ptr %t184
  store %xiao.value zeroinitializer, ptr %t185
  %t186 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t182, ptr %t183, ptr %t184, ptr %t185)
  %t187 = icmp eq i32 %t186, 0
  br i1 %t187, label %abi.ok91, label %abi.status.fail92
abi.status.fail92:
  call i32 @xiao_runtime_error_attach_span(i64 334, i64 344)
  br label %dynamic.binary.fail89
abi.ok91:
  %t188 = load %xiao.value, ptr %t185
  store %xiao.value %t178, ptr %t189
  call void @xiao_runtime_value_release_strong(ptr %t189)
  store %xiao.value %t179, ptr %t190
  call void @xiao_runtime_value_release_strong(ptr %t190)
  br label %dynamic.binary.continue90
dynamic.binary.fail89:
  store %xiao.value %t179, ptr %t191
  call void @xiao_runtime_value_release_strong(ptr %t191)
  br label %dynamic.binary.left.fail88
dynamic.binary.left.fail88:
  store %xiao.value %t178, ptr %t192
  call void @xiao_runtime_value_release_strong(ptr %t192)
  br label %xiao.fn.error
dynamic.binary.continue90:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t188, ptr %slot0
  br label %dynamic.if.merge85
dynamic.if.next84:
  br label %dynamic.if.merge85
dynamic.if.merge85:
  store %xiao.value zeroinitializer, ptr %t193
  %t194 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t193)
  %t195 = icmp eq i32 %t194, 0
  br i1 %t195, label %abi.ok93, label %abi.status.fail94
abi.status.fail94:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok93:
  %t196 = load %xiao.value, ptr %t193
  %t197 = extractvalue %xiao.value %t196, 0
  %t198 = icmp eq i32 %t197, 1
  br i1 %t198, label %dynamic.bool.ok95, label %xiao.fn.error
dynamic.bool.ok95:
  %t199 = extractvalue %xiao.value %t196, 1
  %t200 = trunc i64 %t199 to i1
  store %xiao.value %t196, ptr %t201
  call void @xiao_runtime_value_release_strong(ptr %t201)
  br i1 %t200, label %dynamic.if.then96, label %dynamic.if.next97
dynamic.if.then96:
  store %xiao.value zeroinitializer, ptr %t202
  %t203 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t202)
  %t204 = icmp eq i32 %t203, 0
  br i1 %t204, label %abi.ok99, label %abi.status.fail100
abi.status.fail100:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok99:
  %t205 = load %xiao.value, ptr %t202
  %t206 = call %xiao.value @xiao_runtime_value_int(i64 8)
  %t207 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes9, i64 0, i64 0
  %t208 = insertvalue %xiao.bytes zeroinitializer, ptr %t207, 0
  %t209 = insertvalue %xiao.bytes %t208, i64 3, 1
  store %xiao.value %t205, ptr %t210
  store %xiao.value %t206, ptr %t211
  store %xiao.value zeroinitializer, ptr %t212
  %t213 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t209, ptr %t210, ptr %t211, ptr %t212)
  %t214 = icmp eq i32 %t213, 0
  br i1 %t214, label %abi.ok104, label %abi.status.fail105
abi.status.fail105:
  call i32 @xiao_runtime_error_attach_span(i64 376, i64 386)
  br label %dynamic.binary.fail102
abi.ok104:
  %t215 = load %xiao.value, ptr %t212
  store %xiao.value %t205, ptr %t216
  call void @xiao_runtime_value_release_strong(ptr %t216)
  store %xiao.value %t206, ptr %t217
  call void @xiao_runtime_value_release_strong(ptr %t217)
  br label %dynamic.binary.continue103
dynamic.binary.fail102:
  store %xiao.value %t206, ptr %t218
  call void @xiao_runtime_value_release_strong(ptr %t218)
  br label %dynamic.binary.left.fail101
dynamic.binary.left.fail101:
  store %xiao.value %t205, ptr %t219
  call void @xiao_runtime_value_release_strong(ptr %t219)
  br label %xiao.fn.error
dynamic.binary.continue103:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t215, ptr %slot0
  br label %dynamic.if.merge98
dynamic.if.next97:
  br label %dynamic.if.merge98
dynamic.if.merge98:
  store %xiao.value zeroinitializer, ptr %t220
  %t221 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t220)
  %t222 = icmp eq i32 %t221, 0
  br i1 %t222, label %abi.ok106, label %abi.status.fail107
abi.status.fail107:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok106:
  %t223 = load %xiao.value, ptr %t220
  %t224 = extractvalue %xiao.value %t223, 0
  %t225 = icmp eq i32 %t224, 1
  br i1 %t225, label %dynamic.bool.ok108, label %xiao.fn.error
dynamic.bool.ok108:
  %t226 = extractvalue %xiao.value %t223, 1
  %t227 = trunc i64 %t226 to i1
  store %xiao.value %t223, ptr %t228
  call void @xiao_runtime_value_release_strong(ptr %t228)
  br i1 %t227, label %dynamic.if.then109, label %dynamic.if.next110
dynamic.if.then109:
  store %xiao.value zeroinitializer, ptr %t229
  %t230 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t229)
  %t231 = icmp eq i32 %t230, 0
  br i1 %t231, label %abi.ok112, label %abi.status.fail113
abi.status.fail113:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok112:
  %t232 = load %xiao.value, ptr %t229
  %t233 = call %xiao.value @xiao_runtime_value_int(i64 9)
  %t234 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes10, i64 0, i64 0
  %t235 = insertvalue %xiao.bytes zeroinitializer, ptr %t234, 0
  %t236 = insertvalue %xiao.bytes %t235, i64 3, 1
  store %xiao.value %t232, ptr %t237
  store %xiao.value %t233, ptr %t238
  store %xiao.value zeroinitializer, ptr %t239
  %t240 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t236, ptr %t237, ptr %t238, ptr %t239)
  %t241 = icmp eq i32 %t240, 0
  br i1 %t241, label %abi.ok117, label %abi.status.fail118
abi.status.fail118:
  call i32 @xiao_runtime_error_attach_span(i64 418, i64 428)
  br label %dynamic.binary.fail115
abi.ok117:
  %t242 = load %xiao.value, ptr %t239
  store %xiao.value %t232, ptr %t243
  call void @xiao_runtime_value_release_strong(ptr %t243)
  store %xiao.value %t233, ptr %t244
  call void @xiao_runtime_value_release_strong(ptr %t244)
  br label %dynamic.binary.continue116
dynamic.binary.fail115:
  store %xiao.value %t233, ptr %t245
  call void @xiao_runtime_value_release_strong(ptr %t245)
  br label %dynamic.binary.left.fail114
dynamic.binary.left.fail114:
  store %xiao.value %t232, ptr %t246
  call void @xiao_runtime_value_release_strong(ptr %t246)
  br label %xiao.fn.error
dynamic.binary.continue116:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t242, ptr %slot0
  br label %dynamic.if.merge111
dynamic.if.next110:
  br label %dynamic.if.merge111
dynamic.if.merge111:
  store %xiao.value zeroinitializer, ptr %t247
  %t248 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t247)
  %t249 = icmp eq i32 %t248, 0
  br i1 %t249, label %abi.ok119, label %abi.status.fail120
abi.status.fail120:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok119:
  %t250 = load %xiao.value, ptr %t247
  %t251 = extractvalue %xiao.value %t250, 0
  %t252 = icmp eq i32 %t251, 1
  br i1 %t252, label %dynamic.bool.ok121, label %xiao.fn.error
dynamic.bool.ok121:
  %t253 = extractvalue %xiao.value %t250, 1
  %t254 = trunc i64 %t253 to i1
  store %xiao.value %t250, ptr %t255
  call void @xiao_runtime_value_release_strong(ptr %t255)
  br i1 %t254, label %dynamic.if.then122, label %dynamic.if.next123
dynamic.if.then122:
  store %xiao.value zeroinitializer, ptr %t256
  %t257 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t256)
  %t258 = icmp eq i32 %t257, 0
  br i1 %t258, label %abi.ok125, label %abi.status.fail126
abi.status.fail126:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok125:
  %t259 = load %xiao.value, ptr %t256
  %t260 = call %xiao.value @xiao_runtime_value_int(i64 10)
  %t261 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes11, i64 0, i64 0
  %t262 = insertvalue %xiao.bytes zeroinitializer, ptr %t261, 0
  %t263 = insertvalue %xiao.bytes %t262, i64 3, 1
  store %xiao.value %t259, ptr %t264
  store %xiao.value %t260, ptr %t265
  store %xiao.value zeroinitializer, ptr %t266
  %t267 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t263, ptr %t264, ptr %t265, ptr %t266)
  %t268 = icmp eq i32 %t267, 0
  br i1 %t268, label %abi.ok130, label %abi.status.fail131
abi.status.fail131:
  call i32 @xiao_runtime_error_attach_span(i64 460, i64 471)
  br label %dynamic.binary.fail128
abi.ok130:
  %t269 = load %xiao.value, ptr %t266
  store %xiao.value %t259, ptr %t270
  call void @xiao_runtime_value_release_strong(ptr %t270)
  store %xiao.value %t260, ptr %t271
  call void @xiao_runtime_value_release_strong(ptr %t271)
  br label %dynamic.binary.continue129
dynamic.binary.fail128:
  store %xiao.value %t260, ptr %t272
  call void @xiao_runtime_value_release_strong(ptr %t272)
  br label %dynamic.binary.left.fail127
dynamic.binary.left.fail127:
  store %xiao.value %t259, ptr %t273
  call void @xiao_runtime_value_release_strong(ptr %t273)
  br label %xiao.fn.error
dynamic.binary.continue129:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t269, ptr %slot0
  br label %dynamic.if.merge124
dynamic.if.next123:
  br label %dynamic.if.merge124
dynamic.if.merge124:
  store %xiao.value zeroinitializer, ptr %t274
  %t275 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t274)
  %t276 = icmp eq i32 %t275, 0
  br i1 %t276, label %abi.ok132, label %abi.status.fail133
abi.status.fail133:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok132:
  %t277 = load %xiao.value, ptr %t274
  %t278 = extractvalue %xiao.value %t277, 0
  %t279 = icmp eq i32 %t278, 1
  br i1 %t279, label %dynamic.bool.ok134, label %xiao.fn.error
dynamic.bool.ok134:
  %t280 = extractvalue %xiao.value %t277, 1
  %t281 = trunc i64 %t280 to i1
  store %xiao.value %t277, ptr %t282
  call void @xiao_runtime_value_release_strong(ptr %t282)
  br i1 %t281, label %dynamic.if.then135, label %dynamic.if.next136
dynamic.if.then135:
  store %xiao.value zeroinitializer, ptr %t283
  %t284 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t283)
  %t285 = icmp eq i32 %t284, 0
  br i1 %t285, label %abi.ok138, label %abi.status.fail139
abi.status.fail139:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok138:
  %t286 = load %xiao.value, ptr %t283
  %t287 = call %xiao.value @xiao_runtime_value_int(i64 11)
  %t288 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes12, i64 0, i64 0
  %t289 = insertvalue %xiao.bytes zeroinitializer, ptr %t288, 0
  %t290 = insertvalue %xiao.bytes %t289, i64 3, 1
  store %xiao.value %t286, ptr %t291
  store %xiao.value %t287, ptr %t292
  store %xiao.value zeroinitializer, ptr %t293
  %t294 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t290, ptr %t291, ptr %t292, ptr %t293)
  %t295 = icmp eq i32 %t294, 0
  br i1 %t295, label %abi.ok143, label %abi.status.fail144
abi.status.fail144:
  call i32 @xiao_runtime_error_attach_span(i64 503, i64 514)
  br label %dynamic.binary.fail141
abi.ok143:
  %t296 = load %xiao.value, ptr %t293
  store %xiao.value %t286, ptr %t297
  call void @xiao_runtime_value_release_strong(ptr %t297)
  store %xiao.value %t287, ptr %t298
  call void @xiao_runtime_value_release_strong(ptr %t298)
  br label %dynamic.binary.continue142
dynamic.binary.fail141:
  store %xiao.value %t287, ptr %t299
  call void @xiao_runtime_value_release_strong(ptr %t299)
  br label %dynamic.binary.left.fail140
dynamic.binary.left.fail140:
  store %xiao.value %t286, ptr %t300
  call void @xiao_runtime_value_release_strong(ptr %t300)
  br label %xiao.fn.error
dynamic.binary.continue142:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t296, ptr %slot0
  br label %dynamic.if.merge137
dynamic.if.next136:
  br label %dynamic.if.merge137
dynamic.if.merge137:
  store %xiao.value zeroinitializer, ptr %t301
  %t302 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t301)
  %t303 = icmp eq i32 %t302, 0
  br i1 %t303, label %abi.ok145, label %abi.status.fail146
abi.status.fail146:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok145:
  %t304 = load %xiao.value, ptr %t301
  %t305 = extractvalue %xiao.value %t304, 0
  %t306 = icmp eq i32 %t305, 1
  br i1 %t306, label %dynamic.bool.ok147, label %xiao.fn.error
dynamic.bool.ok147:
  %t307 = extractvalue %xiao.value %t304, 1
  %t308 = trunc i64 %t307 to i1
  store %xiao.value %t304, ptr %t309
  call void @xiao_runtime_value_release_strong(ptr %t309)
  br i1 %t308, label %dynamic.if.then148, label %dynamic.if.next149
dynamic.if.then148:
  store %xiao.value zeroinitializer, ptr %t310
  %t311 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t310)
  %t312 = icmp eq i32 %t311, 0
  br i1 %t312, label %abi.ok151, label %abi.status.fail152
abi.status.fail152:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok151:
  %t313 = load %xiao.value, ptr %t310
  %t314 = call %xiao.value @xiao_runtime_value_int(i64 12)
  %t315 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes13, i64 0, i64 0
  %t316 = insertvalue %xiao.bytes zeroinitializer, ptr %t315, 0
  %t317 = insertvalue %xiao.bytes %t316, i64 3, 1
  store %xiao.value %t313, ptr %t318
  store %xiao.value %t314, ptr %t319
  store %xiao.value zeroinitializer, ptr %t320
  %t321 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t317, ptr %t318, ptr %t319, ptr %t320)
  %t322 = icmp eq i32 %t321, 0
  br i1 %t322, label %abi.ok156, label %abi.status.fail157
abi.status.fail157:
  call i32 @xiao_runtime_error_attach_span(i64 546, i64 557)
  br label %dynamic.binary.fail154
abi.ok156:
  %t323 = load %xiao.value, ptr %t320
  store %xiao.value %t313, ptr %t324
  call void @xiao_runtime_value_release_strong(ptr %t324)
  store %xiao.value %t314, ptr %t325
  call void @xiao_runtime_value_release_strong(ptr %t325)
  br label %dynamic.binary.continue155
dynamic.binary.fail154:
  store %xiao.value %t314, ptr %t326
  call void @xiao_runtime_value_release_strong(ptr %t326)
  br label %dynamic.binary.left.fail153
dynamic.binary.left.fail153:
  store %xiao.value %t313, ptr %t327
  call void @xiao_runtime_value_release_strong(ptr %t327)
  br label %xiao.fn.error
dynamic.binary.continue155:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t323, ptr %slot0
  br label %dynamic.if.merge150
dynamic.if.next149:
  br label %dynamic.if.merge150
dynamic.if.merge150:
  store %xiao.value zeroinitializer, ptr %t328
  %t329 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t328)
  %t330 = icmp eq i32 %t329, 0
  br i1 %t330, label %abi.ok158, label %abi.status.fail159
abi.status.fail159:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok158:
  %t331 = load %xiao.value, ptr %t328
  %t332 = extractvalue %xiao.value %t331, 0
  %t333 = icmp eq i32 %t332, 1
  br i1 %t333, label %dynamic.bool.ok160, label %xiao.fn.error
dynamic.bool.ok160:
  %t334 = extractvalue %xiao.value %t331, 1
  %t335 = trunc i64 %t334 to i1
  store %xiao.value %t331, ptr %t336
  call void @xiao_runtime_value_release_strong(ptr %t336)
  br i1 %t335, label %dynamic.if.then161, label %dynamic.if.next162
dynamic.if.then161:
  store %xiao.value zeroinitializer, ptr %t337
  %t338 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t337)
  %t339 = icmp eq i32 %t338, 0
  br i1 %t339, label %abi.ok164, label %abi.status.fail165
abi.status.fail165:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok164:
  %t340 = load %xiao.value, ptr %t337
  %t341 = call %xiao.value @xiao_runtime_value_int(i64 13)
  %t342 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes14, i64 0, i64 0
  %t343 = insertvalue %xiao.bytes zeroinitializer, ptr %t342, 0
  %t344 = insertvalue %xiao.bytes %t343, i64 3, 1
  store %xiao.value %t340, ptr %t345
  store %xiao.value %t341, ptr %t346
  store %xiao.value zeroinitializer, ptr %t347
  %t348 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t344, ptr %t345, ptr %t346, ptr %t347)
  %t349 = icmp eq i32 %t348, 0
  br i1 %t349, label %abi.ok169, label %abi.status.fail170
abi.status.fail170:
  call i32 @xiao_runtime_error_attach_span(i64 589, i64 600)
  br label %dynamic.binary.fail167
abi.ok169:
  %t350 = load %xiao.value, ptr %t347
  store %xiao.value %t340, ptr %t351
  call void @xiao_runtime_value_release_strong(ptr %t351)
  store %xiao.value %t341, ptr %t352
  call void @xiao_runtime_value_release_strong(ptr %t352)
  br label %dynamic.binary.continue168
dynamic.binary.fail167:
  store %xiao.value %t341, ptr %t353
  call void @xiao_runtime_value_release_strong(ptr %t353)
  br label %dynamic.binary.left.fail166
dynamic.binary.left.fail166:
  store %xiao.value %t340, ptr %t354
  call void @xiao_runtime_value_release_strong(ptr %t354)
  br label %xiao.fn.error
dynamic.binary.continue168:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t350, ptr %slot0
  br label %dynamic.if.merge163
dynamic.if.next162:
  br label %dynamic.if.merge163
dynamic.if.merge163:
  store %xiao.value zeroinitializer, ptr %t355
  %t356 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t355)
  %t357 = icmp eq i32 %t356, 0
  br i1 %t357, label %abi.ok171, label %abi.status.fail172
abi.status.fail172:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok171:
  %t358 = load %xiao.value, ptr %t355
  %t359 = extractvalue %xiao.value %t358, 0
  %t360 = icmp eq i32 %t359, 1
  br i1 %t360, label %dynamic.bool.ok173, label %xiao.fn.error
dynamic.bool.ok173:
  %t361 = extractvalue %xiao.value %t358, 1
  %t362 = trunc i64 %t361 to i1
  store %xiao.value %t358, ptr %t363
  call void @xiao_runtime_value_release_strong(ptr %t363)
  br i1 %t362, label %dynamic.if.then174, label %dynamic.if.next175
dynamic.if.then174:
  store %xiao.value zeroinitializer, ptr %t364
  %t365 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t364)
  %t366 = icmp eq i32 %t365, 0
  br i1 %t366, label %abi.ok177, label %abi.status.fail178
abi.status.fail178:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok177:
  %t367 = load %xiao.value, ptr %t364
  %t368 = call %xiao.value @xiao_runtime_value_int(i64 14)
  %t369 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes15, i64 0, i64 0
  %t370 = insertvalue %xiao.bytes zeroinitializer, ptr %t369, 0
  %t371 = insertvalue %xiao.bytes %t370, i64 3, 1
  store %xiao.value %t367, ptr %t372
  store %xiao.value %t368, ptr %t373
  store %xiao.value zeroinitializer, ptr %t374
  %t375 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t371, ptr %t372, ptr %t373, ptr %t374)
  %t376 = icmp eq i32 %t375, 0
  br i1 %t376, label %abi.ok182, label %abi.status.fail183
abi.status.fail183:
  call i32 @xiao_runtime_error_attach_span(i64 632, i64 643)
  br label %dynamic.binary.fail180
abi.ok182:
  %t377 = load %xiao.value, ptr %t374
  store %xiao.value %t367, ptr %t378
  call void @xiao_runtime_value_release_strong(ptr %t378)
  store %xiao.value %t368, ptr %t379
  call void @xiao_runtime_value_release_strong(ptr %t379)
  br label %dynamic.binary.continue181
dynamic.binary.fail180:
  store %xiao.value %t368, ptr %t380
  call void @xiao_runtime_value_release_strong(ptr %t380)
  br label %dynamic.binary.left.fail179
dynamic.binary.left.fail179:
  store %xiao.value %t367, ptr %t381
  call void @xiao_runtime_value_release_strong(ptr %t381)
  br label %xiao.fn.error
dynamic.binary.continue181:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t377, ptr %slot0
  br label %dynamic.if.merge176
dynamic.if.next175:
  br label %dynamic.if.merge176
dynamic.if.merge176:
  store %xiao.value zeroinitializer, ptr %t382
  %t383 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t382)
  %t384 = icmp eq i32 %t383, 0
  br i1 %t384, label %abi.ok184, label %abi.status.fail185
abi.status.fail185:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok184:
  %t385 = load %xiao.value, ptr %t382
  %t386 = extractvalue %xiao.value %t385, 0
  %t387 = icmp eq i32 %t386, 1
  br i1 %t387, label %dynamic.bool.ok186, label %xiao.fn.error
dynamic.bool.ok186:
  %t388 = extractvalue %xiao.value %t385, 1
  %t389 = trunc i64 %t388 to i1
  store %xiao.value %t385, ptr %t390
  call void @xiao_runtime_value_release_strong(ptr %t390)
  br i1 %t389, label %dynamic.if.then187, label %dynamic.if.next188
dynamic.if.then187:
  store %xiao.value zeroinitializer, ptr %t391
  %t392 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t391)
  %t393 = icmp eq i32 %t392, 0
  br i1 %t393, label %abi.ok190, label %abi.status.fail191
abi.status.fail191:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok190:
  %t394 = load %xiao.value, ptr %t391
  %t395 = call %xiao.value @xiao_runtime_value_int(i64 15)
  %t396 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes16, i64 0, i64 0
  %t397 = insertvalue %xiao.bytes zeroinitializer, ptr %t396, 0
  %t398 = insertvalue %xiao.bytes %t397, i64 3, 1
  store %xiao.value %t394, ptr %t399
  store %xiao.value %t395, ptr %t400
  store %xiao.value zeroinitializer, ptr %t401
  %t402 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t398, ptr %t399, ptr %t400, ptr %t401)
  %t403 = icmp eq i32 %t402, 0
  br i1 %t403, label %abi.ok195, label %abi.status.fail196
abi.status.fail196:
  call i32 @xiao_runtime_error_attach_span(i64 675, i64 686)
  br label %dynamic.binary.fail193
abi.ok195:
  %t404 = load %xiao.value, ptr %t401
  store %xiao.value %t394, ptr %t405
  call void @xiao_runtime_value_release_strong(ptr %t405)
  store %xiao.value %t395, ptr %t406
  call void @xiao_runtime_value_release_strong(ptr %t406)
  br label %dynamic.binary.continue194
dynamic.binary.fail193:
  store %xiao.value %t395, ptr %t407
  call void @xiao_runtime_value_release_strong(ptr %t407)
  br label %dynamic.binary.left.fail192
dynamic.binary.left.fail192:
  store %xiao.value %t394, ptr %t408
  call void @xiao_runtime_value_release_strong(ptr %t408)
  br label %xiao.fn.error
dynamic.binary.continue194:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t404, ptr %slot0
  br label %dynamic.if.merge189
dynamic.if.next188:
  br label %dynamic.if.merge189
dynamic.if.merge189:
  store %xiao.value zeroinitializer, ptr %t409
  %t410 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t409)
  %t411 = icmp eq i32 %t410, 0
  br i1 %t411, label %abi.ok197, label %abi.status.fail198
abi.status.fail198:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok197:
  %t412 = load %xiao.value, ptr %t409
  %t413 = extractvalue %xiao.value %t412, 0
  %t414 = icmp eq i32 %t413, 1
  br i1 %t414, label %dynamic.bool.ok199, label %xiao.fn.error
dynamic.bool.ok199:
  %t415 = extractvalue %xiao.value %t412, 1
  %t416 = trunc i64 %t415 to i1
  store %xiao.value %t412, ptr %t417
  call void @xiao_runtime_value_release_strong(ptr %t417)
  br i1 %t416, label %dynamic.if.then200, label %dynamic.if.next201
dynamic.if.then200:
  store %xiao.value zeroinitializer, ptr %t418
  %t419 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t418)
  %t420 = icmp eq i32 %t419, 0
  br i1 %t420, label %abi.ok203, label %abi.status.fail204
abi.status.fail204:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok203:
  %t421 = load %xiao.value, ptr %t418
  %t422 = call %xiao.value @xiao_runtime_value_int(i64 16)
  %t423 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes17, i64 0, i64 0
  %t424 = insertvalue %xiao.bytes zeroinitializer, ptr %t423, 0
  %t425 = insertvalue %xiao.bytes %t424, i64 3, 1
  store %xiao.value %t421, ptr %t426
  store %xiao.value %t422, ptr %t427
  store %xiao.value zeroinitializer, ptr %t428
  %t429 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t425, ptr %t426, ptr %t427, ptr %t428)
  %t430 = icmp eq i32 %t429, 0
  br i1 %t430, label %abi.ok208, label %abi.status.fail209
abi.status.fail209:
  call i32 @xiao_runtime_error_attach_span(i64 718, i64 729)
  br label %dynamic.binary.fail206
abi.ok208:
  %t431 = load %xiao.value, ptr %t428
  store %xiao.value %t421, ptr %t432
  call void @xiao_runtime_value_release_strong(ptr %t432)
  store %xiao.value %t422, ptr %t433
  call void @xiao_runtime_value_release_strong(ptr %t433)
  br label %dynamic.binary.continue207
dynamic.binary.fail206:
  store %xiao.value %t422, ptr %t434
  call void @xiao_runtime_value_release_strong(ptr %t434)
  br label %dynamic.binary.left.fail205
dynamic.binary.left.fail205:
  store %xiao.value %t421, ptr %t435
  call void @xiao_runtime_value_release_strong(ptr %t435)
  br label %xiao.fn.error
dynamic.binary.continue207:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t431, ptr %slot0
  br label %dynamic.if.merge202
dynamic.if.next201:
  br label %dynamic.if.merge202
dynamic.if.merge202:
  store %xiao.value zeroinitializer, ptr %t436
  %t437 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t436)
  %t438 = icmp eq i32 %t437, 0
  br i1 %t438, label %abi.ok210, label %abi.status.fail211
abi.status.fail211:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok210:
  %t439 = load %xiao.value, ptr %t436
  %t440 = extractvalue %xiao.value %t439, 0
  %t441 = icmp eq i32 %t440, 1
  br i1 %t441, label %dynamic.bool.ok212, label %xiao.fn.error
dynamic.bool.ok212:
  %t442 = extractvalue %xiao.value %t439, 1
  %t443 = trunc i64 %t442 to i1
  store %xiao.value %t439, ptr %t444
  call void @xiao_runtime_value_release_strong(ptr %t444)
  br i1 %t443, label %dynamic.if.then213, label %dynamic.if.next214
dynamic.if.then213:
  store %xiao.value zeroinitializer, ptr %t445
  %t446 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t445)
  %t447 = icmp eq i32 %t446, 0
  br i1 %t447, label %abi.ok216, label %abi.status.fail217
abi.status.fail217:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok216:
  %t448 = load %xiao.value, ptr %t445
  %t449 = call %xiao.value @xiao_runtime_value_int(i64 17)
  %t450 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes18, i64 0, i64 0
  %t451 = insertvalue %xiao.bytes zeroinitializer, ptr %t450, 0
  %t452 = insertvalue %xiao.bytes %t451, i64 3, 1
  store %xiao.value %t448, ptr %t453
  store %xiao.value %t449, ptr %t454
  store %xiao.value zeroinitializer, ptr %t455
  %t456 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t452, ptr %t453, ptr %t454, ptr %t455)
  %t457 = icmp eq i32 %t456, 0
  br i1 %t457, label %abi.ok221, label %abi.status.fail222
abi.status.fail222:
  call i32 @xiao_runtime_error_attach_span(i64 761, i64 772)
  br label %dynamic.binary.fail219
abi.ok221:
  %t458 = load %xiao.value, ptr %t455
  store %xiao.value %t448, ptr %t459
  call void @xiao_runtime_value_release_strong(ptr %t459)
  store %xiao.value %t449, ptr %t460
  call void @xiao_runtime_value_release_strong(ptr %t460)
  br label %dynamic.binary.continue220
dynamic.binary.fail219:
  store %xiao.value %t449, ptr %t461
  call void @xiao_runtime_value_release_strong(ptr %t461)
  br label %dynamic.binary.left.fail218
dynamic.binary.left.fail218:
  store %xiao.value %t448, ptr %t462
  call void @xiao_runtime_value_release_strong(ptr %t462)
  br label %xiao.fn.error
dynamic.binary.continue220:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t458, ptr %slot0
  br label %dynamic.if.merge215
dynamic.if.next214:
  br label %dynamic.if.merge215
dynamic.if.merge215:
  store %xiao.value zeroinitializer, ptr %t463
  %t464 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t463)
  %t465 = icmp eq i32 %t464, 0
  br i1 %t465, label %abi.ok223, label %abi.status.fail224
abi.status.fail224:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok223:
  %t466 = load %xiao.value, ptr %t463
  %t467 = extractvalue %xiao.value %t466, 0
  %t468 = icmp eq i32 %t467, 1
  br i1 %t468, label %dynamic.bool.ok225, label %xiao.fn.error
dynamic.bool.ok225:
  %t469 = extractvalue %xiao.value %t466, 1
  %t470 = trunc i64 %t469 to i1
  store %xiao.value %t466, ptr %t471
  call void @xiao_runtime_value_release_strong(ptr %t471)
  br i1 %t470, label %dynamic.if.then226, label %dynamic.if.next227
dynamic.if.then226:
  store %xiao.value zeroinitializer, ptr %t472
  %t473 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t472)
  %t474 = icmp eq i32 %t473, 0
  br i1 %t474, label %abi.ok229, label %abi.status.fail230
abi.status.fail230:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok229:
  %t475 = load %xiao.value, ptr %t472
  %t476 = call %xiao.value @xiao_runtime_value_int(i64 18)
  %t477 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes19, i64 0, i64 0
  %t478 = insertvalue %xiao.bytes zeroinitializer, ptr %t477, 0
  %t479 = insertvalue %xiao.bytes %t478, i64 3, 1
  store %xiao.value %t475, ptr %t480
  store %xiao.value %t476, ptr %t481
  store %xiao.value zeroinitializer, ptr %t482
  %t483 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t479, ptr %t480, ptr %t481, ptr %t482)
  %t484 = icmp eq i32 %t483, 0
  br i1 %t484, label %abi.ok234, label %abi.status.fail235
abi.status.fail235:
  call i32 @xiao_runtime_error_attach_span(i64 804, i64 815)
  br label %dynamic.binary.fail232
abi.ok234:
  %t485 = load %xiao.value, ptr %t482
  store %xiao.value %t475, ptr %t486
  call void @xiao_runtime_value_release_strong(ptr %t486)
  store %xiao.value %t476, ptr %t487
  call void @xiao_runtime_value_release_strong(ptr %t487)
  br label %dynamic.binary.continue233
dynamic.binary.fail232:
  store %xiao.value %t476, ptr %t488
  call void @xiao_runtime_value_release_strong(ptr %t488)
  br label %dynamic.binary.left.fail231
dynamic.binary.left.fail231:
  store %xiao.value %t475, ptr %t489
  call void @xiao_runtime_value_release_strong(ptr %t489)
  br label %xiao.fn.error
dynamic.binary.continue233:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t485, ptr %slot0
  br label %dynamic.if.merge228
dynamic.if.next227:
  br label %dynamic.if.merge228
dynamic.if.merge228:
  store %xiao.value zeroinitializer, ptr %t490
  %t491 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t490)
  %t492 = icmp eq i32 %t491, 0
  br i1 %t492, label %abi.ok236, label %abi.status.fail237
abi.status.fail237:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok236:
  %t493 = load %xiao.value, ptr %t490
  %t494 = extractvalue %xiao.value %t493, 0
  %t495 = icmp eq i32 %t494, 1
  br i1 %t495, label %dynamic.bool.ok238, label %xiao.fn.error
dynamic.bool.ok238:
  %t496 = extractvalue %xiao.value %t493, 1
  %t497 = trunc i64 %t496 to i1
  store %xiao.value %t493, ptr %t498
  call void @xiao_runtime_value_release_strong(ptr %t498)
  br i1 %t497, label %dynamic.if.then239, label %dynamic.if.next240
dynamic.if.then239:
  store %xiao.value zeroinitializer, ptr %t499
  %t500 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t499)
  %t501 = icmp eq i32 %t500, 0
  br i1 %t501, label %abi.ok242, label %abi.status.fail243
abi.status.fail243:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok242:
  %t502 = load %xiao.value, ptr %t499
  %t503 = call %xiao.value @xiao_runtime_value_int(i64 19)
  %t504 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes20, i64 0, i64 0
  %t505 = insertvalue %xiao.bytes zeroinitializer, ptr %t504, 0
  %t506 = insertvalue %xiao.bytes %t505, i64 3, 1
  store %xiao.value %t502, ptr %t507
  store %xiao.value %t503, ptr %t508
  store %xiao.value zeroinitializer, ptr %t509
  %t510 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t506, ptr %t507, ptr %t508, ptr %t509)
  %t511 = icmp eq i32 %t510, 0
  br i1 %t511, label %abi.ok247, label %abi.status.fail248
abi.status.fail248:
  call i32 @xiao_runtime_error_attach_span(i64 847, i64 858)
  br label %dynamic.binary.fail245
abi.ok247:
  %t512 = load %xiao.value, ptr %t509
  store %xiao.value %t502, ptr %t513
  call void @xiao_runtime_value_release_strong(ptr %t513)
  store %xiao.value %t503, ptr %t514
  call void @xiao_runtime_value_release_strong(ptr %t514)
  br label %dynamic.binary.continue246
dynamic.binary.fail245:
  store %xiao.value %t503, ptr %t515
  call void @xiao_runtime_value_release_strong(ptr %t515)
  br label %dynamic.binary.left.fail244
dynamic.binary.left.fail244:
  store %xiao.value %t502, ptr %t516
  call void @xiao_runtime_value_release_strong(ptr %t516)
  br label %xiao.fn.error
dynamic.binary.continue246:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t512, ptr %slot0
  br label %dynamic.if.merge241
dynamic.if.next240:
  br label %dynamic.if.merge241
dynamic.if.merge241:
  store %xiao.value zeroinitializer, ptr %t517
  %t518 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t517)
  %t519 = icmp eq i32 %t518, 0
  br i1 %t519, label %abi.ok249, label %abi.status.fail250
abi.status.fail250:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok249:
  %t520 = load %xiao.value, ptr %t517
  %t521 = extractvalue %xiao.value %t520, 0
  %t522 = icmp eq i32 %t521, 1
  br i1 %t522, label %dynamic.bool.ok251, label %xiao.fn.error
dynamic.bool.ok251:
  %t523 = extractvalue %xiao.value %t520, 1
  %t524 = trunc i64 %t523 to i1
  store %xiao.value %t520, ptr %t525
  call void @xiao_runtime_value_release_strong(ptr %t525)
  br i1 %t524, label %dynamic.if.then252, label %dynamic.if.next253
dynamic.if.then252:
  store %xiao.value zeroinitializer, ptr %t526
  %t527 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t526)
  %t528 = icmp eq i32 %t527, 0
  br i1 %t528, label %abi.ok255, label %abi.status.fail256
abi.status.fail256:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok255:
  %t529 = load %xiao.value, ptr %t526
  %t530 = call %xiao.value @xiao_runtime_value_int(i64 20)
  %t531 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes21, i64 0, i64 0
  %t532 = insertvalue %xiao.bytes zeroinitializer, ptr %t531, 0
  %t533 = insertvalue %xiao.bytes %t532, i64 3, 1
  store %xiao.value %t529, ptr %t534
  store %xiao.value %t530, ptr %t535
  store %xiao.value zeroinitializer, ptr %t536
  %t537 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t533, ptr %t534, ptr %t535, ptr %t536)
  %t538 = icmp eq i32 %t537, 0
  br i1 %t538, label %abi.ok260, label %abi.status.fail261
abi.status.fail261:
  call i32 @xiao_runtime_error_attach_span(i64 890, i64 901)
  br label %dynamic.binary.fail258
abi.ok260:
  %t539 = load %xiao.value, ptr %t536
  store %xiao.value %t529, ptr %t540
  call void @xiao_runtime_value_release_strong(ptr %t540)
  store %xiao.value %t530, ptr %t541
  call void @xiao_runtime_value_release_strong(ptr %t541)
  br label %dynamic.binary.continue259
dynamic.binary.fail258:
  store %xiao.value %t530, ptr %t542
  call void @xiao_runtime_value_release_strong(ptr %t542)
  br label %dynamic.binary.left.fail257
dynamic.binary.left.fail257:
  store %xiao.value %t529, ptr %t543
  call void @xiao_runtime_value_release_strong(ptr %t543)
  br label %xiao.fn.error
dynamic.binary.continue259:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t539, ptr %slot0
  br label %dynamic.if.merge254
dynamic.if.next253:
  br label %dynamic.if.merge254
dynamic.if.merge254:
  store %xiao.value zeroinitializer, ptr %t544
  %t545 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t544)
  %t546 = icmp eq i32 %t545, 0
  br i1 %t546, label %abi.ok262, label %abi.status.fail263
abi.status.fail263:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok262:
  %t547 = load %xiao.value, ptr %t544
  %t548 = extractvalue %xiao.value %t547, 0
  %t549 = icmp eq i32 %t548, 1
  br i1 %t549, label %dynamic.bool.ok264, label %xiao.fn.error
dynamic.bool.ok264:
  %t550 = extractvalue %xiao.value %t547, 1
  %t551 = trunc i64 %t550 to i1
  store %xiao.value %t547, ptr %t552
  call void @xiao_runtime_value_release_strong(ptr %t552)
  br i1 %t551, label %dynamic.if.then265, label %dynamic.if.next266
dynamic.if.then265:
  store %xiao.value zeroinitializer, ptr %t553
  %t554 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t553)
  %t555 = icmp eq i32 %t554, 0
  br i1 %t555, label %abi.ok268, label %abi.status.fail269
abi.status.fail269:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok268:
  %t556 = load %xiao.value, ptr %t553
  %t557 = call %xiao.value @xiao_runtime_value_int(i64 21)
  %t558 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes22, i64 0, i64 0
  %t559 = insertvalue %xiao.bytes zeroinitializer, ptr %t558, 0
  %t560 = insertvalue %xiao.bytes %t559, i64 3, 1
  store %xiao.value %t556, ptr %t561
  store %xiao.value %t557, ptr %t562
  store %xiao.value zeroinitializer, ptr %t563
  %t564 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t560, ptr %t561, ptr %t562, ptr %t563)
  %t565 = icmp eq i32 %t564, 0
  br i1 %t565, label %abi.ok273, label %abi.status.fail274
abi.status.fail274:
  call i32 @xiao_runtime_error_attach_span(i64 933, i64 944)
  br label %dynamic.binary.fail271
abi.ok273:
  %t566 = load %xiao.value, ptr %t563
  store %xiao.value %t556, ptr %t567
  call void @xiao_runtime_value_release_strong(ptr %t567)
  store %xiao.value %t557, ptr %t568
  call void @xiao_runtime_value_release_strong(ptr %t568)
  br label %dynamic.binary.continue272
dynamic.binary.fail271:
  store %xiao.value %t557, ptr %t569
  call void @xiao_runtime_value_release_strong(ptr %t569)
  br label %dynamic.binary.left.fail270
dynamic.binary.left.fail270:
  store %xiao.value %t556, ptr %t570
  call void @xiao_runtime_value_release_strong(ptr %t570)
  br label %xiao.fn.error
dynamic.binary.continue272:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t566, ptr %slot0
  br label %dynamic.if.merge267
dynamic.if.next266:
  br label %dynamic.if.merge267
dynamic.if.merge267:
  store %xiao.value zeroinitializer, ptr %t571
  %t572 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t571)
  %t573 = icmp eq i32 %t572, 0
  br i1 %t573, label %abi.ok275, label %abi.status.fail276
abi.status.fail276:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok275:
  %t574 = load %xiao.value, ptr %t571
  %t575 = extractvalue %xiao.value %t574, 0
  %t576 = icmp eq i32 %t575, 1
  br i1 %t576, label %dynamic.bool.ok277, label %xiao.fn.error
dynamic.bool.ok277:
  %t577 = extractvalue %xiao.value %t574, 1
  %t578 = trunc i64 %t577 to i1
  store %xiao.value %t574, ptr %t579
  call void @xiao_runtime_value_release_strong(ptr %t579)
  br i1 %t578, label %dynamic.if.then278, label %dynamic.if.next279
dynamic.if.then278:
  store %xiao.value zeroinitializer, ptr %t580
  %t581 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t580)
  %t582 = icmp eq i32 %t581, 0
  br i1 %t582, label %abi.ok281, label %abi.status.fail282
abi.status.fail282:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok281:
  %t583 = load %xiao.value, ptr %t580
  %t584 = call %xiao.value @xiao_runtime_value_int(i64 22)
  %t585 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes23, i64 0, i64 0
  %t586 = insertvalue %xiao.bytes zeroinitializer, ptr %t585, 0
  %t587 = insertvalue %xiao.bytes %t586, i64 3, 1
  store %xiao.value %t583, ptr %t588
  store %xiao.value %t584, ptr %t589
  store %xiao.value zeroinitializer, ptr %t590
  %t591 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t587, ptr %t588, ptr %t589, ptr %t590)
  %t592 = icmp eq i32 %t591, 0
  br i1 %t592, label %abi.ok286, label %abi.status.fail287
abi.status.fail287:
  call i32 @xiao_runtime_error_attach_span(i64 976, i64 987)
  br label %dynamic.binary.fail284
abi.ok286:
  %t593 = load %xiao.value, ptr %t590
  store %xiao.value %t583, ptr %t594
  call void @xiao_runtime_value_release_strong(ptr %t594)
  store %xiao.value %t584, ptr %t595
  call void @xiao_runtime_value_release_strong(ptr %t595)
  br label %dynamic.binary.continue285
dynamic.binary.fail284:
  store %xiao.value %t584, ptr %t596
  call void @xiao_runtime_value_release_strong(ptr %t596)
  br label %dynamic.binary.left.fail283
dynamic.binary.left.fail283:
  store %xiao.value %t583, ptr %t597
  call void @xiao_runtime_value_release_strong(ptr %t597)
  br label %xiao.fn.error
dynamic.binary.continue285:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t593, ptr %slot0
  br label %dynamic.if.merge280
dynamic.if.next279:
  br label %dynamic.if.merge280
dynamic.if.merge280:
  store %xiao.value zeroinitializer, ptr %t598
  %t599 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t598)
  %t600 = icmp eq i32 %t599, 0
  br i1 %t600, label %abi.ok288, label %abi.status.fail289
abi.status.fail289:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok288:
  %t601 = load %xiao.value, ptr %t598
  %t602 = extractvalue %xiao.value %t601, 0
  %t603 = icmp eq i32 %t602, 1
  br i1 %t603, label %dynamic.bool.ok290, label %xiao.fn.error
dynamic.bool.ok290:
  %t604 = extractvalue %xiao.value %t601, 1
  %t605 = trunc i64 %t604 to i1
  store %xiao.value %t601, ptr %t606
  call void @xiao_runtime_value_release_strong(ptr %t606)
  br i1 %t605, label %dynamic.if.then291, label %dynamic.if.next292
dynamic.if.then291:
  store %xiao.value zeroinitializer, ptr %t607
  %t608 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t607)
  %t609 = icmp eq i32 %t608, 0
  br i1 %t609, label %abi.ok294, label %abi.status.fail295
abi.status.fail295:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok294:
  %t610 = load %xiao.value, ptr %t607
  %t611 = call %xiao.value @xiao_runtime_value_int(i64 23)
  %t612 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes24, i64 0, i64 0
  %t613 = insertvalue %xiao.bytes zeroinitializer, ptr %t612, 0
  %t614 = insertvalue %xiao.bytes %t613, i64 3, 1
  store %xiao.value %t610, ptr %t615
  store %xiao.value %t611, ptr %t616
  store %xiao.value zeroinitializer, ptr %t617
  %t618 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t614, ptr %t615, ptr %t616, ptr %t617)
  %t619 = icmp eq i32 %t618, 0
  br i1 %t619, label %abi.ok299, label %abi.status.fail300
abi.status.fail300:
  call i32 @xiao_runtime_error_attach_span(i64 1019, i64 1030)
  br label %dynamic.binary.fail297
abi.ok299:
  %t620 = load %xiao.value, ptr %t617
  store %xiao.value %t610, ptr %t621
  call void @xiao_runtime_value_release_strong(ptr %t621)
  store %xiao.value %t611, ptr %t622
  call void @xiao_runtime_value_release_strong(ptr %t622)
  br label %dynamic.binary.continue298
dynamic.binary.fail297:
  store %xiao.value %t611, ptr %t623
  call void @xiao_runtime_value_release_strong(ptr %t623)
  br label %dynamic.binary.left.fail296
dynamic.binary.left.fail296:
  store %xiao.value %t610, ptr %t624
  call void @xiao_runtime_value_release_strong(ptr %t624)
  br label %xiao.fn.error
dynamic.binary.continue298:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t620, ptr %slot0
  br label %dynamic.if.merge293
dynamic.if.next292:
  br label %dynamic.if.merge293
dynamic.if.merge293:
  store %xiao.value zeroinitializer, ptr %t625
  %t626 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t625)
  %t627 = icmp eq i32 %t626, 0
  br i1 %t627, label %abi.ok301, label %abi.status.fail302
abi.status.fail302:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok301:
  %t628 = load %xiao.value, ptr %t625
  %t629 = extractvalue %xiao.value %t628, 0
  %t630 = icmp eq i32 %t629, 1
  br i1 %t630, label %dynamic.bool.ok303, label %xiao.fn.error
dynamic.bool.ok303:
  %t631 = extractvalue %xiao.value %t628, 1
  %t632 = trunc i64 %t631 to i1
  store %xiao.value %t628, ptr %t633
  call void @xiao_runtime_value_release_strong(ptr %t633)
  br i1 %t632, label %dynamic.if.then304, label %dynamic.if.next305
dynamic.if.then304:
  store %xiao.value zeroinitializer, ptr %t634
  %t635 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t634)
  %t636 = icmp eq i32 %t635, 0
  br i1 %t636, label %abi.ok307, label %abi.status.fail308
abi.status.fail308:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok307:
  %t637 = load %xiao.value, ptr %t634
  %t638 = call %xiao.value @xiao_runtime_value_int(i64 24)
  %t639 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes25, i64 0, i64 0
  %t640 = insertvalue %xiao.bytes zeroinitializer, ptr %t639, 0
  %t641 = insertvalue %xiao.bytes %t640, i64 3, 1
  store %xiao.value %t637, ptr %t642
  store %xiao.value %t638, ptr %t643
  store %xiao.value zeroinitializer, ptr %t644
  %t645 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t641, ptr %t642, ptr %t643, ptr %t644)
  %t646 = icmp eq i32 %t645, 0
  br i1 %t646, label %abi.ok312, label %abi.status.fail313
abi.status.fail313:
  call i32 @xiao_runtime_error_attach_span(i64 1062, i64 1073)
  br label %dynamic.binary.fail310
abi.ok312:
  %t647 = load %xiao.value, ptr %t644
  store %xiao.value %t637, ptr %t648
  call void @xiao_runtime_value_release_strong(ptr %t648)
  store %xiao.value %t638, ptr %t649
  call void @xiao_runtime_value_release_strong(ptr %t649)
  br label %dynamic.binary.continue311
dynamic.binary.fail310:
  store %xiao.value %t638, ptr %t650
  call void @xiao_runtime_value_release_strong(ptr %t650)
  br label %dynamic.binary.left.fail309
dynamic.binary.left.fail309:
  store %xiao.value %t637, ptr %t651
  call void @xiao_runtime_value_release_strong(ptr %t651)
  br label %xiao.fn.error
dynamic.binary.continue311:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t647, ptr %slot0
  br label %dynamic.if.merge306
dynamic.if.next305:
  br label %dynamic.if.merge306
dynamic.if.merge306:
  store %xiao.value zeroinitializer, ptr %t652
  %t653 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t652)
  %t654 = icmp eq i32 %t653, 0
  br i1 %t654, label %abi.ok314, label %abi.status.fail315
abi.status.fail315:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok314:
  %t655 = load %xiao.value, ptr %t652
  %t656 = extractvalue %xiao.value %t655, 0
  %t657 = icmp eq i32 %t656, 1
  br i1 %t657, label %dynamic.bool.ok316, label %xiao.fn.error
dynamic.bool.ok316:
  %t658 = extractvalue %xiao.value %t655, 1
  %t659 = trunc i64 %t658 to i1
  store %xiao.value %t655, ptr %t660
  call void @xiao_runtime_value_release_strong(ptr %t660)
  br i1 %t659, label %dynamic.if.then317, label %dynamic.if.next318
dynamic.if.then317:
  store %xiao.value zeroinitializer, ptr %t661
  %t662 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t661)
  %t663 = icmp eq i32 %t662, 0
  br i1 %t663, label %abi.ok320, label %abi.status.fail321
abi.status.fail321:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok320:
  %t664 = load %xiao.value, ptr %t661
  %t665 = call %xiao.value @xiao_runtime_value_int(i64 25)
  %t666 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes26, i64 0, i64 0
  %t667 = insertvalue %xiao.bytes zeroinitializer, ptr %t666, 0
  %t668 = insertvalue %xiao.bytes %t667, i64 3, 1
  store %xiao.value %t664, ptr %t669
  store %xiao.value %t665, ptr %t670
  store %xiao.value zeroinitializer, ptr %t671
  %t672 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t668, ptr %t669, ptr %t670, ptr %t671)
  %t673 = icmp eq i32 %t672, 0
  br i1 %t673, label %abi.ok325, label %abi.status.fail326
abi.status.fail326:
  call i32 @xiao_runtime_error_attach_span(i64 1105, i64 1116)
  br label %dynamic.binary.fail323
abi.ok325:
  %t674 = load %xiao.value, ptr %t671
  store %xiao.value %t664, ptr %t675
  call void @xiao_runtime_value_release_strong(ptr %t675)
  store %xiao.value %t665, ptr %t676
  call void @xiao_runtime_value_release_strong(ptr %t676)
  br label %dynamic.binary.continue324
dynamic.binary.fail323:
  store %xiao.value %t665, ptr %t677
  call void @xiao_runtime_value_release_strong(ptr %t677)
  br label %dynamic.binary.left.fail322
dynamic.binary.left.fail322:
  store %xiao.value %t664, ptr %t678
  call void @xiao_runtime_value_release_strong(ptr %t678)
  br label %xiao.fn.error
dynamic.binary.continue324:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t674, ptr %slot0
  br label %dynamic.if.merge319
dynamic.if.next318:
  br label %dynamic.if.merge319
dynamic.if.merge319:
  store %xiao.value zeroinitializer, ptr %t679
  %t680 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t679)
  %t681 = icmp eq i32 %t680, 0
  br i1 %t681, label %abi.ok327, label %abi.status.fail328
abi.status.fail328:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok327:
  %t682 = load %xiao.value, ptr %t679
  %t683 = extractvalue %xiao.value %t682, 0
  %t684 = icmp eq i32 %t683, 1
  br i1 %t684, label %dynamic.bool.ok329, label %xiao.fn.error
dynamic.bool.ok329:
  %t685 = extractvalue %xiao.value %t682, 1
  %t686 = trunc i64 %t685 to i1
  store %xiao.value %t682, ptr %t687
  call void @xiao_runtime_value_release_strong(ptr %t687)
  br i1 %t686, label %dynamic.if.then330, label %dynamic.if.next331
dynamic.if.then330:
  store %xiao.value zeroinitializer, ptr %t688
  %t689 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t688)
  %t690 = icmp eq i32 %t689, 0
  br i1 %t690, label %abi.ok333, label %abi.status.fail334
abi.status.fail334:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok333:
  %t691 = load %xiao.value, ptr %t688
  %t692 = call %xiao.value @xiao_runtime_value_int(i64 26)
  %t693 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes27, i64 0, i64 0
  %t694 = insertvalue %xiao.bytes zeroinitializer, ptr %t693, 0
  %t695 = insertvalue %xiao.bytes %t694, i64 3, 1
  store %xiao.value %t691, ptr %t696
  store %xiao.value %t692, ptr %t697
  store %xiao.value zeroinitializer, ptr %t698
  %t699 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t695, ptr %t696, ptr %t697, ptr %t698)
  %t700 = icmp eq i32 %t699, 0
  br i1 %t700, label %abi.ok338, label %abi.status.fail339
abi.status.fail339:
  call i32 @xiao_runtime_error_attach_span(i64 1148, i64 1159)
  br label %dynamic.binary.fail336
abi.ok338:
  %t701 = load %xiao.value, ptr %t698
  store %xiao.value %t691, ptr %t702
  call void @xiao_runtime_value_release_strong(ptr %t702)
  store %xiao.value %t692, ptr %t703
  call void @xiao_runtime_value_release_strong(ptr %t703)
  br label %dynamic.binary.continue337
dynamic.binary.fail336:
  store %xiao.value %t692, ptr %t704
  call void @xiao_runtime_value_release_strong(ptr %t704)
  br label %dynamic.binary.left.fail335
dynamic.binary.left.fail335:
  store %xiao.value %t691, ptr %t705
  call void @xiao_runtime_value_release_strong(ptr %t705)
  br label %xiao.fn.error
dynamic.binary.continue337:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t701, ptr %slot0
  br label %dynamic.if.merge332
dynamic.if.next331:
  br label %dynamic.if.merge332
dynamic.if.merge332:
  store %xiao.value zeroinitializer, ptr %t706
  %t707 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t706)
  %t708 = icmp eq i32 %t707, 0
  br i1 %t708, label %abi.ok340, label %abi.status.fail341
abi.status.fail341:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok340:
  %t709 = load %xiao.value, ptr %t706
  %t710 = extractvalue %xiao.value %t709, 0
  %t711 = icmp eq i32 %t710, 1
  br i1 %t711, label %dynamic.bool.ok342, label %xiao.fn.error
dynamic.bool.ok342:
  %t712 = extractvalue %xiao.value %t709, 1
  %t713 = trunc i64 %t712 to i1
  store %xiao.value %t709, ptr %t714
  call void @xiao_runtime_value_release_strong(ptr %t714)
  br i1 %t713, label %dynamic.if.then343, label %dynamic.if.next344
dynamic.if.then343:
  store %xiao.value zeroinitializer, ptr %t715
  %t716 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t715)
  %t717 = icmp eq i32 %t716, 0
  br i1 %t717, label %abi.ok346, label %abi.status.fail347
abi.status.fail347:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok346:
  %t718 = load %xiao.value, ptr %t715
  %t719 = call %xiao.value @xiao_runtime_value_int(i64 27)
  %t720 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes28, i64 0, i64 0
  %t721 = insertvalue %xiao.bytes zeroinitializer, ptr %t720, 0
  %t722 = insertvalue %xiao.bytes %t721, i64 3, 1
  store %xiao.value %t718, ptr %t723
  store %xiao.value %t719, ptr %t724
  store %xiao.value zeroinitializer, ptr %t725
  %t726 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t722, ptr %t723, ptr %t724, ptr %t725)
  %t727 = icmp eq i32 %t726, 0
  br i1 %t727, label %abi.ok351, label %abi.status.fail352
abi.status.fail352:
  call i32 @xiao_runtime_error_attach_span(i64 1191, i64 1202)
  br label %dynamic.binary.fail349
abi.ok351:
  %t728 = load %xiao.value, ptr %t725
  store %xiao.value %t718, ptr %t729
  call void @xiao_runtime_value_release_strong(ptr %t729)
  store %xiao.value %t719, ptr %t730
  call void @xiao_runtime_value_release_strong(ptr %t730)
  br label %dynamic.binary.continue350
dynamic.binary.fail349:
  store %xiao.value %t719, ptr %t731
  call void @xiao_runtime_value_release_strong(ptr %t731)
  br label %dynamic.binary.left.fail348
dynamic.binary.left.fail348:
  store %xiao.value %t718, ptr %t732
  call void @xiao_runtime_value_release_strong(ptr %t732)
  br label %xiao.fn.error
dynamic.binary.continue350:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t728, ptr %slot0
  br label %dynamic.if.merge345
dynamic.if.next344:
  br label %dynamic.if.merge345
dynamic.if.merge345:
  store %xiao.value zeroinitializer, ptr %t733
  %t734 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t733)
  %t735 = icmp eq i32 %t734, 0
  br i1 %t735, label %abi.ok353, label %abi.status.fail354
abi.status.fail354:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok353:
  %t736 = load %xiao.value, ptr %t733
  %t737 = extractvalue %xiao.value %t736, 0
  %t738 = icmp eq i32 %t737, 1
  br i1 %t738, label %dynamic.bool.ok355, label %xiao.fn.error
dynamic.bool.ok355:
  %t739 = extractvalue %xiao.value %t736, 1
  %t740 = trunc i64 %t739 to i1
  store %xiao.value %t736, ptr %t741
  call void @xiao_runtime_value_release_strong(ptr %t741)
  br i1 %t740, label %dynamic.if.then356, label %dynamic.if.next357
dynamic.if.then356:
  store %xiao.value zeroinitializer, ptr %t742
  %t743 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t742)
  %t744 = icmp eq i32 %t743, 0
  br i1 %t744, label %abi.ok359, label %abi.status.fail360
abi.status.fail360:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok359:
  %t745 = load %xiao.value, ptr %t742
  %t746 = call %xiao.value @xiao_runtime_value_int(i64 28)
  %t747 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes29, i64 0, i64 0
  %t748 = insertvalue %xiao.bytes zeroinitializer, ptr %t747, 0
  %t749 = insertvalue %xiao.bytes %t748, i64 3, 1
  store %xiao.value %t745, ptr %t750
  store %xiao.value %t746, ptr %t751
  store %xiao.value zeroinitializer, ptr %t752
  %t753 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t749, ptr %t750, ptr %t751, ptr %t752)
  %t754 = icmp eq i32 %t753, 0
  br i1 %t754, label %abi.ok364, label %abi.status.fail365
abi.status.fail365:
  call i32 @xiao_runtime_error_attach_span(i64 1234, i64 1245)
  br label %dynamic.binary.fail362
abi.ok364:
  %t755 = load %xiao.value, ptr %t752
  store %xiao.value %t745, ptr %t756
  call void @xiao_runtime_value_release_strong(ptr %t756)
  store %xiao.value %t746, ptr %t757
  call void @xiao_runtime_value_release_strong(ptr %t757)
  br label %dynamic.binary.continue363
dynamic.binary.fail362:
  store %xiao.value %t746, ptr %t758
  call void @xiao_runtime_value_release_strong(ptr %t758)
  br label %dynamic.binary.left.fail361
dynamic.binary.left.fail361:
  store %xiao.value %t745, ptr %t759
  call void @xiao_runtime_value_release_strong(ptr %t759)
  br label %xiao.fn.error
dynamic.binary.continue363:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t755, ptr %slot0
  br label %dynamic.if.merge358
dynamic.if.next357:
  br label %dynamic.if.merge358
dynamic.if.merge358:
  store %xiao.value zeroinitializer, ptr %t760
  %t761 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t760)
  %t762 = icmp eq i32 %t761, 0
  br i1 %t762, label %abi.ok366, label %abi.status.fail367
abi.status.fail367:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok366:
  %t763 = load %xiao.value, ptr %t760
  %t764 = extractvalue %xiao.value %t763, 0
  %t765 = icmp eq i32 %t764, 1
  br i1 %t765, label %dynamic.bool.ok368, label %xiao.fn.error
dynamic.bool.ok368:
  %t766 = extractvalue %xiao.value %t763, 1
  %t767 = trunc i64 %t766 to i1
  store %xiao.value %t763, ptr %t768
  call void @xiao_runtime_value_release_strong(ptr %t768)
  br i1 %t767, label %dynamic.if.then369, label %dynamic.if.next370
dynamic.if.then369:
  store %xiao.value zeroinitializer, ptr %t769
  %t770 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t769)
  %t771 = icmp eq i32 %t770, 0
  br i1 %t771, label %abi.ok372, label %abi.status.fail373
abi.status.fail373:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok372:
  %t772 = load %xiao.value, ptr %t769
  %t773 = call %xiao.value @xiao_runtime_value_int(i64 29)
  %t774 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes30, i64 0, i64 0
  %t775 = insertvalue %xiao.bytes zeroinitializer, ptr %t774, 0
  %t776 = insertvalue %xiao.bytes %t775, i64 3, 1
  store %xiao.value %t772, ptr %t777
  store %xiao.value %t773, ptr %t778
  store %xiao.value zeroinitializer, ptr %t779
  %t780 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t776, ptr %t777, ptr %t778, ptr %t779)
  %t781 = icmp eq i32 %t780, 0
  br i1 %t781, label %abi.ok377, label %abi.status.fail378
abi.status.fail378:
  call i32 @xiao_runtime_error_attach_span(i64 1277, i64 1288)
  br label %dynamic.binary.fail375
abi.ok377:
  %t782 = load %xiao.value, ptr %t779
  store %xiao.value %t772, ptr %t783
  call void @xiao_runtime_value_release_strong(ptr %t783)
  store %xiao.value %t773, ptr %t784
  call void @xiao_runtime_value_release_strong(ptr %t784)
  br label %dynamic.binary.continue376
dynamic.binary.fail375:
  store %xiao.value %t773, ptr %t785
  call void @xiao_runtime_value_release_strong(ptr %t785)
  br label %dynamic.binary.left.fail374
dynamic.binary.left.fail374:
  store %xiao.value %t772, ptr %t786
  call void @xiao_runtime_value_release_strong(ptr %t786)
  br label %xiao.fn.error
dynamic.binary.continue376:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t782, ptr %slot0
  br label %dynamic.if.merge371
dynamic.if.next370:
  br label %dynamic.if.merge371
dynamic.if.merge371:
  store %xiao.value zeroinitializer, ptr %t787
  %t788 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t787)
  %t789 = icmp eq i32 %t788, 0
  br i1 %t789, label %abi.ok379, label %abi.status.fail380
abi.status.fail380:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok379:
  %t790 = load %xiao.value, ptr %t787
  %t791 = extractvalue %xiao.value %t790, 0
  %t792 = icmp eq i32 %t791, 1
  br i1 %t792, label %dynamic.bool.ok381, label %xiao.fn.error
dynamic.bool.ok381:
  %t793 = extractvalue %xiao.value %t790, 1
  %t794 = trunc i64 %t793 to i1
  store %xiao.value %t790, ptr %t795
  call void @xiao_runtime_value_release_strong(ptr %t795)
  br i1 %t794, label %dynamic.if.then382, label %dynamic.if.next383
dynamic.if.then382:
  store %xiao.value zeroinitializer, ptr %t796
  %t797 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t796)
  %t798 = icmp eq i32 %t797, 0
  br i1 %t798, label %abi.ok385, label %abi.status.fail386
abi.status.fail386:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok385:
  %t799 = load %xiao.value, ptr %t796
  %t800 = call %xiao.value @xiao_runtime_value_int(i64 30)
  %t801 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes31, i64 0, i64 0
  %t802 = insertvalue %xiao.bytes zeroinitializer, ptr %t801, 0
  %t803 = insertvalue %xiao.bytes %t802, i64 3, 1
  store %xiao.value %t799, ptr %t804
  store %xiao.value %t800, ptr %t805
  store %xiao.value zeroinitializer, ptr %t806
  %t807 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t803, ptr %t804, ptr %t805, ptr %t806)
  %t808 = icmp eq i32 %t807, 0
  br i1 %t808, label %abi.ok390, label %abi.status.fail391
abi.status.fail391:
  call i32 @xiao_runtime_error_attach_span(i64 1320, i64 1331)
  br label %dynamic.binary.fail388
abi.ok390:
  %t809 = load %xiao.value, ptr %t806
  store %xiao.value %t799, ptr %t810
  call void @xiao_runtime_value_release_strong(ptr %t810)
  store %xiao.value %t800, ptr %t811
  call void @xiao_runtime_value_release_strong(ptr %t811)
  br label %dynamic.binary.continue389
dynamic.binary.fail388:
  store %xiao.value %t800, ptr %t812
  call void @xiao_runtime_value_release_strong(ptr %t812)
  br label %dynamic.binary.left.fail387
dynamic.binary.left.fail387:
  store %xiao.value %t799, ptr %t813
  call void @xiao_runtime_value_release_strong(ptr %t813)
  br label %xiao.fn.error
dynamic.binary.continue389:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t809, ptr %slot0
  br label %dynamic.if.merge384
dynamic.if.next383:
  br label %dynamic.if.merge384
dynamic.if.merge384:
  store %xiao.value zeroinitializer, ptr %t814
  %t815 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t814)
  %t816 = icmp eq i32 %t815, 0
  br i1 %t816, label %abi.ok392, label %abi.status.fail393
abi.status.fail393:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok392:
  %t817 = load %xiao.value, ptr %t814
  %t818 = extractvalue %xiao.value %t817, 0
  %t819 = icmp eq i32 %t818, 1
  br i1 %t819, label %dynamic.bool.ok394, label %xiao.fn.error
dynamic.bool.ok394:
  %t820 = extractvalue %xiao.value %t817, 1
  %t821 = trunc i64 %t820 to i1
  store %xiao.value %t817, ptr %t822
  call void @xiao_runtime_value_release_strong(ptr %t822)
  br i1 %t821, label %dynamic.if.then395, label %dynamic.if.next396
dynamic.if.then395:
  store %xiao.value zeroinitializer, ptr %t823
  %t824 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t823)
  %t825 = icmp eq i32 %t824, 0
  br i1 %t825, label %abi.ok398, label %abi.status.fail399
abi.status.fail399:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok398:
  %t826 = load %xiao.value, ptr %t823
  %t827 = call %xiao.value @xiao_runtime_value_int(i64 31)
  %t828 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes32, i64 0, i64 0
  %t829 = insertvalue %xiao.bytes zeroinitializer, ptr %t828, 0
  %t830 = insertvalue %xiao.bytes %t829, i64 3, 1
  store %xiao.value %t826, ptr %t831
  store %xiao.value %t827, ptr %t832
  store %xiao.value zeroinitializer, ptr %t833
  %t834 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t830, ptr %t831, ptr %t832, ptr %t833)
  %t835 = icmp eq i32 %t834, 0
  br i1 %t835, label %abi.ok403, label %abi.status.fail404
abi.status.fail404:
  call i32 @xiao_runtime_error_attach_span(i64 1363, i64 1374)
  br label %dynamic.binary.fail401
abi.ok403:
  %t836 = load %xiao.value, ptr %t833
  store %xiao.value %t826, ptr %t837
  call void @xiao_runtime_value_release_strong(ptr %t837)
  store %xiao.value %t827, ptr %t838
  call void @xiao_runtime_value_release_strong(ptr %t838)
  br label %dynamic.binary.continue402
dynamic.binary.fail401:
  store %xiao.value %t827, ptr %t839
  call void @xiao_runtime_value_release_strong(ptr %t839)
  br label %dynamic.binary.left.fail400
dynamic.binary.left.fail400:
  store %xiao.value %t826, ptr %t840
  call void @xiao_runtime_value_release_strong(ptr %t840)
  br label %xiao.fn.error
dynamic.binary.continue402:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t836, ptr %slot0
  br label %dynamic.if.merge397
dynamic.if.next396:
  br label %dynamic.if.merge397
dynamic.if.merge397:
  store %xiao.value zeroinitializer, ptr %t841
  %t842 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t841)
  %t843 = icmp eq i32 %t842, 0
  br i1 %t843, label %abi.ok405, label %abi.status.fail406
abi.status.fail406:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok405:
  %t844 = load %xiao.value, ptr %t841
  %t845 = extractvalue %xiao.value %t844, 0
  %t846 = icmp eq i32 %t845, 1
  br i1 %t846, label %dynamic.bool.ok407, label %xiao.fn.error
dynamic.bool.ok407:
  %t847 = extractvalue %xiao.value %t844, 1
  %t848 = trunc i64 %t847 to i1
  store %xiao.value %t844, ptr %t849
  call void @xiao_runtime_value_release_strong(ptr %t849)
  br i1 %t848, label %dynamic.if.then408, label %dynamic.if.next409
dynamic.if.then408:
  store %xiao.value zeroinitializer, ptr %t850
  %t851 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t850)
  %t852 = icmp eq i32 %t851, 0
  br i1 %t852, label %abi.ok411, label %abi.status.fail412
abi.status.fail412:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok411:
  %t853 = load %xiao.value, ptr %t850
  %t854 = call %xiao.value @xiao_runtime_value_int(i64 32)
  %t855 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes33, i64 0, i64 0
  %t856 = insertvalue %xiao.bytes zeroinitializer, ptr %t855, 0
  %t857 = insertvalue %xiao.bytes %t856, i64 3, 1
  store %xiao.value %t853, ptr %t858
  store %xiao.value %t854, ptr %t859
  store %xiao.value zeroinitializer, ptr %t860
  %t861 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t857, ptr %t858, ptr %t859, ptr %t860)
  %t862 = icmp eq i32 %t861, 0
  br i1 %t862, label %abi.ok416, label %abi.status.fail417
abi.status.fail417:
  call i32 @xiao_runtime_error_attach_span(i64 1406, i64 1417)
  br label %dynamic.binary.fail414
abi.ok416:
  %t863 = load %xiao.value, ptr %t860
  store %xiao.value %t853, ptr %t864
  call void @xiao_runtime_value_release_strong(ptr %t864)
  store %xiao.value %t854, ptr %t865
  call void @xiao_runtime_value_release_strong(ptr %t865)
  br label %dynamic.binary.continue415
dynamic.binary.fail414:
  store %xiao.value %t854, ptr %t866
  call void @xiao_runtime_value_release_strong(ptr %t866)
  br label %dynamic.binary.left.fail413
dynamic.binary.left.fail413:
  store %xiao.value %t853, ptr %t867
  call void @xiao_runtime_value_release_strong(ptr %t867)
  br label %xiao.fn.error
dynamic.binary.continue415:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t863, ptr %slot0
  br label %dynamic.if.merge410
dynamic.if.next409:
  br label %dynamic.if.merge410
dynamic.if.merge410:
  store %xiao.value zeroinitializer, ptr %t868
  %t869 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t868)
  %t870 = icmp eq i32 %t869, 0
  br i1 %t870, label %abi.ok418, label %abi.status.fail419
abi.status.fail419:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok418:
  %t871 = load %xiao.value, ptr %t868
  %t872 = extractvalue %xiao.value %t871, 0
  %t873 = icmp eq i32 %t872, 1
  br i1 %t873, label %dynamic.bool.ok420, label %xiao.fn.error
dynamic.bool.ok420:
  %t874 = extractvalue %xiao.value %t871, 1
  %t875 = trunc i64 %t874 to i1
  store %xiao.value %t871, ptr %t876
  call void @xiao_runtime_value_release_strong(ptr %t876)
  br i1 %t875, label %dynamic.if.then421, label %dynamic.if.next422
dynamic.if.then421:
  store %xiao.value zeroinitializer, ptr %t877
  %t878 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t877)
  %t879 = icmp eq i32 %t878, 0
  br i1 %t879, label %abi.ok424, label %abi.status.fail425
abi.status.fail425:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok424:
  %t880 = load %xiao.value, ptr %t877
  %t881 = call %xiao.value @xiao_runtime_value_int(i64 33)
  %t882 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes34, i64 0, i64 0
  %t883 = insertvalue %xiao.bytes zeroinitializer, ptr %t882, 0
  %t884 = insertvalue %xiao.bytes %t883, i64 3, 1
  store %xiao.value %t880, ptr %t885
  store %xiao.value %t881, ptr %t886
  store %xiao.value zeroinitializer, ptr %t887
  %t888 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t884, ptr %t885, ptr %t886, ptr %t887)
  %t889 = icmp eq i32 %t888, 0
  br i1 %t889, label %abi.ok429, label %abi.status.fail430
abi.status.fail430:
  call i32 @xiao_runtime_error_attach_span(i64 1449, i64 1460)
  br label %dynamic.binary.fail427
abi.ok429:
  %t890 = load %xiao.value, ptr %t887
  store %xiao.value %t880, ptr %t891
  call void @xiao_runtime_value_release_strong(ptr %t891)
  store %xiao.value %t881, ptr %t892
  call void @xiao_runtime_value_release_strong(ptr %t892)
  br label %dynamic.binary.continue428
dynamic.binary.fail427:
  store %xiao.value %t881, ptr %t893
  call void @xiao_runtime_value_release_strong(ptr %t893)
  br label %dynamic.binary.left.fail426
dynamic.binary.left.fail426:
  store %xiao.value %t880, ptr %t894
  call void @xiao_runtime_value_release_strong(ptr %t894)
  br label %xiao.fn.error
dynamic.binary.continue428:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t890, ptr %slot0
  br label %dynamic.if.merge423
dynamic.if.next422:
  br label %dynamic.if.merge423
dynamic.if.merge423:
  store %xiao.value zeroinitializer, ptr %t895
  %t896 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t895)
  %t897 = icmp eq i32 %t896, 0
  br i1 %t897, label %abi.ok431, label %abi.status.fail432
abi.status.fail432:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok431:
  %t898 = load %xiao.value, ptr %t895
  %t899 = extractvalue %xiao.value %t898, 0
  %t900 = icmp eq i32 %t899, 1
  br i1 %t900, label %dynamic.bool.ok433, label %xiao.fn.error
dynamic.bool.ok433:
  %t901 = extractvalue %xiao.value %t898, 1
  %t902 = trunc i64 %t901 to i1
  store %xiao.value %t898, ptr %t903
  call void @xiao_runtime_value_release_strong(ptr %t903)
  br i1 %t902, label %dynamic.if.then434, label %dynamic.if.next435
dynamic.if.then434:
  store %xiao.value zeroinitializer, ptr %t904
  %t905 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t904)
  %t906 = icmp eq i32 %t905, 0
  br i1 %t906, label %abi.ok437, label %abi.status.fail438
abi.status.fail438:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok437:
  %t907 = load %xiao.value, ptr %t904
  %t908 = call %xiao.value @xiao_runtime_value_int(i64 34)
  %t909 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes35, i64 0, i64 0
  %t910 = insertvalue %xiao.bytes zeroinitializer, ptr %t909, 0
  %t911 = insertvalue %xiao.bytes %t910, i64 3, 1
  store %xiao.value %t907, ptr %t912
  store %xiao.value %t908, ptr %t913
  store %xiao.value zeroinitializer, ptr %t914
  %t915 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t911, ptr %t912, ptr %t913, ptr %t914)
  %t916 = icmp eq i32 %t915, 0
  br i1 %t916, label %abi.ok442, label %abi.status.fail443
abi.status.fail443:
  call i32 @xiao_runtime_error_attach_span(i64 1492, i64 1503)
  br label %dynamic.binary.fail440
abi.ok442:
  %t917 = load %xiao.value, ptr %t914
  store %xiao.value %t907, ptr %t918
  call void @xiao_runtime_value_release_strong(ptr %t918)
  store %xiao.value %t908, ptr %t919
  call void @xiao_runtime_value_release_strong(ptr %t919)
  br label %dynamic.binary.continue441
dynamic.binary.fail440:
  store %xiao.value %t908, ptr %t920
  call void @xiao_runtime_value_release_strong(ptr %t920)
  br label %dynamic.binary.left.fail439
dynamic.binary.left.fail439:
  store %xiao.value %t907, ptr %t921
  call void @xiao_runtime_value_release_strong(ptr %t921)
  br label %xiao.fn.error
dynamic.binary.continue441:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t917, ptr %slot0
  br label %dynamic.if.merge436
dynamic.if.next435:
  br label %dynamic.if.merge436
dynamic.if.merge436:
  store %xiao.value zeroinitializer, ptr %t922
  %t923 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t922)
  %t924 = icmp eq i32 %t923, 0
  br i1 %t924, label %abi.ok444, label %abi.status.fail445
abi.status.fail445:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok444:
  %t925 = load %xiao.value, ptr %t922
  %t926 = extractvalue %xiao.value %t925, 0
  %t927 = icmp eq i32 %t926, 1
  br i1 %t927, label %dynamic.bool.ok446, label %xiao.fn.error
dynamic.bool.ok446:
  %t928 = extractvalue %xiao.value %t925, 1
  %t929 = trunc i64 %t928 to i1
  store %xiao.value %t925, ptr %t930
  call void @xiao_runtime_value_release_strong(ptr %t930)
  br i1 %t929, label %dynamic.if.then447, label %dynamic.if.next448
dynamic.if.then447:
  store %xiao.value zeroinitializer, ptr %t931
  %t932 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t931)
  %t933 = icmp eq i32 %t932, 0
  br i1 %t933, label %abi.ok450, label %abi.status.fail451
abi.status.fail451:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok450:
  %t934 = load %xiao.value, ptr %t931
  %t935 = call %xiao.value @xiao_runtime_value_int(i64 35)
  %t936 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes36, i64 0, i64 0
  %t937 = insertvalue %xiao.bytes zeroinitializer, ptr %t936, 0
  %t938 = insertvalue %xiao.bytes %t937, i64 3, 1
  store %xiao.value %t934, ptr %t939
  store %xiao.value %t935, ptr %t940
  store %xiao.value zeroinitializer, ptr %t941
  %t942 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t938, ptr %t939, ptr %t940, ptr %t941)
  %t943 = icmp eq i32 %t942, 0
  br i1 %t943, label %abi.ok455, label %abi.status.fail456
abi.status.fail456:
  call i32 @xiao_runtime_error_attach_span(i64 1535, i64 1546)
  br label %dynamic.binary.fail453
abi.ok455:
  %t944 = load %xiao.value, ptr %t941
  store %xiao.value %t934, ptr %t945
  call void @xiao_runtime_value_release_strong(ptr %t945)
  store %xiao.value %t935, ptr %t946
  call void @xiao_runtime_value_release_strong(ptr %t946)
  br label %dynamic.binary.continue454
dynamic.binary.fail453:
  store %xiao.value %t935, ptr %t947
  call void @xiao_runtime_value_release_strong(ptr %t947)
  br label %dynamic.binary.left.fail452
dynamic.binary.left.fail452:
  store %xiao.value %t934, ptr %t948
  call void @xiao_runtime_value_release_strong(ptr %t948)
  br label %xiao.fn.error
dynamic.binary.continue454:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t944, ptr %slot0
  br label %dynamic.if.merge449
dynamic.if.next448:
  br label %dynamic.if.merge449
dynamic.if.merge449:
  store %xiao.value zeroinitializer, ptr %t949
  %t950 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t949)
  %t951 = icmp eq i32 %t950, 0
  br i1 %t951, label %abi.ok457, label %abi.status.fail458
abi.status.fail458:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok457:
  %t952 = load %xiao.value, ptr %t949
  %t953 = extractvalue %xiao.value %t952, 0
  %t954 = icmp eq i32 %t953, 1
  br i1 %t954, label %dynamic.bool.ok459, label %xiao.fn.error
dynamic.bool.ok459:
  %t955 = extractvalue %xiao.value %t952, 1
  %t956 = trunc i64 %t955 to i1
  store %xiao.value %t952, ptr %t957
  call void @xiao_runtime_value_release_strong(ptr %t957)
  br i1 %t956, label %dynamic.if.then460, label %dynamic.if.next461
dynamic.if.then460:
  store %xiao.value zeroinitializer, ptr %t958
  %t959 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t958)
  %t960 = icmp eq i32 %t959, 0
  br i1 %t960, label %abi.ok463, label %abi.status.fail464
abi.status.fail464:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok463:
  %t961 = load %xiao.value, ptr %t958
  %t962 = call %xiao.value @xiao_runtime_value_int(i64 36)
  %t963 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes37, i64 0, i64 0
  %t964 = insertvalue %xiao.bytes zeroinitializer, ptr %t963, 0
  %t965 = insertvalue %xiao.bytes %t964, i64 3, 1
  store %xiao.value %t961, ptr %t966
  store %xiao.value %t962, ptr %t967
  store %xiao.value zeroinitializer, ptr %t968
  %t969 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t965, ptr %t966, ptr %t967, ptr %t968)
  %t970 = icmp eq i32 %t969, 0
  br i1 %t970, label %abi.ok468, label %abi.status.fail469
abi.status.fail469:
  call i32 @xiao_runtime_error_attach_span(i64 1578, i64 1589)
  br label %dynamic.binary.fail466
abi.ok468:
  %t971 = load %xiao.value, ptr %t968
  store %xiao.value %t961, ptr %t972
  call void @xiao_runtime_value_release_strong(ptr %t972)
  store %xiao.value %t962, ptr %t973
  call void @xiao_runtime_value_release_strong(ptr %t973)
  br label %dynamic.binary.continue467
dynamic.binary.fail466:
  store %xiao.value %t962, ptr %t974
  call void @xiao_runtime_value_release_strong(ptr %t974)
  br label %dynamic.binary.left.fail465
dynamic.binary.left.fail465:
  store %xiao.value %t961, ptr %t975
  call void @xiao_runtime_value_release_strong(ptr %t975)
  br label %xiao.fn.error
dynamic.binary.continue467:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t971, ptr %slot0
  br label %dynamic.if.merge462
dynamic.if.next461:
  br label %dynamic.if.merge462
dynamic.if.merge462:
  store %xiao.value zeroinitializer, ptr %t976
  %t977 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t976)
  %t978 = icmp eq i32 %t977, 0
  br i1 %t978, label %abi.ok470, label %abi.status.fail471
abi.status.fail471:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok470:
  %t979 = load %xiao.value, ptr %t976
  %t980 = extractvalue %xiao.value %t979, 0
  %t981 = icmp eq i32 %t980, 1
  br i1 %t981, label %dynamic.bool.ok472, label %xiao.fn.error
dynamic.bool.ok472:
  %t982 = extractvalue %xiao.value %t979, 1
  %t983 = trunc i64 %t982 to i1
  store %xiao.value %t979, ptr %t984
  call void @xiao_runtime_value_release_strong(ptr %t984)
  br i1 %t983, label %dynamic.if.then473, label %dynamic.if.next474
dynamic.if.then473:
  store %xiao.value zeroinitializer, ptr %t985
  %t986 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t985)
  %t987 = icmp eq i32 %t986, 0
  br i1 %t987, label %abi.ok476, label %abi.status.fail477
abi.status.fail477:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok476:
  %t988 = load %xiao.value, ptr %t985
  %t989 = call %xiao.value @xiao_runtime_value_int(i64 37)
  %t990 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes38, i64 0, i64 0
  %t991 = insertvalue %xiao.bytes zeroinitializer, ptr %t990, 0
  %t992 = insertvalue %xiao.bytes %t991, i64 3, 1
  store %xiao.value %t988, ptr %t993
  store %xiao.value %t989, ptr %t994
  store %xiao.value zeroinitializer, ptr %t995
  %t996 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t992, ptr %t993, ptr %t994, ptr %t995)
  %t997 = icmp eq i32 %t996, 0
  br i1 %t997, label %abi.ok481, label %abi.status.fail482
abi.status.fail482:
  call i32 @xiao_runtime_error_attach_span(i64 1621, i64 1632)
  br label %dynamic.binary.fail479
abi.ok481:
  %t998 = load %xiao.value, ptr %t995
  store %xiao.value %t988, ptr %t999
  call void @xiao_runtime_value_release_strong(ptr %t999)
  store %xiao.value %t989, ptr %t1000
  call void @xiao_runtime_value_release_strong(ptr %t1000)
  br label %dynamic.binary.continue480
dynamic.binary.fail479:
  store %xiao.value %t989, ptr %t1001
  call void @xiao_runtime_value_release_strong(ptr %t1001)
  br label %dynamic.binary.left.fail478
dynamic.binary.left.fail478:
  store %xiao.value %t988, ptr %t1002
  call void @xiao_runtime_value_release_strong(ptr %t1002)
  br label %xiao.fn.error
dynamic.binary.continue480:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t998, ptr %slot0
  br label %dynamic.if.merge475
dynamic.if.next474:
  br label %dynamic.if.merge475
dynamic.if.merge475:
  store %xiao.value zeroinitializer, ptr %t1003
  %t1004 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1003)
  %t1005 = icmp eq i32 %t1004, 0
  br i1 %t1005, label %abi.ok483, label %abi.status.fail484
abi.status.fail484:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok483:
  %t1006 = load %xiao.value, ptr %t1003
  %t1007 = extractvalue %xiao.value %t1006, 0
  %t1008 = icmp eq i32 %t1007, 1
  br i1 %t1008, label %dynamic.bool.ok485, label %xiao.fn.error
dynamic.bool.ok485:
  %t1009 = extractvalue %xiao.value %t1006, 1
  %t1010 = trunc i64 %t1009 to i1
  store %xiao.value %t1006, ptr %t1011
  call void @xiao_runtime_value_release_strong(ptr %t1011)
  br i1 %t1010, label %dynamic.if.then486, label %dynamic.if.next487
dynamic.if.then486:
  store %xiao.value zeroinitializer, ptr %t1012
  %t1013 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1012)
  %t1014 = icmp eq i32 %t1013, 0
  br i1 %t1014, label %abi.ok489, label %abi.status.fail490
abi.status.fail490:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok489:
  %t1015 = load %xiao.value, ptr %t1012
  %t1016 = call %xiao.value @xiao_runtime_value_int(i64 38)
  %t1017 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes39, i64 0, i64 0
  %t1018 = insertvalue %xiao.bytes zeroinitializer, ptr %t1017, 0
  %t1019 = insertvalue %xiao.bytes %t1018, i64 3, 1
  store %xiao.value %t1015, ptr %t1020
  store %xiao.value %t1016, ptr %t1021
  store %xiao.value zeroinitializer, ptr %t1022
  %t1023 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1019, ptr %t1020, ptr %t1021, ptr %t1022)
  %t1024 = icmp eq i32 %t1023, 0
  br i1 %t1024, label %abi.ok494, label %abi.status.fail495
abi.status.fail495:
  call i32 @xiao_runtime_error_attach_span(i64 1664, i64 1675)
  br label %dynamic.binary.fail492
abi.ok494:
  %t1025 = load %xiao.value, ptr %t1022
  store %xiao.value %t1015, ptr %t1026
  call void @xiao_runtime_value_release_strong(ptr %t1026)
  store %xiao.value %t1016, ptr %t1027
  call void @xiao_runtime_value_release_strong(ptr %t1027)
  br label %dynamic.binary.continue493
dynamic.binary.fail492:
  store %xiao.value %t1016, ptr %t1028
  call void @xiao_runtime_value_release_strong(ptr %t1028)
  br label %dynamic.binary.left.fail491
dynamic.binary.left.fail491:
  store %xiao.value %t1015, ptr %t1029
  call void @xiao_runtime_value_release_strong(ptr %t1029)
  br label %xiao.fn.error
dynamic.binary.continue493:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1025, ptr %slot0
  br label %dynamic.if.merge488
dynamic.if.next487:
  br label %dynamic.if.merge488
dynamic.if.merge488:
  store %xiao.value zeroinitializer, ptr %t1030
  %t1031 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1030)
  %t1032 = icmp eq i32 %t1031, 0
  br i1 %t1032, label %abi.ok496, label %abi.status.fail497
abi.status.fail497:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok496:
  %t1033 = load %xiao.value, ptr %t1030
  %t1034 = extractvalue %xiao.value %t1033, 0
  %t1035 = icmp eq i32 %t1034, 1
  br i1 %t1035, label %dynamic.bool.ok498, label %xiao.fn.error
dynamic.bool.ok498:
  %t1036 = extractvalue %xiao.value %t1033, 1
  %t1037 = trunc i64 %t1036 to i1
  store %xiao.value %t1033, ptr %t1038
  call void @xiao_runtime_value_release_strong(ptr %t1038)
  br i1 %t1037, label %dynamic.if.then499, label %dynamic.if.next500
dynamic.if.then499:
  store %xiao.value zeroinitializer, ptr %t1039
  %t1040 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1039)
  %t1041 = icmp eq i32 %t1040, 0
  br i1 %t1041, label %abi.ok502, label %abi.status.fail503
abi.status.fail503:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok502:
  %t1042 = load %xiao.value, ptr %t1039
  %t1043 = call %xiao.value @xiao_runtime_value_int(i64 39)
  %t1044 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes40, i64 0, i64 0
  %t1045 = insertvalue %xiao.bytes zeroinitializer, ptr %t1044, 0
  %t1046 = insertvalue %xiao.bytes %t1045, i64 3, 1
  store %xiao.value %t1042, ptr %t1047
  store %xiao.value %t1043, ptr %t1048
  store %xiao.value zeroinitializer, ptr %t1049
  %t1050 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1046, ptr %t1047, ptr %t1048, ptr %t1049)
  %t1051 = icmp eq i32 %t1050, 0
  br i1 %t1051, label %abi.ok507, label %abi.status.fail508
abi.status.fail508:
  call i32 @xiao_runtime_error_attach_span(i64 1707, i64 1718)
  br label %dynamic.binary.fail505
abi.ok507:
  %t1052 = load %xiao.value, ptr %t1049
  store %xiao.value %t1042, ptr %t1053
  call void @xiao_runtime_value_release_strong(ptr %t1053)
  store %xiao.value %t1043, ptr %t1054
  call void @xiao_runtime_value_release_strong(ptr %t1054)
  br label %dynamic.binary.continue506
dynamic.binary.fail505:
  store %xiao.value %t1043, ptr %t1055
  call void @xiao_runtime_value_release_strong(ptr %t1055)
  br label %dynamic.binary.left.fail504
dynamic.binary.left.fail504:
  store %xiao.value %t1042, ptr %t1056
  call void @xiao_runtime_value_release_strong(ptr %t1056)
  br label %xiao.fn.error
dynamic.binary.continue506:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1052, ptr %slot0
  br label %dynamic.if.merge501
dynamic.if.next500:
  br label %dynamic.if.merge501
dynamic.if.merge501:
  store %xiao.value zeroinitializer, ptr %t1057
  %t1058 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1057)
  %t1059 = icmp eq i32 %t1058, 0
  br i1 %t1059, label %abi.ok509, label %abi.status.fail510
abi.status.fail510:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok509:
  %t1060 = load %xiao.value, ptr %t1057
  %t1061 = extractvalue %xiao.value %t1060, 0
  %t1062 = icmp eq i32 %t1061, 1
  br i1 %t1062, label %dynamic.bool.ok511, label %xiao.fn.error
dynamic.bool.ok511:
  %t1063 = extractvalue %xiao.value %t1060, 1
  %t1064 = trunc i64 %t1063 to i1
  store %xiao.value %t1060, ptr %t1065
  call void @xiao_runtime_value_release_strong(ptr %t1065)
  br i1 %t1064, label %dynamic.if.then512, label %dynamic.if.next513
dynamic.if.then512:
  store %xiao.value zeroinitializer, ptr %t1066
  %t1067 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1066)
  %t1068 = icmp eq i32 %t1067, 0
  br i1 %t1068, label %abi.ok515, label %abi.status.fail516
abi.status.fail516:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok515:
  %t1069 = load %xiao.value, ptr %t1066
  %t1070 = call %xiao.value @xiao_runtime_value_int(i64 40)
  %t1071 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes41, i64 0, i64 0
  %t1072 = insertvalue %xiao.bytes zeroinitializer, ptr %t1071, 0
  %t1073 = insertvalue %xiao.bytes %t1072, i64 3, 1
  store %xiao.value %t1069, ptr %t1074
  store %xiao.value %t1070, ptr %t1075
  store %xiao.value zeroinitializer, ptr %t1076
  %t1077 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1073, ptr %t1074, ptr %t1075, ptr %t1076)
  %t1078 = icmp eq i32 %t1077, 0
  br i1 %t1078, label %abi.ok520, label %abi.status.fail521
abi.status.fail521:
  call i32 @xiao_runtime_error_attach_span(i64 1750, i64 1761)
  br label %dynamic.binary.fail518
abi.ok520:
  %t1079 = load %xiao.value, ptr %t1076
  store %xiao.value %t1069, ptr %t1080
  call void @xiao_runtime_value_release_strong(ptr %t1080)
  store %xiao.value %t1070, ptr %t1081
  call void @xiao_runtime_value_release_strong(ptr %t1081)
  br label %dynamic.binary.continue519
dynamic.binary.fail518:
  store %xiao.value %t1070, ptr %t1082
  call void @xiao_runtime_value_release_strong(ptr %t1082)
  br label %dynamic.binary.left.fail517
dynamic.binary.left.fail517:
  store %xiao.value %t1069, ptr %t1083
  call void @xiao_runtime_value_release_strong(ptr %t1083)
  br label %xiao.fn.error
dynamic.binary.continue519:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1079, ptr %slot0
  br label %dynamic.if.merge514
dynamic.if.next513:
  br label %dynamic.if.merge514
dynamic.if.merge514:
  store %xiao.value zeroinitializer, ptr %t1084
  %t1085 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1084)
  %t1086 = icmp eq i32 %t1085, 0
  br i1 %t1086, label %abi.ok522, label %abi.status.fail523
abi.status.fail523:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok522:
  %t1087 = load %xiao.value, ptr %t1084
  %t1088 = extractvalue %xiao.value %t1087, 0
  %t1089 = icmp eq i32 %t1088, 1
  br i1 %t1089, label %dynamic.bool.ok524, label %xiao.fn.error
dynamic.bool.ok524:
  %t1090 = extractvalue %xiao.value %t1087, 1
  %t1091 = trunc i64 %t1090 to i1
  store %xiao.value %t1087, ptr %t1092
  call void @xiao_runtime_value_release_strong(ptr %t1092)
  br i1 %t1091, label %dynamic.if.then525, label %dynamic.if.next526
dynamic.if.then525:
  store %xiao.value zeroinitializer, ptr %t1093
  %t1094 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1093)
  %t1095 = icmp eq i32 %t1094, 0
  br i1 %t1095, label %abi.ok528, label %abi.status.fail529
abi.status.fail529:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok528:
  %t1096 = load %xiao.value, ptr %t1093
  %t1097 = call %xiao.value @xiao_runtime_value_int(i64 41)
  %t1098 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes42, i64 0, i64 0
  %t1099 = insertvalue %xiao.bytes zeroinitializer, ptr %t1098, 0
  %t1100 = insertvalue %xiao.bytes %t1099, i64 3, 1
  store %xiao.value %t1096, ptr %t1101
  store %xiao.value %t1097, ptr %t1102
  store %xiao.value zeroinitializer, ptr %t1103
  %t1104 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1100, ptr %t1101, ptr %t1102, ptr %t1103)
  %t1105 = icmp eq i32 %t1104, 0
  br i1 %t1105, label %abi.ok533, label %abi.status.fail534
abi.status.fail534:
  call i32 @xiao_runtime_error_attach_span(i64 1793, i64 1804)
  br label %dynamic.binary.fail531
abi.ok533:
  %t1106 = load %xiao.value, ptr %t1103
  store %xiao.value %t1096, ptr %t1107
  call void @xiao_runtime_value_release_strong(ptr %t1107)
  store %xiao.value %t1097, ptr %t1108
  call void @xiao_runtime_value_release_strong(ptr %t1108)
  br label %dynamic.binary.continue532
dynamic.binary.fail531:
  store %xiao.value %t1097, ptr %t1109
  call void @xiao_runtime_value_release_strong(ptr %t1109)
  br label %dynamic.binary.left.fail530
dynamic.binary.left.fail530:
  store %xiao.value %t1096, ptr %t1110
  call void @xiao_runtime_value_release_strong(ptr %t1110)
  br label %xiao.fn.error
dynamic.binary.continue532:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1106, ptr %slot0
  br label %dynamic.if.merge527
dynamic.if.next526:
  br label %dynamic.if.merge527
dynamic.if.merge527:
  store %xiao.value zeroinitializer, ptr %t1111
  %t1112 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1111)
  %t1113 = icmp eq i32 %t1112, 0
  br i1 %t1113, label %abi.ok535, label %abi.status.fail536
abi.status.fail536:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok535:
  %t1114 = load %xiao.value, ptr %t1111
  %t1115 = extractvalue %xiao.value %t1114, 0
  %t1116 = icmp eq i32 %t1115, 1
  br i1 %t1116, label %dynamic.bool.ok537, label %xiao.fn.error
dynamic.bool.ok537:
  %t1117 = extractvalue %xiao.value %t1114, 1
  %t1118 = trunc i64 %t1117 to i1
  store %xiao.value %t1114, ptr %t1119
  call void @xiao_runtime_value_release_strong(ptr %t1119)
  br i1 %t1118, label %dynamic.if.then538, label %dynamic.if.next539
dynamic.if.then538:
  store %xiao.value zeroinitializer, ptr %t1120
  %t1121 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1120)
  %t1122 = icmp eq i32 %t1121, 0
  br i1 %t1122, label %abi.ok541, label %abi.status.fail542
abi.status.fail542:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok541:
  %t1123 = load %xiao.value, ptr %t1120
  %t1124 = call %xiao.value @xiao_runtime_value_int(i64 42)
  %t1125 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes43, i64 0, i64 0
  %t1126 = insertvalue %xiao.bytes zeroinitializer, ptr %t1125, 0
  %t1127 = insertvalue %xiao.bytes %t1126, i64 3, 1
  store %xiao.value %t1123, ptr %t1128
  store %xiao.value %t1124, ptr %t1129
  store %xiao.value zeroinitializer, ptr %t1130
  %t1131 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1127, ptr %t1128, ptr %t1129, ptr %t1130)
  %t1132 = icmp eq i32 %t1131, 0
  br i1 %t1132, label %abi.ok546, label %abi.status.fail547
abi.status.fail547:
  call i32 @xiao_runtime_error_attach_span(i64 1836, i64 1847)
  br label %dynamic.binary.fail544
abi.ok546:
  %t1133 = load %xiao.value, ptr %t1130
  store %xiao.value %t1123, ptr %t1134
  call void @xiao_runtime_value_release_strong(ptr %t1134)
  store %xiao.value %t1124, ptr %t1135
  call void @xiao_runtime_value_release_strong(ptr %t1135)
  br label %dynamic.binary.continue545
dynamic.binary.fail544:
  store %xiao.value %t1124, ptr %t1136
  call void @xiao_runtime_value_release_strong(ptr %t1136)
  br label %dynamic.binary.left.fail543
dynamic.binary.left.fail543:
  store %xiao.value %t1123, ptr %t1137
  call void @xiao_runtime_value_release_strong(ptr %t1137)
  br label %xiao.fn.error
dynamic.binary.continue545:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1133, ptr %slot0
  br label %dynamic.if.merge540
dynamic.if.next539:
  br label %dynamic.if.merge540
dynamic.if.merge540:
  store %xiao.value zeroinitializer, ptr %t1138
  %t1139 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1138)
  %t1140 = icmp eq i32 %t1139, 0
  br i1 %t1140, label %abi.ok548, label %abi.status.fail549
abi.status.fail549:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok548:
  %t1141 = load %xiao.value, ptr %t1138
  %t1142 = extractvalue %xiao.value %t1141, 0
  %t1143 = icmp eq i32 %t1142, 1
  br i1 %t1143, label %dynamic.bool.ok550, label %xiao.fn.error
dynamic.bool.ok550:
  %t1144 = extractvalue %xiao.value %t1141, 1
  %t1145 = trunc i64 %t1144 to i1
  store %xiao.value %t1141, ptr %t1146
  call void @xiao_runtime_value_release_strong(ptr %t1146)
  br i1 %t1145, label %dynamic.if.then551, label %dynamic.if.next552
dynamic.if.then551:
  store %xiao.value zeroinitializer, ptr %t1147
  %t1148 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1147)
  %t1149 = icmp eq i32 %t1148, 0
  br i1 %t1149, label %abi.ok554, label %abi.status.fail555
abi.status.fail555:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok554:
  %t1150 = load %xiao.value, ptr %t1147
  %t1151 = call %xiao.value @xiao_runtime_value_int(i64 43)
  %t1152 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes44, i64 0, i64 0
  %t1153 = insertvalue %xiao.bytes zeroinitializer, ptr %t1152, 0
  %t1154 = insertvalue %xiao.bytes %t1153, i64 3, 1
  store %xiao.value %t1150, ptr %t1155
  store %xiao.value %t1151, ptr %t1156
  store %xiao.value zeroinitializer, ptr %t1157
  %t1158 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1154, ptr %t1155, ptr %t1156, ptr %t1157)
  %t1159 = icmp eq i32 %t1158, 0
  br i1 %t1159, label %abi.ok559, label %abi.status.fail560
abi.status.fail560:
  call i32 @xiao_runtime_error_attach_span(i64 1879, i64 1890)
  br label %dynamic.binary.fail557
abi.ok559:
  %t1160 = load %xiao.value, ptr %t1157
  store %xiao.value %t1150, ptr %t1161
  call void @xiao_runtime_value_release_strong(ptr %t1161)
  store %xiao.value %t1151, ptr %t1162
  call void @xiao_runtime_value_release_strong(ptr %t1162)
  br label %dynamic.binary.continue558
dynamic.binary.fail557:
  store %xiao.value %t1151, ptr %t1163
  call void @xiao_runtime_value_release_strong(ptr %t1163)
  br label %dynamic.binary.left.fail556
dynamic.binary.left.fail556:
  store %xiao.value %t1150, ptr %t1164
  call void @xiao_runtime_value_release_strong(ptr %t1164)
  br label %xiao.fn.error
dynamic.binary.continue558:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1160, ptr %slot0
  br label %dynamic.if.merge553
dynamic.if.next552:
  br label %dynamic.if.merge553
dynamic.if.merge553:
  store %xiao.value zeroinitializer, ptr %t1165
  %t1166 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1165)
  %t1167 = icmp eq i32 %t1166, 0
  br i1 %t1167, label %abi.ok561, label %abi.status.fail562
abi.status.fail562:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok561:
  %t1168 = load %xiao.value, ptr %t1165
  %t1169 = extractvalue %xiao.value %t1168, 0
  %t1170 = icmp eq i32 %t1169, 1
  br i1 %t1170, label %dynamic.bool.ok563, label %xiao.fn.error
dynamic.bool.ok563:
  %t1171 = extractvalue %xiao.value %t1168, 1
  %t1172 = trunc i64 %t1171 to i1
  store %xiao.value %t1168, ptr %t1173
  call void @xiao_runtime_value_release_strong(ptr %t1173)
  br i1 %t1172, label %dynamic.if.then564, label %dynamic.if.next565
dynamic.if.then564:
  store %xiao.value zeroinitializer, ptr %t1174
  %t1175 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1174)
  %t1176 = icmp eq i32 %t1175, 0
  br i1 %t1176, label %abi.ok567, label %abi.status.fail568
abi.status.fail568:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok567:
  %t1177 = load %xiao.value, ptr %t1174
  %t1178 = call %xiao.value @xiao_runtime_value_int(i64 44)
  %t1179 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes45, i64 0, i64 0
  %t1180 = insertvalue %xiao.bytes zeroinitializer, ptr %t1179, 0
  %t1181 = insertvalue %xiao.bytes %t1180, i64 3, 1
  store %xiao.value %t1177, ptr %t1182
  store %xiao.value %t1178, ptr %t1183
  store %xiao.value zeroinitializer, ptr %t1184
  %t1185 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1181, ptr %t1182, ptr %t1183, ptr %t1184)
  %t1186 = icmp eq i32 %t1185, 0
  br i1 %t1186, label %abi.ok572, label %abi.status.fail573
abi.status.fail573:
  call i32 @xiao_runtime_error_attach_span(i64 1922, i64 1933)
  br label %dynamic.binary.fail570
abi.ok572:
  %t1187 = load %xiao.value, ptr %t1184
  store %xiao.value %t1177, ptr %t1188
  call void @xiao_runtime_value_release_strong(ptr %t1188)
  store %xiao.value %t1178, ptr %t1189
  call void @xiao_runtime_value_release_strong(ptr %t1189)
  br label %dynamic.binary.continue571
dynamic.binary.fail570:
  store %xiao.value %t1178, ptr %t1190
  call void @xiao_runtime_value_release_strong(ptr %t1190)
  br label %dynamic.binary.left.fail569
dynamic.binary.left.fail569:
  store %xiao.value %t1177, ptr %t1191
  call void @xiao_runtime_value_release_strong(ptr %t1191)
  br label %xiao.fn.error
dynamic.binary.continue571:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1187, ptr %slot0
  br label %dynamic.if.merge566
dynamic.if.next565:
  br label %dynamic.if.merge566
dynamic.if.merge566:
  store %xiao.value zeroinitializer, ptr %t1192
  %t1193 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1192)
  %t1194 = icmp eq i32 %t1193, 0
  br i1 %t1194, label %abi.ok574, label %abi.status.fail575
abi.status.fail575:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok574:
  %t1195 = load %xiao.value, ptr %t1192
  %t1196 = extractvalue %xiao.value %t1195, 0
  %t1197 = icmp eq i32 %t1196, 1
  br i1 %t1197, label %dynamic.bool.ok576, label %xiao.fn.error
dynamic.bool.ok576:
  %t1198 = extractvalue %xiao.value %t1195, 1
  %t1199 = trunc i64 %t1198 to i1
  store %xiao.value %t1195, ptr %t1200
  call void @xiao_runtime_value_release_strong(ptr %t1200)
  br i1 %t1199, label %dynamic.if.then577, label %dynamic.if.next578
dynamic.if.then577:
  store %xiao.value zeroinitializer, ptr %t1201
  %t1202 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1201)
  %t1203 = icmp eq i32 %t1202, 0
  br i1 %t1203, label %abi.ok580, label %abi.status.fail581
abi.status.fail581:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok580:
  %t1204 = load %xiao.value, ptr %t1201
  %t1205 = call %xiao.value @xiao_runtime_value_int(i64 45)
  %t1206 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes46, i64 0, i64 0
  %t1207 = insertvalue %xiao.bytes zeroinitializer, ptr %t1206, 0
  %t1208 = insertvalue %xiao.bytes %t1207, i64 3, 1
  store %xiao.value %t1204, ptr %t1209
  store %xiao.value %t1205, ptr %t1210
  store %xiao.value zeroinitializer, ptr %t1211
  %t1212 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1208, ptr %t1209, ptr %t1210, ptr %t1211)
  %t1213 = icmp eq i32 %t1212, 0
  br i1 %t1213, label %abi.ok585, label %abi.status.fail586
abi.status.fail586:
  call i32 @xiao_runtime_error_attach_span(i64 1965, i64 1976)
  br label %dynamic.binary.fail583
abi.ok585:
  %t1214 = load %xiao.value, ptr %t1211
  store %xiao.value %t1204, ptr %t1215
  call void @xiao_runtime_value_release_strong(ptr %t1215)
  store %xiao.value %t1205, ptr %t1216
  call void @xiao_runtime_value_release_strong(ptr %t1216)
  br label %dynamic.binary.continue584
dynamic.binary.fail583:
  store %xiao.value %t1205, ptr %t1217
  call void @xiao_runtime_value_release_strong(ptr %t1217)
  br label %dynamic.binary.left.fail582
dynamic.binary.left.fail582:
  store %xiao.value %t1204, ptr %t1218
  call void @xiao_runtime_value_release_strong(ptr %t1218)
  br label %xiao.fn.error
dynamic.binary.continue584:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1214, ptr %slot0
  br label %dynamic.if.merge579
dynamic.if.next578:
  br label %dynamic.if.merge579
dynamic.if.merge579:
  store %xiao.value zeroinitializer, ptr %t1219
  %t1220 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1219)
  %t1221 = icmp eq i32 %t1220, 0
  br i1 %t1221, label %abi.ok587, label %abi.status.fail588
abi.status.fail588:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok587:
  %t1222 = load %xiao.value, ptr %t1219
  %t1223 = extractvalue %xiao.value %t1222, 0
  %t1224 = icmp eq i32 %t1223, 1
  br i1 %t1224, label %dynamic.bool.ok589, label %xiao.fn.error
dynamic.bool.ok589:
  %t1225 = extractvalue %xiao.value %t1222, 1
  %t1226 = trunc i64 %t1225 to i1
  store %xiao.value %t1222, ptr %t1227
  call void @xiao_runtime_value_release_strong(ptr %t1227)
  br i1 %t1226, label %dynamic.if.then590, label %dynamic.if.next591
dynamic.if.then590:
  store %xiao.value zeroinitializer, ptr %t1228
  %t1229 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1228)
  %t1230 = icmp eq i32 %t1229, 0
  br i1 %t1230, label %abi.ok593, label %abi.status.fail594
abi.status.fail594:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok593:
  %t1231 = load %xiao.value, ptr %t1228
  %t1232 = call %xiao.value @xiao_runtime_value_int(i64 46)
  %t1233 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes47, i64 0, i64 0
  %t1234 = insertvalue %xiao.bytes zeroinitializer, ptr %t1233, 0
  %t1235 = insertvalue %xiao.bytes %t1234, i64 3, 1
  store %xiao.value %t1231, ptr %t1236
  store %xiao.value %t1232, ptr %t1237
  store %xiao.value zeroinitializer, ptr %t1238
  %t1239 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1235, ptr %t1236, ptr %t1237, ptr %t1238)
  %t1240 = icmp eq i32 %t1239, 0
  br i1 %t1240, label %abi.ok598, label %abi.status.fail599
abi.status.fail599:
  call i32 @xiao_runtime_error_attach_span(i64 2008, i64 2019)
  br label %dynamic.binary.fail596
abi.ok598:
  %t1241 = load %xiao.value, ptr %t1238
  store %xiao.value %t1231, ptr %t1242
  call void @xiao_runtime_value_release_strong(ptr %t1242)
  store %xiao.value %t1232, ptr %t1243
  call void @xiao_runtime_value_release_strong(ptr %t1243)
  br label %dynamic.binary.continue597
dynamic.binary.fail596:
  store %xiao.value %t1232, ptr %t1244
  call void @xiao_runtime_value_release_strong(ptr %t1244)
  br label %dynamic.binary.left.fail595
dynamic.binary.left.fail595:
  store %xiao.value %t1231, ptr %t1245
  call void @xiao_runtime_value_release_strong(ptr %t1245)
  br label %xiao.fn.error
dynamic.binary.continue597:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1241, ptr %slot0
  br label %dynamic.if.merge592
dynamic.if.next591:
  br label %dynamic.if.merge592
dynamic.if.merge592:
  store %xiao.value zeroinitializer, ptr %t1246
  %t1247 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1246)
  %t1248 = icmp eq i32 %t1247, 0
  br i1 %t1248, label %abi.ok600, label %abi.status.fail601
abi.status.fail601:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok600:
  %t1249 = load %xiao.value, ptr %t1246
  %t1250 = extractvalue %xiao.value %t1249, 0
  %t1251 = icmp eq i32 %t1250, 1
  br i1 %t1251, label %dynamic.bool.ok602, label %xiao.fn.error
dynamic.bool.ok602:
  %t1252 = extractvalue %xiao.value %t1249, 1
  %t1253 = trunc i64 %t1252 to i1
  store %xiao.value %t1249, ptr %t1254
  call void @xiao_runtime_value_release_strong(ptr %t1254)
  br i1 %t1253, label %dynamic.if.then603, label %dynamic.if.next604
dynamic.if.then603:
  store %xiao.value zeroinitializer, ptr %t1255
  %t1256 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1255)
  %t1257 = icmp eq i32 %t1256, 0
  br i1 %t1257, label %abi.ok606, label %abi.status.fail607
abi.status.fail607:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok606:
  %t1258 = load %xiao.value, ptr %t1255
  %t1259 = call %xiao.value @xiao_runtime_value_int(i64 47)
  %t1260 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes48, i64 0, i64 0
  %t1261 = insertvalue %xiao.bytes zeroinitializer, ptr %t1260, 0
  %t1262 = insertvalue %xiao.bytes %t1261, i64 3, 1
  store %xiao.value %t1258, ptr %t1263
  store %xiao.value %t1259, ptr %t1264
  store %xiao.value zeroinitializer, ptr %t1265
  %t1266 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1262, ptr %t1263, ptr %t1264, ptr %t1265)
  %t1267 = icmp eq i32 %t1266, 0
  br i1 %t1267, label %abi.ok611, label %abi.status.fail612
abi.status.fail612:
  call i32 @xiao_runtime_error_attach_span(i64 2051, i64 2062)
  br label %dynamic.binary.fail609
abi.ok611:
  %t1268 = load %xiao.value, ptr %t1265
  store %xiao.value %t1258, ptr %t1269
  call void @xiao_runtime_value_release_strong(ptr %t1269)
  store %xiao.value %t1259, ptr %t1270
  call void @xiao_runtime_value_release_strong(ptr %t1270)
  br label %dynamic.binary.continue610
dynamic.binary.fail609:
  store %xiao.value %t1259, ptr %t1271
  call void @xiao_runtime_value_release_strong(ptr %t1271)
  br label %dynamic.binary.left.fail608
dynamic.binary.left.fail608:
  store %xiao.value %t1258, ptr %t1272
  call void @xiao_runtime_value_release_strong(ptr %t1272)
  br label %xiao.fn.error
dynamic.binary.continue610:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1268, ptr %slot0
  br label %dynamic.if.merge605
dynamic.if.next604:
  br label %dynamic.if.merge605
dynamic.if.merge605:
  store %xiao.value zeroinitializer, ptr %t1273
  %t1274 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1273)
  %t1275 = icmp eq i32 %t1274, 0
  br i1 %t1275, label %abi.ok613, label %abi.status.fail614
abi.status.fail614:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok613:
  %t1276 = load %xiao.value, ptr %t1273
  %t1277 = extractvalue %xiao.value %t1276, 0
  %t1278 = icmp eq i32 %t1277, 1
  br i1 %t1278, label %dynamic.bool.ok615, label %xiao.fn.error
dynamic.bool.ok615:
  %t1279 = extractvalue %xiao.value %t1276, 1
  %t1280 = trunc i64 %t1279 to i1
  store %xiao.value %t1276, ptr %t1281
  call void @xiao_runtime_value_release_strong(ptr %t1281)
  br i1 %t1280, label %dynamic.if.then616, label %dynamic.if.next617
dynamic.if.then616:
  store %xiao.value zeroinitializer, ptr %t1282
  %t1283 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1282)
  %t1284 = icmp eq i32 %t1283, 0
  br i1 %t1284, label %abi.ok619, label %abi.status.fail620
abi.status.fail620:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok619:
  %t1285 = load %xiao.value, ptr %t1282
  %t1286 = call %xiao.value @xiao_runtime_value_int(i64 48)
  %t1287 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes49, i64 0, i64 0
  %t1288 = insertvalue %xiao.bytes zeroinitializer, ptr %t1287, 0
  %t1289 = insertvalue %xiao.bytes %t1288, i64 3, 1
  store %xiao.value %t1285, ptr %t1290
  store %xiao.value %t1286, ptr %t1291
  store %xiao.value zeroinitializer, ptr %t1292
  %t1293 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1289, ptr %t1290, ptr %t1291, ptr %t1292)
  %t1294 = icmp eq i32 %t1293, 0
  br i1 %t1294, label %abi.ok624, label %abi.status.fail625
abi.status.fail625:
  call i32 @xiao_runtime_error_attach_span(i64 2094, i64 2105)
  br label %dynamic.binary.fail622
abi.ok624:
  %t1295 = load %xiao.value, ptr %t1292
  store %xiao.value %t1285, ptr %t1296
  call void @xiao_runtime_value_release_strong(ptr %t1296)
  store %xiao.value %t1286, ptr %t1297
  call void @xiao_runtime_value_release_strong(ptr %t1297)
  br label %dynamic.binary.continue623
dynamic.binary.fail622:
  store %xiao.value %t1286, ptr %t1298
  call void @xiao_runtime_value_release_strong(ptr %t1298)
  br label %dynamic.binary.left.fail621
dynamic.binary.left.fail621:
  store %xiao.value %t1285, ptr %t1299
  call void @xiao_runtime_value_release_strong(ptr %t1299)
  br label %xiao.fn.error
dynamic.binary.continue623:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1295, ptr %slot0
  br label %dynamic.if.merge618
dynamic.if.next617:
  br label %dynamic.if.merge618
dynamic.if.merge618:
  store %xiao.value zeroinitializer, ptr %t1300
  %t1301 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1300)
  %t1302 = icmp eq i32 %t1301, 0
  br i1 %t1302, label %abi.ok626, label %abi.status.fail627
abi.status.fail627:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok626:
  %t1303 = load %xiao.value, ptr %t1300
  %t1304 = extractvalue %xiao.value %t1303, 0
  %t1305 = icmp eq i32 %t1304, 1
  br i1 %t1305, label %dynamic.bool.ok628, label %xiao.fn.error
dynamic.bool.ok628:
  %t1306 = extractvalue %xiao.value %t1303, 1
  %t1307 = trunc i64 %t1306 to i1
  store %xiao.value %t1303, ptr %t1308
  call void @xiao_runtime_value_release_strong(ptr %t1308)
  br i1 %t1307, label %dynamic.if.then629, label %dynamic.if.next630
dynamic.if.then629:
  store %xiao.value zeroinitializer, ptr %t1309
  %t1310 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1309)
  %t1311 = icmp eq i32 %t1310, 0
  br i1 %t1311, label %abi.ok632, label %abi.status.fail633
abi.status.fail633:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok632:
  %t1312 = load %xiao.value, ptr %t1309
  %t1313 = call %xiao.value @xiao_runtime_value_int(i64 49)
  %t1314 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes50, i64 0, i64 0
  %t1315 = insertvalue %xiao.bytes zeroinitializer, ptr %t1314, 0
  %t1316 = insertvalue %xiao.bytes %t1315, i64 3, 1
  store %xiao.value %t1312, ptr %t1317
  store %xiao.value %t1313, ptr %t1318
  store %xiao.value zeroinitializer, ptr %t1319
  %t1320 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1316, ptr %t1317, ptr %t1318, ptr %t1319)
  %t1321 = icmp eq i32 %t1320, 0
  br i1 %t1321, label %abi.ok637, label %abi.status.fail638
abi.status.fail638:
  call i32 @xiao_runtime_error_attach_span(i64 2137, i64 2148)
  br label %dynamic.binary.fail635
abi.ok637:
  %t1322 = load %xiao.value, ptr %t1319
  store %xiao.value %t1312, ptr %t1323
  call void @xiao_runtime_value_release_strong(ptr %t1323)
  store %xiao.value %t1313, ptr %t1324
  call void @xiao_runtime_value_release_strong(ptr %t1324)
  br label %dynamic.binary.continue636
dynamic.binary.fail635:
  store %xiao.value %t1313, ptr %t1325
  call void @xiao_runtime_value_release_strong(ptr %t1325)
  br label %dynamic.binary.left.fail634
dynamic.binary.left.fail634:
  store %xiao.value %t1312, ptr %t1326
  call void @xiao_runtime_value_release_strong(ptr %t1326)
  br label %xiao.fn.error
dynamic.binary.continue636:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1322, ptr %slot0
  br label %dynamic.if.merge631
dynamic.if.next630:
  br label %dynamic.if.merge631
dynamic.if.merge631:
  store %xiao.value zeroinitializer, ptr %t1327
  %t1328 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1327)
  %t1329 = icmp eq i32 %t1328, 0
  br i1 %t1329, label %abi.ok639, label %abi.status.fail640
abi.status.fail640:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok639:
  %t1330 = load %xiao.value, ptr %t1327
  %t1331 = extractvalue %xiao.value %t1330, 0
  %t1332 = icmp eq i32 %t1331, 1
  br i1 %t1332, label %dynamic.bool.ok641, label %xiao.fn.error
dynamic.bool.ok641:
  %t1333 = extractvalue %xiao.value %t1330, 1
  %t1334 = trunc i64 %t1333 to i1
  store %xiao.value %t1330, ptr %t1335
  call void @xiao_runtime_value_release_strong(ptr %t1335)
  br i1 %t1334, label %dynamic.if.then642, label %dynamic.if.next643
dynamic.if.then642:
  store %xiao.value zeroinitializer, ptr %t1336
  %t1337 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1336)
  %t1338 = icmp eq i32 %t1337, 0
  br i1 %t1338, label %abi.ok645, label %abi.status.fail646
abi.status.fail646:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok645:
  %t1339 = load %xiao.value, ptr %t1336
  %t1340 = call %xiao.value @xiao_runtime_value_int(i64 50)
  %t1341 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes51, i64 0, i64 0
  %t1342 = insertvalue %xiao.bytes zeroinitializer, ptr %t1341, 0
  %t1343 = insertvalue %xiao.bytes %t1342, i64 3, 1
  store %xiao.value %t1339, ptr %t1344
  store %xiao.value %t1340, ptr %t1345
  store %xiao.value zeroinitializer, ptr %t1346
  %t1347 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1343, ptr %t1344, ptr %t1345, ptr %t1346)
  %t1348 = icmp eq i32 %t1347, 0
  br i1 %t1348, label %abi.ok650, label %abi.status.fail651
abi.status.fail651:
  call i32 @xiao_runtime_error_attach_span(i64 2180, i64 2191)
  br label %dynamic.binary.fail648
abi.ok650:
  %t1349 = load %xiao.value, ptr %t1346
  store %xiao.value %t1339, ptr %t1350
  call void @xiao_runtime_value_release_strong(ptr %t1350)
  store %xiao.value %t1340, ptr %t1351
  call void @xiao_runtime_value_release_strong(ptr %t1351)
  br label %dynamic.binary.continue649
dynamic.binary.fail648:
  store %xiao.value %t1340, ptr %t1352
  call void @xiao_runtime_value_release_strong(ptr %t1352)
  br label %dynamic.binary.left.fail647
dynamic.binary.left.fail647:
  store %xiao.value %t1339, ptr %t1353
  call void @xiao_runtime_value_release_strong(ptr %t1353)
  br label %xiao.fn.error
dynamic.binary.continue649:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1349, ptr %slot0
  br label %dynamic.if.merge644
dynamic.if.next643:
  br label %dynamic.if.merge644
dynamic.if.merge644:
  store %xiao.value zeroinitializer, ptr %t1354
  %t1355 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1354)
  %t1356 = icmp eq i32 %t1355, 0
  br i1 %t1356, label %abi.ok652, label %abi.status.fail653
abi.status.fail653:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok652:
  %t1357 = load %xiao.value, ptr %t1354
  %t1358 = extractvalue %xiao.value %t1357, 0
  %t1359 = icmp eq i32 %t1358, 1
  br i1 %t1359, label %dynamic.bool.ok654, label %xiao.fn.error
dynamic.bool.ok654:
  %t1360 = extractvalue %xiao.value %t1357, 1
  %t1361 = trunc i64 %t1360 to i1
  store %xiao.value %t1357, ptr %t1362
  call void @xiao_runtime_value_release_strong(ptr %t1362)
  br i1 %t1361, label %dynamic.if.then655, label %dynamic.if.next656
dynamic.if.then655:
  store %xiao.value zeroinitializer, ptr %t1363
  %t1364 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1363)
  %t1365 = icmp eq i32 %t1364, 0
  br i1 %t1365, label %abi.ok658, label %abi.status.fail659
abi.status.fail659:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok658:
  %t1366 = load %xiao.value, ptr %t1363
  %t1367 = call %xiao.value @xiao_runtime_value_int(i64 51)
  %t1368 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes52, i64 0, i64 0
  %t1369 = insertvalue %xiao.bytes zeroinitializer, ptr %t1368, 0
  %t1370 = insertvalue %xiao.bytes %t1369, i64 3, 1
  store %xiao.value %t1366, ptr %t1371
  store %xiao.value %t1367, ptr %t1372
  store %xiao.value zeroinitializer, ptr %t1373
  %t1374 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1370, ptr %t1371, ptr %t1372, ptr %t1373)
  %t1375 = icmp eq i32 %t1374, 0
  br i1 %t1375, label %abi.ok663, label %abi.status.fail664
abi.status.fail664:
  call i32 @xiao_runtime_error_attach_span(i64 2223, i64 2234)
  br label %dynamic.binary.fail661
abi.ok663:
  %t1376 = load %xiao.value, ptr %t1373
  store %xiao.value %t1366, ptr %t1377
  call void @xiao_runtime_value_release_strong(ptr %t1377)
  store %xiao.value %t1367, ptr %t1378
  call void @xiao_runtime_value_release_strong(ptr %t1378)
  br label %dynamic.binary.continue662
dynamic.binary.fail661:
  store %xiao.value %t1367, ptr %t1379
  call void @xiao_runtime_value_release_strong(ptr %t1379)
  br label %dynamic.binary.left.fail660
dynamic.binary.left.fail660:
  store %xiao.value %t1366, ptr %t1380
  call void @xiao_runtime_value_release_strong(ptr %t1380)
  br label %xiao.fn.error
dynamic.binary.continue662:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1376, ptr %slot0
  br label %dynamic.if.merge657
dynamic.if.next656:
  br label %dynamic.if.merge657
dynamic.if.merge657:
  store %xiao.value zeroinitializer, ptr %t1381
  %t1382 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1381)
  %t1383 = icmp eq i32 %t1382, 0
  br i1 %t1383, label %abi.ok665, label %abi.status.fail666
abi.status.fail666:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok665:
  %t1384 = load %xiao.value, ptr %t1381
  %t1385 = extractvalue %xiao.value %t1384, 0
  %t1386 = icmp eq i32 %t1385, 1
  br i1 %t1386, label %dynamic.bool.ok667, label %xiao.fn.error
dynamic.bool.ok667:
  %t1387 = extractvalue %xiao.value %t1384, 1
  %t1388 = trunc i64 %t1387 to i1
  store %xiao.value %t1384, ptr %t1389
  call void @xiao_runtime_value_release_strong(ptr %t1389)
  br i1 %t1388, label %dynamic.if.then668, label %dynamic.if.next669
dynamic.if.then668:
  store %xiao.value zeroinitializer, ptr %t1390
  %t1391 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1390)
  %t1392 = icmp eq i32 %t1391, 0
  br i1 %t1392, label %abi.ok671, label %abi.status.fail672
abi.status.fail672:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok671:
  %t1393 = load %xiao.value, ptr %t1390
  %t1394 = call %xiao.value @xiao_runtime_value_int(i64 52)
  %t1395 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes53, i64 0, i64 0
  %t1396 = insertvalue %xiao.bytes zeroinitializer, ptr %t1395, 0
  %t1397 = insertvalue %xiao.bytes %t1396, i64 3, 1
  store %xiao.value %t1393, ptr %t1398
  store %xiao.value %t1394, ptr %t1399
  store %xiao.value zeroinitializer, ptr %t1400
  %t1401 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1397, ptr %t1398, ptr %t1399, ptr %t1400)
  %t1402 = icmp eq i32 %t1401, 0
  br i1 %t1402, label %abi.ok676, label %abi.status.fail677
abi.status.fail677:
  call i32 @xiao_runtime_error_attach_span(i64 2266, i64 2277)
  br label %dynamic.binary.fail674
abi.ok676:
  %t1403 = load %xiao.value, ptr %t1400
  store %xiao.value %t1393, ptr %t1404
  call void @xiao_runtime_value_release_strong(ptr %t1404)
  store %xiao.value %t1394, ptr %t1405
  call void @xiao_runtime_value_release_strong(ptr %t1405)
  br label %dynamic.binary.continue675
dynamic.binary.fail674:
  store %xiao.value %t1394, ptr %t1406
  call void @xiao_runtime_value_release_strong(ptr %t1406)
  br label %dynamic.binary.left.fail673
dynamic.binary.left.fail673:
  store %xiao.value %t1393, ptr %t1407
  call void @xiao_runtime_value_release_strong(ptr %t1407)
  br label %xiao.fn.error
dynamic.binary.continue675:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1403, ptr %slot0
  br label %dynamic.if.merge670
dynamic.if.next669:
  br label %dynamic.if.merge670
dynamic.if.merge670:
  store %xiao.value zeroinitializer, ptr %t1408
  %t1409 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1408)
  %t1410 = icmp eq i32 %t1409, 0
  br i1 %t1410, label %abi.ok678, label %abi.status.fail679
abi.status.fail679:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok678:
  %t1411 = load %xiao.value, ptr %t1408
  %t1412 = extractvalue %xiao.value %t1411, 0
  %t1413 = icmp eq i32 %t1412, 1
  br i1 %t1413, label %dynamic.bool.ok680, label %xiao.fn.error
dynamic.bool.ok680:
  %t1414 = extractvalue %xiao.value %t1411, 1
  %t1415 = trunc i64 %t1414 to i1
  store %xiao.value %t1411, ptr %t1416
  call void @xiao_runtime_value_release_strong(ptr %t1416)
  br i1 %t1415, label %dynamic.if.then681, label %dynamic.if.next682
dynamic.if.then681:
  store %xiao.value zeroinitializer, ptr %t1417
  %t1418 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1417)
  %t1419 = icmp eq i32 %t1418, 0
  br i1 %t1419, label %abi.ok684, label %abi.status.fail685
abi.status.fail685:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok684:
  %t1420 = load %xiao.value, ptr %t1417
  %t1421 = call %xiao.value @xiao_runtime_value_int(i64 53)
  %t1422 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes54, i64 0, i64 0
  %t1423 = insertvalue %xiao.bytes zeroinitializer, ptr %t1422, 0
  %t1424 = insertvalue %xiao.bytes %t1423, i64 3, 1
  store %xiao.value %t1420, ptr %t1425
  store %xiao.value %t1421, ptr %t1426
  store %xiao.value zeroinitializer, ptr %t1427
  %t1428 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1424, ptr %t1425, ptr %t1426, ptr %t1427)
  %t1429 = icmp eq i32 %t1428, 0
  br i1 %t1429, label %abi.ok689, label %abi.status.fail690
abi.status.fail690:
  call i32 @xiao_runtime_error_attach_span(i64 2309, i64 2320)
  br label %dynamic.binary.fail687
abi.ok689:
  %t1430 = load %xiao.value, ptr %t1427
  store %xiao.value %t1420, ptr %t1431
  call void @xiao_runtime_value_release_strong(ptr %t1431)
  store %xiao.value %t1421, ptr %t1432
  call void @xiao_runtime_value_release_strong(ptr %t1432)
  br label %dynamic.binary.continue688
dynamic.binary.fail687:
  store %xiao.value %t1421, ptr %t1433
  call void @xiao_runtime_value_release_strong(ptr %t1433)
  br label %dynamic.binary.left.fail686
dynamic.binary.left.fail686:
  store %xiao.value %t1420, ptr %t1434
  call void @xiao_runtime_value_release_strong(ptr %t1434)
  br label %xiao.fn.error
dynamic.binary.continue688:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1430, ptr %slot0
  br label %dynamic.if.merge683
dynamic.if.next682:
  br label %dynamic.if.merge683
dynamic.if.merge683:
  store %xiao.value zeroinitializer, ptr %t1435
  %t1436 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1435)
  %t1437 = icmp eq i32 %t1436, 0
  br i1 %t1437, label %abi.ok691, label %abi.status.fail692
abi.status.fail692:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok691:
  %t1438 = load %xiao.value, ptr %t1435
  %t1439 = extractvalue %xiao.value %t1438, 0
  %t1440 = icmp eq i32 %t1439, 1
  br i1 %t1440, label %dynamic.bool.ok693, label %xiao.fn.error
dynamic.bool.ok693:
  %t1441 = extractvalue %xiao.value %t1438, 1
  %t1442 = trunc i64 %t1441 to i1
  store %xiao.value %t1438, ptr %t1443
  call void @xiao_runtime_value_release_strong(ptr %t1443)
  br i1 %t1442, label %dynamic.if.then694, label %dynamic.if.next695
dynamic.if.then694:
  store %xiao.value zeroinitializer, ptr %t1444
  %t1445 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1444)
  %t1446 = icmp eq i32 %t1445, 0
  br i1 %t1446, label %abi.ok697, label %abi.status.fail698
abi.status.fail698:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok697:
  %t1447 = load %xiao.value, ptr %t1444
  %t1448 = call %xiao.value @xiao_runtime_value_int(i64 54)
  %t1449 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes55, i64 0, i64 0
  %t1450 = insertvalue %xiao.bytes zeroinitializer, ptr %t1449, 0
  %t1451 = insertvalue %xiao.bytes %t1450, i64 3, 1
  store %xiao.value %t1447, ptr %t1452
  store %xiao.value %t1448, ptr %t1453
  store %xiao.value zeroinitializer, ptr %t1454
  %t1455 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1451, ptr %t1452, ptr %t1453, ptr %t1454)
  %t1456 = icmp eq i32 %t1455, 0
  br i1 %t1456, label %abi.ok702, label %abi.status.fail703
abi.status.fail703:
  call i32 @xiao_runtime_error_attach_span(i64 2352, i64 2363)
  br label %dynamic.binary.fail700
abi.ok702:
  %t1457 = load %xiao.value, ptr %t1454
  store %xiao.value %t1447, ptr %t1458
  call void @xiao_runtime_value_release_strong(ptr %t1458)
  store %xiao.value %t1448, ptr %t1459
  call void @xiao_runtime_value_release_strong(ptr %t1459)
  br label %dynamic.binary.continue701
dynamic.binary.fail700:
  store %xiao.value %t1448, ptr %t1460
  call void @xiao_runtime_value_release_strong(ptr %t1460)
  br label %dynamic.binary.left.fail699
dynamic.binary.left.fail699:
  store %xiao.value %t1447, ptr %t1461
  call void @xiao_runtime_value_release_strong(ptr %t1461)
  br label %xiao.fn.error
dynamic.binary.continue701:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1457, ptr %slot0
  br label %dynamic.if.merge696
dynamic.if.next695:
  br label %dynamic.if.merge696
dynamic.if.merge696:
  store %xiao.value zeroinitializer, ptr %t1462
  %t1463 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1462)
  %t1464 = icmp eq i32 %t1463, 0
  br i1 %t1464, label %abi.ok704, label %abi.status.fail705
abi.status.fail705:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok704:
  %t1465 = load %xiao.value, ptr %t1462
  %t1466 = extractvalue %xiao.value %t1465, 0
  %t1467 = icmp eq i32 %t1466, 1
  br i1 %t1467, label %dynamic.bool.ok706, label %xiao.fn.error
dynamic.bool.ok706:
  %t1468 = extractvalue %xiao.value %t1465, 1
  %t1469 = trunc i64 %t1468 to i1
  store %xiao.value %t1465, ptr %t1470
  call void @xiao_runtime_value_release_strong(ptr %t1470)
  br i1 %t1469, label %dynamic.if.then707, label %dynamic.if.next708
dynamic.if.then707:
  store %xiao.value zeroinitializer, ptr %t1471
  %t1472 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1471)
  %t1473 = icmp eq i32 %t1472, 0
  br i1 %t1473, label %abi.ok710, label %abi.status.fail711
abi.status.fail711:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok710:
  %t1474 = load %xiao.value, ptr %t1471
  %t1475 = call %xiao.value @xiao_runtime_value_int(i64 55)
  %t1476 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes56, i64 0, i64 0
  %t1477 = insertvalue %xiao.bytes zeroinitializer, ptr %t1476, 0
  %t1478 = insertvalue %xiao.bytes %t1477, i64 3, 1
  store %xiao.value %t1474, ptr %t1479
  store %xiao.value %t1475, ptr %t1480
  store %xiao.value zeroinitializer, ptr %t1481
  %t1482 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1478, ptr %t1479, ptr %t1480, ptr %t1481)
  %t1483 = icmp eq i32 %t1482, 0
  br i1 %t1483, label %abi.ok715, label %abi.status.fail716
abi.status.fail716:
  call i32 @xiao_runtime_error_attach_span(i64 2395, i64 2406)
  br label %dynamic.binary.fail713
abi.ok715:
  %t1484 = load %xiao.value, ptr %t1481
  store %xiao.value %t1474, ptr %t1485
  call void @xiao_runtime_value_release_strong(ptr %t1485)
  store %xiao.value %t1475, ptr %t1486
  call void @xiao_runtime_value_release_strong(ptr %t1486)
  br label %dynamic.binary.continue714
dynamic.binary.fail713:
  store %xiao.value %t1475, ptr %t1487
  call void @xiao_runtime_value_release_strong(ptr %t1487)
  br label %dynamic.binary.left.fail712
dynamic.binary.left.fail712:
  store %xiao.value %t1474, ptr %t1488
  call void @xiao_runtime_value_release_strong(ptr %t1488)
  br label %xiao.fn.error
dynamic.binary.continue714:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1484, ptr %slot0
  br label %dynamic.if.merge709
dynamic.if.next708:
  br label %dynamic.if.merge709
dynamic.if.merge709:
  store %xiao.value zeroinitializer, ptr %t1489
  %t1490 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1489)
  %t1491 = icmp eq i32 %t1490, 0
  br i1 %t1491, label %abi.ok717, label %abi.status.fail718
abi.status.fail718:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok717:
  %t1492 = load %xiao.value, ptr %t1489
  %t1493 = extractvalue %xiao.value %t1492, 0
  %t1494 = icmp eq i32 %t1493, 1
  br i1 %t1494, label %dynamic.bool.ok719, label %xiao.fn.error
dynamic.bool.ok719:
  %t1495 = extractvalue %xiao.value %t1492, 1
  %t1496 = trunc i64 %t1495 to i1
  store %xiao.value %t1492, ptr %t1497
  call void @xiao_runtime_value_release_strong(ptr %t1497)
  br i1 %t1496, label %dynamic.if.then720, label %dynamic.if.next721
dynamic.if.then720:
  store %xiao.value zeroinitializer, ptr %t1498
  %t1499 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1498)
  %t1500 = icmp eq i32 %t1499, 0
  br i1 %t1500, label %abi.ok723, label %abi.status.fail724
abi.status.fail724:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok723:
  %t1501 = load %xiao.value, ptr %t1498
  %t1502 = call %xiao.value @xiao_runtime_value_int(i64 56)
  %t1503 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes57, i64 0, i64 0
  %t1504 = insertvalue %xiao.bytes zeroinitializer, ptr %t1503, 0
  %t1505 = insertvalue %xiao.bytes %t1504, i64 3, 1
  store %xiao.value %t1501, ptr %t1506
  store %xiao.value %t1502, ptr %t1507
  store %xiao.value zeroinitializer, ptr %t1508
  %t1509 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1505, ptr %t1506, ptr %t1507, ptr %t1508)
  %t1510 = icmp eq i32 %t1509, 0
  br i1 %t1510, label %abi.ok728, label %abi.status.fail729
abi.status.fail729:
  call i32 @xiao_runtime_error_attach_span(i64 2438, i64 2449)
  br label %dynamic.binary.fail726
abi.ok728:
  %t1511 = load %xiao.value, ptr %t1508
  store %xiao.value %t1501, ptr %t1512
  call void @xiao_runtime_value_release_strong(ptr %t1512)
  store %xiao.value %t1502, ptr %t1513
  call void @xiao_runtime_value_release_strong(ptr %t1513)
  br label %dynamic.binary.continue727
dynamic.binary.fail726:
  store %xiao.value %t1502, ptr %t1514
  call void @xiao_runtime_value_release_strong(ptr %t1514)
  br label %dynamic.binary.left.fail725
dynamic.binary.left.fail725:
  store %xiao.value %t1501, ptr %t1515
  call void @xiao_runtime_value_release_strong(ptr %t1515)
  br label %xiao.fn.error
dynamic.binary.continue727:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1511, ptr %slot0
  br label %dynamic.if.merge722
dynamic.if.next721:
  br label %dynamic.if.merge722
dynamic.if.merge722:
  store %xiao.value zeroinitializer, ptr %t1516
  %t1517 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1516)
  %t1518 = icmp eq i32 %t1517, 0
  br i1 %t1518, label %abi.ok730, label %abi.status.fail731
abi.status.fail731:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok730:
  %t1519 = load %xiao.value, ptr %t1516
  %t1520 = extractvalue %xiao.value %t1519, 0
  %t1521 = icmp eq i32 %t1520, 1
  br i1 %t1521, label %dynamic.bool.ok732, label %xiao.fn.error
dynamic.bool.ok732:
  %t1522 = extractvalue %xiao.value %t1519, 1
  %t1523 = trunc i64 %t1522 to i1
  store %xiao.value %t1519, ptr %t1524
  call void @xiao_runtime_value_release_strong(ptr %t1524)
  br i1 %t1523, label %dynamic.if.then733, label %dynamic.if.next734
dynamic.if.then733:
  store %xiao.value zeroinitializer, ptr %t1525
  %t1526 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1525)
  %t1527 = icmp eq i32 %t1526, 0
  br i1 %t1527, label %abi.ok736, label %abi.status.fail737
abi.status.fail737:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok736:
  %t1528 = load %xiao.value, ptr %t1525
  %t1529 = call %xiao.value @xiao_runtime_value_int(i64 57)
  %t1530 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes58, i64 0, i64 0
  %t1531 = insertvalue %xiao.bytes zeroinitializer, ptr %t1530, 0
  %t1532 = insertvalue %xiao.bytes %t1531, i64 3, 1
  store %xiao.value %t1528, ptr %t1533
  store %xiao.value %t1529, ptr %t1534
  store %xiao.value zeroinitializer, ptr %t1535
  %t1536 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1532, ptr %t1533, ptr %t1534, ptr %t1535)
  %t1537 = icmp eq i32 %t1536, 0
  br i1 %t1537, label %abi.ok741, label %abi.status.fail742
abi.status.fail742:
  call i32 @xiao_runtime_error_attach_span(i64 2481, i64 2492)
  br label %dynamic.binary.fail739
abi.ok741:
  %t1538 = load %xiao.value, ptr %t1535
  store %xiao.value %t1528, ptr %t1539
  call void @xiao_runtime_value_release_strong(ptr %t1539)
  store %xiao.value %t1529, ptr %t1540
  call void @xiao_runtime_value_release_strong(ptr %t1540)
  br label %dynamic.binary.continue740
dynamic.binary.fail739:
  store %xiao.value %t1529, ptr %t1541
  call void @xiao_runtime_value_release_strong(ptr %t1541)
  br label %dynamic.binary.left.fail738
dynamic.binary.left.fail738:
  store %xiao.value %t1528, ptr %t1542
  call void @xiao_runtime_value_release_strong(ptr %t1542)
  br label %xiao.fn.error
dynamic.binary.continue740:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1538, ptr %slot0
  br label %dynamic.if.merge735
dynamic.if.next734:
  br label %dynamic.if.merge735
dynamic.if.merge735:
  store %xiao.value zeroinitializer, ptr %t1543
  %t1544 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1543)
  %t1545 = icmp eq i32 %t1544, 0
  br i1 %t1545, label %abi.ok743, label %abi.status.fail744
abi.status.fail744:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok743:
  %t1546 = load %xiao.value, ptr %t1543
  %t1547 = extractvalue %xiao.value %t1546, 0
  %t1548 = icmp eq i32 %t1547, 1
  br i1 %t1548, label %dynamic.bool.ok745, label %xiao.fn.error
dynamic.bool.ok745:
  %t1549 = extractvalue %xiao.value %t1546, 1
  %t1550 = trunc i64 %t1549 to i1
  store %xiao.value %t1546, ptr %t1551
  call void @xiao_runtime_value_release_strong(ptr %t1551)
  br i1 %t1550, label %dynamic.if.then746, label %dynamic.if.next747
dynamic.if.then746:
  store %xiao.value zeroinitializer, ptr %t1552
  %t1553 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1552)
  %t1554 = icmp eq i32 %t1553, 0
  br i1 %t1554, label %abi.ok749, label %abi.status.fail750
abi.status.fail750:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok749:
  %t1555 = load %xiao.value, ptr %t1552
  %t1556 = call %xiao.value @xiao_runtime_value_int(i64 58)
  %t1557 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes59, i64 0, i64 0
  %t1558 = insertvalue %xiao.bytes zeroinitializer, ptr %t1557, 0
  %t1559 = insertvalue %xiao.bytes %t1558, i64 3, 1
  store %xiao.value %t1555, ptr %t1560
  store %xiao.value %t1556, ptr %t1561
  store %xiao.value zeroinitializer, ptr %t1562
  %t1563 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1559, ptr %t1560, ptr %t1561, ptr %t1562)
  %t1564 = icmp eq i32 %t1563, 0
  br i1 %t1564, label %abi.ok754, label %abi.status.fail755
abi.status.fail755:
  call i32 @xiao_runtime_error_attach_span(i64 2524, i64 2535)
  br label %dynamic.binary.fail752
abi.ok754:
  %t1565 = load %xiao.value, ptr %t1562
  store %xiao.value %t1555, ptr %t1566
  call void @xiao_runtime_value_release_strong(ptr %t1566)
  store %xiao.value %t1556, ptr %t1567
  call void @xiao_runtime_value_release_strong(ptr %t1567)
  br label %dynamic.binary.continue753
dynamic.binary.fail752:
  store %xiao.value %t1556, ptr %t1568
  call void @xiao_runtime_value_release_strong(ptr %t1568)
  br label %dynamic.binary.left.fail751
dynamic.binary.left.fail751:
  store %xiao.value %t1555, ptr %t1569
  call void @xiao_runtime_value_release_strong(ptr %t1569)
  br label %xiao.fn.error
dynamic.binary.continue753:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1565, ptr %slot0
  br label %dynamic.if.merge748
dynamic.if.next747:
  br label %dynamic.if.merge748
dynamic.if.merge748:
  store %xiao.value zeroinitializer, ptr %t1570
  %t1571 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1570)
  %t1572 = icmp eq i32 %t1571, 0
  br i1 %t1572, label %abi.ok756, label %abi.status.fail757
abi.status.fail757:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok756:
  %t1573 = load %xiao.value, ptr %t1570
  %t1574 = extractvalue %xiao.value %t1573, 0
  %t1575 = icmp eq i32 %t1574, 1
  br i1 %t1575, label %dynamic.bool.ok758, label %xiao.fn.error
dynamic.bool.ok758:
  %t1576 = extractvalue %xiao.value %t1573, 1
  %t1577 = trunc i64 %t1576 to i1
  store %xiao.value %t1573, ptr %t1578
  call void @xiao_runtime_value_release_strong(ptr %t1578)
  br i1 %t1577, label %dynamic.if.then759, label %dynamic.if.next760
dynamic.if.then759:
  store %xiao.value zeroinitializer, ptr %t1579
  %t1580 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1579)
  %t1581 = icmp eq i32 %t1580, 0
  br i1 %t1581, label %abi.ok762, label %abi.status.fail763
abi.status.fail763:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok762:
  %t1582 = load %xiao.value, ptr %t1579
  %t1583 = call %xiao.value @xiao_runtime_value_int(i64 59)
  %t1584 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes60, i64 0, i64 0
  %t1585 = insertvalue %xiao.bytes zeroinitializer, ptr %t1584, 0
  %t1586 = insertvalue %xiao.bytes %t1585, i64 3, 1
  store %xiao.value %t1582, ptr %t1587
  store %xiao.value %t1583, ptr %t1588
  store %xiao.value zeroinitializer, ptr %t1589
  %t1590 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1586, ptr %t1587, ptr %t1588, ptr %t1589)
  %t1591 = icmp eq i32 %t1590, 0
  br i1 %t1591, label %abi.ok767, label %abi.status.fail768
abi.status.fail768:
  call i32 @xiao_runtime_error_attach_span(i64 2567, i64 2578)
  br label %dynamic.binary.fail765
abi.ok767:
  %t1592 = load %xiao.value, ptr %t1589
  store %xiao.value %t1582, ptr %t1593
  call void @xiao_runtime_value_release_strong(ptr %t1593)
  store %xiao.value %t1583, ptr %t1594
  call void @xiao_runtime_value_release_strong(ptr %t1594)
  br label %dynamic.binary.continue766
dynamic.binary.fail765:
  store %xiao.value %t1583, ptr %t1595
  call void @xiao_runtime_value_release_strong(ptr %t1595)
  br label %dynamic.binary.left.fail764
dynamic.binary.left.fail764:
  store %xiao.value %t1582, ptr %t1596
  call void @xiao_runtime_value_release_strong(ptr %t1596)
  br label %xiao.fn.error
dynamic.binary.continue766:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1592, ptr %slot0
  br label %dynamic.if.merge761
dynamic.if.next760:
  br label %dynamic.if.merge761
dynamic.if.merge761:
  store %xiao.value zeroinitializer, ptr %t1597
  %t1598 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1597)
  %t1599 = icmp eq i32 %t1598, 0
  br i1 %t1599, label %abi.ok769, label %abi.status.fail770
abi.status.fail770:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok769:
  %t1600 = load %xiao.value, ptr %t1597
  %t1601 = extractvalue %xiao.value %t1600, 0
  %t1602 = icmp eq i32 %t1601, 1
  br i1 %t1602, label %dynamic.bool.ok771, label %xiao.fn.error
dynamic.bool.ok771:
  %t1603 = extractvalue %xiao.value %t1600, 1
  %t1604 = trunc i64 %t1603 to i1
  store %xiao.value %t1600, ptr %t1605
  call void @xiao_runtime_value_release_strong(ptr %t1605)
  br i1 %t1604, label %dynamic.if.then772, label %dynamic.if.next773
dynamic.if.then772:
  store %xiao.value zeroinitializer, ptr %t1606
  %t1607 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1606)
  %t1608 = icmp eq i32 %t1607, 0
  br i1 %t1608, label %abi.ok775, label %abi.status.fail776
abi.status.fail776:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok775:
  %t1609 = load %xiao.value, ptr %t1606
  %t1610 = call %xiao.value @xiao_runtime_value_int(i64 60)
  %t1611 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes61, i64 0, i64 0
  %t1612 = insertvalue %xiao.bytes zeroinitializer, ptr %t1611, 0
  %t1613 = insertvalue %xiao.bytes %t1612, i64 3, 1
  store %xiao.value %t1609, ptr %t1614
  store %xiao.value %t1610, ptr %t1615
  store %xiao.value zeroinitializer, ptr %t1616
  %t1617 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1613, ptr %t1614, ptr %t1615, ptr %t1616)
  %t1618 = icmp eq i32 %t1617, 0
  br i1 %t1618, label %abi.ok780, label %abi.status.fail781
abi.status.fail781:
  call i32 @xiao_runtime_error_attach_span(i64 2610, i64 2621)
  br label %dynamic.binary.fail778
abi.ok780:
  %t1619 = load %xiao.value, ptr %t1616
  store %xiao.value %t1609, ptr %t1620
  call void @xiao_runtime_value_release_strong(ptr %t1620)
  store %xiao.value %t1610, ptr %t1621
  call void @xiao_runtime_value_release_strong(ptr %t1621)
  br label %dynamic.binary.continue779
dynamic.binary.fail778:
  store %xiao.value %t1610, ptr %t1622
  call void @xiao_runtime_value_release_strong(ptr %t1622)
  br label %dynamic.binary.left.fail777
dynamic.binary.left.fail777:
  store %xiao.value %t1609, ptr %t1623
  call void @xiao_runtime_value_release_strong(ptr %t1623)
  br label %xiao.fn.error
dynamic.binary.continue779:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1619, ptr %slot0
  br label %dynamic.if.merge774
dynamic.if.next773:
  br label %dynamic.if.merge774
dynamic.if.merge774:
  store %xiao.value zeroinitializer, ptr %t1624
  %t1625 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1624)
  %t1626 = icmp eq i32 %t1625, 0
  br i1 %t1626, label %abi.ok782, label %abi.status.fail783
abi.status.fail783:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok782:
  %t1627 = load %xiao.value, ptr %t1624
  %t1628 = extractvalue %xiao.value %t1627, 0
  %t1629 = icmp eq i32 %t1628, 1
  br i1 %t1629, label %dynamic.bool.ok784, label %xiao.fn.error
dynamic.bool.ok784:
  %t1630 = extractvalue %xiao.value %t1627, 1
  %t1631 = trunc i64 %t1630 to i1
  store %xiao.value %t1627, ptr %t1632
  call void @xiao_runtime_value_release_strong(ptr %t1632)
  br i1 %t1631, label %dynamic.if.then785, label %dynamic.if.next786
dynamic.if.then785:
  store %xiao.value zeroinitializer, ptr %t1633
  %t1634 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1633)
  %t1635 = icmp eq i32 %t1634, 0
  br i1 %t1635, label %abi.ok788, label %abi.status.fail789
abi.status.fail789:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok788:
  %t1636 = load %xiao.value, ptr %t1633
  %t1637 = call %xiao.value @xiao_runtime_value_int(i64 61)
  %t1638 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes62, i64 0, i64 0
  %t1639 = insertvalue %xiao.bytes zeroinitializer, ptr %t1638, 0
  %t1640 = insertvalue %xiao.bytes %t1639, i64 3, 1
  store %xiao.value %t1636, ptr %t1641
  store %xiao.value %t1637, ptr %t1642
  store %xiao.value zeroinitializer, ptr %t1643
  %t1644 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1640, ptr %t1641, ptr %t1642, ptr %t1643)
  %t1645 = icmp eq i32 %t1644, 0
  br i1 %t1645, label %abi.ok793, label %abi.status.fail794
abi.status.fail794:
  call i32 @xiao_runtime_error_attach_span(i64 2653, i64 2664)
  br label %dynamic.binary.fail791
abi.ok793:
  %t1646 = load %xiao.value, ptr %t1643
  store %xiao.value %t1636, ptr %t1647
  call void @xiao_runtime_value_release_strong(ptr %t1647)
  store %xiao.value %t1637, ptr %t1648
  call void @xiao_runtime_value_release_strong(ptr %t1648)
  br label %dynamic.binary.continue792
dynamic.binary.fail791:
  store %xiao.value %t1637, ptr %t1649
  call void @xiao_runtime_value_release_strong(ptr %t1649)
  br label %dynamic.binary.left.fail790
dynamic.binary.left.fail790:
  store %xiao.value %t1636, ptr %t1650
  call void @xiao_runtime_value_release_strong(ptr %t1650)
  br label %xiao.fn.error
dynamic.binary.continue792:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1646, ptr %slot0
  br label %dynamic.if.merge787
dynamic.if.next786:
  br label %dynamic.if.merge787
dynamic.if.merge787:
  store %xiao.value zeroinitializer, ptr %t1651
  %t1652 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1651)
  %t1653 = icmp eq i32 %t1652, 0
  br i1 %t1653, label %abi.ok795, label %abi.status.fail796
abi.status.fail796:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok795:
  %t1654 = load %xiao.value, ptr %t1651
  %t1655 = extractvalue %xiao.value %t1654, 0
  %t1656 = icmp eq i32 %t1655, 1
  br i1 %t1656, label %dynamic.bool.ok797, label %xiao.fn.error
dynamic.bool.ok797:
  %t1657 = extractvalue %xiao.value %t1654, 1
  %t1658 = trunc i64 %t1657 to i1
  store %xiao.value %t1654, ptr %t1659
  call void @xiao_runtime_value_release_strong(ptr %t1659)
  br i1 %t1658, label %dynamic.if.then798, label %dynamic.if.next799
dynamic.if.then798:
  store %xiao.value zeroinitializer, ptr %t1660
  %t1661 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1660)
  %t1662 = icmp eq i32 %t1661, 0
  br i1 %t1662, label %abi.ok801, label %abi.status.fail802
abi.status.fail802:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok801:
  %t1663 = load %xiao.value, ptr %t1660
  %t1664 = call %xiao.value @xiao_runtime_value_int(i64 62)
  %t1665 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes63, i64 0, i64 0
  %t1666 = insertvalue %xiao.bytes zeroinitializer, ptr %t1665, 0
  %t1667 = insertvalue %xiao.bytes %t1666, i64 3, 1
  store %xiao.value %t1663, ptr %t1668
  store %xiao.value %t1664, ptr %t1669
  store %xiao.value zeroinitializer, ptr %t1670
  %t1671 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1667, ptr %t1668, ptr %t1669, ptr %t1670)
  %t1672 = icmp eq i32 %t1671, 0
  br i1 %t1672, label %abi.ok806, label %abi.status.fail807
abi.status.fail807:
  call i32 @xiao_runtime_error_attach_span(i64 2696, i64 2707)
  br label %dynamic.binary.fail804
abi.ok806:
  %t1673 = load %xiao.value, ptr %t1670
  store %xiao.value %t1663, ptr %t1674
  call void @xiao_runtime_value_release_strong(ptr %t1674)
  store %xiao.value %t1664, ptr %t1675
  call void @xiao_runtime_value_release_strong(ptr %t1675)
  br label %dynamic.binary.continue805
dynamic.binary.fail804:
  store %xiao.value %t1664, ptr %t1676
  call void @xiao_runtime_value_release_strong(ptr %t1676)
  br label %dynamic.binary.left.fail803
dynamic.binary.left.fail803:
  store %xiao.value %t1663, ptr %t1677
  call void @xiao_runtime_value_release_strong(ptr %t1677)
  br label %xiao.fn.error
dynamic.binary.continue805:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1673, ptr %slot0
  br label %dynamic.if.merge800
dynamic.if.next799:
  br label %dynamic.if.merge800
dynamic.if.merge800:
  store %xiao.value zeroinitializer, ptr %t1678
  %t1679 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1678)
  %t1680 = icmp eq i32 %t1679, 0
  br i1 %t1680, label %abi.ok808, label %abi.status.fail809
abi.status.fail809:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok808:
  %t1681 = load %xiao.value, ptr %t1678
  %t1682 = extractvalue %xiao.value %t1681, 0
  %t1683 = icmp eq i32 %t1682, 1
  br i1 %t1683, label %dynamic.bool.ok810, label %xiao.fn.error
dynamic.bool.ok810:
  %t1684 = extractvalue %xiao.value %t1681, 1
  %t1685 = trunc i64 %t1684 to i1
  store %xiao.value %t1681, ptr %t1686
  call void @xiao_runtime_value_release_strong(ptr %t1686)
  br i1 %t1685, label %dynamic.if.then811, label %dynamic.if.next812
dynamic.if.then811:
  store %xiao.value zeroinitializer, ptr %t1687
  %t1688 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1687)
  %t1689 = icmp eq i32 %t1688, 0
  br i1 %t1689, label %abi.ok814, label %abi.status.fail815
abi.status.fail815:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok814:
  %t1690 = load %xiao.value, ptr %t1687
  %t1691 = call %xiao.value @xiao_runtime_value_int(i64 63)
  %t1692 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes64, i64 0, i64 0
  %t1693 = insertvalue %xiao.bytes zeroinitializer, ptr %t1692, 0
  %t1694 = insertvalue %xiao.bytes %t1693, i64 3, 1
  store %xiao.value %t1690, ptr %t1695
  store %xiao.value %t1691, ptr %t1696
  store %xiao.value zeroinitializer, ptr %t1697
  %t1698 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1694, ptr %t1695, ptr %t1696, ptr %t1697)
  %t1699 = icmp eq i32 %t1698, 0
  br i1 %t1699, label %abi.ok819, label %abi.status.fail820
abi.status.fail820:
  call i32 @xiao_runtime_error_attach_span(i64 2739, i64 2750)
  br label %dynamic.binary.fail817
abi.ok819:
  %t1700 = load %xiao.value, ptr %t1697
  store %xiao.value %t1690, ptr %t1701
  call void @xiao_runtime_value_release_strong(ptr %t1701)
  store %xiao.value %t1691, ptr %t1702
  call void @xiao_runtime_value_release_strong(ptr %t1702)
  br label %dynamic.binary.continue818
dynamic.binary.fail817:
  store %xiao.value %t1691, ptr %t1703
  call void @xiao_runtime_value_release_strong(ptr %t1703)
  br label %dynamic.binary.left.fail816
dynamic.binary.left.fail816:
  store %xiao.value %t1690, ptr %t1704
  call void @xiao_runtime_value_release_strong(ptr %t1704)
  br label %xiao.fn.error
dynamic.binary.continue818:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1700, ptr %slot0
  br label %dynamic.if.merge813
dynamic.if.next812:
  br label %dynamic.if.merge813
dynamic.if.merge813:
  store %xiao.value zeroinitializer, ptr %t1705
  %t1706 = call i32 @xiao_runtime_value_copy(ptr %slot1, ptr %t1705)
  %t1707 = icmp eq i32 %t1706, 0
  br i1 %t1707, label %abi.ok821, label %abi.status.fail822
abi.status.fail822:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok821:
  %t1708 = load %xiao.value, ptr %t1705
  %t1709 = extractvalue %xiao.value %t1708, 0
  %t1710 = icmp eq i32 %t1709, 1
  br i1 %t1710, label %dynamic.bool.ok823, label %xiao.fn.error
dynamic.bool.ok823:
  %t1711 = extractvalue %xiao.value %t1708, 1
  %t1712 = trunc i64 %t1711 to i1
  store %xiao.value %t1708, ptr %t1713
  call void @xiao_runtime_value_release_strong(ptr %t1713)
  br i1 %t1712, label %dynamic.if.then824, label %dynamic.if.next825
dynamic.if.then824:
  store %xiao.value zeroinitializer, ptr %t1714
  %t1715 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1714)
  %t1716 = icmp eq i32 %t1715, 0
  br i1 %t1716, label %abi.ok827, label %abi.status.fail828
abi.status.fail828:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok827:
  %t1717 = load %xiao.value, ptr %t1714
  %t1718 = call %xiao.value @xiao_runtime_value_int(i64 64)
  %t1719 = getelementptr inbounds [4 x i8], ptr @.xiao.bytes65, i64 0, i64 0
  %t1720 = insertvalue %xiao.bytes zeroinitializer, ptr %t1719, 0
  %t1721 = insertvalue %xiao.bytes %t1720, i64 3, 1
  store %xiao.value %t1717, ptr %t1722
  store %xiao.value %t1718, ptr %t1723
  store %xiao.value zeroinitializer, ptr %t1724
  %t1725 = call i32 @xiao_runtime_value_binary(%xiao.bytes %t1721, ptr %t1722, ptr %t1723, ptr %t1724)
  %t1726 = icmp eq i32 %t1725, 0
  br i1 %t1726, label %abi.ok832, label %abi.status.fail833
abi.status.fail833:
  call i32 @xiao_runtime_error_attach_span(i64 2782, i64 2793)
  br label %dynamic.binary.fail830
abi.ok832:
  %t1727 = load %xiao.value, ptr %t1724
  store %xiao.value %t1717, ptr %t1728
  call void @xiao_runtime_value_release_strong(ptr %t1728)
  store %xiao.value %t1718, ptr %t1729
  call void @xiao_runtime_value_release_strong(ptr %t1729)
  br label %dynamic.binary.continue831
dynamic.binary.fail830:
  store %xiao.value %t1718, ptr %t1730
  call void @xiao_runtime_value_release_strong(ptr %t1730)
  br label %dynamic.binary.left.fail829
dynamic.binary.left.fail829:
  store %xiao.value %t1717, ptr %t1731
  call void @xiao_runtime_value_release_strong(ptr %t1731)
  br label %xiao.fn.error
dynamic.binary.continue831:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  store %xiao.value %t1727, ptr %slot0
  br label %dynamic.if.merge826
dynamic.if.next825:
  br label %dynamic.if.merge826
dynamic.if.merge826:
  store %xiao.value zeroinitializer, ptr %t1732
  %t1733 = call i32 @xiao_runtime_value_copy(ptr %slot0, ptr %t1732)
  %t1734 = icmp eq i32 %t1733, 0
  br i1 %t1734, label %abi.ok834, label %abi.status.fail835
abi.status.fail835:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok834:
  %t1735 = load %xiao.value, ptr %t1732
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  store %xiao.value %t1735, ptr %xiao.return.site0
  store ptr %xiao.return.site0, ptr %xiao.return.source
  store i1 false, ptr %xiao.return.temporary
  br label %xiao.fn.return
xiao.fn.return:
  call void @xiao_runtime_value_release_strong(ptr %slot0)
  %t1736 = call i32 @xiao_runtime_error_class()
  %t1737 = icmp eq i32 %t1736, 0
  br i1 %t1737, label %abi.ok836, label %abi.status.fail837
abi.status.fail837:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2816)
  br label %xiao.fn.error
abi.ok836:
  %t1738 = load ptr, ptr %xiao.return.source
  %t1739 = icmp ne ptr %t1738, null
  br i1 %t1739, label %xiao.fn.return.value, label %xiao.fn.return.cleanup
xiao.fn.return.value:
  %t1740 = load i1, ptr %xiao.return.temporary
  br i1 %t1740, label %xiao.fn.return.copy, label %xiao.fn.return.move
xiao.fn.return.copy:
  %t1741 = call i32 @xiao_runtime_value_copy(ptr %t1738, ptr %xiao.function.result)
  %t1742 = icmp eq i32 %t1741, 0
  br i1 %t1742, label %abi.ok838, label %abi.status.fail839
abi.status.fail839:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2909)
  br label %xiao.fn.error
abi.ok838:
  br label %xiao.fn.return.cleanup
xiao.fn.return.move:
  %t1743 = load %xiao.value, ptr %t1738
  store %xiao.value %t1743, ptr %xiao.function.result
  store %xiao.value zeroinitializer, ptr %t1738
  br label %xiao.fn.return.cleanup
xiao.fn.return.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  %t1744 = call i32 @xiao_runtime_error_class()
  %t1745 = icmp eq i32 %t1744, 0
  br i1 %t1745, label %abi.ok840, label %abi.status.fail841
abi.status.fail841:
  call i32 @xiao_runtime_error_attach_span(i64 0, i64 2816)
  br label %xiao.fn.error
abi.ok840:
  ret void
xiao.fn.error:
  %t1746 = call i32 @xiao_runtime_error_class()
  %t1747 = icmp eq i32 %t1746, 2
  br i1 %t1747, label %xiao.fn.error.return, label %xiao.fn.error.cleanup
xiao.fn.error.cleanup:
  call void @xiao_runtime_value_release_strong(ptr %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return
xiao.fn.error.return:
  %t1748 = getelementptr inbounds [6 x i8], ptr @.xiao.bytes66, i64 0, i64 0
  %t1749 = insertvalue %xiao.bytes zeroinitializer, ptr %t1748, 0
  %t1750 = insertvalue %xiao.bytes %t1749, i64 5, 1
  %t1751 = getelementptr inbounds [13 x i8], ptr @.xiao.bytes67, i64 0, i64 0
  %t1752 = insertvalue %xiao.bytes zeroinitializer, ptr %t1751, 0
  %t1753 = insertvalue %xiao.bytes %t1752, i64 12, 1
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes %t1750, %xiao.bytes %t1753, i64 0, i64 2816)
  store %xiao.value zeroinitializer, ptr %xiao.function.result
  ret void
}

