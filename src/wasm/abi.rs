//! **ABI 版本握手** —— 「这个镜像跟本宿主说同一种话吗？」
//!
//! ## 契约（`synapse/docs/wasm-agent-abi.md` §「ABI version」）
//!
//! 每个镜像 MUST 导出 `synapse_abi_version() -> i32`，返回它自己说的 ABI 版本号；
//! 本宿主当前说 **1**。
//!
//! ## 为什么必须有这一格（2026-12-21 第一刀）
//!
//! 今天 `synapse/src` 零命中 `synapse_abi_version` ⇒ ⇒ **没有任何一处校验它**
//! ⇒ ⇒ 一个不兼容的镜像**照样被装进大脑**、照样被注册成一个叶区
//! ⇒ ⇒ 派发时才发现「没有 bridge」⇒ ⇒ 症状是「**静默少一个叶区**」
//! （用户看到的是「这个功能不见了」，不是「这个组件不兼容」）。
//!
//! ⇒ ⇒ 这一刀把判定**提到装载之前**：缺导出符号 / 签名不对 / 版本不在支持区间
//!    ⇒ ⇒ **当场拒绝，附一句可读的错**。
//!
//! ## 两段式
//!
//! ❶ **静态段**（`check_exports`）—— 装载时就能判：导出在不在、签名对不对。
//!    （不需要实例化 ⇒ ⇒ 便宜 ⇒ ⇒ 可以在「装进来」这一关就拦。）
//! ❷ **值段**（`check_version`）—— 实例化后**调它自己报的那个数**再比。
//!    （实例化之前拿不到值 ⇒ ⇒ 这一段只能在实例化之后做。）

use std::fmt;

/// 本宿主说的 ABI 版本（契约见 `synapse/docs/wasm-agent-abi.md`）。
pub const SUPPORTED_ABI_VERSION: i32 = 1;

/// 每个镜像 MUST 导出的那个符号。
pub const ABI_VERSION_EXPORT: &str = "synapse_abi_version";

/// 握手失败 ⇒ **一律带上可读原因**（不许只说「不兼容」）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiError {
    /// 镜像**根本没有**这个导出 ⇒ ⇒ 判不兼容（不许当「老镜像」放行）。
    MissingExport { export: String },
    /// 导出在，但签名不是 `() -> i32`。
    BadSignature { export: String, detail: String },
    /// 镜像自报的版本不在本宿主的支持区间。
    UnsupportedVersion { found: i32, supported: i32 },
    /// 这台机器上**根本没有** WASM 运行时（wasmtime 没有该架构的代码生成器）。
    RuntimeUnavailable { detail: String },
}

impl fmt::Display for AbiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AbiError::MissingExport { export } => write!(
                f,
                "WASM ABI incompatible: the image does not export `{export}` (ABI v{SUPPORTED_ABI_VERSION} requires every image to export it) - refusing to load it instead of silently dropping the lobe"
            ),
            AbiError::BadSignature { export, detail } => write!(
                f,
                "WASM ABI incompatible: export `{export}` has the wrong signature ({detail}) - ABI v{SUPPORTED_ABI_VERSION} requires `() -> i32`"
            ),
            AbiError::UnsupportedVersion { found, supported } => write!(
                f,
                "WASM ABI incompatible: the image reports ABI version {found}, this host speaks {supported} - refusing to load it instead of silently dropping the lobe"
            ),
            AbiError::RuntimeUnavailable { detail } => {
                write!(f, "WASM runtime unavailable on this target: {detail}")
            }
        }
    }
}

impl std::error::Error for AbiError {}

