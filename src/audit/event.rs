use std::fmt::{Display, Formatter, Result};

use serenity::all::{ChannelId, UserId};

pub enum Event {
    Joined {
        user: UserId,
        text: ChannelId,
        voice: ChannelId,
    },
    Moved {
        user: UserId,
        text: ChannelId,
        from: ChannelId,
        voice: ChannelId,
    },
    JoinFailed {
        user: UserId,
        text: ChannelId,
        reason: String,
    },
    Left {
        user: UserId,
        text: ChannelId,
        voice: ChannelId,
    },
    LeaveFailed {
        user: UserId,
        text: ChannelId,
    },
    Dragged {
        from: ChannelId,
        voice: ChannelId,
    },
    Disconnected {
        voice: ChannelId,
    },
    ChannelAdded {
        user: UserId,
        text: ChannelId,
    },
    ChannelRemoved {
        user: UserId,
        text: ChannelId,
    },
    LogChannelSet {
        user: UserId,
        text: ChannelId,
    },
}

impl Display for Event {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Joined { user, text, voice } => {
                write!(f, "`!join` by <@{user}> in <#{text}>: joined <#{voice}>")
            }
            Self::Moved {
                user,
                text,
                from,
                voice,
            } => write!(
                f,
                "`!join` by <@{user}> in <#{text}>: moved from <#{from}> to <#{voice}>"
            ),
            Self::JoinFailed { user, text, reason } => {
                write!(f, "`!join` by <@{user}> in <#{text}> failed: {reason}")
            }
            Self::Left { user, text, voice } => {
                write!(f, "`!leave` by <@{user}> in <#{text}>: left <#{voice}>")
            }
            Self::LeaveFailed { user, text } => write!(
                f,
                "`!leave` by <@{user}> in <#{text}> failed: not in a voice channel"
            ),
            Self::Dragged { from, voice } => {
                write!(f, "moved from <#{from}> to <#{voice}> without `!join`")
            }
            Self::Disconnected { voice } => {
                write!(f, "disconnected from <#{voice}> without `!leave`")
            }
            Self::ChannelAdded { user, text } => {
                write!(
                    f,
                    "`!addchannel` by <@{user}>: <#{text}> is now a TTS channel"
                )
            }
            Self::ChannelRemoved { user, text } => write!(
                f,
                "`!removechannel` by <@{user}>: <#{text}> is no longer a TTS channel"
            ),
            Self::LogChannelSet { user, text } => {
                write!(f, "`!logtts` by <@{user}>: the log goes to <#{text}>")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_who_did_what_and_where() {
        let user = UserId::new(1);
        let text = ChannelId::new(2);
        let voice = ChannelId::new(3);
        assert_eq!(
            Event::Joined { user, text, voice }.to_string(),
            "`!join` by <@1> in <#2>: joined <#3>"
        );
        assert_eq!(
            Event::Left { user, text, voice }.to_string(),
            "`!leave` by <@1> in <#2>: left <#3>"
        );
    }
}
