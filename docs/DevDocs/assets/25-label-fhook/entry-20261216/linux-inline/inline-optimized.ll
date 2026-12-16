; ModuleID = '/root/xiao25-native-current/core/rust/crates/xiao-driver/../../../../docs/DevDocs/assets/25-label-fhook/entry-20261216/linux-inline/inline-input.ll'
source_filename = "/root/xiao25-native-current/core/rust/crates/xiao-driver/../../../../docs/DevDocs/assets/25-label-fhook/entry-20261216/linux-inline/inline-input.ll"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%xiao.value = type { i32, i64 }
%xiao.bytes = type { ptr, i64 }

@xiao.hook.4d006cd378cb749f = internal global i64 0, align 8
@.xiao.bytes0 = private unnamed_addr constant [6 x i8] c"zh-CN\00"
@.xiao.bytes1 = private unnamed_addr constant [4 x i8] c"add\00"
@.xiao.bytes2 = private unnamed_addr constant [6 x i8] c"entry\00"
@.xiao.bytes3 = private unnamed_addr constant [2 x i8] c"f\00"

declare %xiao.value @xiao_runtime_value_int(i64) local_unnamed_addr

declare %xiao.value @xiao_runtime_value_none() local_unnamed_addr

declare i32 @xiao_runtime_abi_is_compatible(i32, i32) local_unnamed_addr

declare i32 @xiao_runtime_error_attach_span(i64, i64) local_unnamed_addr

declare i32 @xiao_runtime_error_class() local_unnamed_addr

declare i32 @xiao_runtime_error_exit_code() local_unnamed_addr

declare i32 @xiao_runtime_error_raise_numeric(i32, ptr, i64, ptr, i64, i64, i64) local_unnamed_addr

declare i32 @xiao_runtime_language_context_set(%xiao.bytes) local_unnamed_addr

declare i32 @xiao_runtime_print_values_with_capabilities(ptr, i64, i64) local_unnamed_addr

declare i32 @xiao_runtime_value_binary(%xiao.bytes, ptr, ptr, ptr) local_unnamed_addr

declare i32 @xiao_runtime_value_copy(ptr, ptr) local_unnamed_addr

declare void @xiao_runtime_error_checkpoint_reset() local_unnamed_addr

declare void @xiao_runtime_error_clear() local_unnamed_addr

declare void @xiao_runtime_error_push_native_frame(%xiao.bytes, %xiao.bytes, i64, i64) local_unnamed_addr

declare void @xiao_runtime_error_report() local_unnamed_addr

declare void @xiao_runtime_fatal_abi() local_unnamed_addr

declare void @xiao_runtime_release_trace_begin() local_unnamed_addr

declare void @xiao_runtime_release_trace_flush() local_unnamed_addr

declare void @xiao_runtime_value_release_strong(ptr) local_unnamed_addr

