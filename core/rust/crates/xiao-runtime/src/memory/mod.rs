//! 不透明对象头、强/弱句柄和可插拔计数策略。
//!
//! 句柄是 Runtime 与后续 VM/LLVM 的唯一对象边界。对象头不暴露给语言层；
//! 本阶段使用单线程非原子计数，但通过策略接口保留未来原子实现的位置。

use std::alloc::{Layout, alloc};
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt::{self, Debug, Formatter};
use std::fs;
use std::marker::PhantomData;
use std::mem::{ManuallyDrop, MaybeUninit};
use std::path::PathBuf;
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use crate::errors::{RuntimeError, RuntimeResult};

/// 运行期释放动作类别。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseAction {
    /// 归还一个强引用。
    StrongRelease,
    /// 销毁对象载荷。
    Destroy,
    /// 归还一个弱引用。
    WeakRelease,
    /// 释放不透明并发句柄盒子。
    ConcurrencyRelease,
    /// 释放共享强句柄别名。
    SharedRelease,
    /// 销毁共享对象载荷。
    SharedDestroy,
    /// 释放拥有型锁守卫。
    LockGuardRelease,
}

impl ReleaseAction {
    /// 返回差分报告使用的稳定动作名称。
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StrongRelease => "strong_release",
            Self::Destroy => "destroy",
            Self::WeakRelease => "weak_release",
            Self::ConcurrencyRelease => "concurrency_release",
            Self::SharedRelease => "shared_release",
            Self::SharedDestroy => "shared_destroy",
            Self::LockGuardRelease => "lock_guard_release",
        }
    }
}

/// 一条运行期对象释放事件。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseEvent {
    /// 当前追踪会话中的单调序号。
    pub sequence: u64,
    /// 当前追踪会话分配的稳定对象身份。
    pub object_id: u64,
    /// 释放动作。
    pub action: ReleaseAction,
}

#[derive(Default)]
struct ReleaseTraceState {
    enabled: bool,
    next_object_id: u64,
    next_sequence: u64,
    path: Option<PathBuf>,
    events: Vec<ReleaseEvent>,
    external_objects: HashMap<usize, u64>,
}

/// 原生入口使用的跨线程释放追踪会话。
///
/// VM 的 `start_release_trace` 继续保持线程局部语义；只有 C ABI 通过环境变量开启
/// 的会话使用这里的共享状态，确保 trampoline 子线程的释放事件也能回到同一份差分文件。
struct NativeReleaseTraceState {
    path: Option<PathBuf>,
    next_object_id: u64,
    next_sequence: u64,
    events: Vec<ReleaseEvent>,
    external_objects: HashMap<usize, u64>,
}

thread_local! {
    static RELEASE_TRACE: RefCell<ReleaseTraceState> = RefCell::new(ReleaseTraceState::default());
}

fn native_release_trace() -> &'static Mutex<Option<NativeReleaseTraceState>> {
    static TRACE: OnceLock<Mutex<Option<NativeReleaseTraceState>>> = OnceLock::new();
    TRACE.get_or_init(|| Mutex::new(None))
}

#[cfg(test)]
pub(crate) fn native_release_trace_test_lock() -> &'static Mutex<()> {
    static LOCK: Mutex<()> = Mutex::new(());
    &LOCK
}

#[cfg(test)]
pub(crate) fn start_native_release_trace_for_test() {
    start_native_release_trace_to_path_for_test(None);
}

#[cfg(test)]
pub(crate) fn start_native_release_trace_to_path_for_test(path: Option<PathBuf>) {
    if let Some(path) = &path {
        let _ = fs::write(path, []);
    }
    let mut native = native_release_trace().lock().expect("原生释放追踪锁未中毒");
    *native = Some(NativeReleaseTraceState {
        path,
        next_object_id: 1,
        next_sequence: 0,
        events: Vec::new(),
        external_objects: HashMap::new(),
    });
}

#[cfg(test)]
pub(crate) fn take_native_release_events_for_test() -> Vec<ReleaseEvent> {
    native_release_trace()
        .lock()
        .expect("原生释放追踪锁未中毒")
        .take()
        .map_or_else(Vec::new, |trace| trace.events)
}

/// 一次运行期释放追踪会话的作用域。
pub struct ReleaseTraceGuard {
    previous_enabled: bool,
    previous_path: Option<PathBuf>,
}

impl Drop for ReleaseTraceGuard {
    fn drop(&mut self) {
        RELEASE_TRACE.with(|trace| {
            let mut trace = trace.borrow_mut();
            trace.enabled = self.previous_enabled;
            trace.path = self.previous_path.take();
        });
    }
}

/// 在当前线程开启运行期释放事件追踪。
#[must_use]
pub fn start_release_trace() -> ReleaseTraceGuard {
    RELEASE_TRACE.with(|trace| {
        let mut trace = trace.borrow_mut();
        let guard = ReleaseTraceGuard {
            previous_enabled: trace.enabled,
            previous_path: trace.path.take(),
        };
        trace.enabled = true;
        trace.next_object_id = 1;
        trace.next_sequence = 0;
        trace.path = None;
        trace.events.clear();
        trace.external_objects.clear();
        guard
    })
}

/// 按原生产物环境变量开启释放追踪；缺少路径时保持默认关闭。
pub fn start_release_trace_from_env() {
    let path = std::env::var_os("XIAO_RUNTIME_RELEASE_TRACE_PATH").map(PathBuf::from);
    RELEASE_TRACE.with(|trace| {
        let mut trace = trace.borrow_mut();
        // 环境变量入口改用跨线程会话；保留局部槽关闭，避免同一事件被记录两次。
        trace.enabled = false;
        trace.next_object_id = 1;
        trace.next_sequence = 0;
        trace.path = None;
        trace.events.clear();
        trace.external_objects.clear();
    });
    if let Some(path) = &path {
        let _ = fs::write(path, []);
    }
    let mut native = native_release_trace().lock().expect("原生释放追踪锁未中毒");
    *native = path.map(|path| NativeReleaseTraceState {
        path: Some(path),
        next_object_id: 1,
        next_sequence: 0,
        events: Vec::new(),
        external_objects: HashMap::new(),
    });
}

