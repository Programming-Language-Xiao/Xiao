//! Host-only, one-shot profiles. No environment or process argument lookups.
use crate::{Budget, Error, Result};
use std::cell::RefCell;
use std::net::{IpAddr, SocketAddr, TcpStream};
use xiao_runtime_db::{NetworkProfile, valid_identifier};
use zeroize::Zeroizing;

/// One-shot provider returning an owned, zeroizing credential buffer.
type PasswordProvider = Box<dyn FnOnce() -> Zeroizing<Vec<u8>>>;

/// Host-approved, pre-resolved peer. The trusted connector must honor the budget,
/// dial exactly once and return an unshared TCP stream to that peer.
pub struct Profile {
    pub(crate) target: NetworkProfile<PasswordProvider>,
    pub(crate) dial: fn(SocketAddr, &mut Budget<'_>) -> Result<TcpStream>,
    pub(crate) legacy: bool,
    #[cfg(any(test, feature = "mysql-evidence"))]
    pub(crate) test_root: Option<rustls::RootCertStore>,
}

impl Profile {
    /// Bind host name, peer, account and secret supplier together. Private IPs
    /// require this same explicit host pin. No client-selected destination.
    pub fn new(
        host: &str,
        peer: SocketAddr,
        database: &str,
        user: &str,
        password: impl FnOnce() -> Zeroizing<Vec<u8>> + 'static,
        dial: fn(SocketAddr, &mut Budget<'_>) -> Result<TcpStream>,
    ) -> Result<Self> {
        xiao_runtime::component_support::tls::validate_hostname(host).map_err(|_| Error::Config)?;
        let ip = peer.ip();
        if !valid_identifier(database, 64, false)
            || !valid_identifier(user, 32, false)
            || peer.port() == 0
            || ip.is_loopback()
            || ip.is_unspecified()
            || ip.is_multicast()
            || match ip {
                IpAddr::V4(v) => v.is_link_local() || v.is_broadcast() || v.octets()[0] == 0,
                IpAddr::V6(v) => v.is_unicast_link_local() || v.to_ipv4().is_some(),
            }
        {
            return Err(Error::Config);
        }
        Ok(Self {
            target: NetworkProfile {
                host: host.to_ascii_lowercase(),
                peer,
                database: database.into(),
                user: user.into(),
                password: Box::new(password),
            },
            dial,
            legacy: false,
            #[cfg(any(test, feature = "mysql-evidence"))]
            test_root: None,
        })
    }

    /// Explicit, TLS-only opt-in. Never selected by server preference.
    #[cfg(feature = "legacy-auth")]
    pub fn native_password(mut self) -> Self {
        self.legacy = true;
        self
    }

    /// Fixed B7 test material and fake credentials, absent from production builds.
    #[cfg(any(test, feature = "mysql-evidence"))]
    #[doc(hidden)]
    pub fn fixture(peer: SocketAddr) -> Self {
        assert!(peer.ip().is_loopback() && peer.port() != 0);
        let mut roots = rustls::RootCertStore::empty();
        roots.add(rustls::pki_types::CertificateDer::from(include_bytes!(
            "../../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/root.der"
        ).as_slice())).unwrap();
        Self {
            target: NetworkProfile {
                host: "server.xiao.test".into(),
                peer,
                database: "fixture".into(),
                user: "tester".into(),
                password: Box::new(|| Zeroizing::new(b"fixture-only-secret".to_vec())),
            },
            dial: |peer, budget| {
                TcpStream::connect_timeout(
                    &peer,
                    budget.remaining()?.min(std::time::Duration::from_secs(2)),
                )
                .map_err(|_| Error::Connect)
            },
            legacy: false,
            test_root: Some(roots),
        }
    }
}

thread_local! {
    static PROFILE: RefCell<Option<(String,Profile)>> = const { RefCell::new(None) };
}

/// Explicitly authorize a single connection in a single host execution scope.
/// The alias and credentials cannot be reused after the first attempt or unwind.
pub fn with_profile<T>(alias: &str, profile: Profile, run: impl FnOnce() -> T) -> Result<T> {
    if !valid_identifier(alias, 64, false) {
        return Err(Error::Config);
    }
    /// Guard that preserves the enclosing thread-local profile binding.
    struct Restore(Option<(String, Profile)>);
    impl Drop for Restore {
        /// Restore the enclosing profile binding on normal exit or unwind.
        fn drop(&mut self) {
            PROFILE.replace(self.0.take());
        }
    }
    let _restore = Restore(PROFILE.replace(Some((alias.into(), profile))));
    Ok(run())
}

/// Consume the registered profile only when the validated alias matches.
pub(crate) fn take(alias: &str) -> Result<Profile> {
    if !valid_identifier(alias, 64, false) {
        return Err(Error::Config);
    }
    PROFILE.with_borrow_mut(|slot| {
        slot.take_if(|(name, _)| name == alias)
            .map(|(_, p)| p)
            .ok_or(Error::Config)
    })
}
