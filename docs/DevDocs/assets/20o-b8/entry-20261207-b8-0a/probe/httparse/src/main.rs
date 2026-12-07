use httparse::{EMPTY_HEADER, Error, ParserConfig, Request, Response, Status, parse_chunk_size};

fn main() {
    let config = ParserConfig::default();
    let head = b"GET /hello HTTP/1.1\r\nHost: fixture.test\r\nX-Note: one\r\nX-Note: two\r\n\r\n";
    let mut fields = [EMPTY_HEADER; 64];
    let mut request = Request::new(&mut fields);
    assert_eq!(
        config.parse_request(&mut request, head),
        Ok(Status::Complete(head.len()))
    );
    assert_eq!(request.method, Some("GET"));
    assert_eq!(request.path, Some("/hello"));
    assert_eq!(request.version, Some(1));
    assert_eq!(request.headers.len(), 3);
    assert_eq!(request.headers[1].value, b"one");
    assert_eq!(request.headers[2].value, b"two");
    println!(
        "request: borrowed fields=3 ordered=true offset={}",
        head.len()
    );

    let response_wire = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello";
    let mut fields = [EMPTY_HEADER; 64];
    let mut response = Response::new(&mut fields);
    let Status::Complete(offset) = config.parse_response(&mut response, response_wire).unwrap()
    else {
        panic!("complete ordinary response expected");
    };
    assert_eq!(response.code, Some(200));
    assert_eq!(&response_wire[offset..], b"hello");
    println!("response: head_offset={offset} caller_owned_body=5");

    let mut fields = [EMPTY_HEADER; 64];
    let mut legacy = Request::new(&mut fields);
    let legacy_wire = b"GET /hello HTTP/1.0\r\nHost: fixture.test\r\n\r\n";
    assert_eq!(
        config.parse_request(&mut legacy, legacy_wire),
        Ok(Status::Complete(legacy_wire.len()))
    );
    assert_eq!(legacy.version, Some(0));
    println!("N06: standard HTTP/1.0 head exposes version 0 to caller policy");

    // N05: harmless fields demonstrate the capacity error at the parser boundary.
    let mut many_fields = b"GET / HTTP/1.1\r\nHost: fixture.test\r\n".to_vec();
    for index in 0..64 {
        many_fields.extend_from_slice(format!("X-Note-{index}: yes\r\n").as_bytes());
    }
    many_fields.extend_from_slice(b"\r\n");
    let mut fields = [EMPTY_HEADER; 64];
    assert_eq!(
        config.parse_request(&mut Request::new(&mut fields), &many_fields),
        Err(Error::TooManyHeaders)
    );
    println!("N05: TooManyHeaders with 65 ordinary fields and capacity 64");

    // N07: a prefix of a single ordinary message cannot complete a header.
    let mut fields = [EMPTY_HEADER; 64];
    assert_eq!(
        config.parse_request(&mut Request::new(&mut fields), &head[..head.len() - 2]),
        Ok(Status::Partial)
    );
    println!("N07: incomplete ordinary head -> Partial; transport owns EOF and publication");

    // The chunk-size API only supplies the next size and consumed-byte count.
    assert_eq!(parse_chunk_size(b"5\r\n"), Ok(Status::Complete((3, 5))));
    assert_eq!(parse_chunk_size(b"0\r\n"), Ok(Status::Complete((3, 0))));
    assert_eq!(parse_chunk_size(b"5\r"), Ok(Status::Partial));
    println!("ordinary chunk sizes: 5, 0; incomplete size -> Partial");
}