/// 取出当前线程已经记录的释放事件。
#[must_use]
pub fn take_release_events() -> Vec<ReleaseEvent> {
    RELEASE_TRACE.with(|trace| std::mem::take(&mut trace.borrow_mut().events))
}

/// 将当前线程释放事件写入原生产物指定的差分文件。
pub fn flush_release_trace() {
    if let Some(path) = native_release_trace()
        .lock()
        .expect("原生释放追踪锁未中毒")
        .as_ref()
        .and_then(|trace| trace.path.clone())
    {
        if let Ok(file) = fs::OpenOptions::new().append(true).open(path) {
            let _ = file.sync_data();
        }
        // 保持会话有效；根线程 flush 后完成的 detached/worker 释放继续追加事件。
        return;
    }
    let (path, events) = RELEASE_TRACE.with(|trace| {
        let mut trace = trace.borrow_mut();
        (trace.path.clone(), std::mem::take(&mut trace.events))
    });
    let Some(path) = path else {
        return;
    };
    write_release_events(path, events);
}

fn write_release_events(path: PathBuf, events: Vec<ReleaseEvent>) {
    let mut output = String::new();
    for event in events {
        output.push_str(&format!(
            "{}\t{}\t{}\n",
            event.sequence,
            event.object_id,
            event.action.as_str()
        ));
    }
    let _ = fs::write(path, output);
}

fn append_native_event(trace: &NativeReleaseTraceState, event: &ReleaseEvent) {
    use std::io::Write;
    if let Some(path) = &trace.path
        && let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path)
    {
        let _ = writeln!(
            file,
            "{}\t{}\t{}",
            event.sequence,
            event.object_id,
            event.action.as_str()
        );
    }
}

fn trace_object_allocation() -> u64 {
    if let Some(object_id) = RELEASE_TRACE.with(|trace| {
        let mut trace = trace.borrow_mut();
        if !trace.enabled {
            return None;
        }
        let object_id = trace.next_object_id;
        trace.next_object_id = trace.next_object_id.saturating_add(1);
        Some(object_id)
    }) {
        return object_id;
    }
    if let Some(object_id) = native_release_trace()
        .lock()
        .expect("原生释放追踪锁未中毒")
        .as_mut()
        .map(|trace| {
            let object_id = trace.next_object_id;
            trace.next_object_id = trace.next_object_id.saturating_add(1);
            object_id
        })
    {
        return object_id;
    }
    0
}

fn trace_release(object_id: u64, action: ReleaseAction) {
    let local_enabled = RELEASE_TRACE.with(|trace| {
        let mut trace = trace.borrow_mut();
        if !trace.enabled {
            return false;
        }
        if object_id != 0 {
            let sequence = trace.next_sequence;
            trace.next_sequence = trace.next_sequence.saturating_add(1);
            trace.events.push(ReleaseEvent {
                sequence,
                object_id,
                action,
            });
        }
        true
    });
    if local_enabled {
        return;
    }
    if let Some(trace) = native_release_trace()
        .lock()
        .expect("原生释放追踪锁未中毒")
        .as_mut()
    {
        if object_id != 0 {
            let sequence = trace.next_sequence;
            trace.next_sequence = trace.next_sequence.saturating_add(1);
            let event = ReleaseEvent {
                sequence,
                object_id,
                action,
            };
            append_native_event(trace, &event);
            trace.events.push(event);
        }
    }
}

/// 将 Runtime 堆对象之外的释放事件汇入当前原生跨线程追踪会话。
pub(crate) fn record_external_release(object_key: usize, action: ReleaseAction) {
    if object_key == 0 {
        return;
    }
    let local_recorded = RELEASE_TRACE.with(|trace| {
        let mut trace = trace.borrow_mut();
        if !trace.enabled {
            return false;
        }
        let object_id = if let Some(object_id) = trace.external_objects.get(&object_key) {
            *object_id
        } else {
            let object_id = trace.next_object_id;
            trace.next_object_id = trace.next_object_id.saturating_add(1);
            trace.external_objects.insert(object_key, object_id);
            object_id
        };
        let sequence = trace.next_sequence;
        trace.next_sequence = trace.next_sequence.saturating_add(1);
        trace.events.push(ReleaseEvent {
            sequence,
            object_id,
            action,
        });
        true
    });
    if local_recorded {
        return;
    }
    let Ok(mut native) = native_release_trace().lock() else {
        return;
    };
    let Some(trace) = native.as_mut() else {
        return;
    };
    let object_id = if let Some(object_id) = trace.external_objects.get(&object_key) {
        *object_id
    } else {
        let object_id = trace.next_object_id;
        trace.next_object_id = trace.next_object_id.saturating_add(1);
        trace.external_objects.insert(object_key, object_id);
        object_id
    };
    let sequence = trace.next_sequence;
    trace.next_sequence = trace.next_sequence.saturating_add(1);
    let event = ReleaseEvent {
        sequence,
        object_id,
        action,
    };
    append_native_event(trace, &event);
    trace.events.push(event);
}

/// Forget an external allocation after its final weak handle is released.
pub(crate) fn forget_external_release_object(object_key: usize) {
    if let Ok(mut native) = native_release_trace().lock()
        && let Some(trace) = native.as_mut()
    {
        trace.external_objects.remove(&object_key);
    }
    RELEASE_TRACE.with(|trace| {
        trace.borrow_mut().external_objects.remove(&object_key);
    });
}

