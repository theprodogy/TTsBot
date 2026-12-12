use serenity::all::{Context, Message};

pub async fn reply(ctx: &Context, msg: &Message, text: &str) {
    if let Err(error) = msg.reply(ctx, text).await {
        eprintln!("could not reply: {error}");
    }
}
