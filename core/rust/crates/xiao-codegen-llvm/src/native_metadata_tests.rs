//! 22E 元数据拒绝路径；每个未知/缺失要求经真实 codec 或对象节读取器校验。

use super::*;

/// 生成当前版本、精确 ABI 区间的有效元数据。
fn current() -> NativeMetadata {
    NativeMetadata {
        version: 1,
        runtime_abi_min: ABI_ENCODED_VERSION,
        runtime_abi_max: ABI_ENCODED_VERSION,
        required_features: xiao_runtime_abi::REQUIRED_FEATURE_THREADS,
        required_capabilities: 0,
        generator_version: CODEGEN_VERSION,
        target: TargetDescription::host().triple,
        pointer_width: 64,
        stdlib: current_standard_library_identity(),
    }
}

#[test]
/// 编解码保持身份，截断、坏 magic、版本及长度都结构化拒绝，不越界读取。
fn native_metadata_codec_is_bounded_and_exact() {
    let metadata = current();
    let bytes = metadata.encode().unwrap();
    assert_eq!(NativeMetadata::decode(&bytes).unwrap(), metadata);
    for length in 0..bytes.len() {
        assert_eq!(
            NativeMetadata::decode(&bytes[..length]).unwrap_err().code,
            "X17-XAR-007"
        );
    }
    for offset in [0, 8, 10, 12, 46] {
        let mut corrupt = bytes.clone();
        corrupt[offset] ^= 0x80;
        assert_eq!(
            NativeMetadata::decode(&corrupt).unwrap_err().code,
            "X17-XAR-007"
        );
    }
    let mut trailing = bytes;
    trailing.push(0);
    assert!(NativeMetadata::decode(&trailing).is_err());
}

#[test]
fn sqlite_capability_needs_matching_abi_and_generator() {
    let mut metadata = current();
    metadata.required_capabilities = CAPABILITY_DATABASE;
    assert_eq!(
        NativeMetadata::decode(&metadata.encode().unwrap()).unwrap(),
        metadata
    );
    let denied = metadata.validate_capabilities(0x1ff).unwrap_err();
    assert_eq!(denied.code, "X06-RUNTIME-026");
    assert!(denied.message.ends_with("database"));
    metadata.validate_capabilities(CAPABILITY_DATABASE).unwrap();
    let mut old_generator = metadata.clone();
    old_generator.generator_version = 33;
    metadata.runtime_abi_min = HTTP_ABI;
    for old in [metadata, old_generator] {
        assert_eq!(
            old.validate(
                &TargetDescription::host(),
                &NativeRuntimeSupport::default(),
                0
            )
            .unwrap_err()
            .code,
            "X17-XAR-007"
        );
    }
}

