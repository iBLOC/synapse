//! **出厂「模型 → 能力」清单** —— 兜底用的产品知识（随版本走）。
//!
//! ## 为什么要有这个文件
//!
//! ⚠️ 云端供应商的 `GET /v1/models`（OpenAI 兼容面）**只回 `id`**，不回
//! 能力标注 ⇒ 拉回来的模型能力全空 ⇒ 分档默认卡按词分桶时它们哪儿都进不去
//! ⇒ ⇒ 「获取了模型却没法按类选默认」。
//!
//! 端脑仓侧的判据链是**五档**（见 `telencephalon/src/api/providers.rs` 的
//! `effective_capability`）：
//! ```text
//! 用户覆盖 → 上游标注(非空) → 【本清单】 → 族缀推断 → llm
//! ```
//!
//! ## 与 `catalog::infer_capability` 的分工（important）
//!
//! 两者**不是替代关系，是补充关系**：
//! - `infer_capability`（`catalog.rs`）判的是**族缀**（`rerank` / `embedding` /
//!   `whisper` / `tts` / `dall-e` / `flux` …）—— 它覆盖「名字自己说清了模态」
//!   的那一族；
//! - **本清单补它覆盖不到的两类**：
//!   ① **语音交互族**（`*-audio-*` / `*-realtime-*` / `paraformer` /
//!      `sensevoice` / `cosyvoice` / `fish-speech`）—— 族缀表里没有这些词；
//!   ② **主流对话族**（`qwen*` / `deepseek*` / `glm-*` / `kimi*` …）——
//!      标出来是为了让「来源」显示成 `catalog`（**清单认得**）而不是
//!      `inferred`（**我们猜的**），用户据此判断哪条需要自己核对。
//!
//! ⇒ ⇒ **清单优先于推断**，所以清单里的每一条都必须**比推断更确定**；
//! 拿不准的**不要写进来**（留给推断或 `llm` 兜底，而不是写一条错的）。
//! 典型例子：`whisper-*` / `bge-*` / `dall-e-*` 归推断管，本表**不重复登记**。
//!
//! ## ⚠️ 词表边界
//!
//! 大脑 `Capability` **10 档**（2026-11-16 给大脑立了第 10 档）：`llm` / `asr` /
//! `tts` / `vad` / `rerank` / `embedding` / `vision` / `forecast` /
//! `image_gen` / **`video_gen`**。仍然**没有 `ocr`** ⇒ ⇒ 识别族（`ppocr`）
//! **不登记**（留给推断/兜底，欠一条 ocr 词）。
//!
//! ⚠️ **视频族此前被折进 `image_gen`**（大脑那时只有 9 档）⇒ ⇒ 2026-11-16
//! 大脑立了第 10 档 ⇒ ⇒ 本表把视频族**改回** `video_gen` ⇒ ⇒ 视频模型
//! **不再**混进出图桶（大脑读面 `normalize_word` 同步改）。
//!
//! ## 匹配语义（⚠️ 为什么是「包含」而不是「前缀」）
//!
//! 模型 id 带命名空间前缀是**常态**（`vanchin/deepseek-v4.1-flash-1017`、
//! `kimi/kimi-k3.1-pro-highspeed`、`cmaas-glm-5.3`、`antdigital/Ling-…`）
//! ⇒ ⇒ 前缀匹配会漏掉一大半真实 id ⇒ ⇒ 本表**一律用 `*` 包裹**（子串出现
//! 即命中）。
//!
//! 代价与取舍：`*gpt-*` 也会命中 `my-gpt-4` 这类中转站别名 —— **那正是
//! 想要的行为**（它确实是 GPT 的转发）；反之一条**真正**的 `influx-node`
//! 会被 `*flux*` 误标 `image_gen`，但那种 id 不出现在对话上游的模型清单上
//! ⇒ 可接受。
//!
//! ⚠️ **规则按 `pattern` 长度降序求值**（最具体的先试）—— 否则
//! `*minimax*`（→ llm）会吃掉 `*minimax-h3*`（→ image_gen）。
//! 排序在运行时做（`sorted_rules`），声明顺序可以随时插；测试钉的是
//! **语义**（具体者先命中）与**词表合法**，不钉声明顺序。

