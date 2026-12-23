//! **叶区频次观测面** —— 「哪个叶区被叫了多少次、最近一次什么时候、耗时多少」
//!
//! ## 为什么要有这一格（2026-12-22 第一刀 A 档·第一格）
//!
//! 「哪些叶区频次低、值得先 WASM 化」这句话**今天没有读数支撑** ⇒ ⇒
//! 复核件（`shadow/docs/superpowers/architecture/2026-12-21-leaf-wasm-pilot-recheck.md`
//! §3.2）实读：只有 temporal／amygdala／occipital／parietal 四个**独立进程**叶区
//! 各自有 Prometheus counter；**内嵌叶区（提醒调度器 scheduler、任务库 task_store）
//! 与两个候选试点目标零读数** ⇒ ⇒ 「低频」今天不可机判。
//!
//! ⇒ ⇒ 这一面**补的是「跨叶区可比的那一格」**：谁被叫过多少次。
//!
//! ## 三条设计决定
//!
//! ❶ **零业务语义** —— 这一面只**读**不**改**：不改变任何返回值、不改变任何
//!    分支、不吞任何错误。调用方把「这次调用花了多久、成没成」**递进来**，
//!    这一面负责**记下来**。
//! ❷ **进程内计数 ＋ 快照读出** —— 落点是**内存里的一个表**（不是文件、不是网络）
//!    ⇒ ⇒ 零 IO、零锁等待（写锁只在更新一行时持有）、零新增依赖。
//!    读出面 = [`snapshot()`]（结构化）＋ [`snapshot_json()`]（机器可读）。
//! ❸ **命名空间按叶区名** —— 键是**叶区名**（`String`）⇒ ⇒ 独立进程叶区与
//!    内嵌叶区**同一张表**、同一套口径 ⇒ ⇒ 才可比。
//!
//! ## 为什么键是「叶区名」而不是「skill 名」
//!
//! 因为要回答的问题是「**哪个叶区**低频」，不是「哪个技能低频」⇒ ⇒
//! 键必须是叶区身份 ⇒ ⇒ 调用方传**叶区名**。
//!
//! ## 时间戳口径
//!
//! `last_called_at_ms` = **Unix 毫秒**（UTC）⇒ ⇒ 跨进程可比、跨端可比
//! ⇒ ⇒ 不依赖任何本地时区设置。

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// 一枚叶区的一次频次读数。
///
/// ⚠️ **字段口径**（每一格都能指回事实）：
/// · `calls` —— 被调用的总次数（成功与失败都算一次「被调用」）。
/// · `errors` —— 其中**失败**的次数（调用方判定失败时传 `false`）。
/// · `last_called_at_ms` —— 最近一次被调用的 Unix 毫秒。
/// · `last_duration_ms` —— 最近一次的耗时（毫秒）。
/// · `total_duration_ms` —— 累计耗时（毫秒）⇒ ⇒ 与 `calls` 相除 = 平均耗时。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LobeFrequency {
    pub calls: u64,
    pub errors: u64,
    pub last_called_at_ms: u64,
    pub last_duration_ms: u64,
    pub total_duration_ms: u64,
}

impl LobeFrequency {
    /// 平均耗时（毫秒）—— 调用次数为 0 时给 0（不是除零）。
    pub fn average_duration_ms(&self) -> u64 {
        if self.calls == 0 {
            0
        } else {
            self.total_duration_ms / self.calls
        }
    }
}

/// 全局表 —— **一个进程一张表**。
///
/// ⚠️ **为什么用 `OnceLock` ＋ `Mutex`**（而不是 `RwLock`）：写路径极短
/// （更新一行）⇒ ⇒ 读锁的并发收益抵不上它的复杂度 ⇒ ⇒ 一把普通互斥锁足够。
/// ⇒ ⇒ 且**不引任何新依赖**（`std::sync` 自带）。
static TABLE: OnceLock<Mutex<BTreeMap<String, LobeFrequency>>> = OnceLock::new();

fn table() -> &'static Mutex<BTreeMap<String, LobeFrequency>> {
    TABLE.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// **现在**是 Unix 多少毫秒（UTC）—— 不可用时给 0（不是 panic）。
fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// **记一次调用** —— 唯一的写入口。
///
/// ⚠️ **不返回任何东西、不 panic** ⇒ ⇒ 调用方**不可能**因为观测而失败
/// ⇒ ⇒ 「不许改业务语义」这一条在类型层面就成立。
///
/// · `lobe` —— 叶区名（键）。
/// · `duration_ms` —— 这次调用耗时（毫秒）。
/// · `ok` —— 这次调用成没成（失败时调用方传 `false` ⇒ ⇒ 进 `errors`）。
///
/// ⚠️ **锁中毒不许传播成 panic** —— 取锁失败时**放弃这一次记账**
/// （观测丢一条，业务不受影响）⇒ ⇒ 用 `unwrap_or_else(|e| e.into_inner())`
/// 把中毒的锁**取回来**（数据仍在里面）。
pub fn record(lobe: &str, duration_ms: u64, ok: bool) {
    let mut guard = table().lock().unwrap_or_else(|e| e.into_inner());
    let entry = guard.entry(lobe.to_string()).or_default();
    entry.calls += 1;
    if !ok {
        entry.errors += 1;
    }
    entry.last_called_at_ms = now_unix_ms();
    entry.last_duration_ms = duration_ms;
    entry.total_duration_ms = entry.total_duration_ms.saturating_add(duration_ms);
}

