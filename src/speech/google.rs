use std::time::Duration;

use reqwest::Client;

const ENDPOINT: &str = "https://translate.google.com/translate_tts";
const TIMEOUT: Duration = Duration::from_secs(10);

pub struct GoogleVoice {
    client: Client,
    language: String,
}

impl GoogleVoice {
    pub fn new(language: String) -> reqwest::Result<Self> {
        let client = Client::builder().timeout(TIMEOUT).build()?;
        Ok(Self { client, language })
    }

    pub async fn speak(&self, text: &str) -> reqwest::Result<Vec<u8>> {
        let query = [
            ("ie", "UTF-8"),
            ("client", "tw-ob"),
            ("tl", self.language.as_str()),
            ("q", text),
        ];
        let response = self
            .client
            .get(ENDPOINT)
            .query(&query)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(reqwest::Error::without_url)?;
        let audio = response
            .bytes()
            .await
            .map_err(reqwest::Error::without_url)?;
        Ok(audio.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use songbird::input::codecs;

    use super::*;
    use crate::speech::decode;

    #[tokio::test]
    #[ignore = "needs internet access"]
    async fn returns_audio_songbird_can_play() {
        let voice = GoogleVoice::new("en-GB".to_owned()).unwrap();
        let audio = voice.speak("Hello there, how are you?").await.unwrap();
        let input = decode(audio)
            .unwrap()
            .make_playable_async(codecs::get_codec_registry(), codecs::get_probe())
            .await
            .unwrap();
        assert!(input.is_playable());
    }
}
