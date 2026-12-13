//! **出厂「模型 → 输入模态」清单** —— **模型卡真相**那一轴（随版本走的
//! 产品知识：官方文档说这条**模型**吃什么）。
//!
//! ## 为什么住在这个小 crate（2026-12-12）
//!
//! ⚠️ **这张表要三个仓读**：synapse（出厂清单）、neuron（`/v1/models` 目录面）、
//! 端脑（读面）⇒ ⇒ 而 **neuron 依赖不了 synapse 主 crate**（拉进来就是整个
//! 运行时）⇒ ⇒ 以前这张表住在 **synapse 主 crate** ⇒ ⇒ **neuron 那一侧
//! 够不着** ⇒ ⇒ 「模型卡真相」对**本地模型**永远是空的 ⇒ ⇒ 本地那条向量化
//! 模型官方卡明明写着四个模态，界面上却只显示文本。
//! ⇒ ⇒ 所以：**规则表下沉到这个小 crate** ⇒ ⇒ 三个仓引**同一份** ⇒ ⇒
//! 「模型卡真相」**只有一处实现**（这一族的老规矩不许破）。
//!
//! ## 两个轴不许混（这一族的老规矩）
//!
//! - **模型卡真相**（本表）：官方文档说这条**模型**吃什么；
//! - **部署真相**（neuron 的能力目录）：这条**实现**真的吃什么。
//!
//! ⇒ ⇒ neuron 仓的 `embeddinggemma-2` 官方卡逐字写着四模态，但本仓只
//! vendored 了**文本塔**（`EmbeddingInput` 只有 `String`／`Batch<String>`）⇒ ⇒
//! 它的**部署真相是 text** ⇒ ⇒ 两轴各自有读者，**不许拿模型卡那一份去描述
//! 本机这一条**（过度承诺 ＝ 失败长得像成功）。
//!
//! ## 取证纪律（⚠️ 只写文档里真有的）
//!
//! 每条规则都带**官方文档地址** ⇒ ⇒ 界面能说「这是按哪份文档预设的」
//! ⇒ ⇒ 也能被人**逐条复核**。
//!
//! ⚠️ **取不到官方文档逐字的 ⇒ 不登记**（宁可没有，不编）：
//! `jinaai/jina-reranker-base-v2` 的 raw README 本机取回 **401** ⇒ ⇒ 不登记
//! ⇒ ⇒ 它落「不知道」（空）⇒ ⇒ 不许替它编一份模态。
//!
//! ## 匹配语义
//!
//! 与能力档那张表**同一种语义**（见 `glob::glob_matches`）：模式用 `*` 包裹
//! ⇒ ⇒ **子串出现即命中**（模型 id 带命名空间前缀是常态）。
//!
//! ⚠️ **规则按 `pattern` 长度降序求值**（最具体的先试）—— 否则
//! `*gpt-4o*`（→ text/image）会吃掉 `*gpt-4o-transcribe*`（→ audio）。

use crate::glob::glob_matches as matches;
pub use crate::INPUT_MODALITIES;
/// 一条「模型 id 模式 → 输入模态」规则。
#[derive(Clone, Copy)]
pub struct InputModalityRule {
    /// 小写模式（`*` = 任意串）。
    pub pattern: &'static str,
    /// 词表里的模态词（`INPUT_MODALITIES` 的子集）。
    pub modalities: &'static [&'static str],
    /// **官方文档地址** —— 每条规则都必须带（可逐条复核）。
    pub doc: &'static str,
}

const fn rule(
    pattern: &'static str,
    modalities: &'static [&'static str],
    doc: &'static str,
) -> InputModalityRule {
    InputModalityRule {
        pattern,
        modalities,
        doc,
    }
}