/// Runtime 堆对象的类型标签。
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeTypeTag {
    /// 不可变字符串对象。
    String,
    /// 表实例或单例表对象。
    Table,
    /// 数组对象。
    Array,
    /// 元组对象。
    Tuple,
    /// 无序字典表对象。
    DictTable,
    /// 顺序稳定的字典列对象。
    DictColumn,
    /// 集合对象。
    Set,
    /// JSON 与 TOML 共用的不可变值节点。
    JsonValue,
    /// 规范系数与 scale 组成的 B5 十进制值。
    Decimal,
    /// 正分母最简分数组成的 B5 有理数值。
    Fraction,
    /// 显式的 B5 无符号 64 位随机状态。
    RandomState,
    /// 持有查找和整串匹配 NFA 的不可变正则程序。
    RegexProgram,
    /// VM 随机秘密的内部载荷。
    Secret,
    /// VM AEAD 密钥的内部载荷。
    AeadKey,
    /// VM TLS 会话的内部载荷。
    TlsSession,
    /// 线程局部的 HttpClient 对象。
    HttpClient,
    /// 线程局部的 HttpResponse 对象。
    HttpResponse,
    /// 请求内单节点 Redis 连接。
    RedisConnection,
    /// 独立物化的 Redis 结果。
    RedisResult,
    /// 线程局部的 HttpServer 对象。
    HttpServer,
    /// 线程局部的 HttpRequest 对象。
    HttpRequest,
    /// Request-local `SqliteConn` handle.
    SqliteConn,
    /// Request-local `SqliteStmt` handle.
    SqliteStmt,
    /// Request-local `SqliteTx` handle.
    SqliteTx,
    /// Request-local `SqliteResult` handle.
    SqliteResult,
    /// Request-local PostgresConn handle.
    PostgresConn,
    /// Request-local PostgresTx handle.
    PostgresTx,
    /// Request-local PostgresStmt handle.
    PostgresStmt,
    /// Request-local PostgresResult handle.
    PostgresResult,
    /// Request-local MysqlConn handle.
    MysqlConn,
    /// Request-local MysqlStmt handle.
    MysqlStmt,
    /// Request-local MysqlTx handle.
    MysqlTx,
    /// Request-local MysqlResult handle.
    MysqlResult,
    /// 为后续 Runtime 扩展保留的用户对象标签。
    Custom(u32),
}

impl RuntimeTypeTag {
    /// 返回稳定的调试名称。
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::String => "str",
            Self::Table => "table",
            Self::Array => "array",
            Self::Tuple => "tuple",
            Self::DictTable => "dict_table",
            Self::DictColumn => "dict_column",
            Self::Set => "set",
            Self::JsonValue => "json_value",
            Self::Decimal => "decimal",
            Self::Fraction => "fraction",
            Self::RandomState => "random_state",
            Self::RegexProgram => "regex_program",
            Self::Secret => "Secret",
            Self::AeadKey => "AeadKey",
            Self::TlsSession => "TlsSession",
            Self::HttpClient => "HttpClient",
            Self::HttpResponse => "HttpResponse",
            Self::RedisConnection => "RedisConnection",
            Self::RedisResult => "RedisResult",
            Self::HttpServer => "HttpServer",
            Self::HttpRequest => "HttpRequest",
            Self::SqliteConn => "SqliteConn",
            Self::SqliteStmt => "SqliteStmt",
            Self::SqliteTx => "SqliteTx",
            Self::SqliteResult => "SqliteResult",
            Self::PostgresConn => "PostgresConn",
            Self::PostgresTx => "PostgresTx",
            Self::PostgresStmt => "PostgresStmt",
            Self::PostgresResult => "PostgresResult",
            Self::MysqlConn => "MysqlConn",
            Self::MysqlStmt => "MysqlStmt",
            Self::MysqlTx => "MysqlTx",
            Self::MysqlResult => "MysqlResult",
            Self::Custom(_) => "custom",
        }
    }
}

/// 对象头中的布局摘要。
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ObjectLayout {
    /// 类型标签。
    pub type_tag: RuntimeTypeTag,
    /// 载荷大小（字节）。
    pub payload_size: usize,
    /// 载荷对齐要求（字节）。
    pub payload_align: usize,
}

impl ObjectLayout {
    /// 从类型标签和 Rust 类型布局创建摘要。
    #[must_use]
    pub const fn for_type<T>(type_tag: RuntimeTypeTag) -> Self {
        Self {
            type_tag,
            payload_size: std::mem::size_of::<T>(),
            payload_align: std::mem::align_of::<T>(),
        }
    }

    /// 返回对象头与固定载荷的分配字节数。
    pub(crate) const fn allocation_overhead(self) -> usize {
        std::mem::size_of::<ObjectHeader>().saturating_add(self.payload_size)
    }
}

/// 引用计数的可插拔算术策略。
///
/// 当前对象头仍使用 `Cell<usize>` 保存计数；未来原子策略可以复用相同的
/// 溢出/下溢契约，并在独立对象头实现中提供原子存储。
pub trait RefCountStrategy: Sync {
    /// 增加一个计数并返回新值。
    fn increment(&self, current: usize) -> RuntimeResult<usize>;
    /// 减少一个计数并返回新值。
    fn decrement(&self, current: usize) -> RuntimeResult<usize>;
    /// 返回策略名称。
    fn name(&self) -> &'static str;
}

/// 首版单线程非原子引用计数策略。
#[derive(Clone, Copy, Debug, Default)]
pub struct NonAtomicRefCount;

impl RefCountStrategy for NonAtomicRefCount {
    /// 使用 checked 加法拒绝计数溢出。
    fn increment(&self, current: usize) -> RuntimeResult<usize> {
        current
            .checked_add(1)
            .ok_or_else(|| RuntimeError::refcount_invariant("强/弱引用计数溢出"))
    }

    /// 使用 checked 减法拒绝计数下溢。
    fn decrement(&self, current: usize) -> RuntimeResult<usize> {
        current
            .checked_sub(1)
            .ok_or_else(|| RuntimeError::refcount_invariant("强/弱引用计数下溢"))
    }

    /// 返回策略名称。
    fn name(&self) -> &'static str {
        "non-atomic"
    }
}

