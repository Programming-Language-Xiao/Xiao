//! Host-approved TLS identity and a revocable reference to its credential supplier.

use std::cell::RefCell;
use std::net::{IpAddr, SocketAddr};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use xiao_runtime_db::{Endpoint, Error, PoolTarget, Result, Target, valid_identifier};

/// Maximum size of a host-supplied password in bytes.
pub(crate) const MAX_PASSWORD: usize = 4096;
/// The trusted host writes a fresh password into the driver's zeroizing buffer.
type Password = dyn Fn(&mut [u8]) -> Option<usize> + Send + Sync;

/// Nonsecret connection identity and an optional host credential reference.
struct Identity {
    host: Arc<str>,
    endpoint: Endpoint,
    peer: SocketAddr,
    user: Option<Arc<str>>,
    password: Option<Box<Password>>,
    generation: u64,
    revoked: AtomicBool,
}

/// A trusted, pinned Redis DB0 profile. Each new profile starts a distinct credential and TLS policy generation.
/// Password suppliers must be synchronous and bounded. They run only for a new, TLS-verified socket.
#[derive(Clone)]
pub struct RedisProfile {
    identity: Arc<Identity>,
    #[cfg(test)]
    pub(crate) test_roots: Option<rustls::RootCertStore>,
    #[cfg(test)]
    /// Certificate verification time used only by deterministic TLS fixtures.
    pub(crate) test_wall_ms: Option<i64>,
}

impl RedisProfile {
    /// Create a TLS profile for DB0 with no AUTH exchange.
    pub fn new(host: &str, peer: SocketAddr) -> Result<Self> {
        Self::build(host, peer, None, None)
    }

    /// Create a TLS profile using the one-argument AUTH form for the default account.
    pub fn password(
        host: &str,
        peer: SocketAddr,
        supply: impl Fn(&mut [u8]) -> Option<usize> + Send + Sync + 'static,
    ) -> Result<Self> {
        Self::build(host, peer, None, Some(Box::new(supply)))
    }

    /// Create a TLS profile with a named Redis ACL user and a password supplier.
    pub fn acl(
        host: &str,
        peer: SocketAddr,
        user: &str,
        supply: impl Fn(&mut [u8]) -> Option<usize> + Send + Sync + 'static,
    ) -> Result<Self> {
        if !(1..=128).contains(&user.len()) || user.chars().any(char::is_control) {
            return Err(Error::Config);
        }
        Self::build(host, peer, Some(user.into()), Some(Box::new(supply)))
    }

    /// Validate the complete target before retaining it as a trusted profile.
    fn build(
        host: &str,
        peer: SocketAddr,
        user: Option<Arc<str>>,
        password: Option<Box<Password>>,
    ) -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let host: Arc<str> = crate::transport::tls_name(host)?.into();
        let ip = peer.ip();
        if peer.port() == 0
            || ip.is_unspecified()
            || ip.is_multicast()
            || match peer {
                SocketAddr::V4(addr) => {
                    addr.ip().is_link_local()
                        || addr.ip().is_broadcast()
                        || addr.ip().octets()[0] == 0
                }
                SocketAddr::V6(addr) => {
                    addr.ip().to_ipv4().is_some()
                        || addr.ip().is_unicast_link_local()
                        || addr.scope_id() != 0
                        || addr.flowinfo() != 0
                }
            }
        {
            return Err(Error::TargetDenied);
        }
        let endpoint = Endpoint::new(&host, peer.port())?;
        let generation = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map_err(|_| Error::Limit)?;
        Ok(Self {
            identity: Arc::new(Identity {
                host,
                endpoint,
                peer,
                user,
                password,
                generation,
                revoked: AtomicBool::new(false),
            }),
            #[cfg(test)]
            test_roots: None,
            #[cfg(test)]
            test_wall_ms: None,
        })
    }

    /// Invalidate this generation on all threads. In-flight I/O detects revocation at its checkpoints.
    /// Install a fresh profile and register new pools when rotating credentials or TLS policy.
    pub fn revoke(&self) {
        self.identity.revoked.store(true, Ordering::Release);
    }

    /// Reject new use of a retired credential or TLS policy generation.
    pub(crate) fn check(&self) -> Result<()> {
        if self.identity.revoked.load(Ordering::Acquire) {
            return Err(Error::Config);
        }
        Ok(())
    }

    /// Pinned TCP target of this generation.
    pub(crate) fn peer(&self) -> SocketAddr {
        self.identity.peer
    }

    /// Canonical DNS name used for certificate validation and SNI.
    pub(crate) fn host(&self) -> &str {
        &self.identity.host
    }

    /// Capture the approved target without reading the credential supplier.
    pub(crate) fn target(&self) -> PoolTarget {
        let identity = &self.identity;
        PoolTarget::Network {
            endpoint: identity.endpoint.clone(),
            database: Arc::from("0"),
            user: identity
                .user
                .clone()
                .unwrap_or_else(|| Arc::from("default")),
            credential_generation: identity.generation,
            tls_policy: identity.generation,
            peer: identity.peer,
        }
    }

    /// Fill an existing buffer after TLS verification and reject an empty or oversized credential.
    pub(crate) fn credential<'a>(&self, output: &'a mut [u8]) -> Result<Option<&'a [u8]>> {
        self.check()?;
        let Some(supply) = &self.identity.password else {
            return Ok(None);
        };
        let len = supply(output)
            .filter(|n| (1..=output.len()).contains(n))
            .ok_or(Error::Auth)?;
        self.check()?;
        Ok(Some(&output[..len]))
    }

    /// The ACL username, when the profile uses two-argument AUTH.
    pub(crate) fn user(&self) -> Option<&[u8]> {
        self.identity.user.as_deref().map(str::as_bytes)
    }
}

