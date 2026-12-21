//! **WASM 运行时的唯一口径** —— 「这台机器上运行时到底可不可用」。
//!
//! ## 守什么
//!
//! wasmtime 的代码生成器（cranelift-codegen）**只有四个 64 位后端**：
//! `x86_64` / `aarch64` / `riscv64` / `s390x`
//! （实测：cranelift-codegen-0.137.3 的 `src/isa/` 只有 `pulley_shared`、
//! `riscv64`、`s390x`、`aarch64`、`x64` 五个目录 —— **没有 arm32、没有 x86 32 位**）。
//!
//! ⇒ ⇒ **32 位 ARM**（Android `armeabi-v7a`）**编** wasmtime 必然炸，且炸点很深
//!    （`no supported isa found for arch 'armv7'`）⇒ ⇒ 这一格今天只能**静态判**。
//!
//! ## 合成一个 cfg
//!
//! `Cargo.toml` 里 wasmtime 已经**按 target 收窄**（依赖表那一层）⇒ ⇒ 但
//! 「依赖在图里」≠「运行时可用」⇒ ⇒ 这里把两件事合成**一个 cfg**：
//!
//! * `cfg(wasm_runtime)` ＝ **feature `wasm-runtime` 开着** ∧ **target 受支持**
//!
//! ⇒ ⇒ 源码里**只认这一个 cfg**（不许在业务代码里手写 `target_arch` 判断）⇒ ⇒
//!    「各端开关可判」＝ 一张表 ＋ 一条 build.rs 规则。
//!
//! ## 不支持的 target 上是「桩」，不是「消失」
//!
//! ⇒ ⇒ `synapse::wasm::*` 的公开面在**所有** target 上一字不变 ⇒ ⇒ 消费方
//!    （大脑仓）零改动 ⇒ ⇒ 但每次装载都返回一句**可读的错** ⇒ ⇒
//!    **失败长得像失败**（不是「叶区静默少了」）。

use std::env;

/// wasmtime/cranelift 支持的宿主架构（与 cranelift-codegen 的 `src/isa/` 同形）。
///
/// ⚠️ 这张表是**抄上游后端目录**的 ⇒ ⇒ 上游加后端时要跟着改（判据会盯）。
pub const SUPPORTED_ARCHES: &[&str] = &["x86_64", "aarch64", "riscv64", "s390x"];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    // ⚠ 自定义 cfg 必须先声明，否则 Rust 会为「未知 cfg」告警（1.80+）。
    println!("cargo::rustc-check-cfg=cfg(wasm_runtime)");

    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_else(|_| "unknown".to_string());
    let feature_on = env::var_os("CARGO_FEATURE_WASM_RUNTIME").is_some();
    let arch_ok = SUPPORTED_ARCHES.contains(&arch.as_str());

    // 供 runtime_stub.rs 生成**可读**的原因（不许只说「unsupported」）。
    println!("cargo::rustc-env=SYNAPSE_WASM_TARGET_ARCH={arch}");
    println!(
        "cargo::rustc-env=SYNAPSE_WASM_SUPPORTED_ARCHES={}",
        SUPPORTED_ARCHES.join(",")
    );

    if feature_on && arch_ok {
        println!("cargo::rustc-cfg=wasm_runtime");
    }
}
