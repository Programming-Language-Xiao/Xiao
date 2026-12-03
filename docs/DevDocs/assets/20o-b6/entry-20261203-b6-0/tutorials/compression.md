# compression 教程草案

把四个字节压成一个 gzip 成员和一个 zlib 帧，再解压复原。`[int]` 中的每项为 0～255，适用于任意二进制数据。小样本可用 `hex.encode` 查看各个字节。示例显式传入压缩级别 6，支持区间为 0～9。

gzip 的魔数为 `1f8b`，固定 OS 字节为 `ff`。zlib 级别 6 的帧头为 `789c`。两个解压函数都只交付完整且校验通过的结果。示例最后用不足十字节的 gzip 头验证 `COMPRESSION_TRUNCATED`。 [互操作向量](../probe/vectors.tsv)

~~~xiao
import std.compression as codec
import std.hex as hex

original = [88, 105, 97, 111]
gz = codec.gzip_compress(original, 6)
zl = codec.zlib_compress(original, 6)
print(hex.encode([gz[0], gz[1], gz[9]]))
print(hex.encode(codec.gzip_decompress(gz)))
print(hex.encode([zl[0], zl[1]]))
print(hex.encode(codec.zlib_decompress(zl)))

try
    codec.gzip_decompress([31, 139, 8])
catch failure as Error
    print(error_code(failure))
~~~

用 UTF-8/LF 逐字核对 stdout，预期 stderr 为空且退出 0。B6D 将两种导入分别接入 VM 和受控原生 O0/O3。 [源码](../candidates/tests/fixtures/docs/compression/tutorial.xiao) · [输出黄金](../candidates/tests/fixtures/docs/compression/tutorial.stdout) · [运行矩阵](../tutorials.json)
