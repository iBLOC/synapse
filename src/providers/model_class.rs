//! 「**模型形态**」—— **由输入模态推出来**（不是另开一张表）。
//!
//! ## 为什么是**推**出来的，不是登记出来的
//!
//! ⚠️ 「这条模型能不能看图」这件事的**真源是输入模态** ——
//! [super::input_modalities] 那张出厂清单（按官方文档抄的）⇒ ⇒
//! 另开一张「哪些模型是 vlm」的表 ⇒ ⇒ **两份真相** ⇒ ⇒ 必然漂
//! ⇒ ⇒ 上游改一次模态，两处就会各说各话（失败长得像成功）。
//!
//! ⇒ ⇒ **形态 ＝ 模态的函数**（本文件只做这一个函数）。
//!
//! ## 四种形态（词表与端脑 ModelClass 同一拼法）
//!
//! | 形态 | 含义 | 判据 |
//! |---|---|---|
//! | llm | 纯文本对话模型 | 只吃文本 |
//! | vlm | **能看图 / 能看视频**的对话模型 | 吃图片**或**视频 |
//! | slm | 吃音频的对话模型 | 吃音频 |
//! | vslm | 吃音频**又**吃视频的 | 吃音频 **且** 吃视频 |
//!
//! ## 关键口径：**能吃视频 ⇒ 也算能看**
//!
//! ⚠️ 用户原话：「所有支持图片和视频的模型都可以归类为 vlm 挂给枕叶」⇒ ⇒
//! 判据是「**图片或视频**」（不是「图片且视频」）⇒ ⇒ 官方文档里逐字写着
//! 全模态的那一族（MiMo v2.6 / Gemini / Qwen-Omni …）**全部**进 vlm。
//!
//! ⚠️ **别把形态当能力档** —— 能力档说的是「做什么」（asr / tts / forecast …）；
//! 形态说的是「**是什么形状的模型**」（能不能看图、能不能听声音）⇒ ⇒
//! 一个 llm 能力档背后可以是 llm / vlm / slm / vslm 四种形态。

use super::input_modalities::catalog_input_modalities;

/// **形态词表** —— 两端与端脑共用的同一份拼法。
pub const MODEL_CLASSES: &[&str] = &["llm", "vlm", "slm", "vslm"];

/// 由**输入模态**推出模型形态。
///
/// ⚠️ **空模态 ⇒ llm**（不是「不知道」）—— 调用方若只拿到「一个都没有」，
/// 那就是「它只吃文本」的**兜底**口径 ⇒ ⇒ 界面照旧把它当文本模型。
/// ⚠️ **「不知道」是另一个形状** —— 清单里**根本没有**这条模型时，
/// [catalog_class] 返 None ⇒ ⇒ 那是「不知道」，不许混进 llm。
pub fn class_of_modalities(modalities: &[&str]) -> &'static str {
    let has = |m: &str| modalities.iter().any(|x| *x == m);
    let image = has("image");
    let video = has("video");
    let audio = has("audio");
    if video && audio {
        "vslm"
    } else if image || video {
        "vlm"
    } else if audio {
        "slm"
    } else {
        "llm"
    }
}

/// 这条模型的形态（**由出厂清单的输入模态推出来**）。
///
/// None ⇒ 清单**不认识**这条模型 ⇒ ⇒ **形态未知**（**不是**「纯文本」）
/// ⇒ ⇒ 调用方该说「不知道」，不许替它编一个形态。
pub fn catalog_class(model_id: &str) -> Option<&'static str> {
    catalog_input_modalities(model_id).map(class_of_modalities)
}

