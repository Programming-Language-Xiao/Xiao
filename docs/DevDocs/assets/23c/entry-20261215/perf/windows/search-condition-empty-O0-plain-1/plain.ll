; Xiao N0-A LLVM module
; target = x86_64-pc-windows-msvc
target triple = "x86_64-pc-windows-msvc"

; xiao.source-map statement 0..12
; xiao.source-map if 13..41
; xiao.source-map statement 29..40
define void @xiao_entry() {
entry:
  %slot0 = alloca i1
  store i1 false, ptr %slot0
  %t0 = load i1, ptr %slot0
  %t1 = xor i1 %t0, true
  br i1 %t1, label %if.then0, label %if.next1
if.then0:
  store i1 true, ptr %slot0
  br label %if.merge2
if.next1:
  br label %if.merge2
if.merge2:
  ret void
}

define i32 @main() {
entry:
  call void @xiao_entry()
  ret i32 0
}
