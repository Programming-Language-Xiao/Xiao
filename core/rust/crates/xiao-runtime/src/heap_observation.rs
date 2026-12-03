//! Runtime 单测共用的线程局部堆分配观察。

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    /// 只统计当前线程显式打开的观察区间。
    static HEAP_CALLS: Cell<Option<HeapCalls>> = const { Cell::new(None) };
}

/// 堆操作次数和分配请求字节的峰值。
#[derive(Clone, Copy, Default)]
struct HeapCalls {
    /// 普通分配、零初始化分配和扩容的请求数。
    allocations: usize,
    /// 释放请求数。
    releases: usize,
    /// 相对于打开区间时的净存活请求字节。
    live_bytes: isize,
    /// 同时存活的净请求字节峰值。
    peak_bytes: usize,
    /// 当前作用域只拒绝一次指定大小的申请。
    fail_size: Option<usize>,
    /// 记录失败注入是否真的命中了目标申请。
    injected_failure: bool,
}

/// 只在本测试线程显式开启的区间统计 System 分配/释放，不影响生产静态库。
struct CountingAllocator;

#[global_allocator]
/// Runtime 单测的计数适配器；未开启线程局部区间时仅透传 System。
static ALLOCATOR: CountingAllocator = CountingAllocator;

/// 消费一次匹配大小的失败注入，后续分配继续使用 System。
fn fail_allocation(size: usize) -> bool {
    HEAP_CALLS
        .try_with(|state| {
            let Some(mut calls) = state.get() else {
                return false;
            };
            if calls.fail_size != Some(size) {
                return false;
            }
            calls.fail_size = None;
            calls.injected_failure = true;
            state.set(Some(calls));
            true
        })
        .unwrap_or(false)
}

/// 只累加当前线程的活跃区间，TLS 析构期间不访问已经销毁的计数状态。
fn record_heap_call(allocation: bool, added: usize, removed: usize) {
    let _ = HEAP_CALLS.try_with(|state| {
        if let Some(mut calls) = state.get() {
            calls.allocations += usize::from(allocation);
            calls.releases += usize::from(!allocation);
            calls.live_bytes += added as isize - removed as isize;
            calls.peak_bytes = calls.peak_bytes.max(calls.live_bytes.max(0) as usize);
            state.set(Some(calls));
        }
    });
}

unsafe impl GlobalAlloc for CountingAllocator {
    /// 记录分配次数后完整透传调用方布局。
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = if fail_allocation(layout.size()) {
            std::ptr::null_mut()
        } else {
            unsafe { System.alloc(layout) }
        };
        record_heap_call(true, if ptr.is_null() { 0 } else { layout.size() }, 0);
        ptr
    }
    /// 零初始化分配也计入禁止分配的范围。
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = if fail_allocation(layout.size()) {
            std::ptr::null_mut()
        } else {
            unsafe { System.alloc_zeroed(layout) }
        };
        record_heap_call(true, if ptr.is_null() { 0 } else { layout.size() }, 0);
        ptr
    }
    /// 扩容可能移动或分配内存，作为一次分配观察。
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let new = if fail_allocation(size) {
            std::ptr::null_mut()
        } else {
            unsafe { System.realloc(ptr, layout, size) }
        };
        if new.is_null() {
            record_heap_call(true, 0, 0);
        } else {
            record_heap_call(true, size, layout.size());
        }
        new
    }
    /// 记录释放次数，防止 getter 通过销毁并重建对象伪装只读。
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        record_heap_call(false, 0, layout.size());
        unsafe { System.dealloc(ptr, layout) }
    }
}

/// 在当前测试线程观察堆操作，离开作用域时恢复先前的计数状态。
pub(crate) struct HeapCallScope(Option<HeapCalls>);

impl HeapCallScope {
    /// 打开从零计数的区间并保存外层状态。
    pub(crate) fn new() -> Self {
        HEAP_CALLS.with(|state| Self(state.replace(Some(HeapCalls::default()))))
    }
    /// 使当前作用域内下一次恰好申请 size 字节的操作返回空指针。
    pub(crate) fn fail_once_at_size(&self, size: usize) {
        HEAP_CALLS.with(|state| {
            let mut calls = state.get().expect("计数区间");
            calls.fail_size = Some(size);
            calls.injected_failure = false;
            state.set(Some(calls));
        });
    }
    /// 返回当前的一次失败注入是否已消费。
    pub(crate) fn injected_failure(&self) -> bool {
        HEAP_CALLS.with(|state| state.get().expect("计数区间").injected_failure)
    }
    /// 在不分配文本的前提下读取当前观察值。
    pub(crate) fn counts(&self) -> (usize, usize) {
        HEAP_CALLS.with(|state| {
            let calls = state.get().expect("计数区间");
            (calls.allocations, calls.releases)
        })
    }

    /// 返回区间内同时存活的堆分配请求峰值。
    pub(crate) fn peak_live_bytes(&self) -> usize {
        HEAP_CALLS.with(|state| state.get().expect("计数区间").peak_bytes)
    }

    /// 返回区间内仍存活的净请求字节，可用于核对释放。
    pub(crate) fn live_bytes(&self) -> isize {
        HEAP_CALLS.with(|state| state.get().expect("计数区间").live_bytes)
    }
}

impl Drop for HeapCallScope {
    /// 无论断言是否展开都恢复外层计数状态。
    fn drop(&mut self) {
        HEAP_CALLS.with(|state| state.set(self.0));
    }
}
