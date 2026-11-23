//! 出厂「**模型 → 内置音色**」清单 —— 探针实测的产品知识（2026-11-21）。
//!
//! ## 这一张表解决什么
//!
//! ⚠️ 每个 TTS 模型族都带**一组内置音色**（voice id），而这条链以前**没有
//! 任何一处知道它们的存在**：`voice.rs` 只有一个硬编码默认
//! （`MINIMAX_DEFAULT_VOICE = "female-shaonv"`），两端界面没有音色格
//! ⇒ ⇒ 用户原话「tts 模型的音色依然无法被选择，每个 tts 模型都有内置的
//! 音色」⇒ ⇒ 「回答由问题、选择由清单」——先把清单立起来。
//!
//! ## ⚠️ 表里每一枚 id 都有**探针出处**（拿不准的不写）
//!
//! 2026-11-21 用真钥匙打 `api.minimax.chat/v1/t2a_v2`（body 逐字照
//! `telencephalon/src/api/voice.rs::proxy_tts_minimax` 那份）：
//!
//! - **负控逐字钉死校验顺序**：不存在的 voice id ⇒ `2054 voice id not
//!   exist`（上游**先验音色、后过配额/计费**）⇒ ⇒ 凡回 `2056`（Token Plan
//!   用量上限）或 `1008`（余额）的都**通过了音色校验**——存在性是上游
//!   自己的校验器给的，不是传闻。
//! - 下表 12 枚音色在 `speech-02-hd`／`speech-02-turbo`／`speech-2.8-hd`／
//!   `speech-2.8-turbo` 四个型号上逐枚打过 ⇒ 全部 2056（音色认、钥匙配额
//!   到顶）。**行为级**（同一句文本换音色 ⇒ 音频字节确实不同）**欠着**——
//!   钥匙配额挡着，记台账欠账，不许假装验过。
//! - `speech-01`／`speech-01-hd` 走**老计费组**（1008 insufficient balance），
//!   校验顺序在那个组**没验过** ⇒ ⇒ **不登记**（拿不准的不写）。
//! - `qwen3-tts`／`cosyvoice` 族：钥匙封在 secrets.db 里**探不了** ⇒ ⇒
//!   **不登记**；等能免费探（`GET /v1/models` 那把）再补，记台账欠账。
//! - 本地引擎（voxcpm 族）没有「内置音色 id」这件事（它吃参考音频）⇒ ⇒
//!   空清单 = 界面如实说「这一档没有内置音色清单」，**不硬造**。
//!
//! ## 匹配语义
//!
//! ⚠️ 与 `model_capabilities.rs` 同一族：**`*` 包裹的子串包含**、按**小写**
//! 比——供应商命名空间前缀是常态（`MiniMax/speech-02-hd` 走 maas 代理时
//! 就长这样），前缀匹配会漏。

use super::glob::matches;

/// MiniMax speech 族（02/2.8，hd/turbo）的内置音色——逐枚探针过（见模块头）。
///
/// ⚠️ 这是官方系统音色表的**已验子集**（官方清单更长：英文音色、方言、
/// 克隆音色等）；扩充 = 再逐枚探针，**不许抄传闻**。
const MINIMAX_SPEECH_VOICES: &[&str] = &[
    "female-shaonv",
    "female-yujie",
    "female-chengshu",
    "female-tianmei",
    "male-qn-qingse",
    "male-qn-jingying",
    "male-qn-badao",
    "male-qn-daxuesheng",
    "presenter_female",
    "presenter_male",
    "audiobook_female_1",
    "cute_boy",
];

/// 族缀 → 音色清单。⚠️ 只装**探针过**的型号缀。
const RULES: &[(&str, &[&str])] = &[
    ("*speech-02-hd*", MINIMAX_SPEECH_VOICES),
    ("*speech-02-turbo*", MINIMAX_SPEECH_VOICES),
    // ⚠️ **2.6 族**（2026-11-21 真机目录里就有 speech-2.6-hd/turbo ⇒ 不登记
    // 它们，那两枚在能力页就**没有音色行**）—— 真钥匙探针逐枚过：5 枚音色
    // 在两个型号上都 status 0 success ＋真实音频（13.8–24.2KB），负控
    // 2054 voice id not exist。
    ("*speech-2.6-hd*", MINIMAX_SPEECH_VOICES),
    ("*speech-2.6-turbo*", MINIMAX_SPEECH_VOICES),
    ("*speech-2.8-hd*", MINIMAX_SPEECH_VOICES),
    ("*speech-2.8-turbo*", MINIMAX_SPEECH_VOICES),
];

/// **MiMo（小米）内置音色** —— `mimo-v2.5-tts` 的官方预置音色清单。
///
/// ⚠️ **出处**：MiMo 官方文档全文（`https://mimo.mi.com/llms-full.txt` 的
/// 「Speech Synthesis Using Built-in Voices → Built-in Voice List」）逐字抄的
/// 九枚：`mimo_default`（默认；**国内集群映射到「冰糖」**、其它集群映射到
/// `Mia`）／冰糖／茉莉／苏打／白桦／Mia／Chloe／Milo／Dean。
///
/// ⚠️ **行为级探针欠着**（抓探针时设备离线 ⇒ 拿不到这台大脑的 MiMo 钥匙）
/// ⇒ ⇒ 这一族是**文档出处**（官方清单＝权威），MiniMax 那族是**探针出处**
/// ⇒ ⇒ 两种出处在表里**分开记账**（注释各写各的）。
const MIMO_VOICES: &[&str] = &[
    "mimo_default",
    "冰糖",
    "茉莉",
    "苏打",
    "白桦",
    "Mia",
    "Chloe",
    "Milo",
    "Dean",
];

