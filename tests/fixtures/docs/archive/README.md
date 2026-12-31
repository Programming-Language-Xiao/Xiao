# 归档教程与 Python 互操作夹具

## 职责

教程源码和标准输出由驱动测试以双导入核对。Python 夹具包含 USTAR 末端记录填充和长路径、ZIP 的 Store/Deflate、签名数据描述符、时间戳字段、超过 1 MiB 的文件和展开比拒绝样本。运行 `python tests/fixtures/docs/archive/fixtures.py` 重建夹具。

## 对应阶段

[归档教程](../../../../docs/UseDocs/library/archive.md) · [实施记录](../../../../docs/DevDocs/26-archive.md)
