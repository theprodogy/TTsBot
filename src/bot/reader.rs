use serenity::{
    all::{Context, GuildId, Message},
    utils::{ContentSafeOptions, content_safe},
};
use songbird::input::Input;

use super::{Bot, sessions::Session};
use crate::speech::{announce, clean, decode, split};

const MAX_QUEUED: usize = 20;

#[expect(deprecated)]
pub async fn read(bot: &Bot, ctx: &Context, msg: &Message, guild: GuildId) {
    let Some(session) = bot.sessions.get(guild) else {
        return;
    };
    let channel = msg.channel_id;
    if session.text != channel && !bot.settings.get(guild).tts_channels.contains(&channel) {
        return;
    }
    let options = ContentSafeOptions::new()
        .display_as_member_from(guild)
        .show_discriminator(false);
    let text = content_safe(&ctx.cache, &msg.content, &options, &msg.mentions);
    let Some(text) = clean(&text) else {
        return;
    };

    let _turn = bot.turn.lock().await;
    let user = msg.author.id;
    let text = if bot.sessions.is_speaker(guild, user) {
        text
    } else {
        let nick = msg
            .member
            .as_ref()
            .and_then(|member| member.nick.as_deref());
        let name = nick.unwrap_or_else(|| msg.author.display_name());
        announce([name, &msg.author.name], &text)
    };
    for part in split(&text) {
        if !bot.sessions.is_current(guild, session.id) {
            return;
        }
        match bot.voice.speak(&part).await {
            Ok(mp3) => {
                let audio = match decode(mp3) {
                    Ok(audio) => audio,
                    Err(error) => {
                        eprintln!("could not decode the speech: {error}");
                        return;
                    }
                };
                if !play(bot, guild, session, audio).await {
                    return;
                }
                bot.sessions.set_speaker(guild, user);
            }
            Err(error) => {
                eprintln!("Google did not return speech: {error}");
                return;
            }
        }
    }
}

async fn play(bot: &Bot, guild: GuildId, session: Session, audio: Input) -> bool {
    let Some(call) = bot.calls.get(guild) else {
        return false;
    };
    let mut call = call.lock().await;
    if !bot.sessions.is_current(guild, session.id) {
        return false;
    }
    if call.queue().len() >= MAX_QUEUED {
        eprintln!("[server {guild}] too many messages waiting, skipped one");
        return false;
    }
    call.enqueue_input(audio).await;
    true
}
