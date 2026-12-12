use serenity::all::{Context, GuildId, Message};

use super::reply::reply;
use crate::{audit::Event, bot::Bot};

pub async fn leave(bot: &Bot, ctx: &Context, msg: &Message, guild: GuildId) {
    let user = msg.author.id;
    let text = msg.channel_id;
    let Some(session) = bot.sessions.end(guild) else {
        reply(ctx, msg, "I am not in a voice channel.").await;
        let event = Event::LeaveFailed { user, text };
        bot.audit.send(ctx, guild, &event).await;
        return;
    };
    if let Some(call) = bot.calls.get(guild) {
        call.lock().await.queue().stop();
    }
    if let Err(error) = bot.calls.remove(guild).await {
        eprintln!("could not leave cleanly: {error}");
    }
    let voice = session.voice;
    reply(ctx, msg, &format!("Left <#{voice}>.")).await;
    let event = Event::Left { user, text, voice };
    bot.audit.send(ctx, guild, &event).await;
}
