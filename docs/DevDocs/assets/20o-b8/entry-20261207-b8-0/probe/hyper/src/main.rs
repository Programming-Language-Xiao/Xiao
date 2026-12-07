use hyper::{Method, Request, Response, StatusCode, Version, client, server};

fn main() {
    let mut client = client::conn::http1::Builder::new();
    client.max_headers(64).max_buf_size(16_384);

    let mut server = server::conn::http1::Builder::new();
    server.max_headers(64).max_buf_size(16_384);
    server.keep_alive(true).pipeline_flush(false);

    let request = Request::builder()
        .version(Version::HTTP_11)
        .method(Method::GET)
        .uri("/hello")
        .header("host", "fixture.test")
        .body(())
        .unwrap();
    let response = Response::builder()
        .version(Version::HTTP_11)
        .status(StatusCode::OK)
        .body(b"hello")
        .unwrap();
    assert_eq!(request.uri().path(), "/hello");
    assert_eq!(*response.body(), b"hello");
    println!("hyper http1 client/server builders and messages");
}