#[test]
/// 网络位复用原有头部并要求 ABI 1.25 和生成器 33。
fn b8_3b_native_metadata_network() {
    let target = TargetDescription::host();
    let support = NativeRuntimeSupport::default();
    let mut metadata = current();
    metadata.required_capabilities = CRYPTO_CAPABILITIES;
    let previous = metadata.encode().unwrap();
    metadata.required_capabilities |= CAPABILITY_NETWORK;
    let current = metadata.encode().unwrap();
    let changed = previous
        .iter()
        .zip(&current)
        .enumerate()
        .filter_map(|(i, (left, right))| (left != right).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(changed, [10]);
    assert_eq!(
        NativeMetadata::decode(&previous)
            .unwrap()
            .required_capabilities,
        0x102
    );
    assert_eq!(
        NativeMetadata::decode(&current)
            .unwrap()
            .required_capabilities,
        0x10a
    );
    for (grant, missing) in [(0, "network"), (8, "clock"), (10, "crypto")] {
        let error = metadata.validate_capabilities(grant).unwrap_err();
        assert_eq!(error.code, "X06-RUNTIME-026");
        assert!(error.message.ends_with(missing));
    }
    metadata.validate_capabilities(0x10a).unwrap();
    let mut b8 = metadata.clone();
    b8.runtime_abi_min = HTTP_ABI;
    b8.generator_version = 33;
    b8.validate(&target, &support, 0).unwrap();
    let mut old_generator = metadata.clone();
    old_generator.generator_version = 32;
    let mut old_abi = metadata;
    old_abi.runtime_abi_min = CRYPTO_ABI;
    for wrong in [old_generator, old_abi] {
        assert_eq!(
            wrong.validate(&target, &support, 0).unwrap_err().code,
            "X17-XAR-007"
        );
    }
}

#[test]
fn redis_database_requirement_is_checked_before_network_and_requires_new_abi() {
    let mut metadata = current();
    metadata.required_capabilities = CAPABILITY_DATABASE | CAPABILITY_NETWORK | CRYPTO_CAPABILITIES;
    let metadata = NativeMetadata::decode(&metadata.encode().unwrap()).unwrap();
    for (grant, missing) in [
        (0, "database"),
        (0x200, "network"),
        (0x208, "clock"),
        (0x20a, "crypto"),
    ] {
        let error = metadata.validate_capabilities(grant).unwrap_err();
        assert_eq!(error.code, "X06-RUNTIME-026");
        assert!(error.message.ends_with(missing));
    }
    metadata.validate_capabilities(0x30a).unwrap();
    let target = TargetDescription::host();
    let support = NativeRuntimeSupport::default();
    let mut wrong_generator = metadata.clone();
    wrong_generator.generator_version = 33;
    let mut wrong_abi = metadata;
    wrong_abi.runtime_abi_min = HTTP_ABI;
    for wrong in [wrong_generator, wrong_abi] {
        assert_eq!(
            wrong.validate(&target, &support, 0).unwrap_err().code,
            "X17-XAR-007"
        );
    }
}

#[test]
/// 旧 Runtime、未知位、缺要求、目标、生成器和标准库漂移分别经过正式校验入口。
fn native_metadata_requirements_reject_incompatible_inputs() {
    let target = TargetDescription::host();
    let metadata = current();
    let support = NativeRuntimeSupport::default();
    metadata
        .validate(&target, &support, metadata.required_features)
        .unwrap();
    assert_eq!(support.generator_version, CODEGEN_VERSION);
    let mut previous = metadata.clone();
    previous.generator_version -= 1;
    previous
        .validate(&target, &support, metadata.required_features)
        .unwrap();
    for abi in [
        xiao_runtime_abi::encoded_abi_version(1, 16),
        xiao_runtime_abi::encoded_abi_version(1, 17),
        xiao_runtime_abi::encoded_abi_version(1, xiao_runtime_abi::ABI_MINOR_VERSION + 1),
    ] {
        assert_eq!(
            metadata
                .validate(
                    &target,
                    &NativeRuntimeSupport {
                        runtime_abi: abi,
                        ..support.clone()
                    },
                    0
                )
                .unwrap_err()
                .code,
            "X17-XAR-007"
        );
    }
    let mut value = metadata.clone();
    value.required_features |= 1 << 63;
    assert_eq!(
        value.validate(&target, &support, 0).unwrap_err().code,
        "X17-XAR-011"
    );
    value.required_features = 1;
    assert_eq!(
        value.validate(&target, &support, 0).unwrap_err().code,
        "X17-XAR-011"
    );
    assert_eq!(
        metadata
            .validate(
                &target,
                &NativeRuntimeSupport {
                    features: 0,
                    ..support.clone()
                },
                0
            )
            .unwrap_err()
            .code,
        "X17-XAR-007"
    );
    assert_eq!(
        metadata
            .validate(
                &target,
                &support,
                xiao_runtime_abi::REQUIRED_FEATURE_TASK_POOL
            )
            .unwrap_err()
            .code,
        "X17-XAR-007"
    );
    for update in [0, 1, 2, 3] {
        let mut value = metadata.clone();
        match update {
            0 => value.target = "other-target".to_owned(),
            1 => value.generator_version += 1,
            2 => value.stdlib.stdlib_interface_version += 1,
            _ => value.stdlib.target = "native".to_owned(),
        }
        assert_eq!(
            value.validate(&target, &support, 0).unwrap_err().code,
            "X17-XAR-007"
        );
    }
    let mut value = metadata;
    value.pointer_width = 32;
    assert_eq!(
        value.validate(&target, &support, 0).unwrap_err().code,
        "X20-TARGET-001"
    );
}

#[test]
/// magic 不能出现在普通字节中就被认作节；所有容器截断均失败关闭。
fn native_metadata_does_not_scan_for_magic() {
    for target in [
        TargetDescription::windows_x86_64(),
        TargetDescription::linux_x86_64(),
        TargetDescription::macos_aarch64(),
    ] {
        for bytes in [b"XIAOMETA".as_slice(), &[0; 64]] {
            assert_eq!(
                read_native_metadata_bytes(bytes, &target).unwrap_err().code,
                "X17-XAR-007"
            );
        }
    }
}

#[test]
/// 在任意宿主为三个目标发射相同记录格式，不把宿主对象格式带入跨目标身份校验。
fn native_metadata_emission_uses_the_declared_target() {
    for target in [
        TargetDescription::windows_x86_64(),
        TargetDescription::linux_x86_64(),
        TargetDescription::macos_aarch64(),
    ] {
        let mut metadata = current();
        metadata.target.clone_from(&target.triple);
        let bytes = metadata.encode().unwrap();
        assert_eq!(NativeMetadata::decode(&bytes).unwrap(), metadata);
        let text = emit(&metadata, target.object_format).unwrap();
        assert!(text.contains("@llvm.used"));
        let expected = match target.object_format {
            ObjectFormat::Coff => ".xiaomta",
            ObjectFormat::Elf => ".note.xiao",
            ObjectFormat::MachO => "__XIAO,__meta",
        };
        assert!(text.contains(expected));
    }
}
