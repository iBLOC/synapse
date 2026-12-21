use super::abi;
use super::host_http::{
    process_http_request, E_NO_MEMORY, E_NO_TRANSPORT, E_OOB, E_REQ_TOO_LARGE, E_RESP_TOO_SMALL,
    HttpHostConfig, HttpHostState, HttpPolicy,
};
use super::package::WasmPackage;
pub use super::types::{ExecutionResult, RuntimeConfig};
use std::path::Path;
use wasmtime::{Caller, Config, Engine, Linker, Module, Store};

// ⚠ RuntimeConfig／ExecutionResult 搬到了 super::types（2026-12-21）——
//    原因：它们是**与平台无关的形状**，真机实现与桩实现要**共用同一份**
//    ⇒ ⇒ 不放在任何一条实现线里（runtime.rs 走 wasmtime，runtime_stub.rs 走桩）。

pub struct WasmRuntime {
    engine: Engine,
    config: RuntimeConfig,
}

impl WasmRuntime {
    pub fn new() -> Self {
        Self::with_config(RuntimeConfig::default())
    }

    pub fn with_config(config: RuntimeConfig) -> Self {
        let mut wasm_config = Config::default();
        wasm_config.consume_fuel(true);
        wasm_config.max_wasm_stack(config.max_stack_kb.unwrap_or(1024) as usize * 1024);

        Self {
            engine: Engine::new(&wasm_config).expect("Failed to create WASM engine"),
            config,
        }
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    pub fn config(&self) -> &RuntimeConfig {
        &self.config
    }

    pub fn load_module(&self, package: &WasmPackage) -> Result<Module, String> {
        self.load_module_from_bytes(&package.module)
    }

    pub fn load_module_from_bytes(&self, bytes: &[u8]) -> Result<Module, String> {
        let module = Module::from_binary(&self.engine, bytes)
            .map_err(|e| format!("Failed to load WASM module: {}", e))?;
        // ⚠ **ABI 静态段：装载这一关就判**（导出在不在、签名对不对）。
        //    ⇒ ⇒ 缺 synapse_abi_version 的镜像**装不进来**（不是「装进去再说」）。
        abi::check_exports(&module).map_err(|e| e.to_string())?;
        Ok(module)
    }

    pub fn load_module_from_file(&self, path: impl AsRef<Path>) -> Result<Module, String> {
        let module = Module::from_file(&self.engine, path.as_ref())
            .map_err(|e| format!("Failed to load WASM module: {}", e))?;
        abi::check_exports(&module).map_err(|e| e.to_string())?;
        Ok(module)
    }

    /// **ABI 握手（值段）** —— 实例化镜像 ⇒ 调它自报的 synapse_abi_version() ⇒ 比区间。
    ///
    /// ⚠ **为什么要单独一个入口**：安装面（「这个组件能不能进大脑」）要的是
    ///    「**装进来之前**就知道它跟不跟得上」⇒ ⇒ 而版本号**只有实例化之后
    ///    才拿得到**⇒ ⇒ 所以安装面走这一格；运行面走 execute 内建的同一格
    ///    （值段在实例化之后、跑业务入口之前立刻判）。
    ///
    /// ⇒ ⇒ 两条路**用同一个导入面、判同一件事** ⇒ ⇒ 不许出现
    ///    「安装时过了、运行时才炸」。
    pub fn handshake(&self, module: &Module) -> Result<(), String> {
        let mut store = Store::new(
            &self.engine,
            HttpHostState {
                transport: None,
                policy: HttpPolicy::default(),
                used: 0,
            },
        );
        let linker = Self::make_linker(&self.engine)?;
        let instance = linker
            .instantiate(&mut store, module)
            .map_err(|e| format!("WASM module could not be instantiated by this host: {}", e))?;
        abi::check_version(&mut store, &instance).map_err(|e| e.to_string())
    }

    pub fn execute(&self, module: &Module, entry: &str, input: &str) -> Result<ExecutionResult, String> {
        // No network: transport None ⇒ any env.http_request import returns
        // E_NO_TRANSPORT, but the module still links (import stays declared)
        // so existing no-http modules run exactly as before.
        self.execute_inner(
            module,
            entry,
            input,
            HttpHostState {
                transport: None,
                policy: HttpPolicy::default(),
                used: 0,
            },
        )
    }

    /// Run a module that may call out via the `env.http_request` host
    /// capability (guarded + budgeted — see [`super::host_http`]). The caller
    /// owns the transport and must ensure it can block safely on the calling
    /// thread (the 大脑 `call_wasm` runs this off the async runtime).
    pub fn execute_with_http(
        &self,
        module: &Module,
        entry: &str,
        input: &str,
        host: HttpHostConfig,
    ) -> Result<ExecutionResult, String> {
        self.execute_inner(
            module,
            entry,
            input,
            HttpHostState {
                transport: Some(host.transport),
                policy: host.policy,
                used: 0,
            },
        )
    }

    /// **宿主导入面** —— 只有 env.http_request 一个（见 super::host_http）。
    ///
    /// ⚠ 提成独立函数 ⇒ ⇒ 「装载时握手」与「运行时握手」**用同一个导入面**
    /// ⇒ ⇒ 不许两条路对「这个镜像能不能在本宿主实例化」给出不同答案。
    fn make_linker(engine: &Engine) -> Result<Linker<HttpHostState>, String> {
        let mut linker: Linker<HttpHostState> = Linker::new(engine);
        linker
            .func_wrap(
                "env",
                "http_request",
                |mut caller: Caller<'_, HttpHostState>,
                 req_ptr: i32,
                 req_len: i32,
                 resp_ptr: i32,
                 resp_cap: i32|
                 -> i32 {
                    let mem = match caller.get_export("memory").and_then(|e| e.into_memory()) {
                        Some(m) => m,
                        None => return E_NO_MEMORY,
                    };
                    // Pre-checks (they need only a shared borrow of the
                    // store data; the decision fn itself is pure).
                    let req_len_u = req_len as usize;
                    {
                        let data = caller.data();
                        if data.transport.is_none() {
                            return E_NO_TRANSPORT;
                        }
                        if req_len_u == 0 || req_len_u > data.policy.max_request_bytes {
                            return E_REQ_TOO_LARGE;
                        }
                    }
                    let mut buf = vec![0u8; req_len_u];
                    if mem.read(&caller, req_ptr as usize, &mut buf).is_err() {
                        return E_OOB;
                    }
                    // Snapshot transport + policy + used (clone the Arc) to
                    // release the borrow before touching the store again.
                    let (transport, policy, used) = {
                        let d = caller.data();
                        (d.transport.clone(), d.policy.clone(), d.used)
                    };
                    let transport = match transport {
                        Some(t) => t,
                        None => return E_NO_TRANSPORT,
                    };
                    let out = match process_http_request(&transport, &policy, used, &buf) {
                        Ok(o) => o,
                        Err(code) => return code,
                    };
                    if out.len() > resp_cap as usize {
                        return E_RESP_TOO_SMALL;
                    }
                    if mem.write(&mut caller, resp_ptr as usize, &out).is_err() {
                        return E_OOB;
                    }
                    caller.data_mut().used += 1;
                    out.len() as i32
                },
            )
            .map_err(|e| format!("Failed to bind http_request import: {e}"))?;
        Ok(linker)
    }

    fn execute_inner(
        &self,
        module: &Module,
        entry: &str,
        input: &str,
        host_state: HttpHostState,
    ) -> Result<ExecutionResult, String> {
        let start = std::time::Instant::now();
        let mut store = Store::new(&self.engine, host_state);

        if let Some(fuel) = self.config.fuel_limit {
            store.set_fuel(fuel).map_err(|e| format!("Failed to set fuel: {}", e))?;
        }

        let mut linker = Self::make_linker(&self.engine)?;

        let instance = linker.instantiate(&mut store, module)
            .map_err(|e| format!("Failed to instantiate: {}", e))?;
        // ⚠ **ABI 值段**：实例化之后、跑业务入口之前 ⇒ ⇒ 立刻判版本。
        //    ⇒ ⇒ 版本对不上 ⇒ ⇒ 业务入口**根本不会被调用**（不是「跑起来才炸」）。
        abi::check_version(&mut store, &instance).map_err(|e| e.to_string())?;

        let mem = instance
            .get_memory(&mut store, "memory")
            .ok_or_else(|| "memory export not found".to_string())?;
        let memory_used = mem.data_size(&store) / (1024 * 1024);

        let output = self.call_entry(&mut store, &instance, entry, input)?;
        let fuel_consumed = self.config.fuel_limit.unwrap_or(0)
            .saturating_sub(store.get_fuel().unwrap_or(0));
        let duration_ms = start.elapsed().as_millis() as u64;
        Ok(ExecutionResult {
            output,
            fuel_consumed,
            memory_used_mb: std::cmp::max(1, memory_used as u32),
            duration_ms,
        })
    }

    pub fn execute_package(
        &self,
        package: &WasmPackage,
        input: &str,
    ) -> Result<ExecutionResult, String> {
        let module = self.load_module(package)?;
        self.execute(&module, &package.metadata.entry, input)
    }

    fn call_entry<T>(
        &self,
        store: &mut Store<T>,
        instance: &wasmtime::Instance,
        entry: &str,
        input: &str,
    ) -> Result<String, String> {
        let func = instance
            .get_typed_func::<(i32, i32), i32>(&mut *store, entry)
            .map_err(|e| format!("entry '{}' signature mismatch: {}", entry, e))?;

        let mem = instance
            .get_memory(&mut *store, "memory")
            .ok_or_else(|| "memory export not found".to_string())?;

        let input_bytes = input.as_bytes();
        let ptr = 1024;
        mem.write(&mut *store, ptr, input_bytes)
            .map_err(|e| format!("Failed to write to memory: {}", e))?;

        let result = func
            .call(&mut *store, (ptr as i32, input_bytes.len() as i32))
            .map_err(|e| format!("WASM execution failed: {}", e))?;

        if result < 0 {
            return Err(format!(
                "wasm agent returned error code: {} (entry='{}', input_len={})",
                result, entry, input_bytes.len()
            ));
        }

        let resp_len = result as usize;
        let mem_size = mem.data_size(&store);
        if resp_len > mem_size {
            return Err(format!(
                "wasm agent claims resp_len={} but memory only has {} bytes",
                resp_len, mem_size
            ));
        }

        let mut response_bytes = vec![0u8; resp_len];
        mem.read(&mut *store, ptr, &mut response_bytes)
            .map_err(|e| format!("failed to read wasm response: {e}"))?;

        String::from_utf8(response_bytes).map_err(|e| format!("wasm response not utf8: {e}"))
    }
}

impl Default for WasmRuntime {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wasm::package::{PackageId, PackageVersion, PackageMetadata};

