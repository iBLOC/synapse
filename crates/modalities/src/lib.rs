//! **输入模态词表 ＋ 归一** —— 全系统**唯一**一份。
//!
//! ## 为什么单独一个 crate（2026-11-24）
//!
//! ⚠️ **词表只有一份，但要用它的人有三个仓**：synapse（出厂清单／云端读面）、
//! neuron（引擎自报／`/v1/models` 目录面）、端脑（读面归一）。
//! ⇒ ⇒ 此前「归一」住在 **synapse 主 crate** 里 ⇒ ⇒ 而 **neuron 依赖不了它**
//! （neuron 只依赖 `synapse-privacy` 那一个小 crate ⇒ ⇒ 拉主 crate 会
//! 把整个运行时拖进来）⇒ ⇒ 于是 neuron 那一侧**要么没有归一**（⇒ ⇒ 端脑读面
//! 收到 `text_input`／`image_input` ⇒ ⇒ **两套词表** ⇒ ⇒ 客户端
//! 拿到 `text_input` 却按 `text` 判 ⇒ ⇒ **界面这一格空着**），
//! 要么**自己抄一份映射**（⇒ ⇒ 两份映射必漂 ⇒ ⇒ 两端各说各的）。
//!
//! ⇒ ⇒ 所以：**词表与归一下沉到一个小 crate**（照 `crates/privacy` 的先例）
//! ⇒ ⇒ 三个仓引**同一份** ⇒ ⇒ **归一只有一处**（这一族的老规矩不许破）。
//!
//! ## 这一份管什么
//!
//! - **词表**（`INPUT_MODALITIES`）：`text` ／ `image` ／ `audio` ／ `video` ／ `pdf`。
//! - **归一**（`normalize_modality`）：上游给的**任意**词 → 词表里的词。
//!   上游那一侧说的可能是 `text_input`（neuron's 引擎自报）、
//!   `image_url`（OpenRouter）、`file`（文档类）…… ⇒ ⇒ **一律归到
//!   同一张词表** ⇒ ⇒ **下游只认这一套拼法**。
//!
//! ⚠️ **不是模态的词一律不归**（`tools` ／ `function_calling` ／
//! `tool_input` ／ `*_output`）⇒ ⇒ 工具与输出是**能力档那一轴**
//! ⇒ ⇒ 归成 `text` 就是骗人。

/// **glob 简化版匹配器**（随「模型卡真相」规则表一起住在这里 ⇒ ⇒ 三仓共用
/// 同一份匹配语义）。
pub mod glob;

/// **出厂「模型 → 输入模态」清单**（**模型卡真相**那一轴：官方文档说这条
/// **模型**吃什么）⇒ ⇒ 与 neuron's **部署真相**那一轴分开 ⇒ ⇒ 两个轴
/// **不许混**。
pub mod input_modalities;

pub use glob::glob_matches;
pub use input_modalities::{
    catalog_input_modalities, catalog_input_modalities_doc, InputModalityRule, RULES,
};

/// **输入模态词表** —— 全系统共用的**唯一**词表。
///
/// ⚠️ `pdf` = 文档类输入（PDF ／ 文件）。上游若只说 `file` ⇒ 归到
/// `pdf`（本词表里唯一的文档类）。
pub const INPUT_MODALITIES: &[&str] = &["text", "image", "audio", "video", "pdf"];

/// 上游给的模态词 → 词表里的词（大小写／别名归一）。
///
/// `None` ⇒ 不认识的词（`tools` ／ `function_calling` 这类**不是模态**的词
/// ⇒ ⇒ 跳过，不当模态）。
pub fn normalize_modality(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "text" | "txt" | "string" => Some("text"),
        "image" | "images" | "image_url" => Some("image"),
        "audio" | "sound" => Some("audio"),
        "video" => Some("video"),
        // ⚠️ `file` 归 `pdf` —— 本词表里唯一的文档类（OpenRouter 的
        // `architecture.input_modalities` 用的是 `file`）。
        "pdf" | "document" | "file" => Some("pdf"),
        // ⚠️ **引擎自报的那一套词**（2026-11-24）—— neuron 的
        // `capabilities::Modality::as_str()` 逐字是 `text_input` ／
        // `image_input` ／ `audio_input` ／ `video_input` ／
        // `document_input` ⇒ ⇒ 那也是**上游给的词**（引擎自己报的那份）
        // ⇒ ⇒ 归一到**同一张词表** ⇒ ⇒ **不许另建一份映射表**
        // （两套映射 ⇒ ⇒ 必漂 ⇒ ⇒ 两端各说各的）。
        //
        // ⚠️ **`tool_input` 不在列** —— 工具**不是模态**（那是能力档那一轴）
        // ⇒ ⇒ 把它归成 `text` 就是骗人。
        "text_input" => Some("text"),
        "image_input" => Some("image"),
        "audio_input" => Some("audio"),
        "video_input" => Some("video"),
        "document_input" => Some("pdf"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ⚠️ **上游给的词一律归到词表**（大小写／空白／别名）。
    #[test]
    fn upstream_modality_words_are_normalized() {
        assert_eq!(normalize_modality("TEXT"), Some("text"));
        assert_eq!(normalize_modality("Image"), Some("image"));
        assert_eq!(normalize_modality(" audio "), Some("audio"));
        assert_eq!(normalize_modality("file"), Some("pdf"));
        // ⚠️ 不是模态的词 ⇒ 不许当成模态。
        assert_eq!(normalize_modality("tools"), None);
        assert_eq!(normalize_modality("function_calling"), None);
        assert_eq!(normalize_modality(""), None);
    }

    /// ⚠️ **引擎自报的那一套词**（2026-11-24）—— neuron 的
    /// `capabilities::Modality::as_str()` 逐字 ⇒ ⇒ 归一到同一张词表 ⇒ ⇒
    /// **不许另建一份映射表**。
    #[test]
    fn the_engine_reported_modality_words_land_on_the_same_vocabulary() {
        assert_eq!(normalize_modality("text_input"), Some("text"));
        assert_eq!(normalize_modality("image_input"), Some("image"));
        assert_eq!(normalize_modality("audio_input"), Some("audio"));
        assert_eq!(normalize_modality("video_input"), Some("video"));
        assert_eq!(normalize_modality("document_input"), Some("pdf"));
        // ⚠️ **负控**：工具**不是模态**（能力档那一轴）⇒ ⇒ 不许归成 text。
        assert_eq!(normalize_modality("tool_input"), None);
        // ⚠️ **负控**：输出那一侧不是**输入**模态 ⇒ ⇒ 不许归。
        assert_eq!(normalize_modality("text_output"), None);
        assert_eq!(normalize_modality("image_output"), None);
        assert_eq!(normalize_modality("video_output"), None);
    }

    /// ⚠️ **归一的**结果**必须落在词表里** —— 不许出现词表以外的拼法 ⇒ ⇒
    /// 下游（两端客户端）只认这一套 ⇒ ⇒ 归一漏一个词就是「界面这一格空着」。
    #[test]
    fn every_normalized_word_is_inside_the_vocabulary() {
        for raw in [
            "text",
            "image",
            "audio",
            "video",
            "pdf",
            "text_input",
            "image_input",
            "audio_input",
            "video_input",
            "document_input",
            "file",
            "image_url",
        ] {
            let word = normalize_modality(raw).unwrap_or_else(|| panic!("{raw} 必须能归一"));
            assert!(
                INPUT_MODALITIES.contains(&word),
                "{raw} 归成了 {word} ⇒ ⇒ 那不在词表里 ⇒ ⇒ 下游认不得"
            );
        }
    }
}
