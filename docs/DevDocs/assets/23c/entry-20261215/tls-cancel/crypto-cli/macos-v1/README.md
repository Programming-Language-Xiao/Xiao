# 23C-MACOS-TLS macOS arm64 真机证据（run 49816531045）

- 工作流：`OLLVM 23 isolated macOS arm64 TLS probe`（`.github/workflows/ollvm-macos-tls.yml`），run `49816531045` attempt 1，HEAD `f1f12f58f9ccab40ec00afbb1c84777db5a31280`，runner `macos-15` arm64（macOS 15.8.3）。
- 结果：**success / complete=true**（`verification.json`、`probe/summary.json`、`ci.json`）。首跑 `49813568378` 因工作流 prepare 步骤同步骤引用 `GITHUB_ENV` 导出的 `OBF_SDK` 报 unbound variable，prepare 本身成功；修复为 `f1f12f58` 后本 run 全步骤 success。
- 覆盖：实际 Bun CLI `--allow-crypto`，O0 `--obf-seed 1`，plain/FLA/BCF/SUB/`-fla -bcf -sub` 各 9 构建/55 运行：HTTPS 成功正文精确 `b"secure"`（hex `736563757265`）、不受信证书 `HTTP_TLS_FAILED`/exit 3、受控取消 `X09-DRIVER-001`/exit 2，五变体输出/错误/exit 逐字一致；pass 计数 FLA 23、BCF 576、SUB 2、三 pass SUB 2+BCF 576+FLA 22；零候选计数 -sub SUB 23，三 pass SUB 23/BCF 1/FLA 0；四类 close/drain 五变体×2 稳定一致；缓存 miss→hit、重复 EXE SHA、内嵌 128× 身份/HTTP 组件/归档摘要、未授权 `-sub`/三 pass `X06-RUNTIME-026` 负例（2 次调用）。
- 材料：compiled manifest 与产品 `macos.json` 一致（`cmp`）；fixture Runtime/HTTP 由 `b8-evidence`/`tls-test-support` 隔离构建；>1MiB 的 fixture 静态库未入 receipt（`omitted.json` 记字节数与 SHA256：Runtime `d4733da9...`、HTTP `b06bae34...`）；无生产 Runtime/ABI/协议/清单/默认权限/128× 策略修改，无私钥入库。
- 本地复核：`python3 ../macos/verify-macos-tls.py --receipt .` 通过。
- 未覆盖：受信证书错误 DNS SAN、混淆内部资源/句柄计数归零、更广 TLS close/drain 并发或压力、可选 `-O1 -fla`/其它 pass 组合、完整 CLI 全集与发布签收；不据此宣称 R4 关闭或 23E 可发布。
