# 归档教程与 Python 互操作夹具

## 职责

教程源码和标准输出由驱动测试以双导入核对。Python 夹具由 `fixtures.py` 在固定输入下确定性重建：

- `python.tar`、`python.zip`：USTAR 末端记录填充和长路径、带签名数据描述符的 ZIP、时间戳额外字段与注释。
- `python-large.zip`、`python-ratio.zip`：超过 1 MiB 的可流式展开样本和展开比拒绝样本。
- `python-empty.tar`、`python-empty.zip`：仅结束块与记录填充的空 USTAR、空经典 ZIP。
- `python-nested.tar`、`python-nested.zip`：嵌套目录、Unicode 名称、USTAR `prefix/name` 拆分、Store/Deflate 混合、时间戳额外字段与条目/整包注释。
- `python-store.zip`：仅 Store 的目录、空文件与 Unicode 名称。

运行时测试以内存与文件入口读取上述样本；`python_reads_runtime_output`（需 `XIAO_ARCHIVE_PYTHON`）让 Python `tarfile`/`zipfile` 反向核对运行时写出的 USTAR 与 ZIP，覆盖嵌套目录、长路径前缀、Unicode、空文件和确定性。

## 重建与摘要

在仓库根执行 `python tests/fixtures/docs/archive/fixtures.py` 重建夹具；Windows Python 3.12.10 与 WSL Ubuntu 26.04 Python 3.14.4 生成的字节一致。固定摘要（SHA-256）：

```text
84ff92691f909a05b224e1c56abb4864f01b4f8e3c854e4bb4c7baf1d3f6d652  python-empty.tar
8739c76e681f900923b900c9df0ef75cf421d39cabb54650c4b9ad19b6a76d85  python-empty.zip
91853f19d4b5d80511931e70123a4ecaee4c62c77cb6cbf2f8ee66643722bcf3  python-large.zip
a38f6da4b34414b3ab673ce71d11b81139db2d5697d510596391ea2697d4c171  python-nested.tar
6196d345bacd8532cea1c60834f416b3bf71ebe585ab51dc995117f0d4c20373  python-nested.zip
bce6d4f18c95ce50b134acff1d372bf19d7ac9bfe3259e4a94036862048e9785  python-ratio.zip
c2340ad0e0783ecb090a3d3f5cc670b1b9807c71f43f4b84d23a6561d9d53a62  python-store.zip
83b275c3fcdc4b866cdbf00d4117854a179ccf9c22219fe604006737d6dc212c  python.tar
f27a714f7e86cefd7fe755670204ab7b67e88d9d984000a1a9f8ce2b25b3f8ce  python.zip
```

## 对应阶段

[归档教程](../../../../docs/UseDocs/library/archive.md) · [实施记录](../../../../docs/DevDocs/26-archive.md)
