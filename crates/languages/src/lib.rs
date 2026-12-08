//! **语言词表 ＋ 判定 ＋ 能力语义** —— 全系统**唯一**一份。
//!
//! ## 为什么单独一个 crate（2026-12-08）
//!
//! ⚠️ **词表要用它的人有四个仓**：neuron（引擎面：ASR／TTS／LLM）、
//! 端脑（产品面：选引擎／选族）、移动端（Dart）、桌面端（TS）。
//! ⇒ ⇒ 此前「语种」的真源**住在 neuron 的 `src/tts/language.rs` 里**
//! ⇒ ⇒ 于是 **ASR 那一族没有语种真源**（端脑的 `select_asr` 完全不看
//! language）⇒ ⇒ **LLM 那一族连语种字段都没有**（用英文问、用中文答
//! 没人管）⇒ ⇒ 而 **Dart／TS 两侧各自抄一份**（⇒ ⇒ 两份必漂）。
//!
//! ⇒ ⇒ 照 `crates/modalities` 的先例：**词汇与语义下沉到一个小 crate**
//! ⇒ ⇒ 四个仓引**同一份** ⇒ ⇒ **语种只有一处**（这一族的老规矩不许破）。
//!
//! ## 这一份管什么
//!
//! - **词表**（[`LANGUAGES`]）：规范 id（BCP-47 主子标签）＋ 显示名。
//! - **判定**（[`detect_language`]）：从**文本的字符构成**读出语种 ——
//!   这是**事实**，不是猜测。
//! - **归一**（[`parse_language_hint`]）：客户端给的任意写法 ⇒ 规范 id。
//! - **能力语义**（[`supports_language`]）：**未知语种放行／空表放行／
//!   明确不匹配才拒** —— 所有模态**同一套**。
//! - **输出语言指令**（[`reply_instruction`]）：LLM 那一族的语种**不是
//!   选族**，是「用什么语言回答」。
//!
//! ## ⚠️ 每个模态的语种来源**不同**，不许抄错
//!
//! **TTS**：输入是**文本** ⇒ ⇒ 语种从字节读出（检测优先）。
//! **ASR**：输入是**音频** ⇒ ⇒ 音频里没有语种字段 ⇒ ⇒ 语种**只能**来自
//! 请求提示（提示优先；没有 ⇒ 未知 ⇒ 放行）。
//! **LLM**：**几乎所有族都会所有语种** ⇒ ⇒ 「选族」不是那一族的语种问题
//! ⇒ ⇒ 真正的问题是**输出语言** ⇒ ⇒ 一条指令。

/// **一种语言** —— 全家族共用的**唯一**词表。
///
/// ⚠️ **枚举里只有仓里真正常用的那几种** —— 其余语种（俄／阿拉伯／泰…）
/// 一律落 **Unknown** ⇒ ⇒ **放行**（规格缺失 ≠ 不支持）⇒ ⇒ 不许猜。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    /// 中文（汉字为主）。
    Chinese,
    /// 英文（ASCII 字母为主）。
    English,
    /// 日文（**假名**出现 ⇒ ⇒ 汉字日文靠假名认出来）。
    Japanese,
    /// 韩文（谚文）。
    Korean,
    /// 粤语（SenseVoice 那一族单列的一档）。
    Yue,
    /// **判不出来**（没有可数的字符，或语种不在仓里）。
    ///
    /// ⚠️ 「判不出」**不许当成中文** —— 那就是「拿不到就不猜」的反面。
    Unknown,
}

impl Language {
    /// **规范 id**（BCP-47 主子标签）—— 与上游／客户端的写法对齐。
    pub fn id(self) -> Option<&'static str> {
        match self {
            Self::Chinese => Some("zh"),
            Self::English => Some("en"),
            Self::Japanese => Some("ja"),
            Self::Korean => Some("ko"),
            Self::Yue => Some("yue"),
            Self::Unknown => None,
        }
    }

    /// **显示名**（错误文案用）—— 跨仓**逐字一致**（跨仓闸钉住这一格）。
    pub fn label(self) -> &'static str {
        match self {
            Self::Chinese => "中文",
            Self::English => "英文",
            Self::Japanese => "日文",
            Self::Korean => "韩文",
            Self::Yue => "粤语",
            Self::Unknown => "未知语种",
        }
    }

    /// ⚠️ **是不是中文** —— Ming-3.0 那一族用它决定走不走「保原文」那条路。
    pub fn is_chinese(self) -> bool {
        matches!(self, Self::Chinese)
    }
}

