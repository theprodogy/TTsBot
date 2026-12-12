use std::io::{Cursor, ErrorKind};

use songbird::input::{Input, RawAdapter};
use symphonia::core::{
    audio::SampleBuffer,
    errors::{Error, Result},
    formats::FormatReader,
    io::MediaSourceStream,
};
use symphonia::default::{codecs::MpaDecoder, formats::MpaReader};

use super::{brighten::brighten, upsample::upsample};

pub fn decode(mp3: Vec<u8>) -> Result<Input> {
    let (samples, rate) = samples(mp3)?;
    let rate = rate * 2;
    let mut samples = upsample(&samples);
    brighten(&mut samples, rate);
    let bytes: Vec<u8> = samples.into_iter().flat_map(f32::to_le_bytes).collect();
    Ok(RawAdapter::new(Cursor::new(bytes), rate, 1).into())
}

fn samples(mp3: Vec<u8>) -> Result<(Vec<f32>, u32)> {
    use symphonia::core::codecs::Decoder;

    let source = MediaSourceStream::new(Box::new(Cursor::new(mp3)), Default::default());
    let mut reader = MpaReader::try_new(source, &Default::default())?;
    let track = reader
        .default_track()
        .ok_or(Error::DecodeError("no audio track"))?;
    let mut decoder = MpaDecoder::try_new(&track.codec_params, &Default::default())?;
    let mut samples = Vec::new();
    let mut rate = 0;
    loop {
        let packet = match reader.next_packet() {
            Ok(packet) => packet,
            Err(Error::IoError(error)) if error.kind() == ErrorKind::UnexpectedEof => break,
            Err(error) => return Err(error),
        };
        let audio = decoder.decode(&packet)?;
        let spec = *audio.spec();
        rate = spec.rate;
        let mut buffer = SampleBuffer::<f32>::new(audio.capacity() as u64, spec);
        buffer.copy_interleaved_ref(audio);
        samples.extend(buffer.samples().iter().step_by(spec.channels.count()));
    }
    if samples.is_empty() {
        return Err(Error::DecodeError("no audio"));
    }
    Ok((samples, rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_something_that_is_not_audio() {
        assert!(decode(b"<html>blocked</html>".to_vec()).is_err());
        assert!(decode(Vec::new()).is_err());
    }
}
