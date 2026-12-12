use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serenity::all::ChannelId;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Server {
    pub tts_channels: BTreeSet<ChannelId>,
    pub log_channel: Option<ChannelId>,
}