define void @xiao_entry() local_unnamed_addr {
entry:
  %t7 = alloca %xiao.value, align 8
  %t9 = alloca %xiao.value, align 8
  %t13 = alloca %xiao.value, align 8
  %t17 = alloca %xiao.value, align 8
  %t19 = alloca %xiao.value, align 8
  %t20 = alloca %xiao.value, align 8
  %t22 = alloca %xiao.value, align 8
  %t26 = alloca %xiao.value, align 8
  %t30 = alloca %xiao.value, align 8
  %t32 = alloca %xiao.value, align 8
  %t35 = alloca %xiao.value, align 8
  %t39 = alloca %xiao.value, align 8
  %t41 = alloca %xiao.value, align 8
  tail call void @xiao_runtime_error_checkpoint_reset()
  tail call void @xiao_runtime_error_clear()
  tail call void @xiao_runtime_release_trace_begin()
  %t3 = tail call i32 @xiao_runtime_language_context_set(%xiao.bytes { ptr @.xiao.bytes0, i64 5 })
  %t4 = icmp eq i32 %t3, 0
  br i1 %t4, label %abi.ok0, label %abi.status.fail1

abi.status.fail1:                                 ; preds = %entry
  %0 = tail call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.error.terminal

abi.ok0:                                          ; preds = %entry
  %t5 = tail call i32 @xiao_runtime_abi_is_compatible(i32 1, i32 25)
  %t6 = icmp eq i32 %t5, 1
  br i1 %t6, label %abi.entry.ok, label %abi.fail

abi.entry.ok:                                     ; preds = %abi.ok0
  %.fca.1.gep22 = getelementptr inbounds nuw i8, ptr %t7, i64 8
  %t8 = tail call %xiao.value @xiao_runtime_value_int(i64 1)
  %t8.fca.0.extract = extractvalue %xiao.value %t8, 0
  store i32 %t8.fca.0.extract, ptr %t7, align 8
  %t8.fca.1.extract = extractvalue %xiao.value %t8, 1
  store i64 %t8.fca.1.extract, ptr %.fca.1.gep22, align 8
  store i32 0, ptr %t9, align 8
  %.fca.1.gep18 = getelementptr inbounds nuw i8, ptr %t9, i64 8
  store i64 0, ptr %.fca.1.gep18, align 8
  call void @xiao.fn.33b787352bacc7dd(ptr nonnull %t9, ptr nonnull %t7)
  call void @xiao_runtime_value_release_strong(ptr nonnull %t7)
  %t10 = call i32 @xiao_runtime_error_class()
  %t11 = icmp eq i32 %t10, 0
  br i1 %t11, label %dynamic.call.ok4, label %xiao.error.terminal

dynamic.call.ok4:                                 ; preds = %abi.entry.ok
  %t12.fca.0.load = load i32, ptr %t9, align 8
  %t12.fca.1.load = load i64, ptr %.fca.1.gep18, align 8
  store i32 %t12.fca.0.load, ptr %t13, align 8
  %t12.fca.1.gep16 = getelementptr inbounds nuw i8, ptr %t13, i64 8
  store i64 %t12.fca.1.load, ptr %t12.fca.1.gep16, align 8
  %t15 = call i32 @xiao_runtime_print_values_with_capabilities(ptr nonnull %t13, i64 1, i64 127)
  %t16 = icmp eq i32 %t15, 0
  br i1 %t16, label %abi.ok6, label %abi.status.fail7

abi.status.fail7:                                 ; preds = %dynamic.call.ok4
  %1 = call i32 @xiao_runtime_error_attach_span(i64 69, i64 80)
  br label %xiao.error.terminal

abi.ok6:                                          ; preds = %dynamic.call.ok4
  store i32 %t12.fca.0.load, ptr %t17, align 8
  %t12.fca.1.gep = getelementptr inbounds nuw i8, ptr %t17, i64 8
  store i64 %t12.fca.1.load, ptr %t12.fca.1.gep, align 8
  call void @xiao_runtime_value_release_strong(ptr nonnull %t17)
  %t18 = call %xiao.value @xiao_runtime_value_none()
  %t18.fca.0.extract = extractvalue %xiao.value %t18, 0
  store i32 %t18.fca.0.extract, ptr %t19, align 8
  %t18.fca.1.extract = extractvalue %xiao.value %t18, 1
  %t18.fca.1.gep = getelementptr inbounds nuw i8, ptr %t19, i64 8
  store i64 %t18.fca.1.extract, ptr %t18.fca.1.gep, align 8
  call void @xiao_runtime_value_release_strong(ptr nonnull %t19)
  %.fca.1.gep12 = getelementptr inbounds nuw i8, ptr %t20, i64 8
  %t21 = call %xiao.value @xiao_runtime_value_int(i64 2)
  %t21.fca.0.extract = extractvalue %xiao.value %t21, 0
  store i32 %t21.fca.0.extract, ptr %t20, align 8
  %t21.fca.1.extract = extractvalue %xiao.value %t21, 1
  store i64 %t21.fca.1.extract, ptr %.fca.1.gep12, align 8
  store i32 0, ptr %t22, align 8
  %.fca.1.gep = getelementptr inbounds nuw i8, ptr %t22, i64 8
  store i64 0, ptr %.fca.1.gep, align 8
  call void @xiao.fn.33b787352bacc7dd(ptr nonnull %t22, ptr nonnull %t20)
  call void @xiao_runtime_value_release_strong(ptr nonnull %t20)
  %t23 = call i32 @xiao_runtime_error_class()
  %t24 = icmp eq i32 %t23, 0
  br i1 %t24, label %dynamic.call.ok10, label %xiao.error.terminal

dynamic.call.ok10:                                ; preds = %abi.ok6
  %t25.fca.0.load = load i32, ptr %t22, align 8
  %t25.fca.1.load = load i64, ptr %.fca.1.gep, align 8
  store i32 %t25.fca.0.load, ptr %t26, align 8
  %t25.fca.1.gep8 = getelementptr inbounds nuw i8, ptr %t26, i64 8
  store i64 %t25.fca.1.load, ptr %t25.fca.1.gep8, align 8
  %t28 = call i32 @xiao_runtime_print_values_with_capabilities(ptr nonnull %t26, i64 1, i64 127)
  %t29 = icmp eq i32 %t28, 0
  br i1 %t29, label %abi.ok12, label %abi.status.fail13

abi.status.fail13:                                ; preds = %dynamic.call.ok10
  %2 = call i32 @xiao_runtime_error_attach_span(i64 81, i64 92)
  br label %xiao.error.terminal

abi.ok12:                                         ; preds = %dynamic.call.ok10
  store i32 %t25.fca.0.load, ptr %t30, align 8
  %t25.fca.1.gep = getelementptr inbounds nuw i8, ptr %t30, i64 8
  store i64 %t25.fca.1.load, ptr %t25.fca.1.gep, align 8
  call void @xiao_runtime_value_release_strong(ptr nonnull %t30)
  %t31 = call %xiao.value @xiao_runtime_value_none()
  %t31.fca.0.extract = extractvalue %xiao.value %t31, 0
  store i32 %t31.fca.0.extract, ptr %t32, align 8
  %t31.fca.1.extract = extractvalue %xiao.value %t31, 1
  %t31.fca.1.gep = getelementptr inbounds nuw i8, ptr %t32, i64 8
  store i64 %t31.fca.1.extract, ptr %t31.fca.1.gep, align 8
  call void @xiao_runtime_value_release_strong(ptr nonnull %t32)
  %t33 = load atomic i64, ptr @xiao.hook.4d006cd378cb749f monotonic, align 8
  %t34 = call %xiao.value @xiao_runtime_value_int(i64 %t33)
  %t34.fca.0.extract1 = extractvalue %xiao.value %t34, 0
  store i32 %t34.fca.0.extract1, ptr %t35, align 8
  %t34.fca.1.extract3 = extractvalue %xiao.value %t34, 1
  %t34.fca.1.gep4 = getelementptr inbounds nuw i8, ptr %t35, i64 8
  store i64 %t34.fca.1.extract3, ptr %t34.fca.1.gep4, align 8
  %t37 = call i32 @xiao_runtime_print_values_with_capabilities(ptr nonnull %t35, i64 1, i64 127)
  %t38 = icmp eq i32 %t37, 0
  br i1 %t38, label %abi.ok14, label %abi.status.fail15

abi.status.fail15:                                ; preds = %abi.ok12
  %3 = call i32 @xiao_runtime_error_attach_span(i64 93, i64 111)
  br label %xiao.error.terminal

abi.ok14:                                         ; preds = %abi.ok12
  store i32 %t34.fca.0.extract1, ptr %t39, align 8
  %t34.fca.1.gep = getelementptr inbounds nuw i8, ptr %t39, i64 8
  store i64 %t34.fca.1.extract3, ptr %t34.fca.1.gep, align 8
  call void @xiao_runtime_value_release_strong(ptr nonnull %t39)
  %t40 = call %xiao.value @xiao_runtime_value_none()
  %t40.fca.0.extract = extractvalue %xiao.value %t40, 0
  store i32 %t40.fca.0.extract, ptr %t41, align 8
  %t40.fca.1.extract = extractvalue %xiao.value %t40, 1
  %t40.fca.1.gep = getelementptr inbounds nuw i8, ptr %t41, i64 8
  store i64 %t40.fca.1.extract, ptr %t40.fca.1.gep, align 8
  call void @xiao_runtime_value_release_strong(ptr nonnull %t41)
  %t42 = call i32 @xiao_runtime_error_class()
  %t43 = icmp eq i32 %t42, 0
  br i1 %t43, label %abi.ok16, label %abi.status.fail17

abi.status.fail17:                                ; preds = %abi.ok14
  %4 = call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.error.terminal

common.ret:                                       ; preds = %xiao.error.terminal, %abi.ok16
  ret void

abi.ok16:                                         ; preds = %abi.ok14
  call void @xiao_runtime_release_trace_flush()
  br label %common.ret

xiao.error.terminal:                              ; preds = %abi.ok6, %abi.entry.ok, %abi.status.fail17, %abi.status.fail15, %abi.status.fail13, %abi.status.fail7, %abi.status.fail1
  %t44 = call i32 @xiao_runtime_error_class()
  call void @xiao_runtime_error_report()
  call void @xiao_runtime_release_trace_flush()
  %t46 = call i32 @xiao_runtime_error_exit_code()
  br label %common.ret

abi.fail:                                         ; preds = %abi.ok0
  tail call void @xiao_runtime_fatal_abi()
  unreachable
}

