# 压缩模块

`std.compression` 与 `stdlib.compression` 解析到同一模块，登记为 `planned`。`gzip_compress`、`gzip_decompress` 处理单成员 gzip，`zlib_compress`、`zlib_decompress` 处理 32 KiB 窗口的单帧 zlib。输入借读 `[int]`，各元素取值 0～255。成功后调用者拥有独立的结果数组。 [规范源码](compression.xiao) · [冻结契约](../docs/DevDocs/20o-b6-0-freeze.md#四compression) · [教程草案](../docs/DevDocs/assets/20o-b6/entry-20261203-b6-0/tutorials/compression.md)