/// **语言词表** —— 全家族共用的**唯一**一份（跨仓闸拿它当基准）。
///
/// ⚠️ **不含 Unknown** —— Unknown 不是一种语言，是「判不出来」⇒ ⇒
/// 词表里没有它（列进去 ⇒ ⇒ 「未知语种」会被当成一种语言）。
pub const LANGUAGES: &[Language] = &[
    Language::Chinese,
    Language::English,
    Language::Japanese,
    Language::Korean,
    Language::Yue,
];

/// **从文本判语种** —— 字符构成**可数** ⇒ ⇒ 这是事实，不是猜测。
///
/// ## 判据
///
/// ❶ 数 **CJK 汉字**（统一表意文字基本区 4E00–9FFF ＋ 扩展 A 3400–4DBF
/// ＋ 兼容表意文字 F900–FAFF ＋ 扩展 B 及以上 20000–2FA1F）。
/// ❷ 数 **假名**（3040–30FF：平假名／片假名）⇒ ⇒ **有假名 ⇒ 日文**
/// （汉字日文靠假名认出来；纯汉字日文判成中文 —— 那是真歧义，不猜）。
/// ❸ 数 **谚文**（AC00–D7AF ＋ 1100–11FF 兼容谚文）⇒ ⇒ **韩文**。
/// ❹ 数 **ASCII 字母**（A-Z／a-z）。
/// ❺ **相对多数**；相等时**判英文**（英文侧的容错更高：中文族合成英文
/// 会出胡话，英文族合成中文至少是「带口音的中文」）。
///
/// ⚠️ **不许因为「英文里也可能有几个汉字」就翻转** —— 一句英文里夹一个
/// 中文词，字母仍然压倒性地多 ⇒ ⇒ 判英文（正确）。
///
/// ## 为什么不用「有没有汉字」当判据
///
/// 「含汉字 ⇒ 中文」这一刀会把 **"请翻译成中文：hello world"** 判成中文
/// ⇒ ⇒ 于是英文那半句被中文族硬合成 ⇒ ⇒ **胡话** ⇒ ⇒ 相对多数才对。
pub fn detect_language(text: &str) -> Language {
    let mut han = 0usize;
    let mut kana = 0usize;
    let mut hangul = 0usize;
    let mut latin = 0usize;
    for ch in text.chars() {
        if is_cjk_ideograph(ch) {
            han += 1;
        } else if is_japanese_kana(ch) {
            kana += 1;
        } else if is_korean_hangul(ch) {
            hangul += 1;
        } else if ch.is_ascii_alphabetic() {
            latin += 1;
        }
    }
    if han == 0 && kana == 0 && hangul == 0 && latin == 0 {
        return Language::Unknown;
    }
    // ⚠️ **假名 ⇒ 日文**（汉字日文靠它认出来）—— 先判它，否则「漢字だけ」
    // 那种真歧义会被拉丁字母的数量带偏。
    if kana > 0 && (kana + han) > latin {
        return Language::Japanese;
    }
    if hangul > 0 && hangul > latin {
        return Language::Korean;
    }
    if han > latin {
        Language::Chinese
    } else {
        Language::English
    }
}

/// **是不是 CJK 表意文字**（含扩展区与兼容区）。
pub fn is_cjk_ideograph(ch: char) -> bool {
    let c = ch as u32;
    (0x4E00..=0x9FFF).contains(&c)      // 统一表意文字基本区
        || (0x3400..=0x4DBF).contains(&c) // 扩展 A
        || (0xF900..=0xFAFF).contains(&c) // 兼容表意文字
        || (0x20000..=0x2FA1F).contains(&c) // 扩展 B～F ＋ 兼容补充
}

/// **是不是日文假名**（平假名／片假名）。
pub fn is_japanese_kana(ch: char) -> bool {
    (0x3040..=0x309F).contains(&(ch as u32)) // 平假名
        || (0x30A0..=0x30FF).contains(&(ch as u32)) // 片假名
}

/// **是不是韩文谚文**（含兼容谚文）。
pub fn is_korean_hangul(ch: char) -> bool {
    (0xAC00..=0xD7AF).contains(&(ch as u32)) // 谚文音节
        || (0x1100..=0x11FF).contains(&(ch as u32)) // 兼容谚文
}