define i32 @main() local_unnamed_addr {
entry:
  tail call void @xiao_entry()
  %xiao_exit_code = tail call i32 @xiao_runtime_error_exit_code()
  ret i32 %xiao_exit_code
}

define void @xiao.fn.33b787352bacc7dd(ptr %xiao.function.result, ptr %xiao.arg0) local_unnamed_addr {
entry:
  %xiao.return.site0 = alloca %xiao.value, align 8
  %slot0 = alloca %xiao.value, align 8
  %t3 = alloca %xiao.value, align 8
  %t11 = alloca %xiao.value, align 8
  %t12 = alloca %xiao.value, align 8
  %t13 = alloca %xiao.value, align 8
  %t17 = alloca %xiao.value, align 8
  %t18 = alloca %xiao.value, align 8
  %t19 = alloca %xiao.value, align 8
  %t20 = alloca %xiao.value, align 8
  store i32 0, ptr %xiao.return.site0, align 8
  %.fca.1.gep24 = getelementptr inbounds nuw i8, ptr %xiao.return.site0, i64 8
  store i64 0, ptr %.fca.1.gep24, align 8
  store i32 0, ptr %slot0, align 8
  %.fca.1.gep22 = getelementptr inbounds nuw i8, ptr %slot0, i64 8
  store i64 0, ptr %.fca.1.gep22, align 8
  %t0 = call i32 @xiao_runtime_value_copy(ptr %xiao.arg0, ptr nonnull %slot0)
  %t1 = icmp eq i32 %t0, 0
  br i1 %t1, label %hook5.loop, label %abi.status.fail1

abi.status.fail1:                                 ; preds = %entry
  %0 = call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.fn.error

hook5.loop:                                       ; preds = %entry, %hook5.try
  %hook5.old = load atomic i64, ptr @xiao.hook.4d006cd378cb749f monotonic, align 8
  %hook5.full = icmp eq i64 %hook5.old, 9223372036854775807
  br i1 %hook5.full, label %hook.overflow6, label %hook5.try

hook5.try:                                        ; preds = %hook5.loop
  %hook5.next = add nsw i64 %hook5.old, 1
  %hook5.pair = cmpxchg ptr @xiao.hook.4d006cd378cb749f, i64 %hook5.old, i64 %hook5.next monotonic monotonic, align 8
  %hook5.ok = extractvalue { i64, i1 } %hook5.pair, 1
  br i1 %hook5.ok, label %hook.continue7, label %hook5.loop

hook.overflow6:                                   ; preds = %hook5.loop
  %1 = call i32 @xiao_runtime_error_raise_numeric(i32 0, ptr null, i64 0, ptr null, i64 0, i64 32, i64 69)
  br label %xiao.fn.error

hook.continue7:                                   ; preds = %hook5.try
  store i32 0, ptr %t3, align 8
  %.fca.1.gep18 = getelementptr inbounds nuw i8, ptr %t3, i64 8
  store i64 0, ptr %.fca.1.gep18, align 8
  %t4 = call i32 @xiao_runtime_value_copy(ptr nonnull %slot0, ptr nonnull %t3)
  %t5 = icmp eq i32 %t4, 0
  br i1 %t5, label %abi.ok8, label %abi.status.fail9

abi.status.fail9:                                 ; preds = %hook.continue7
  %2 = call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.fn.error

abi.ok8:                                          ; preds = %hook.continue7
  %t6.fca.0.load = load i32, ptr %t3, align 8
  %t6.fca.1.load = load i64, ptr %.fca.1.gep18, align 8
  %t7 = call %xiao.value @xiao_runtime_value_int(i64 1)
  store i32 %t6.fca.0.load, ptr %t11, align 8
  %t6.fca.1.gep16 = getelementptr inbounds nuw i8, ptr %t11, i64 8
  store i64 %t6.fca.1.load, ptr %t6.fca.1.gep16, align 8
  %t7.fca.0.extract9 = extractvalue %xiao.value %t7, 0
  store i32 %t7.fca.0.extract9, ptr %t12, align 8
  %t7.fca.1.extract11 = extractvalue %xiao.value %t7, 1
  %t7.fca.1.gep12 = getelementptr inbounds nuw i8, ptr %t12, i64 8
  store i64 %t7.fca.1.extract11, ptr %t7.fca.1.gep12, align 8
  store i32 0, ptr %t13, align 8
  %.fca.1.gep = getelementptr inbounds nuw i8, ptr %t13, i64 8
  store i64 0, ptr %.fca.1.gep, align 8
  %t14 = call i32 @xiao_runtime_value_binary(%xiao.bytes { ptr @.xiao.bytes1, i64 3 }, ptr nonnull %t11, ptr nonnull %t12, ptr nonnull %t13)
  %t15 = icmp eq i32 %t14, 0
  br i1 %t15, label %abi.ok13, label %abi.status.fail14

abi.status.fail14:                                ; preds = %abi.ok8
  %3 = call i32 @xiao_runtime_error_attach_span(i64 63, i64 68)
  store i32 %t7.fca.0.extract9, ptr %t19, align 8
  %t7.fca.1.gep = getelementptr inbounds nuw i8, ptr %t19, i64 8
  store i64 %t7.fca.1.extract11, ptr %t7.fca.1.gep, align 8
  call void @xiao_runtime_value_release_strong(ptr nonnull %t19)
  store i32 %t6.fca.0.load, ptr %t20, align 8
  %t6.fca.1.gep = getelementptr inbounds nuw i8, ptr %t20, i64 8
  store i64 %t6.fca.1.load, ptr %t6.fca.1.gep, align 8
  call void @xiao_runtime_value_release_strong(ptr nonnull %t20)
  br label %xiao.fn.error

abi.ok13:                                         ; preds = %abi.ok8
  %t16.fca.0.load = load i32, ptr %t13, align 8
  %t16.fca.1.load = load i64, ptr %.fca.1.gep, align 8
  store i32 %t6.fca.0.load, ptr %t17, align 8
  %t6.fca.1.gep8 = getelementptr inbounds nuw i8, ptr %t17, i64 8
  store i64 %t6.fca.1.load, ptr %t6.fca.1.gep8, align 8
  call void @xiao_runtime_value_release_strong(ptr nonnull %t17)
  store i32 %t7.fca.0.extract9, ptr %t18, align 8
  %t7.fca.1.gep4 = getelementptr inbounds nuw i8, ptr %t18, i64 8
  store i64 %t7.fca.1.extract11, ptr %t7.fca.1.gep4, align 8
  call void @xiao_runtime_value_release_strong(ptr nonnull %t18)
  call void @xiao_runtime_error_clear()
  call void @xiao_runtime_value_release_strong(ptr nonnull %xiao.return.site0)
  store i32 %t16.fca.0.load, ptr %xiao.return.site0, align 8
  store i64 %t16.fca.1.load, ptr %.fca.1.gep24, align 8
  %t21 = call i32 @xiao_runtime_error_class()
  %t22 = icmp eq i32 %t21, 0
  br i1 %t22, label %xiao.fn.return.copy, label %abi.status.fail16

abi.status.fail16:                                ; preds = %abi.ok13
  %4 = call i32 @xiao_runtime_error_attach_span(i64 32, i64 69)
  br label %xiao.fn.error

xiao.fn.return.copy:                              ; preds = %abi.ok13
  %t26 = call i32 @xiao_runtime_value_copy(ptr nonnull %xiao.return.site0, ptr %xiao.function.result)
  %t27 = icmp eq i32 %t26, 0
  br i1 %t27, label %xiao.fn.return.cleanup, label %abi.status.fail18

abi.status.fail18:                                ; preds = %xiao.fn.return.copy
  %5 = call i32 @xiao_runtime_error_attach_span(i64 0, i64 112)
  br label %xiao.fn.error

xiao.fn.return.cleanup:                           ; preds = %xiao.fn.return.copy
  call void @xiao_runtime_value_release_strong(ptr nonnull %xiao.return.site0)
  %t29 = call i32 @xiao_runtime_error_class()
  %t30 = icmp eq i32 %t29, 0
  br i1 %t30, label %common.ret, label %abi.status.fail20

abi.status.fail20:                                ; preds = %xiao.fn.return.cleanup
  %6 = call i32 @xiao_runtime_error_attach_span(i64 32, i64 69)
  br label %xiao.fn.error

common.ret:                                       ; preds = %xiao.fn.return.cleanup, %xiao.fn.error.return
  ret void

xiao.fn.error:                                    ; preds = %abi.status.fail20, %abi.status.fail18, %abi.status.fail16, %abi.status.fail14, %abi.status.fail9, %hook.overflow6, %abi.status.fail1
  %t31 = call i32 @xiao_runtime_error_class()
  %t32 = icmp eq i32 %t31, 2
  br i1 %t32, label %xiao.fn.error.return, label %xiao.fn.error.cleanup

xiao.fn.error.cleanup:                            ; preds = %xiao.fn.error
  call void @xiao_runtime_value_release_strong(ptr nonnull %xiao.return.site0)
  call void @xiao_runtime_value_release_strong(ptr %xiao.function.result)
  br label %xiao.fn.error.return

xiao.fn.error.return:                             ; preds = %xiao.fn.error.cleanup, %xiao.fn.error
  call void @xiao_runtime_error_push_native_frame(%xiao.bytes { ptr @.xiao.bytes2, i64 5 }, %xiao.bytes { ptr @.xiao.bytes3, i64 1 }, i64 32, i64 69)
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %xiao.function.result, i8 0, i64 16, i1 false)
  br label %common.ret
}

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr writeonly captures(none), i8, i64, i1 immarg) #0

attributes #0 = { nocallback nofree nounwind willreturn memory(argmem: write) }
