//! TLS-only startup, SCRAM-SHA-256 without channel binding, protocol 3.0.
use super::*;
use base64::prelude::{BASE64_STANDARD as BASE64, Engine as _};
use ring::{
    digest, hmac, pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use std::num::NonZeroU32;
use wire::{Bytes, Payload, Reader, Wire, frame};

/// Report a redacted PostgreSQL authentication failure.
fn auth() -> RuntimeError {
    error("DB_AUTH_FAILED")
}
/// Report an authentication mechanism outside the supported SASL profile.
fn unsupported() -> RuntimeError {
    error("DB_AUTH_UNSUPPORTED")
}

/// Validate a SCRAM server challenge and return its extended nonce, salt and bounded iteration count.
fn challenge<'a>(input: &'a str, client: &str) -> Result<(&'a str, Vec<u8>, NonZeroU32)> {
    let mut parts = input.split(',');
    let nonce = parts
        .next()
        .and_then(|s| s.strip_prefix("r="))
        .ok_or_else(auth)?;
    let salt = parts
        .next()
        .and_then(|s| s.strip_prefix("s="))
        .ok_or_else(auth)?;
    let rounds = parts
        .next()
        .and_then(|s| s.strip_prefix("i="))
        .ok_or_else(auth)?;
    if parts.next().is_some()
        || !nonce.starts_with(client)
        || nonce.len() <= client.len()
        || nonce.len() > 256
        || !nonce.bytes().all(|b| b.is_ascii_graphic())
        || salt.len() > 88
        || rounds.len() > 6
        || !rounds.bytes().all(|b| b.is_ascii_digit())
        || rounds.starts_with('0')
    {
        return Err(auth());
    }
    let rounds = rounds.parse::<NonZeroU32>().map_err(|_| auth())?;
    let salt = BASE64.decode(salt).map_err(|_| auth())?;
    if !(4096..=100_000).contains(&rounds.get()) || !(8..=64).contains(&salt.len()) {
        return Err(auth());
    }
    Ok((nonce, salt, rounds))
}

/// Read an Authentication message with the code expected at this stage of startup.
fn request(w: &mut Wire, expected: i32, b: &mut Budget<'_>) -> Result<Payload> {
    let packet = w.expect(b'R', b)?;
    let code = Reader(&packet).int()?;
    if code != expected {
        return Err(if expected == 10 {
            unsupported()
        } else {
            auth()
        });
    }
    Ok(packet)
}

