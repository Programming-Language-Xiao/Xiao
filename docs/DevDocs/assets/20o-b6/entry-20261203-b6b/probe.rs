//! 用 B6-0 原始解码器复核 DEFLATE 距离边界。

mod codec {
    include!("../entry-20261203-b6-0/probe/src/codec.rs");

    pub(super) fn decode(frame: &[u8], gzip: bool) -> Result<Vec<u8>, &'static str> {
        unpack(frame, gzip, MAX_PLAIN)
    }
}

#[test]
fn frozen_reference_matrix() {
    codec::run();
}

#[test]
fn invalid_distance_reports_data_error() {
    // 首个三字节匹配向前引用一个字节，此时尚无任何输出。
    let raw = [0x03, 0x02, 0x00];
    let plain = [0; 3];
    let mut gzip = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255];
    gzip.extend(raw);
    gzip.extend(crc32fast::hash(&plain).to_le_bytes());
    gzip.extend(3u32.to_le_bytes());

    let mut zlib = vec![0x78, 0x9c];
    zlib.extend(raw);
    zlib.extend(adler2::adler32_slice(&plain).to_be_bytes());

    let gzip = codec::decode(&gzip, true);
    let zlib = codec::decode(&zlib, false);
    println!("gzip {gzip:?}");
    println!("zlib {zlib:?}");
    let expected = "COMPRESSION_INVALID_DATA";
    assert_eq!([gzip, zlib], [Err(expected), Err(expected)]);
}
