use crate::model::Channel;
use crate::types::RelayFormat;

#[derive(Debug, Clone)]
pub struct RelayInfo {
    pub channel: Channel,
    pub format: RelayFormat,
    pub model: String,
}

impl RelayInfo {
    pub fn new(channel: Channel, format: RelayFormat, model: String) -> Self {
        Self {
            channel,
            format,
            model,
        }
    }

    pub fn base_url(&self) -> &str {
        if self.channel.base_url.is_empty() {
            "https://api.openai.com"
        } else {
            &self.channel.base_url
        }
    }

    pub fn api_key(&self) -> &str {
        &self.channel.key
    }
}
