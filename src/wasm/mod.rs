//! WASM agent runtime environment
//!
//! Provides:
//! - Package identifiers (`PackageId`, `PackageVersion`) and metadata
//! - `WasmPackage` with binary content + signature + SHA-256 hash
//! - `WasmPackageRegistry` — local package store
//! - `WasmPackageManager` — CRUD, version control, rollback
//! - `WasmRuntime` — actual wasmtime execution environment
//! - `AgentInstance` / `InstanceManager` — running instances
//!
//! This module is **independent of any Layer 3 runtime**. Layer 3
//! projects only add platform glue (HTTP API, discovery, persistence).
//!
//! ## 平台口径（2026-12-21 第一刀）
//!
//! - **运行时依赖按 target 裁剪**：wasmtime 只有 x86_64／aarch64／riscv64／s390x
//!   四个后端（cranelift-codegen 的 `src/isa/` 实测）⇒ ⇒ 32 位 ARM／32 位 x86／
//!   wasm32 客侧的依赖图里**没有 wasmtime**。
//! - **公开面一字不变**：那些 target 上走**桩**（`runtime_stub.rs`）⇒ ⇒
//!   消费方零改动，但每次装载都返回**可读的错** ⇒ ⇒ 失败长得像失败。
//! - **ABI 版本握手**：装载前校验 `synapse_abi_version()`（见 `abi` 模块）⇒ ⇒
//!   不兼容的镜像**当场被拒**，不再「静默少一个叶区」。

pub mod abi;
pub mod package;
pub mod registry;
pub mod manager;
pub mod instance;
pub mod types;
pub mod host_http;

// ⚠ **平台实现按 target 切换，但模块名恒为 `runtime`** ⇒ ⇒
//    `synapse::wasm::runtime::*` 这条路径在**所有** target 上都存在。
#[cfg(wasm_runtime)]
#[path = "runtime.rs"]
pub mod runtime;

// ⚠ **不受支持的 target（32 位 ARM／32 位 x86／wasm32 客侧）** ⇒ ⇒ 同一组公开面
//    换成**桩**：装载一律返回一句可读的错（不是编译期消失、也不是静默少一个叶区）。
#[cfg(not(wasm_runtime))]
#[path = "runtime_stub.rs"]
pub mod runtime;

pub use package::{
    PackageId, PackageVersion, PackageMetadata, WasmPackage, hex_encode,
};
pub use registry::{PackageRegistry, RegistryError, RegistryResult, PackageInfo};
pub use manager::{PackageManager, UpdateOptions, UpdateResult};
pub use instance::{AgentInstance, InstanceStatus, InstanceManager};
pub use runtime::{WasmRuntime, RuntimeConfig, ExecutionResult};
pub use host_http::{
    guard_url, ip_is_disallowed, HttpHostConfig, HttpPolicy, HttpTransport, WasmHttpRequest,
    WasmHttpResponse,
};
pub use abi::{AbiError, ABI_VERSION_EXPORT, SUPPORTED_ABI_VERSION};

/// **已装载的 WASM 模块** —— 受支持的 target 上它就是 `wasmtime::Module`。
#[cfg(wasm_runtime)]
pub type Module = wasmtime::Module;

/// 不受支持 target 上的**占位**模块类型（**构造不出来** —— 装载一律返回可读的错）。
#[cfg(not(wasm_runtime))]
#[derive(Debug, Clone)]
pub struct Module {
    _private: (),
}
