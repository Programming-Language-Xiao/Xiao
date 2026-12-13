; Runtime-free modular arithmetic and control flow; volatile seed avoids folding.
@input = global i32 173, align 4
@sink = global i32 0, align 4
@format = private constant [4 x i8] c"%d\0A\00"
declare i32 @printf(ptr, ...)

define i32 @mix(i32 %x, i32 %n) noinline {
entry:
  br label %loop
loop:
  %i = phi i32 [ 0, %entry ], [ %next, %merge ]
  %v = phi i32 [ %x, %entry ], [ %result, %merge ]
  %a = add i32 %v, 12345
  %b = xor i32 %a, %i
  %c = and i32 %b, 7
  %test = icmp ult i32 %c, 3
  br i1 %test, label %left, label %right
left:
  %l = sub i32 %b, 793
  br label %merge
right:
  %r = xor i32 %b, 65521
  br label %merge
merge:
  %result = phi i32 [ %l, %left ], [ %r, %right ]
  %next = add i32 %i, 1
  %done = icmp eq i32 %next, %n
  br i1 %done, label %exit, label %loop
exit:
  ret i32 %result
}

define i32 @main() {
entry:
  %x = load volatile i32, ptr @input, align 4
  %v = call i32 @mix(i32 %x, i32 19)
  store volatile i32 %v, ptr @sink, align 4
  %printed = call i32 (ptr, ...) @printf(ptr @format, i32 %v)
  %same = icmp eq i32 %v, 173
  %exit = zext i1 %same to i32
  ret i32 %exit
}
