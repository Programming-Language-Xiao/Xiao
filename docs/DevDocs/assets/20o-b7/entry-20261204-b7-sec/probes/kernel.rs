//! 用发布 Runtime 的公开 Rust 入口复核 AEAD 和 TLS。记录只含类别和状态。

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering::Relaxed};
use std::time::Duration;

use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::ServerCertVerifier;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::{CertificateError, Error, RootCertStore, ServerConfig, ServerConnection, version};
use xiao_intrinsics::{CAPABILITY_CLOCK, CAPABILITY_CRYPTO, CryptoOperation};
use xiao_runtime::crypto_intrinsics::{CryptoRequest, Failure};
use xiao_runtime::{ArrayHandle, RuntimeValue, time::TimeContext};

// B7-5 的公开测试夹具。仅在本进程内用作本地对端，不记录原字节。
const ROOT: &[u8] = include_bytes!(concat!(env!("B7_SEC_FIXTURES"), "/root.der"));
const CERT: &[u8] = include_bytes!(concat!(env!("B7_SEC_FIXTURES"), "/server.der"));
const KEY: &[u8] = include_bytes!(concat!(env!("B7_SEC_FIXTURES"), "/server-key.pk8"));
const TEST_NAME: &str = "server.xiao.test";
const WRONG_NAME: &str = "different.xiao.test";
const VALID: i64 = 1_796_428_800_000; // 2026-12-05 UTC
const EXPIRED: i64 = 1_803_859_200_000; // 2027-03-01 UTC
const BOTH: u64 = CAPABILITY_CLOCK | CAPABILITY_CRYPTO;

const FIXTURE_LEN: usize = 8179;
const FIXTURE_BYTE: u8 = 0xa5;
static OBSERVE_COPY: AtomicBool = AtomicBool::new(false);
static COPY_ALLOCATION: AtomicPtr<u8> = AtomicPtr::new(std::ptr::null_mut());
static NONZERO_AT_FREE: AtomicUsize = AtomicUsize::new(0);

struct FixtureAllocator;

#[global_allocator]
static ALLOCATOR: FixtureAllocator = FixtureAllocator;

unsafe impl GlobalAlloc for FixtureAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null()
            && OBSERVE_COPY.load(Relaxed)
            && layout.size() == FIXTURE_LEN
            && layout.align() == 1
        {
            // The probe initializes exactly this allocation, including unwritten capacity.
            unsafe { ptr.write_bytes(0, layout.size()) };
            COPY_ALLOCATION.store(ptr, Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if OBSERVE_COPY.load(Relaxed) && ptr == COPY_ALLOCATION.load(Relaxed) {
            // The synthetic allocation is live here. Never inspect allocator memory after free.
            let initialized = unsafe { std::slice::from_raw_parts(ptr, layout.size()) };
            NONZERO_AT_FREE.store(
                initialized.iter().filter(|&&b| b == FIXTURE_BYTE).count(),
                Relaxed,
            );
            COPY_ALLOCATION.store(std::ptr::null_mut(), Relaxed);
        }
        unsafe { System.dealloc(ptr, layout) };
    }
}

#[cfg(b7_log)]
struct CountingLogger;

#[cfg(b7_log)]
static CERTIFICATE_TRACE: AtomicUsize = AtomicUsize::new(0);

#[cfg(b7_log)]
impl log::Log for CountingLogger {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, event: &log::Record<'_>) {
        // Observe source location and level only. Never render or retain format arguments.
        if event.level() == log::Level::Trace
            && event.module_path() == Some("rustls::client::tls13")
            && event.line() == Some(1178)
        {
            CERTIFICATE_TRACE.fetch_add(1, Relaxed);
        }
    }

    fn flush(&self) {}
}

struct Runner {
    request: CryptoRequest,
    clock: Arc<TimeContext>,
}

impl Runner {
    fn new(wall: i64) -> Self {
        Self {
            request: CryptoRequest::default(),
            clock: Arc::new(TimeContext::fixed(wall, 0)),
        }
    }

    fn call(
        &self,
        op: CryptoOperation,
        args: &[&RuntimeValue],
    ) -> Result<RuntimeValue, Failure<()>> {
        self.request
            .execute(op, args, BOTH, Arc::clone(&self.clock), || Ok(()))
    }

    fn ok(&self, op: CryptoOperation, args: &[&RuntimeValue]) -> RuntimeValue {
        self.call(op, args)
            .ok()
            .expect("expected operation success")
    }

    fn rejected(&self, op: CryptoOperation, args: &[&RuntimeValue], code: &str) {
        let Err(Failure::Runtime(error)) = self.call(op, args) else {
            panic!("expected operation rejection");
        };
        assert_eq!(error.code(), code);
    }
}

fn text(value: &str) -> RuntimeValue {
    RuntimeValue::new_string(value).ok().expect("test text")
}