/// **静态段**：导出在不在、签名对不对。
///
/// ⚠️ 只在**受支持的 target** 上有意义（要读 `wasmtime::Module` 的导出表）。
#[cfg(wasm_runtime)]
pub fn check_exports(module: &wasmtime::Module) -> Result<(), AbiError> {
    use wasmtime::{ExternType, ValType};

    let ext =
        module
            .get_export(ABI_VERSION_EXPORT)
            .ok_or_else(|| AbiError::MissingExport {
                export: ABI_VERSION_EXPORT.to_string(),
            })?;

    match ext {
        ExternType::Func(f) => {
            // ⚠ **wasmtime 50 的真 API**（本机 registry 实证 wasmtime-50.0.3 src/runtime/types.rs:2639／2662）：
            //    `params()`／`results()` 返回的是 **impl ExactSizeIterator<Item = ValType>**
            //    （不再是 wasmtime 49 时代的 `&[ValType]`）
            //    ⇒ ⇒ 这里先**收成 Vec**，后面的 slice 用法（is_empty／len／[0]／iter）才成立。
            let params: Vec<ValType> = f.params().collect();
            let results: Vec<ValType> = f.results().collect();
            // ⚠ wasmtime 50 的 `ValType` **不再实现 PartialEq**（types.rs:320 给了它自己的 `eq`）
            //    ⇒ ⇒ 用那个固有方法比，不许写 `==`（在 wasmtime 50 下编不过）。
            if params.is_empty() && results.len() == 1 && ValType::eq(&results[0], &ValType::I32) {
                return Ok(());
            }
            let detail = format!(
                "expected `() -> i32`, found `({}) -> ({})`",
                params
                    .iter()
                    .map(|v| format!("{v:?}"))
                    .collect::<Vec<_>>()
                    .join(", "),
                results
                    .iter()
                    .map(|v| format!("{v:?}"))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
            Err(AbiError::BadSignature {
                export: ABI_VERSION_EXPORT.to_string(),
                detail,
            })
        }
        other => Err(AbiError::BadSignature {
            export: ABI_VERSION_EXPORT.to_string(),
            detail: format!("expected a function export, found {other:?}"),
        }),
    }
}

/// **值段**：实例化之后**调它自己报的那个数**，再跟本宿主的版本比。
#[cfg(wasm_runtime)]
pub fn check_version<T>(
    store: &mut wasmtime::Store<T>,
    instance: &wasmtime::Instance,
) -> Result<(), AbiError> {
    let func = instance
        .get_typed_func::<(), i32>(&mut *store, ABI_VERSION_EXPORT)
        .map_err(|e| AbiError::BadSignature {
            export: ABI_VERSION_EXPORT.to_string(),
            detail: format!("cannot call it as `() -> i32`: {e}"),
        })?;

    let found = func.call(&mut *store, ()).map_err(|e| AbiError::BadSignature {
        export: ABI_VERSION_EXPORT.to_string(),
        detail: format!("calling it trapped: {e}"),
    })?;

    if found == SUPPORTED_ABI_VERSION {
        Ok(())
    } else {
        Err(AbiError::UnsupportedVersion {
            found,
            supported: SUPPORTED_ABI_VERSION,
        })
    }
}

/// **给 WAT 夹具补上 ABI 导出**（ABI v1：synapse_abi_version() -> i32）。
///
/// ⚠ 为什么共用一处：每个夹具都必须**符合契约** ⇒ ⇒ 补齐只有这一处做
///    （不许每个夹具各写一遍，漏一个就假绿）。
#[cfg(test)]
pub(crate) fn with_abi(wat: &str) -> String {
    let marker = "(module";
    match wat.find(marker) {
        Some(i) => {
            let mut out = String::with_capacity(wat.len() + 96);
            out.push_str(&wat[..i + marker.len()]);
            out.push_str(
                "\n                (func (export \"synapse_abi_version\") (result i32) (i32.const 1))",
            );
            out.push_str(&wat[i + marker.len()..]);
            out
        }
        None => wat.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_constants_match_the_spec() {
        assert_eq!(SUPPORTED_ABI_VERSION, 1);
        assert_eq!(ABI_VERSION_EXPORT, "synapse_abi_version");
    }

    #[test]
    fn missing_export_message_names_the_export() {
        let e = AbiError::MissingExport {
            export: ABI_VERSION_EXPORT.to_string(),
        };
        let s = e.to_string();
        assert!(s.contains("ABI incompatible"));
        assert!(s.contains("synapse_abi_version"));
    }

    #[test]
    fn version_mismatch_message_carries_both_numbers() {
        let e = AbiError::UnsupportedVersion {
            found: 2,
            supported: 1,
        };
        let s = e.to_string();
        assert!(s.contains('2'));
        assert!(s.contains('1'));
    }
}
