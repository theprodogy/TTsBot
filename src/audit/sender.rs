use serenity::all::{ChannelId, Context, CreateAllowedMentions, CreateMessage, GuildId};

use super::Event;

pub struct Audit {
    channel: Option<ChannelId>,
}

impl Audit {
    pub const fn new(channel: Option<ChannelId>) -> Self {
        Self { channel }
    }

    pub async fn send(&self, ctx: &Context, guild: GuildId, event: &Event) {
        println!("[server {guild}] {event}");
        let Some(channel) = self.channel else {
            return;
        };
        let same_server = ctx
            .cache
            .guild(guild)
            .is_some_and(|guild| guild.channels.contains_key(&channel));
        if !same_server {
            return;
        }
        let message = CreateMessage::new()
            .content(event.to_string())
            .allowed_mentions(CreateAllowedMentions::new());
        if let Err(error) = channel.send_message(&ctx.http, message).await {
            eprintln!("could not write to the log channel: {error}");
        }
    }
}
