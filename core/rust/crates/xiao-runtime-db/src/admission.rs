//! Authorization, deadlines and process-wide resource admission.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use xiao_intrinsics::{Capability, validate_capability_mask};
use xiao_runtime::{RuntimeError, RuntimeResult};

use crate::{Error, LeaseControl, Result, Stage, Timeout};

/// Check the complete grant before obtaining a clock, profile or external resource.
pub fn authorize(mask: u64, required: Capability) -> RuntimeResult<()> {
    xiao_runtime::component_support::values::require_capability(mask, required)
}

/// Request authorization is a ceiling, not a grant supplied by a callee.
#[derive(Clone, Copy)]
pub struct DbContext(u64);

impl DbContext {
    /// Capture a validated host grant.
    pub fn new(granted: u64) -> Result<Self> {
        validate_capability_mask(granted).map_err(|_| Error::InvalidOption)?;
        Ok(Self(granted))
    }

    /// Check before any profile lookup, clock access or I/O.
    pub fn network(self, requested: u64) -> Result<u64> {
        self.check(requested, Capability::DatabaseNetworkClockAndCrypto)
    }

    /// Local operations on owned data require only database.
    pub fn local(self, requested: u64) -> Result<()> {
        self.check(requested, Capability::Database).map(drop)
    }

    /// Validate the requested mask and require the capability in the intersection with the host grant.
    pub(crate) fn check(self, requested: u64, required: Capability) -> Result<u64> {
        validate_capability_mask(requested).map_err(|_| Error::InvalidOption)?;
        let actual = self.0 & requested;
        if let Some(missing) = required.missing_from(actual) {
            return Err(Error::Capability(missing.as_str()));
        }
        Ok(actual)
    }
}

/// Bounded, non-queuing process-wide reservation counter.
pub struct Quota<const LIMIT: usize>(AtomicUsize);

impl<const LIMIT: usize> Quota<LIMIT> {
    /// Creates a static counter with zero reservations.
    pub const fn new() -> Self {
        Self(AtomicUsize::new(0))
    }

    /// Retain the returned permit until the resource is destroyed.
    pub fn reserve(&'static self) -> Option<Permit> {
        self.0
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |used| {
                (used < LIMIT).then(|| used + 1)
            })
            .ok()?;
        Some(Permit(&self.0))
    }
}

impl<const LIMIT: usize> Default for Quota<LIMIT> {
    /// Initialize a quota with all reservations available.
    fn default() -> Self {
        Self::new()
    }
}

/// Releases a reservation on drop, including partial initialization.
pub struct Permit(&'static AtomicUsize);

impl Drop for Permit {
    /// Return the reserved slot to the process-wide quota.
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Host checkpoint and one absolute deadline, optionally shortened for a phase.
pub struct Budget<'a, E = RuntimeError> {
    check_host: &'a mut dyn FnMut() -> std::result::Result<(), E>,
    end: Option<Instant>,
    stage: Option<Instant>,
    progress: Option<Instant>,
    timed: bool,
    lease: Option<LeaseControl>,
}

impl<'a, E: From<Error>> Budget<'a, E> {
    /// Local operations use only the checkpoint until a timed operation begins.
    pub fn new(check_host: &'a mut dyn FnMut() -> std::result::Result<(), E>) -> Self {
        Self {
            check_host,
            end: None,
            stage: None,
            progress: None,
            timed: false,
            lease: None,
        }
    }

    /// Start the timed operation after checking its admission parameters.
    pub fn start(&mut self, ms: i64, max: i64, invalid: Error) -> std::result::Result<(), E> {
        if !(1..=max).contains(&ms) {
            return Err(invalid.into());
        }
        let end = Instant::now()
            .checked_add(Duration::from_millis(ms as u64))
            .ok_or(invalid)?;
        self.set_deadline(end);
        Ok(())
    }

    /// Include an enclosing deadline without extending the current operation.
    pub fn shorten(&mut self, until: Instant) {
        self.end = Some(self.end.map_or(until, |end| end.min(until)));
    }

    /// Carry an already configured call deadline into a new budget scope.
    pub fn set_deadline(&mut self, end: Instant) {
        self.shorten(end);
        self.timed = true;
    }

    /// Borrow the host checkpoint and timing state for an operation on a pool lease.
    pub fn during_lease(&mut self, lease: LeaseControl) -> Budget<'_, E> {
        Budget {
            check_host: self.check_host,
            end: self.end,
            stage: self.stage,
            progress: self.progress,
            timed: self.timed,
            lease: Some(lease),
        }
    }

    /// Apply the live lease cutoff to a single driver operation.
    pub fn bind_lease(&mut self, lease: LeaseControl) {
        self.lease = Some(lease);
    }

    /// Carry live pool control into synchronous backend callbacks.
    pub fn lease_control(&self) -> Option<LeaseControl> {
        self.lease.clone()
    }

    /// Include the live drain and physical expiry in an operation on an existing lease.
    pub fn watch_lease(&mut self, lease: LeaseControl) {
        self.lease = Some(lease);
    }

    /// Bound a phase independently of progress and the operation deadline.
    pub fn stage(&mut self, ms: u64) {
        let now = Instant::now();
        self.stage = Some(now.checked_add(Duration::from_millis(ms)).unwrap_or(now));
    }

    /// Apply the configured absolute timeout from the caller's entry instant.
    pub fn start_at(
        &mut self,
        start: Instant,
        kind: Timeout,
        requested: Option<i64>,
        driver_max_ms: Option<i64>,
    ) -> std::result::Result<(), E> {
        self.set_deadline(
            start
                .checked_add(kind.duration(requested, driver_max_ms)?)
                .ok_or(Error::Invalid)?,
        );
        Ok(())
    }

    /// Supply the default when needed and clamp an existing deadline to the per-call phase maximum.
    pub(super) fn bound(
        &mut self,
        kind: Timeout,
        driver_max_ms: Option<i64>,
    ) -> std::result::Result<(), E> {
        let (_, max) = kind.bounds();
        let requested = self.timed.then_some(driver_max_ms.unwrap_or(max).min(max));
        self.start_at(Instant::now(), kind, requested, driver_max_ms)
    }

    /// Start a phase with the common cap and an optional stricter driver allowance.
    pub fn start_stage(&mut self, phase: Stage, driver_cap: Option<Duration>) {
        let cap = phase.cap();
        let until = Instant::now().checked_add(cap.min(driver_cap.unwrap_or(cap)));
        if matches!(phase, Stage::NoProgress) {
            self.progress = until;
        } else {
            self.stage = until;
        }
    }

    /// End the phase while retaining all enclosing absolute deadlines.
    pub fn clear_stage(&mut self) {
        self.stage = None;
        self.progress = None;
    }

    /// Earliest absolute deadline among applicable enclosing and phase limits.
    pub fn deadline(&self) -> Option<Instant> {
        self.end
            .into_iter()
            .chain(self.stage)
            .chain(self.progress)
            .chain(self.lease.as_ref().and_then(LeaseControl::deadline))
            .min()
    }

    /// Check host control independently of local expiry so it can keep its identity.
    pub fn check_host(&mut self) -> std::result::Result<(), E> {
        (self.check_host)()
    }

    /// Inspect a local clock cutoff using the phase's error identity, after host control.
    pub fn remaining_as(&self, now: Instant, expired: Error) -> std::result::Result<Duration, E> {
        if let Some(lease) = &self.lease {
            lease.check()?;
        }
        match self.deadline() {
            Some(end) => end
                .checked_duration_since(now)
                .filter(|d| !d.is_zero())
                .ok_or_else(|| expired.into()),
            None => Ok(Duration::MAX),
        }
    }

    /// Check host cancellation before the local deadline.
    pub fn check(&mut self) -> std::result::Result<(), E> {
        self.remaining().map(drop)
    }

    /// Check the host, then return the remaining allowance for a timed wait.
    pub fn remaining(&mut self) -> std::result::Result<Duration, E> {
        self.check_host()?;
        self.remaining_as(Instant::now(), Error::Timeout)
    }
}