/// Approved direct or pooled target. Only Local permits a cleartext connection.
#[derive(Clone)]
pub(crate) enum Destination {
    Local(Endpoint, SocketAddr),
    Tls(RedisProfile),
}

impl Destination {
    /// Preserve the explicit DB0 and literal loopback restrictions of connect_local.
    pub(crate) fn local(host: &str, port: i64, db: i64) -> Result<Self> {
        let ip: IpAddr = match host {
            "127.0.0.1" | "::1" => host.parse().map_err(|_| Error::Internal)?,
            _ => return Err(Error::TargetDenied),
        };
        if !(1..=65535).contains(&port) || db != 0 {
            return Err(Error::Config);
        }
        let port = port as u16;
        Ok(Self::Local(
            Endpoint::new(host, port)?,
            SocketAddr::new(ip, port),
        ))
    }

    /// Return the fixed authorized peer for TCP and reuse verification.
    pub(crate) fn peer(&self) -> SocketAddr {
        match self {
            Self::Local(_, peer) => *peer,
            Self::Tls(profile) => profile.peer(),
        }
    }

    /// Return the verified transport policy and credential reference if TLS is required.
    pub(crate) fn profile(&self) -> Option<&RedisProfile> {
        match self {
            Self::Local(..) => None,
            Self::Tls(profile) => Some(profile),
        }
    }

    /// Capture a nonsecret key for the common network ledger and named pool.
    pub(crate) fn target(&self) -> PoolTarget {
        match self {
            Self::Local(endpoint, peer) => PoolTarget::Network {
                endpoint: endpoint.clone(),
                database: Arc::from("0"),
                user: Arc::from("default"),
                credential_generation: 0,
                tls_policy: 0,
                peer: *peer,
            },
            Self::Tls(profile) => profile.target(),
        }
    }

    /// Host and port accounting shared by all profiles, credentials and pools for that endpoint.
    pub(crate) fn accounting_target(&self) -> Target {
        Target::Network(match self {
            Self::Local(endpoint, _) => endpoint.clone(),
            Self::Tls(profile) => profile.identity.endpoint.clone(),
        })
    }
}

/// Trusted resolver for a nonsecret profile alias inside the current host execution scope.
type Provider = Rc<dyn Fn(&str) -> Option<RedisProfile>>;
thread_local! {
    static PROFILES: RefCell<Option<Provider>> = const { RefCell::new(None) };
}

/// Bind trusted profiles for existing VM or native connect(alias, ms) calls on this thread.
/// Nested scopes restore their enclosing binding on return or unwind.
pub fn with_profiles<T>(
    provider: impl Fn(&str) -> Option<RedisProfile> + 'static,
    run: impl FnOnce() -> T,
) -> T {
    struct Restore(Option<Provider>);
    impl Drop for Restore {
        fn drop(&mut self) {
            PROFILES.replace(self.0.take());
        }
    }
    let _restore = Restore(PROFILES.replace(Some(Rc::new(provider))));
    run()
}

/// Resolve an alias after the caller has checked capability and root control.
pub(crate) fn profile(alias: &str) -> Result<RedisProfile> {
    if !valid_identifier(alias, 64, true) {
        return Err(Error::Config);
    }
    let supply = PROFILES.with_borrow(Clone::clone).ok_or(Error::Config)?;
    let profile = supply(alias).ok_or(Error::Config)?;
    profile.check()?;
    Ok(profile)
}
