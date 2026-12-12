use std::sync::Arc;

use serenity::all::{ChannelId, Context, CreateAllowedMentions, CreateMessage, GuildId};

use super::Event;
use crate::settings::Settings;

pub struct Audit {
    default_channel: Option<ChannelId>,
    settings: Arc<Settings>,
}

impl Audit {
    pub const fn new(default_channel: Option<ChannelId>, settings: Arc<Settings>) -> Self {
        Self {
            default_channel,
            settings,
        }
    }

    fn channel(&self, ctx: &Context, guild: GuildId) -> Option<ChannelId> {
        if let Some(channel) = self.settings.get(guild).log_channel {
            return Some(channel);
        }
        let channel = self.default_channel?;
        let server = ctx.cache.guild(guild)?;
        server.channels.contains_key(&channel).then_some(channel)
    }

    pub async fn send(&self, ctx: &Context, guild: GuildId, event: &Event) {
        println!("[server {guild}] {event}");
        let Some(channel) = self.channel(ctx, guild) else {
            return;
        };
        let message = CreateMessage::new()
            .content(event.to_string())
            .allowed_mentions(CreateAllowedMentions::new());
        if let Err(error) = channel.send_message(&ctx.http, message).await {
            eprintln!("could not write to the log channel: {error}");
        }
    }
}
