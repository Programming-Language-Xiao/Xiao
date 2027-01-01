//! Synchronous PostgreSQL v3 client, shared by the VM and C ABI.

use std::cell::RefCell;
use std::rc::Rc;
use xiao_runtime::{RuntimeError, RuntimeResult as Result};
use xiao_runtime_db::{
    Budget, MAX_BIND_BYTES, MAX_COLUMNS, MAX_PARAMS, MAX_ROWS, MAX_SQL, MAX_VALUE, charge, error,
    limit, valid_identifier,
};
use zeroize::Zeroizing;

/// Borrowed-argument native entry points for the PostgreSQL component.
mod abi;
/// Startup negotiation and SCRAM authentication over the verified transport.
mod auth;
/// Runtime dispatch and request-scoped ownership of sessions and result handles.
mod context;
#[cfg(any(test, feature = "pg-evidence"))]
#[doc(hidden)]
/// Loopback PostgreSQL and TLS fixtures used by unit tests and driver evidence builds.
pub mod fixture;
/// Named PostgreSQL pools for Rust hosts.
mod pool;
/// Template admission, prepared queries and bounded result snapshots.
mod query;
/// Session budgets and transaction and statement state transitions.
mod session;
#[cfg(test)]
/// Tests of request ownership, protocol recovery, deadlines and native ABI behavior.
mod tests;
/// Pinned-peer TCP setup and deadline-aware TLS I/O.
mod transport;
/// PostgreSQL message framing, synchronization and server error classification.
mod wire;

/// Request-scoped PostgreSQL context shared by VM and native intrinsic callers.
pub use context::PgContext;
/// PostgreSQL pool and exclusive lease wrappers.
pub use pool::{PostgresPool, PostgresPoolProxy};
/// Runtime failure type used to distinguish database errors from host interruptions.
pub use xiao_runtime::component_support::values::Failure;
/// Shared request identity and host ledger used by PostgreSQL embedders.
pub use xiao_runtime_db::{DbHost, DbRequest};

/// Trusted PostgreSQL host binding with a single-use, zeroizing ASCII credential.
pub type Profile = xiao_runtime_db::NetworkProfile<Zeroizing<Vec<u8>>>;

/// Trusted connection profile with explicit, non-secret pool identity.
pub struct VersionedProfile {
    /// Pinned target and fresh credential for a potential new physical connection.
    pub profile: Profile,
    /// Nonzero host generation, replaced on credential rotation and never recycled.
    pub credential_generation: u64,
    /// Nonzero host generation, replaced when the trust or TLS policy changes.
    pub tls_policy: u64,
}

/// Calling-thread resolver for an authorized alias and its fresh connection profile.
type Provider = Rc<dyn Fn(&str) -> Option<(Profile, Option<(u64, u64)>)>>;
thread_local! {
    static HOST: RefCell<Option<Provider>> = const { RefCell::new(None) };
}

/// Bind an explicit execution domain on the calling thread. No propagation to other tasks.
/// The callback must supply a fresh, already authorized credential without blocking.
pub fn with_profiles<T>(
    provider: impl Fn(&str) -> Option<Profile> + 'static,
    run: impl FnOnce() -> T,
) -> T {
    with_provider(
        move |alias| provider(alias).map(|profile| (profile, None)),
        run,
    )
}

/// Install a profile provider for direct and pooled operations on this thread.
/// The host must assign the same generations across attachments to the same target policy.
pub fn with_versioned_profiles<T>(
    provider: impl Fn(&str) -> Option<VersionedProfile> + 'static,
    run: impl FnOnce() -> T,
) -> T {
    with_provider(
        move |alias| {
            provider(alias).map(|value| {
                (
                    value.profile,
                    Some((value.credential_generation, value.tls_policy)),
                )
            })
        },
        run,
    )
}

/// Share thread-local installation between legacy and versioned providers.
fn with_provider<T>(
    provider: impl Fn(&str) -> Option<(Profile, Option<(u64, u64)>)> + 'static,
    run: impl FnOnce() -> T,
) -> T {
    /// Guard that preserves the enclosing thread-local profile resolver.
    struct Restore(Option<Provider>);
    impl Drop for Restore {
        /// Restore the previous resolver when the scope returns or unwinds.
        fn drop(&mut self) {
            HOST.replace(self.0.take());
        }
    }
    let _restore = Restore(HOST.replace(Some(Rc::new(provider))));
    run()
}

/// Resolve a trusted alias and validate the user, database and credential before use.
fn profile(alias: &str) -> Result<(Profile, Option<(u64, u64)>)> {
    let invalid = || error("DB_CONFIG");
    if !valid_identifier(alias, 64, true) {
        return Err(invalid());
    }
    let resolver = HOST.with_borrow(Clone::clone).ok_or_else(invalid)?;
    let (profile, generations) = resolver(alias).ok_or_else(invalid)?;
    if !valid_identifier(&profile.user, 63, true)
        || !valid_identifier(&profile.database, 63, true)
        || !(1..=1024).contains(&profile.password.len())
        || !profile.password.iter().all(|b| (32..=126).contains(b))
    {
        return Err(invalid());
    }
    transport::validate_target(&profile)?;
    Ok((profile, generations))
}

/// Create the stable diagnostic for an invalid protocol message or exchange.
fn protocol() -> RuntimeError {
    error("DB_PROTOCOL")
}
/// Create the stable diagnostic for a disallowed operation state.
fn state() -> RuntimeError {
    error("DB_STATE")
}
/// Create the stable diagnostic for invalid database input.
fn invalid() -> RuntimeError {
    error("DB_INVALID_INPUT")
}
/// Create the runtime allocation failure used by bounded PostgreSQL buffers.
fn allocation() -> RuntimeError {
    error(xiao_runtime::ALLOCATION_CODE)
}
/// Map shared admission failures to the PostgreSQL intrinsic's stable limit identity.
fn admission_error(error: xiao_runtime_db::Error) -> RuntimeError {
    match error {
        xiao_runtime_db::Error::Limit => limit(),
        error => error.into(),
    }
}
/// Reserve capacity for a known element count and classify an allocation failure.
fn buffer<T>(n: usize) -> Result<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| allocation())?;
    Ok(v)
}