// ── 官方文档地址（逐条规则引用同一家的同一页）──────────────────────────
const DOC_OPENAI_GPT4O: &str = "https://developers.openai.com/api/docs/models/gpt-4o";
const DOC_OPENAI_STT: &str = "https://platform.openai.com/docs/guides/speech-to-text";
const DOC_OPENAI_TTS: &str = "https://platform.openai.com/docs/guides/text-to-speech";
const DOC_ANTHROPIC_VISION: &str = "https://platform.claude.com/docs/en/build-with-claude/vision.md";
const DOC_GEMINI: &str = "https://ai.google.dev/gemini-api/docs/models/gemini";
const DOC_GEMINI_IMAGE: &str = "https://ai.google.dev/gemini-api/docs/models/gemini-3-pro-image";
const DOC_GEMINI_3_PRO: &str = "https://ai.google.dev/gemini-api/docs/models/gemini-3-pro-preview";
const DOC_GEMINI_3_FLASH: &str = "https://ai.google.dev/gemini-api/docs/models/gemini-3-flash-preview";
const DOC_GEMINI_25_PRO: &str = "https://ai.google.dev/gemini-api/docs/models/gemini-2.5-pro";
const DOC_GEMINI_20_FLASH: &str = "https://ai.google.dev/gemini-api/docs/models/gemini-2.0-flash";
const DOC_GEMINI_OMNI: &str = "https://ai.google.dev/gemini-api/docs/models/gemini-omni-flash";
const DOC_GEMINI_25_FLASH: &str = "https://ai.google.dev/gemini-api/docs/models/gemini-2.5-flash";
const DOC_GEMINI_25_FLASH_LITE: &str = "https://ai.google.dev/gemini-api/docs/models/gemini-2.5-flash-lite";
const DOC_XAI: &str = "https://docs.x.ai/docs/models";
const DOC_QWEN_OMNI: &str = "https://help.aliyun.com/zh/model-studio/qwen-omni";
const DOC_QWEN_VISION: &str = "https://help.aliyun.com/zh/model-studio/vision";
const DOC_KIMI_VISION: &str = "https://platform.moonshot.cn/docs/guide/use-kimi-vision-model.md";
const DOC_MINIMAX_TEXT: &str = "https://platform.minimaxi.com/docs/guides/text-generation.md";
const DOC_MINIMAX_IMAGE: &str = "https://platform.minimaxi.com/docs/guides/image-generation.md";
const DOC_MINIMAX_TTS: &str = "https://platform.minimaxi.com/docs/guides/speech-t2a-websocket.md";
const DOC_MINIMAX_ASR: &str = "https://platform.minimaxi.com/docs/guides/speech-to-text.md";
const DOC_MISTRAL: &str = "https://docs.mistral.ai/getting-started/models/models_overview/";
/// ⚠️ **小米 MiMo 的模型总表**（官方「Models」页）—— 那页逐字写着
/// `mimo-v2.6-pro` / `mimo-v2.6-flash` / `mimo-v2.6-pro-ultraspeed`
/// 的能力是 **"Full-modal Understanding"**（全模态理解）⇒ ⇒ 那三枚**吃**
/// 文本 / 图片 / 音频 / 视频。
const DOC_MIMO_MODELS: &str = "https://mimo.mi.com/static/docs/quick-start/summary/model.md";
/// ⚠️ **Microsoft Mage-VL 的官方模型卡**（HuggingFace）—— 那张卡逐字写着
/// `pipeline_tag: image-text-to-text`、tags 含 `video-understanding`，正文逐字
/// 「for **image and video** understanding」⇒ ⇒ 文本 + 图片 + 视频。
const DOC_MAGE_VL: &str = "https://huggingface.co/microsoft/Mage-VL";
/// ⚠️ **Tencent WeVisOne-VL 的官方模型卡**（HuggingFace）—— 那张卡逐字写着
/// `pipeline_tag: image-text-to-text`，正文逐字「currently targets single-turn
/// image perception (video grids are rejected by the pixel decoder)」⇒ ⇒
/// 文本 + 图片（**不吃视频**）。
const DOC_WEVISONONE_VL: &str = "https://huggingface.co/tencent/WeVisOne-VL-2B";

/// 声明顺序**不重要**（运行时按长度降序）；分八段读：OpenAI → Anthropic →
/// Google → xAI → 阿里百炼 → Kimi → MiniMax → Mistral。
/// ⚠️ **Google EmbeddingGemma 2 的官方模型卡**（HuggingFace raw README）——
/// 那张卡逐字写着「maps text (incl. code), images, video, and audio inputs—and
/// combinations thereof—into a single, unified 768-dimensional vector space」、
/// 「**Native multimodality:** Unifies 4 modalities (text, images, video, and audio)」、
/// 表格逐字「Text, Images, Video, Audio」⇒ ⇒ **四个模态**。
const DOC_EMBEDDINGGEMMA: &str = "https://huggingface.co/google/embeddinggemma-2";
/// ⚠️ **Jina Embeddings v4 的官方模型卡**（HuggingFace raw README）—— 逐字
/// 「**Unified embeddings** for text, images, and visual documents」，front-matter
/// 逐字 `pipeline_tag: visual-document-retrieval` ⇒ ⇒ **文本 + 图片**（那张卡
/// 逐字**没提**音频／视频 ⇒ ⇒ 不许替它加）。
const DOC_JINA_EMBEDDINGS_V4: &str = "https://huggingface.co/jinaai/jina-embeddings-v4";
/// ⚠️ **all-MiniLM-L6-v2 的官方模型卡** —— front-matter 逐字
/// `pipeline_tag: sentence-similarity`，正文逐字只说句子嵌入 ⇒ ⇒ **只吃文本**。
const DOC_ALL_MINILM: &str = "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2";
/// ⚠️ **BGE base en v1.5 的官方模型卡** —— 逐字只说文本句子嵌入 ⇒ ⇒ **只吃文本**。
const DOC_BGE_BASE_EN: &str = "https://huggingface.co/BAAI/bge-base-en-v1.5";
/// ⚠️ **E5 base v2 的官方模型卡** —— 逐字只说文本 ⇒ ⇒ **只吃文本**。
const DOC_E5_BASE: &str = "https://huggingface.co/intfloat/e5-base-v2";
/// ⚠️ **GTE base 的官方模型卡** —— 逐字只说文本 ⇒ ⇒ **只吃文本**。
const DOC_GTE_BASE: &str = "https://huggingface.co/thenlper/gte-base";/// ⚠️ **Qwen3-Embedding 0.6B 的官方模型卡**（HuggingFace raw README）——
/// 逐字「Model Type: Text Embedding」、逐字只说 text embedding（无 image／
/// video／audio 的任何说法）⇒ ⇒ **只吃文本**。
const DOC_QWEN3_EMBEDDING: &str = "https://huggingface.co/Qwen/Qwen3-Embedding-0.6B";
/// ⚠️ **WeMM-Embedding 2B 的官方模型卡**（HuggingFace raw README）——
/// 逐字「It provides unified representations for text, images, videos, visual
/// documents, and interleaved multimodal inputs」⇒ ⇒ **文本 + 图片 + 视频 +
/// 视觉文档**；逐字「Audio input is not currently supported」⇒ ⇒ **无音频**。
const DOC_WEMM_EMBEDDING: &str = "https://huggingface.co/tencent/WeMM-Embedding-2B";