use super::glob::matches;

/// 一条「模型 id 模式 → 能力词」规则。
#[derive(Clone, Copy)]
pub struct ModelCapabilityRule {
    /// 小写模式（`*` = 任意串）。
    pub pattern: &'static str,
    /// 大脑词表里的能力词（`Capability::ALL` 同一族拼法）。
    pub capability: &'static str,
    /// ⚠️ **精确 id**（2026-11-16）—— `pattern` **逐字**等于模型 id 时才算命中
    /// ⇒ ⇒ 用来把「同族不同物」分开：`MiniMax-H3`（**视频**）与
    /// `MiniMax-H3-Image`（**出图**）只差一个后缀 ⇒ ⇒ contains 口径分不开
    /// ⇒ ⇒ 精确规则**优先于** contains 规则（见 `sorted_rules`）。
    pub exact: bool,
}

const fn rule(pattern: &'static str, capability: &'static str) -> ModelCapabilityRule {
    ModelCapabilityRule {
        pattern,
        capability,
        exact: false,
    }
}

/// **精确 id 规则** —— `pattern` 逐字等于模型 id 才命中。
const fn exact_rule(pattern: &'static str, capability: &'static str) -> ModelCapabilityRule {
    ModelCapabilityRule {
        pattern,
        capability,
        exact: true,
    }
}

