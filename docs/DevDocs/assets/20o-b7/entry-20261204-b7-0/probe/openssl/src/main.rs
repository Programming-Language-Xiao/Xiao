use openssl::ssl::{SslContextBuilder, SslMethod, SslVerifyMode, SslVersion};

fn main() {
    let mut config = SslContextBuilder::new(SslMethod::tls_client()).unwrap();
    config.set_min_proto_version(Some(SslVersion::TLS1_3)).unwrap();
    config.set_max_proto_version(Some(SslVersion::TLS1_3)).unwrap();
    config.set_verify(SslVerifyMode::PEER);
    config.set_ciphersuites("TLS_AES_128_GCM_SHA256:TLS_AES_256_GCM_SHA384:TLS_CHACHA20_POLY1305_SHA256").unwrap();
    let _context = config.build();
    println!("openssl={} tls13_client_context=ok", openssl::version::version());
}
