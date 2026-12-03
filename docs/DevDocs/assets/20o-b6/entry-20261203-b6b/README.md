# B6B 压缩 Runtime 内核回执

入口为 `8aa1a813`。B6B 交付四个整块 Runtime 入口、字节数组承载、错误顺序、资源记账和失败原子性验证。中枢裁定拒绝越界回溯优先于后端选择。 [冻结稿](../../../20o-b6-0-freeze.md#四compression) · [冻结 JSON](../entry-20261203-b6-0/freeze.json)

## 后端裁定与首败

| 路径 | 结果 |
| --- | --- |
| 原 `flate2 1.1.10[rust_backend]` | 固定 Huffman 向量在存在合法帧尾校验的情况下越过输出起点。分段 raw 返回 `StreamEnd` 并产出三个零字节，gzip 和 zlib 均交付成功。开发和发布构建的精确断言均退出 101。独立 zlib 拒绝该输入。 [首败用例](probe.rs) · [首败输出](logs/frozen-invalid-distance-final.stdout.log) · [断言](logs/frozen-invalid-distance-final.stderr.log) · [退出码](logs/frozen-invalid-distance-final.exit) · [发布复现](logs/frozen-invalid-distance-release.stdout.log) · [独立参考](logs/reference-invalid-distance.stdout.log) |
| 锁定试验 `flate2 1.1.10[zlib-rs]` | 解析到 `zlib-rs 0.6.9`。两种帧均返回 `COMPRESSION_INVALID_DATA`。26 份解码向量通过，20 份短样本分级编码逐字一致。256、512、1,024 KiB 不可压缩样本的编码长度和 CRC32 有差异。 [距离用例](logs/zlib-rs-distance.stdout.log) · [向量](logs/zlib-rs-matrix.stdout.log) · [编码对照](logs/zlib-rs-matrix-compare.stdout.log) |
| 产品接入 | 编码沿用 `flate2[rust_backend]`，解码直接调用同一 `zlib-rs 0.6.9[rust-allocator]` 后端的 raw 接口。直接依赖保留归档的 Cargo 后端选择和原编码字节。两份产品锁沿用已有包的版本及校验，新增锁定的解码依赖。 [Runtime 特性](logs/features-runtime.stdout.log) · [归档特性](logs/features-workspace.stdout.log) · [双锁审计](logs/locked-product-audit.stdout.log) · [Zlib 许可](zlib-rs-LICENSE) |

## 实现映射

| 冻结要求 | 实现 |
| --- | --- |
| `gzip_compress`、`zlib_compress` | 级别 0～9，按 4,096 字节给 raw 编码器送入 `None`，空输入 `Finish` 至流结束。写入每段前预留格式对应的帧尾，显式生成头部与校验尾。 [编码推进](../../../../../core/rust/crates/xiao-runtime/src/compression/codec.rs) · [帧格式](../../../../../core/rust/crates/xiao-runtime/src/compression/frame.rs) |
| `gzip_decompress`、`zlib_decompress` | 校验标志、可选字段、32 KiB 窗口和字典标识。用严格 raw 解码器及实际消费位置定位帧尾。每段输出追加前查限，最多用暂存探测一字节超限，完整帧尾校验后检查尾随。 [头部](../../../../../core/rust/crates/xiao-runtime/src/compression/frame.rs) · [解码推进](../../../../../core/rust/crates/xiao-runtime/src/compression/codec.rs) |
| `[int]` 承载、运行控制、发布 | 借读数组，依次检查级别、长度、各索引整数类型和值域。压缩和解压共用字节承载。逐项转换结果槽并复用 Runtime 数组对象，最终检查点通过后交付独立强句柄。 [入口与错误](../../../../../core/rust/crates/xiao-runtime/src/compression/mod.rs) · [转换](../../../../../core/rust/crates/xiao-runtime/src/compression/buffer.rs) |
| 128 MiB 私有内存 | 记入紧凑输入和输出的实际容量，扩容前核对新旧同时存活的总量。编解码时预扣固定工作状态上界和 4 KiB scratch。紧凑输入和后端释放后，一次配置结果槽，记入数组对象头、载荷和句柄。1 MiB 不可压缩样本的编码、解码堆峰值最高为 84,954,304 和 84,934,656 字节。 [记账](../../../../../core/rust/crates/xiao-runtime/src/compression/buffer.rs) · [峰值实测](logs/exact-codec_byte_limits_include_exact_input_and_output.stdout.log) |

## 测试矩阵

13 个 Rust 单测使用完整名称逐项执行。每项均精确命中 `1 passed / 0 failed / 0 ignored`，命令、标准输出、标准错误和退出码按同名文件保存在 `logs/`。 [精确命中汇总](logs/exact-audit-final.stdout.log)

| 范围 | 原始结果 |
| --- | --- |
| 九个错误身份、类别和四项绝对限额 | [冻结核对](logs/exact-frozen_error_identities_and_limits.stdout.log) |
| 26 份独立向量、20 份分级编码、逐字确定性与独立解码 | [解码](logs/exact-frozen_decode_vectors.stdout.log) · [编码](logs/exact-deterministic_levels_match_frozen_goldens.stdout.log) · [独立参考](logs/runtime-reference-interop.stdout.log) |
| 空块、全部字节值含 `0xff`、成功结果所有权、级别及逐索引错误优先级 | [字节与所有权](logs/exact-empty_and_binary_arrays_have_independent_ownership.stdout.log) · [参数与优先级](logs/exact-byte_type_level_and_array_length_precede_frames.stdout.log) |
| gzip 可选字段和 CRC、ISIZE、截断、多成员、尾随，zlib 方法、CINFO、FDICT、Adler-32 | [gzip](logs/exact-gzip_optional_fields_and_frame_error_priority.stdout.log) · [zlib](logs/exact-zlib_window_method_and_dictionary_precedence.stdout.log) · [原始向量](logs/exact-frozen_decode_vectors.stdout.log) |
| 单段和跨段越界回溯、合法的最早历史字节引用 | [严格解码](logs/exact-invalid_backreferences_are_rejected_across_chunks.stdout.log) |
| 1 MiB 原文和解压结果、1,114,112 字节完整帧、各上限加一、输出超限优先于尾部拒绝 | [输入边界](logs/exact-codec_byte_limits_include_exact_input_and_output.stdout.log) · [膨胀边界](logs/exact-expansion_limit_precedes_trailer_validation.stdout.log) |
| 压缩输出的帧尾预留、128 MiB 含上限、扩容并存、算术溢出 | [预算拒绝](logs/exact-output_trailer_headroom_and_private_capacity_are_charged_before_reserve.stdout.log) |
| 暂存、结果槽和句柄分配失败、输入保全和可重试，根中断与发布前回收 | [失败原子性](logs/exact-failed_validation_allocation_and_publication_are_atomic.stdout.log) · [运行检查点](logs/exact-checkpoints_precede_validation_and_cover_byte_scans.stdout.log) |

## 门禁与失败重试

| 门禁 | 结果 |
| --- | --- |
| Rust workspace 发布构建 | 1,966 通过、0 失败、78 忽略，退出 0。 [标准输出](logs/workspace-release-b6b.stdout.log) · [标准错误](logs/workspace-release-b6b.stderr.log) · [退出码](logs/workspace-release-b6b.exit) |
| Clippy 全仓 | 退出 0。 [标准错误](logs/clippy-b6b-retry.stderr.log) · [退出码](logs/clippy-b6b-retry.exit) |
| fmt 与基准锁 | 均退出 0。 [fmt](logs/fmt-b6b-final.exit) · [基准锁](logs/benchmark-locked-b6b.exit) |
| 文档覆盖率 | 公共 API 6,455/6,455（100.00%），全仓 13,464/14,940（90.12%），退出 0。 [输出](logs/coverage-b6b-retry.stdout.log) · [退出码](logs/coverage-b6b-retry.exit) |
| 文档、布局与 UseDocs | 均退出 0。 [文档](logs/docs-b6b.exit) · [布局](logs/layout-b6b.exit) · [UseDocs](logs/usedocs-b6b.exit) |
| Git 空白检查与保护范围 | 均退出 0。 [已跟踪文件](logs/git-diff-check-b6b.exit) · [新增文件](logs/git-new-files-check-b6b-retry.exit) · [保护范围](logs/protected-product-scope.exit) |

- 原后端复现时，本机 `cargo` 把 `+1.96.0` 传给子命令。改用 `rustup run 1.96.0 cargo` 后修正精确断言的重复移动，最终分段解码首败为退出 101。 [命令首轮](logs/locked-backend.stderr.log) · [编译首轮](logs/frozen-invalid-distance-retry.stderr.log) · [首败退出码](logs/frozen-invalid-distance-final.exit)
- 首轮 Clippy 报生产模块中的测试专用导入。移到测试模块后复跑退出 0。首轮文档覆盖率全仓 89.89%，为新增测试和错误转换补文档后通过。 [Clippy 首轮](logs/clippy-b6b.stderr.log) · [覆盖率首轮](logs/coverage-b6b.stdout.log) · [复跑](logs/coverage-b6b-retry.exit)
- 新文件空白检查发现上游许可证首行末尾有空格。去掉该空格后复跑通过。 [首轮](logs/git-new-files-check-b6b.stdout.log) · [复跑](logs/git-new-files-check-b6b-retry.exit)

B6-0 收口的文档和机器表哈希对应 `999336a4` 的历史快照。当前冻结文件记录 B6B 裁定，原探针、锁和向量已与入口提交逐字复核。机器表仅更新压缩后端和越界回溯说明，版本、接口、错误身份和限额逐项一致。 [B6-0 收口](../entry-20261203-b6-0/closeout.json) · [产品及历史证据审计](logs/locked-product-audit.stdout.log) · [冻结差分](logs/freeze-diff-b6b.stdout.log)

## 宿主对照回放

从仓库根准备独立探针目录，先复现原后端。每组命令使用 B6-0 的同一份帧校验代码。

~~~powershell
New-Item -ItemType Directory -Force -Path 'target/b6b-probe/src/bin' | Out-Null
Copy-Item -LiteralPath 'docs/DevDocs/assets/20o-b6/entry-20261203-b6-0/probe/Cargo.toml','docs/DevDocs/assets/20o-b6/entry-20261203-b6-0/probe/Cargo.lock' -Destination 'target/b6b-probe'
@'
#[path = "../../../../docs/DevDocs/assets/20o-b6/entry-20261203-b6b/probe.rs"]
mod probe;
'@ | Set-Content -Encoding utf8NoBOM -LiteralPath 'target/b6b-probe/src/bin/b6b-contract.rs'
rustup run 1.96.0 cargo test --offline --locked --manifest-path target/b6b-probe/Cargo.toml --no-default-features --features compression --bin b6b-contract probe::invalid_distance_reports_data_error -- --exact --nocapture
~~~

锁定试验将独立探针依赖中的 `flate2` 特性改为 `zlib-rs`，解析并锁定 `zlib-rs =0.6.9` 后执行同一用例和冻结向量。Runtime 主路径在 Windows x64 MSVC 上执行，三平台产品矩阵按冻结阶段进入 B6D。 [试验命令](logs/zlib-rs-distance.command) · [向量命令](logs/zlib-rs-matrix.command) · [工具链](logs/toolchain.stdout.log)