/// 声明顺序**不重要**（运行时按长度降序）；分三段读：图像 → 语音 → 对话。
pub static RULES: &[ModelCapabilityRule] = &[
    // ── 图像 / 视频生成（最容易被对话族误吃）─────────────────────────
    rule("*stable-diffusion*", "image_gen"),
    rule("*minimax-h3*", "image_gen"),
    rule("*h3-image*", "image_gen"),
    rule("*seedream*", "image_gen"),
    rule("*cogview*", "image_gen"),
    rule("*seedance*", "video_gen"), // 视频族（2026-11-16 起大脑有第 10 档 video_gen）
    rule("*imagen*", "image_gen"),
    rule("*dall-e*", "image_gen"),
    rule("*kolors*", "image_gen"),
    rule("*kling*", "video_gen"),
    // ⚠️ **MiniMax 视频族**（`MiniMax-Hailuo-*`）—— 大脑有 video 档（2026-11-16）
    // ⇒ ⇒ 与 seedance/kling 同归 video_gen（2026-11-16 起大脑有第 10 档）。
    //
    // ⚠️ **模式必须比 `*minimax*`（9 字）长** —— 规则按**长度降序**求值
    // ⇒ ⇒ `*hailuo*`（8 字）会被 `*minimax*` 先吃掉 ⇒ ⇒ 落 llm ✗
    // ⇒ ⇒ 这里用两段式（`minimax-hailuo` / `minimax/hailuo`）。
    rule("*minimax-hailuo*", "video_gen"),
    rule("*minimax/hailuo*", "video_gen"),
    // 裸 `MiniMax-H3` 是**视频**模型（2026-11-16）—— 它与出图模型
    // `MiniMax-H3-Image` **只差一个后缀** ⇒ ⇒ contains 口径
    // （`*minimax-h3*`）分不开 ⇒ ⇒ 这里用**精确 id**规则（优先于 contains）
    // ⇒ ⇒ `minimax-h3` 落 `video_gen`、`minimax-h3-image` 仍落
    // `image_gen`。
    exact_rule("minimax-h3", "video_gen"),
    exact_rule("minimax/h3", "video_gen"),
    rule("*flux*", "image_gen"),
    // ── 语音（推断覆盖不到的一族）────────────────────────────────────
    // ⚠️ **对话族前缀不许吃掉语音 id**（2026-11-15 真机读数）：`*qwen*`
    // （llm）吃掉了 `qwen3-tts-flash` / `qwen3-asr-flash-realtime`，
    // `*minimax*`（llm）吃掉了 `MiniMax/speech-2.8-hd` —— 与文件头的
    // `*minimax-h3*` 同一陷阱。⇒ 虚线族缀 `*-tts*` / `*-asr*`（与 `*qwen*`
    // 同长，字母序 `-` 在前 ⇒ 排序后先中；前导 `-` 不吃 `ttsx` 这类）；
    // MiniMax speech 系用更具体的两段式。
    rule("*minimax/speech*", "tts"),
    rule("*minimax-speech*", "tts"),
    // ⚠️ **MiniMax 的真 id 是裸名**（2026-11-15）：`speech-2.8-hd` /
    // `speech-02-turbo` / `speech-01-hd` / `asr-1.0` ⇒ ⇒ 名字里**没有**
    // `minimax` 前缀 ⇒ ⇒ 上面两条命不中 ⇒ ⇒ 清单层落空（而族缀推断同样
    // 认不出 `speech-`）⇒ ⇒ 分档卡的 tts/asr 档看不见它们。
    rule("*speech-*", "tts"),
    rule("asr-*", "asr"),
    // ⚠️ **命名空间形态**（`MiniMax/asr-1.0`）—— 裸前缀 `asr-*` 只认
    // 「开头就是 asr-」⇒ ⇒ 带命名空间就落空 ⇒ ⇒ 而 `*minimax*`（9 字）
    // 又会先把它吃成 llm ⇒ ⇒ 必须另立一条**更长**的模式。
    rule("*minimax/asr*", "asr"),
    rule("*-tts*", "tts"),
    rule("*-asr*", "asr"),
    // ⚠️ **小米 MiMo 的真 id 带 `v`**（2026-11-15）：`mimo-v2.5-tts` /
    // `mimo-v2.5-asr` ⇒ ⇒ 钉住它们的模式必须**比对话族的 `*mimo*` 长**
    // （15 字 vs 6 字）⇒ ⇒ 否则会被对话族先吃掉落 llm。
    rule("*mimo-v2.5-tts*", "tts"),
    rule("*mimo-v2.5-asr*", "asr"),
    rule("*audio-realtime*", "asr"),
    rule("*-realtime-*", "asr"),
    rule("*paraformer*", "asr"),
    rule("*sensevoice*", "asr"),
    rule("*cosyvoice*", "tts"),
    rule("*fish-speech*", "tts"),
    rule("*-audio-*", "asr"),
    rule("*audio*", "asr"),
    // ── 向量 / 重排（比对话族更具体，必须在前）────────────────────────
    rule("*text-embedding*", "embedding"),
    rule("*mistral-embed*", "embedding"),
    rule("*embedding-*", "embedding"),
    // ── 对话族（明确认得的主流名字 ⇒ 来源显示「清单」而非「推断」）─────
    rule("*command-r*", "llm"),
    rule("*sensechat*", "llm"),
    rule("*chatglm*", "llm"),
    rule("*deepseek*", "llm"),
    rule("*moonshot*", "llm"),
    rule("*baichuan*", "llm"),
    rule("*internlm*", "llm"),
    rule("*mixtral*", "llm"),
    rule("*mistral*", "llm"),
    rule("*hunyuan*", "llm"),
    rule("*minimax*", "llm"),
    // ⚠️ **小米 MiMo 的对话族**（2026-11-15）：`mimo-v2.6-pro` /
    // `mimo-v2.6-flash` / `mimo-v2.6-pro-ultraspeed` ⇒ ⇒ 清单层认它们
    // ⇒ ⇒ 分档卡显示「来源＝清单」而不是兜底推断。
    rule("*mimo*", "llm"),
    rule("*doubao*", "llm"),
    rule("*gemini*", "llm"),
    rule("*claude*", "llm"),
    rule("*ernie*", "llm"),
    rule("*spark*", "llm"),
    rule("*llama*", "llm"),
    rule("*gemma*", "llm"),
    rule("*jamba*", "llm"),
    rule("*nova-*", "llm"),
    rule("*phi-*", "llm"),
    rule("*qwen*", "llm"),
    rule("*glm-*", "llm"),
    rule("*kimi*", "llm"),
    rule("*gpt-*", "llm"),
    rule("*grok*", "llm"),
    rule("*sonar*", "llm"),
    rule("*olmo*", "llm"),
    rule("*abab*", "llm"),
    rule("*step-*", "llm"),
    rule("*yi-*", "llm"),
    // 短名族：保留严格前缀（`o1*` 若写成 `*o1*` 会误吃 `proto1`）。
    rule("o1*", "llm"),
    rule("o3*", "llm"),
    rule("o4*", "llm"),
];

