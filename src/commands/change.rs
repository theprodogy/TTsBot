use serenity::all::{Context, GuildId, Message};

use super::reply::reply;
use crate::{bot::Bot, settings::Server};

pub async fn change(
    bot: &Bot,
    ctx: &Context,
    msg: &Message,
    guild: GuildId,
    edit: impl FnOnce(&mut Server),
) -> bool {
    let Err(error) = bot.settings.update(guild, edit) else {
        return true;
    };
    eprintln!("could not save the settings: {error}");
    let answer = "I could not save that. The host needs to check my console.";
    reply(ctx, msg, answer).await;
    false
}