    /// **给 WAT 补上 ABI 导出**（ABI v1：synapse_abi_version() -> i32）。
    ///
    /// ⚠ 为什么用「补」而不是「手写」：每个夹具都必须**符合契约**
    ///    ⇒ ⇒ 补齐这件事只有一处做（不许每个夹具各写一遍，漏一个就假绿）。
    fn with_abi(wat: &str) -> String {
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

    #[test]
    fn test_runtime_creation() {
        let runtime = WasmRuntime::new();
        assert_eq!(runtime.config.fuel_limit, Some(10_000_000));
    }

    #[test]
    fn test_strict_config() {
        let config = RuntimeConfig::strict();
        assert_eq!(config.fuel_limit, Some(1_000_000));
        assert_eq!(config.memory_limit_mb, Some(64));
    }

    #[test]
    fn test_permissive_config() {
        let config = RuntimeConfig::permissive();
        assert!(config.fuel_limit.is_none());
        assert_eq!(config.memory_limit_mb, Some(512));
    }

    #[test]
    fn test_load_module_from_bytes() {
        let runtime = WasmRuntime::new();
        let wat = r#"
            (module
                (memory (export "memory") 1)
                (func (export "process") (param i32 i32) (result i32)
                    local.get 0
                )
            )
        "#;

        let bytes = wat::parse_str(&with_abi(wat)).unwrap();
        let module = runtime.load_module_from_bytes(&bytes).unwrap();
        let result = runtime.execute(&module, "process", "test input").unwrap();
        assert!(result.memory_used_mb >= 1);
    }

    #[test]
    fn test_load_module_from_file() {
        let dir = std::env::temp_dir().join(format!("wasm-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let wasm_path = dir.join("test.wasm");

        let wat = r#"
            (module
                (memory (export "memory") 1)
                (func (export "run") (param $p i32) (param $l i32) (result i32)
                    local.get $l
                )
            )
        "#;
        std::fs::write(&wasm_path, wat::parse_str(&with_abi(wat)).unwrap()).unwrap();

        let runtime = WasmRuntime::new();
        let module = runtime.load_module_from_file(&wasm_path).unwrap();
        let result = runtime.execute(&module, "run", "hello-from-disk").unwrap();
        assert_eq!(result.output, "hello-from-disk");
        assert!(result.duration_ms < 1000);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_execute_package() {
        let runtime = WasmRuntime::new();
        let wat = r#"
            (module
                (memory (export "memory") 1)
                (func (export "handle") (param $p i32) (param $l i32) (result i32)
                    local.get $l
                )
            )
        "#;

        let bytes = wat::parse_str(&with_abi(wat)).unwrap();
        let meta = PackageMetadata::new(
            PackageId::new("test-pkg"),
            PackageVersion::new(1, 0, 0),
            "Test",
        )
        .with_entry("handle");

        let pkg = WasmPackage::new(meta, bytes);
        let result = runtime.execute_package(&pkg, "hello").unwrap();
        assert_eq!(result.output, "hello", "echo via same-offset read");
    }

    #[test]
    fn test_execute_package_agent_can_write_offset_zero() {
        let runtime = WasmRuntime::new();
        let wat = r#"
            (module
                (memory (export "memory") 1)
                (func (export "handle") (param $p i32) (param $l i32) (result i32)
                    (memory.copy (i32.const 0) (local.get $p) (local.get $l))
                    (local.get $l)
                )
            )
        "#;
        let bytes = wat::parse_str(&with_abi(wat)).unwrap();
        let meta = PackageMetadata::new(
            PackageId::new("test-pkg"),
            PackageVersion::new(1, 0, 0),
            "Test",
        )
        .with_entry("handle");
        let pkg = WasmPackage::new(meta, bytes);
        let result = runtime.execute_package(&pkg, "echo-from-zero").unwrap();
        assert_eq!(result.output, "echo-from-zero");
    }

    #[test]
    fn test_invalid_wasm_rejected() {
        let runtime = WasmRuntime::new();
        let result = runtime.load_module_from_bytes(&[0, 1, 2, 3]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_entry_rejected() {
        let runtime = WasmRuntime::new();
        let wat = r#"
            (module
                (memory (export "memory") 1)
            )
        "#;

        let bytes = wat::parse_str(&with_abi(wat)).unwrap();
        let module = runtime.load_module_from_bytes(&bytes).unwrap();
        let result = runtime.execute(&module, "nonexistent", "x");
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_abi_export_is_rejected_at_load() {
        let runtime = WasmRuntime::new();
        let wat = r#"
            (module
                (memory (export "memory") 1)
                (func (export "handle") (param $p i32) (param $l i32) (result i32)
                    local.get $l
                )
            )
        "#;
        let bytes = wat::parse_str(wat).unwrap();
        let err = runtime.load_module_from_bytes(&bytes).unwrap_err();
        assert!(err.contains("ABI incompatible"), "err = {err}");
        assert!(err.contains("synapse_abi_version"), "err = {err}");
    }

    #[test]
    fn test_abi_version_mismatch_is_rejected_before_entry_runs() {
        let runtime = WasmRuntime::new();
        let wat = r#"
            (module
                (memory (export "memory") 1)
                (func (export "synapse_abi_version") (result i32) (i32.const 2))
                (func (export "handle") (param $p i32) (param $l i32) (result i32)
                    local.get $l
                )
            )
        "#;
        let bytes = wat::parse_str(wat).unwrap();
        let module = runtime.load_module_from_bytes(&bytes).unwrap();
        let err = runtime.execute(&module, "handle", "x").unwrap_err();
        assert!(err.contains("ABI incompatible"), "err = {err}");
        assert!(err.contains('2'), "err = {err}");
    }

    #[test]
    fn test_missing_abi_export_is_rejected_at_load() {
        let runtime = WasmRuntime::new();
        // ⚠ **没有** synapse_abi_version 导出 ⇒ ⇒ 装载当场被拒
        //    （今天没有这一格 ⇒ ⇒ 它会被装进去、注册成叶区、派发时才「消失」）。
        let wat = r#"
            (module
                (memory (export "memory") 1)
                (func (export "handle") (param $p i32) (param $l i32) (result i32)
                    local.get $l
                )
            )
        "#;
        let bytes = wat::parse_str(wat).unwrap();
        let err = runtime.load_module_from_bytes(&bytes).unwrap_err();
        assert!(err.contains("ABI incompatible"), "err = {err}");
        assert!(err.contains("synapse_abi_version"), "err = {err}");
    }

    #[test]
    fn test_abi_version_mismatch_is_rejected_before_entry_runs() {
        let runtime = WasmRuntime::new();
        let wat = r#"
            (module
                (memory (export "memory") 1)
                (func (export "synapse_abi_version") (result i32) (i32.const 2))
                (func (export "handle") (param $p i32) (param $l i32) (result i32)
                    local.get $l
                )
            )
        "#;
        let bytes = wat::parse_str(wat).unwrap();
        // 静态段过（导出在、签名对）⇒ ⇒ 装载成功；
        let module = runtime.load_module_from_bytes(&bytes).unwrap();
        // 值段红 ⇒ ⇒ 业务入口**不会被调用**，错里带两个数。
        let err = runtime.execute(&module, "handle", "x").unwrap_err();
        assert!(err.contains("ABI incompatible"), "err = {err}");
        assert!(err.contains('2'), "err = {err}");
    }

    #[test]
    fn test_handshake_accepts_matching_version() {
        let runtime = WasmRuntime::new();
        let wat = r#"
            (module
                (memory (export "memory") 1)
                (func (export "synapse_abi_version") (result i32) (i32.const 1))
                (func (export "handle") (param $p i32) (param $l i32) (result i32)
                    local.get $l
                )
            )
        "#;
        let bytes = wat::parse_str(wat).unwrap();
        let module = runtime.load_module_from_bytes(&bytes).unwrap();
        runtime.handshake(&module).unwrap();
    }

    #[test]
    fn test_handshake_rejects_mismatch_and_carries_both_numbers() {
        let runtime = WasmRuntime::new();
        let wat = r#"
            (module
                (memory (export "memory") 1)
                (func (export "synapse_abi_version") (result i32) (i32.const 7))
            )
        "#;
        let bytes = wat::parse_str(wat).unwrap();
        let module = runtime.load_module_from_bytes(&bytes).unwrap();
        let err = runtime.handshake(&module).unwrap_err();
        assert!(err.contains("ABI incompatible"), "err = {err}");
        assert!(err.contains('7'), "err = {err}");
        assert!(err.contains('1'), "err = {err}");
    }
}