# linux-full semantic matrix

原始 [summary.json](summary.json) 保存 argv、CLI 返回、运行字节、身份计数、缓存命中、拒绝保护与耗时；每 case 有原始日志、record.json、成功时的 identity.json，以及观察到的内部 staging gzip。complete 只表示脚本执行结束，不代表每种 pass 成功或 R4 关闭。

core SHA256: `92ef22ed3bd3abed36bce73c8fdcd850da8ed32e07c57db15a44ded901ee85ec`

manifest SHA256: `d71801668de376c2c6d93089501bc24d834fcf2cff4bf2bd6c74e321c86b736c`

Runtime SHA256: `f48d50cfc50aa589ef3412a371612b92d0db252a9aa3bef3acca5ca88a4db64b`

执行进度：160/160；重复缓存检查 45。状态：`{"success": 65, "rejected": 95}`。

| source | O | pass subset | status | code/phase | miss/hit | counts | seconds | observed IR ratio |
|---|---|---|---|---|---|---|---|---|
| arithmetic-iterator | 0 | plain | [success](arithmetic-iterator-O0-plain/record.json) | None/None | N/A |  | 3.204 | not observed |
| arithmetic-iterator | 0 | sub | [success](arithmetic-iterator-O0-sub/record.json) | None/None | False | {'sub': 1} | 35.153 | 1.289 |
| arithmetic-iterator | 0 | sub repeat | [success](arithmetic-iterator-O0-sub-repeat/record.json) | None/None | True | {'sub': 1} | 30.05 | 1.289 |
| arithmetic-iterator | 0 | bcf | [success](arithmetic-iterator-O0-bcf/record.json) | None/None | False | {'bcf': 63} | 32.463 | 19.608 |
| arithmetic-iterator | 0 | bcf repeat | [success](arithmetic-iterator-O0-bcf-repeat/record.json) | None/None | True | {'bcf': 63} | 29.249 | 19.608 |
| arithmetic-iterator | 0 | sub-bcf | [success](arithmetic-iterator-O0-sub-bcf/record.json) | None/None | False | {'sub': 1, 'bcf': 63} | 31.951 | 19.625 |
| arithmetic-iterator | 0 | sub-bcf repeat | [success](arithmetic-iterator-O0-sub-bcf-repeat/record.json) | None/None | True | {'sub': 1, 'bcf': 63} | 29.003 | 19.625 |
| arithmetic-iterator | 0 | fla | [success](arithmetic-iterator-O0-fla/record.json) | None/None | False | {'fla': 2} | 32.117 | 11.025 |
| arithmetic-iterator | 0 | fla repeat | [success](arithmetic-iterator-O0-fla-repeat/record.json) | None/None | True | {'fla': 2} | 28.966 | 11.025 |
| arithmetic-iterator | 0 | sub-fla | [success](arithmetic-iterator-O0-sub-fla/record.json) | None/None | False | {'sub': 1, 'fla': 2} | 32.226 | 11.042 |
| arithmetic-iterator | 0 | sub-fla repeat | [success](arithmetic-iterator-O0-sub-fla-repeat/record.json) | None/None | True | {'sub': 1, 'fla': 2} | 29.14 | 11.042 |
| arithmetic-iterator | 0 | bcf-fla | [rejected](arithmetic-iterator-O0-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.828 | 83.535 |
| arithmetic-iterator | 0 | sub-bcf-fla | [rejected](arithmetic-iterator-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.924 | 83.552 |
| arithmetic-iterator | 1 | plain | [success](arithmetic-iterator-O1-plain/record.json) | None/None | N/A |  | 1.681 | not observed |
| arithmetic-iterator | 1 | sub | [rejected](arithmetic-iterator-O1-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.691 | 1.406 |
| arithmetic-iterator | 1 | bcf | [success](arithmetic-iterator-O1-bcf/record.json) | None/None | False | {'bcf': 63} | 31.779 | 19.733 |
| arithmetic-iterator | 1 | bcf repeat | [success](arithmetic-iterator-O1-bcf-repeat/record.json) | None/None | True | {'bcf': 63} | 28.877 | 19.733 |
| arithmetic-iterator | 1 | sub-bcf | [rejected](arithmetic-iterator-O1-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.67 | 19.739 |
| arithmetic-iterator | 1 | fla | [success](arithmetic-iterator-O1-fla/record.json) | None/None | False | {'fla': 2} | 32.096 | 9.994 |
| arithmetic-iterator | 1 | fla repeat | [success](arithmetic-iterator-O1-fla-repeat/record.json) | None/None | True | {'fla': 2} | 28.747 | 9.994 |
| arithmetic-iterator | 1 | sub-fla | [rejected](arithmetic-iterator-O1-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.478 | 10.0 |
| arithmetic-iterator | 1 | bcf-fla | [rejected](arithmetic-iterator-O1-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.699 | 80.511 |
| arithmetic-iterator | 1 | sub-bcf-fla | [rejected](arithmetic-iterator-O1-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.826 | 80.517 |
| arithmetic-iterator | 2 | plain | [success](arithmetic-iterator-O2-plain/record.json) | None/None | N/A |  | 1.675 | not observed |
| arithmetic-iterator | 2 | sub | [rejected](arithmetic-iterator-O2-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.834 | 1.406 |
| arithmetic-iterator | 2 | bcf | [success](arithmetic-iterator-O2-bcf/record.json) | None/None | False | {'bcf': 63} | 32.416 | 19.733 |
| arithmetic-iterator | 2 | bcf repeat | [success](arithmetic-iterator-O2-bcf-repeat/record.json) | None/None | True | {'bcf': 63} | 29.039 | 19.733 |
| arithmetic-iterator | 2 | sub-bcf | [rejected](arithmetic-iterator-O2-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.878 | 19.739 |
| arithmetic-iterator | 2 | fla | [success](arithmetic-iterator-O2-fla/record.json) | None/None | False | {'fla': 2} | 31.989 | 9.994 |
| arithmetic-iterator | 2 | fla repeat | [success](arithmetic-iterator-O2-fla-repeat/record.json) | None/None | True | {'fla': 2} | 28.975 | 9.994 |
| arithmetic-iterator | 2 | sub-fla | [rejected](arithmetic-iterator-O2-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.646 | 10.0 |
| arithmetic-iterator | 2 | bcf-fla | [rejected](arithmetic-iterator-O2-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.596 | 80.511 |
| arithmetic-iterator | 2 | sub-bcf-fla | [rejected](arithmetic-iterator-O2-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.807 | 80.517 |
| arithmetic-iterator | 3 | plain | [success](arithmetic-iterator-O3-plain/record.json) | None/None | N/A |  | 1.669 | not observed |
| arithmetic-iterator | 3 | sub | [rejected](arithmetic-iterator-O3-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.546 | 1.406 |
| arithmetic-iterator | 3 | bcf | [success](arithmetic-iterator-O3-bcf/record.json) | None/None | False | {'bcf': 63} | 31.971 | 19.733 |
| arithmetic-iterator | 3 | bcf repeat | [success](arithmetic-iterator-O3-bcf-repeat/record.json) | None/None | True | {'bcf': 63} | 29.033 | 19.733 |
| arithmetic-iterator | 3 | sub-bcf | [rejected](arithmetic-iterator-O3-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.552 | 19.739 |
| arithmetic-iterator | 3 | fla | [success](arithmetic-iterator-O3-fla/record.json) | None/None | False | {'fla': 2} | 32.202 | 9.994 |
| arithmetic-iterator | 3 | fla repeat | [success](arithmetic-iterator-O3-fla-repeat/record.json) | None/None | True | {'fla': 2} | 28.958 | 9.994 |
| arithmetic-iterator | 3 | sub-fla | [rejected](arithmetic-iterator-O3-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.661 | 10.0 |
| arithmetic-iterator | 3 | bcf-fla | [rejected](arithmetic-iterator-O3-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.582 | 80.511 |
| arithmetic-iterator | 3 | sub-bcf-fla | [rejected](arithmetic-iterator-O3-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.741 | 80.517 |
| control | 0 | plain | [success](control-O0-plain/record.json) | None/None | N/A |  | 1.652 | not observed |
| control | 0 | sub | [rejected](control-O0-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.619 | 1.254 |
| control | 0 | bcf | [success](control-O0-bcf/record.json) | None/None | False | {'bcf': 54} | 32.012 | 27.189 |
| control | 0 | bcf repeat | [success](control-O0-bcf-repeat/record.json) | None/None | True | {'bcf': 54} | 28.731 | 27.189 |
| control | 0 | sub-bcf | [rejected](control-O0-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.607 | 27.199 |
| control | 0 | fla | [success](control-O0-fla/record.json) | None/None | False | {'fla': 2} | 32.08 | 10.548 |
| control | 0 | fla repeat | [success](control-O0-fla-repeat/record.json) | None/None | True | {'fla': 2} | 29.011 | 10.548 |
| control | 0 | sub-fla | [rejected](control-O0-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.582 | 10.558 |
| control | 0 | bcf-fla | [rejected](control-O0-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.834 | 104.186 |
| control | 0 | sub-bcf-fla | [rejected](control-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.549 | 104.197 |
| control | 1 | plain | [success](control-O1-plain/record.json) | None/None | N/A |  | 1.667 | not observed |
| control | 1 | sub | [rejected](control-O1-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.739 | 1.135 |
| control | 1 | bcf | [success](control-O1-bcf/record.json) | None/None | False | {'bcf': 41} | 31.981 | 20.887 |
| control | 1 | bcf repeat | [success](control-O1-bcf-repeat/record.json) | None/None | True | {'bcf': 41} | 28.571 | 20.887 |
| control | 1 | sub-bcf | [rejected](control-O1-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.468 | 20.897 |
| control | 1 | fla | [success](control-O1-fla/record.json) | None/None | False | {'fla': 2} | 31.976 | 8.382 |
| control | 1 | fla repeat | [success](control-O1-fla-repeat/record.json) | None/None | True | {'fla': 2} | 28.91 | 8.382 |
| control | 1 | sub-fla | [rejected](control-O1-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.606 | 8.392 |
| control | 1 | bcf-fla | [rejected](control-O1-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.649 | 74.486 |
| control | 1 | sub-bcf-fla | [rejected](control-O1-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.523 | 74.496 |
| control | 2 | plain | [success](control-O2-plain/record.json) | None/None | N/A |  | 1.642 | not observed |
| control | 2 | sub | [rejected](control-O2-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.783 | 1.135 |
| control | 2 | bcf | [success](control-O2-bcf/record.json) | None/None | False | {'bcf': 41} | 32.16 | 20.887 |
| control | 2 | bcf repeat | [success](control-O2-bcf-repeat/record.json) | None/None | True | {'bcf': 41} | 28.713 | 20.887 |
| control | 2 | sub-bcf | [rejected](control-O2-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.76 | 20.897 |
| control | 2 | fla | [success](control-O2-fla/record.json) | None/None | False | {'fla': 2} | 31.766 | 8.382 |
| control | 2 | fla repeat | [success](control-O2-fla-repeat/record.json) | None/None | True | {'fla': 2} | 28.785 | 8.382 |
| control | 2 | sub-fla | [rejected](control-O2-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.583 | 8.392 |
| control | 2 | bcf-fla | [rejected](control-O2-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.529 | 74.486 |
| control | 2 | sub-bcf-fla | [rejected](control-O2-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.639 | 74.496 |
| control | 3 | plain | [success](control-O3-plain/record.json) | None/None | N/A |  | 1.66 | not observed |
| control | 3 | sub | [rejected](control-O3-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.589 | 1.135 |
| control | 3 | bcf | [success](control-O3-bcf/record.json) | None/None | False | {'bcf': 41} | 31.781 | 20.887 |
| control | 3 | bcf repeat | [success](control-O3-bcf-repeat/record.json) | None/None | True | {'bcf': 41} | 28.913 | 20.887 |
| control | 3 | sub-bcf | [rejected](control-O3-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.461 | 20.897 |
| control | 3 | fla | [success](control-O3-fla/record.json) | None/None | False | {'fla': 2} | 32.174 | 8.382 |
| control | 3 | fla repeat | [success](control-O3-fla-repeat/record.json) | None/None | True | {'fla': 2} | 28.802 | 8.382 |
| control | 3 | sub-fla | [rejected](control-O3-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.56 | 8.392 |
| control | 3 | bcf-fla | [rejected](control-O3-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.554 | 74.486 |
| control | 3 | sub-bcf-fla | [rejected](control-O3-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.712 | 74.496 |
| denied | 0 | plain | [success](denied-O0-plain/record.json) | None/None | N/A |  | 1.894 | not observed |
| denied | 0 | sub | [rejected](denied-O0-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.069 | 1.288 |
| denied | 0 | bcf | [success](denied-O0-bcf/record.json) | None/None | False | {'bcf': 87} | 32.478 | 35.119 |
| denied | 0 | bcf repeat | [success](denied-O0-bcf-repeat/record.json) | None/None | True | {'bcf': 87} | 29.063 | 35.119 |
| denied | 0 | sub-bcf | [rejected](denied-O0-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.684 | 35.135 |
| denied | 0 | fla | [success](denied-O0-fla/record.json) | None/None | False | {'fla': 4} | 32.153 | 13.597 |
| denied | 0 | fla repeat | [success](denied-O0-fla-repeat/record.json) | None/None | True | {'fla': 4} | 28.996 | 13.597 |
| denied | 0 | sub-fla | [rejected](denied-O0-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.946 | 13.613 |
| denied | 0 | bcf-fla | [rejected](denied-O0-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 18.052 | 124.467 |
| denied | 0 | sub-bcf-fla | [rejected](denied-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.293 | 124.484 |
| denied | 1 | plain | [success](denied-O1-plain/record.json) | None/None | N/A |  | 1.885 | not observed |
| denied | 1 | sub | [rejected](denied-O1-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.95 | 1.038 |
| denied | 1 | bcf | [success](denied-O1-bcf/record.json) | None/None | False | {'bcf': 67} | 32.542 | 26.903 |
| denied | 1 | bcf repeat | [success](denied-O1-bcf-repeat/record.json) | None/None | True | {'bcf': 67} | 29.041 | 26.903 |
| denied | 1 | sub-bcf | [rejected](denied-O1-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.764 | 26.919 |
| denied | 1 | fla | [success](denied-O1-fla/record.json) | None/None | False | {'fla': 4} | 32.178 | 11.72 |
| denied | 1 | fla repeat | [success](denied-O1-fla-repeat/record.json) | None/None | True | {'fla': 4} | 28.858 | 11.72 |
| denied | 1 | sub-fla | [rejected](denied-O1-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.884 | 11.737 |
| denied | 1 | bcf-fla | [rejected](denied-O1-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 18.167 | 90.875 |
| denied | 1 | sub-bcf-fla | [rejected](denied-O1-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.05 | 90.891 |
| denied | 2 | plain | [success](denied-O2-plain/record.json) | None/None | N/A |  | 1.907 | not observed |
| denied | 2 | sub | [rejected](denied-O2-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.895 | 1.038 |
| denied | 2 | bcf | [success](denied-O2-bcf/record.json) | None/None | False | {'bcf': 67} | 32.331 | 26.903 |
| denied | 2 | bcf repeat | [success](denied-O2-bcf-repeat/record.json) | None/None | True | {'bcf': 67} | 29.294 | 26.903 |
| denied | 2 | sub-bcf | [rejected](denied-O2-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.794 | 26.919 |
| denied | 2 | fla | [success](denied-O2-fla/record.json) | None/None | False | {'fla': 4} | 32.317 | 11.72 |
| denied | 2 | fla repeat | [success](denied-O2-fla-repeat/record.json) | None/None | True | {'fla': 4} | 28.96 | 11.72 |
| denied | 2 | sub-fla | [rejected](denied-O2-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.682 | 11.737 |
| denied | 2 | bcf-fla | [rejected](denied-O2-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 18.071 | 90.875 |
| denied | 2 | sub-bcf-fla | [rejected](denied-O2-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.045 | 90.891 |
| denied | 3 | plain | [success](denied-O3-plain/record.json) | None/None | N/A |  | 1.933 | not observed |
| denied | 3 | sub | [rejected](denied-O3-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.076 | 1.038 |
| denied | 3 | bcf | [success](denied-O3-bcf/record.json) | None/None | False | {'bcf': 67} | 32.432 | 26.903 |
| denied | 3 | bcf repeat | [success](denied-O3-bcf-repeat/record.json) | None/None | True | {'bcf': 67} | 29.151 | 26.903 |
| denied | 3 | sub-bcf | [rejected](denied-O3-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.995 | 26.919 |
| denied | 3 | fla | [success](denied-O3-fla/record.json) | None/None | False | {'fla': 4} | 32.388 | 11.72 |
| denied | 3 | fla repeat | [success](denied-O3-fla-repeat/record.json) | None/None | True | {'fla': 4} | 29.008 | 11.72 |
| denied | 3 | sub-fla | [rejected](denied-O3-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.777 | 11.737 |
| denied | 3 | bcf-fla | [rejected](denied-O3-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 18.165 | 90.875 |
| denied | 3 | sub-bcf-fla | [rejected](denied-O3-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.921 | 90.891 |
| error | 0 | plain | [success](error-O0-plain/record.json) | None/None | N/A |  | 1.652 | not observed |
| error | 0 | sub | [rejected](error-O0-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.861 | 1.162 |
| error | 0 | bcf | [success](error-O0-bcf/record.json) | None/None | False | {'bcf': 18} | 31.943 | 19.396 |
| error | 0 | bcf repeat | [success](error-O0-bcf-repeat/record.json) | None/None | True | {'bcf': 18} | 28.636 | 19.396 |
| error | 0 | sub-bcf | [rejected](error-O0-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.531 | 19.406 |
| error | 0 | fla | [success](error-O0-fla/record.json) | None/None | False | {'fla': 1} | 31.747 | 6.523 |
| error | 0 | fla repeat | [success](error-O0-fla-repeat/record.json) | None/None | True | {'fla': 1} | 28.763 | 6.523 |
| error | 0 | sub-fla | [rejected](error-O0-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.686 | 6.533 |
| error | 0 | bcf-fla | [rejected](error-O0-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.642 | 60.007 |
| error | 0 | sub-bcf-fla | [rejected](error-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.765 | 60.017 |
| error | 1 | plain | [success](error-O1-plain/record.json) | None/None | N/A |  | 1.64 | not observed |
| error | 1 | sub | [rejected](error-O1-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.552 | 0.835 |
| error | 1 | bcf | [success](error-O1-bcf/record.json) | None/None | False | {'bcf': 15} | 31.833 | 16.355 |
| error | 1 | bcf repeat | [success](error-O1-bcf-repeat/record.json) | None/None | True | {'bcf': 15} | 28.836 | 16.355 |
| error | 1 | sub-bcf | [rejected](error-O1-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.624 | 16.365 |
| error | 1 | fla | [success](error-O1-fla/record.json) | None/None | False | {'fla': 1} | 31.786 | 5.909 |
| error | 1 | fla repeat | [success](error-O1-fla-repeat/record.json) | None/None | True | {'fla': 1} | 28.752 | 5.909 |
| error | 1 | sub-fla | [rejected](error-O1-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.506 | 5.919 |
| error | 1 | bcf-fla | [success](error-O1-bcf-fla/record.json) | None/None | False | {'bcf': 15, 'fla': 1} | 32.169 | 48.901 |
| error | 1 | bcf-fla repeat | [success](error-O1-bcf-fla-repeat/record.json) | None/None | True | {'bcf': 15, 'fla': 1} | 28.799 | 48.901 |
| error | 1 | sub-bcf-fla | [rejected](error-O1-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.654 | 48.912 |
| error | 2 | plain | [success](error-O2-plain/record.json) | None/None | N/A |  | 1.639 | not observed |
| error | 2 | sub | [rejected](error-O2-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.791 | 0.856 |
| error | 2 | bcf | [success](error-O2-bcf/record.json) | None/None | False | {'bcf': 15} | 32.108 | 16.374 |
| error | 2 | bcf repeat | [success](error-O2-bcf-repeat/record.json) | None/None | True | {'bcf': 15} | 28.876 | 16.374 |
| error | 2 | sub-bcf | [rejected](error-O2-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.602 | 16.384 |
| error | 2 | fla | [success](error-O2-fla/record.json) | None/None | False | {'fla': 1} | 31.848 | 6.112 |
| error | 2 | fla repeat | [success](error-O2-fla-repeat/record.json) | None/None | True | {'fla': 1} | 29.069 | 6.112 |
| error | 2 | sub-fla | [rejected](error-O2-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.561 | 6.122 |
| error | 2 | bcf-fla | [success](error-O2-bcf-fla/record.json) | None/None | False | {'bcf': 15, 'fla': 1} | 31.95 | 49.846 |
| error | 2 | bcf-fla repeat | [success](error-O2-bcf-fla-repeat/record.json) | None/None | True | {'bcf': 15, 'fla': 1} | 28.886 | 49.846 |
| error | 2 | sub-bcf-fla | [rejected](error-O2-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.431 | 49.856 |
| error | 3 | plain | [success](error-O3-plain/record.json) | None/None | N/A |  | 1.619 | not observed |
| error | 3 | sub | [rejected](error-O3-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.678 | 0.856 |
| error | 3 | bcf | [success](error-O3-bcf/record.json) | None/None | False | {'bcf': 15} | 32.27 | 16.374 |
| error | 3 | bcf repeat | [success](error-O3-bcf-repeat/record.json) | None/None | True | {'bcf': 15} | 28.816 | 16.374 |
| error | 3 | sub-bcf | [rejected](error-O3-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.625 | 16.384 |
| error | 3 | fla | [success](error-O3-fla/record.json) | None/None | False | {'fla': 1} | 31.999 | 6.112 |
| error | 3 | fla repeat | [success](error-O3-fla-repeat/record.json) | None/None | True | {'fla': 1} | 28.947 | 6.112 |
| error | 3 | sub-fla | [rejected](error-O3-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.511 | 6.122 |
| error | 3 | bcf-fla | [success](error-O3-bcf-fla/record.json) | None/None | False | {'bcf': 15, 'fla': 1} | 31.873 | 49.846 |
| error | 3 | bcf-fla repeat | [success](error-O3-bcf-fla-repeat/record.json) | None/None | True | {'bcf': 15, 'fla': 1} | 28.916 | 49.846 |
| error | 3 | sub-bcf-fla | [rejected](error-O3-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.525 | 49.856 |
| method | 0 | plain | [success](method-O0-plain/record.json) | None/None | N/A |  | 1.621 | not observed |
| method | 0 | sub | [rejected](method-O0-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.68 | 1.24 |
| method | 0 | bcf | [rejected](method-O0-bcf/record.json) | X11-CLI-OBF-007/pass-budget-throttled | N/A |  | 17.684 | 27.141 |
| method | 0 | sub-bcf | [rejected](method-O0-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.61 | 27.155 |
| method | 0 | fla | [success](method-O0-fla/record.json) | None/None | False | {'fla': 3} | 31.987 | 9.463 |
| method | 0 | fla repeat | [success](method-O0-fla-repeat/record.json) | None/None | True | {'fla': 3} | 28.895 | 9.463 |
| method | 0 | sub-fla | [rejected](method-O0-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.764 | 9.476 |
| method | 0 | bcf-fla | [rejected](method-O0-bcf-fla/record.json) | X11-CLI-OBF-007/pass-budget-throttled | N/A |  | 17.815 | 94.878 |
| method | 0 | sub-bcf-fla | [rejected](method-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.798 | 94.891 |
| method | 1 | plain | [success](method-O1-plain/record.json) | None/None | N/A |  | 1.633 | not observed |
| method | 1 | sub | [rejected](method-O1-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.849 | 1.083 |
| method | 1 | bcf | [success](method-O1-bcf/record.json) | None/None | False | {'bcf': 49} | 32.105 | 21.866 |
| method | 1 | bcf repeat | [success](method-O1-bcf-repeat/record.json) | None/None | True | {'bcf': 49} | 28.564 | 21.866 |
| method | 1 | sub-bcf | [rejected](method-O1-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.618 | 21.879 |
| method | 1 | fla | [success](method-O1-fla/record.json) | None/None | False | {'fla': 3} | 31.964 | 8.34 |
| method | 1 | fla repeat | [success](method-O1-fla-repeat/record.json) | None/None | True | {'fla': 3} | 28.618 | 8.34 |
| method | 1 | sub-fla | [rejected](method-O1-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.552 | 8.354 |
| method | 1 | bcf-fla | [rejected](method-O1-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.64 | 74.312 |
| method | 1 | sub-bcf-fla | [rejected](method-O1-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.499 | 74.325 |
| method | 2 | plain | [success](method-O2-plain/record.json) | None/None | N/A |  | 1.675 | not observed |
| method | 2 | sub | [rejected](method-O2-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.812 | 1.07 |
| method | 2 | bcf | [success](method-O2-bcf/record.json) | None/None | False | {'bcf': 49} | 31.969 | 21.853 |
| method | 2 | bcf repeat | [success](method-O2-bcf-repeat/record.json) | None/None | True | {'bcf': 49} | 28.859 | 21.853 |
| method | 2 | sub-bcf | [rejected](method-O2-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.554 | 21.867 |
| method | 2 | fla | [success](method-O2-fla/record.json) | None/None | False | {'fla': 3} | 31.889 | 8.328 |
| method | 2 | fla repeat | [success](method-O2-fla-repeat/record.json) | None/None | True | {'fla': 3} | 29.034 | 8.328 |
| method | 2 | sub-fla | [rejected](method-O2-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.438 | 8.341 |
| method | 2 | bcf-fla | [rejected](method-O2-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.613 | 74.299 |
| method | 2 | sub-bcf-fla | [rejected](method-O2-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.72 | 74.313 |
| method | 3 | plain | [success](method-O3-plain/record.json) | None/None | N/A |  | 1.632 | not observed |
| method | 3 | sub | [rejected](method-O3-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.518 | 1.07 |
| method | 3 | bcf | [success](method-O3-bcf/record.json) | None/None | False | {'bcf': 49} | 31.744 | 21.853 |
| method | 3 | bcf repeat | [success](method-O3-bcf-repeat/record.json) | None/None | True | {'bcf': 49} | 29.009 | 21.853 |
| method | 3 | sub-bcf | [rejected](method-O3-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.629 | 21.867 |
| method | 3 | fla | [success](method-O3-fla/record.json) | None/None | False | {'fla': 3} | 32.019 | 8.328 |
| method | 3 | fla repeat | [success](method-O3-fla-repeat/record.json) | None/None | True | {'fla': 3} | 28.559 | 8.328 |
| method | 3 | sub-fla | [rejected](method-O3-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.553 | 8.341 |
| method | 3 | bcf-fla | [rejected](method-O3-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 17.597 | 74.299 |
| method | 3 | sub-bcf-fla | [rejected](method-O3-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 17.839 | 74.313 |

每个成功混淆项必须与同 O 的 plain stdout/stderr/exit 逐字相同；plain O1–O3 还与 O0 对比。拒绝不计成功。每个成功混淆项 repeat 必须命中且 EXE SHA 一致。

内部 IR 捕获是只读轮询，可能与写入/删除竞争，不能把最后观测的 partial 文件当作最终验证 IR；成功身份中的 source_ir/final_ir SHA 和计数更强。50×/64MiB/300s/1GiB 不变；OBS ratio 是 obfuscated.ll/input.ll 的文件字节比，未加 startup，不能等同产品全部最终增长判断。

plain.ll 是 plain CLI 显式 --emit-llvm 的辅助输出；拒绝项的 no_new_ir 指正式输出位置没有新 .ll，和内部观察副本不矛盾。反汇编为 llvm-objdump 原始 gzip、大小/摘要在 machine_code；若退回完整 EXE，包含 Runtime/身份差异，不能把整文件摘要不同独立当作 pass 生效。
