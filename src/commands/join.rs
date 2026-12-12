use serenity::all::{Context, GuildId, Message};

use super::reply::reply;
use crate::{audit::Event, bot::Bot};

pub async fn join(bot: &Bot, ctx: &Context, msg: &Message, guild: GuildId) {
    let user = msg.author.id;
    let text = msg.channel_id;
    let voice = ctx
        .cache
        .guild(guild)
        .and_then(|guild| guild.voice_states.get(&user)?.channel_id);
    let Some(voice) = voice else {
        reply(ctx, msg, "Join a voice channel first, then type `!join`.").await;
        let reason = "not in a voice channel".to_owned();
        let event = Event::JoinFailed { user, text, reason };
        bot.audit.send(ctx, guild, &event).await;
        return;
    };

    let before = bot.sessions.get(guild);
    let event = match bot.calls.join(guild, voice).await {
        Ok(call) => {
            {
                let mut call = call.lock().await;
                let _ = call.deafen(true).await;
                call.queue().stop();
                bot.sessions.start(guild, text, voice);
            }
            let answer = format!(
                "Joined <#{voice}>. I read this channel and all TTS channels until `!leave`."
            );
            reply(ctx, msg, &answer).await;
            match before {
                Some(before) if before.voice != voice => Event::Moved {
                    user,
                    text,
                    from: before.voice,
                    voice,
                },
                _ => Event::Joined { user, text, voice },
            }
        }
        Err(error) => {
            bot.sessions.end(guild);
            let _ = bot.calls.remove(guild).await;
            let answer = "I could not join that voice channel. Check that I have the Connect and Speak permissions.";
            reply(ctx, msg, answer).await;
            Event::JoinFailed {
                user,
                text,
                reason: error.to_string(),
            }
        }
    };
    bot.audit.send(ctx, guild, &event).await;
}