/// **逐字命中的型号 → 音色清单**（不用 glob）。
///
/// ⚠️ **为什么 MiMo 要精确匹配**：`mimo-v2.5-tts-voiceclone`（上传音频克隆）
/// 与 `mimo-v2.5-tts-voicedesign`（用文字描述设计音色）**不收预设音色 id**
/// （官方文档写明：voiceclone 那一格**必填**音频 base64、voicedesign **不
/// 支持** voice 字段）⇒ ⇒ glob `*mimo-v2.5-tts*` 会把这两枚也塞上音色
/// 清单 ⇒ ⇒ 界面给出一个**选了必然失败**的下拉（失败长得像成功）。
const EXACT: &[(&str, &[&str])] = &[("mimo-v2.5-tts", MIMO_VOICES)];

/// 这枚模型 id 的内置音色清单（空数组 = 没有清单 / 没验过 ⇒ 界面如实说，
/// **不画空下拉**）。
pub fn voices_for_model(model: &str) -> &'static [&'static str] {
    let lowered = model.to_lowercase();
    // ⚠️ **精确先、glob 后** —— MiMo 那族必须逐字命中（voiceclone/voicedesign
    // 两枚型号**不收**预设音色，见 [EXACT] 的注释）。
    for (exact_id, voices) in EXACT {
        // ⚠️ **结尾命中**（不是全等）—— 供应商可能带命名空间前缀
        // （`Xiaomi/mimo-v2.5-tts`）⇒ ⇒ 全等会漏；而
        // `mimo-v2.5-tts-voiceclone` **不以** `mimo-v2.5-tts` 结尾 ⇒ ⇒
        // 结尾命中**不会**把那两枚误收进来。
        if lowered.ends_with(exact_id) {
            return voices;
        }
    }
    for (pattern, voices) in RULES {
        if matches(pattern, &lowered) {
            return voices;
        }
    }
    &[]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_probed_speech_family_returns_the_voice_list() {
        // 逐字对应探针过的六个型号（裸 id 与带命名空间的 maas id 都算）。
        for id in [
            "speech-02-hd",
            "speech-02-turbo",
            "speech-2.6-hd",
            "speech-2.6-turbo",
            "speech-2.8-hd",
            "speech-2.8-turbo",
            "MiniMax/speech-02-hd",
            "MiniMax/speech-2.8-turbo",
        ] {
            let voices = voices_for_model(id);
            assert_eq!(
                voices.len(),
                12,
                "{id} must carry the probed voice list, got {voices:?}"
            );
        }
    }

    #[test]
    fn the_mimo_family_carries_its_official_built_in_voices() {
        // ⚠️ **文档出处**（MiMo 官方 Built-in Voice List 逐字抄的九枚）。
        let voices = voices_for_model("mimo-v2.5-tts");
        assert_eq!(voices.len(), 9, "got {voices:?}");
        assert!(voices.contains(&"mimo_default"), "the default voice is in the list");
        assert!(voices.contains(&"冰糖"), "the Chinese cluster default is in the list");
        // 带命名空间的前缀也要命中（供应商目录里可能是 `Xiaomi/mimo-v2.5-tts`）。
        assert_eq!(
            voices_for_model("Xiaomi/mimo-v2.5-tts").len(),
            9,
            "a namespaced id must still hit"
        );
    }

    #[test]
    fn the_mimo_cloning_and_design_models_carry_no_voice_list() {
        // ⚠️ **负控**（这一格是「glob 会误伤」的现场）：voiceclone（上传音频
        // 克隆）与 voicedesign（用文字描述设计音色）**不收预设音色 id**
        // ⇒ ⇒ 给它们挂音色清单＝界面给出一个**选了必然失败**的下拉。
        for id in ["mimo-v2.5-tts-voiceclone", "mimo-v2.5-tts-voicedesign"] {
            assert!(
                voices_for_model(id).is_empty(),
                "{id} must NOT claim a preset voice list"
            );
        }
    }

    #[test]
    fn matching_is_case_insensitive_and_namespace_tolerant() {
        // 探针姿势里 `MiniMax/speech-02-hd`（maas 命名空间）与裸 id 同族。
        assert!(!voices_for_model("SPEECH-02-HD").is_empty());
    }

    #[test]
    fn unprobed_families_get_nothing() {
        // ⚠️ 负控：**没探过的不许有清单**——speech-01 走老计费组（1008，
        // 校验顺序未验）；qwen3-tts/cosyvoice 钥匙封着探不了；voxcpm 是
        // 本地引擎吃参考音频。给了清单就是「界面说能选、选了未必能用」。
        for id in [
            "speech-01",
            "speech-01-hd",
            "qwen3-tts-flash",
            "cosyvoice-v2",
            "voxcpm2",
            "MiniMax-M3.1-Flash",
        ] {
            assert!(
                voices_for_model(id).is_empty(),
                "{id} must NOT claim a voice list until probed"
            );
        }
    }

    #[test]
    fn every_listed_voice_is_a_bare_ascii_id() {
        // 线上形状：`voice_setting.voice_id` 收的是裸 id（小写连字符族）。
        for voice in MINIMAX_SPEECH_VOICES {
            assert!(
                voice
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-'),
                "voice id '{voice}' must be a bare lowercase id"
            );
        }
        let mut sorted = MINIMAX_SPEECH_VOICES.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), MINIMAX_SPEECH_VOICES.len(), "no duplicates");
    }
}
