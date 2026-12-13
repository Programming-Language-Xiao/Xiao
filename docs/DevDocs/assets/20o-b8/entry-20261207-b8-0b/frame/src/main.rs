use b8b_frame::{Code, Connection, End, Framing, Phase, Role, send};
use std::cell::Cell;
use std::io::{self, Write};

const REQUEST: Role = Role::Request;
const RESPONSE: Role = Role::Response {
    head_request: false,
};
const HEAD: Role = Role::Response { head_request: true };
const REQ: &str = "POST / HTTP/1.1\r\nHost: fixture.test\r\n";
const RES: &str = "HTTP/1.1 200 OK\r\n";
const FIXED: &str = "HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\n";
const CHUNKED: &str = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n";

struct Close<'a>(&'a Cell<usize>);

impl Drop for Close<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

fn reject(
    id: &str,
    case: &str,
    role: Role,
    input: &[u8],
    end: End,
    expected: (Phase, Code, usize),
) {
    let closed = Cell::new(0);
    let mut connection = Connection::new(role, Close(&closed));
    let (phase, code, entries) = expected;
    let mut error = None;
    for step in input.chunks(257) {
        if let Err(failure) = connection.feed(step) {
            error = Some(failure);
            break;
        }
    }
    let failure = error.unwrap_or_else(|| connection.publish(end).unwrap_err());
    assert_eq!((failure.phase, failure.code), (phase, code), "{id}/{case}");
    assert!(connection.is_closed());
    assert_eq!(closed.get(), 1);
    assert_eq!(connection.staged_bytes(), 0);
    assert_eq!(connection.authority_entries(), entries);
    assert_eq!(connection.publish(End::Live).unwrap_err(), failure);
    println!(
        "case|{id}|{case}|{phase:?}|{}|input_bytes={}|authority={entries}|delivered=0|closed=1|staged=0|role={role:?}|end={end:?}|input_prefix={:?}",
        code.id(),
        input.len(),
        String::from_utf8_lossy(&input[..input.len().min(120)]),
    );
}

fn positive(case: &str, role: Role, input: &[u8], framing: Framing, body: &[u8]) {
    for step_size in [1, 47, 16384] {
        let mut connection = Connection::new(role, ());
        let mut steps = input.chunks(step_size).peekable();
        while let Some(step) = steps.next() {
            connection.feed(step).unwrap();
            if steps.peek().is_some() {
                assert!(connection.publish(End::Live).unwrap().is_none(), "{case}");
            }
        }
        let message = connection.publish(End::Live).unwrap().unwrap();
        assert_eq!(message.framing, framing, "{case}");
        assert_eq!(message.body, body, "{case}");
        assert_eq!(connection.authority_entries(), 1);
        assert!(connection.publish(End::Live).unwrap().is_none());
    }
    println!(
        "positive|{case}|{framing:?}|input_bytes={}|body_bytes={}|authority=1|delivered=1",
        input.len(),
        body.len()
    );
}