pub static RULES: &[InputModalityRule] = &[
    // ── OpenAI ──────────────────────────────────────────────────────────
    // ⚠️ **转写族吃音频**（官方 speech-to-text 页逐字列出 `whisper-1` /
    // `gpt-4o-transcribe` / `gpt-4o-mini-transcribe` / `gpt-4o-transcribe-diarize`）
    // ⇒ ⇒ 模式必须比 `*gpt-4o*` 长 ⇒ ⇒ 否则被它吃掉落 text/image ✗。
    rule("*gpt-4o-transcribe*", &["audio"], DOC_OPENAI_STT),
    rule("*whisper-*", &["audio"], DOC_OPENAI_STT),
    // ⚠️ **合成族吃文本**（官方 text-to-speech 页逐字列出 `tts-1` / `tts-1-hd` /
    // `gpt-4o-mini-tts`）⇒ ⇒ 输入是文本（输出才是音频）。
    rule("*gpt-4o-mini-tts*", &["text"], DOC_OPENAI_TTS),
    rule("tts-1*", &["text"], DOC_OPENAI_TTS),
    // ⚠️ **GPT-4o 吃文本 + 图片**（官方模型卡逐字：Modalities `Text, Image`）。
    rule("*gpt-4o*", &["text", "image"], DOC_OPENAI_GPT4O),
    // ── Anthropic ───────────────────────────────────────────────────────
    // ⚠️ **可核性说明**：该页在本机**区域被屏蔽**（页面逐字是
    // "App unavailable in region"）⇒ ⇒ 但它的**地址**由 Anthropic 官方
    // `llms.txt` 索引逐字列出（`.../build-with-claude/vision.md`）
    // ⇒ ⇒ 按地址登记，并在台账里注明这一点。
    rule("*claude-*", &["text", "image"], DOC_ANTHROPIC_VISION),
    // ── Google ──────────────────────────────────────────────────────────
    // ⚠️ **图像模型吃文本 + 图片**（官方 gemini-3-pro-image 页逐字：
    // "**Inputs** Image and Text"）。
    rule("*gemini*image*", &["text", "image"], DOC_GEMINI_IMAGE),
    // ⚠️ **Gemini 4 族吃五种**（官方 Gemini 模型页逐字：
    // "**Modalities** **Text, Image, Audio, Video, PDF**"）。
    // ⚠️ 模式必须比 `*gemini*image*` 短没关系（前者更长 ⇒ 先试）——
    // 两条互不重叠（`gemini-4-carbon` 不含 "image"）。
    rule("*gemini-4*", &["text", "image", "audio", "video", "pdf"], DOC_GEMINI),
    // ⚠️ **Gemini 3.x 族**（2026-11-16 补登记）—— 官方**每模型页**逐字
    // 「**Inputs** Text, Image, Video, Audio, and PDF」（gemini-3-pro-preview 与
    // gemini-3-flash-preview 两页逐字相同）⇒ ⇒ 五个模态。
    rule(
        "*gemini-3-pro-preview*",
        &["text", "image", "video", "audio", "pdf"],
        DOC_GEMINI_3_PRO,
    ),
    rule(
        "*gemini-3-flash-preview*",
        &["text", "image", "video", "audio", "pdf"],
        DOC_GEMINI_3_FLASH,
    ),
    // ⚠️ **Gemini 2.5 族：官方逐字**逐模型不一样**（这一族不许用一条通配）——
    //   * gemini-2.5-pro        ⇒ 「**Inputs** Audio, images, video, text, and PDF」
    //   * gemini-2.5-flash      ⇒ 「**Inputs** Text, images, video, audio」（**没有 PDF**）
    //   * gemini-2.5-flash-lite ⇒ 「**Inputs** Text, image, video, audio, PDF」
    // ⇒ ⇒ 逐条分开登记；长度降序 ⇒ 更长的（flash-lite）先试。
    rule(
        "*gemini-2.5-flash-lite*",
        &["text", "image", "video", "audio", "pdf"],
        DOC_GEMINI_25_FLASH_LITE,
    ),
    rule(
        "*gemini-2.5-flash*",
        &["text", "image", "video", "audio"],
        DOC_GEMINI_25_FLASH,
    ),
    rule(
        "*gemini-2.5-pro*",
        &["text", "image", "video", "audio", "pdf"],
        DOC_GEMINI_25_PRO,
    ),
    // ⚠️ **Gemini 2.0 Flash**（官方逐字：「**Inputs** Audio, images, video, and
    // text」⇒ ⇒ **没有 PDF**）⇒ ⇒ 与 2.5 族一样逐条登记。
    rule(
        "*gemini-2.0-flash*",
        &["text", "image", "video", "audio"],
        DOC_GEMINI_20_FLASH,
    ),
    // ⚠️ **Gemini omni 族**（官方逐字：「**Input** Text, Image, Video（编辑最长
    // 15s、延展回看 10s）」⇒ ⇒ **没有音频、没有 PDF**）⇒ ⇒ 逐字登记。
    rule(
        "*gemini-omni*",
        &["text", "image", "video"],
        DOC_GEMINI_OMNI,
    ),
    // ── xAI ─────────────────────────────────────────────────────────────
    // ⚠️ 官方模型页**内嵌** `__XAI_PUBLIC_MODELS__` JSON ⇒ ⇒ 每个模型的
    // `inputModalities` 都是机器可读的逐字值（本表按它抄）。
    // ⚠️ **变体不一样**：`grok-imagine-video-1.5` 是 TEXT/IMAGE/AUDIO、
    // `grok-imagine-video-1.5-lite` 是 TEXT/IMAGE、`grok-imagine-video` 才是
    // TEXT/IMAGE/VIDEO ⇒ ⇒ 三条**分开**登记（按长度降序求值）。
    rule(
        "*grok-imagine-video-1.5-lite*",
        &["text", "image"],
        DOC_XAI,
    ),
    rule(
        "*grok-imagine-video-1.5*",
        &["text", "image", "audio"],
        DOC_XAI,
    ),
    rule("*grok-imagine-video*", &["text", "image", "video"], DOC_XAI),
    // ⚠️ 转写族只吃音频（JSON 逐字：`"grok-voice-transcribe-2.0" => "AUDIO"`）。
    rule("*grok-voice-transcribe*", &["audio"], DOC_XAI),
    // ⚠️ 语音对话族吃文本 + 音频（JSON 逐字：`"grok-voice-2.0" => "TEXT","AUDIO"`）。
    rule("*grok-voice*", &["text", "audio"], DOC_XAI),
    // ⚠️ 合成族吃文本（JSON 逐字：`"grok-tts" => "TEXT"`）。
    rule("*grok-tts*", &["text"], DOC_XAI),
    // ⚠️ Grok 主力族吃文本 + 图片（JSON 逐字：`"grok-4.3" => "TEXT","IMAGE"`）。
    rule("*grok*", &["text", "image"], DOC_XAI),
    // ── 阿里百炼（Qwen）──────────────────────────────────────────────────
    // ⚠️ **全模态族**（官方 qwen-omni 页逐字：「使用 Qwen-Omni **理解文本、
    // 图片、音频和视频**」）。
    rule("*qwen*omni*", &["text", "image", "audio", "video"], DOC_QWEN_OMNI),
    // ⚠️ **视觉理解族**（官方 vision 页逐字：「视觉理解模型可以根据您传入的
    // **图片或视频**进行回答，支持单图或多图的输入」）。
    rule("*qwen*vl*", &["text", "image", "video"], DOC_QWEN_VISION),
    // ── Kimi（月之暗面）──────────────────────────────────────────────────
    // ⚠️ 官方视觉模型指南逐字：「`kimi-k3.1-pro` 和 `kimi-k3` **支持文本、
    // 图片与视频输入**」。
    rule("*kimi-k3*", &["text", "image", "video"], DOC_KIMI_VISION),
    // ── MiniMax ─────────────────────────────────────────────────────────
    // ⚠️ **语言模型族吃文本 + 图片 + 视频**（官方 text-generation 页逐字：
    // 「多模态 Chat 输入 … **支持文本、图片和视频**等多模态输入」）。
    rule("*minimax-m3*", &["text", "image", "video"], DOC_MINIMAX_TEXT),
    // ⚠️ **出图模型**（官方 image-generation 页逐字：文生图 = prompt；
    // 图片编辑 = prompt + 1~16 张参考图）⇒ ⇒ 吃文本 + 图片。
    rule("*h3-image*", &["text", "image"], DOC_MINIMAX_IMAGE),
    // ⚠️ **语音合成**吃文本（官方 speech-t2a 页：按文本生成音频）。
    rule("*speech-*", &["text"], DOC_MINIMAX_TTS),
    // ⚠️ **语音识别**吃音频（官方 speech-to-text 页逐字：「MiniMax ASR 将
    // **音频**转写为文本」）。
    rule("*asr-*", &["audio"], DOC_MINIMAX_ASR),
    // ── 小米 MiMo ────────────────────────────────────────────────────────
    // ⚠️ **全模态对话族**（官方「Models」页逐字：这三枚的能力是
    // **"Full-modal Understanding"** ⇒ ⇒ 文本 / 图片 / 音频 / 视频**都吃**）⇒ ⇒
    // 此前本表**没有 mimo 任何一条** ⇒ ⇒ MiMo 落兜底 `text` ⇒ ⇒ 界面上
    // 它被画成**纯文本模型** ⇒ ⇒ 用户传图直接 400（失败长得像成功）。
    //
    // ⚠️ 模式只认 **v2.6** —— v2.5 那一族是**语音**（asr / tts）⇒ ⇒ 下面两条
    // 单独登记（它们不吃同一份模态：识别吃音频、合成吃文本）。
    rule(
        "*mimo-v2.6*",
        &["text", "image", "audio", "video"],
        DOC_MIMO_MODELS,
    ),
    // ⚠️ **语音合成吃文本**（官方「Models」页逐字：`mimo-v2.5-tts` 的能力是
    // "Speech Synthesis"）⇒ ⇒ 它的**输入**是文本（输出才是音频）。
    rule("*mimo-v2.5-tts*", &["text"], DOC_MIMO_MODELS),
    // ⚠️ **语音识别吃音频**（官方「Models」页逐字：`mimo-v2.5-asr` 的能力是
    // "Speech Recognition"）⇒ ⇒ 输入是音频。
    //
    // ⚠️ **此前它落兜底 `text`** —— 「识别模型只吃文本」＝ 给用户一个必然
    // 报错的输入框（失败长得像成功）。
    rule("*mimo-v2.5-asr*", &["audio"], DOC_MIMO_MODELS),
    // ── 本机内置模型（neuron 内置目录那一族）───────────────────────────
    // ⚠️ **为什么本地模型也要进「出厂清单」** —— 这张表是**产品知识**
    // （随版本走），而端脑读面的模态来源是「上游 → 出厂清单 → 兜底 text」
    // ⇒ ⇒ **neuron 内置目录不报模态**（它的能力目录用的是另一套枚举词
    // `ImageInput`/`TextInput`）⇒ ⇒ 本地模型过去**一条都落兜底 text**
    // ⇒ ⇒ 形态落 `llm` ⇒ ⇒ **本机明明有能看图的模型，枕叶那一档看不见它**。
    //
    // ⚠️ **Mage-VL 的模态逐字取自官方模型卡**（huggingface.co/microsoft/Mage-VL
    // 的 raw README）：front-matter 逐字 `pipeline_tag: image-text-to-text`、
    // tags 逐字含 `video-understanding`；正文逐字「for **image and video**
    // understanding」，以及「a unified interface for **images, short/long/
    // ultra-long video**, and streaming」⇒ ⇒ 吃**文本 + 图片 + 视频**
    // ⇒ ⇒ 形态 `vlm`（**不吃音频** ⇒ ⇒ 不是 `vslm`）。
    rule("*mage-vl*", &["text", "image", "video"], DOC_MAGE_VL),
    // ⚠️ **WeVisOne-VL 的模态逐字取自官方模型卡**（huggingface.co/tencent/
    // WeVisOne-VL-2B 的 raw README）：front-matter 逐字 `pipeline_tag:
    // image-text-to-text`；正文逐字「currently targets **single-turn image
    // perception** (video grids are rejected by the pixel decoder)」⇒ ⇒
    // **只吃文本 + 图片**，**不吃视频**（官方逐字说视频网格被拒）⇒ ⇒ 形态 `vlm`。
    //
    // ⚠️ 两枚（`-2B` / `-4B`）**同一条规则**（模型卡逐字相同，只有参数量不同）⇒ ⇒
    // 一条通配吃两枚（`glob::matches` 是**子串**匹配 ⇒ ⇒ `*wevisone-vl*` 命中两枚）。
    rule("*wevisone-vl*", &["text", "image"], DOC_WEVISONONE_VL),
    // ── Mistral ─────────────────────────────────────────────────────────
    // ⚠️ 官方模型总览页逐字：Pixtral Large「offering best-in-class **text and
    // vision** capabilities」；Mistral Small 同款描述。
    rule("*pixtral*", &["text", "image"], DOC_MISTRAL),
    rule("*mistral-small*", &["text", "image"], DOC_MISTRAL),


    // ── 向量化（embedding）族 ──────────────────────────────────────────
    // ⚠️ **这一族是本刀的主角**（2026-12-12「向量化模型也有输入的类型」）：
    // 官方卡说有的向量化模型吃**语音和视频**、有的只吃文本 ⇒ ⇒ 而本表
    // **一条向量化规则都没有** ⇒ ⇒ 「模型卡真相」那一轴对向量化模型
    // **恒空** ⇒ ⇒ 界面上全是「只支持文本」。
    //
    // ⚠️ **逐字取证**（本刀重新抓过 raw README，不是转述）：
    //   * `google/embeddinggemma-2` ⇒ 逐字「maps text (incl. code), images,
    //     video, and audio inputs—and combinations thereof—into a single,
    //     unified 768-dimensional vector space」＋ 逐字「**Native
    //     multimodality:** Unifies 4 modalities (text, images, video, and
    //     audio)」⇒ ⇒ **四模态**。
    //   * `jinaai/jina-embeddings-v4` ⇒ 逐字「**Unified embeddings** for
    //     text, images, and visual documents」⇒ ⇒ **文本 + 图片**（那张卡
    //     逐字没提音频／视频 ⇒ ⇒ 不许替它加）。
    //   * MiniLM / BGE / E5 / GTE 四枚 ⇒ ⇒ 官方卡逐字只说文本（front-matter
    //     逐字 `pipeline_tag: sentence-similarity`，正文逐字只说句子嵌入，
    //     逐字**没有** image/audio/video 的任何说法）⇒ ⇒ **只吃文本**。
    //
    // ⚠️ **模式用「子串」语义**（`glob::glob_matches` 同一套）⇒ ⇒
    // `embeddinggemma-2` 与 `google/embeddinggemma-2` **一条规则同时命中**
    //（命名空间前缀是常态）。
    rule(
        "*embeddinggemma*",
        &["text", "image", "audio", "video"],
        DOC_EMBEDDINGGEMMA,
    ),
    rule(
        "*jina-embeddings-v4*",
        &["text", "image"],
        DOC_JINA_EMBEDDINGS_V4,
    ),
    rule("*all-minilm*", &["text"], DOC_ALL_MINILM),
    rule("*bge-base-en*", &["text"], DOC_BGE_BASE_EN),
    rule("*e5-base*", &["text"], DOC_E5_BASE),
    rule("*gte-base*", &["text"], DOC_GTE_BASE),
    // ⚠️ **两枚解码器型向量化（2026-12-12）** —— 逐字取证：
    //   * `Qwen/Qwen3-Embedding-0.6B` ⇒ 逐字「Model Type: Text Embedding」
    //     ⇒ ⇒ **只吃文本**（没有 image／video／audio 的任何说法）；
    //   * `tencent/WeMM-Embedding-2B` ⇒ 逐字「unified representations for
    //     text, images, videos, visual documents, and interleaved multimodal
    //     inputs」⇒ ⇒ **文本 + 图片 + 视频 + 视觉文档**；逐字「Audio input is
    //     not currently supported」⇒ ⇒ **无音频**。
    rule(
        "*qwen3-embedding*",
        &["text"],
        DOC_QWEN3_EMBEDDING,
    ),
    rule(
        "*wemm-embedding*",
        &["text", "image", "video", "pdf"],
        DOC_WEMM_EMBEDDING,
    ),
];

