; Standalone feasibility fixture; not a Xiao Runtime capability implementation.
@msg = private constant [7 x i8] c"23A OK\00"
declare i32 @puts(ptr)
define i32 @calc(i32 %x) {
entry:
 %a = add i32 %x, 7
 %c = icmp sgt i32 %a, 10
 br i1 %c, label %yes, label %no
yes:
 %b = xor i32 %a, 3
 ret i32 %b
no:
 %d = sub i32 %a, 2
 ret i32 %d
}
define i32 @main() {
entry:
 %v = call i32 @calc(i32 9)
 %p = call i32 @puts(ptr @msg)
 %e = sub i32 %v, 19
 ret i32 %e
}