fn inbound() {
    use Code::{Limit, Protocol, TlsFailed, Unsupported};
    use Phase::{
        Boundary, ChunkData, ChunkEnd, ChunkSize, Framing as Decide, Grammar, HeadBytes, Transport,
    };

    let head = |id: &str, case: &str, role, input: &str, expected| {
        reject(id, case, role, input.as_bytes(), End::Eof, expected);
    };
    let protocol = (Decide, Protocol, 1);
    let unsupported = (Decide, Unsupported, 1);
    let limit = (Decide, Limit, 1);
    head(
        "N01",
        "missing host",
        REQUEST,
        "GET / HTTP/1.1\r\n\r\n",
        protocol,
    );
    head(
        "N01",
        "duplicate host",
        REQUEST,
        &format!("{REQ}hOSt: fixture.test\r\n\r\n"),
        protocol,
    );
    for authority in [
        "bad host",
        "user@fixture.test",
        "fixture.test:080",
        "[::ffff:127.0.0.1]",
        "fixture.test:65536",
        "xn--x.test",
    ] {
        head(
            "N01",
            authority,
            REQUEST,
            &format!("GET / HTTP/1.1\r\nHost: {authority}\r\n\r\n"),
            protocol,
        );
    }
    head(
        "N01",
        "response host",
        RESPONSE,
        &format!("{RES}Host: fixture.test\r\nContent-Length: 0\r\n\r\n"),
        protocol,
    );

    for (case, fields) in [
        ("same CL", "Content-Length: 0\r\ncontent-length: 0\r\n"),
        ("different CL", "Content-Length: 0\r\nContent-Length: 1\r\n"),
        ("list CL", "Content-Length: 0, 0\r\n"),
        (
            "CL then TE",
            "Content-Length: 0\r\nTransfer-Encoding: chunked\r\n",
        ),
        (
            "TE then CL",
            "Transfer-Encoding: chunked\r\nContent-Length: 0\r\n",
        ),
        (
            "duplicate TE",
            "Transfer-Encoding: chunked\r\ntransfer-encoding: chunked\r\n",
        ),
        ("TE list", "Transfer-Encoding: gzip, chunked\r\n"),
        ("CL sign", "Content-Length: +1\r\n"),
        ("CL leading zero", "Content-Length: 01\r\n"),
        (
            "connection nomination",
            "Connection: x-test\r\nX-Test: v\r\n",
        ),
        (
            "duplicate single application field",
            "Content-Type: a\r\ncontent-type: b\r\n",
        ),
    ] {
        head(
            "N02",
            case,
            REQUEST,
            &format!("{REQ}{fields}\r\n"),
            protocol,
        );
        head(
            "N02",
            case,
            RESPONSE,
            &format!("{RES}{fields}\r\n"),
            protocol,
        );
    }
    for (case, fields, phase) in [
        ("bare LF", "X: abc\n\r\n", HeadBytes),
        ("bare CR", "X: a\rb\r\n\r\n", HeadBytes),
        ("obs-fold", "X: a\r\n b\r\n\r\n", Grammar),
        ("colon whitespace", "X : a\r\n\r\n", Grammar),
        ("non-token name", "X(: a\r\n\r\n", Grammar),
        ("control value", "X: a\u{0001}\r\n\r\n", HeadBytes),
        ("obs-text", "X: \u{0080}\r\n\r\n", HeadBytes),
    ] {
        head(
            "N03",
            case,
            REQUEST,
            &format!("{REQ}{fields}"),
            (phase, Protocol, 0),
        );
    }
    head(
        "N03",
        "leading CRLF",
        REQUEST,
        &format!("\r\n{REQ}\r\n"),
        (HeadBytes, Protocol, 0),
    );
    head(
        "N03",
        "double request SP",
        REQUEST,
        "GET  / HTTP/1.1\r\nHost: fixture.test\r\n\r\n",
        (Grammar, Protocol, 0),
    );
    head(
        "N03",
        "double status SP",
        RESPONSE,
        "HTTP/1.1  200 OK\r\nContent-Length: 0\r\n\r\n",
        (Grammar, Protocol, 0),
    );
    head(
        "N03",
        "four status digits",
        RESPONSE,
        "HTTP/1.1 2000 OK\r\nContent-Length: 0\r\n\r\n",
        (Grammar, Protocol, 0),
    );

    for (case, bytes, phase) in [
        ("invalid digit", "g\r\n", ChunkSize),
        ("size OWS", "1 \r\n", ChunkSize),
        ("extension", "1;x=y\r\n", ChunkSize),
        ("short data", "3\r\nx", ChunkData),
        ("bad data CRLF", "1\r\nx\n", ChunkData),
        ("partial data CRLF", "1\r\nx\r", ChunkData),
        ("missing last chunk", "1\r\nx\r\n", ChunkSize),
        ("last size not single zero", "00\r\n\r\n", ChunkSize),
        ("incomplete last chunk", "0\r\n\r", ChunkEnd),
        ("actual trailer", "0\r\nX: v\r\n\r\n", ChunkEnd),
    ] {
        head(
            "N04",
            case,
            RESPONSE,
            &format!("{CHUNKED}{bytes}"),
            (phase, Protocol, 1),
        );
    }
    head(
        "N04",
        "declared trailer",
        RESPONSE,
        &format!("{RES}Trailer: X\r\nTransfer-Encoding: chunked\r\n\r\n"),
        protocol,
    );

    for size in ["262145", "99999999999999999999999999999999999999"] {
        head(
            "N05",
            size,
            RESPONSE,
            &format!("{RES}Content-Length: {size}\r\n\r\n"),
            limit,
        );
    }
    head(
        "N05",
        "field count +1",
        RESPONSE,
        &format!("{RES}Content-Length: 0\r\n{}\r\n", "X: a\r\n".repeat(64)),
        (Grammar, Limit, 0),
    );
    head(
        "N05",
        "field line +1",
        REQUEST,
        &format!("{REQ}X: {}\r\n\r\n", "a".repeat(4092)),
        limit,
    );
    let max_head = format!(
        "{REQ}{}X: {}\r\n\r\n",
        format!("X: {}\r\n", "a".repeat(4091)).repeat(3),
        "a".repeat(16384 - REQ.len() - 3 * 4096 - 7)
    );
    assert_eq!(max_head.len(), 16384);
    let over_head = max_head.replacen("X: ", "XX: ", 1);
    head(
        "N05",
        "head bytes +1",
        REQUEST,
        &over_head,
        (HeadBytes, Limit, 0),
    );
    head(
        "N05",
        "reason bytes +1",
        RESPONSE,
        &format!(
            "HTTP/1.1 200 {}\r\nContent-Length: 0\r\n\r\n",
            "r".repeat(1025)
        ),
        limit,
    );
    head(
        "N05",
        "target bytes +1",
        REQUEST,
        &format!(
            "GET /{} HTTP/1.1\r\nHost: fixture.test\r\n\r\n",
            "p".repeat(4096)
        ),
        limit,
    );
    head(
        "N05",
        "start line +1",
        RESPONSE,
        &format!(
            "HTTP/1.1 200 {}\r\nContent-Length: 0\r\n\r\n",
            "r".repeat(8193 - 15)
        ),
        limit,
    );
    for size in ["40001", "ffffffff", "100000000"] {
        head(
            "N05",
            size,
            RESPONSE,
            &format!("{CHUNKED}{size}\r\n"),
            (ChunkSize, Limit, 1),
        );
    }
    let prefix = format!("{CHUNKED}{}", "1\r\nx\r\n".repeat(1024));
    head(
        "N05",
        "nonzero chunks +1",
        RESPONSE,
        &format!("{prefix}1\r\nx\r\n0\r\n\r\n"),
        (ChunkSize, Limit, 1),
    );
    head(
        "N05",
        "cumulative body +1",
        RESPONSE,
        &format!("{CHUNKED}40000\r\n{}\r\n1\r\n", "x".repeat(262144)),
        (ChunkSize, Limit, 1),
    );

    head(
        "N06",
        "HTTP/1.0",
        REQUEST,
        "GET / HTTP/1.0\r\nHost: fixture.test\r\n\r\n",
        unsupported,
    );
    for status in [100, 101, 103] {
        head(
            "N06",
            &status.to_string(),
            RESPONSE,
            &format!("HTTP/1.1 {status} Info\r\n\r\n"),
            unsupported,
        );
    }
    for field in [
        "Expect: 100-continue",
        "Upgrade: websocket",
        "Proxy-Connection: close",
    ] {
        head(
            "N06",
            field,
            REQUEST,
            &format!("{REQ}{field}\r\n\r\n"),
            unsupported,
        );
    }
    for (method, target) in [
        ("CONNECT", "fixture.test:80"),
        ("TRACE", "/"),
        ("COPY", "/"),
        ("get", "/"),
        ("OPTIONS", "*"),
        ("GET", "http://fixture.test/"),
        ("GET", "/x%2Fy"),
        ("GET", "/x/%2e%2e"),
        ("GET", "/%ff"),
        ("GET", "/?x=%00"),
        ("GET", "/?x=%z0"),
    ] {
        head(
            "N06",
            &format!("{method} {target}"),
            REQUEST,
            &format!("{method} {target} HTTP/1.1\r\nHost: fixture.test\r\n\r\n"),
            unsupported,
        );
    }
    head(
        "N06",
        "GET declared body",
        REQUEST,
        "GET / HTTP/1.1\r\nHost: fixture.test\r\nContent-Length: 1\r\n\r\nx",
        unsupported,
    );
    head(
        "N06",
        "GET chunked body",
        REQUEST,
        "GET / HTTP/1.1\r\nHost: fixture.test\r\nTransfer-Encoding: chunked\r\n\r\n1\r\nx\r\n0\r\n\r\n",
        (ChunkSize, Unsupported, 1),
    );

    head(
        "N07",
        "two complete benign frames",
        RESPONSE,
        &format!("{FIXED}abc{FIXED}def"),
        (Boundary, Protocol, 1),
    );
    head(
        "N07",
        "body after 204",
        RESPONSE,
        "HTTP/1.1 204 No Content\r\n\r\nx",
        (Boundary, Protocol, 1),
    );
    head(
        "N07",
        "body after HEAD",
        HEAD,
        &format!("{FIXED}abc"),
        (Boundary, Protocol, 1),
    );
    head(
        "N07",
        "CL on 204",
        RESPONSE,
        "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n",
        protocol,
    );
    head(
        "N07",
        "nonzero CL on 205",
        RESPONSE,
        "HTTP/1.1 205 Reset Content\r\nContent-Length: 1\r\n\r\n",
        protocol,
    );
    head(
        "N07",
        "TE on 304",
        RESPONSE,
        "HTTP/1.1 304 Not Modified\r\nTransfer-Encoding: chunked\r\n\r\n",
        protocol,
    );
    head(
        "N07",
        "EOF-delimited response",
        RESPONSE,
        &format!("{RES}\r\nabc"),
        protocol,
    );
    head(
        "N07",
        "truncated head",
        RESPONSE,
        &format!("{RES}Content-Len"),
        (HeadBytes, Protocol, 0),
    );
    head(
        "N07",
        "truncated fixed body",
        RESPONSE,
        &format!("{FIXED}ab"),
        (Boundary, Protocol, 1),
    );

    for (case, body) in [
        ("incomplete pending body", "ab"),
        ("complete pending HTTP frame", "abc"),
    ] {
        reject(
            "N09",
            case,
            RESPONSE,
            format!("{FIXED}{body}").as_bytes(),
            End::TlsTruncated,
            (Transport, TlsFailed, 1),
        );
    }

    positive(
        "fixed",
        RESPONSE,
        format!("{FIXED}abc").as_bytes(),
        Framing::Fixed(3),
        b"abc",
    );
    positive(
        "chunked",
        RESPONSE,
        format!("{CHUNKED}1\r\na\r\n2\r\nbc\r\n0\r\n\r\n").as_bytes(),
        Framing::Chunked,
        b"abc",
    );
    positive(
        "HEAD metadata CL",
        HEAD,
        FIXED.as_bytes(),
        Framing::Empty,
        b"",
    );
    positive(
        "304 metadata CL",
        RESPONSE,
        "HTTP/1.1 304 Not Modified\r\nContent-Length: 262144\r\n\r\n".as_bytes(),
        Framing::Empty,
        b"",
    );
    positive(
        "205 zero CL",
        RESPONSE,
        "HTTP/1.1 205 Reset Content\r\nContent-Length: 0\r\n\r\n".as_bytes(),
        Framing::Empty,
        b"",
    );
    positive(
        "204 without CL",
        RESPONSE,
        "HTTP/1.1 204 No Content\r\n\r\n".as_bytes(),
        Framing::Empty,
        b"",
    );
    positive(
        "empty request",
        REQUEST,
        format!("{REQ}\r\n").as_bytes(),
        Framing::Empty,
        b"",
    );
    positive(
        "empty chunked GET",
        REQUEST,
        "GET / HTTP/1.1\r\nHost: fixture.test\r\nTransfer-Encoding: ChUnKeD\r\n\r\n0\r\n\r\n"
            .as_bytes(),
        Framing::Chunked,
        b"",
    );
    positive(
        "max head",
        REQUEST,
        max_head.as_bytes(),
        Framing::Empty,
        b"",
    );
    positive(
        "max chunks",
        RESPONSE,
        format!("{prefix}0\r\n\r\n").as_bytes(),
        Framing::Chunked,
        &vec![b'x'; 1024],
    );
    let full_body = "x".repeat(262144);
    positive(
        "max body",
        RESPONSE,
        format!("{RES}Content-Length: 262144\r\n\r\n{full_body}").as_bytes(),
        Framing::Fixed(262144),
        full_body.as_bytes(),
    );
    let widest_chunks = format!("00000100\r\n{}\r\n", "x".repeat(256)).repeat(1024) + "0\r\n\r\n";
    assert_eq!(widest_chunks.len(), 274437);
    positive(
        "maximum reachable encoded chunk bytes",
        RESPONSE,
        format!("{CHUNKED}{widest_chunks}").as_bytes(),
        Framing::Chunked,
        full_body.as_bytes(),
    );

    let mut connection = Connection::new(REQUEST, ());
    connection.feed(b"GET /a//%E9%9B%AA/?x=+%26 HTTP/1.1\r\nHost: [::1]:8080\r\nZ: z\r\nSet-Cookie: a=1\r\nKeep-Alive: ignored\r\nSet-Cookie:\t b=2 \t\r\n\r\n").unwrap();
    let message = connection.publish(End::Live).unwrap().unwrap();
    assert_eq!(message.path.as_deref(), Some("/a//\u{96ea}/"));
    assert_eq!(
        message.fields,
        [
            ("set-cookie".into(), "a=1".into()),
            ("set-cookie".into(), "b=2".into()),
            ("z".into(), "z".into())
        ]
    );
    assert!(message.close_after_exchange);
    println!(
        "positive|normalized fields and decoded path|authority=1|delivered=1|close_after_reply=1"
    );
}

