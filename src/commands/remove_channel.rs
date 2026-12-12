use serenity::all::{Context, GuildId, Message};

use super::{change::change, manager::is_manager, reply::reply};
use crate::{audit::Event, bot::Bot};

pub async fn remove_channel(bot: &Bot, ctx: &Context, msg: &Message, guild: GuildId) {
    if !is_manager(ctx, msg, guild).await {
        return;
    }
    let user = msg.author.id;
    let text = msg.channel_id;
    if !bot.settings.get(guild).tts_channels.contains(&text) {
        reply(ctx, msg, "This is not a TTS channel.").await;
        return;
    }
    let saved = change(bot, ctx, msg, guild, |server| {
        server.tts_channels.remove(&text);
    });
    if saved.await {
        reply(ctx, msg, &format!("<#{text}> is no longer a TTS channel.")).await;
        let event = Event::ChannelRemoved { user, text };
        bot.audit.send(ctx, guild, &event).await;
    }
}
