use std::io::Read;

use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress, Status};

const CHUNK: usize = 4096;
const MAX_PLAIN: usize = 1048576;
const MAX_FRAME: usize = 1114112;
const INVALID: &str = "COMPRESSION_INVALID_DATA";
const TRUNCATED: &str = "COMPRESSION_TRUNCATED";
const CHECKSUM: &str = "COMPRESSION_CHECKSUM_MISMATCH";
const LIMIT: &str = "COMPRESSION_LIMIT_EXCEEDED";
const EXTRA: &str = "COMPRESSION_TRAILING_DATA";
const DICTIONARY: &str = "COMPRESSION_DICTIONARY_REQUIRED";
const WINDOW: &str = "COMPRESSION_UNSUPPORTED_WINDOW";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Vec<u8> {
    text.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn pack(plain: &[u8], level: u32, gzip: bool) -> Vec<u8> {
    let mut frame = if gzip {
        let xfl = match level {
            1 => 4,
            9 => 2,
            _ => 0,
        };
        vec![31, 139, 8, 0, 0, 0, 0, 0, xfl, 255]
    } else {
        let base: u8 = match level {
            0..=1 => 0,
            2..=5 => 64,
            6 => 128,
            _ => 192,
        };
        let check = (31 - ((0x7800 + u16::from(base)) % 31)) % 31;
        vec![0x78, base + check as u8]
    };
    let mut compressor = Compress::new(Compression::new(level), false);
    let mut scratch = [0; CHUNK];
    for mut input in plain.chunks(CHUNK) {
        while !input.is_empty() {
            let before = (compressor.total_in(), compressor.total_out());
            compressor
                .compress(input, &mut scratch, FlushCompress::None)
                .unwrap();
            let consumed = (compressor.total_in() - before.0) as usize;
            let produced = (compressor.total_out() - before.1) as usize;
            assert!(consumed + produced > 0);
            assert!(frame.len() + produced + 8 <= MAX_FRAME);
            frame.extend_from_slice(&scratch[..produced]);
            input = &input[consumed..];
        }
    }
    loop {
        let before = compressor.total_out();
        let status = compressor
            .compress(&[], &mut scratch, FlushCompress::Finish)
            .unwrap();
        let produced = (compressor.total_out() - before) as usize;
        assert!(frame.len() + produced + 8 <= MAX_FRAME);
        frame.extend_from_slice(&scratch[..produced]);
        if status == Status::StreamEnd {
            break;
        }
        assert!(produced > 0);
    }
    if gzip {
        frame.extend(crc32fast::hash(plain).to_le_bytes());
        frame.extend((plain.len() as u32).to_le_bytes());
    } else {
        frame.extend(adler2::adler32_slice(plain).to_be_bytes());
    }
    frame
}

fn payload_start(frame: &[u8], gzip: bool) -> Result<usize, &'static str> {
    if !gzip {
        let header = frame.get(..2).ok_or(TRUNCATED)?;
        let (method, flags) = (header[0], header[1]);
        if method & 15 != 8 || method >> 4 > 7 || u16::from_be_bytes([method, flags]) % 31 != 0 {
            return Err(INVALID);
        }
        if flags & 32 != 0 {
            frame.get(..6).ok_or(TRUNCATED)?;
            return Err(DICTIONARY);
        }
        if method >> 4 != 7 {
            return Err(WINDOW);
        }
        return Ok(2);
    }
    let header = frame.get(..10).ok_or(TRUNCATED)?;
    if header[..3] != [31, 139, 8] || header[3] & 0xe0 != 0 {
        return Err(INVALID);
    }
    let flags = header[3];
    let mut start = 10;
    if flags & 4 != 0 {
        let length = u16::from_le_bytes(frame.get(10..12).ok_or(TRUNCATED)?.try_into().unwrap());
        start = 12 + usize::from(length);
        frame.get(..start).ok_or(TRUNCATED)?;
    }
    for bit in [8, 16] {
        if flags & bit != 0 {
            start += frame[start..]
                .iter()
                .position(|byte| *byte == 0)
                .ok_or(TRUNCATED)?
                + 1;
        }
    }
    if flags & 2 != 0 {
        let expected = u16::from_le_bytes(
            frame
                .get(start..start + 2)
                .ok_or(TRUNCATED)?
                .try_into()
                .unwrap(),
        );
        if crc32fast::hash(&frame[..start]) as u16 != expected {
            return Err(CHECKSUM);
        }
        start += 2;
    }
    Ok(start)
}

