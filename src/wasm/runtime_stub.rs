//! **不受支持 target 上的 WASM 运行时桩**。
//!
//! ## 守什么
//!
//! 32 位 ARM（Android `armeabi-v7a`）／32 位 x86／wasm32 客侧：**wasmtime 没有**这些
//! 架构的代码生成器（cranelift-codegen 的 `src/isa/` 只有 x64／aarch64／riscv64／
//! s390x／pulley）⇒ ⇒ 那些 target 上**没有 WASM 运行时**。
//!
//! ## 为什么是「桩」而不是「整块编掉」
//!
//! ⇒ ⇒ `synapse::wasm::*` 的公开面在**所有** target 上一字不变 ⇒ ⇒ 消费方
//!    （大脑仓 encephalon 的 `wasm/http_bridge.rs`／`mcp/runtime.rs`）**零改动**
//! ⇒ ⇒ 但每一次装载都返回一句**可读的错** ⇒ ⇒ **失败长得像失败**
//!    （不是「叶区静默少了」）。
//!
//! ⚠️ 唯一一处**故意**的形状差异：真机实现的 `WasmRuntime::engine()`（返回
//!    `&wasmtime::Engine`）在桩里**没有** —— 桩里根本没有引擎可给。

use super::host_http::HttpHostConfig;
use super::package::WasmPackage;
use super::types::{ExecutionResult, RuntimeConfig};
use std::path::Path;

/// 这台机器上的运行时**为什么**不可用（一句话，带架构与支持面）。
fn unavailable() -> String {
    format!(
        "arch '{}' has no wasmtime/cranelift code generator (supported arches: {}) - this host cannot load or run WASM components",
        env!("SYNAPSE_WASM_TARGET_ARCH"),
        env!("SYNAPSE_WASM_SUPPORTED_ARCHES"),
    )
}

pub struct WasmRuntime {
    config: RuntimeConfig,
}

impl WasmRuntime {
    pub fn new() -> Self {
        Self::with_config(RuntimeConfig::default())
    }

    pub fn with_config(config: RuntimeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &RuntimeConfig {
        &self.config
    }

    pub fn load_module(&self, _package: &WasmPackage) -> Result<super::Module, String> {
        Err(unavailable())
    }

    pub fn load_module_from_bytes(&self, _bytes: &[u8]) -> Result<super::Module, String> {
        Err(unavailable())
    }

    pub fn load_module_from_file(&self, _path: impl AsRef<Path>) -> Result<super::Module, String> {
        Err(unavailable())
    }

    pub fn execute(
        &self,
        _module: &super::Module,
        _entry: &str,
        _input: &str,
    ) -> Result<ExecutionResult, String> {
        Err(unavailable())
    }

    pub fn execute_with_http(
        &self,
        _module: &super::Module,
        _entry: &str,
        _input: &str,
        _host: HttpHostConfig,
    ) -> Result<ExecutionResult, String> {
        Err(unavailable())
    }

    pub fn execute_package(
        &self,
        _package: &WasmPackage,
        _input: &str,
    ) -> Result<ExecutionResult, String> {
        Err(unavailable())
    }
}

impl Default for WasmRuntime {
    fn default() -> Self {
        Self::new()
    }
}
