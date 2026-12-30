//! Synchronous PostgreSQL v3 client, shared by the VM and C ABI.

use std::cell::RefCell;
use std::rc::Rc;
use xiao_runtime::{RuntimeError, RuntimeResult as Result};
use xiao_runtime_db::{
    Budget, MAX_BIND_BYTES, MAX_COLUMNS, MAX_PARAMS, MAX_ROWS, MAX_SQL, MAX_VALUE, Permit, Quota,
    charge, error, limit, valid_identifier,
};
use zeroize::Zeroizing;

mod abi;
mod auth;
mod context;
#[cfg(any(test, feature = "pg-evidence"))]
#[doc(hidden)]
pub mod fixture;
mod query;
mod session;
#[cfg(test)]
mod tests;
mod transport;
mod wire;

pub use context::PgContext;
pub use xiao_runtime::component_support::values::Failure;

/// Trusted PostgreSQL host binding with a single-use, zeroizing ASCII credential.
pub type Profile = xiao_runtime_db::NetworkProfile<Zeroizing<Vec<u8>>>;

type Provider = Rc<dyn Fn(&str) -> Option<Profile>>;
thread_local! {
    static HOST: RefCell<Option<Provider>> = const { RefCell::new(None) };
}

/// Bind an explicit execution domain on the calling thread. No propagation to other tasks.
/// The callback must supply a fresh, already authorized credential without blocking.
pub fn with_profiles<T>(
    provider: impl Fn(&str) -> Option<Profile> + 'static,
    run: impl FnOnce() -> T,
) -> T {
    struct Restore(Option<Provider>);
    impl Drop for Restore {
        fn drop(&mut self) {
            HOST.replace(self.0.take());
        }
    }
    let _restore = Restore(HOST.replace(Some(Rc::new(provider))));
    run()
}

fn profile(alias: &str) -> Result<Profile> {
    let invalid = || error("DB_CONFIG");
    if !valid_identifier(alias, 64, true) {
        return Err(invalid());
    }
    let resolver = HOST.with_borrow(Clone::clone).ok_or_else(invalid)?;
    let profile = resolver(alias).ok_or_else(invalid)?;
    if !valid_identifier(&profile.user, 63, true)
        || !valid_identifier(&profile.database, 63, true)
        || !(1..=1024).contains(&profile.password.len())
        || !profile.password.iter().all(|b| (32..=126).contains(b))
    {
        return Err(invalid());
    }
    Ok(profile)
}

fn protocol() -> RuntimeError {
    error("DB_PROTOCOL")
}
fn state() -> RuntimeError {
    error("DB_STATE")
}
fn invalid() -> RuntimeError {
    error("DB_INVALID_INPUT")
}
fn allocation() -> RuntimeError {
    error(xiao_runtime::ALLOCATION_CODE)
}
fn buffer<T>(n: usize) -> Result<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| allocation())?;
    Ok(v)
}