fn sorted_rules() -> &'static [ModelCapabilityRule] {
    use std::sync::OnceLock;
    static SORTED: OnceLock<Vec<ModelCapabilityRule>> = OnceLock::new();
    SORTED.get_or_init(|| {
        let mut v = RULES.to_vec();
        // ⚠️ **精确 id 优先**（2026-11-16）⇒ ⇒ 再长度降序；同长度按字母序
        // （确定性）。⇒ ⇒ 精确规则永远先于 contains 规则 ⇒ ⇒
        // `minimax-h3`（视频）不会被 `*minimax-h3*`（出图）吃掉。
        v.sort_by(|a, b| {
            b.exact
                .cmp(&a.exact)
                .then_with(|| b.pattern.len().cmp(&a.pattern.len()))
                .then_with(|| a.pattern.cmp(b.pattern))
        });
        v
    })
}

/// ⚠️ 匹配器搬到 `glob` 模块了（**两张出厂表共用**）—— 见
/// `providers/glob.rs`。

/// 查出厂清单（大小写不敏感）。
///
/// `None` ⇒ 清单不认识这条模型（**不是**「没有能力」）⇒ 调用方继续走
/// 族缀推断，最后才落到 `llm`。
pub fn catalog_capability(model_id: &str) -> Option<&'static str> {
    let id = model_id.trim().to_ascii_lowercase();
    if id.is_empty() {
        return None;
    }
    sorted_rules()
        .iter()
        .find(|r| {
            // ⚠️ **精确 id 规则** ⇒ 逐字相等才算命中（`glob::matches` 对
            // 无通配符的模式本来就是精确匹配 ⇒ ⇒ 这里显式分一句更清楚）。
            if r.exact {
                r.pattern == id
            } else {
                matches(r.pattern, &id)
            }
        })
        .map(|r| r.capability)
}

