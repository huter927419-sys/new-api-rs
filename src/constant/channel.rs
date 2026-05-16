//! Channel type IDs aligned with new-api `constant/channel.go`.

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelType {
    Unknown = 0,
    OpenAI = 1,
    Anthropic = 14,
    Baidu = 15,
    Zhipu = 16,
    Ali = 17,
    Xunfei = 18,
    Tencent = 23,
    Gemini = 24,
    Moonshot = 25,
    ZhipuV4 = 26,
    MiniMax = 35,
    SunoApi = 36,
    SiliconFlow = 40,
    DeepSeek = 43,
    Ollama = 4,
    Volcengine = 45,
    Cohere = 34,
}

impl ChannelType {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::Unknown),
            1 => Some(Self::OpenAI),
            4 => Some(Self::Ollama),
            14 => Some(Self::Anthropic),
            15 => Some(Self::Baidu),
            16 => Some(Self::Zhipu),
            17 => Some(Self::Ali),
            18 => Some(Self::Xunfei),
            23 => Some(Self::Tencent),
            24 => Some(Self::Gemini),
            25 => Some(Self::Moonshot),
            26 => Some(Self::ZhipuV4),
            34 => Some(Self::Cohere),
            35 => Some(Self::MiniMax),
            36 => Some(Self::SunoApi),
            40 => Some(Self::SiliconFlow),
            43 => Some(Self::DeepSeek),
            45 => Some(Self::Volcengine),
            _ => None,
        }
    }

    pub fn is_openai_compatible(self) -> bool {
        matches!(
            self,
            Self::OpenAI
                | Self::Ollama
                | Self::DeepSeek
                | Self::Moonshot
                | Self::SiliconFlow
                | Self::Zhipu
                | Self::ZhipuV4
                | Self::Ali
                | Self::MiniMax
                | Self::Volcengine
        )
    }

    pub fn default_base_url(self) -> Option<&'static str> {
        match self {
            Self::OpenAI => Some("https://api.openai.com"),
            Self::DeepSeek => Some("https://api.deepseek.com"),
            Self::Moonshot => Some("https://api.moonshot.cn"),
            Self::SiliconFlow => Some("https://api.siliconflow.cn"),
            Self::Zhipu | Self::ZhipuV4 => Some("https://open.bigmodel.cn/api/paas/v4"),
            Self::Ali => Some("https://dashscope.aliyuncs.com/compatible-mode/v1"),
            Self::MiniMax => Some("https://api.minimax.chat/v1"),
            Self::Ollama => Some("http://127.0.0.1:11434"),
            _ => None,
        }
    }
}