#[derive(Default)]
struct Sink {
    bytes: Vec<u8>,
    calls: usize,
}

impl Write for Sink {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        let size = data.len().min(7);
        self.bytes.extend_from_slice(&data[..size]);
        Ok(size)
    }

    fn flush(&mut self) -> io::Result<()> {
        unreachable!()
    }
}

fn outbound() {
    use send::Start;
    let request = Start::Request {
        method: "POST",
        target: "/?x=+%26",
        host: "fixture.test",
    };
    let response = Start::Response {
        status: 200,
        head_request: false,
    };
    let reject_send = |case: &str, start, fields: &[(&str, &str)], body: &[u8], code: Code| {
        let mut writer = Sink::default();
        let failure = send::send(&mut writer, start, fields, body).unwrap_err();
        assert_eq!(
            (failure.phase, failure.code),
            (Phase::Preflight, code),
            "{case}"
        );
        assert_eq!((writer.calls, writer.bytes.len()), (0, 0));
        println!(
            "case|N08|{case}|Preflight|{}|fields={}|body_bytes={}|write_calls=0|wire_bytes=0",
            code.id(),
            fields.len(),
            body.len()
        );
    };
    for start in [request, response] {
        for (name, value) in [
            ("X-T", "v\r\nX-U: v"),
            ("X\r\nT", "v"),
            ("X-T", "\u{0000}"),
            ("X-T", "\u{0080}"),
            ("hOsT", "fixture.test"),
            ("coNneCTion", "close"),
            ("Keep-Alive", "v"),
            ("CoNTent-LenGth", "1"),
            ("tRANsfer-Encoding", "chunked"),
            ("Trailer", "X-T"),
        ] {
            reject_send(
                &format!("{start:?}/{name:?}/{value:?}"),
                start,
                &[(name, value)],
                b"x",
                Code::InvalidInput,
            );
        }
        reject_send(
            "duplicate application single field",
            start,
            &[("Authorization", "a"), ("authorization", "b")],
            b"",
            Code::InvalidInput,
        );
        reject_send(
            "body plus one",
            start,
            &[],
            &vec![b'x'; 262145],
            Code::Limit,
        );
        reject_send(
            "line plus one",
            start,
            &[("X", &"v".repeat(4092))],
            b"",
            Code::Limit,
        );
        reject_send(
            "field count includes controlled fields",
            start,
            &[("X", "a"); 63],
            b"",
            Code::Limit,
        );
        reject_send(
            "head aggregate plus limit",
            start,
            &[("X", "v".repeat(4000).as_str()); 5],
            b"",
            Code::Limit,
        );
    }
    reject_send(
        "injected target",
        Start::Request {
            method: "POST",
            target: "/\r\nX: v",
            host: "fixture.test",
        },
        &[],
        b"",
        Code::InvalidInput,
    );
    reject_send(
        "injected authority",
        Start::Request {
            method: "POST",
            target: "/",
            host: "fixture.test\r\nX: v",
        },
        &[],
        b"",
        Code::InvalidInput,
    );
    reject_send(
        "body on 204",
        Start::Response {
            status: 204,
            head_request: false,
        },
        &[],
        b"x",
        Code::InvalidInput,
    );

    for (case, start, role, body, cl, expected) in [
        (
            "POST",
            request,
            REQUEST,
            &b"\x00\xff"[..],
            Some(2),
            Framing::Fixed(2),
        ),
        (
            "POST empty",
            request,
            REQUEST,
            &b""[..],
            Some(0),
            Framing::Fixed(0),
        ),
        (
            "GET",
            Start::Request {
                method: "GET",
                target: "/",
                host: "fixture.test",
            },
            REQUEST,
            &b""[..],
            None,
            Framing::Empty,
        ),
        (
            "200",
            response,
            RESPONSE,
            &b"abc"[..],
            Some(3),
            Framing::Fixed(3),
        ),
        (
            "200 empty",
            response,
            RESPONSE,
            &b""[..],
            Some(0),
            Framing::Fixed(0),
        ),
        (
            "204",
            Start::Response {
                status: 204,
                head_request: false,
            },
            RESPONSE,
            &b""[..],
            None,
            Framing::Empty,
        ),
        (
            "205",
            Start::Response {
                status: 205,
                head_request: false,
            },
            RESPONSE,
            &b""[..],
            Some(0),
            Framing::Empty,
        ),
        (
            "304",
            Start::Response {
                status: 304,
                head_request: false,
            },
            RESPONSE,
            &b""[..],
            None,
            Framing::Empty,
        ),
        (
            "HEAD",
            Start::Response {
                status: 200,
                head_request: true,
            },
            HEAD,
            &b""[..],
            None,
            Framing::Empty,
        ),
    ] {
        let fields = [("X-Example", "\tvalue "), ("Content-Encoding", "gzip")];
        let prepared = send::prepare(start, &fields, body).unwrap();
        let head = std::str::from_utf8(prepared.head()).unwrap();
        assert!(head.contains("X-Example: value\r\n"));
        assert!(!head.contains("Transfer-Encoding:"));
        let lengths: Vec<_> = head
            .lines()
            .filter_map(|line| line.strip_prefix("Content-Length: "))
            .collect();
        assert_eq!(
            lengths,
            cl.map(|n| n.to_string()).into_iter().collect::<Vec<_>>()
        );
        assert_eq!(head.contains("Connection: close\r\n"), role != REQUEST);
        let expected_len = prepared.wire_len();
        let mut writer = Sink::default();
        prepared.write_to(&mut writer).unwrap();
        assert_eq!(writer.bytes.len(), expected_len);
        assert!(writer.calls > 1);
        positive(case, role, &writer.bytes, expected, body);
    }
}

fn main() {
    inbound();
    outbound();
    println!("frame-smoke=ok");
}