/// **读出全部频次** —— 按叶区名**字典序**（⇒ ⇒ 快照是稳定的、可逐字比对）。
pub fn snapshot() -> Vec<(String, LobeFrequency)> {
    let guard = table().lock().unwrap_or_else(|e| e.into_inner());
    guard.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// **读出单个叶区** —— 没有则给 `None`（不是 0 值，避免「没被叫过」与「零次」混淆）。
pub fn get(lobe: &str) -> Option<LobeFrequency> {
    let guard = table().lock().unwrap_or_else(|e| e.into_inner());
    guard.get(lobe).cloned()
}

/// **机器可读快照** —— JSON 数组。
///
/// ⚠️ **形状固定**（⇒ ⇒ 消费方不必猜）：
/// `[{"lobe":"…","calls":N,"errors":N,"last_called_at_ms":N,"last_duration_ms":N,"total_duration_ms":N}]`
pub fn snapshot_json() -> String {
    let rows = snapshot();
    let mut out = String::from("[");
    for (i, (lobe, f)) in rows.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"lobe\":{},\"calls\":{},\"errors\":{},\"last_called_at_ms\":{},\"last_duration_ms\":{},\"total_duration_ms\":{}}}",
            serde_json::to_string(lobe).unwrap_or_else(|_| "\"\"".to_string()),
            f.calls,
            f.errors,
            f.last_called_at_ms,
            f.last_duration_ms,
            f.total_duration_ms,
        ));
    }
    out.push(']');
    out
}

/// **清空整张表** —— 只给测试用（生产路径不许调用）。
#[cfg(test)]
pub fn reset_for_test() {
    let mut guard = table().lock().unwrap_or_else(|e| e.into_inner());
    guard.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ⚠️ **共享全局表** ⇒ ⇒ 这些测试**共用一张表** ⇒ ⇒
    /// ⇒ 必须**串行**（否则互相看见对方的计数）⇒ ⇒ 用一把测试锁串起来。
    static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn record_counts_calls_errors_and_duration() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test();
        record("temporal", 12, true);
        record("temporal", 30, false);
        let f = get("temporal").expect("temporal was recorded");
        assert_eq!(f.calls, 2);
        assert_eq!(f.errors, 1);
        assert_eq!(f.last_duration_ms, 30);
        assert_eq!(f.total_duration_ms, 42);
        assert_eq!(f.average_duration_ms(), 21);
        reset_for_test();
    }

    #[test]
    fn an_unrecorded_lobe_is_none_not_zero() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test();
        record("amygdala", 1, true);
        assert!(get("never_called").is_none());
        reset_for_test();
    }

    #[test]
    fn the_snapshot_is_sorted_by_lobe_name() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test();
        record("parietal", 1, true);
        record("amygdala", 2, true);
        record("temporal", 3, true);
        let names: Vec<String> = snapshot().into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, vec!["amygdala", "parietal", "temporal"]);
        reset_for_test();
    }

    #[test]
    fn the_json_snapshot_carries_every_field() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test();
        record("occipital", 7, true);
        let json = snapshot_json();
        assert!(json.starts_with('['));
        assert!(json.contains("\"lobe\":\"occipital\""));
        assert!(json.contains("\"calls\":1"));
        assert!(json.contains("\"errors\":0"));
        assert!(json.contains("\"last_duration_ms\":7"));
        assert!(json.contains("\"total_duration_ms\":7"));
        // 机器可读 ⇒ ⇒ 必须能被 serde_json 解析（形状固定）。
        let parsed: serde_json::Value = serde_json::from_str(&json).expect("json parses");
        assert_eq!(parsed[0]["lobe"], "occipital");
        reset_for_test();
    }

    #[test]
    fn recording_never_panics_on_a_poisoned_lock() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test();
        record("hippocampus", 5, true);
        // 故意中毒：持锁时 panic ⇒ ⇒ 锁被毒化 ⇒ ⇒ 下一次 record 必须仍然不 panic。
        let _ = std::panic::catch_unwind(|| {
            let _held = table().lock().unwrap_or_else(|e| e.into_inner());
            panic!("poison the lock on purpose");
        });
        record("hippocampus", 6, true); // ← 不许 panic
        let f = get("hippocampus").expect("still recorded");
        assert_eq!(f.calls, 2);
        reset_for_test();
    }
}