/// 首版对象头共享的非原子计数策略实例。
static NON_ATOMIC_REFCOUNT: NonAtomicRefCount = NonAtomicRefCount;

/// 当前可选择的引用计数策略身份。
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CounterStrategyKind {
    /// 单线程非原子策略。
    NonAtomic,
}

impl CounterStrategyKind {
    /// 返回策略实现。
    #[must_use]
    pub fn implementation(self) -> &'static dyn RefCountStrategy {
        match self {
            Self::NonAtomic => &NON_ATOMIC_REFCOUNT,
        }
    }

    /// 返回稳定名称。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.implementation().name()
    }
}

/// Runtime 堆对象载荷的内部协议。
#[doc(hidden)]
pub trait ObjectPayload: Any {
    /// 返回载荷类型标签。
    fn type_tag(&self) -> RuntimeTypeTag;
    /// 返回载荷布局摘要。
    fn layout(&self) -> ObjectLayout;
    /// 返回载荷额外拥有的堆存储字节数，不重复计算其他 Runtime 对象。
    fn owned_bytes(&self) -> usize {
        0
    }
    /// 在最后一个强引用释放前执行用户可观察的释放钩子。
    fn on_drop(&mut self) -> RuntimeResult<()>;
    /// 暴露只读 `Any` 视图供载荷类型安全下转型。
    fn as_any(&self) -> &dyn Any;
    /// 暴露可变 `Any` 视图供载荷类型安全下转型。
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

#[repr(C)]
/// Runtime 对象的私有不透明头，承载计数和销毁状态。
struct ObjectHeader {
    type_tag: RuntimeTypeTag,
    object_id: u64,
    strong_count: Cell<usize>,
    weak_count: Cell<usize>,
    layout: ObjectLayout,
    strategy: &'static dyn RefCountStrategy,
    destroyed: Cell<bool>,
    accounted_bytes: Cell<u64>,
    measurement: Option<Arc<MemoryCounter>>,
    payload: ManuallyDrop<RefCell<Box<dyn ObjectPayload>>>,
}

/// 一次运行的对象存活字节计数；每个对象头只归属于创建它的运行。
#[derive(Default)]
struct MemoryCounter {
    current: AtomicU64,
    peak: AtomicU64,
}

impl MemoryCounter {
    /// 更新当前存活字节数及历史峰值。
    fn add(&self, bytes: u64) {
        let current = self
            .current
            .fetch_add(bytes, Ordering::Relaxed)
            .saturating_add(bytes);
        self.peak.fetch_max(current, Ordering::Relaxed);
    }

    /// 对象释放或收缩时扣除对应字节数。
    fn subtract(&self, bytes: u64) {
        self.current.fetch_sub(bytes, Ordering::Relaxed);
    }
}

thread_local! {
    /// 当前线程的运行测量；对象头保留自身归属，释放时不依赖此线程状态。
    static ACTIVE_MEASUREMENT: RefCell<Option<Arc<MemoryCounter>>> = const { RefCell::new(None) };
}

/// 本次运行的 Runtime 对象内存测量作用域。
pub struct MemoryMeasurement {
    counter: Arc<MemoryCounter>,
    previous: Option<Arc<MemoryCounter>>,
}

impl MemoryMeasurement {
    /// 返回本次运行期间同时存活的 Runtime 对象峰值字节数。
    #[must_use]
    pub fn peak_live_bytes(&self) -> u64 {
        self.counter.peak.load(Ordering::Relaxed)
    }
}

impl Drop for MemoryMeasurement {
    /// 恢复外层测量作用域，嵌套运行互不覆盖。
    fn drop(&mut self) {
        ACTIVE_MEASUREMENT.with(|active| *active.borrow_mut() = self.previous.take());
    }
}

/// 为一次同步运行建立独立的 Runtime 对象内存测量。
#[must_use]
pub fn start_memory_measurement() -> MemoryMeasurement {
    let counter = Arc::new(MemoryCounter::default());
    let previous = ACTIVE_MEASUREMENT.with(|active| active.borrow_mut().replace(counter.clone()));
    MemoryMeasurement { counter, previous }
}

/// 强拥有的不透明 Runtime 句柄。
///
/// 当前句柄明确保持单线程边界。下面两个编译失败示例是边界回归：句柄不能移动到
/// 线程，也不能作为跨线程只读共享值；未来若要改变该边界，必须先冻结新的共享句柄 ABI。
///
/// ```compile_fail
/// use xiao_runtime::StrongHandle;
///
/// fn move_to_thread(handle: StrongHandle) {
///     std::thread::spawn(move || drop(handle));
/// }
///
/// fn main() {}
/// ```
///
/// ```compile_fail
/// use xiao_runtime::StrongHandle;
///
/// fn require_sync<T: Sync>() {}
///
/// fn main() {
///     require_sync::<StrongHandle>();
/// }
/// ```
pub struct StrongHandle {
    ptr: NonNull<ObjectHeader>,
    // 明确把首版句柄标为单线程，避免自动实现 Send/Sync。
    _single_thread: PhantomData<Rc<()>>,
}

/// 不拥有目标对象生命周期的弱 Runtime 句柄。
///
/// 弱句柄与强句柄共享同一单线程边界；它的升级也不能绕过该边界。
///
/// ```compile_fail
/// use xiao_runtime::WeakHandle;
///
/// fn move_to_thread(handle: WeakHandle) {
///     std::thread::spawn(move || drop(handle));
/// }
///
/// fn main() {}
/// ```
///
/// ```compile_fail
/// use xiao_runtime::WeakHandle;
///
/// fn require_sync<T: Sync>() {}
///
/// fn main() {
///     require_sync::<WeakHandle>();
/// }
/// ```
pub struct WeakHandle {
    ptr: NonNull<ObjectHeader>,
    _single_thread: PhantomData<Rc<()>>,
}

impl Debug for StrongHandle {
    /// 输出不泄漏载荷内容的句柄摘要。
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StrongHandle")
            .field("type_tag", &self.type_tag())
            .field("strong_count", &self.strong_count())
            .field("weak_count", &self.weak_count())
            .finish()
    }
}

