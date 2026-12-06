//! 通过发布 Runtime 的公开入口取消摘要复制，在分配归还前核对擦除。

use std::alloc::{GlobalAlloc, Layout, System};
use std::ptr::null_mut;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering::Relaxed};

use xiao_intrinsics::CryptoOperation;
use xiao_runtime::crypto_intrinsics::{CryptoRequest, Failure};
use xiao_runtime::{ArrayHandle, CONCURRENCY_CANCELLED_CODE, RuntimeValue, time::TimeContext};

const MESSAGE_LEN: usize = 3073;
const COPIED_LEN: usize = 1024;
const SYNTHETIC_BYTE: u8 = 0x6e;
const UNWRITTEN_BYTE: u8 = 0xd3;

static OBSERVING: AtomicBool = AtomicBool::new(false);
static SCRATCH: AtomicPtr<u8> = AtomicPtr::new(null_mut());
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static ZERO_PREFIX: AtomicUsize = AtomicUsize::new(0);
static UNWRITTEN_TAIL: AtomicUsize = AtomicUsize::new(0);

struct ObservingAllocator;

#[global_allocator]
static ALLOCATOR: ObservingAllocator = ObservingAllocator;

unsafe impl GlobalAlloc for ObservingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null()
            && OBSERVING.load(Relaxed)
            && layout.size() == MESSAGE_LEN
            && layout.align() == 1
        {
            // 初始化匹配的整块分配，使尚未复制的尾部也可在归还前观察。
            unsafe { ptr.write_bytes(UNWRITTEN_BYTE, MESSAGE_LEN) };
            ALLOCATIONS.fetch_add(1, Relaxed);
            SCRATCH.store(ptr, Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if SCRATCH
            .compare_exchange(ptr, null_mut(), Relaxed, Relaxed)
            .is_ok()
        {
            // 分配仍由本方法持有，且匹配的分配在 alloc 中已完整初始化。
            let bytes = unsafe { std::slice::from_raw_parts(ptr, MESSAGE_LEN) };
            ZERO_PREFIX.store(bytes.iter().take_while(|&&byte| byte == 0).count(), Relaxed);
            UNWRITTEN_TAIL.store(
                bytes[COPIED_LEN..]
                    .iter()
                    .filter(|&&byte| byte == UNWRITTEN_BYTE)
                    .count(),
                Relaxed,
            );
        }
        unsafe { System.dealloc(ptr, layout) };
    }
}

fn main() {
    let request = CryptoRequest::default();
    let algorithm = RuntimeValue::new_string("sha256").unwrap();
    let payload = RuntimeValue::Array(
        ArrayHandle::new(vec![
            RuntimeValue::Int(i64::from(SYNTHETIC_BYTE));
            MESSAGE_LEN
        ])
        .unwrap(),
    );
    let clock = Arc::new(TimeContext::fixed(0, 0));
    let mut checks_after_reserve = 0;

    OBSERVING.store(true, Relaxed);
    let result = request.execute(
        CryptoOperation::HashDigest,
        &[&algorithm, &payload],
        0,
        clock,
        || {
            if !SCRATCH.load(Relaxed).is_null() {
                checks_after_reserve += 1;
                // 分配后先通过一次宿主检查点，下一次检查点位于首批复制之后。
                if checks_after_reserve == 2 {
                    return Err(CONCURRENCY_CANCELLED_CODE);
                }
            }
            Ok(())
        },
    );
    OBSERVING.store(false, Relaxed);

    assert!(matches!(
        result,
        Err(Failure::Interrupted(CONCURRENCY_CANCELLED_CODE))
    ));
    assert_eq!(ALLOCATIONS.load(Relaxed), 1);
    assert!(SCRATCH.load(Relaxed).is_null());
    assert_eq!(ZERO_PREFIX.load(Relaxed), COPIED_LEN);
    assert_eq!(UNWRITTEN_TAIL.load(Relaxed), MESSAGE_LEN - COPIED_LEN);
    println!(
        "hash.digest 复制中断，匹配分配 {} 次，释放前全零前缀 {} 字节，尾部标记 {} 字节",
        ALLOCATIONS.load(Relaxed),
        ZERO_PREFIX.load(Relaxed),
        UNWRITTEN_TAIL.load(Relaxed),
    );
}
