use ring::{aead, digest, hmac, rand::{SecureRandom, SystemRandom}};
use rustls::{ClientConfig, ClientConnection, RootCertStore, client::Resumption, crypto::ring as provider};
use std::sync::Arc;
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

fn bytes(hex: &str) -> Vec<u8> {
    if hex == "-" {
        return Vec::new();
    }
    hex.as_bytes().chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn vectors() {
    let mut counts = [0; 3];
    for row in include_str!("../../../vectors/known-answer.tsv").lines().skip(1) {
        let columns: Vec<_> = row.split('\t').collect();
        let [kind, algorithm, input, key, nonce, ad, expected] = columns[..] else {
            panic!("invalid test vector");
        };
        let input = bytes(input);
        let expected = bytes(expected);
        match kind {
            "hash" => {
                let algorithm = match algorithm {
                    "sha256" => &digest::SHA256,
                    "sha384" => &digest::SHA384,
                    "sha512" => &digest::SHA512,
                    _ => panic!("unknown digest vector"),
                };
                assert!(digest::digest(algorithm, &input).as_ref() == expected);
                counts[0] += 1;
            }
            "hmac" => {
                let (algorithm, expected_len) = match algorithm {
                    "sha256" => (hmac::HMAC_SHA256, 32),
                    "sha384" => (hmac::HMAC_SHA384, 48),
                    "sha512" => (hmac::HMAC_SHA512, 64),
                    _ => panic!("unknown HMAC vector"),
                };
                let key = hmac::Key::new(algorithm, &bytes(key));
                let tag = hmac::sign(&key, &input);
                assert!(tag.as_ref().len() == expected_len && expected.len() == expected_len);
                assert!(bool::from(tag.as_ref().ct_eq(&expected)));
                counts[1] += 1;
            }
            "aead" => {
                let key = aead::LessSafeKey::new(aead::UnboundKey::new(&aead::CHACHA20_POLY1305, &bytes(key)).unwrap());
                let nonce = bytes(nonce).try_into().unwrap();
                let ad = bytes(ad);
                let mut data = input.clone();
                key.seal_in_place_append_tag(aead::Nonce::assume_unique_for_key(nonce), aead::Aad::from(&ad), &mut data).unwrap();
                assert!(data == expected);
                let mut changed = data.clone();
                *changed.last_mut().unwrap() ^= 1;
                assert!(key.open_in_place(aead::Nonce::assume_unique_for_key(nonce), aead::Aad::from(&ad), &mut changed).is_err());
                assert!(key.open_in_place(aead::Nonce::assume_unique_for_key(nonce), aead::Aad::from(&ad), &mut data).unwrap() == input);
                counts[2] += 1;
            }
            _ => panic!("unknown vector kind"),
        }
    }
    assert_eq!(counts, [3, 3, 1]);
    println!("nist_sha=3 rfc4231_hmac=3 rfc8439_aead=1 modified_tag_rejected=1");
}

fn tls_client_hello() {
    let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let mut crypto = provider::default_provider();
    crypto.cipher_suites = vec![provider::cipher_suite::TLS13_AES_128_GCM_SHA256,
        provider::cipher_suite::TLS13_AES_256_GCM_SHA384,
        provider::cipher_suite::TLS13_CHACHA20_POLY1305_SHA256];
    crypto.kx_groups = vec![provider::kx_group::X25519, provider::kx_group::SECP256R1];
    let mut config = ClientConfig::builder_with_provider(Arc::new(crypto))
        .with_protocol_versions(&[&rustls::version::TLS13]).unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.resumption = Resumption::disabled();
    config.enable_early_data = false;
    let mut client = ClientConnection::new(Arc::new(config), "example.com".try_into().unwrap()).unwrap();
    let mut outbound = Vec::new();
    assert!(client.write_tls(&mut outbound).unwrap() > 0);
    assert!(client.is_handshaking());
    println!("tls13_client_hello=ok");
}

fn main() {
    vectors();
    let mut random = Zeroizing::new([0u8; 32]);
    SystemRandom::new().fill(random.as_mut()).unwrap();
    println!("system_rng=ok");
    tls_client_hello();
}
