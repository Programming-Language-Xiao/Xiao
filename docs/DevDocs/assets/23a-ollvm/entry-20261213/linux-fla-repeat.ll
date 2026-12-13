; ModuleID = '/mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213/sample.ll'
source_filename = "/mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213/sample.ll"

@msg = private constant [7 x i8] c"23A OK\00"
@fla.invalid_states = internal global i32 0
@fla.last_bad_state = internal global i32 0
@fla.state_history = internal global [100 x i32] zeroinitializer
@fla.history_index = internal global i32 0

declare i32 @puts(ptr)

define i32 @calc(i32 %x) {
entry:
  %obf.entropy.i8 = alloca i8, align 1
  %a.reg2mem = alloca i32, align 4
  %fla.state = alloca i32, align 4
  %fla.opaque.salt.i32 = alloca i32, align 4
  %fla.state.alias.i32 = alloca i32, align 4
  store volatile i32 1469115379, ptr %fla.state.alias.i32, align 4
  %fla.state.ptr = alloca ptr, align 8
  %fla.state.ptr.fake = alloca ptr, align 8
  store volatile ptr %fla.state, ptr %fla.state.ptr, align 8
  store volatile ptr %fla.state.alias.i32, ptr %fla.state.ptr.fake, align 8
  %obf.entropy.p2i = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i32 = trunc i64 %obf.entropy.p2i to i32
  %obf.entropy.freeze = freeze i32 %obf.entropy.i32
  %obf.salt.init = xor i32 %obf.entropy.freeze, 842294994
  store volatile i32 %obf.salt.init, ptr %fla.opaque.salt.i32, align 4
  store i32 0, ptr %a.reg2mem, align 4
  %a = add i32 %x, 7
  store i32 %a, ptr %a.reg2mem, align 4
  %a.reload2 = load volatile i32, ptr %a.reg2mem, align 4
  %c = icmp sgt i32 %a.reload2, 10
  %obf.salt = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr = freeze i32 %obf.salt
  %obf.salt3 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr4 = freeze i32 %obf.salt3
  %obf.oc.x1 = xor i32 %obf.salt.fr, -1979896414
  %obf.oc.x2 = xor i32 %obf.salt.fr4, 1317185824
  %obf.oc = xor i32 %obf.oc.x1, %obf.oc.x2
  %obf.oc.delta = xor i32 %obf.salt.fr, %obf.salt.fr4
  %obf.oc.dmul = mul i32 %obf.oc.delta, 1372891683
  %obf.oc.add = add i32 %obf.oc, %obf.oc.dmul
  %obf.oc.fr = freeze i32 %obf.oc.add
  %obf.salt5 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr6 = freeze i32 %obf.salt5
  %obf.salt7 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr8 = freeze i32 %obf.salt7
  %obf.oc.x19 = xor i32 %obf.salt.fr6, -1780628858
  %obf.oc.x210 = xor i32 %obf.salt.fr8, 118108347
  %obf.oc11 = xor i32 %obf.oc.x19, %obf.oc.x210
  %obf.oc.delta12 = xor i32 %obf.salt.fr6, %obf.salt.fr8
  %obf.oc.dmul13 = mul i32 %obf.oc.delta12, 1981266693
  %obf.oc.add14 = add i32 %obf.oc11, %obf.oc.dmul13
  %obf.oc.fr15 = freeze i32 %obf.oc.add14
  %fla.next.enc = select i1 %c, i32 %obf.oc.fr, i32 %obf.oc.fr15
  %fla.base = load volatile ptr, ptr %fla.state.ptr, align 8
  %fla.base.fake = load volatile ptr, ptr %fla.state.ptr.fake, align 8
  %fla.base.fr = freeze ptr %fla.base
  %fla.base.fake.fr = freeze ptr %fla.base.fake
  %obf.salt16 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr17 = freeze i32 %obf.salt16
  %obf.salt18 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr19 = freeze i32 %obf.salt18
  %obf.m2.in = freeze i32 %obf.salt.fr17
  %obf.m2.add = add i32 %obf.m2.in, -205337208
  %obf.m2.x0 = xor i32 %obf.m2.add, -274044762
  %obf.m2.mul = mul i32 %obf.m2.x0, 476620079
  %obf.m2.shl = shl i32 %obf.m2.mul, 11
  %obf.m2.shr = lshr i32 %obf.m2.mul, 21
  %obf.m2.rot = or i32 %obf.m2.shl, %obf.m2.shr
  %obf.m2.fr = freeze i32 %obf.m2.rot
  %obf.m2.in20 = freeze i32 %obf.salt.fr19
  %obf.m2.add21 = add i32 %obf.m2.in20, -205337208
  %obf.m2.x022 = xor i32 %obf.m2.add21, -274044762
  %obf.m2.mul23 = mul i32 %obf.m2.x022, 476620079
  %obf.m2.shl24 = shl i32 %obf.m2.mul23, 11
  %obf.m2.shr25 = lshr i32 %obf.m2.mul23, 21
  %obf.m2.rot26 = or i32 %obf.m2.shl24, %obf.m2.shr25
  %obf.m2.fr27 = freeze i32 %obf.m2.rot26
  %obf.hf.add = add i32 %obf.m2.fr27, 1
  %obf.hard.false = icmp eq i32 %obf.m2.fr, %obf.hf.add
  %fla.base.sel = select i1 %obf.hard.false, ptr %fla.base.fake.fr, ptr %fla.base.fr
  %obf.salt28 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr29 = freeze i32 %obf.salt28
  %obf.salt30 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr31 = freeze i32 %obf.salt30
  %obf.z32 = xor i32 %obf.salt.fr29, %obf.salt.fr31
  %obf.z32.fr = freeze i32 %obf.z32
  %obf.z64 = zext i32 %obf.z32.fr to i64
  %fla.p = getelementptr i8, ptr %fla.base.sel, i64 %obf.z64
  store volatile i32 %fla.next.enc, ptr %fla.p, align 4
  br label %fla.dispatch.router

yes:                                              ; preds = %fla.dispatch.0
  %a.reload1 = load volatile i32, ptr %a.reg2mem, align 4
  %b = xor i32 %a.reload1, 3
  ret i32 %b

no:                                               ; preds = %fla.dispatch.0
  %a.reload = load volatile i32, ptr %a.reg2mem, align 4
  %d = sub i32 %a.reload, 2
  ret i32 %d

fla.dispatch.0:                                   ; preds = %fla.dispatch.router
  %fla.base124 = load volatile ptr, ptr %fla.state.ptr, align 8
  %fla.base.fake125 = load volatile ptr, ptr %fla.state.ptr.fake, align 8
  %fla.base.fr126 = freeze ptr %fla.base124
  %fla.base.fake.fr127 = freeze ptr %fla.base.fake125
  %obf.salt128 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr129 = freeze i32 %obf.salt128
  %obf.salt130 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr131 = freeze i32 %obf.salt130
  %obf.m1.in132 = freeze i32 %obf.salt.fr129
  %obf.m1.x0133 = xor i32 %obf.m1.in132, 2091185883
  %obf.m1.mul134 = mul i32 %obf.m1.x0133, 116256279
  %obf.m1.shl135 = shl i32 %obf.m1.mul134, 7
  %obf.m1.shr136 = lshr i32 %obf.m1.mul134, 13
  %obf.m1.x1137 = xor i32 %obf.m1.shl135, %obf.m1.shr136
  %obf.m1.fr138 = freeze i32 %obf.m1.x1137
  %obf.m1.in139 = freeze i32 %obf.salt.fr131
  %obf.m1.x0140 = xor i32 %obf.m1.in139, 2091185883
  %obf.m1.mul141 = mul i32 %obf.m1.x0140, 116256279
  %obf.m1.shl142 = shl i32 %obf.m1.mul141, 7
  %obf.m1.shr143 = lshr i32 %obf.m1.mul141, 13
  %obf.m1.x1144 = xor i32 %obf.m1.shl142, %obf.m1.shr143
  %obf.m1.fr145 = freeze i32 %obf.m1.x1144
  %obf.hf.add146 = add i32 %obf.m1.fr145, 1
  %obf.hard.false147 = icmp eq i32 %obf.m1.fr138, %obf.hf.add146
  %fla.base.sel148 = select i1 %obf.hard.false147, ptr %fla.base.fake.fr127, ptr %fla.base.fr126
  %obf.salt149 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr150 = freeze i32 %obf.salt149
  %obf.salt151 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr152 = freeze i32 %obf.salt151
  %obf.z32153 = xor i32 %obf.salt.fr150, %obf.salt.fr152
  %obf.z32.fr154 = freeze i32 %obf.z32153
  %obf.z64155 = zext i32 %obf.z32.fr154 to i64
  %fla.p156 = getelementptr i8, ptr %fla.base.sel148, i64 %obf.z64155
  %fla.state157 = load volatile i32, ptr %fla.p156, align 4
  %fla.state.fr158 = freeze i32 %fla.state157
  %history.index = load i32, ptr @fla.history_index, align 4
  %history.index.mod = urem i32 %history.index, 100
  %history.ptr = getelementptr inbounds [100 x i32], ptr @fla.state_history, i32 0, i32 %history.index.mod
  store volatile i32 %fla.state.fr158, ptr %history.ptr, align 4
  %history.index.next = add i32 %history.index, 1
  store i32 %history.index.next, ptr @fla.history_index, align 4
  %fla.base59 = load volatile ptr, ptr %fla.state.ptr, align 8
  %fla.base.fake60 = load volatile ptr, ptr %fla.state.ptr.fake, align 8
  %fla.base.fr61 = freeze ptr %fla.base59
  %fla.base.fake.fr62 = freeze ptr %fla.base.fake60
  %obf.salt63 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr64 = freeze i32 %obf.salt63
  %obf.salt65 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr66 = freeze i32 %obf.salt65
  %obf.m1.in = freeze i32 %obf.salt.fr64
  %obf.m1.x0 = xor i32 %obf.m1.in, 147855318
  %obf.m1.mul = mul i32 %obf.m1.x0, -1336100351
  %obf.m1.shl = shl i32 %obf.m1.mul, 7
  %obf.m1.shr = lshr i32 %obf.m1.mul, 13
  %obf.m1.x1 = xor i32 %obf.m1.shl, %obf.m1.shr
  %obf.m1.fr = freeze i32 %obf.m1.x1
  %obf.m1.in67 = freeze i32 %obf.salt.fr66
  %obf.m1.x068 = xor i32 %obf.m1.in67, 147855318
  %obf.m1.mul69 = mul i32 %obf.m1.x068, -1336100351
  %obf.m1.shl70 = shl i32 %obf.m1.mul69, 7
  %obf.m1.shr71 = lshr i32 %obf.m1.mul69, 13
  %obf.m1.x172 = xor i32 %obf.m1.shl70, %obf.m1.shr71
  %obf.m1.fr73 = freeze i32 %obf.m1.x172
  %obf.hf.add74 = add i32 %obf.m1.fr73, 1
  %obf.hard.false75 = icmp eq i32 %obf.m1.fr, %obf.hf.add74
  %fla.base.sel76 = select i1 %obf.hard.false75, ptr %fla.base.fake.fr62, ptr %fla.base.fr61
  %obf.salt77 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr78 = freeze i32 %obf.salt77
  %obf.salt79 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr80 = freeze i32 %obf.salt79
  %obf.z3281 = xor i32 %obf.salt.fr78, %obf.salt.fr80
  %obf.z32.fr82 = freeze i32 %obf.z3281
  %obf.z6483 = zext i32 %obf.z32.fr82 to i64
  %fla.p84 = getelementptr i8, ptr %fla.base.sel76, i64 %obf.z6483
  %fla.state85 = load volatile i32, ptr %fla.p84, align 4
  %fla.state.fr86 = freeze i32 %fla.state85
  %fla.dom.x1 = xor i32 %fla.state.fr86, -1072440371
  %fla.dom.mul = mul i32 %fla.dom.x1, 1916403335
  %fla.dom.add = add i32 %fla.dom.mul, 1483235290
  %fla.rotl.shl = shl i32 %fla.dom.add, 13
  %fla.rotl.shr = lshr i32 %fla.dom.add, 19
  %fla.rotl = or i32 %fla.rotl.shl, %fla.rotl.shr
  %fla.dom.x2 = xor i32 %fla.rotl, 1114051001
  %fla.dom.fr = freeze i32 %fla.dom.x2
  switch i32 %fla.dom.fr, label %fla.exit.trampoline [
    i32 -2097712049, label %yes
    i32 -1849013499, label %no
  ]

fla.dispatch.router:                              ; preds = %entry
  %fla.base32 = load volatile ptr, ptr %fla.state.ptr, align 8
  %fla.base.fake33 = load volatile ptr, ptr %fla.state.ptr.fake, align 8
  %fla.base.fr34 = freeze ptr %fla.base32
  %fla.base.fake.fr35 = freeze ptr %fla.base.fake33
  %obf.salt36 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr37 = freeze i32 %obf.salt36
  %obf.salt38 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr39 = freeze i32 %obf.salt38
  %obf.m3.in = freeze i32 %obf.salt.fr37
  %obf.m3.x0 = xor i32 %obf.m3.in, 890880797
  %obf.m3.add = add i32 %obf.m3.x0, -181123720
  %obf.m3.d0 = xor i32 %obf.m3.x0, %obf.m3.add
  %obf.m3.dmul = mul i32 %obf.m3.d0, -181123719
  %obf.m3.out = add i32 %obf.m3.add, %obf.m3.dmul
  %obf.m3.fr = freeze i32 %obf.m3.out
  %obf.m3.in40 = freeze i32 %obf.salt.fr39
  %obf.m3.x041 = xor i32 %obf.m3.in40, 890880797
  %obf.m3.add42 = add i32 %obf.m3.x041, -181123720
  %obf.m3.d043 = xor i32 %obf.m3.x041, %obf.m3.add42
  %obf.m3.dmul44 = mul i32 %obf.m3.d043, -181123719
  %obf.m3.out45 = add i32 %obf.m3.add42, %obf.m3.dmul44
  %obf.m3.fr46 = freeze i32 %obf.m3.out45
  %obf.hf.add47 = add i32 %obf.m3.fr46, 1
  %obf.hard.false48 = icmp eq i32 %obf.m3.fr, %obf.hf.add47
  %fla.base.sel49 = select i1 %obf.hard.false48, ptr %fla.base.fake.fr35, ptr %fla.base.fr34
  %obf.salt50 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr51 = freeze i32 %obf.salt50
  %obf.salt52 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr53 = freeze i32 %obf.salt52
  %obf.z3254 = xor i32 %obf.salt.fr51, %obf.salt.fr53
  %obf.z32.fr55 = freeze i32 %obf.z3254
  %obf.z6456 = zext i32 %obf.z32.fr55 to i64
  %fla.p57 = getelementptr i8, ptr %fla.base.sel49, i64 %obf.z6456
  %fla.state58 = load volatile i32, ptr %fla.p57, align 4
  %fla.state.fr = freeze i32 %fla.state58
  %0 = xor i32 %fla.state.fr, -302389798
  %1 = mul i32 %0, 733729767
  %2 = add i32 %1, -473328667
  switch i32 0, label %fla.exit.trampoline [
    i32 0, label %fla.dispatch.0
  ]

fla.exit.trampoline:                              ; preds = %fla.dispatch.0, %fla.dispatch.router
  %invalid.count = load i32, ptr @fla.invalid_states, align 4
  %invalid.count.inc = add i32 %invalid.count, 1
  store i32 %invalid.count.inc, ptr @fla.invalid_states, align 4
  %fla.base87 = load volatile ptr, ptr %fla.state.ptr, align 8
  %fla.base.fake88 = load volatile ptr, ptr %fla.state.ptr.fake, align 8
  %fla.base.fr89 = freeze ptr %fla.base87
  %fla.base.fake.fr90 = freeze ptr %fla.base.fake88
  %obf.salt91 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr92 = freeze i32 %obf.salt91
  %obf.salt93 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr94 = freeze i32 %obf.salt93
  %obf.m2.in95 = freeze i32 %obf.salt.fr92
  %obf.m2.add96 = add i32 %obf.m2.in95, 1361455212
  %obf.m2.x097 = xor i32 %obf.m2.add96, -1635066329
  %obf.m2.mul98 = mul i32 %obf.m2.x097, -810748341
  %obf.m2.shl99 = shl i32 %obf.m2.mul98, 11
  %obf.m2.shr100 = lshr i32 %obf.m2.mul98, 21
  %obf.m2.rot101 = or i32 %obf.m2.shl99, %obf.m2.shr100
  %obf.m2.fr102 = freeze i32 %obf.m2.rot101
  %obf.m2.in103 = freeze i32 %obf.salt.fr94
  %obf.m2.add104 = add i32 %obf.m2.in103, 1361455212
  %obf.m2.x0105 = xor i32 %obf.m2.add104, -1635066329
  %obf.m2.mul106 = mul i32 %obf.m2.x0105, -810748341
  %obf.m2.shl107 = shl i32 %obf.m2.mul106, 11
  %obf.m2.shr108 = lshr i32 %obf.m2.mul106, 21
  %obf.m2.rot109 = or i32 %obf.m2.shl107, %obf.m2.shr108
  %obf.m2.fr110 = freeze i32 %obf.m2.rot109
  %obf.hf.add111 = add i32 %obf.m2.fr110, 1
  %obf.hard.false112 = icmp eq i32 %obf.m2.fr102, %obf.hf.add111
  %fla.base.sel113 = select i1 %obf.hard.false112, ptr %fla.base.fake.fr90, ptr %fla.base.fr89
  %obf.salt114 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr115 = freeze i32 %obf.salt114
  %obf.salt116 = load volatile i32, ptr %fla.opaque.salt.i32, align 4
  %obf.salt.fr117 = freeze i32 %obf.salt116
  %obf.z32118 = xor i32 %obf.salt.fr115, %obf.salt.fr117
  %obf.z32.fr119 = freeze i32 %obf.z32118
  %obf.z64120 = zext i32 %obf.z32.fr119 to i64
  %fla.p121 = getelementptr i8, ptr %fla.base.sel113, i64 %obf.z64120
  %fla.state122 = load volatile i32, ptr %fla.p121, align 4
  %fla.state.fr123 = freeze i32 %fla.state122
  store volatile i32 %fla.state.fr123, ptr @fla.last_bad_state, align 4
  call void @llvm.trap()
  unreachable
}

define i32 @main() {
entry:
  %v = call i32 @calc(i32 9)
  %p = call i32 @puts(ptr @msg)
  %e = sub i32 %v, 19
  ret i32 %e
}

; Function Attrs: cold noreturn nounwind memory(inaccessiblemem: write)
declare void @llvm.trap() #0

attributes #0 = { cold noreturn nounwind memory(inaccessiblemem: write) }