/// 两层合并：**出厂清单 → 族缀推断**（大脑那条链的前两档）。
///
/// ⚠️ 大脑的判据链是「用户覆盖 → 上游标注 → **出厂清单** → **族缀推断**
/// → 兜底 `llm`」（`telencephalon/src/api/providers.rs` 的
/// `effective_capabilities_for`）⇒ ⇒ 本函数把中间那两档**收在一处**
/// ⇒ ⇒ 两张表再也不会各说各话（2026-11-15 之前它们对 `asr-1.0` 就各说
/// 各话：清单层落空、推断层说 asr）。
///
/// ⚠️ 兜底 `llm` **留在大脑**（2026-11-16：词表归一 `video_gen` → `image_gen` 这一格**已撤** —— 大脑立了第 10 档 `video_gen` ⇒ ⇒ 视频族原样上去，不再被折成出图）
/// ⇒ ⇒ 那是大脑那条链的事，不是「认出这条是什么模型」的事。
pub fn effective_capability(model_id: &str) -> Option<&'static str> {
    catalog_capability(model_id).or_else(|| crate::providers::catalog::infer_capability(model_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ⚠️ **语义不变量**：更具体的模式先命中（不是声明顺序）。
    #[test]
    fn the_more_specific_pattern_wins() {
        // minimax 是对话族，但 H3 是出图模型。
        assert_eq!(catalog_capability("MiniMax-H3-Image"), Some("image_gen"));
        assert_eq!(catalog_capability("MiniMax/MiniMax-M3.1-Flash"), Some("llm"));
        // mistral 是对话族，但 mistral-embed 是向量模型（真机同类陷阱）。
        assert_eq!(catalog_capability("mistral-embed"), Some("embedding"));
        assert_eq!(catalog_capability("mistral-large-latest"), Some("llm"));
        // qwen 是对话族，但 qwen-audio 是语音模型。
        assert_eq!(
            catalog_capability("qwen-audio-3.1-realtime-flash"),
            Some("asr")
        );
        assert_eq!(catalog_capability("qwen3.8-max"), Some("llm"));
    }

    /// ⚠️ **对话族前缀不许吃掉语音 id**（2026-11-15 真机读数：
    /// `qwen3-tts-flash`/`qwen3-asr-flash-realtime`/`MiniMax/speech-2.8-hd`
    /// 全被标成 llm —— 与本文件头 `*minimax-h3*` 同一陷阱的 TTS/ASR 面）。
    #[test]
    fn voice_ids_beat_the_chat_family_prefixes() {
        assert_eq!(catalog_capability("qwen3-tts-flash"), Some("tts"));
        assert_eq!(catalog_capability("qwen3-tts-flash-realtime"), Some("tts"));
        assert_eq!(catalog_capability("qwen3-asr-flash-realtime"), Some("asr"));
        assert_eq!(catalog_capability("MiniMax/speech-2.8-hd"), Some("tts"));
        assert_eq!(catalog_capability("minimax-speech-02-turbo"), Some("tts"));
        // 负控：对话族照旧 llm、出图照旧 image_gen。
        assert_eq!(catalog_capability("qwen3.8-max"), Some("llm"));
        assert_eq!(catalog_capability("MiniMax-M2.5"), Some("llm"));
        assert_eq!(catalog_capability("MiniMax-H3-Image"), Some("image_gen"));
    }

    /// 这一族是 `infer_capability` **完全覆盖不到**的（真机踩到的那条）。
    #[test]
    fn audio_and_realtime_land_on_asr() {
        assert_eq!(catalog_capability("gpt-4o-audio-preview"), Some("asr"));
        assert_eq!(catalog_capability("gpt-4o-realtime-preview"), Some("asr"));
        assert_eq!(catalog_capability("paraformer-v2"), Some("asr"));
        assert_eq!(catalog_capability("cosyvoice-v2"), Some("tts"));
    }

    /// ⚠️ **MiniMax 的真 id 是裸名**（2026-11-15）—— 清单层必须认得，
    /// 否则分档卡的 tts/asr 档永远看不见它们。
    #[test]
    fn minimax_bare_voice_ids_are_recognized() {
        assert_eq!(catalog_capability("speech-2.8-hd"), Some("tts"));
        assert_eq!(catalog_capability("speech-2.8-turbo"), Some("tts"));
        assert_eq!(catalog_capability("speech-02-turbo"), Some("tts"));
        assert_eq!(catalog_capability("speech-01-hd"), Some("tts"));
        assert_eq!(catalog_capability("asr-1.0"), Some("asr"));
        // 负控：对话族不许被 speech-/asr- 误吃。
        assert_eq!(catalog_capability("MiniMax-M3.1-Flash"), Some("llm"));
        assert_eq!(catalog_capability("MiniMax-M3"), Some("llm"));
    }

    /// ⚠️ **MiniMax 视频族现在有自己的档了**（2026-11-16）—— 大脑词表加了
    /// 第 10 档 `video_gen` ⇒ ⇒ 视频族**不再折进** `image_gen`。
    ///
    /// ⚠️ 为什么要拆：视频端点是**任务式三步**（创建 → 轮询 → 取文件），
    /// 与出图的「一次 POST 拿一张图」完全不是一回事 ⇒ ⇒ 混在一档里，
    /// 界面分不出来，存进去也跑不起来。
    #[test]
    fn minimax_video_family_lands_on_video_gen() {
        assert_eq!(catalog_capability("MiniMax-Hailuo-2.3"), Some("video_gen"));
        assert_eq!(catalog_capability("MiniMax-Hailuo-02"), Some("video_gen"));
        // 命名空间形态。
        assert_eq!(catalog_capability("MiniMax/Hailuo-2.3"), Some("video_gen"));
        // 负控：H3-Image 仍是出图。
        assert_eq!(catalog_capability("MiniMax-H3-Image"), Some("image_gen"));
    }

    /// ⚠️ **两层口径必须一致**（2026-11-15）：大脑的判据链是
    /// 「出厂清单 → 族缀推断 → 兜底 llm」⇒ ⇒ **这条链的最终答案**才是
    /// 用户在分档卡里看到的档 ⇒ ⇒ 钉这条链，别只钉某一层。
    ///
    /// ⚠️ 夹具一律用**真目录里真实存在的 id**（出厂清单的判据必须用真 id
    /// 当夹具 —— 写不存在的 id，判据会绿成假象）。
    #[test]
    fn the_effective_capability_chain_agrees_with_the_expectations() {
        let cases: &[(&str, &str)] = &[
            // MiniMax 全族（裸 id）。
            ("MiniMax-M3.1-Flash", "llm"),
            ("MiniMax-M3", "llm"),
            ("speech-2.8-hd", "tts"),
            ("speech-02-turbo", "tts"),
            ("asr-1.0", "asr"),
            ("MiniMax/asr-1.0", "asr"),
            ("image-01", "image_gen"),
            ("MiniMax-H3-Image", "image_gen"),
            ("MiniMax-H3", "video_gen"),
            ("MiniMax-Hailuo-2.3", "video_gen"),
            // 兄弟供应商的同类 id（不许被 minimax 的规则误吃）。
            ("qwen3-tts-flash", "tts"),
            ("qwen3-asr-flash-realtime", "asr"),
            ("mimo-v2.5-tts", "tts"),
            ("mimo-v2.5-asr", "asr"),
            ("mimo-v2.6-pro", "llm"),
            ("mimo-v2.6-flash", "llm"),
            ("mimo-v2.6-pro-ultraspeed", "llm"),
            ("mimo-v2.5-tts-voiceclone", "tts"),
            ("mimo-v2.5-tts-voicedesign", "tts"),
        ];
        for (id, expected) in cases {
            let effective = effective_capability(id).unwrap_or("llm");
            assert_eq!(effective, *expected, "effective capability of {id}");
        }
    }

    /// ⚠️ **小米 MiMo 的官方真 id 全表**（2026-11-15）—— 官方
    /// `GET /v1/models` 示例与限速页逐字：`mimo-v2.6-pro` /
    /// `mimo-v2.6-flash` / `mimo-v2.6-pro-ultraspeed`（对话）、
    /// `mimo-v2.5-asr`（识别）、`mimo-v2.5-tts` /
    /// `mimo-v2.5-tts-voiceclone` / `mimo-v2.5-tts-voicedesign`（合成）。
    ///
    /// ⚠️ **清单层（`catalog_capability`）也得认** —— 大脑那条链是
    /// 「清单 → 推断 → 兜底 llm」⇒ ⇒ 清单层落空 ⇒ ⇒ 界面显示的「来源」
    /// 变成兜底推断 ⇒ ⇒ 用户看到的是「能力由系统猜的」而不是「官方目录
    /// 就这么标的」。
    #[test]
    fn the_official_mimo_model_ids_land_on_the_right_tier() {
        let cases: &[(&str, &str)] = &[
            ("mimo-v2.6-pro", "llm"),
            ("mimo-v2.6-flash", "llm"),
            ("mimo-v2.6-pro-ultraspeed", "llm"),
            ("mimo-v2.5-asr", "asr"),
            ("mimo-v2.5-tts", "tts"),
            ("mimo-v2.5-tts-voiceclone", "tts"),
            ("mimo-v2.5-tts-voicedesign", "tts"),
        ];
        for (id, expected) in cases {
            assert_eq!(catalog_capability(id), Some(*expected), "catalog tier of {id}");
            assert_eq!(effective_capability(id), Some(*expected), "effective tier of {id}");
        }
        // ⚠️ **已下线的 `mimo-v2.5-pro`** 仍归对话档（兜底也是 llm）⇒ ⇒
        // 不会因为「下线」而混进语音档。
        assert_eq!(effective_capability("mimo-v2.5-pro").unwrap_or("llm"), "llm");
    }

    /// ⚠️ **命名空间前缀是常态** —— 这条测试就是真机那 182 条的形状。
    #[test]
    fn namespaced_ids_are_recognized() {
        assert_eq!(
            catalog_capability("vanchin/deepseek-v4.1-flash-1017"),
            Some("llm")
        );
        assert_eq!(
            catalog_capability("kimi/kimi-k3.1-pro-highspeed"),
            Some("llm")
        );
        assert_eq!(catalog_capability("cmaas-glm-5.3"), Some("llm"));
        assert_eq!(catalog_capability("antdigital/Ling-3.1-flash"), None);
    }

    #[test]
    fn mainstream_chat_families_are_recognized() {
        for id in [
            "gpt-4o",
            "claude-sonnet-4",
            "gemini-2.5-pro",
            "kimi-k3.1-pro",
            "doubao-pro-32k",
        ] {
            assert_eq!(catalog_capability(id), Some("llm"), "{id}");
        }
    }

    #[test]
    fn unknown_models_stay_silent() {
        assert_eq!(catalog_capability("totally-unknown-model-xyz"), None);
        assert_eq!(catalog_capability(""), None);
        // 短名族保留严格前缀：`o1*` 不许中间命中。
        assert_eq!(catalog_capability("proto1"), None);
    }

    #[test]
    fn matching_is_case_insensitive() {
        assert_eq!(catalog_capability("GPT-4O"), Some("llm"));
        // whisper 归推断管，本表不重复登记。
        assert_eq!(catalog_capability("Whisper-Large-V3"), None);
    }

    #[test]
    fn every_word_is_in_the_brain_vocabulary() {
        // ⚠️ 10 档词表（大脑 `Capability`，2026-11-16 加了 `video_gen`）。写错一个词 ⇒ 大脑校验会拒，
        // 而清单是静态的 ⇒ 只在运行期才炸 ⇒ 这里先钉住。
        const VOCAB: &[&str] = &[
            "llm",
            "asr",
            "tts",
            "vad",
            "rerank",
            "embedding",
            "vision",
            "forecast",
            "image_gen",
            "video_gen",
        ];
        for r in RULES {
            assert!(
                VOCAB.contains(&r.capability),
                "清单里的词 {:?} 不在端脑词表（{}）",
                r.capability,
                r.pattern
            );
        }
    }

    /// ⚠️ **视频族独立成档**（2026-11-16）—— 大脑立了第 10 档 `video_gen`
    /// ⇒ ⇒ 视频模型**不再**混进出图桶。
    #[test]
    fn the_video_family_lands_on_video_gen_not_image_gen() {
        assert_eq!(catalog_capability("MiniMax-Hailuo-2.3"), Some("video_gen"));
        assert_eq!(catalog_capability("MiniMax-Hailuo-02"), Some("video_gen"));
        assert_eq!(catalog_capability("seedance-1.0-pro"), Some("video_gen"));
        assert_eq!(catalog_capability("kling-v1"), Some("video_gen"));
    }

    /// ⚠️ **裸 `MiniMax-H3` 是视频、`MiniMax-H3-Image` 是出图** —— 两者
    /// 只差一个后缀 ⇒ ⇒ contains 口径分不开 ⇒ ⇒ 必须靠**精确 id**规则。
    #[test]
    fn the_bare_h3_is_video_and_the_image_sibling_stays_image() {
        assert_eq!(catalog_capability("MiniMax-H3"), Some("video_gen"));
        assert_eq!(catalog_capability("MiniMax/H3"), Some("video_gen"));
        // 负控：出图那三兄弟不许被视频规则吃掉。
        assert_eq!(catalog_capability("MiniMax-H3-Image"), Some("image_gen"));
        assert_eq!(
            catalog_capability("MiniMax-H3-Image-Highspeed"),
            Some("image_gen")
        );
        assert_eq!(
            catalog_capability("MiniMax-H3-Image-Context-IR"),
            Some("image_gen")
        );
    }
}
