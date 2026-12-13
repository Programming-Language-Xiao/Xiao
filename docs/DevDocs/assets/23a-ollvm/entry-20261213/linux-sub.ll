; ModuleID = '/mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213/sample.ll'
source_filename = "/mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213/sample.ll"

@msg = private constant [7 x i8] c"23A OK\00"

declare i32 @puts(ptr)

define i32 @calc(i32 %x) {
entry:
  %obf.entropy.i8 = alloca i8, align 1
  %obf.sub.noise.i32 = alloca i32, align 4
  store volatile i32 -1139792585, ptr %obf.sub.noise.i32, align 4
  %sub.negb = sub i32 0, %x
  %sub.add = add i32 %sub.negb, -7
  %sub.doubleneg = sub i32 0, %sub.add
  %obf.entropy.p2i = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i32 = trunc i64 %obf.entropy.p2i to i32
  %obf.entropy.freeze = freeze i32 %obf.entropy.i32
  %sub.xor = xor i32 %obf.entropy.freeze, -1640531535
  %sub.xor.fr = freeze i32 %sub.xor
  %c = icmp sgt i32 %sub.doubleneg, 10
  br i1 %c, label %yes, label %no

yes:                                              ; preds = %entry
  %obf.entropy.p2i1 = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i322 = trunc i64 %obf.entropy.p2i1 to i32
  %obf.entropy.freeze3 = freeze i32 %obf.entropy.i322
  %sub.rand = xor i32 %obf.entropy.freeze3, -846239218
  %sub.rand.fr = freeze i32 %sub.rand
  %sub.notb = xor i32 %sub.doubleneg, -1
  %sub.notr = xor i32 %sub.rand.fr, -1
  %sub.and1 = and i32 %sub.notb, %sub.rand.fr
  %sub.and2 = and i32 %sub.doubleneg, %sub.notr
  %sub.or1 = or i32 %sub.and1, %sub.and2
  %sub.and3 = and i32 -4, %sub.rand.fr
  %sub.and4 = and i32 3, %sub.notr
  %sub.or2 = or i32 %sub.and3, %sub.and4
  %sub.xor4 = xor i32 %sub.or1, %sub.or2
  ret i32 %sub.xor4

no:                                               ; preds = %entry
  %obf.entropy.p2i5 = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i326 = trunc i64 %obf.entropy.p2i5 to i32
  %obf.entropy.freeze7 = freeze i32 %obf.entropy.i326
  %sub.rand8 = xor i32 %obf.entropy.freeze7, 1340437274
  %sub.rand.fr9 = freeze i32 %sub.rand8
  %sub.subr = sub i32 %sub.doubleneg, %sub.rand.fr9
  %sub.subc = sub i32 %sub.subr, 2
  %sub.addr = add i32 %sub.subc, %sub.rand.fr9
  %sub.subRand2.l1 = load volatile i32, ptr %obf.sub.noise.i32, align 4
  %sub.subRand2.l2 = load volatile i32, ptr %obf.sub.noise.i32, align 4
  %sub.subRand2.a1 = add i32 %sub.subRand2.l1, 604382123
  %sub.subRand2.a2 = add i32 %sub.subRand2.l2, 604382123
  %sub.subRand2.zsub = sub i32 %sub.subRand2.a1, %sub.subRand2.a2
  %sub.subRand2.xor0 = xor i32 %sub.addr, %sub.subRand2.zsub
  ret i32 %sub.subRand2.xor0
}

define i32 @main() {
entry:
  %obf.entropy.i8 = alloca i8, align 1
  %obf.sub.noise.i32 = alloca i32, align 4
  store volatile i32 209415119, ptr %obf.sub.noise.i32, align 4
  %v = call i32 @calc(i32 9)
  %p = call i32 @puts(ptr @msg)
  %sub.add = add i32 %v, -19
  %sub.subNeg.l1 = load volatile i32, ptr %obf.sub.noise.i32, align 4
  %sub.subNeg.l2 = load volatile i32, ptr %obf.sub.noise.i32, align 4
  %sub.subNeg.a1 = add i32 %sub.subNeg.l1, -79328681
  %sub.subNeg.a2 = add i32 %sub.subNeg.l2, -79328681
  %sub.subNeg.zsub = sub i32 %sub.subNeg.a1, %sub.subNeg.a2
  %sub.subNeg.xor0 = xor i32 %sub.add, %sub.subNeg.zsub
  %obf.entropy.p2i = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i32 = trunc i64 %obf.entropy.p2i to i32
  %obf.entropy.freeze = freeze i32 %obf.entropy.i32
  %sub.xor = xor i32 %obf.entropy.freeze, -1640531535
  %sub.xor.fr = freeze i32 %sub.xor
  ret i32 %sub.subNeg.xor0
}
