use hyper::{
    Request, Response, StatusCode,
    body::{Body, Bytes, Frame, SizeHint},
};
use std::{
    convert::Infallible,
    future::pending,
    io,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll},
    thread,
    time::{Duration, Instant},
};
use tokio::io::{AsyncRead, AsyncWrite, DuplexStream, ReadBuf};

// The transport is a bounded in-memory stream. It performs no socket operations.
struct Transport(DuplexStream);

impl hyper::rt::Read for Transport {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        mut out: hyper::rt::ReadBufCursor<'_>,
    ) -> Poll<io::Result<()>> {
        let mut scratch = [0; 4096];
        let size = out.remaining().min(scratch.len());
        let mut buffer = ReadBuf::new(&mut scratch[..size]);
        match Pin::new(&mut self.0).poll_read(cx, &mut buffer) {
            Poll::Ready(Ok(())) => {
                out.put_slice(buffer.filled());
                Poll::Ready(Ok(()))
            }
            Poll::Ready(Err(error)) => Poll::Ready(Err(error)),
            Poll::Pending => Poll::Pending,
        }
    }
}

impl hyper::rt::Write for Transport {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.0).poll_write(cx, bytes)
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_flush(cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_shutdown(cx)
    }
}

struct Empty;

impl Body for Empty {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        Poll::Ready(None)
    }
    fn is_end_stream(&self) -> bool {
        true
    }
    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(0)
    }
}

struct DropFlag(Arc<AtomicBool>);
impl Drop for DropFlag {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

fn main() {
    let owner = thread::current().id();
    let started = Instant::now();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    println!("executor_init_us={}", started.elapsed().as_micros());
    runtime.block_on(async {
        tokio::time::timeout(Duration::from_secs(2), async {
            let (client_io, server_io) = tokio::io::duplex(8192);
            let service = hyper::service::service_fn(
                move |request: Request<hyper::body::Incoming>| async move {
                    assert_eq!(thread::current().id(), owner);
                    assert_eq!(request.uri().path(), "/hello");
                    assert!(request.body().is_end_stream());
                    Ok::<_, Infallible>(
                        Response::builder()
                            .status(200)
                            .header("content-length", "0")
                            .body(Empty)
                            .unwrap(),
                    )
                },
            );
            let server = tokio::spawn(async move {
                hyper::server::conn::http1::Builder::new()
                    .keep_alive(false)
                    .max_headers(64)
                    .max_buf_size(16_384)
                    .serve_connection(Transport(server_io), service)
                    .await
                    .unwrap();
            });
            let (mut sender, connection) = hyper::client::conn::http1::Builder::new()
                .max_headers(64)
                .max_buf_size(16_384)
                .handshake::<_, Empty>(Transport(client_io))
                .await
                .unwrap();
            let client = tokio::spawn(async move {
                assert_eq!(thread::current().id(), owner);
                connection.await.unwrap();
            });
            let response = sender
                .send_request(
                    Request::builder()
                        .uri("/hello")
                        .header("host", "fixture.test")
                        .body(Empty)
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert!(response.body().is_end_stream());
            drop(sender);
            server.await.unwrap();
            client.await.unwrap();
            println!("canonical_exchange=ok same_owner_thread=true joined=2");
        })
        .await
        .unwrap();

        let dropped = Arc::new(AtomicBool::new(false));
        let marker = DropFlag(dropped.clone());
        let (ready, waiting) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(async move {
            let _marker = marker;
            ready.send(()).unwrap();
            pending::<()>().await;
        });
        waiting.await.unwrap();
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        assert!(dropped.load(Ordering::SeqCst));
        println!("pending_task_abort=joined drop_observed=true");
        assert!(hyper::header::HeaderValue::from_bytes(&[0]).is_err());
        assert!(hyper::header::HeaderValue::from_bytes(b"one\r\n").is_err());
        assert!(hyper::header::HeaderName::from_bytes(b"X Note").is_err());
        println!(
            "N08: typed HeaderValue rejects CRLF and NUL, HeaderName rejects space before any write"
        );
    });
    assert_eq!(thread::current().id(), owner);
    drop(runtime);
    println!("executor_dropped=true sockets=0");
}
