# windows-full semantic matrix

原始 [summary.json](summary.json) 保存 argv、CLI 返回、运行字节、身份计数、缓存命中、拒绝保护与耗时；每 case 有原始日志、record.json、成功时的 identity.json，以及观察到的内部 staging gzip。complete 只表示脚本执行结束，不代表每种 pass 成功或 R4 关闭。

core SHA256: `482b1d02d7d9253ed0eb6f66fa673224a10d03af29c1e4351ba44696482e32a6`

manifest SHA256: `44eacb3eb233a91f1d8b46a8c4ea956f274e8d30f766ab3cab49f4897e9eedfd`

Runtime SHA256: `359d8ba88fb7e11217b48f01e64519f5c6ea202e87cadf72f0df4b3ef993708e`

执行进度：160/160；重复缓存检查 46。状态：`{"success": 66, "rejected": 94}`。

| source | O | pass subset | status | code/phase | miss/hit | counts | seconds | observed IR ratio |
|---|---|---|---|---|---|---|---|---|
| arithmetic-iterator | 0 | plain | [success](arithmetic-iterator-O0-plain/record.json) | None/None | N/A |  | 8.016 | not observed |
| arithmetic-iterator | 0 | sub | [success](arithmetic-iterator-O0-sub/record.json) | None/None | False | {'sub': 1} | 29.234 | 1.311 |
| arithmetic-iterator | 0 | sub repeat | [success](arithmetic-iterator-O0-sub-repeat/record.json) | None/None | True | {'sub': 1} | 26.891 | 1.311 |
| arithmetic-iterator | 0 | bcf | [success](arithmetic-iterator-O0-bcf/record.json) | None/None | False | {'bcf': 63} | 29.282 | 18.551 |
| arithmetic-iterator | 0 | bcf repeat | [success](arithmetic-iterator-O0-bcf-repeat/record.json) | None/None | True | {'bcf': 63} | 26.734 | 18.551 |
| arithmetic-iterator | 0 | sub-bcf | [success](arithmetic-iterator-O0-sub-bcf/record.json) | None/None | False | {'sub': 1, 'bcf': 63} | 29.343 | 18.567 |
| arithmetic-iterator | 0 | sub-bcf repeat | [success](arithmetic-iterator-O0-sub-bcf-repeat/record.json) | None/None | True | {'sub': 1, 'bcf': 63} | 26.875 | 18.567 |
| arithmetic-iterator | 0 | fla | [success](arithmetic-iterator-O0-fla/record.json) | None/None | False | {'fla': 2} | 29.343 | 10.465 |
| arithmetic-iterator | 0 | fla repeat | [success](arithmetic-iterator-O0-fla-repeat/record.json) | None/None | True | {'fla': 2} | 26.922 | 10.465 |
| arithmetic-iterator | 0 | sub-fla | [success](arithmetic-iterator-O0-sub-fla/record.json) | None/None | False | {'sub': 1, 'fla': 2} | 29.421 | 10.48 |
| arithmetic-iterator | 0 | sub-fla repeat | [success](arithmetic-iterator-O0-sub-fla-repeat/record.json) | None/None | True | {'sub': 1, 'fla': 2} | 26.641 | 10.48 |
| arithmetic-iterator | 0 | bcf-fla | [rejected](arithmetic-iterator-O0-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.219 | 78.124 |
| arithmetic-iterator | 0 | sub-bcf-fla | [rejected](arithmetic-iterator-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.234 | 78.14 |
| arithmetic-iterator | 1 | plain | [success](arithmetic-iterator-O1-plain/record.json) | None/None | N/A |  | 7.985 | not observed |
| arithmetic-iterator | 1 | sub | [rejected](arithmetic-iterator-O1-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.953 | 1.444 |
| arithmetic-iterator | 1 | bcf | [success](arithmetic-iterator-O1-bcf/record.json) | None/None | False | {'bcf': 63} | 29.656 | 18.691 |
| arithmetic-iterator | 1 | bcf repeat | [success](arithmetic-iterator-O1-bcf-repeat/record.json) | None/None | True | {'bcf': 63} | 24.921 | 18.691 |
| arithmetic-iterator | 1 | sub-bcf | [rejected](arithmetic-iterator-O1-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 16.625 | 18.697 |
| arithmetic-iterator | 1 | fla | [success](arithmetic-iterator-O1-fla/record.json) | None/None | False | {'fla': 2} | 29.735 | 9.507 |
| arithmetic-iterator | 1 | fla repeat | [success](arithmetic-iterator-O1-fla-repeat/record.json) | None/None | True | {'fla': 2} | 26.921 | 9.507 |
| arithmetic-iterator | 1 | sub-fla | [rejected](arithmetic-iterator-O1-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.047 | 9.512 |
| arithmetic-iterator | 1 | bcf-fla | [rejected](arithmetic-iterator-O1-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.188 | 75.325 |
| arithmetic-iterator | 1 | sub-bcf-fla | [rejected](arithmetic-iterator-O1-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.187 | 75.331 |
| arithmetic-iterator | 2 | plain | [success](arithmetic-iterator-O2-plain/record.json) | None/None | N/A |  | 8.079 | not observed |
| arithmetic-iterator | 2 | sub | [rejected](arithmetic-iterator-O2-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.016 | 1.444 |
| arithmetic-iterator | 2 | bcf | [success](arithmetic-iterator-O2-bcf/record.json) | None/None | False | {'bcf': 63} | 30.375 | 18.691 |
| arithmetic-iterator | 2 | bcf repeat | [success](arithmetic-iterator-O2-bcf-repeat/record.json) | None/None | True | {'bcf': 63} | 27.078 | 18.691 |
| arithmetic-iterator | 2 | sub-bcf | [rejected](arithmetic-iterator-O2-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.047 | 18.697 |
| arithmetic-iterator | 2 | fla | [success](arithmetic-iterator-O2-fla/record.json) | None/None | False | {'fla': 2} | 29.531 | 9.507 |
| arithmetic-iterator | 2 | fla repeat | [success](arithmetic-iterator-O2-fla-repeat/record.json) | None/None | True | {'fla': 2} | 27.281 | 9.507 |
| arithmetic-iterator | 2 | sub-fla | [rejected](arithmetic-iterator-O2-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.125 | 9.512 |
| arithmetic-iterator | 2 | bcf-fla | [rejected](arithmetic-iterator-O2-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.313 | 75.325 |
| arithmetic-iterator | 2 | sub-bcf-fla | [rejected](arithmetic-iterator-O2-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.187 | 75.331 |
| arithmetic-iterator | 3 | plain | [success](arithmetic-iterator-O3-plain/record.json) | None/None | N/A |  | 8.063 | not observed |
| arithmetic-iterator | 3 | sub | [rejected](arithmetic-iterator-O3-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.015 | 1.444 |
| arithmetic-iterator | 3 | bcf | [success](arithmetic-iterator-O3-bcf/record.json) | None/None | False | {'bcf': 63} | 29.719 | 18.691 |
| arithmetic-iterator | 3 | bcf repeat | [success](arithmetic-iterator-O3-bcf-repeat/record.json) | None/None | True | {'bcf': 63} | 27.125 | 18.691 |
| arithmetic-iterator | 3 | sub-bcf | [rejected](arithmetic-iterator-O3-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.063 | 18.697 |
| arithmetic-iterator | 3 | fla | [success](arithmetic-iterator-O3-fla/record.json) | None/None | False | {'fla': 2} | 29.563 | 9.507 |
| arithmetic-iterator | 3 | fla repeat | [success](arithmetic-iterator-O3-fla-repeat/record.json) | None/None | True | {'fla': 2} | 27.078 | 9.507 |
| arithmetic-iterator | 3 | sub-fla | [rejected](arithmetic-iterator-O3-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.047 | 9.512 |
| arithmetic-iterator | 3 | bcf-fla | [rejected](arithmetic-iterator-O3-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.328 | 75.325 |
| arithmetic-iterator | 3 | sub-bcf-fla | [rejected](arithmetic-iterator-O3-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.235 | 75.331 |
| control | 0 | plain | [success](control-O0-plain/record.json) | None/None | N/A |  | 8.156 | not observed |
| control | 0 | sub | [rejected](control-O0-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.062 | 1.278 |
| control | 0 | bcf | [success](control-O0-bcf/record.json) | None/None | False | {'bcf': 54} | 29.547 | 25.695 |
| control | 0 | bcf repeat | [success](control-O0-bcf-repeat/record.json) | None/None | True | {'bcf': 54} | 26.922 | 25.695 |
| control | 0 | sub-bcf | [rejected](control-O0-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.0 | 25.705 |
| control | 0 | fla | [success](control-O0-fla/record.json) | None/None | False | {'fla': 2} | 29.437 | 10.021 |
| control | 0 | fla repeat | [success](control-O0-fla-repeat/record.json) | None/None | True | {'fla': 2} | 26.89 | 10.021 |
| control | 0 | sub-fla | [rejected](control-O0-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.016 | 10.03 |
| control | 0 | bcf-fla | [rejected](control-O0-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.188 | 97.517 |
| control | 0 | sub-bcf-fla | [rejected](control-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.141 | 97.527 |
| control | 1 | plain | [success](control-O1-plain/record.json) | None/None | N/A |  | 8.062 | not observed |
| control | 1 | sub | [rejected](control-O1-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.0 | 1.17 |
| control | 1 | bcf | [success](control-O1-bcf/record.json) | None/None | False | {'bcf': 41} | 29.422 | 19.767 |
| control | 1 | bcf repeat | [success](control-O1-bcf-repeat/record.json) | None/None | True | {'bcf': 41} | 26.875 | 19.767 |
| control | 1 | sub-bcf | [rejected](control-O1-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.032 | 19.776 |
| control | 1 | fla | [success](control-O1-fla/record.json) | None/None | False | {'fla': 2} | 29.672 | 8.068 |
| control | 1 | fla repeat | [success](control-O1-fla-repeat/record.json) | None/None | True | {'fla': 2} | 27.0 | 8.068 |
| control | 1 | sub-fla | [rejected](control-O1-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.063 | 8.078 |
| control | 1 | bcf-fla | [rejected](control-O1-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.234 | 69.893 |
| control | 1 | sub-bcf-fla | [rejected](control-O1-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.204 | 69.903 |
| control | 2 | plain | [success](control-O2-plain/record.json) | None/None | N/A |  | 8.046 | not observed |
| control | 2 | sub | [rejected](control-O2-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.969 | 1.17 |
| control | 2 | bcf | [success](control-O2-bcf/record.json) | None/None | False | {'bcf': 41} | 29.609 | 19.767 |
| control | 2 | bcf repeat | [success](control-O2-bcf-repeat/record.json) | None/None | True | {'bcf': 41} | 26.937 | 19.767 |
| control | 2 | sub-bcf | [rejected](control-O2-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.141 | 19.776 |
| control | 2 | fla | [success](control-O2-fla/record.json) | None/None | False | {'fla': 2} | 31.406 | 8.068 |
| control | 2 | fla repeat | [success](control-O2-fla-repeat/record.json) | None/None | True | {'fla': 2} | 28.062 | 8.068 |
| control | 2 | sub-fla | [rejected](control-O2-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.546 | 8.078 |
| control | 2 | bcf-fla | [rejected](control-O2-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.266 | 69.893 |
| control | 2 | sub-bcf-fla | [rejected](control-O2-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.968 | 69.903 |
| control | 3 | plain | [success](control-O3-plain/record.json) | None/None | N/A |  | 7.984 | not observed |
| control | 3 | sub | [rejected](control-O3-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.938 | 1.17 |
| control | 3 | bcf | [success](control-O3-bcf/record.json) | None/None | False | {'bcf': 41} | 29.453 | 19.767 |
| control | 3 | bcf repeat | [success](control-O3-bcf-repeat/record.json) | None/None | True | {'bcf': 41} | 27.609 | 19.767 |
| control | 3 | sub-bcf | [rejected](control-O3-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.156 | 19.776 |
| control | 3 | fla | [success](control-O3-fla/record.json) | None/None | False | {'fla': 2} | 29.844 | 8.068 |
| control | 3 | fla repeat | [success](control-O3-fla-repeat/record.json) | None/None | True | {'fla': 2} | 26.891 | 8.068 |
| control | 3 | sub-fla | [rejected](control-O3-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.891 | 8.078 |
| control | 3 | bcf-fla | [rejected](control-O3-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.0 | 69.893 |
| control | 3 | sub-bcf-fla | [rejected](control-O3-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.0 | 69.903 |
| denied | 0 | plain | [success](denied-O0-plain/record.json) | None/None | N/A |  | 8.156 | not observed |
| denied | 0 | sub | [rejected](denied-O0-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.015 | 1.314 |
| denied | 0 | bcf | [success](denied-O0-bcf/record.json) | None/None | False | {'bcf': 87} | 29.312 | 34.341 |
| denied | 0 | bcf repeat | [success](denied-O0-bcf-repeat/record.json) | None/None | True | {'bcf': 87} | 27.015 | 34.341 |
| denied | 0 | sub-bcf | [rejected](denied-O0-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.188 | 34.358 |
| denied | 0 | fla | [success](denied-O0-fla/record.json) | None/None | False | {'fla': 4} | 29.141 | 13.322 |
| denied | 0 | fla repeat | [success](denied-O0-fla-repeat/record.json) | None/None | True | {'fla': 4} | 27.5 | 13.322 |
| denied | 0 | sub-fla | [rejected](denied-O0-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.078 | 13.338 |
| denied | 0 | bcf-fla | [rejected](denied-O0-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.36 | 120.862 |
| denied | 0 | sub-bcf-fla | [rejected](denied-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.219 | 120.879 |
| denied | 1 | plain | [success](denied-O1-plain/record.json) | None/None | N/A |  | 8.157 | not observed |
| denied | 1 | sub | [rejected](denied-O1-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.0 | 1.088 |
| denied | 1 | bcf | [success](denied-O1-bcf/record.json) | None/None | False | {'bcf': 67} | 29.531 | 26.34 |
| denied | 1 | bcf repeat | [success](denied-O1-bcf-repeat/record.json) | None/None | True | {'bcf': 67} | 26.906 | 26.34 |
| denied | 1 | sub-bcf | [rejected](denied-O1-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.172 | 26.357 |
| denied | 1 | fla | [success](denied-O1-fla/record.json) | None/None | False | {'fla': 4} | 29.531 | 11.51 |
| denied | 1 | fla repeat | [success](denied-O1-fla-repeat/record.json) | None/None | True | {'fla': 4} | 26.875 | 11.51 |
| denied | 1 | sub-fla | [rejected](denied-O1-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.078 | 11.527 |
| denied | 1 | bcf-fla | [rejected](denied-O1-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.219 | 88.36 |
| denied | 1 | sub-bcf-fla | [rejected](denied-O1-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.172 | 88.376 |
| denied | 2 | plain | [success](denied-O2-plain/record.json) | None/None | N/A |  | 8.156 | not observed |
| denied | 2 | sub | [rejected](denied-O2-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.484 | 1.088 |
| denied | 2 | bcf | [success](denied-O2-bcf/record.json) | None/None | False | {'bcf': 67} | 40.25 | 26.34 |
| denied | 2 | bcf repeat | [success](denied-O2-bcf-repeat/record.json) | None/None | True | {'bcf': 67} | 26.953 | 26.34 |
| denied | 2 | sub-bcf | [rejected](denied-O2-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.047 | 26.357 |
| denied | 2 | fla | [success](denied-O2-fla/record.json) | None/None | False | {'fla': 4} | 29.891 | 11.51 |
| denied | 2 | fla repeat | [success](denied-O2-fla-repeat/record.json) | None/None | True | {'fla': 4} | 27.0 | 11.51 |
| denied | 2 | sub-fla | [rejected](denied-O2-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.063 | 11.527 |
| denied | 2 | bcf-fla | [rejected](denied-O2-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.281 | 88.36 |
| denied | 2 | sub-bcf-fla | [rejected](denied-O2-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.063 | 88.376 |
| denied | 3 | plain | [success](denied-O3-plain/record.json) | None/None | N/A |  | 8.188 | not observed |
| denied | 3 | sub | [rejected](denied-O3-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.985 | 1.088 |
| denied | 3 | bcf | [success](denied-O3-bcf/record.json) | None/None | False | {'bcf': 67} | 29.312 | 26.34 |
| denied | 3 | bcf repeat | [success](denied-O3-bcf-repeat/record.json) | None/None | True | {'bcf': 67} | 27.203 | 26.34 |
| denied | 3 | sub-bcf | [rejected](denied-O3-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.062 | 26.357 |
| denied | 3 | fla | [success](denied-O3-fla/record.json) | None/None | False | {'fla': 4} | 29.312 | 11.51 |
| denied | 3 | fla repeat | [success](denied-O3-fla-repeat/record.json) | None/None | True | {'fla': 4} | 26.828 | 11.51 |
| denied | 3 | sub-fla | [rejected](denied-O3-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.016 | 11.527 |
| denied | 3 | bcf-fla | [rejected](denied-O3-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.188 | 88.36 |
| denied | 3 | sub-bcf-fla | [rejected](denied-O3-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.172 | 88.376 |
| error | 0 | plain | [success](error-O0-plain/record.json) | None/None | N/A |  | 8.094 | not observed |
| error | 0 | sub | [rejected](error-O0-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.86 | 1.189 |
| error | 0 | bcf | [success](error-O0-bcf/record.json) | None/None | False | {'bcf': 18} | 29.344 | 18.153 |
| error | 0 | bcf repeat | [success](error-O0-bcf-repeat/record.json) | None/None | True | {'bcf': 18} | 26.625 | 18.153 |
| error | 0 | sub-bcf | [rejected](error-O0-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.922 | 18.162 |
| error | 0 | fla | [success](error-O0-fla/record.json) | None/None | False | {'fla': 1} | 29.094 | 6.175 |
| error | 0 | fla repeat | [success](error-O0-fla-repeat/record.json) | None/None | True | {'fla': 1} | 26.765 | 6.175 |
| error | 0 | sub-fla | [rejected](error-O0-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.062 | 6.184 |
| error | 0 | bcf-fla | [rejected](error-O0-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 18.938 | 55.662 |
| error | 0 | sub-bcf-fla | [rejected](error-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.969 | 55.671 |
| error | 1 | plain | [success](error-O1-plain/record.json) | None/None | N/A |  | 8.047 | not observed |
| error | 1 | sub | [rejected](error-O1-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.812 | 0.848 |
| error | 1 | bcf | [success](error-O1-bcf/record.json) | None/None | False | {'bcf': 15} | 29.187 | 15.288 |
| error | 1 | bcf repeat | [success](error-O1-bcf-repeat/record.json) | None/None | True | {'bcf': 15} | 26.703 | 15.288 |
| error | 1 | sub-bcf | [rejected](error-O1-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.766 | 15.297 |
| error | 1 | fla | [success](error-O1-fla/record.json) | None/None | False | {'fla': 1} | 29.359 | 5.536 |
| error | 1 | fla repeat | [success](error-O1-fla-repeat/record.json) | None/None | True | {'fla': 1} | 26.75 | 5.536 |
| error | 1 | sub-fla | [rejected](error-O1-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.954 | 5.546 |
| error | 1 | bcf-fla | [success](error-O1-bcf-fla/record.json) | None/None | False | {'bcf': 15, 'fla': 1} | 29.203 | 45.342 |
| error | 1 | bcf-fla repeat | [success](error-O1-bcf-fla-repeat/record.json) | None/None | True | {'bcf': 15, 'fla': 1} | 26.657 | 45.342 |
| error | 1 | sub-bcf-fla | [rejected](error-O1-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.234 | 45.351 |
| error | 2 | plain | [success](error-O2-plain/record.json) | None/None | N/A |  | 7.969 | not observed |
| error | 2 | sub | [rejected](error-O2-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.781 | 0.848 |
| error | 2 | bcf | [success](error-O2-bcf/record.json) | None/None | False | {'bcf': 15} | 29.187 | 15.288 |
| error | 2 | bcf repeat | [success](error-O2-bcf-repeat/record.json) | None/None | True | {'bcf': 15} | 26.735 | 15.288 |
| error | 2 | sub-bcf | [rejected](error-O2-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.969 | 15.297 |
| error | 2 | fla | [success](error-O2-fla/record.json) | None/None | False | {'fla': 1} | 29.156 | 5.536 |
| error | 2 | fla repeat | [success](error-O2-fla-repeat/record.json) | None/None | True | {'fla': 1} | 26.829 | 5.536 |
| error | 2 | sub-fla | [rejected](error-O2-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.891 | 5.546 |
| error | 2 | bcf-fla | [success](error-O2-bcf-fla/record.json) | None/None | False | {'bcf': 15, 'fla': 1} | 29.219 | 45.342 |
| error | 2 | bcf-fla repeat | [success](error-O2-bcf-fla-repeat/record.json) | None/None | True | {'bcf': 15, 'fla': 1} | 26.641 | 45.342 |
| error | 2 | sub-bcf-fla | [rejected](error-O2-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.891 | 45.351 |
| error | 3 | plain | [success](error-O3-plain/record.json) | None/None | N/A |  | 8.031 | not observed |
| error | 3 | sub | [rejected](error-O3-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.875 | 0.848 |
| error | 3 | bcf | [success](error-O3-bcf/record.json) | None/None | False | {'bcf': 15} | 29.672 | 15.288 |
| error | 3 | bcf repeat | [success](error-O3-bcf-repeat/record.json) | None/None | True | {'bcf': 15} | 26.813 | 15.288 |
| error | 3 | sub-bcf | [rejected](error-O3-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.797 | 15.297 |
| error | 3 | fla | [success](error-O3-fla/record.json) | None/None | False | {'fla': 1} | 29.032 | 5.536 |
| error | 3 | fla repeat | [success](error-O3-fla-repeat/record.json) | None/None | True | {'fla': 1} | 26.719 | 5.536 |
| error | 3 | sub-fla | [rejected](error-O3-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.985 | 5.546 |
| error | 3 | bcf-fla | [success](error-O3-bcf-fla/record.json) | None/None | False | {'bcf': 15, 'fla': 1} | 29.516 | 45.342 |
| error | 3 | bcf-fla repeat | [success](error-O3-bcf-fla-repeat/record.json) | None/None | True | {'bcf': 15, 'fla': 1} | 26.765 | 45.342 |
| error | 3 | sub-bcf-fla | [rejected](error-O3-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.953 | 45.351 |
| method | 0 | plain | [success](method-O0-plain/record.json) | None/None | N/A |  | 7.985 | not observed |
| method | 0 | sub | [rejected](method-O0-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.875 | 1.264 |
| method | 0 | bcf | [success](method-O0-bcf/record.json) | None/None | False | {'bcf': 62} | 29.125 | 26.075 |
| method | 0 | bcf repeat | [success](method-O0-bcf-repeat/record.json) | None/None | True | {'bcf': 62} | 27.203 | 26.075 |
| method | 0 | sub-bcf | [rejected](method-O0-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.953 | 26.088 |
| method | 0 | fla | [success](method-O0-fla/record.json) | None/None | False | {'fla': 3} | 29.157 | 9.022 |
| method | 0 | fla repeat | [success](method-O0-fla-repeat/record.json) | None/None | True | {'fla': 3} | 26.766 | 9.022 |
| method | 0 | sub-fla | [rejected](method-O0-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.906 | 9.035 |
| method | 0 | bcf-fla | [rejected](method-O0-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.172 | 90.322 |
| method | 0 | sub-bcf-fla | [rejected](method-O0-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.14 | 90.335 |
| method | 1 | plain | [success](method-O1-plain/record.json) | None/None | N/A |  | 8.031 | not observed |
| method | 1 | sub | [rejected](method-O1-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.938 | 1.141 |
| method | 1 | bcf | [success](method-O1-bcf/record.json) | None/None | False | {'bcf': 49} | 29.078 | 20.763 |
| method | 1 | bcf repeat | [success](method-O1-bcf-repeat/record.json) | None/None | True | {'bcf': 49} | 26.844 | 20.763 |
| method | 1 | sub-bcf | [rejected](method-O1-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.954 | 20.776 |
| method | 1 | fla | [success](method-O1-fla/record.json) | None/None | False | {'fla': 3} | 29.453 | 7.988 |
| method | 1 | fla repeat | [success](method-O1-fla-repeat/record.json) | None/None | True | {'fla': 3} | 26.891 | 7.988 |
| method | 1 | sub-fla | [rejected](method-O1-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.063 | 8.0 |
| method | 1 | bcf-fla | [rejected](method-O1-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.047 | 69.895 |
| method | 1 | sub-bcf-fla | [rejected](method-O1-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.094 | 69.908 |
| method | 2 | plain | [success](method-O2-plain/record.json) | None/None | N/A |  | 8.015 | not observed |
| method | 2 | sub | [rejected](method-O2-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.844 | 1.129 |
| method | 2 | bcf | [success](method-O2-bcf/record.json) | None/None | False | {'bcf': 49} | 29.297 | 20.752 |
| method | 2 | bcf repeat | [success](method-O2-bcf-repeat/record.json) | None/None | True | {'bcf': 49} | 26.656 | 20.752 |
| method | 2 | sub-bcf | [rejected](method-O2-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.954 | 20.764 |
| method | 2 | fla | [success](method-O2-fla/record.json) | None/None | False | {'fla': 3} | 29.078 | 7.976 |
| method | 2 | fla repeat | [success](method-O2-fla-repeat/record.json) | None/None | True | {'fla': 3} | 26.89 | 7.976 |
| method | 2 | sub-fla | [rejected](method-O2-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.063 | 7.988 |
| method | 2 | bcf-fla | [rejected](method-O2-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.047 | 69.884 |
| method | 2 | sub-bcf-fla | [rejected](method-O2-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.969 | 69.896 |
| method | 3 | plain | [success](method-O3-plain/record.json) | None/None | N/A |  | 7.969 | not observed |
| method | 3 | sub | [rejected](method-O3-sub/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.062 | 1.129 |
| method | 3 | bcf | [success](method-O3-bcf/record.json) | None/None | False | {'bcf': 49} | 29.344 | 20.752 |
| method | 3 | bcf repeat | [success](method-O3-bcf-repeat/record.json) | None/None | True | {'bcf': 49} | 26.828 | 20.752 |
| method | 3 | sub-bcf | [rejected](method-O3-sub-bcf/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.922 | 20.764 |
| method | 3 | fla | [success](method-O3-fla/record.json) | None/None | False | {'fla': 3} | 29.422 | 7.976 |
| method | 3 | fla repeat | [success](method-O3-fla-repeat/record.json) | None/None | True | {'fla': 3} | 26.797 | 7.976 |
| method | 3 | sub-fla | [rejected](method-O3-sub-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 18.953 | 7.988 |
| method | 3 | bcf-fla | [rejected](method-O3-bcf-fla/record.json) | X11-CLI-OBF-007/ir-growth-or-size | N/A |  | 19.109 | 69.884 |
| method | 3 | sub-bcf-fla | [rejected](method-O3-sub-bcf-fla/record.json) | X11-CLI-OBF-008/zero-changed | N/A |  | 19.016 | 69.896 |

每个成功混淆项必须与同 O 的 plain stdout/stderr/exit 逐字相同；plain O1–O3 还与 O0 对比。拒绝不计成功。每个成功混淆项 repeat 必须命中且 EXE SHA 一致。

内部 IR 捕获是只读轮询，可能与写入/删除竞争，不能把最后观测的 partial 文件当作最终验证 IR；成功身份中的 source_ir/final_ir SHA 和计数更强。50×/64MiB/300s/1GiB 不变；OBS ratio 是 obfuscated.ll/input.ll 的文件字节比，未加 startup，不能等同产品全部最终增长判断。

plain.ll 是 plain CLI 显式 --emit-llvm 的辅助输出；拒绝项的 no_new_ir 指正式输出位置没有新 .ll，和内部观察副本不矛盾。反汇编为 llvm-objdump 原始 gzip、大小/摘要在 machine_code；若退回完整 EXE，包含 Runtime/身份差异，不能把整文件摘要不同独立当作 pass 生效。
