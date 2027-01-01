//! Thread-local value slots belonging to a shared host request.

use std::any::Any;
use std::cell::{RefCell, RefMut};
use std::rc::{Rc, Weak};

use xiao_runtime::component_support::{ComponentHandle, ObjectPayload};
use xiao_runtime::{ObjectLayout, RuntimeError, RuntimeResult, RuntimeTypeTag, WeakHandle};
use xiao_runtime_db::{
    ConnectionPermit, ConnectionPhase, DbRequest, Driver, Error, Lease, Pool, Reservation, Resource,
};

use crate::{connection::Connection, resp::Response};

/// The public ledger admits at most eight live connections or results per request.
const LIVE: usize = 8;

thread_local! {
    static REQUESTS: RefCell<Vec<Weak<Request>>> = const { RefCell::new(Vec::new()) };
}

/// Same-thread contexts for one request share slots so drain can reclaim every local lease.
pub(crate) struct Request {
    pub(crate) db: DbRequest,
    pub(crate) connections: Registry<Session>,
    pub(crate) results: Registry<Response>,
}

impl Request {
    /// Enter this request on the current thread without making any handles transferable.
    pub(crate) fn local(db: DbRequest) -> Rc<Self> {
        REQUESTS.with_borrow_mut(|entries| {
            entries.retain(|entry| entry.strong_count() != 0);
            if let Some(request) = entries
                .iter()
                .filter_map(Weak::upgrade)
                .find(|request| request.db.same_request(&db))
            {
                return request;
            }
            let request = Rc::new(Self {
                db,
                connections: Registry::default(),
                results: Registry::default(),
            });
            entries.push(Rc::downgrade(&request));
            request
        })
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        let _ = REQUESTS.try_with(|entries| {
            if let Ok(mut entries) = entries.try_borrow_mut() {
                entries.retain(|entry| entry.strong_count() != 0);
            }
        });
    }
}

/// Direct and pooled handles use the same request-owned slot and command dispatch.
pub(crate) enum Session {
    Direct(Direct),
    Pooled(Lease<Connection>),
}

/// The connection drops before returning its physical capacity.
pub(crate) struct Direct {
    pub(crate) connection: Connection,
    pub(crate) permit: ConnectionPermit,
}

impl Drop for Direct {
    fn drop(&mut self) {
        let _ = self.permit.transition(ConnectionPhase::Closing);
    }
}

/// The data carried by an owning Redis runtime slot.
pub(crate) trait SlotValue: 'static {
    const TAG: RuntimeTypeTag;
    fn owned_bytes(&self) -> usize;
}

impl SlotValue for Session {
    const TAG: RuntimeTypeTag = RuntimeTypeTag::RedisConnection;
    fn owned_bytes(&self) -> usize {
        0
    }
}

impl SlotValue for Response {
    const TAG: RuntimeTypeTag = RuntimeTypeTag::RedisResult;
    fn owned_bytes(&self) -> usize {
        self.owned_bytes()
    }
}

/// Weak registrations permit both last-reference release and request cleanup.
pub(crate) struct Registry<T: SlotValue> {
    entries: RefCell<[Option<WeakHandle>; LIVE]>,
    resource: std::marker::PhantomData<T>,
}

impl<T: SlotValue> Default for Registry<T> {
    fn default() -> Self {
        Self {
            entries: RefCell::default(),
            resource: std::marker::PhantomData,
        }
    }
}

impl<T: SlotValue> Registry<T> {
    /// Reserve a runtime handle and, for outputs, a result ledger slot before backend work.
    pub(crate) fn reserve(&self, owner: &Rc<Request>) -> RuntimeResult<ComponentHandle> {
        let mut entries = self.entries.try_borrow_mut().map_err(|_| Error::State)?;
        let entry = entries
            .iter_mut()
            .find(|entry| {
                let Some(handle) = entry.as_ref().and_then(|weak| weak.upgrade().ok()) else {
                    return true;
                };
                ComponentHandle::from_strong_handle(handle)
                    .with_payload(T::TAG, |slot: &Slot<T>| {
                        slot.state.try_borrow().is_ok_and(|state| !state.active)
                    })
                    .unwrap_or(false)
            })
            .ok_or(Error::LimitExceeded)?;
        let result_permit = if T::TAG == RuntimeTypeTag::RedisResult {
            Some(
                owner
                    .db
                    .reserve(Driver::Redis, Resource::Result)
                    .map_err(legacy_limit)?,
            )
        } else {
            None
        };
        let handle = ComponentHandle::try_new(Slot::<T> {
            owner: Rc::downgrade(owner),
            state: RefCell::new(State {
                active: true,
                value: None,
                result_permit,
            }),
        })?;
        *entry = Some(handle.clone().into_strong_handle().downgrade());
        Ok(handle)
    }
}

