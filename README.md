<p align="center">
  <img src="assets/logo.png" alt="TTsBot logo" width="200">
</p>

# TTsBot

A free, open source alternative to hosted text-to-speech bots like TTS Bot. It reads a Discord text channel out loud in voice, using the female Google Translate voice.

[![CI](https://github.com/theprodogy/TTsBot/actions/workflows/ci.yml/badge.svg)](https://github.com/theprodogy/TTsBot/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Type `!join` while you're in a voice channel and the bot joins you. It then reads every message in that text channel, plus any TTS channels you've added, until someone types `!leave`. You host it yourself with your own bot token, so there is no premium tier and nothing to pay for. It can also write every join and leave to a log channel.

It's written in Rust with [serenity](https://github.com/serenity-rs/serenity) and [songbird](https://github.com/serenity-rs/songbird). Songbird handles the end-to-end encryption Discord now requires for voice.

> [!IMPORTANT]
> Every message the bot reads is sent to Google to be turned into speech. Tell the people on your server. The bot uses the same unofficial address as the Google Translate website, so Google can rate limit or change it at any time.

## Contents

- [Create the bot on Discord](#create-the-bot-on-discord)
- [Settings](#settings)
- [Run it](#run-it): [Railway](#railway), [Docker](#docker), [Linux](#linux-without-docker), [Windows](#windows)
- [Usage](#usage)
- [Updating](#updating)
- [Troubleshooting](#troubleshooting)
- [Building and testing](#building-and-testing)
- [Contributing](#contributing)
- [Credits](#credits)
- [License](#license)

## Create the bot on Discord

1. Open the [Discord Developer Portal](https://discord.com/developers/applications) and click **New Application**.
2. On the **Bot** page, turn on **Message Content Intent** and save. Without it the bot can't start.
3. On the same page, click **Reset Token** and copy the token. Anyone who has it controls your bot, so never post or commit it.
4. On the **General Information** page, copy the **Application ID**. Put it into this link in place of `YOUR_APP_ID`, then open the link to invite the bot:

   ```text
   https://discord.com/oauth2/authorize?client_id=YOUR_APP_ID&scope=bot&permissions=3214336
   ```

The link asks for View Channels, Send Messages, Read Message History, Connect and Speak.

Once the bot is online, type `!logtts` in the channel that should get the log. The bot needs View Channel and Send Messages there.

## Settings

The bot reads its settings from a file called `.env`. The steps below create it from `.env.example`. On Railway you enter them as variables instead.

| Setting | Required | What it does |
|---|---|---|
| `DISCORD_TOKEN` | yes | Your bot token |
| `LOG_CHANNEL_ID` | no | Log channel to use until someone types `!logtts` |
| `TTS_LANGUAGE` | no | Google Translate voice, such as `en-GB`, `en-US`, `en-AU`, `de` or `fr`. Default is `en-GB`. Plain `en` changes accent with the location of your server |
| `DATA_DIR` | no | Folder for the saved TTS and log channels. Default is `data`. A Railway volume is used automatically |

## Run it

### Railway

[Railway](https://railway.com) runs the bot for you, so your own PC can stay off. Railway charges for usage, so check its [pricing](https://railway.com/pricing) first. [`railway.json`](railway.json) holds the build and restart settings.

1. [Fork this repo](https://github.com/theprodogy/TTsBot/fork), unless it's your own.
2. On Railway, create a new project, choose to deploy from a GitHub repo and pick your fork.
3. Open the service's **Variables** tab and add `DISCORD_TOKEN`. Add `TTS_LANGUAGE` if you want another voice.
4. Add a volume, so the bot remembers its TTS and log channels: right-click the project canvas, create a volume for the bot's service and use `/data` as the mount path. Then add the variable `RAILWAY_RUN_UID` with the value `0`, which lets the bot write to it.
5. Deploy the changes. The first build takes a few minutes. The deploy log should then show `logged in as` and your bot's name.

The bot isn't a website, so it needs no domain, port or health check. Keep it at one replica, because a second one would answer every command twice. Leave **Static Outbound IPs** off: Railway blocks the UDP traffic Discord voice needs when they're on.

### Docker

You need [Git](https://git-scm.com/downloads) and [Docker](https://docs.docker.com/get-started/get-docker/) with Compose.

```sh
git clone https://github.com/theprodogy/TTsBot.git
cd TTsBot
cp .env.example .env
```

Fill in `.env`, then start the bot:

```sh
docker compose up -d --build
```

`docker compose logs -f` should show `logged in as` and your bot's name. `docker compose down` stops it. It restarts by itself after a crash or reboot.

### Linux without Docker

These commands are for Debian and Ubuntu. Install the build tools and [Rust](https://rustup.rs) 1.88 or newer:

```sh
sudo apt install -y git curl build-essential cmake
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Open a new terminal, then get the bot:

```sh
git clone https://github.com/theprodogy/TTsBot.git
cd TTsBot
cp .env.example .env
```

Fill in `.env` and start it:

```sh
cargo run --release
```

To keep it running after you log out, create `/etc/systemd/system/ttsbot.service`. Change `YOUR_USER` and the paths to match your system:

```ini
[Unit]
Description=TTsBot
After=network-online.target
Wants=network-online.target

[Service]
User=YOUR_USER
WorkingDirectory=/home/YOUR_USER/TTsBot
ExecStart=/home/YOUR_USER/TTsBot/target/release/ttsbot
Restart=on-failure
RestartSec=10

[Install]
WantedBy=multi-user.target
```

```sh
sudo systemctl enable --now ttsbot
journalctl -u ttsbot -f
```

### Windows

1. Install [Git](https://git-scm.com/downloads), [CMake](https://cmake.org/download/) and [Rust](https://rustup.rs). When the Rust installer offers to install the Visual Studio C++ build tools, accept.
2. Open a new PowerShell window and run:

   ```powershell
   git clone https://github.com/theprodogy/TTsBot.git
   cd TTsBot
   Copy-Item .env.example .env
   notepad .env
   ```

3. Fill in the file, save it and start the bot:

   ```powershell
   cargo run --release
   ```

The bot runs until you close the window or press Ctrl+C.

## Usage

| Command | What it does |
|---|---|
| `!join` | Joins your voice channel and starts reading this text channel. Use it again elsewhere to move the bot |
| `!leave` | Stops talking and leaves |
| `!addchannel` | Makes this text channel a TTS channel. The bot reads all TTS channels whenever it's in voice |
| `!removechannel` | Stops this from being a TTS channel |
| `!logtts` | Sends the log to this channel |

Anyone who can write in a channel the bot sees can use `!join` and `!leave`. The other three need the Manage Server permission. TTS and log channels are saved separately for each server.

When someone new starts talking, the bot says their name first, as in "Alex said: hello". It doesn't repeat the name until another person writes something.

The bot skips other bots and anything starting with `!`. Links are read as "link", custom emoji by their name, and code blocks are left out. It reads the first 400 characters of a message.

The log channel gets lines like these, with clickable names:

```text
!join by @alex in #general: joined Lounge
!leave by @sam in #general: left Lounge
!join by @kim in #general failed: not in a voice channel
disconnected from Lounge without !leave
!addchannel by @alex: #tts is now a TTS channel
```

Everything in the log also shows up in the bot's console.

## Updating

On Railway, sync your fork on GitHub and Railway deploys the new version.

With Docker:

```sh
git pull
docker compose up -d --build
```

Without Docker, stop the bot, then run `git pull` and `cargo build --release`, and start it again.

## Troubleshooting

| Problem | Fix |
|---|---|
| `DISCORD_TOKEN is missing` | Create `.env` in the folder you start the bot from and fill in the token. On Railway, add it under **Variables** and deploy |
| `Disallowed gateway intents` or similar | Turn on **Message Content Intent** in the Developer Portal |
| The bot ignores `!join` | Give it View Channel and Send Messages in that text channel |
| "I could not join that voice channel" | Give it Connect and Speak in that voice channel. Your host must also allow outgoing UDP. On Railway, turn off Static Outbound IPs |
| It joins but says nothing | Check the console. `Google did not return speech` means Google is blocking or limiting your server's IP address, or `TTS_LANGUAGE` is wrong |
| Nothing arrives in the log channel | Type `!logtts` there and check the bot's permissions |
| The bot forgets its channels after a deploy | Add a volume as described under [Railway](#railway) |
| "I could not save that" | The bot can't write to its data folder. On Railway, set `RAILWAY_RUN_UID` to `0` |
| The build fails at `libopus_sys` | Install CMake and a C compiler. On Windows, also clone into a short path such as `C:\TTsBot` |

## Building and testing

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`cargo test -- --ignored` also requests real speech from Google and checks that songbird can play it.

## Contributing

Bug reports and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Credits

Made by [revsies](https://github.com/theprodogy). Thanks to the serenity and songbird projects. The voice belongs to Google, and this project has no connection to Google, Discord or TTS Bot.

## License

[MIT](LICENSE)
