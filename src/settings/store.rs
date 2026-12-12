use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

use serenity::all::GuildId;

use super::Server;

type Servers = HashMap<GuildId, Server>;

pub struct Settings {
    file: PathBuf,
    servers: Mutex<Servers>,
}

impl Settings {
    pub fn load(folder: &Path) -> io::Result<Self> {
        let file = folder.join("settings.json");
        let servers = match fs::read(&file) {
            Ok(saved) => serde_json::from_slice(&saved)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Servers::new(),
            Err(error) => return Err(error),
        };
        Ok(Self {
            file,
            servers: Mutex::new(servers),
        })
    }

    fn servers(&self) -> MutexGuard<'_, Servers> {
        self.servers.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn get(&self, guild: GuildId) -> Server {
        self.servers().get(&guild).cloned().unwrap_or_default()
    }

    pub fn update(&self, guild: GuildId, change: impl FnOnce(&mut Server)) -> io::Result<()> {
        let mut servers = self.servers();
        let mut changed = servers.clone();
        change(changed.entry(guild).or_default());
        self.save(&changed)?;
        *servers = changed;
        Ok(())
    }

    fn save(&self, servers: &Servers) -> io::Result<()> {
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        let draft = self.file.with_extension("json.new");
        fs::write(&draft, serde_json::to_vec_pretty(servers)?)?;
        fs::rename(draft, &self.file)
    }
}

#[cfg(test)]
mod tests {
    use serenity::all::ChannelId;

    use super::*;

    const GUILD: GuildId = GuildId::new(1);

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("ttsbot-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn settings_survive_a_restart() {
        let folder = folder("restart");
        let settings = Settings::load(&folder).unwrap();
        for channel in [2, 3, 2] {
            settings
                .update(GUILD, |server| {
                    server.tts_channels.insert(ChannelId::new(channel));
                })
                .unwrap();
        }
        settings
            .update(GUILD, |server| server.log_channel = Some(ChannelId::new(4)))
            .unwrap();

        let reloaded = Settings::load(&folder).unwrap().get(GUILD);
        assert_eq!(reloaded, settings.get(GUILD));
        assert_eq!(reloaded.tts_channels.len(), 2);
        assert_eq!(reloaded.log_channel, Some(ChannelId::new(4)));
        assert_eq!(settings.get(GuildId::new(9)), Server::default());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_damaged_file_is_reported_and_kept() {
        let folder = folder("damaged");
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("settings.json");
        fs::write(&file, "{ broken").unwrap();
        assert!(Settings::load(&folder).is_err());
        assert_eq!(fs::read_to_string(file).unwrap(), "{ broken");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_failed_save_changes_nothing() {
        let folder = folder("failed");
        fs::write(&folder, "a file, not a folder").unwrap();
        let settings = Settings {
            file: folder.join("settings.json"),
            servers: Mutex::default(),
        };
        let change = |server: &mut Server| server.log_channel = Some(ChannelId::new(4));
        assert!(settings.update(GUILD, change).is_err());
        assert_eq!(settings.get(GUILD), Server::default());
        fs::remove_file(folder).unwrap();
    }
}