impl Debug for WeakHandle {
    /// 输出不泄漏载荷内容的弱句柄摘要。
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WeakHandle")
            .field("type_tag", &self.type_tag())
            .field("alive", &self.is_alive())
            .field("strong_count", &self.strong_count())
            .finish()
    }
}

impl StrongHandle {
    /// 返回对象类型标签。
    #[must_use]
    pub fn type_tag(&self) -> RuntimeTypeTag {
        // 句柄只要能构造出来就始终指向仍保留对象头的分配。
        unsafe { self.ptr.as_ref().type_tag }
    }

    /// 返回对象布局摘要。
    #[must_use]
    pub fn layout(&self) -> ObjectLayout {
        unsafe { self.ptr.as_ref().layout }
    }

    /// 返回强引用计数。
    #[must_use]
    pub fn strong_count(&self) -> usize {
        unsafe { self.ptr.as_ref().strong_count.get() }
    }

    /// 返回弱引用计数（包含对象头的隐式弱引用）。
    #[must_use]
    pub fn weak_count(&self) -> usize {
        unsafe { self.ptr.as_ref().weak_count.get() }
    }

    /// 返回当前计数策略名称。
    #[must_use]
    pub fn counter_strategy(&self) -> &'static str {
        unsafe { self.ptr.as_ref().strategy.name() }
    }

    /// 判断载荷是否已经被最后一个强引用销毁。
    #[must_use]
    pub fn is_alive(&self) -> bool {
        unsafe { !self.ptr.as_ref().destroyed.get() }
    }

    /// 判断两个强句柄是否指向同一个对象头。
    #[must_use]
    pub(crate) fn same_object(&self, other: &Self) -> bool {
        self.ptr == other.ptr
    }

    /// 创建一个不拥有对象生命周期的弱句柄。
    #[must_use]
    pub fn downgrade(&self) -> WeakHandle {
        self.try_downgrade()
            .expect("弱引用计数溢出违反 Runtime 不变量")
    }

    /// 创建弱句柄并显式返回计数错误。
    pub fn try_downgrade(&self) -> RuntimeResult<WeakHandle> {
        let header = unsafe { self.ptr.as_ref() };
        let count = header.strategy.increment(header.weak_count.get())?;
        header.weak_count.set(count);
        Ok(WeakHandle {
            ptr: self.ptr,
            _single_thread: PhantomData,
        })
    }

    /// 尝试克隆强句柄并显式处理计数溢出。
    pub fn try_clone(&self) -> RuntimeResult<Self> {
        let header = unsafe { self.ptr.as_ref() };
        if header.destroyed.get() || header.strong_count.get() == 0 {
            return Err(RuntimeError::use_after_release());
        }
        let count = header.strategy.increment(header.strong_count.get())?;
        header.strong_count.set(count);
        Ok(Self {
            ptr: self.ptr,
            _single_thread: PhantomData,
        })
    }

    /// 立即释放一个强句柄；若它是最后一个强句柄，返回 `drop` 错误。
    pub fn try_release(self) -> RuntimeResult<()> {
        let this = ManuallyDrop::new(self);
        unsafe { release_strong(this.ptr) }
    }

    /// 在载荷仍存活时只读访问一个内部对象类型。
    pub(crate) fn with_payload<T: Any, R>(
        &self,
        expected: RuntimeTypeTag,
        callback: impl FnOnce(&T) -> R,
    ) -> RuntimeResult<R> {
        with_payload(self.ptr, expected, callback)
    }

    /// 在载荷仍存活时可变访问一个内部对象类型。
    pub(crate) fn with_payload_mut<T: Any, R>(
        &self,
        expected: RuntimeTypeTag,
        callback: impl FnOnce(&mut T) -> R,
    ) -> RuntimeResult<R> {
        with_payload_mut(self.ptr, expected, callback)
    }

    /// 在内部可变对象通过间接可变性修改后刷新其计量大小。
    pub(crate) fn refresh_memory_usage(&self) {
        refresh_memory_usage(self.ptr);
    }
}

impl Clone for StrongHandle {
    /// 克隆强句柄并在计数溢出时显式 panic；可恢复调用方请使用 [`Self::try_clone`]。
    fn clone(&self) -> Self {
        self.try_clone().expect("强引用计数溢出违反 Runtime 不变量")
    }
}

impl Drop for StrongHandle {
    /// 在句柄离开 Rust 作用域时执行确定性释放。
    fn drop(&mut self) {
        // Drop trait 无法返回错误；显式 API `try_release` 会把最后一个
        // `drop` 错误交给调用方，隐式路径仍完成释放并保持对象不泄漏。
        let _ = unsafe { release_strong(self.ptr) };
    }
}

impl WeakHandle {
    /// 返回对象类型标签；对象头在弱句柄存活期间仍然存在。
    #[must_use]
    pub fn type_tag(&self) -> RuntimeTypeTag {
        unsafe { self.ptr.as_ref().type_tag }
    }

    /// 返回强引用计数。
    #[must_use]
    pub fn strong_count(&self) -> usize {
        unsafe { self.ptr.as_ref().strong_count.get() }
    }

    /// 判断目标载荷是否仍存活。
    #[must_use]
    pub fn is_alive(&self) -> bool {
        unsafe {
            let header = self.ptr.as_ref();
            !header.destroyed.get() && header.strong_count.get() > 0
        }
    }

    /// 尝试克隆弱句柄并显式处理计数溢出。
    pub fn try_clone(&self) -> RuntimeResult<Self> {
        let header = unsafe { self.ptr.as_ref() };
        let count = header.strategy.increment(header.weak_count.get())?;
        header.weak_count.set(count);
        Ok(Self {
            ptr: self.ptr,
            _single_thread: PhantomData,
        })
    }