/// **BCP-47 归一** —— 客户端给的任意写法 ⇒ ⇒ **规范 id 的候选**。
///
/// ⚠️ **只截主标签**（`zh-CN` → `zh`／`pt_BR` → `pt`／`yue-Hant-HK` → `yue`）
/// ⇒ ⇒ **不许做前缀匹配** —— 前缀匹配会把「**zhongwen**」（拼音）判成中文、
/// 把「**engineering**」判成英文 ⇒ ⇒ 那是**误判** ⇒ ⇒ 误判＝把英文内容
/// 喂进中文族 ⇒ ⇒ **胡话**（失败长得像成功）。
///
/// ⚠️ **ASCII 小写**（BCP-47 的 tag 只允许 ASCII）⇒ ⇒ 不做 Unicode 大小写折叠。
pub fn normalize_tag(tag: &str) -> String {
    let t = tag.trim().to_ascii_lowercase();
    t.split(['-', '_']).next().unwrap_or("").to_string()
}

/// **归一用例表** —— 跨仓闸拿它当基准（Rust ⇄ Dart **逐字比对**）。
///
/// ⚠️ **第二列＝归一后的主标签**（不是解析结果）—— 这一族要比的是
/// 「**归一口径**」⇒ ⇒ 解析结果由两侧各自的判据保证。
///
/// ⚠️ **「不截断」的那两行才是承重的** —— `zhongwen`／`engineering`
/// 归一后**必须还是自己** ⇒ ⇒ 一旦有人把归一改成前缀匹配 ⇒ ⇒ 这两行
/// 立刻变样 ⇒ ⇒ 跨仓闸当场红。
pub const LANGUAGE_TAG_CASES: &[(&str, &str)] = &[
    ("zh", "zh"),
    ("zh-CN", "zh"),
    ("zh_Hans", "zh"),
    ("cmn-Hans", "cmn"),
    ("en", "en"),
    ("en-US", "en"),
    ("EN-us", "en"),
    ("en_US", "en"),
    ("ja", "ja"),
    ("ja-JP", "ja"),
    ("ko", "ko"),
    ("ko-KR", "ko"),
    ("yue", "yue"),
    ("yue-Hant-HK", "yue"),
    ("ru", "ru"),
    ("pt_BR", "pt"),
    ("zhongwen", "zhongwen"),
    ("engineering", "engineering"),
    ("", ""),
];

/// **解析调用方给的语种提示** —— `zh`／`zh-CN`／`en`／`en-US`／
/// `ja`／`ko`／`yue` 都认（**BCP-47 主子标签**为准）。
///
/// ⚠️ **判不出来就返回 `None`** ⇒ ⇒ 「没有提示」与「提示不认识」
/// **不许混成中文**（那会把纯数字／纯标点的英文内容喂给中文族）。
///
/// ⚠️ **先归一再精确匹配**（[`normalize_tag`]）—— **不许前缀匹配**：
/// 「zhongwen」（拼音）会被前缀匹配当成中文 ⇒ ⇒ 英文内容被喂进中文族
/// ⇒ ⇒ **胡话**（失败长得像成功）⇒ ⇒ 归一后认不出 ⇒ ⇒ 交回检测去判。
pub fn parse_language_hint(hint: &str) -> Option<Language> {
    let h = normalize_tag(hint);
    match h.as_str() {
        "zh" | "cmn" => Some(Language::Chinese),
        "en" => Some(Language::English),
        "ja" => Some(Language::Japanese),
        "ko" => Some(Language::Korean),
        "yue" => Some(Language::Yue),
        _ => None,
    }
}

/// **这一段文本到底是什么语种** —— **检测优先，提示兜底**。
///
/// ⚠️ **TTS 用它；ASR 不用它** —— ASR 的输入是音频 ⇒ ⇒ 音频里没有语种
/// 字段 ⇒ ⇒ ASR 的语种只能来自请求提示 ⇒ ⇒ **提示优先，无提示 ⇒ 未知**。
pub fn resolve_language(text: &str, hint: Option<&str>) -> Language {
    let detected = detect_language(text);
    if detected != Language::Unknown {
        return detected;
    }
    hint.and_then(parse_language_hint).unwrap_or(Language::Unknown)
}

