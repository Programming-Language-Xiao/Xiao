use actix_http::h1::{ClientCodec, Codec, Message};
use bytes::BytesMut;
use std::thread;
use tokio_util::codec::Decoder;

fn main() {
    if std::env::args().any(|arg| arg == "--without-runtime") {
        let _codec = Codec::default();
        return;
    }
    let owner = thread::current().id();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    let local = tokio::task::LocalSet::new();
    local.block_on(&runtime, async {
        let mut server = Codec::default();
        let mut client = ClientCodec::default();
        let mut request = BytesMut::from(&b"GET /hello HTTP/1.1\r\nHost: fixture.test\r\n\r\n"[..]);
        let Some(Message::Item(parsed)) = server.decode(&mut request).unwrap() else {
            panic!("ordinary request head expected");
        };
        assert_eq!(parsed.path(), "/hello");
        assert!(request.is_empty());
        let mut response = BytesMut::from(&b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n"[..]);
        let parsed = client.decode(&mut response).unwrap().unwrap();
        assert_eq!(parsed.status.as_u16(), 200);
        assert!(response.is_empty());
        assert_eq!(thread::current().id(), owner);
        println!("canonical_codec_heads=ok localset=true same_owner_thread=true");
    });
    drop(local);
    drop(runtime);
    println!("localset_and_executor_dropped=true");
}