    /// 尝试将弱句柄升级为强句柄。
    pub fn upgrade(&self) -> RuntimeResult<StrongHandle> {
        let header = unsafe { self.ptr.as_ref() };
        if header.destroyed.get() || header.strong_count.get() == 0 {
            return Err(RuntimeError::weak_upgrade());
        }
        let count = header.strategy.increment(header.strong_count.get())?;
        header.strong_count.set(count);
        Ok(StrongHandle {
            ptr: self.ptr,
            _single_thread: PhantomData,
        })
    }
}

impl Clone for WeakHandle {
    /// 克隆弱句柄并在计数溢出时显式 panic。
    fn clone(&self) -> Self {
        let header = unsafe { self.ptr.as_ref() };
        let count = header
            .strategy
            .increment(header.weak_count.get())
            .expect("弱引用计数溢出违反 Runtime 不变量");
        header.weak_count.set(count);
        Self {
            ptr: self.ptr,
            _single_thread: PhantomData,
        }
    }
}

impl Drop for WeakHandle {
    /// 释放弱句柄；最后一个弱句柄同时释放对象头分配。
    fn drop(&mut self) {
        let header = unsafe { self.ptr.as_ref() };
        trace_release(header.object_id, ReleaseAction::WeakRelease);
        let count = header
            .strategy
            .decrement(header.weak_count.get())
            .expect("弱引用计数下溢违反 Runtime 不变量");
        header.weak_count.set(count);
        if count == 0 {
            unsafe { free_header(self.ptr) };
        }
    }
}

/// 为一个内部载荷分配对象头和首个强句柄。
pub(crate) fn allocate_payload(payload: Box<dyn ObjectPayload>) -> RuntimeResult<StrongHandle> {
    Ok(install_payload(payload, Box::new_uninit()))
}

/// 在分配载荷和对象头时均交付可恢复的分配错误。
pub(crate) fn try_allocate_payload<T: ObjectPayload>(payload: T) -> RuntimeResult<StrongHandle> {
    let mut slot = try_boxed_slot::<T>()?;
    let header = try_boxed_slot::<ObjectHeader>()?;
    slot.write(payload);
    // SAFETY: 刚刚完整初始化了载荷。
    Ok(install_payload(unsafe { slot.assume_init() }, header))
}

fn install_payload(
    payload: Box<dyn ObjectPayload>,
    mut header: Box<MaybeUninit<ObjectHeader>>,
) -> StrongHandle {
    let layout = payload.layout();
    let bytes = object_bytes(&*payload);
    let object_id = trace_object_allocation();
    let measurement = ACTIVE_MEASUREMENT.with(|active| active.borrow().clone());
    header.write(ObjectHeader {
        type_tag: payload.type_tag(),
        object_id,
        strong_count: Cell::new(1),
        // 一个隐式弱引用保证强引用归零后对象头仍可供 Weak 查询。
        weak_count: Cell::new(1),
        layout,
        strategy: CounterStrategyKind::NonAtomic.implementation(),
        destroyed: Cell::new(false),
        accounted_bytes: Cell::new(bytes),
        measurement: measurement.clone(),
        payload: ManuallyDrop::new(RefCell::new(payload)),
    });
    // SAFETY: 刚刚完整初始化了对象头。
    let ptr = NonNull::from(Box::leak(unsafe { header.assume_init() }));
    if let Some(counter) = measurement {
        counter.add(bytes);
    }
    StrongHandle {
        ptr,
        _single_thread: PhantomData,
    }
}

pub(crate) fn try_boxed_slot<T>() -> RuntimeResult<Box<MaybeUninit<T>>> {
    let layout = Layout::new::<T>();
    if layout.size() == 0 {
        return Ok(Box::new(MaybeUninit::uninit()));
    }
    // SAFETY: 布局非零，且与 MaybeUninit<T> 的布局相同。
    let ptr = NonNull::new(unsafe { alloc(layout) }.cast::<MaybeUninit<T>>()).ok_or_else(|| {
        RuntimeError::new(
            crate::errors::RuntimeErrorKind::Resource,
            crate::errors::ALLOCATION_CODE,
            "runtime.allocation",
            "无法分配 Runtime 对象",
        )
    })?;
    // SAFETY: 指针来自 Box 使用的全局分配器，未初始化内存可由 MaybeUninit 持有。
    Ok(unsafe { Box::from_raw(ptr.as_ptr()) })
}

/// 在类型标签和载荷布局验证后只读访问对象载荷。
fn with_payload<T: Any, R>(
    ptr: NonNull<ObjectHeader>,
    expected: RuntimeTypeTag,
    callback: impl FnOnce(&T) -> R,
) -> RuntimeResult<R> {
    let header = unsafe { ptr.as_ref() };
    if header.destroyed.get() {
        return Err(RuntimeError::use_after_release());
    }
    if header.type_tag != expected {
        return Err(RuntimeError::type_mismatch(
            expected.as_str(),
            header.type_tag.as_str(),
        ));
    }
    let payload = (*header.payload).borrow();
    let typed = payload
        .as_any()
        .downcast_ref::<T>()
        .ok_or_else(|| RuntimeError::type_mismatch(expected.as_str(), "载荷布局"))?;
    Ok(callback(typed))
}

/// 在类型标签和载荷布局验证后可变访问对象载荷。
fn with_payload_mut<T: Any, R>(
    ptr: NonNull<ObjectHeader>,
    expected: RuntimeTypeTag,
    callback: impl FnOnce(&mut T) -> R,
) -> RuntimeResult<R> {
    let header = unsafe { ptr.as_ref() };
    if header.destroyed.get() {
        return Err(RuntimeError::use_after_release());
    }
    if header.type_tag != expected {
        return Err(RuntimeError::type_mismatch(
            expected.as_str(),
            header.type_tag.as_str(),
        ));
    }
    let mut payload = (*header.payload).borrow_mut();
    let typed = payload
        .as_any_mut()
        .downcast_mut::<T>()
        .ok_or_else(|| RuntimeError::type_mismatch(expected.as_str(), "载荷布局"))?;
    let result = callback(typed);
    let bytes = object_bytes(&**payload);
    update_memory_usage(header, bytes);
    Ok(result)
}