/// **这一族能不能处理这一种语种** —— **模态无关的同一套语义**。
///
/// ⚠️ **未知语种一律放行** —— 数字／标点／纯符号那类内容任何族都能处理
/// ⇒ ⇒ 拿「判不出」去拒它是**误拒** ⇒ ⇒ **拒的只该是「明确不匹配」**。
///
/// ⚠️ **空表放行** —— 规格缺失 ≠ 不支持 ⇒ ⇒ 不许因为「查不到」就拒
/// （那会把一个本来能处理的族误拒）⇒ ⇒ 误拒也是失败长得像成功。
pub fn supports_language(capabilities: &[Language], lang: Language) -> bool {
    if lang == Language::Unknown {
        return true;
    }
    if capabilities.is_empty() {
        return true;
    }
    capabilities.contains(&lang)
}

/// **这一族缺哪几种语种**（错误文案用）—— 纯中文族说「不会英文」。
pub fn missing_language_labels(capabilities: &[Language], lang: Language) -> Vec<&'static str> {
    capabilities
        .iter()
        .filter(|l| **l != lang)
        .map(|l| l.label())
        .collect()
}

/// **LLM 的「输出语言」指令** —— LLM 那一族的语种**不是选族**，是
/// 「**用什么语言回答**」⇒ ⇒ 一条指令，不是能力表。
///
/// ⚠️ **未知语种不给指令**（不许猜）⇒ ⇒ 模型按自己的默认走。
pub fn reply_instruction(lang: Language) -> Option<&'static str> {
    match lang {
        Language::Chinese => Some("请用中文回答。"),
        Language::English => Some("Reply in English."),
        Language::Japanese => Some("日本語で回答してください。"),
        Language::Korean => Some("한국어로 답변해 주세요."),
        Language::Yue => Some("請用粵語回答。"),
        Language::Unknown => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_english_is_english() {
        assert_eq!(
            detect_language("The tribal chieftain called for the boy."),
            Language::English
        );
    }

    #[test]
    fn plain_chinese_is_chinese() {
        assert_eq!(
            detect_language("今天天气不错，我们一起出去走走吧。"),
            Language::Chinese
        );
    }

    #[test]
    fn numbers_only_is_unknown_not_chinese() {
        // ⚠️ 「判不出」**不许**默认落中文。
        assert_eq!(detect_language("2026"), Language::Unknown);
        assert_eq!(detect_language("   "), Language::Unknown);
    }

    #[test]
    fn mixed_sentence_goes_by_relative_majority() {
        // ⚠️ 「含汉字 ⇒ 中文」会把这一句判成中文 ⇒ ⇒ 英文那半句被中文族
        // 硬合成 ⇒ ⇒ 胡话 ⇒ ⇒ 相对多数这一刀才对。
        assert_eq!(
            detect_language("请翻译成中文：hello world"),
            Language::English
        );
        assert_eq!(
            detect_language("这是一句中文，夹杂少量 English 单词"),
            Language::Chinese
        );
    }

    #[test]
    fn kana_and_hangul_are_their_own_languages() {
        assert_eq!(detect_language("こんにちは、元気ですか"), Language::Japanese);
        assert_eq!(detect_language("今日はいい天気ですね"), Language::Japanese);
        assert_eq!(detect_language("안녕하세요 반갑습니다"), Language::Korean);
    }

    #[test]
    fn script_ranges_are_exact() {
        assert!(is_cjk_ideograph('\u{20000}')); // 扩展 B
        assert!(is_cjk_ideograph('\u{3400}')); // 扩展 A
        assert!(!is_cjk_ideograph('A'));
        assert!(is_japanese_kana('\u{3042}')); // あ
        assert!(is_japanese_kana('\u{30A2}')); // ア
        assert!(!is_japanese_kana('\u{4E00}'));
        assert!(is_korean_hangul('\u{AC00}')); // 가
        assert!(!is_korean_hangul('A'));
    }

    #[test]
    fn a_hint_is_only_a_fallback_not_a_verdict() {
        assert_eq!(
            resolve_language("hello world", Some("zh-CN")),
            Language::English
        );
        assert_eq!(resolve_language("2026", Some("en")), Language::English);
        assert_eq!(resolve_language("2026", None), Language::Unknown);
    }

    #[test]
    fn hints_are_parsed_but_unknown_hints_are_not_guessed() {
        assert_eq!(parse_language_hint("zh-CN"), Some(Language::Chinese));
        assert_eq!(parse_language_hint("EN-us"), Some(Language::English));
        assert_eq!(parse_language_hint("  zh  "), Some(Language::Chinese));
        assert_eq!(parse_language_hint("ja-JP"), Some(Language::Japanese));
        assert_eq!(parse_language_hint("ko-KR"), Some(Language::Korean));
        assert_eq!(parse_language_hint("yue-Hant-HK"), Some(Language::Yue));
        assert_eq!(parse_language_hint("ru"), None);
        assert_eq!(parse_language_hint(""), None);
    }
    #[test]
    fn a_hint_is_normalized_before_it_is_matched() {
        // ⚠️ **承重**：客户端写死界面语言（zh-CN）而用户用英文问 ⇒ ⇒
        // 归一后是 "zh" ⇒ ⇒ 但**检测优先** ⇒ ⇒ 仍然英文（判据在 resolve 那条）。
        assert_eq!(normalize_tag("zh-CN"), "zh");
        assert_eq!(normalize_tag("EN-us"), "en");
        assert_eq!(normalize_tag("  zh  "), "zh");
        assert_eq!(normalize_tag("yue-Hant-HK"), "yue");
        assert_eq!(normalize_tag("pt_BR"), "pt");
        assert_eq!(normalize_tag(""), "");
    }

    #[test]
    fn a_prefix_is_not_a_language() {
        // ⚠️ **承重**：前缀匹配会把「zhongwen」（拼音）当成中文 ⇒ ⇒
        // 英文内容被喂进中文族 ⇒ ⇒ **胡话**（失败长得像成功）。
        assert_eq!(parse_language_hint("zhongwen"), None);
        assert_eq!(parse_language_hint("engineering"), None);
        assert_eq!(parse_language_hint("english"), None);
        // ⚠️ 但**真的**是语种的那种写法照旧认（不许把口子收得过头）。
        assert_eq!(parse_language_hint("en_US"), Some(Language::English));
        assert_eq!(parse_language_hint("cmn-Hans"), Some(Language::Chinese));
    }

    #[test]
    fn the_normalization_cases_are_the_ones_the_cross_repo_gate_pins() {
        // ⚠️ 这张表**跨仓闸逐字比对**（Rust ⇄ Dart）⇒ ⇒ 口径漂移即红。
        for (tag, expected) in LANGUAGE_TAG_CASES {
            assert_eq!(normalize_tag(tag).as_str(), *expected, "tag={tag}");
        }
    }

    #[test]
    fn unknown_language_is_never_rejected() {
        assert!(supports_language(&[Language::Chinese], Language::Unknown));
    }

    #[test]
    fn an_empty_capability_table_never_rejects() {
        // ⚠️ **规格缺失 ≠ 不支持** ⇒ ⇒ 空表放行。
        assert!(supports_language(&[], Language::English));
        assert_eq!(
            missing_language_labels(&[], Language::English),
            Vec::<&'static str>::new()
        );
    }

    #[test]
    fn a_mismatch_is_the_only_thing_that_gets_rejected() {
        assert!(!supports_language(&[Language::Chinese], Language::English));
        assert!(supports_language(&[Language::Chinese], Language::Chinese));
        assert_eq!(
            missing_language_labels(&[Language::Chinese], Language::English),
            vec!["中文"]
        );
    }

    #[test]
    fn the_reply_instruction_exists_only_for_known_languages() {
        assert_eq!(reply_instruction(Language::Chinese), Some("请用中文回答。"));
        assert_eq!(reply_instruction(Language::English), Some("Reply in English."));
        assert_eq!(reply_instruction(Language::Unknown), None);
    }

    #[test]
    fn the_vocabulary_has_no_duplicates_and_no_unknown() {
        // ⚠️ 词表里**不许**出现 Unknown（它不是一种语言）⇒ ⇒ 不许出现
        // 两个 id 相同的行。
        let mut ids: Vec<&'static str> = LANGUAGES.iter().filter_map(|l| l.id()).collect();
        assert!(!ids.contains(&""));
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len(), "词表里有重复 id");
        for l in LANGUAGES {
            assert_ne!(*l, Language::Unknown);
            assert!(l.id().is_some());
        }
    }
}
