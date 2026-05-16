pub mod channel;
pub mod relay_info;
pub mod sse;
pub mod stream_usage;

pub use relay_info::RelayInfo;

use crate::constant::channel::ChannelType;
use crate::relay::channel::baidu::BaiduAdaptor;
use crate::relay::channel::openai_compat::OpenAiCompatAdaptor;
use crate::relay::channel::xunfei::XunfeiAdaptor;

pub fn get_adaptor(channel_type: i32) -> Option<Box<dyn channel::Adaptor>> {
    let Some(t) = ChannelType::from_i32(channel_type) else {
        return None;
    };

    match t {
        ChannelType::Baidu => Some(Box::new(BaiduAdaptor)),
        ChannelType::Xunfei => Some(Box::new(XunfeiAdaptor)),
        _ if t.is_openai_compatible() || matches!(t, ChannelType::Anthropic | ChannelType::Gemini) => {
            Some(Box::new(OpenAiCompatAdaptor::new(t)))
        }
        _ => None,
    }
}
