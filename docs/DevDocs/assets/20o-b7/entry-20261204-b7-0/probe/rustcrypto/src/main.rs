use chacha20poly1305::{ChaCha20Poly1305, KeyInit, aead::Aead};
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

fn main() {
    let digest = Sha256::digest(b"abc");
    assert_eq!(digest[..4], [0xba, 0x78, 0x16, 0xbf]);
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&[0x0b; 20]).unwrap();
    mac.update(b"Hi There");
    assert_eq!(mac.finalize().into_bytes()[..4], [0xb0, 0x34, 0x4c, 0x61]);

    let mut random = [0_u8; 32];
    getrandom::fill(&mut random).unwrap();

    let aead = ChaCha20Poly1305::new(&[0; 32].into());
    let frame = aead.encrypt(&[0; 12].into(), b"abc".as_ref()).unwrap();
    assert_eq!(aead.decrypt(&[0; 12].into(), frame.as_slice()).unwrap(), b"abc");
    println!("sha256=ok hmac_sha256_prefix=ok system_rng=ok aead_round_trip=ok");
}
