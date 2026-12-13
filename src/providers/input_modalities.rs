//! **上游给的输入模态** —— 「上游形状」与「归一」这一族住在这里。
//!
//! ⚠️ **出厂「模型 → 输入模态」清单（模型卡真相那一轴）已经下沉**到
//! `synapse-modalities` 小 crate（2026-12-12）⇒ ⇒ 因为**三个仓**都要读它
//! （synapse / neuron / 端脑）⇒ ⇒ 而 **neuron 依赖不了 synapse 主 crate**
//! ⇒ ⇒ 规则表留在主 crate ⇒ ⇒ neuron 那一侧**永远够不着** ⇒ ⇒ 本地那条
//! 向量化模型官方卡明明写着四个模态，界面上却只显示文本。
//!
//! ⇒ ⇒ **本文件的公开路径一个字没变**（`synapse::providers::input_modalities::`
//! ⇒ ⇒ `catalog_input_modalities` / `catalog_input_modalities_doc` / `RULES` /
//! ⇒ ⇒ `InputModalityRule` / `normalize_modality` / `INPUT_MODALITIES` 照旧
//! ⇒ ⇒ 能用）⇒ ⇒ 调用方零改动。

pub use synapse_modalities::{
    catalog_input_modalities, catalog_input_modalities_doc, normalize_modality,
    InputModalityRule, INPUT_MODALITIES, RULES,
};

/// **上游给的输入模态原值** —— 三种已知形状里取**第一个非空的**。
///
/// ① `architecture.input_modalities`（**OpenRouter 的真形状**）
/// ② 顶层 `input_modalities`
/// ③ `modalities.input`
///
/// ⚠ 返的是**原值**（不归一）⇒ ⇒ 「归一 ＋ 判来源」是**读面**的活
/// （端脑读面 `effective_input_modalities`）⇒ ⇒ 这里只回答
/// 「**上游说了什么**」⇒ ⇒ **目录层与端脑写面共用这一条口径**
/// （别各写一套 ⇒ ⇒ 上游换个形状两处不会跑偏）。
pub fn pick_upstream_modalities(
    architecture: &[String],
    top_level: &[String],
    modalities_input: &[String],
) -> Vec<String> {
    for candidate in [architecture, top_level, modalities_input] {
        let list: Vec<String> = candidate
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !list.is_empty() {
            return list;
        }
    }
    Vec::new()
}

/// 上游给的输入模态原值（从**原始 JSON** 里取）—— 端脑的写面用它。
///
/// ⚠ 形状判定与 `pick_upstream_modalities` **同一套**。
pub fn upstream_input_modalities(model: &serde_json::Value) -> Vec<String> {
    fn words(v: Option<&serde_json::Value>) -> Vec<String> {
        v.and_then(|x| x.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|s| s.as_str())
                    .map(|s| s.to_string())
                    .collect()
            })
            .unwrap_or_default()
    }
    let architecture = words(model.pointer("/architecture/input_modalities"));
    let top_level = words(model.get("input_modalities"));
    let modalities_input = words(model.pointer("/modalities/input"));
    pick_upstream_modalities(&architecture, &top_level, &modalities_input)
}

#[cfg(test)]
mod tests {
    use super::*;
/// ⚠️ **上游的三种形状只有一套口径**（2026-11-16）—— 目录层与
    /// 端脑写面共用 `pick_upstream_modalities` ⇒ ⇒ 上游换个字段名两处
    /// 不会跑偏。
    #[test]
    fn the_upstream_shapes_are_picked_in_one_place() {
        // ① `architecture.input_modalities` 优先（OpenRouter 的真形状）。
        let all_three = serde_json::json!({
            "architecture": {"input_modalities": ["text", "image"]},
            "input_modalities": ["audio"],
            "modalities": {"input": ["video"]}
        });
        assert_eq!(
            upstream_input_modalities(&all_three),
            vec!["text".to_string(), "image".to_string()]
        );
        // ② 没有 architecture ⇒ ⇒ 顶层那份。
        let top = serde_json::json!({"input_modalities": ["audio"]});
        assert_eq!(upstream_input_modalities(&top), vec!["audio".to_string()]);
        // ③ 只有 `modalities.input` ⇒ ⇒ 那份。
        let nested = serde_json::json!({"modalities": {"input": ["video"]}});
        assert_eq!(upstream_input_modalities(&nested), vec!["video".to_string()]);
        // ④ 一个都没有 ⇒ ⇒ 空（**不是**「只能吃文本」）。
        assert!(upstream_input_modalities(&serde_json::json!({"id": "x"})).is_empty());
    }
}
