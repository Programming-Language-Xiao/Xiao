fn main() {
    println!(
        "RuntimeValue={} XiaoValue={} pointer={}",
        std::mem::size_of::<xiao_runtime::value::RuntimeValue>(),
        std::mem::size_of::<xiao_runtime_abi::XiaoValue>(),
        std::mem::size_of::<usize>(),
    );
}
