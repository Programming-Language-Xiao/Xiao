mod protocol;
mod receive;
pub mod send;

pub use receive::{Connection, End, Framing, Message, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    Protocol,
    Unsupported,
    Limit,
    InvalidInput,
    TlsFailed,
    IoFailed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    HeadBytes,
    Grammar,
    Framing,
    ChunkSize,
    ChunkData,
    ChunkEnd,
    Boundary,
    Transport,
    Preflight,
    Write,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failure {
    pub phase: Phase,
    pub code: Code,
}

impl Failure {
    const fn new(phase: Phase, code: Code) -> Self {
        Self { phase, code }
    }
}

impl Code {
    pub fn id(self) -> &'static str {
        match self {
            Self::Protocol => "HTTP_PROTOCOL",
            Self::Unsupported => "HTTP_UNSUPPORTED",
            Self::Limit => "HTTP_LIMIT_EXCEEDED",
            Self::InvalidInput => "HTTP_INVALID_INPUT",
            Self::TlsFailed => "HTTP_TLS_FAILED",
            Self::IoFailed => "HTTP_IO_FAILED",
        }
    }
}
