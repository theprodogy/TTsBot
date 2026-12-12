use serenity::all::{Context, GuildId, Message};

use super::{change::change, manager::is_manager, reply::reply};
use crate::{audit::Event, bot::Bot};

pub async fn log_channel(bot: &Bot, ctx: &Context, msg: &Message, guild: GuildId) {
    if !is_manager(ctx, msg, guild).await {
        return;
    }
    let user = msg.author.id;
    let text = msg.channel_id;
    let saved = change(bot, ctx, msg, guild, |server| {
        server.log_channel = Some(text);
    });
    if saved.await {
        reply(ctx, msg, &format!("I now write my log to <#{text}>.")).await;
        let event = Event::LogChannelSet { user, text };
        bot.audit.send(ctx, guild, &event).await;
    }
}
