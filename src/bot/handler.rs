use std::sync::Arc;

use serenity::all::{Context, EventHandler, Message, Ready, VoiceState};
use songbird::Songbird;
use tokio::sync::Mutex;

use super::{reader, sessions::Sessions};
use crate::{
    audit::{Audit, Event},
    commands,
    speech::GoogleVoice,
};

pub struct Bot {
    pub calls: Arc<Songbird>,
    pub sessions: Sessions,
    pub audit: Audit,
    pub voice: GoogleVoice,
    pub turn: Mutex<()>,
    gate: Mutex<()>,
}

impl Bot {
    pub fn new(calls: Arc<Songbird>, audit: Audit, voice: GoogleVoice) -> Self {
        Self {
            calls,
            sessions: Sessions::default(),
            audit,
            voice,
            turn: Mutex::default(),
            gate: Mutex::default(),
        }
    }
}

#[serenity::async_trait]
impl EventHandler for Bot {
    async fn ready(&self, _: Context, ready: Ready) {
        println!("logged in as {}", ready.user.name);
    }

    async fn message(&self, ctx: Context, msg: Message) {
        let Some(guild) = msg.guild_id else {
            return;
        };
        if msg.author.bot {
            return;
        }
        if !msg.content.starts_with('!') {
            reader::read(self, &ctx, &msg, guild).await;
            return;
        }
        let command = msg.content.split_whitespace().next().unwrap_or_default();
        if command.eq_ignore_ascii_case("!join") {
            let _gate = self.gate.lock().await;
            commands::join(self, &ctx, &msg, guild).await;
        } else if command.eq_ignore_ascii_case("!leave") {
            let _gate = self.gate.lock().await;
            commands::leave(self, &ctx, &msg, guild).await;
        }
    }

    async fn voice_state_update(&self, ctx: Context, _: Option<VoiceState>, new: VoiceState) {
        let Some(guild) = new.guild_id else {
            return;
        };
        if new.user_id != ctx.cache.current_user().id {
            return;
        }
        let _gate = self.gate.lock().await;
        let Some(session) = self.sessions.get(guild) else {
            return;
        };
        let live = ctx
            .cache
            .guild(guild)
            .and_then(|guild| guild.voice_states.get(&new.user_id)?.channel_id);
        let from = session.voice;
        let event = match live {
            Some(voice) if voice == from => return,
            Some(voice) => {
                self.sessions.set_voice(guild, voice);
                Event::Dragged { from, voice }
            }
            None => {
                self.sessions.end(guild);
                let _ = self.calls.remove(guild).await;
                Event::Disconnected { voice: from }
            }
        };
        self.audit.send(&ctx, guild, &event).await;
    }
}
