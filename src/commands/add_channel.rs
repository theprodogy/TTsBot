use serenity::all::{Context, GuildId, Message};

use super::{change::change, manager::is_manager, reply::reply};
use crate::{audit::Event, bot::Bot};

pub async fn add_channel(bot: &Bot, ctx: &Context, msg: &Message, guild: GuildId) {
    if !is_manager(ctx, msg, guild).await {
        return;
    }
    let user = msg.author.id;
    let text = msg.channel_id;
    if bot.settings.get(guild).tts_channels.contains(&text) {
        reply(ctx, msg, "This is already a TTS channel.").await;
        return;
    }
    let saved = change(bot, ctx, msg, guild, |server| {
        server.tts_channels.insert(text);
    });
    if saved.await {
        let answer = format!("<#{text}> is now a TTS channel. I read it whenever I'm in voice.");
        reply(ctx, msg, &answer).await;
        let event = Event::ChannelAdded { user, text };
        bot.audit.send(ctx, guild, &event).await;
    }
}