fn sorted_rules() -> &'static [InputModalityRule] {
    use std::sync::OnceLock;
    static SORTED: OnceLock<Vec<InputModalityRule>> = OnceLock::new();
    SORTED.get_or_init(|| {
        let mut v = RULES.to_vec();
        // 长度降序；同长度按字母序（确定性）。
        v.sort_by(|a, b| {
            b.pattern
                .len()
                .cmp(&a.pattern.len())
                .then_with(|| a.pattern.cmp(b.pattern))
        });
        v
    })
}

/// 查出厂清单（大小写不敏感）。
///
/// `None` ⇒ 清单不认识这条模型（**不是**「只能吃文本」）⇒ ⇒ 调用方继续走
/// 兜底 `text`。
pub fn catalog_input_modalities(model_id: &str) -> Option<&'static [&'static str]> {
    let id = model_id.trim().to_ascii_lowercase();
    if id.is_empty() {
        return None;
    }
    sorted_rules()
        .iter()
        .find(|r| matches(r.pattern, &id))
        .map(|r| r.modalities)
}

/// 这条模型的模态清单**出自哪份官方文档** —— 界面要能说「按哪份文档预设的」。
pub fn catalog_input_modalities_doc(model_id: &str) -> Option<&'static str> {
    let id = model_id.trim().to_ascii_lowercase();
    if id.is_empty() {
        return None;
    }
    sorted_rules()
        .iter()
        .find(|r| matches(r.pattern, &id))
        .map(|r| r.doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ⚠️ **夹具一律用官方文档里真有的 id**（出厂清单的判据必须用真 id 当夹具
    /// —— 写不存在的 id，判据会绿成假象）。
    #[test]
    fn the_documented_families_land_on_the_documented_modalities() {
        let cases: &[(&str, &[&str])] = &[
            // OpenAI（官方模型卡逐字：Modalities "Text, Image"）。
            ("gpt-4o", &["text", "image"]),
            ("gpt-4o-mini", &["text", "image"]),
            ("gpt-4o-transcribe", &["audio"]),
            ("gpt-4o-mini-tts", &["text"]),
            ("whisper-1", &["audio"]),
            // Anthropic。
            ("claude-sonnet-4", &["text", "image"]),
            // Google（官方逐字：Modalities "Text, Image, Audio, Video, PDF"）。
            ("gemini-4-carbon", &["text", "image", "audio", "video", "pdf"]),
            ("gemini-3-pro-image", &["text", "image"]),
            // ⚠️ **Gemini 2.5/3.x 逐模型不一样**（官方每模型页逐字）：
            //   2.5-flash **没有 PDF**，2.5-flash-lite / 2.5-pro / 3.x 有。
            ("gemini-2.5-pro", &["text", "image", "video", "audio", "pdf"]),
            ("gemini-2.5-flash", &["text", "image", "video", "audio"]),
            ("gemini-2.5-flash-lite", &["text", "image", "video", "audio", "pdf"]),
            ("gemini-2.0-flash", &["text", "image", "video", "audio"]),
            ("gemini-3-pro-preview", &["text", "image", "video", "audio", "pdf"]),
            ("gemini-3-flash-preview", &["text", "image", "video", "audio", "pdf"]),
            ("gemini-omni-flash", &["text", "image", "video"]),
            // xAI（官方页内嵌 JSON 的 inputModalities）。
            ("grok-4.3", &["text", "image"]),
            ("grok-voice-2.0", &["text", "audio"]),
            ("grok-voice-transcribe-2.0", &["audio"]),
            ("grok-tts", &["text"]),
            ("grok-imagine-video", &["text", "image", "video"]),
            ("grok-imagine-video-1.5", &["text", "image", "audio"]),
            ("grok-imagine-video-1.5-lite", &["text", "image"]),
            // 阿里百炼。
            ("qwen3-omni-flash", &["text", "image", "audio", "video"]),
            ("qwen-vl-max", &["text", "image", "video"]),
            // Kimi。
            ("kimi-k3.1-pro", &["text", "image", "video"]),
            // MiniMax。
            ("MiniMax-M3.1-Flash", &["text", "image", "video"]),
            ("MiniMax-H3-Image", &["text", "image"]),
            ("speech-2.8-hd", &["text"]),
            ("asr-1.0", &["audio"]),
            // Mistral。
            ("pixtral-large-24-11", &["text", "image"]),
            ("mistral-small-4-0", &["text", "image"]),
        ];
        for (id, expected) in cases {
            assert_eq!(
                catalog_input_modalities(id),
                Some(*expected),
                "input modalities of {id}"
            );
        }
    }

    /// ⚠️ **更具体的模式先命中**（不是声明顺序）—— 与能力档那张表同一陷阱
    /// （对话族前缀不许吃掉更具体的语音/转写族）。
    #[test]
    fn the_more_specific_pattern_wins() {
        // gpt-4o（text/image）不许吃掉 gpt-4o-transcribe（audio）。
        assert_eq!(catalog_input_modalities("gpt-4o-transcribe"), Some(&["audio"][..]));
        assert_eq!(catalog_input_modalities("gpt-4o"), Some(&["text", "image"][..]));
        // grok-voice（text/audio）不许吃掉 grok-voice-transcribe（audio）。
        assert_eq!(
            catalog_input_modalities("grok-voice-transcribe-2.0"),
            Some(&["audio"][..])
        );
        // grok-imagine-video（text/image/video）不许吃掉 1.5 变体。
        assert_eq!(
            catalog_input_modalities("grok-imagine-video-1.5"),
            Some(&["text", "image", "audio"][..])
        );
        // ⚠️ **Gemini 2.5 族逐模型不一样** ⇒ ⇒ flash-lite（有 PDF）不许被
        // flash（**没有** PDF）吃掉。
        assert_eq!(
            catalog_input_modalities("gemini-2.5-flash-lite"),
            Some(&["text", "image", "video", "audio", "pdf"][..])
        );
        assert_eq!(
            catalog_input_modalities("gemini-2.5-flash"),
            Some(&["text", "image", "video", "audio"][..])
        );
        // asr-* 不许被语音合成族吃掉。
        assert_eq!(catalog_input_modalities("asr-1.0"), Some(&["audio"][..]));
        assert_eq!(catalog_input_modalities("speech-2.8-hd"), Some(&["text"][..]));
    }

    /// ⚠️ **小米 MiMo 的输入模态**（2026-11-23）—— 官方「Models」页逐字：
    /// `mimo-v2.6-pro` / `mimo-v2.6-flash` / `mimo-v2.6-pro-ultraspeed`
    /// 的能力是 **"Full-modal Understanding"** ⇒ ⇒ 那三枚**吃**文本 / 图片 /
    /// 音频 / 视频 ⇒ ⇒ 此前本表**一条 mimo 都没有** ⇒ ⇒ 它们落兜底 `text`
    /// ⇒ ⇒ 界面上被画成**纯文本模型**（用户原话：「小米mimo支持文本语音图片
    /// 视频多模态输入为什么被归为纯文本模型」）。
    #[test]
    fn the_mimo_family_lands_on_its_documented_input_modalities() {
        for id in [
            "mimo-v2.6-pro",
            "mimo-v2.6-flash",
            "mimo-v2.6-pro-ultraspeed",
        ] {
            assert_eq!(
                catalog_input_modalities(id),
                Some(&["text", "image", "audio", "video"][..]),
                "input modalities of {id}"
            );
        }
        // ⚠️ **语音那一族不吃同一份模态** —— 识别吃音频、合成吃文本。
        assert_eq!(
            catalog_input_modalities("mimo-v2.5-asr"),
            Some(&["audio"][..])
        );
        assert_eq!(
            catalog_input_modalities("mimo-v2.5-tts"),
            Some(&["text"][..])
        );
        // ⚠️ **负控**：克隆 / 设计那两枚仍是合成档（吃文本）⇒ ⇒ 不许被
        // 「全模态」那条误吃（它们不吃图）。
        assert_eq!(
            catalog_input_modalities("mimo-v2.5-tts-voiceclone"),
            Some(&["text"][..])
        );
        assert_eq!(
            catalog_input_modalities("mimo-v2.5-tts-voicedesign"),
            Some(&["text"][..])
        );
        // ⚠️ **负控**：已下线的 v2.5 对话族不在全模态那一条里 ⇒ ⇒ 落兜底
        // （**不知道**）⇒ ⇒ 不许替它编一份。
        assert_eq!(catalog_input_modalities("mimo-v2.5-pro"), None);
    }

    /// ⚠️ **本机内置的 VL 对话模型**（2026-11-23）—— 官方模型卡逐字：
    ///   * `microsoft/Mage-VL` ⇒ 「for **image and video** understanding」⇒ ⇒
    ///     文本 + 图片 + **视频**（tags 逐字含 `video-understanding`）
    ///   * `tencent/WeVisOne-VL-2B` / `-4B` ⇒ 「single-turn **image**
    ///     perception (video grids are rejected)」⇒ ⇒ 文本 + 图片，**不吃视频**
    ///
    /// ⚠️ **为什么这一族必须登记** —— 端脑读面的模态来源是
    /// 「上游 → 出厂清单 → 兜底 text」，而 **neuron 内置目录不报模态**
    /// ⇒ ⇒ 本地模型过去**一条都落兜底 text** ⇒ ⇒ 形态落 `llm`
    /// ⇒ ⇒ **本机明明有能看图的模型，枕叶那一档看不见它**（用户原话：
    /// 「所有支持图片和视频的模型都可以归类为vlm挂给枕叶」）。
    #[test]
    fn the_local_vl_families_land_on_their_documented_modalities() {
        // ⚠️ Mage-VL：吃视频 ⇒ ⇒ 形态 `vlm`（**不是** `vslm` —— 它不吃音频）。
        assert_eq!(
            catalog_input_modalities("microsoft/Mage-VL"),
            Some(&["text", "image", "video"][..]),
            "input modalities of microsoft/Mage-VL"
        );
        // ⚠️ WeVisOne-VL 两枚**同一条规则**（模型卡逐字相同，只有参数量不同）
        // ⇒ ⇒ 官方逐字说**视频网格被拒** ⇒ ⇒ **不许**给它加 video。
        for id in ["tencent/WeVisOne-VL-2B", "tencent/WeVisOne-VL-4B"] {
            assert_eq!(
                catalog_input_modalities(id),
                Some(&["text", "image"][..]),
                "input modalities of {id}"
            );
        }
        // ⚠️ **负控**：这一族不许吃掉纯文本那批本地模型（neuron 内置目录里
        // 还有一整族纯文本对话模型）⇒ ⇒ 它们必须**继续**落兜底（不知道）。
        for id in ["minicpm5-1b", "minicpm5-2b", "qwen3-0.6b"] {
            assert_eq!(
                catalog_input_modalities(id),
                None,
                "纯文本本地模型不该被本地 VL 那条误吃：{id}"
            );
        }
        // ⚠️ **负控**：视频那一族也不许被 Mage-VL 那条误吃（`*mage-vl*` 是
        // **子串**匹配 ⇒ ⇒ 名字里带 mage-vl 的才命中）。
        assert_eq!(catalog_input_modalities("gpt-4o"), Some(&["text", "image"][..]));
    }

    /// ⚠️ **没登记的 ⇒ 不许编**（DeepSeek 的官方文档在本机取不到逐字 ⇒ ⇒
    /// 不登记 ⇒ ⇒ 落兜底 text —— 而这恰好是对的那一边）。
    #[test]
    fn unregistered_models_stay_silent() {
        assert_eq!(catalog_input_modalities("deepseek-chat"), None);
        assert_eq!(catalog_input_modalities("deepseek-reasoner"), None);
        assert_eq!(catalog_input_modalities("totally-unknown-model-xyz"), None);
        assert_eq!(catalog_input_modalities(""), None);
    }

    #[test]
    fn matching_is_case_insensitive() {
        assert_eq!(catalog_input_modalities("GPT-4O"), Some(&["text", "image"][..]));
        assert_eq!(
            catalog_input_modalities("MiniMax/MiniMax-M3.1-Flash"),
            Some(&["text", "image", "video"][..])
        );
    }

    /// ⚠️ **每条规则都得带官方文档地址** —— 没有出处 ⇒ 等于编。
    #[test]
    fn every_rule_carries_an_official_doc_url() {
        for r in RULES {
            assert!(
                r.doc.starts_with("https://"),
                "规则 {:?} 没有官方文档地址",
                r.pattern
            );
        }
    }

    /// ⚠️ **词表合法** —— 写错一个词 ⇒ 两端渲染不出来。
    #[test]
    fn every_modality_word_is_in_the_vocabulary() {
        for r in RULES {
            assert!(!r.modalities.is_empty(), "规则 {:?} 没有模态", r.pattern);
            for m in r.modalities {
                assert!(
                    INPUT_MODALITIES.contains(m),
                    "规则 {:?} 里的模态 {:?} 不在词表",
                    r.pattern,
                    m
                );
            }
        }
    }

    #[test]
    fn the_doc_lookup_agrees_with_the_modality_lookup() {
        assert_eq!(
            catalog_input_modalities_doc("grok-4.3"),
            Some(DOC_XAI),
            "xAI 那条必须指向官方模型页"
        );
        assert_eq!(
            catalog_input_modalities_doc("gemini-4-carbon"),
            Some(DOC_GEMINI),
            "Gemini 那条必须指向官方 Gemini 模型页"
        );
        assert_eq!(catalog_input_modalities_doc("totally-unknown-model-xyz"), None);
    }

    /// ⚠️⚠️ **向量化族的输入模态按官方模型卡逐字登记**（2026-12-12「向量化模型
    /// 也有输入的类型」那一刀）—— 官方卡说有的向量化模型吃**语音和视频**、
    /// 有的只吃文本 ⇒ ⇒ 而本表此前**一条向量化规则都没有** ⇒ ⇒ 「模型卡真相」
    /// 那一轴对向量化模型**恒空** ⇒ ⇒ 界面上全是「只支持文本」。
    #[test]
    fn the_embedding_families_land_on_their_documented_modalities() {
        // ⚠️ **EmbeddingGemma 2**：官方卡逐字「maps text (incl. code), images,
        // video, and audio inputs—and combinations thereof—into a single,
        // unified 768-dimensional vector space」＋「**Native multimodality:**
        // Unifies 4 modalities (text, images, video, and audio)」⇒ ⇒ 四模态。
        // ⚠️ **命名空间前缀那条也要命中**（模式是子串语义 ⇒ ⇒ 两条同一个答案）。
        for id in ["embeddinggemma-2", "google/embeddinggemma-2"] {
            assert_eq!(
                catalog_input_modalities(id),
                Some(&["text", "image", "audio", "video"][..]),
                "input modalities of {id}"
            );
        }
        // ⚠️ **Jina v4**：官方卡逐字「**Unified embeddings** for text, images,
        // and visual documents」⇒ ⇒ 文本 ＋ 图片（**没有**音频／视频）。
        assert_eq!(
            catalog_input_modalities("jinaai/jina-embeddings-v4"),
            Some(&["text", "image"][..])
        );
        // ⚠️ **纯文本那四枚**（官方卡逐字只说文本）⇒ ⇒ 只吃文本。
        for id in [
            "sentence-transformers/all-MiniLM-L6-v2",
            "all-minilm-l6-v2",
            "BAAI/bge-base-en-v1.5",
            "bge-base-en-v1.5",
            "intfloat/e5-base-v2",
            "e5-base-v2",
            "thenlper/gte-base",
            "gte-base",
        ] {
            assert_eq!(
                catalog_input_modalities(id),
                Some(&["text"][..]),
                "input modalities of {id}"
            );
        }
    }

    /// ⚠️ **负控：取不到官方文档逐字的 ⇒ ⇒ 不登记**（宁可没有，不编）——
    /// `jinaai/jina-reranker-base-v2` 的 raw README 本机取回 **401** ⇒ ⇒ 它落
    /// 「不知道」（空）⇒ ⇒ **不许替它编一份模态**。
    #[test]
    fn the_models_whose_cards_we_could_not_read_stay_silent() {
        assert_eq!(catalog_input_modalities("jinaai/jina-reranker-base-v2"), None);
        assert_eq!(catalog_input_modalities("jina-reranker-base-v2"), None);
        assert_eq!(
            catalog_input_modalities_doc("jina-reranker-base-v2"),
            None
        );
    }

    /// ⚠️ **负控：向量化那几条不许改别的模型的回答** —— 纯文本的本地对话模型
    /// 落「不知道」（**不是** text）⇒ ⇒ 云端那些**一个字没变**。
    #[test]
    fn the_embedding_rules_do_not_eat_other_models() {
        for id in ["minicpm5-1b", "minicpm5-2b", "qwen3-0.6b"] {
            assert_eq!(
                catalog_input_modalities(id),
                None,
                "纯文本本地模型不该被向量化那几条误吃：{id}"
            );
        }
        assert_eq!(catalog_input_modalities("gpt-4o"), Some(&["text", "image"][..]));
        assert_eq!(
            catalog_input_modalities("gemini-4-carbon"),
            Some(&["text", "image", "audio", "video", "pdf"][..])
        );
    }

    // ⚠️ **词表与归一的判据搬到 `crates/modalities` 了**（2026-11-24）⇒ ⇒
    // 那一族现在住在**词表自己旁边** ⇒ ⇒ 谁动了词表 ⇒ ⇒ 判据就在眼前。
}