/// 计算对象头、静态载荷与载荷额外拥有的堆存储。
fn object_bytes(payload: &dyn ObjectPayload) -> u64 {
    let bytes = payload
        .layout()
        .allocation_overhead()
        .saturating_add(payload.owned_bytes());
    u64::try_from(bytes).unwrap_or(u64::MAX)
}

/// 按对象归属的计量作用域刷新变长载荷大小。
fn update_memory_usage(header: &ObjectHeader, bytes: u64) {
    let previous = header.accounted_bytes.replace(bytes);
    if let Some(counter) = &header.measurement {
        if bytes > previous {
            counter.add(bytes - previous);
        } else if previous > bytes {
            counter.subtract(previous - bytes);
        }
    }
}

/// 支持表字段等内部可变载荷的显式刷新。
fn refresh_memory_usage(ptr: NonNull<ObjectHeader>) {
    let header = unsafe { ptr.as_ref() };
    if !header.destroyed.get() {
        let payload = (*header.payload).borrow();
        update_memory_usage(header, object_bytes(&**payload));
    }
}

/// 减少强计数，并在最后一个强引用释放时销毁载荷。
unsafe fn release_strong(ptr: NonNull<ObjectHeader>) -> RuntimeResult<()> {
    let header = unsafe { ptr.as_ref() };
    trace_release(header.object_id, ReleaseAction::StrongRelease);
    let current = header.strong_count.get();
    let next = header.strategy.decrement(current)?;
    header.strong_count.set(next);
    if next != 0 {
        return Ok(());
    }

    let drop_result = unsafe { destroy_payload(ptr) };
    let weak_next = header.strategy.decrement(header.weak_count.get())?;
    header.weak_count.set(weak_next);
    if weak_next == 0 {
        unsafe { free_header(ptr) };
    }
    drop_result.map_or(Ok(()), Err)
}

/// 执行一次载荷释放钩子并拆除载荷存储。
unsafe fn destroy_payload(ptr: NonNull<ObjectHeader>) -> Option<RuntimeError> {
    let header = unsafe { ptr.as_ref() };
    trace_release(header.object_id, ReleaseAction::Destroy);
    if header.destroyed.replace(true) {
        return Some(RuntimeError::refcount_invariant("对象载荷被重复释放"));
    }
    let cell = &*header.payload;
    let mut payload = cell.borrow_mut();
    let result = payload.on_drop().err();
    drop(payload);
    unsafe { ManuallyDrop::drop(&mut (*ptr.as_ptr()).payload) };
    if let Some(counter) = &header.measurement {
        counter.subtract(header.accounted_bytes.get());
    }
    result
}

/// 在强弱计数都归零后释放对象头。
unsafe fn free_header(ptr: NonNull<ObjectHeader>) {
    // payload 已经由 destroy_payload 显式取出；ManuallyDrop 防止二次析构。
    unsafe { drop(Box::from_raw(ptr.as_ptr())) };
}

#[cfg(test)]
/// 对象头计数、弱引用存活和载荷释放的回归测试。
mod tests {
    use super::{
        ObjectLayout, ObjectPayload, ReleaseAction, RuntimeTypeTag, allocate_payload,
        flush_release_trace, native_release_trace, start_memory_measurement,
        start_native_release_trace_for_test, start_native_release_trace_to_path_for_test,
        start_release_trace, take_native_release_events_for_test, take_release_events,
    };
    use crate::containers::ArrayHandle;
    use crate::errors::RuntimeResult;
    use crate::value::RuntimeValue;
    use std::any::Any;
    use std::fs;

    /// 用于观察载荷释放次数的测试对象。
    struct Probe {
        dropped: std::rc::Rc<std::cell::Cell<u32>>,
    }

    /// 在释放钩子中临时分配 Runtime 对象的测试载荷。
    struct AllocatingDrop {
        bytes: Vec<u8>,
    }

    impl ObjectPayload for AllocatingDrop {
        /// 返回测试对象标签。
        fn type_tag(&self) -> RuntimeTypeTag {
            RuntimeTypeTag::Custom(2)
        }

        /// 返回测试载荷布局。
        fn layout(&self) -> ObjectLayout {
            ObjectLayout::for_type::<Self>(RuntimeTypeTag::Custom(2))
        }

        /// 将测试载荷的字节缓冲区计入对象内存。
        fn owned_bytes(&self) -> usize {
            self.bytes.capacity()
        }

        /// 在原对象仍存活时构造并释放临时数组。
        fn on_drop(&mut self) -> RuntimeResult<()> {
            let temporary = ArrayHandle::new(vec![RuntimeValue::Int(1); 100_000])?;
            drop(temporary);
            Ok(())
        }

        /// 暴露测试载荷的只读视图。
        fn as_any(&self) -> &dyn Any {
            self
        }