impl Registry<Session> {
    /// Retire local leases during drain before waiting on other threads.
    pub(crate) fn reclaim(&self, pool: &Pool<Connection>) -> RuntimeResult<()> {
        let entries = self.entries.try_borrow().map_err(|_| Error::State)?;
        for handle in entries
            .iter()
            .flatten()
            .filter_map(|weak| weak.upgrade().ok())
        {
            with_slot::<Session, _>(&ComponentHandle::from_strong_handle(handle), |mut state| {
                if matches!(&state.value, Some(Session::Pooled(lease)) if pool.owns(lease)) {
                    state.close();
                }
            })?;
        }
        Ok(())
    }
}

impl<T: SlotValue> Drop for Registry<T> {
    fn drop(&mut self) {
        for entry in self.entries.get_mut().iter().flatten() {
            if let Ok(handle) = entry.upgrade() {
                let _ = ComponentHandle::from_strong_handle(handle)
                    .with_payload_mut(|slot: &mut Slot<T>| slot.state.get_mut().close());
            }
        }
    }
}

/// Aliases share one state. Closing a slot invalidates all aliases before returning its value.
pub(crate) struct State<T> {
    active: bool,
    pub(crate) value: Option<T>,
    result_permit: Option<Reservation>,
}

impl<T> State<T> {
    /// Take a connection or result away from its old generation.
    pub(crate) fn take(&mut self) -> Option<T> {
        self.active = false;
        self.value.take()
    }

    /// Destroy the value before releasing the slot's result charge.
    pub(crate) fn close(&mut self) {
        drop(self.take());
        self.result_permit = None;
    }
}

/// Runtime payload with weak thread-local request ownership.
struct Slot<T: SlotValue> {
    owner: Weak<Request>,
    state: RefCell<State<T>>,
}

impl<T: SlotValue> ObjectPayload for Slot<T> {
    fn type_tag(&self) -> RuntimeTypeTag {
        T::TAG
    }
    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(T::TAG)
    }
    fn owned_bytes(&self) -> usize {
        self.state
            .try_borrow()
            .ok()
            .and_then(|state| state.value.as_ref().map(T::owned_bytes))
            .unwrap_or(0)
    }
    fn on_drop(&mut self) -> RuntimeResult<()> {
        self.state.get_mut().close();
        Ok(())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Validate the dynamic tag, thread and request before authorization or inspecting liveness.
pub(crate) fn verify_slot<T: SlotValue>(
    owner: &Rc<Request>,
    handle: &ComponentHandle,
) -> RuntimeResult<()> {
    if handle.with_payload(T::TAG, |slot: &Slot<T>| {
        slot.owner.ptr_eq(&Rc::downgrade(owner))
    })? {
        Ok(())
    } else {
        Err(RuntimeError::resource_closed())
    }
}

/// Use an already verified slot and update runtime memory metadata on return.
pub(crate) fn with_slot<T: SlotValue, R>(
    handle: &ComponentHandle,
    action: impl FnOnce(RefMut<'_, State<T>>) -> R,
) -> RuntimeResult<R> {
    let result = handle.with_payload(T::TAG, |slot: &Slot<T>| {
        let state = slot.state.try_borrow_mut().map_err(|_| Error::State)?;
        Ok(action(state))
    })?;
    handle.refresh_memory_usage();
    result
}

/// Preserve the existing Redis error identity for its original connection/result caps.
pub(crate) fn legacy_limit(error: Error) -> Error {
    if error == Error::Limit {
        Error::LimitExceeded
    } else {
        error
    }
}