fn input(bytes: &[u8]) -> RuntimeValue {
    let items = bytes
        .iter()
        .map(|b| RuntimeValue::Int(i64::from(*b)))
        .collect();
    RuntimeValue::Array(ArrayHandle::new(items).ok().expect("test input"))
}

fn bytes(value: &RuntimeValue) -> Vec<u8> {
    let RuntimeValue::Array(array) = value else {
        panic!("expected byte array")
    };
    array
        .with_elements(|items| {
            items
                .iter()
                .map(|value| match value {
                    RuntimeValue::Int(byte) => u8::try_from(*byte).expect("byte range"),
                    _ => panic!("expected int"),
                })
                .collect()
        })
        .ok()
        .expect("borrow byte array")
}

fn scratch_cleanup() {
    use CryptoOperation::*;
    let runtime = Runner::new(VALID);
    let algorithm = text("sha256");
    let payload = input(&[FIXTURE_BYTE; FIXTURE_LEN]);
    let secret = runtime.ok(CsprngRead, &[&RuntimeValue::Int(32)]);
    let tag = runtime.ok(HmacSign, &[&algorithm, &secret, &payload]);
    for (op, args, name) in [
        (HashDigest, &[&algorithm, &payload][..], "hash.digest"),
        (
            HashHexDigest,
            &[&algorithm, &payload][..],
            "hash.hex_digest",
        ),
        (HmacSign, &[&algorithm, &secret, &payload][..], "hmac.sign"),
        (
            HmacVerify,
            &[&algorithm, &secret, &payload, &tag][..],
            "hmac.verify",
        ),
    ] {
        for cancel in [false, true] {
            NONZERO_AT_FREE.store(0, Relaxed);
            OBSERVE_COPY.store(true, Relaxed);
            let mut checks_after_allocation = 0;
            let result =
                runtime
                    .request
                    .execute(op, args, BOTH, Arc::clone(&runtime.clock), || {
                        if cancel && !COPY_ALLOCATION.load(Relaxed).is_null() {
                            checks_after_allocation += 1;
                            if checks_after_allocation == 2 {
                                return Err(());
                            }
                        }
                        Ok(())
                    });
            OBSERVE_COPY.store(false, Relaxed);
            assert!(COPY_ALLOCATION.load(Relaxed).is_null());
            if cancel {
                assert!(matches!(result, Err(Failure::Interrupted(()))));
            } else {
                assert!(result.is_ok());
            }
            let expected = if cancel { 1024 } else { FIXTURE_LEN };
            assert_eq!(NONZERO_AT_FREE.load(Relaxed), expected);
            println!(
                "{name}: synthetic bytes still present before free={expected} interrupted={cancel}"
            );
        }
    }
    runtime.ok(CsprngDestroy, &[&secret]);
}

fn aead() {
    use CryptoOperation::*;
    let runtime = Runner::new(VALID);
    let key = runtime.ok(AeadNewKey, &[&text("auto")]);
    let payload = input(b"B7-SEC fixture");
    let ad = input(b"local probe");
    let frame1 = runtime.ok(AeadSeal, &[&key, &payload, &ad]);
    let frame2 = runtime.ok(AeadSeal, &[&key, &payload, &ad]);
    let original = bytes(&frame1);
    let next = bytes(&frame2);
    assert!(original[..8] == next[..8] && original[8..12] != next[8..12]);
    assert!(u32::from_be_bytes(original[8..12].try_into().unwrap()) == 0);
    assert!(u32::from_be_bytes(next[8..12].try_into().unwrap()) == 1);
    for index in [0, 12, original.len() - 1] {
        let mut changed = original.clone();
        changed[index] ^= 1;
        runtime.rejected(AeadOpen, &[&key, &input(&changed), &ad], "AEAD_AUTH_FAILED");
    }
    runtime.rejected(
        AeadOpen,
        &[&key, &frame1, &input(b"other context")],
        "AEAD_AUTH_FAILED",
    );
    for frame in [&frame1, &frame2, &frame1] {
        assert!(bytes(&runtime.ok(AeadOpen, &[&key, frame, &ad])) == bytes(&payload));
    }
    let caller = runtime.ok(AeadNewKey, &[&text("caller")]);
    let current = [1_u8; 12];
    let mut higher = current;
    higher[11] += 1;
    runtime.ok(
        AeadSealWithNonce,
        &[&caller, &input(&current), &payload, &ad],
    );
    runtime.rejected(
        AeadSealWithNonce,
        &[&caller, &input(&current), &payload, &ad],
        "AEAD_NONCE_ORDER",
    );
    runtime.rejected(
        AeadSealWithNonce,
        &[&caller, &input(&[0; 12]), &payload, &ad],
        "AEAD_NONCE_ORDER",
    );
    runtime.ok(
        AeadSealWithNonce,
        &[&caller, &input(&higher), &payload, &ad],
    );
    runtime.ok(AeadDestroy, &[&caller]);
    runtime.ok(AeadDestroy, &[&key]);
    println!(
        "AEAD: auto counter increases; nonce/ciphertext/tag/AD changes rejected; valid replay accepted; caller frontier enforced"
    );
}