        /// 暴露测试载荷的可变视图。
        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }
    }

    impl ObjectPayload for Probe {
        /// 返回测试对象标签。
        fn type_tag(&self) -> RuntimeTypeTag {
            RuntimeTypeTag::Custom(1)
        }

        /// 返回测试对象布局。
        fn layout(&self) -> ObjectLayout {
            ObjectLayout::for_type::<Self>(RuntimeTypeTag::Custom(1))
        }

        /// 记录一次测试对象释放。
        fn on_drop(&mut self) -> RuntimeResult<()> {
            self.dropped.set(self.dropped.get() + 1);
            Ok(())
        }

        /// 暴露只读测试对象视图。
        fn as_any(&self) -> &dyn Any {
            self
        }

        /// 暴露可变测试对象视图。
        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }
    }

    #[test]
    /// 最后一个强引用释放载荷，但弱句柄仍可观察对象已失活。
    fn releases_payload_on_last_strong_and_keeps_weak_header() {
        let dropped = std::rc::Rc::new(std::cell::Cell::new(0));
        let handle = allocate_payload(Box::new(Probe {
            dropped: dropped.clone(),
        }))
        .expect("应分配对象");
        let weak = handle.downgrade();
        assert_eq!(handle.counter_strategy(), "non-atomic");
        assert!(weak.is_alive());
        handle.try_release().expect("释放应成功");
        assert_eq!(dropped.get(), 1);
        assert!(!weak.is_alive());
        assert!(weak.upgrade().is_err());
    }

    #[test]
    /// 运行期释放追踪默认关闭，开启后记录对象身份、动作和单调序号。
    fn release_trace_records_shared_runtime_events() {
        let _trace = start_release_trace();
        let dropped = std::rc::Rc::new(std::cell::Cell::new(0));
        let handle = allocate_payload(Box::new(Probe {
            dropped: dropped.clone(),
        }))
        .expect("应分配对象");
        let weak = handle.downgrade();
        handle.try_release().expect("强引用释放应成功");
        drop(weak);
        let events = take_release_events();
        assert_eq!(events.len(), 3);
        assert_eq!(events[0].action, ReleaseAction::StrongRelease);
        assert_eq!(events[1].action, ReleaseAction::Destroy);
        assert_eq!(events[2].action, ReleaseAction::WeakRelease);
        assert!(events.iter().all(|event| event.object_id != 0));
        assert_eq!(
            events
                .iter()
                .map(|event| event.sequence)
                .collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
        assert_eq!(dropped.get(), 1);
    }

    #[test]
    /// 原生追踪会话汇总 trampoline 子线程中的释放事件，而不是只记录 root TLS。
    fn native_release_trace_collects_child_thread_events() {
        let _serial = super::native_release_trace_test_lock()
            .lock()
            .expect("原生追踪测试串行锁未中毒");
        assert!(
            native_release_trace()
                .lock()
                .expect("原生释放追踪锁未中毒")
                .is_none()
        );
        start_native_release_trace_for_test();

        std::thread::spawn(|| {
            let handle = allocate_payload(Box::new(AllocatingDrop { bytes: vec![1; 32] }))
                .expect("子线程应能分配追踪对象");
            handle.try_release().expect("子线程应能释放追踪对象");
        })
        .join()
        .expect("子线程释放测试不应 panic");

        let events = take_native_release_events_for_test();
        assert!(
            events
                .iter()
                .any(|event| event.action == ReleaseAction::Destroy),
            "子线程销毁事件必须进入共享追踪"
        );
    }

    #[test]
    /// 根线程 flush 后才发生的子线程释放仍会追加到同一 trace 文件。
    fn native_release_trace_keeps_recording_after_root_flush() {
        use std::sync::mpsc;

        let _serial = super::native_release_trace_test_lock()
            .lock()
            .expect("原生追踪测试串行锁未中毒");

        let path = std::env::temp_dir().join(format!(
            "xiao-native-release-trace-{}.tsv",
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        assert!(
            native_release_trace()
                .lock()
                .expect("原生释放追踪锁未中毒")
                .is_none()
        );
        start_native_release_trace_to_path_for_test(Some(path.clone()));
        let (ready_tx, ready_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            ready_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            let handle = allocate_payload(Box::new(AllocatingDrop { bytes: vec![2; 16] }))
                .expect("flush 后子线程应能分配追踪对象");
            handle.try_release().expect("flush 后子线程应能归还对象");
        });
        ready_rx.recv().unwrap();
        flush_release_trace();
        release_tx.send(()).unwrap();
        worker.join().expect("release trace 子线程不应 panic");
        let contents = fs::read_to_string(&path).expect("native trace 文件保留 flush 后事件");
        assert!(contents.contains("destroy"), "trace 内容={contents:?}");
        let _ = take_native_release_events_for_test();
        let _ = fs::remove_file(path);
    }

    #[test]
    /// 峰值包含容器元素缓冲区，释放后新测量不会混入上一轮分配。
    fn peak_live_bytes_counts_container_contents_per_run() {
        let empty_sample = start_memory_measurement();
        let empty = ArrayHandle::new(Vec::new()).expect("空数组应分配");
        let empty_peak = empty_sample.peak_live_bytes();
        drop(empty);
        drop(empty_sample);

        let full_sample = start_memory_measurement();
        let full =
            ArrayHandle::new(vec![RuntimeValue::Int(1); 1_000_000]).expect("百万元素数组应分配");
        assert!(full_sample.peak_live_bytes() > empty_peak + 1_000_000);
        let before_growth = full_sample.peak_live_bytes();
        full.with_elements_mut(|elements| elements.reserve(1_000_000))
            .expect("数组扩容应成功");
        assert!(full_sample.peak_live_bytes() > before_growth);
        drop(full);
        assert_eq!(
            full_sample
                .counter
                .current
                .load(std::sync::atomic::Ordering::Relaxed),
            0
        );
    }

    #[test]
    /// 释放钩子期间的原对象与新对象同时计入峰值。
    fn peak_live_bytes_includes_objects_allocated_during_drop() {
        let temporary_sample = start_memory_measurement();
        let temporary =
            ArrayHandle::new(vec![RuntimeValue::Int(1); 100_000]).expect("临时数组应分配");
        let temporary_bytes = temporary_sample.peak_live_bytes();
        drop(temporary);
        drop(temporary_sample);

        let sample = start_memory_measurement();
        let parent = allocate_payload(Box::new(AllocatingDrop {
            bytes: vec![0; 1_000_000],
        }))
        .expect("父对象应分配");
        let parent_bytes = sample.peak_live_bytes();
        parent.try_release().expect("释放钩子应成功");
        assert!(sample.peak_live_bytes() >= parent_bytes + temporary_bytes);
        assert_eq!(
            sample
                .counter
                .current
                .load(std::sync::atomic::Ordering::Relaxed),
            0
        );
    }
}
