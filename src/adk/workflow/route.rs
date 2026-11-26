//! Routing — ADK 2.0's official shape (`google/adk-go` `workflow`).
//!
//! ## 官方一手（逐字）
//!
//! ```go
//! // Route defines the interface for matching execution results to edges.
//! type Route interface {
//!     Matches(event *session.Event) bool
//! }
//!
//! func matchRoute(routeValue string, event *session.Event) bool {
//!     return slices.Contains(event.Routes, routeValue)
//! }
//!
//! type StringRoute string
//!
//! type IntRoute int
//!
//! type BoolRoute bool
//!
//! type MultiRoute[T comparable] []T
//!
//! // Default is a special route that matches when no other concrete routes match.
//! var Default Route = &defaultRoute{}
//!
//! func (r *defaultRoute) Matches(event *session.Event) bool {
//!     return false
//! }
//! ```
//!
//! ## 这一刀对齐了什么（**三处**）
//!
//! ❶ **官方没有「类型化的路由值」这一层** —— 节点发出的路由值就是**字符串**
//!   （`Event.Routes []string`）⇒ ⇒ 我们那层 `RouteValue`（Text／Number／Flag）
//!   是**自造的** ⇒ ⇒ 退场：产出侧与匹配侧**一律是官方那枚字符串**。
//! ❷ **匹配按字符串比**（官方 `matchRoute` ＝ `slices.Contains(event.Routes, …)`）
//!   ⇒ ⇒ 官方那两种声明（`StringRoute("1")` 与 `IntRoute(1)`）**命中同一个事件**
//!   ⇒ ⇒ 我们以前按**类型相等**比 ⇒ ⇒ **比官方严** ⇒ ⇒ 分支该走没走
//!   （「失败长得像成功」的同族：引擎说「没有匹配的分支」，官方会走）。
//! ❸ **`Default` 是哨兵**：它自己**永远不匹配**（官方 `defaultRoute.Matches` 恒 false）
//!   ⇒ ⇒ 兜底那条由**调度器**单独认出 ⇒ ⇒ [`Route::is_default`]。
//!
//! ## 如实记账：两处**形状**差别
//!
//! · 官方 `Route` 是**接口**（Go），Rust 这边用**枚举**（封闭家族）承载
//!   ⇒ ⇒ 成员名**逐字官方**（`Route`／`StringRoute`／`IntRoute`／
//!   `BoolRoute`／`MultiRoute`／`Default`）⇒ ⇒ 可观察行为一致。
//! · 官方 `MultiRoute[T comparable]` 带**泛型参数**，我们这边固定成**字符串**
//!   （`MultiRoute(Vec<String>)`）⇒ ⇒ 官方 `MultiRoute[int]` 的那层
//!   `fmt.Sprint` 归一，在我们就得由调用方自己写成 `"1"`。

use serde::{Deserialize, Serialize};

/// A routing condition on one outgoing edge — ADK 2.0's **`Route`** family.
///
/// ⚠️ **官方 `Route` 是接口**（Go），Rust 这边用**枚举**（封闭家族）承载
///   ⇒ ⇒ 成员名**逐字官方**：`StringRoute` / `IntRoute` / `BoolRoute` /
///   `MultiRoute`，兜底那条是 **`Default`** 哨兵。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Route {
    /// 官方 `StringRoute` — 按字符串比。
    StringRoute(String),
    /// 官方 `IntRoute` — 按**十进制字符串**比（官方 `fmt.Sprint`）。
    IntRoute(i64),
    /// 官方 `BoolRoute` — 按 **`"true"`/`"false"`** 比（官方 `fmt.Sprint`）。
    BoolRoute(bool),
    /// 官方 `MultiRoute[T]` — 列表里**任意一个**命中即命中。
    MultiRoute(Vec<String>),
    /// 官方 `Default` 哨兵 — **自己永远不匹配**（官方 `defaultRoute.Matches` 恒 false）。
    Default,
}

impl Route {
    /// 官方 `StringRoute`。
    pub fn string(v: impl Into<String>) -> Self {
        Self::StringRoute(v.into())
    }

    /// 官方 `IntRoute`（匹配时按**十进制字符串**比）。
    pub fn int(v: i64) -> Self {
        Self::IntRoute(v)
    }

    /// 官方 `BoolRoute`（匹配时按 **`"true"`/`"false"`** 比）。
    pub fn bool(v: bool) -> Self {
        Self::BoolRoute(v)
    }

    /// 官方 `MultiRoute[T]`（我们这边 `T` 固定为字符串）。
    pub fn multi<I, S>(v: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self::MultiRoute(v.into_iter().map(Into::into).collect())
    }

    /// 官方 `Default` 哨兵（兜底那条）。
    pub fn default_route() -> Self {
        Self::Default
    }

    /// 官方匹配语义：**一律按字符串**比。
    ///
    /// 官方 `matchRoute(routeValue string, event *session.Event) bool`
    /// ＝ `slices.Contains(event.Routes, routeValue)` ⇒ ⇒ 官方读的是**事件上那枚
    /// `routes`**；我们读的是引擎手里**同一枚切片** ⇒ ⇒ 判据一致。
    ///
    /// ⚠️ **这一条是语义**：官方 `IntRoute(1)` 与 `StringRoute("1")`
    ///   **命中同一个事件** ⇒ ⇒ 以前我们按类型相等比 ⇒ ⇒ **比官方严**。
    pub fn matches(&self, emitted: &[String]) -> bool {
        match self {
            Self::StringRoute(s) => emitted.iter().any(|e| e == s),
            Self::IntRoute(n) => emitted.iter().any(|e| e == &n.to_string()),
            Self::BoolRoute(b) => emitted.iter().any(|e| e == &b.to_string()),
            Self::MultiRoute(vs) => vs.iter().any(|v| emitted.iter().any(|e| e == v)),
            // 官方 `defaultRoute.Matches` 恒 false ⇒ ⇒ 兜底那条由调度器单独认。
            Self::Default => false,
        }
    }

    /// 官方那个 `Default` 哨兵（它自己永远不匹配 ⇒ ⇒ 只能被**调度器**认出）。
    pub fn is_default(&self) -> bool {
        matches!(self, Self::Default)
    }
}
