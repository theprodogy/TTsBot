use std::f32::consts::PI;

const CORNER_HZ: f32 = 3000.0;
const GAIN_DB: f32 = 6.0;
const WIDTH: f32 = 0.5;
const MAX_PEAK: f32 = 0.95;

pub fn brighten(samples: &mut [f32], rate: u32) {
    boost_treble(samples, rate);
    let peak = samples.iter().fold(0.0_f32, |peak, s| peak.max(s.abs()));
    if peak > MAX_PEAK {
        for sample in samples {
            *sample *= MAX_PEAK / peak;
        }
    }
}

fn boost_treble(samples: &mut [f32], rate: u32) {
    let gain = 10.0_f32.powf(GAIN_DB / 40.0);
    let (sin, cos) = (2.0 * PI * CORNER_HZ / rate as f32).sin_cos();
    let slope = gain.sqrt() * sin / WIDTH;
    let (up, down) = (gain + 1.0, gain - 1.0);

    let a0 = up - down * cos + slope;
    let a1 = 2.0 * (down - up * cos) / a0;
    let a2 = (up - down * cos - slope) / a0;
    let b0 = gain * (up + down * cos + slope) / a0;
    let b1 = -2.0 * gain * (down + up * cos) / a0;
    let b2 = gain * (up + down * cos - slope) / a0;

    let (mut z1, mut z2) = (0.0, 0.0);
    for sample in samples {
        let input = *sample;
        let output = b0 * input + z1;
        z1 = b1 * input - a1 * output + z2;
        z2 = b2 * input - a2 * output;
        *sample = output;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn peak_of_tone(frequency: f32, volume: f32) -> f32 {
        let mut samples: Vec<f32> = (0..RATE)
            .map(|n| volume * (2.0 * PI * frequency * n as f32 / RATE as f32).sin())
            .collect();
        brighten(&mut samples, RATE);
        samples[4800..]
            .iter()
            .fold(0.0, |peak, s| peak.max(s.abs()))
    }

    #[test]
    fn boosts_the_treble_and_leaves_the_bass() {
        assert!((peak_of_tone(100.0, 0.2) - 0.2).abs() < 0.01);
        assert!((peak_of_tone(11_000.0, 0.2) - 0.386).abs() < 0.01);
    }

    #[test]
    fn never_gets_loud_enough_to_distort() {
        assert!(peak_of_tone(8000.0, 0.9) <= MAX_PEAK + 0.001);
    }
}
