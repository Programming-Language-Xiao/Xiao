use actix_http::{Request, Response, StatusCode, h1};

fn main() {
    let _client = h1::ClientCodec::default();
    let _server = h1::Codec::default();

    let request = Request::new();
    let response = Response::build(StatusCode::OK).body("hello");
    assert_eq!(request.path(), "/");
    assert_eq!(response.status().as_u16(), 200);
    println!("actix-http http1 client/server codecs and messages");
}
