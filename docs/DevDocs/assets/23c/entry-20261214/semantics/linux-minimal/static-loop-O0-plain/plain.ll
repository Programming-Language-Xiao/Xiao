; Xiao N0-A LLVM module
; target = x86_64-unknown-linux-gnu
target triple = "x86_64-unknown-linux-gnu"

; xiao.source-map statement 0..11
; xiao.source-map while 12..43
; xiao.source-map statement 27..42
define void @xiao_entry() {
entry:
  %slot0 = alloca i1
  store i1 true, ptr %slot0
  br label %while.cond0
while.cond0:
  %t0 = load i1, ptr %slot0
  br i1 %t0, label %while.body1, label %while.end2
while.body1:
  %t1 = load i1, ptr %slot0
  %t2 = xor i1 %t1, true
  store i1 %t2, ptr %slot0
  br label %while.cond0
while.end2:
  ret void
}

define i32 @main() {
entry:
  call void @xiao_entry()
  ret i32 0
}