fn verifier() -> Arc<WebPkiServerVerifier> {
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from(ROOT))
        .ok()
        .expect("fixture root");
    WebPkiServerVerifier::builder_with_provider(
        Arc::new(roots),
        Arc::new(rustls::crypto::ring::default_provider()),
    )
    .build()
    .ok()
    .expect("fixture verifier")
}

fn verify_fixture(
    verifier: &WebPkiServerVerifier,
    name: &'static str,
    ms: i64,
) -> Result<(), Error> {
    verifier
        .verify_server_cert(
            &CertificateDer::from(CERT),
            &[],
            &ServerName::try_from(name).unwrap(),
            &[],
            UnixTime::since_unix_epoch(Duration::from_millis(ms as u64)),
        )
        .map(|_| ())
}

fn server(tls12: bool) -> ServerConnection {
    let protocol = if tls12 {
        &version::TLS12
    } else {
        &version::TLS13
    };
    let config =
        ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_protocol_versions(&[protocol])
            .ok()
            .expect("fixture protocol")
            .with_no_client_auth()
            .with_single_cert(
                vec![CertificateDer::from(CERT)],
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(KEY)),
            )
            .ok()
            .expect("fixture identity");
    ServerConnection::new(Arc::new(config))
        .ok()
        .expect("fixture server")
}

fn production_reject(name: &str, wall: i64, tls12: bool, label: &str) {
    use CryptoOperation::*;
    let runtime = Runner::new(wall);
    let session = runtime.ok(
        TlsClient,
        &[&text(name), &text(""), &RuntimeValue::Int(10_000)],
    );
    let max = RuntimeValue::Int(16_384);
    let mut peer = server(tls12);
    for _ in 0..8 {
        let outgoing = bytes(&runtime.ok(TlsTakeOutput, &[&session, &max]));
        assert!(!outgoing.is_empty());
        let mut source = Cursor::new(outgoing);
        while source.position() < source.get_ref().len() as u64 {
            assert!(
                peer.read_tls(&mut source)
                    .ok()
                    .expect("fixture ClientHello")
                    > 0
            );
        }
        let peer_accepts_offer = peer.process_new_packets().is_ok();
        assert_eq!(peer_accepts_offer, !tls12);
        let mut incoming = Vec::new();
        while peer.wants_write() {
            assert!(
                peer.write_tls(&mut incoming)
                    .ok()
                    .expect("fixture response")
                    > 0
            );
        }
        assert!((1..=16_384).contains(&incoming.len()));
        match runtime.call(TlsFeed, &[&session, &input(&incoming)]) {
            Err(Failure::Runtime(error)) => {
                assert_eq!(error.code(), "TLS_FAILED");
                assert!(runtime.ok(TlsState, &[&session]).display_text().unwrap() == "failed");
                runtime.rejected(TlsRead, &[&session, &max], "TLS_STATE");
                runtime.rejected(TlsTakeOutput, &[&session, &max], "TLS_STATE");
                runtime.ok(TlsDestroy, &[&session]);
                println!("TLS {label}: TLS_FAILED, failed, no readable output");
                return;
            }
            Ok(phase) => assert!(phase.display_text().unwrap() == "handshaking"),
            _ => panic!("unexpected interruption"),
        }
    }
    panic!("fixture did not reach rejection");
}

fn tls() {
    let verifier = verifier();
    assert!(verify_fixture(&verifier, TEST_NAME, VALID).is_ok());
    assert!(matches!(
        verify_fixture(&verifier, WRONG_NAME, VALID),
        Err(Error::InvalidCertificate(
            CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. }
        ))
    ));
    assert!(matches!(
        verify_fixture(&verifier, TEST_NAME, EXPIRED),
        Err(Error::InvalidCertificate(
            CertificateError::Expired | CertificateError::ExpiredContext { .. }
        ))
    ));
    println!(
        "TLS reference: test root accepts positive control and distinguishes wrong SAN and expiry"
    );
    production_reject(TEST_NAME, VALID, false, "untrusted fixture CA");
    production_reject(
        WRONG_NAME,
        VALID,
        false,
        "wrong SAN with untrusted fixture CA",
    );
    production_reject(
        TEST_NAME,
        EXPIRED,
        false,
        "expired certificate with untrusted fixture CA",
    );
    production_reject(TEST_NAME, VALID, true, "TLS 1.2-only peer");
}

fn main() {
    assert!(!xiao_runtime::test_failpoints_enabled());
    #[cfg(b7_log)]
    {
        log::set_logger(&CountingLogger)
            .ok()
            .expect("counting logger");
        log::set_max_level(log::LevelFilter::Trace);
    }
    scratch_cleanup();
    aead();
    tls();
    #[cfg(b7_log)]
    {
        assert!(CERTIFICATE_TRACE.load(Relaxed) > 0);
        println!(
            "TLS merged graph: certificate trace reached before failure; format arguments discarded"
        );
    }
}