/// Run the SCRAM-SHA-256 exchange and verify the server completion under the startup budget.
fn scram(w: &mut Wire, password: &[u8], b: &mut Budget<'_>) -> Result<()> {
    let offered = request(w, 10, b)?;
    let mut r = Reader(&offered[4..]);
    let mut ok = false;
    while r.0 != [0] {
        let method = r.cstr()?;
        if method.is_empty() {
            return Err(protocol());
        }
        ok |= method == b"SCRAM-SHA-256";
    }
    if !ok {
        return Err(unsupported());
    }
    b.check()?;
    let mut random = [0; 18];
    SystemRandom::new().fill(&mut random).map_err(|_| auth())?;
    let nonce = BASE64.encode(random);
    let bare = format!("n=,r={nonce}");
    let initial = format!("n,,{bare}");
    let mut packet = Bytes::default();
    frame(
        &mut packet,
        b'p',
        &[
            b"SCRAM-SHA-256\0",
            &(initial.len() as i32).to_be_bytes(),
            initial.as_bytes(),
        ],
        b,
    )?;
    w.send(&packet, b'I', b)?;

    let continuation = request(w, 11, b)?;
    let first = std::str::from_utf8(&continuation[4..]).map_err(|_| auth())?;
    let (combined, salt, rounds) = challenge(first, &nonce)?;
    let last = format!("c=biws,r={combined}");
    let transcript = format!("{bare},{first},{last}");
    let mut salted = Zeroizing::new([0u8; 32]);
    b.check()?;
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        rounds,
        &salt,
        password,
        &mut salted[..],
    );
    b.check()?;
    let key = hmac::Key::new(hmac::HMAC_SHA256, &salted[..]);
    let client = hmac::sign(&key, b"Client Key");
    let stored = digest::digest(&digest::SHA256, client.as_ref());
    let signature = hmac::sign(
        &hmac::Key::new(hmac::HMAC_SHA256, stored.as_ref()),
        transcript.as_bytes(),
    );
    let mut proof = Zeroizing::new([0u8; 32]);
    for (i, byte) in proof.iter_mut().enumerate() {
        *byte = client.as_ref()[i] ^ signature.as_ref()[i];
    }
    let encoded = Zeroizing::new(BASE64.encode(&proof[..]));
    let mut response = Bytes::default();
    frame(
        &mut response,
        b'p',
        &[last.as_bytes(), b",p=", encoded.as_bytes()],
        b,
    )?;
    w.send(&response, b'I', b)?;
    let final_message = request(w, 12, b)?;
    let verifier = final_message[4..]
        .strip_prefix(b"v=")
        .filter(|s| s.len() == 44)
        .ok_or_else(auth)?;
    let verifier = Zeroizing::new(BASE64.decode(verifier).map_err(|_| auth())?);
    let server = hmac::sign(&key, b"Server Key");
    hmac::verify(
        &hmac::Key::new(hmac::HMAC_SHA256, server.as_ref()),
        transcript.as_bytes(),
        &verifier,
    )
    .map_err(|_| auth())?;
    if request(w, 0, b)?.len() != 4 {
        return Err(protocol());
    }
    Ok(())
}

/// Send the startup parameters, authenticate and confirm the server is ready for queries.
pub(crate) fn startup(w: &mut Wire, p: Profile, b: &mut Budget<'_>) -> Result<()> {
    b.stage(5000);
    let mut packet = Bytes::default();
    frame(
        &mut packet,
        0,
        &[
            &196608i32.to_be_bytes(),
            b"user\0",
            p.user.as_bytes(),
            b"\0database\0",
            p.database.as_bytes(),
            b"\0client_encoding\0UTF8\0\0",
        ],
        b,
    )?;
    w.send(&packet, b'I', b)?;
    scram(w, &p.password, b)?;
    drop(p);
    let mut utf8 = false;
    let mut key = false;
    for _ in 0..128 {
        let (tag, data) = w.next(b)?;
        match tag {
            b'S' => {
                let mut r = Reader(&data);
                let name = r.cstr()?;
                let value = r.cstr()?;
                r.end()?;
                if name.is_empty() || !name.is_ascii() || std::str::from_utf8(value).is_err() {
                    return Err(protocol());
                }
                if name == b"client_encoding" {
                    if utf8 || value != b"UTF8" {
                        return Err(protocol());
                    }
                    utf8 = true;
                }
            }
            b'K' if data.len() == 8 && !key => key = true,
            b'Z' if utf8 => return w.accept_ready(&data, b),
            _ => return Err(protocol()),
        }
    }
    Err(limit())
}

#[cfg(test)]
/// Unit checks for SCRAM challenge admission limits.
mod tests {
    use super::*;
    #[test]
    /// Check work-factor, salt and nonce constraints before starting authentication work.
    fn reject_unbounded_work_and_nonce_reflection() {
        for (rounds, salt, valid) in [
            (4095, 8, false),
            (4096, 7, false),
            (4096, 8, true),
            (100_000, 64, true),
            (100_001, 8, false),
            (4096, 65, false),
        ] {
            let data = format!("r=abcdef,s={},i={rounds}", BASE64.encode(vec![0; salt]));
            assert_eq!(challenge(&data, "abc").is_ok(), valid);
            assert!(challenge(&data, "abcdef").is_err());
            assert!(challenge(&data, "xyz").is_err());
        }
    }
}