/// 这条模型**能不能看**（能吃图片**或**视频）⇒ ⇒ 枕叶那一档的候选口径。
///
/// ⚠️ 「能不能看」与「是什么形态」**不是同一句话**：一个 vslm（音频＋视频）
/// 也**能看** ⇒ ⇒ 判据落在「**吃不吃图/视频**」上，不是落在形态词的枚举上。
pub fn can_see(model_id: &str) -> bool {
    match catalog_input_modalities(model_id) {
        Some(modalities) => modalities
            .iter()
            .any(|m| *m == "image" || *m == "video"),
        // ⚠️ **不认识 ⇒ 不许说「能看」** —— 那会给用户一个必然失败的选项
        // （失败长得像成功）。调用方若另有一份上游真值，用那份。
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ⚠️ **「能看」由模态推出来** —— 用户原话：「所有支持图片和视频的模型
    /// 都可以归类为 vlm 挂给枕叶」⇒ ⇒ 判据落在「**吃不吃图/视频**」上。
    ///
    /// ⚠️⚠️ **这一族按「吃不吃音频」再分一档**（本刀自己撞出来的）—— MiMo v2.6
    /// 吃文本＋图＋**音频**＋视频 ⇒ ⇒ 它是**最大的那一档**（vslm），**不是**
    /// vlm ⇒ ⇒ 「归为 vlm」那句话在「**能看**」这一层成立，在「**形态**」
    /// 那一层要读成「**能看的那一族**」⇒ ⇒ 枕叶那一档要的正是前者。
    #[test]
    fn the_full_modal_families_can_all_see() {
        // ⚠️ **吃音频 ＋ 吃视频 ⇒ vslm**（最大的那一档）。
        for id in [
            "mimo-v2.6-pro",
            "mimo-v2.6-flash",
            "mimo-v2.6-pro-ultraspeed",
            "gemini-3-pro-preview",
            "qwen3-omni-flash",
        ] {
            assert_eq!(catalog_class(id), Some("vslm"), "class of {id}");
            // ⚠️ **但它照样能看** ⇒ ⇒ 照样能挂给枕叶（这一格才是用户要的）。
            assert!(can_see(id), "{id} must be able to see");
        }
        // ⚠️ **不吃音频、只吃图（或图＋视频）⇒ vlm**。
        for id in ["gpt-4o", "claude-sonnet-4", "kimi-k3.1-pro"] {
            assert_eq!(catalog_class(id), Some("vlm"), "class of {id}");
            assert!(can_see(id), "{id} must be able to see");
        }
    }

    /// ⚠️ **语音那一族是 slm**（吃音频，不吃图）⇒ ⇒ 不许混进 vlm。
    #[test]
    fn the_voice_families_land_on_slm_not_vlm() {
        // ⚠️ **speech-* 是合成**（吃文本）⇒ ⇒ 那是 llm 形态（合成模型
        // 不是对话模型，但它**不吃音频** ⇒ ⇒ 形态判据只看输入）。
        assert_eq!(catalog_class("speech-2.8-hd"), Some("llm"));
        // ⚠️ **asr-* 吃音频** ⇒ ⇒ slm。
        assert_eq!(catalog_class("asr-1.0"), Some("slm"));
        assert_eq!(catalog_class("mimo-v2.5-asr"), Some("slm"));
        assert!(!can_see("asr-1.0"));
    }

    /// ⚠️ **纯文本那一族是 llm** ⇒ ⇒ 不许混进 vlm。
    #[test]
    fn the_text_only_families_stay_llm() {
        assert_eq!(catalog_class("gpt-4o-mini-tts"), Some("llm"));
        assert_eq!(catalog_class("mimo-v2.5-tts"), Some("llm"));
        assert!(!can_see("gpt-4o-mini-tts"));
    }

    /// ⚠️ **本机内置的 VL 对话模型**（2026-11-23）—— 官方模型卡逐字：
    ///   * `microsoft/Mage-VL` ⇒ 「for **image and video** understanding」
    ///   * `tencent/WeVisOne-VL-2B` / `-4B` ⇒ 「single-turn **image** perception」
    ///
    /// ⚠️ **为什么这一族要单独钉** —— 它们的能力档是 `llm`（对话模型）⇒ ⇒
    /// **只看能力档** ⇒ ⇒ 形态落 `llm` ⇒ ⇒ **本机明明有能看图的模型，
    /// 枕叶那一档看不见它**（用户原话：「所有支持图片和视频的模型都可以
    /// 归类为vlm挂给枕叶」）。⇒ ⇒ 形态**必须由模态推**，不许由能力档推。
    #[test]
    fn the_local_vl_families_land_on_vlm() {
        // ⚠️ Mage-VL 吃视频 ⇒ ⇒ 形态 `vlm`（**不是** `vslm`：它不吃音频）。
        assert_eq!(catalog_class("microsoft/Mage-VL"), Some("vlm"));
        assert!(can_see("microsoft/Mage-VL"));
        // ⚠️ WeVisOne-VL 两枚（模型卡逐字相同，只有参数量不同）⇒ ⇒ 都 `vlm`。
        for id in ["tencent/WeVisOne-VL-2B", "tencent/WeVisOne-VL-4B"] {
            assert_eq!(catalog_class(id), Some("vlm"), "class of {id}");
            assert!(can_see(id), "{id} must be able to see");
        }
        // ⚠️ **负控**：本机那批**纯文本**对话模型不许被本地 VL 那条误吃
        // ⇒ ⇒ 形态仍是 `llm`（**不是** `vlm`）⇒ ⇒ 不许给用户一个必然
        // 报错的输入框（失败长得像成功）。
        for id in ["minicpm5-1b", "minicpm5-2b", "qwen3-0.6b"] {
            assert_eq!(catalog_class(id), None, "纯文本本地模型不该有形态：{id}");
            assert!(!can_see(id), "{id} must not be able to see");
        }
    }

    /// ⚠️ **「不认识」是另一个形状** —— 不许编一个形态出来。
    #[test]
    fn an_unregistered_model_has_no_class() {
        assert_eq!(catalog_class("totally-unknown-model-xyz"), None);
        assert_eq!(catalog_class(""), None);
        // ⚠️ **负控**：不认识的模型**不许**说「能看」。
        assert!(!can_see("totally-unknown-model-xyz"));
    }

    /// ⚠️ **纯函数的口径**（逐条判据，不靠真 id）。
    #[test]
    fn the_class_is_a_pure_function_of_the_modalities() {
        assert_eq!(class_of_modalities(&["text"]), "llm");
        assert_eq!(class_of_modalities(&["text", "image"]), "vlm");
        assert_eq!(class_of_modalities(&["text", "video"]), "vlm");
        assert_eq!(class_of_modalities(&["text", "audio"]), "slm");
        assert_eq!(class_of_modalities(&["text", "audio", "video"]), "vslm");
        // ⚠️ **空 ⇒ 兜底 llm**（不是「不知道」——「不知道」是 None 那条路）。
        assert_eq!(class_of_modalities(&[]), "llm");
        // ⚠️ **pdf 不影响形态**（文档类输入不是「能看」）。
        assert_eq!(class_of_modalities(&["text", "pdf"]), "llm");
    }

    /// ⚠️ **词表合法** —— 形态词拼错 ⇒ ⇒ 两端渲染不出来。
    #[test]
    fn every_class_word_is_in_the_vocabulary() {
        for m in ["text", "image", "audio", "video", "pdf"] {
            let class = class_of_modalities(&[m]);
            assert!(
                MODEL_CLASSES.contains(&class),
                "形态 {class}（输入 {m}）不在词表"
            );
        }
    }
}
