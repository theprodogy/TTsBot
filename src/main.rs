mod audit;
mod bot;
mod commands;
mod config;
mod settings;
mod speech;

use std::{env, process::ExitCode, sync::Arc};

use audit::Audit;
use bot::Bot;
use config::Config;
use serenity::all::{Client, GatewayIntents};
use settings::Settings;
use songbird::Songbird;
use speech::GoogleVoice;

type Error = Box<dyn std::error::Error + Send + Sync>;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Error> {
    if let Err(error) = dotenvy::dotenv()
        && !error.not_found()
    {
        return Err("the .env file could not be read, check it against .env.example".into());
    }
    let config = Config::from_env()?;
    let settings = Settings::load(&config.folder)
        .map_err(|error| format!("could not read {}: {error}", config.folder.display()))?;
    let settings = Arc::new(settings);
    if env::var_os("RAILWAY_ENVIRONMENT_ID").is_some()
        && env::var_os("RAILWAY_VOLUME_MOUNT_PATH").is_none()
    {
        eprintln!("no volume attached, the next deploy forgets all TTS and log channels");
    }
    let calls = Songbird::serenity();
    let bot = Bot::new(
        Arc::clone(&calls),
        Audit::new(config.log_channel, Arc::clone(&settings)),
        GoogleVoice::new(config.language)?,
        settings,
    );
    let intents = GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::GUILD_VOICE_STATES
        | GatewayIntents::MESSAGE_CONTENT;
    let builder = Client::builder(&config.token, intents).event_handler(bot);
    let mut client = songbird::serenity::register_with(builder, calls).await?;

    let shards = Arc::clone(&client.shard_manager);
    tokio::spawn(async move {
        stop_signal().await;
        println!("shutting down");
        shards.shutdown_all().await;
    });
    client.start().await?;
    Ok(())
}

#[cfg(unix)]
async fn stop_signal() {
    use tokio::signal::unix::{SignalKind, signal};
    if let Ok(mut terminate) = signal(SignalKind::terminate()) {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = terminate.recv() => {}
        }
    } else {
        let _ = tokio::signal::ctrl_c().await;
    }
}

#[cfg(not(unix))]
async fn stop_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