#[cfg(test)]
/// Exercises grant ordering, reservation limits and checkpoint precedence.
mod tests {
    use super::*;
    use crate::{MAX_VALUE, charge};

    #[test]
    /// Check the first reported missing capability for each partial grant and the default mask.
    fn network_order_and_default_deny() {
        let required = Capability::DatabaseNetworkClockAndCrypto;
        assert_eq!(xiao_intrinsics::DEFAULT_CAPABILITY_MASK, 0x7f);
        for (mask, missing) in [
            (0x10a, Capability::Database),
            (0x302, Capability::Network),
            (0x308, Capability::Clock),
            (0x20a, Capability::Crypto),
        ] {
            assert_eq!(required.missing_from(mask), Some(missing));
            assert_eq!(
                authorize(mask, required).unwrap_err().code(),
                "X06-RUNTIME-026"
            );
        }
        authorize(0x30a, required).unwrap();
        authorize(0x200, Capability::Database).unwrap();
    }

    #[test]
    /// Check slot reuse after a permit is dropped and exact charging at the byte limit.
    fn exact_limit_and_release() {
        /// Single reservation slot used to check admission at capacity.
        static LIVE: Quota<1> = Quota::new();
        let lease = LIVE.reserve().unwrap();
        assert!(LIVE.reserve().is_none());
        drop(lease);
        assert!(LIVE.reserve().is_some());
        let mut left = MAX_VALUE;
        assert!(charge(&mut left, usize::MAX).is_err());
        charge(&mut left, MAX_VALUE).unwrap();
        assert!(charge(&mut left, 1).is_err());
    }
    #[test]
    /// Verify that both request and host masks can independently deny a capability.
    fn intersection_never_elevates() {
        for (grant, missing) in [
            (0x7f, "database"),
            (0x200, "network"),
            (0x208, "clock"),
            (0x20a, "crypto"),
        ] {
            let err = DbContext::new(grant).unwrap().network(0x3ff).unwrap_err();
            assert_eq!(err, Error::Capability(missing));
            assert_eq!(err.code(), "X06-RUNTIME-026");
            assert_eq!(DbContext::new(0x3ff).unwrap().network(grant), Err(err));
        }
        assert!(DbContext::new(0x400).is_err());
        assert!(DbContext::new(0x200).unwrap().local(0x200).is_ok());
    }

    #[test]
    /// Verify that cancellation is observed even when the operation deadline has elapsed.
    fn cancellation_precedes_expiry() {
        let mut checkpoint = || Err(Error::Cancelled);
        let mut budget = Budget::new(&mut checkpoint);
        budget.shorten(Instant::now());
        assert_eq!(budget.check(), Err(Error::Cancelled));
    }

    #[test]
    /// A new no-progress observation cannot extend a shorter stage or enclosing deadline.
    fn phase_and_progress_deadlines_combine_with_enclosing_deadlines() {
        let mut check = || Ok::<_, Error>(());
        let mut budget = Budget::new(&mut check);
        budget.start_stage(Stage::Dns, None);
        let dns = budget.deadline().unwrap();
        budget.start_stage(Stage::NoProgress, None);
        assert_eq!(budget.deadline(), Some(dns));
        let root = Instant::now() - Duration::from_millis(1);
        budget.shorten(root);
        budget.clear_stage();
        assert_eq!(budget.deadline(), Some(root));
        assert_eq!(budget.check(), Err(Error::Timeout));
    }
}
