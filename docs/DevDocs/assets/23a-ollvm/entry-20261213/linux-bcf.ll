; ModuleID = '/mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213/sample.ll'
source_filename = "/mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213/sample.ll"

@msg = private constant [7 x i8] c"23A OK\00"

declare i32 @puts(ptr)

define i32 @calc(i32 %x) {
entry:
  %obf.entropy.i8 = alloca i8, align 1
  %bcf.opaque.salt.i32 = alloca i32, align 4
  %obf.entropy.p2i = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i32 = trunc i64 %obf.entropy.p2i to i32
  %obf.entropy.freeze = freeze i32 %obf.entropy.i32
  %obf.salt.init = xor i32 %obf.entropy.freeze, 1378437472
  store volatile i32 %obf.salt.init, ptr %bcf.opaque.salt.i32, align 4
  %a = add i32 %x, 7
  %c = icmp sgt i32 %a, 10
  br i1 %c, label %yes, label %no

yes:                                              ; preds = %entry
  %obf.salt77 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr78 = freeze i32 %obf.salt77
  %obf.entropy.p2i79 = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i3280 = trunc i64 %obf.entropy.p2i79 to i32
  %obf.entropy.freeze81 = freeze i32 %obf.entropy.i3280
  %obf.ob.xe82 = xor i32 %obf.salt.fr78, %obf.entropy.freeze81
  %obf.m1.in83 = freeze i32 %obf.ob.xe82
  %obf.m1.x084 = xor i32 %obf.m1.in83, -866705821
  %obf.m1.mul85 = mul i32 %obf.m1.x084, 499113101
  %obf.m1.shl86 = shl i32 %obf.m1.mul85, 7
  %obf.m1.shr87 = lshr i32 %obf.m1.mul85, 13
  %obf.m1.x188 = xor i32 %obf.m1.shl86, %obf.m1.shr87
  %obf.m1.fr89 = freeze i32 %obf.m1.x188
  %obf.ob.shr90 = lshr i32 %obf.m1.fr89, 28
  %obf.ob.bit91 = and i32 %obf.ob.shr90, 1
  %obf.ob92 = icmp eq i32 %obf.ob.bit91, 0
  br i1 %obf.ob92, label %bcf.real76, label %bcf.bogus.hdr93

bcf.bogus.hdr93:                                  ; preds = %yes
  %obf.entropy.p2i96 = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i3297 = trunc i64 %obf.entropy.p2i96 to i32
  %obf.entropy.freeze98 = freeze i32 %obf.entropy.i3297
  %bcf.lim.and99 = and i32 %obf.entropy.freeze98, 3
  %bcf.lim100 = add i32 %bcf.lim.and99, 1
  br label %bcf.bogus.body94

bcf.bogus.body94:                                 ; preds = %bcf.bogus.body94, %bcf.bogus.hdr93
  %bcf.i101 = phi i32 [ 0, %bcf.bogus.hdr93 ], [ %bcf.inext138, %bcf.bogus.body94 ]
  %bcf.lim.phi102 = phi i32 [ %bcf.lim100, %bcf.bogus.hdr93 ], [ %bcf.lim.phi102, %bcf.bogus.body94 ]
  %obf.salt103 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr104 = freeze i32 %obf.salt103
  %obf.entropy.p2i105 = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i32106 = trunc i64 %obf.entropy.p2i105 to i32
  %obf.entropy.freeze107 = freeze i32 %obf.entropy.i32106
  %obf.ob.xe108 = xor i32 %obf.salt.fr104, %obf.entropy.freeze107
  %obf.m2.in = freeze i32 %obf.ob.xe108
  %obf.m2.add = add i32 %obf.m2.in, 470233243
  %obf.m2.x0 = xor i32 %obf.m2.add, -2113260165
  %obf.m2.mul = mul i32 %obf.m2.x0, -1643313695
  %obf.m2.shl = shl i32 %obf.m2.mul, 11
  %obf.m2.shr = lshr i32 %obf.m2.mul, 21
  %obf.m2.rot = or i32 %obf.m2.shl, %obf.m2.shr
  %obf.m2.fr = freeze i32 %obf.m2.rot
  %obf.ob.shr109 = lshr i32 %obf.m2.fr, 16
  %obf.ob.bit110 = and i32 %obf.ob.shr109, 1
  %obf.ob111 = icmp eq i32 %obf.ob.bit110, 0
  %obf.salt112 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr113 = freeze i32 %obf.salt112
  %obf.salt114 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr115 = freeze i32 %obf.salt114
  %obf.m3.in116 = freeze i32 %obf.salt.fr113
  %obf.m3.x0117 = xor i32 %obf.m3.in116, -485897139
  %obf.m3.add118 = add i32 %obf.m3.x0117, 674666303
  %obf.m3.d0119 = xor i32 %obf.m3.x0117, %obf.m3.add118
  %obf.m3.dmul120 = mul i32 %obf.m3.d0119, 674666303
  %obf.m3.out121 = add i32 %obf.m3.add118, %obf.m3.dmul120
  %obf.m3.fr122 = freeze i32 %obf.m3.out121
  %obf.m3.in123 = freeze i32 %obf.salt.fr115
  %obf.m3.x0124 = xor i32 %obf.m3.in123, -485897139
  %obf.m3.add125 = add i32 %obf.m3.x0124, 674666303
  %obf.m3.d0126 = xor i32 %obf.m3.x0124, %obf.m3.add125
  %obf.m3.dmul127 = mul i32 %obf.m3.d0126, 674666303
  %obf.m3.out128 = add i32 %obf.m3.add125, %obf.m3.dmul127
  %obf.m3.fr129 = freeze i32 %obf.m3.out128
  %obf.hard.true130 = icmp eq i32 %obf.m3.fr122, %obf.m3.fr129
  %bcf.z1131 = zext i1 %obf.ob111 to i32
  %bcf.z2132 = zext i1 %obf.hard.true130 to i32
  %bcf.j1133 = add i32 %bcf.z1131, 7
  %bcf.j2134 = mul i32 %bcf.z2132, 3
  %bcf.j3135 = xor i32 %bcf.j1133, %bcf.j2134
  %bcf.shamt136 = and i32 %bcf.j3135, 31
  %bcf.jshl137 = shl i32 %bcf.j3135, %bcf.shamt136
  %bcf.inext138 = add i32 %bcf.i101, 1
  %bcf.loopc139 = icmp ult i32 %bcf.inext138, %bcf.lim.phi102
  br i1 %bcf.loopc139, label %bcf.bogus.body94, label %bcf.bogus.exit95

bcf.bogus.exit95:                                 ; preds = %bcf.bogus.body94
  %obf.salt140 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr141 = freeze i32 %obf.salt140
  %obf.entropy.p2i142 = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i32143 = trunc i64 %obf.entropy.p2i142 to i32
  %obf.entropy.freeze144 = freeze i32 %obf.entropy.i32143
  %obf.ob.xe145 = xor i32 %obf.salt.fr141, %obf.entropy.freeze144
  %obf.m2.in146 = freeze i32 %obf.ob.xe145
  %obf.m2.add147 = add i32 %obf.m2.in146, 1922761320
  %obf.m2.x0148 = xor i32 %obf.m2.add147, 1807657040
  %obf.m2.mul149 = mul i32 %obf.m2.x0148, 421898809
  %obf.m2.shl150 = shl i32 %obf.m2.mul149, 11
  %obf.m2.shr151 = lshr i32 %obf.m2.mul149, 21
  %obf.m2.rot152 = or i32 %obf.m2.shl150, %obf.m2.shr151
  %obf.m2.fr153 = freeze i32 %obf.m2.rot152
  %obf.ob.shr154 = lshr i32 %obf.m2.fr153, 29
  %obf.ob.bit155 = and i32 %obf.ob.shr154, 1
  %obf.ob156 = icmp eq i32 %obf.ob.bit155, 0
  %obf.salt157 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr158 = freeze i32 %obf.salt157
  %obf.salt159 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr160 = freeze i32 %obf.salt159
  %obf.m2.in161 = freeze i32 %obf.salt.fr158
  %obf.m2.add162 = add i32 %obf.m2.in161, -1116180120
  %obf.m2.x0163 = xor i32 %obf.m2.add162, -2093377973
  %obf.m2.mul164 = mul i32 %obf.m2.x0163, 1044506403
  %obf.m2.shl165 = shl i32 %obf.m2.mul164, 11
  %obf.m2.shr166 = lshr i32 %obf.m2.mul164, 21
  %obf.m2.rot167 = or i32 %obf.m2.shl165, %obf.m2.shr166
  %obf.m2.fr168 = freeze i32 %obf.m2.rot167
  %obf.m2.in169 = freeze i32 %obf.salt.fr160
  %obf.m2.add170 = add i32 %obf.m2.in169, -1116180120
  %obf.m2.x0171 = xor i32 %obf.m2.add170, -2093377973
  %obf.m2.mul172 = mul i32 %obf.m2.x0171, 1044506403
  %obf.m2.shl173 = shl i32 %obf.m2.mul172, 11
  %obf.m2.shr174 = lshr i32 %obf.m2.mul172, 21
  %obf.m2.rot175 = or i32 %obf.m2.shl173, %obf.m2.shr174
  %obf.m2.fr176 = freeze i32 %obf.m2.rot175
  %obf.hard.true177 = icmp eq i32 %obf.m2.fr168, %obf.m2.fr176
  %bcf.z1178 = zext i1 %obf.ob156 to i32
  %bcf.z2179 = zext i1 %obf.hard.true177 to i32
  %bcf.j1180 = add i32 %bcf.z1178, 7
  %bcf.j2181 = mul i32 %bcf.z2179, 3
  %bcf.j3182 = xor i32 %bcf.j1180, %bcf.j2181
  %bcf.shamt183 = and i32 %bcf.j3182, 31
  %bcf.jshl184 = shl i32 %bcf.j3182, %bcf.shamt183
  %obf.salt185 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr186 = freeze i32 %obf.salt185
  %obf.entropy.p2i187 = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i32188 = trunc i64 %obf.entropy.p2i187 to i32
  %obf.entropy.freeze189 = freeze i32 %obf.entropy.i32188
  %obf.ob.xe190 = xor i32 %obf.salt.fr186, %obf.entropy.freeze189
  %obf.m2.in191 = freeze i32 %obf.ob.xe190
  %obf.m2.add192 = add i32 %obf.m2.in191, 795861350
  %obf.m2.x0193 = xor i32 %obf.m2.add192, 1592578751
  %obf.m2.mul194 = mul i32 %obf.m2.x0193, 1904423897
  %obf.m2.shl195 = shl i32 %obf.m2.mul194, 11
  %obf.m2.shr196 = lshr i32 %obf.m2.mul194, 21
  %obf.m2.rot197 = or i32 %obf.m2.shl195, %obf.m2.shr196
  %obf.m2.fr198 = freeze i32 %obf.m2.rot197
  %obf.ob.shr199 = lshr i32 %obf.m2.fr198, 29
  %obf.ob.bit200 = and i32 %obf.ob.shr199, 1
  %obf.ob201 = icmp eq i32 %obf.ob.bit200, 0
  %obf.salt202 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr203 = freeze i32 %obf.salt202
  %obf.salt204 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr205 = freeze i32 %obf.salt204
  %obf.m3.in206 = freeze i32 %obf.salt.fr203
  %obf.m3.x0207 = xor i32 %obf.m3.in206, 1210869843
  %obf.m3.add208 = add i32 %obf.m3.x0207, 383072057
  %obf.m3.d0209 = xor i32 %obf.m3.x0207, %obf.m3.add208
  %obf.m3.dmul210 = mul i32 %obf.m3.d0209, 383072057
  %obf.m3.out211 = add i32 %obf.m3.add208, %obf.m3.dmul210
  %obf.m3.fr212 = freeze i32 %obf.m3.out211
  %obf.m3.in213 = freeze i32 %obf.salt.fr205
  %obf.m3.x0214 = xor i32 %obf.m3.in213, 1210869843
  %obf.m3.add215 = add i32 %obf.m3.x0214, 383072057
  %obf.m3.d0216 = xor i32 %obf.m3.x0214, %obf.m3.add215
  %obf.m3.dmul217 = mul i32 %obf.m3.d0216, 383072057
  %obf.m3.out218 = add i32 %obf.m3.add215, %obf.m3.dmul217
  %obf.m3.fr219 = freeze i32 %obf.m3.out218
  %obf.hard.true220 = icmp eq i32 %obf.m3.fr212, %obf.m3.fr219
  %bcf.z1221 = zext i1 %obf.ob201 to i32
  %bcf.z2222 = zext i1 %obf.hard.true220 to i32
  %bcf.j1223 = add i32 %bcf.z1221, 7
  %bcf.j2224 = mul i32 %bcf.z2222, 3
  %bcf.j3225 = xor i32 %bcf.j1223, %bcf.j2224
  %bcf.shamt226 = and i32 %bcf.j3225, 31
  %bcf.jshl227 = shl i32 %bcf.j3225, %bcf.shamt226
  br label %bcf.real76

bcf.real76:                                       ; preds = %yes, %bcf.bogus.exit95
  %b = xor i32 %a, 3
  ret i32 %b

no:                                               ; preds = %entry
  %obf.salt = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr = freeze i32 %obf.salt
  %obf.entropy.p2i1 = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i322 = trunc i64 %obf.entropy.p2i1 to i32
  %obf.entropy.freeze3 = freeze i32 %obf.entropy.i322
  %obf.ob.xe = xor i32 %obf.salt.fr, %obf.entropy.freeze3
  %obf.m1.in = freeze i32 %obf.ob.xe
  %obf.m1.x0 = xor i32 %obf.m1.in, 79335967
  %obf.m1.mul = mul i32 %obf.m1.x0, 1348042559
  %obf.m1.shl = shl i32 %obf.m1.mul, 7
  %obf.m1.shr = lshr i32 %obf.m1.mul, 13
  %obf.m1.x1 = xor i32 %obf.m1.shl, %obf.m1.shr
  %obf.m1.fr = freeze i32 %obf.m1.x1
  %obf.ob.shr = lshr i32 %obf.m1.fr, 24
  %obf.ob.bit = and i32 %obf.ob.shr, 1
  %obf.ob = icmp eq i32 %obf.ob.bit, 0
  br i1 %obf.ob, label %bcf.real, label %bcf.bogus.hdr

bcf.bogus.hdr:                                    ; preds = %no
  %obf.entropy.p2i4 = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i325 = trunc i64 %obf.entropy.p2i4 to i32
  %obf.entropy.freeze6 = freeze i32 %obf.entropy.i325
  %bcf.lim.and = and i32 %obf.entropy.freeze6, 3
  %bcf.lim = add i32 %bcf.lim.and, 1
  br label %bcf.bogus.body

bcf.bogus.body:                                   ; preds = %bcf.bogus.body, %bcf.bogus.hdr
  %bcf.i = phi i32 [ 0, %bcf.bogus.hdr ], [ %bcf.inext, %bcf.bogus.body ]
  %bcf.lim.phi = phi i32 [ %bcf.lim, %bcf.bogus.hdr ], [ %bcf.lim.phi, %bcf.bogus.body ]
  %obf.salt7 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr8 = freeze i32 %obf.salt7
  %obf.entropy.p2i9 = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i3210 = trunc i64 %obf.entropy.p2i9 to i32
  %obf.entropy.freeze11 = freeze i32 %obf.entropy.i3210
  %obf.ob.xe12 = xor i32 %obf.salt.fr8, %obf.entropy.freeze11
  %obf.m1.in13 = freeze i32 %obf.ob.xe12
  %obf.m1.x014 = xor i32 %obf.m1.in13, -1980985569
  %obf.m1.mul15 = mul i32 %obf.m1.x014, 2001229455
  %obf.m1.shl16 = shl i32 %obf.m1.mul15, 7
  %obf.m1.shr17 = lshr i32 %obf.m1.mul15, 13
  %obf.m1.x118 = xor i32 %obf.m1.shl16, %obf.m1.shr17
  %obf.m1.fr19 = freeze i32 %obf.m1.x118
  %obf.ob.shr20 = lshr i32 %obf.m1.fr19, 13
  %obf.ob.bit21 = and i32 %obf.ob.shr20, 1
  %obf.ob22 = icmp eq i32 %obf.ob.bit21, 0
  %obf.salt23 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr24 = freeze i32 %obf.salt23
  %obf.salt25 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr26 = freeze i32 %obf.salt25
  %obf.m1.in27 = freeze i32 %obf.salt.fr24
  %obf.m1.x028 = xor i32 %obf.m1.in27, 1296729774
  %obf.m1.mul29 = mul i32 %obf.m1.x028, -1846379075
  %obf.m1.shl30 = shl i32 %obf.m1.mul29, 7
  %obf.m1.shr31 = lshr i32 %obf.m1.mul29, 13
  %obf.m1.x132 = xor i32 %obf.m1.shl30, %obf.m1.shr31
  %obf.m1.fr33 = freeze i32 %obf.m1.x132
  %obf.m1.in34 = freeze i32 %obf.salt.fr26
  %obf.m1.x035 = xor i32 %obf.m1.in34, 1296729774
  %obf.m1.mul36 = mul i32 %obf.m1.x035, -1846379075
  %obf.m1.shl37 = shl i32 %obf.m1.mul36, 7
  %obf.m1.shr38 = lshr i32 %obf.m1.mul36, 13
  %obf.m1.x139 = xor i32 %obf.m1.shl37, %obf.m1.shr38
  %obf.m1.fr40 = freeze i32 %obf.m1.x139
  %obf.hard.true = icmp eq i32 %obf.m1.fr33, %obf.m1.fr40
  %bcf.z1 = zext i1 %obf.ob22 to i32
  %bcf.z2 = zext i1 %obf.hard.true to i32
  %bcf.j1 = add i32 %bcf.z1, 7
  %bcf.j2 = mul i32 %bcf.z2, 3
  %bcf.j3 = xor i32 %bcf.j1, %bcf.j2
  %bcf.shamt = and i32 %bcf.j3, 31
  %bcf.jshl = shl i32 %bcf.j3, %bcf.shamt
  %bcf.inext = add i32 %bcf.i, 1
  %bcf.loopc = icmp ult i32 %bcf.inext, %bcf.lim.phi
  br i1 %bcf.loopc, label %bcf.bogus.body, label %bcf.bogus.exit

bcf.bogus.exit:                                   ; preds = %bcf.bogus.body
  %obf.salt41 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr42 = freeze i32 %obf.salt41
  %obf.entropy.p2i43 = ptrtoint ptr %obf.entropy.i8 to i64
  %obf.entropy.i3244 = trunc i64 %obf.entropy.p2i43 to i32
  %obf.entropy.freeze45 = freeze i32 %obf.entropy.i3244
  %obf.ob.xe46 = xor i32 %obf.salt.fr42, %obf.entropy.freeze45
  %obf.m3.in = freeze i32 %obf.ob.xe46
  %obf.m3.x0 = xor i32 %obf.m3.in, -574202702
  %obf.m3.add = add i32 %obf.m3.x0, 1507356795
  %obf.m3.d0 = xor i32 %obf.m3.x0, %obf.m3.add
  %obf.m3.dmul = mul i32 %obf.m3.d0, 1507356795
  %obf.m3.out = add i32 %obf.m3.add, %obf.m3.dmul
  %obf.m3.fr = freeze i32 %obf.m3.out
  %obf.ob.shr47 = lshr i32 %obf.m3.fr, 13
  %obf.ob.bit48 = and i32 %obf.ob.shr47, 1
  %obf.ob49 = icmp eq i32 %obf.ob.bit48, 0
  %obf.salt50 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr51 = freeze i32 %obf.salt50
  %obf.salt52 = load volatile i32, ptr %bcf.opaque.salt.i32, align 4
  %obf.salt.fr53 = freeze i32 %obf.salt52
  %obf.m3.in54 = freeze i32 %obf.salt.fr51
  %obf.m3.x055 = xor i32 %obf.m3.in54, -739192981
  %obf.m3.add56 = add i32 %obf.m3.x055, 965192782
  %obf.m3.d057 = xor i32 %obf.m3.x055, %obf.m3.add56
  %obf.m3.dmul58 = mul i32 %obf.m3.d057, 965192783
  %obf.m3.out59 = add i32 %obf.m3.add56, %obf.m3.dmul58
  %obf.m3.fr60 = freeze i32 %obf.m3.out59
  %obf.m3.in61 = freeze i32 %obf.salt.fr53
  %obf.m3.x062 = xor i32 %obf.m3.in61, -739192981
  %obf.m3.add63 = add i32 %obf.m3.x062, 965192782
  %obf.m3.d064 = xor i32 %obf.m3.x062, %obf.m3.add63
  %obf.m3.dmul65 = mul i32 %obf.m3.d064, 965192783
  %obf.m3.out66 = add i32 %obf.m3.add63, %obf.m3.dmul65
  %obf.m3.fr67 = freeze i32 %obf.m3.out66
  %obf.hard.true68 = icmp eq i32 %obf.m3.fr60, %obf.m3.fr67
  %bcf.z169 = zext i1 %obf.ob49 to i32
  %bcf.z270 = zext i1 %obf.hard.true68 to i32
  %bcf.j171 = add i32 %bcf.z169, 7
  %bcf.j272 = mul i32 %bcf.z270, 3
  %bcf.j373 = xor i32 %bcf.j171, %bcf.j272
  %bcf.shamt74 = and i32 %bcf.j373, 31
  %bcf.jshl75 = shl i32 %bcf.j373, %bcf.shamt74
  br label %bcf.real

bcf.real:                                         ; preds = %no, %bcf.bogus.exit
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