fn unpack(frame: &[u8], gzip: bool, limit: usize) -> Result<Vec<u8>, &'static str> {
    if frame.len() > MAX_FRAME {
        return Err(LIMIT);
    }
    let mut pos = payload_start(frame, gzip)?;
    let mut decoder = Decompress::new(false);
    let mut result = Vec::new();
    let mut scratch = [0; CHUNK];
    loop {
        let end = frame.len().min(pos + CHUNK);
        let size = CHUNK.min(limit - result.len() + 1);
        let before = (decoder.total_in(), decoder.total_out());
        let status = decoder
            .decompress(
                &frame[pos..end],
                &mut scratch[..size],
                FlushDecompress::None,
            )
            .map_err(|_| INVALID)?;
        let consumed = (decoder.total_in() - before.0) as usize;
        let produced = (decoder.total_out() - before.1) as usize;
        if produced > limit - result.len() {
            return Err(LIMIT);
        }
        result.extend_from_slice(&scratch[..produced]);
        pos += consumed;
        if status == Status::StreamEnd {
            break;
        }
        if consumed + produced == 0 {
            return Err(if end == frame.len() {
                TRUNCATED
            } else {
                INVALID
            });
        }
    }
    let trailer = if gzip { 8 } else { 4 };
    let footer = frame.get(pos..pos + trailer).ok_or(TRUNCATED)?;
    let valid = if gzip {
        crc32fast::hash(&result).to_le_bytes() == footer[..4]
            && (result.len() as u32).to_le_bytes() == footer[4..]
    } else {
        adler2::adler32_slice(&result).to_be_bytes() == footer
    };
    if !valid {
        return Err(CHECKSUM);
    }
    if frame.len() != pos + trailer {
        return Err(EXTRA);
    }
    Ok(result)
}

fn random_bytes(length: usize) -> Vec<u8> {
    let mut state = 0x891a40c3_d40a79d9_u64;
    (0..length)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 56) as u8
        })
        .collect()
}

pub fn run() {
    for line in include_str!("../vectors.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let mut fields = line.split('\t');
        let label = fields.next().unwrap();
        let format = fields.next().unwrap();
        let bytes = unhex(fields.next().unwrap());
        let expected = fields.next().unwrap();
        let result = match unpack(&bytes, format == "gzip", MAX_PLAIN) {
            Ok(plain) => format!("ok:{}", hex(&plain)),
            Err(error) => error.to_owned(),
        };
        assert_eq!(result, expected, "{label}");
        println!("V|codec|vector|{label} {format} {result}");
        if label == "zlib-small-window" {
            let mut compatible = Vec::new();
            flate2::read::ZlibDecoder::new(bytes.as_slice())
                .read_to_end(&mut compatible)
                .unwrap();
            println!("V|codec|host-window-9|{}", hex(&compatible));
        }
        if label == "gzip-second-member" {
            let mut compatible = Vec::new();
            flate2::read::MultiGzDecoder::new(bytes.as_slice())
                .read_to_end(&mut compatible)
                .unwrap();
            println!("V|codec|host-multi-gzip|{}", hex(&compatible));
        }
    }
    for level in 0..=9 {
        for (gzip, format) in [(true, "gzip"), (false, "zlib")] {
            let compressed = pack(b"Xiao", level, gzip);
            assert_eq!(unpack(&compressed, gzip, MAX_PLAIN).unwrap(), b"Xiao");
            println!("V|codec|packed|{format} {level} {}", hex(&compressed));
        }
    }
    for (gzip, format) in [(true, "gzip"), (false, "zlib")] {
        let body = vec![0; MAX_PLAIN + 1];
        let at = pack(&body[..MAX_PLAIN], 6, gzip);
        assert_eq!(unpack(&at, gzip, MAX_PLAIN).unwrap().len(), MAX_PLAIN);
        let over = pack(&body, 6, gzip);
        assert_eq!(unpack(&over, gzip, MAX_PLAIN), Err(LIMIT));
        println!(
            "V|codec|expansion-bound|{format} {} {} {LIMIT}",
            at.len(),
            over.len()
        );
        assert_eq!(unpack(&vec![0; MAX_FRAME + 1], gzip, MAX_PLAIN), Err(LIMIT));
        let mut damaged = over;
        *damaged.last_mut().unwrap() ^= 1;
        assert_eq!(unpack(&damaged, gzip, MAX_PLAIN), Err(LIMIT));
        let mut rejected = 0;
        let base = pack(b"Xiao tools fixture", 6, gzip);
        let random = random_bytes(2048 * 3);
        for mutation in random.chunks_exact(3) {
            let mut case = base.clone();
            let index = usize::from(mutation[0]) % case.len();
            case[index] ^= mutation[1] | 1;
            if mutation[2] % 4 == 0 {
                case.truncate(usize::from(mutation[2]) % base.len());
            }
            if let Ok(plain) = unpack(&case, gzip, CHUNK) {
                assert_eq!(plain, b"Xiao tools fixture");
            } else {
                rejected += 1;
            }
        }
        println!("V|codec|bounded-fuzz|{format} 2048 {rejected}");
    }
    for length in [262144, 524288, 1048576] {
        let plain = random_bytes(length);
        let start = std::time::Instant::now();
        let packed = pack(&plain, 6, true);
        let compress = start.elapsed().as_nanos();
        let start = std::time::Instant::now();
        assert_eq!(unpack(&packed, true, MAX_PLAIN).unwrap(), plain);
        let decompress = start.elapsed().as_nanos();
        println!(
            "V|codec|incompressible|{length} {} {:08x}",
            packed.len(),
            crc32fast::hash(&packed)
        );
        println!("M|codec|incompressible|{length} {compress} {decompress} ns");
    }
}
