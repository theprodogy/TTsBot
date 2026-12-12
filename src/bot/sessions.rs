use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

use serenity::all::{ChannelId, GuildId, UserId};

#[derive(Clone, Copy)]
pub struct Session {
    pub id: u64,
    pub text: ChannelId,
    pub voice: ChannelId,
    pub speaker: Option<UserId>,
}

#[derive(Default)]
struct State {
    last_id: u64,
    active: HashMap<GuildId, Session>,
}

#[derive(Default)]
pub struct Sessions(Mutex<State>);

impl Sessions {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn start(&self, guild: GuildId, text: ChannelId, voice: ChannelId) {
        let mut state = self.state();
        state.last_id += 1;
        let id = state.last_id;
        let session = Session {
            id,
            text,
            voice,
            speaker: None,
        };
        state.active.insert(guild, session);
    }

    pub fn get(&self, guild: GuildId) -> Option<Session> {
        self.state().active.get(&guild).copied()
    }

    pub fn end(&self, guild: GuildId) -> Option<Session> {
        self.state().active.remove(&guild)
    }

    pub fn set_voice(&self, guild: GuildId, voice: ChannelId) {
        if let Some(session) = self.state().active.get_mut(&guild) {
            session.voice = voice;
        }
    }

    pub fn set_speaker(&self, guild: GuildId, speaker: UserId) {
        if let Some(session) = self.state().active.get_mut(&guild) {
            session.speaker = Some(speaker);
        }
    }

    pub fn is_speaker(&self, guild: GuildId, user: UserId) -> bool {
        self.get(guild)
            .is_some_and(|session| session.speaker == Some(user))
    }

    pub fn is_current(&self, guild: GuildId, id: u64) -> bool {
        self.get(guild).is_some_and(|session| session.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUILD: GuildId = GuildId::new(1);
    const TEXT: ChannelId = ChannelId::new(2);
    const VOICE: ChannelId = ChannelId::new(3);

    #[test]
    fn leaving_and_rejoining_makes_old_speech_stale() {
        let sessions = Sessions::default();
        sessions.start(GUILD, TEXT, VOICE);
        let first = sessions.get(GUILD).unwrap().id;
        assert!(sessions.is_current(GUILD, first));
        sessions.end(GUILD);
        assert!(!sessions.is_current(GUILD, first));
        sessions.start(GUILD, TEXT, VOICE);
        assert!(!sessions.is_current(GUILD, first));
    }

    #[test]
    fn only_the_latest_speaker_is_remembered_until_rejoining() {
        let (alex, sam) = (UserId::new(4), UserId::new(5));
        let sessions = Sessions::default();
        sessions.start(GUILD, TEXT, VOICE);
        assert!(!sessions.is_speaker(GUILD, alex));
        sessions.set_speaker(GUILD, alex);
        assert!(sessions.is_speaker(GUILD, alex));
        sessions.set_speaker(GUILD, sam);
        assert!(!sessions.is_speaker(GUILD, alex));
        sessions.start(GUILD, TEXT, VOICE);
        assert!(!sessions.is_speaker(GUILD, sam));
    }

    #[test]
    fn being_moved_keeps_the_session() {
        let sessions = Sessions::default();
        sessions.start(GUILD, TEXT, VOICE);
        let id = sessions.get(GUILD).unwrap().id;
        sessions.set_voice(GUILD, TEXT);
        assert!(sessions.is_current(GUILD, id));
        assert_eq!(sessions.get(GUILD).unwrap().voice, TEXT);
    }
}
