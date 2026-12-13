; ModuleID = 'docs\DevDocs\assets\23a-ollvm\entry-20261213\sample.ll'
source_filename = "docs\\DevDocs\\assets\\23a-ollvm\\entry-20261213\\sample.ll"

@msg = private constant [7 x i8] c"23A OK\00"

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr noundef readonly captures(none)) local_unnamed_addr #0

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define i32 @calc(i32 %x) local_unnamed_addr #1 {
entry:
  %a = add i32 %x, 7
  %c = icmp sgt i32 %a, 10
  %b = xor i32 %a, 3
  %d = add i32 %x, 5
  %common.ret.op = select i1 %c, i32 %b, i32 %d
  ret i32 %common.ret.op
}

; Function Attrs: nofree nounwind
define noundef i32 @main() local_unnamed_addr #0 {
entry:
  %p = tail call i32 @puts(ptr nonnull dereferenceable(1) @msg)
  ret i32 0
}

attributes #0 = { nofree nounwind }
attributes #1 = { mustprogress nofree norecurse nosync nounwind willreturn memory(none) }
