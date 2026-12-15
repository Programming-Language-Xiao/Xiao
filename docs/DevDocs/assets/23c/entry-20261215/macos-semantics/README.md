# macOS O0语义探针：C1严格期望

本探针使用实际Bun CLI，以隔离工作目录/缓存和准备好的固定核心、Runtime、SDK、manifest运行4类语料×O0×8个pass子集。源码复用2A的control、sub-iterator、arithmetic-iterator及3A的condition-no-else；不改产品、清单、128×/64MiB/300s/1GiB限额或pass顺序。

## 严格期望

依据macOS真机run **49457157655**、attempt1、HEAD **59a7699e**的128×实际结果，固定如下：

| 格子 | 必须结果 |
|---|---|
| control且所选passes含sub（4格） | X11-CLI-OBF-008 / zero-changed，保旧保护全部通过 |
| 其余28格（含所有非control的BCF+FLA/三pass，以及control的BCF+FLA） | success |

每个成功混淆项再做一次repeat：32首次（28success、4rejected）+24repeat=56条，预期52success/4OBF-008。没有“成功或OBF-007”的平台宽限。未来任何格返回OBF-007（包括ir-growth-or-size、pass-budget-throttled、upstream-budget-skip）都使步骤失败、complete=false并保留真实返回，暴露预算回归；不会静默complete。预期拒绝意外成功、其它拒绝/失败或保护断言失败也必须失败，不能修改白名单迎合结果。

## 成功与拒绝证据

plain必须exit0、stderr空，stdout分别为0/0/1/1、1、13、1（每行带LF）。混淆运行stdout/stderr/exit与plain逐字一致；正式内嵌身份必须是23c-128x-64MiB-300s-1GiB-v1，config/seed准确、每个选中pass计数>0；两个迭代器样本SUB恰为1。首次miss、repeat hit，EXE SHA相等。仍执行现有语义/计数/身份/cache断言，没有放宽。

唯一允许拒绝为control含SUB的OBF-008/zero-changed，且旧EXE保持、无新正式IR、无新增成功缓存。拒绝不算成功混淆。Darwin输出无.exe、带-artifact避免材料目录冲突；bun必须可发现，work祖先无config且缓存初始不存在。

输出$OBF_RECEIPT/macos-semantics.json含records/complete/expected_rejections与材料SHA；逐次CLI/运行日志、源码、identity保存在macos-semantics/。任何异常先记录failed和partial，再令job失败；已有always finalize/upload保留现场。finalize字段语义不变：semantics_complete表示所有固定预期验证完成，不等于所有格都混淆成功，也不授权发布。

## C1修复与本地合同

复审3545b359的C1指出旧platform_budget宽限可让已成功格退化为预算拒绝仍complete。本次删除该路径：validate_rejection只接受精确expected_code及zero-changed阶段。check-contracts.py逐格核验32格期望，模拟32格×3种预算stage共96个OBF-007回归全部必须拒绝，同时覆盖保旧/重复/错误码/阶段/无预期等非法拒绝、9种verdict fixture及旧initialize调用。fixture只是本地合同，不是macOS运行证据。

合同、Python编译、actionlint/YAML和文档检查记录见checks/及c1-validation.json。现有threshold-128与macos-128-49457157655目录证据完全不变，本批不改workflow或产品，不commit/push。新探针尚未重新dispatch；中枢后续push/dispatch可用严格期望发现回归。TLS/取消/drain及全面压力/发布签收不因此关闭。
