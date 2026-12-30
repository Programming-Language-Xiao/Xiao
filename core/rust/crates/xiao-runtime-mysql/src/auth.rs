//! HandshakeV10 -> SSLRequest -> verified TLS -> HandshakeResponse41.
use crate::{
    Budget, Error, Profile, Result,
    codec::{self, Cursor},
    wire::Wire,
};
use ring::digest::{self, SHA256};
use zeroize::Zeroizing;

// LONG_PASSWORD, LONG_FLAG, CONNECT_WITH_DB, PROTOCOL_41, SSL, TRANSACTIONS,
// SECURE_CONNECTION and PLUGIN_AUTH only. No LOCAL_FILES or multi-result flags.
/// Fixed client capability mask for the supported login and session protocol.
const FLAGS: u32 = 0x0008_aa0d;
/// Plugin identifier for the default caching SHA-2 authentication flow.
const SHA2: &[u8] = b"caching_sha2_password";
/// Plugin identifier for the optional legacy authentication flow.
const NATIVE: &[u8] = b"mysql_native_password";

/// Validate the server greeting for the selected plugin and extract its 20-byte challenge.
fn greeting(bytes: &[u8], plugin: &[u8]) -> Result<[u8; 20]> {
    let mut p = Cursor(bytes);
    if p.byte()? != 10 {
        return Err(Error::Protocol);
    }
    if p.nul()?.is_empty() {
        return Err(Error::Protocol);
    }
    p.take(4)?;
    let mut seed = [0; 20];
    seed[..8].copy_from_slice(p.take(8)?);
    if p.byte()? != 0 {
        return Err(Error::Protocol);
    }
    let low = u32::from(p.short()?);
    p.byte()?;
    p.short()?;
    let flags = low | (u32::from(p.short()?) << 16);
    if flags & 0x800 == 0 {
        return Err(Error::Tls);
    }
    if flags & FLAGS != FLAGS {
        return Err(Error::Unsupported);
    }
    if p.byte()? != 21 {
        return Err(Error::Protocol);
    }
    p.take(10)?;
    seed[8..].copy_from_slice(p.take(12)?);
    if p.byte()? != 0 || seed.contains(&0) {
        return Err(Error::Protocol);
    }
    if p.nul()? != plugin {
        return Err(Error::AuthUnsupported);
    }
    p.end()?;
    Ok(seed)
}

/// Build the selected plugin response in a zeroizing buffer.
fn response(password: &[u8], seed: &[u8; 20], legacy: bool) -> Result<Zeroizing<Vec<u8>>> {
    let algorithm = match legacy {
        false => &SHA256,
        #[cfg(feature = "legacy-auth")]
        true => &digest::SHA1_FOR_LEGACY_USE_ONLY,
        #[cfg(not(feature = "legacy-auth"))]
        true => return Err(Error::AuthUnsupported),
    };
    let mut token = Zeroizing::new(digest::digest(algorithm, password).as_ref().to_vec());
    let second = digest::digest(algorithm, &token);
    let mut ctx = digest::Context::new(algorithm);
    if legacy {
        ctx.update(seed);
        ctx.update(second.as_ref());
    } else {
        ctx.update(second.as_ref());
        ctx.update(seed);
    }
    for (a, b) in token.iter_mut().zip(ctx.finish().as_ref()) {
        *a ^= b;
    }
    Ok(token)
}

/// Verify the greeting, establish TLS and authenticate with the profile credential.
pub(crate) fn login(wire: &mut Wire, profile: Profile, b: &mut Budget<'_>) -> Result<()> {
    let plugin = if profile.legacy { NATIVE } else { SHA2 };
    let first = wire.receive(b)?;
    if first[0] == 0xff {
        return Err(if first.len() >= 3 {
            Error::Server
        } else {
            Error::Protocol
        });
    }
    let seed = Zeroizing::new(greeting(&first, plugin)?);
    let mut ssl = [0; 32];
    ssl[..4].copy_from_slice(&FLAGS.to_le_bytes());
    ssl[4..8].copy_from_slice(&(codec::MAX_PACKET as u32).to_le_bytes());
    ssl[8] = 45; // utf8mb4_general_ci
    wire.ssl_request(&ssl, b)?;
    wire.upgrade(&profile, b)?;
    b.check()?;
    let password = (profile.target.password)();
    b.check()?;
    if !(1..=256).contains(&password.len()) || password.contains(&0) {
        return Err(Error::Config);
    }
    let token = response(&password, &seed, profile.legacy)?;
    drop(seed);
    let mut packet = Zeroizing::new(Vec::with_capacity(256));
    packet.extend_from_slice(&ssl);
    packet.extend_from_slice(profile.target.user.as_bytes());
    packet.extend_from_slice(&[0, token.len() as u8]);
    packet.extend_from_slice(&token);
    packet.extend_from_slice(profile.target.database.as_bytes());
    packet.push(0);
    packet.extend_from_slice(plugin);
    packet.push(0);
    drop(token);
    wire.packet(&packet, b)?;
    drop(packet);
    let msg = wire.receive(b)?;
    match msg.as_slice() {
        [0xff, ..] => return Err(codec::server_error(&msg)),
        [0xfe, ..] | [2, ..] => return Err(Error::AuthUnsupported),
        [0, ..] if profile.legacy => {
            codec::auth_ok(&msg)?;
            return wire.boundary(b);
        }
        [1, 3] if !profile.legacy => (),
        [1, 4] if !profile.legacy => {
            // No RSA request and no fallback: Wire::packet requires a live B7 session.
            let mut full = Zeroizing::new(Vec::with_capacity(password.len() + 1));
            full.extend_from_slice(&password);
            full.push(0);
            wire.packet(&full, b)?;
        }
        _ => return Err(Error::Protocol),
    }
    drop(password);
    let last = wire.receive(b)?;
    if last[0] == 0xff {
        return Err(codec::server_error(&last));
    }
    codec::auth_ok(&last)?;
    wire.boundary(b)
}
