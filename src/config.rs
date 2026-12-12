use std::{env, num::NonZeroU64, path::PathBuf};

use serenity::all::ChannelId;

pub struct Config {
    pub token: String,
    pub log_channel: Option<ChannelId>,
    pub language: String,
    pub folder: PathBuf,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        Self::parse(|name| env::var(name).ok())
    }

    fn parse(read: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let value = |name| {
            read(name)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
        };
        let token = value("DISCORD_TOKEN")
            .ok_or("DISCORD_TOKEN is missing, copy .env.example to .env and fill it in")?;
        let log_channel = value("LOG_CHANNEL_ID")
            .map(|id| id.parse::<NonZeroU64>())
            .transpose()
            .map_err(|_| "LOG_CHANNEL_ID must be a channel ID, numbers only")?
            .map(|id| ChannelId::new(id.get()));
        let language = value("TTS_LANGUAGE").unwrap_or_else(|| "en-GB".to_owned());
        let folder = value("RAILWAY_VOLUME_MOUNT_PATH")
            .or_else(|| value("DATA_DIR"))
            .unwrap_or_else(|| "data".to_owned())
            .into();
        Ok(Self {
            token,
            log_channel,
            language,
            folder,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(token: &str, log_channel: &str) -> Result<Config, String> {
        Config::parse(|name| match name {
            "DISCORD_TOKEN" => Some(token.to_owned()),
            "LOG_CHANNEL_ID" => Some(log_channel.to_owned()),
            _ => None,
        })
    }

    #[test]
    fn token_is_required() {
        assert!(Config::parse(|_| None).is_err());
        assert!(parse("  ", "").is_err());
    }

    #[test]
    fn log_channel_is_optional() {
        let config = parse(" token ", "").unwrap();
        assert_eq!(config.token, "token");
        assert_eq!(config.log_channel, None);
        assert_eq!(config.language, "en-GB");
    }

    #[test]
    fn an_attached_volume_wins_over_the_default_folder() {
        let folder = |volume: Option<&str>| {
            let config = Config::parse(|name| match name {
                "DISCORD_TOKEN" => Some("token".to_owned()),
                "RAILWAY_VOLUME_MOUNT_PATH" => volume.map(str::to_owned),
                "DATA_DIR" => Some("/data".to_owned()),
                _ => None,
            });
            config.unwrap().folder
        };
        assert_eq!(folder(Some("/volume")), PathBuf::from("/volume"));
        assert_eq!(folder(None), PathBuf::from("/data"));
    }

    #[test]
    fn log_channel_must_be_an_id() {
        let config = parse("token", "42").unwrap();
        assert_eq!(config.log_channel, Some(ChannelId::new(42)));
        assert!(parse("token", "0").is_err());
        assert!(parse("token", "#logs").is_err());
    }
}
