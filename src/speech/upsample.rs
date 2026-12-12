use std::f32::consts::PI;

const REACH: usize = 32;

pub fn upsample(samples: &[f32]) -> Vec<f32> {
    let weights = weights();
    let at = |index: Option<usize>| index.and_then(|i| samples.get(i)).copied().unwrap_or(0.0);
    let mut doubled = Vec::with_capacity(samples.len() * 2);
    for (n, &sample) in samples.iter().enumerate() {
        let between: f32 = weights
            .iter()
            .enumerate()
            .map(|(k, weight)| weight * (at(n.checked_sub(k)) + at(n.checked_add(k + 1))))
            .sum();
        doubled.extend([sample, between]);
    }
    doubled
}

fn weights() -> [f32; REACH] {
    std::array::from_fn(|k| {
        let x = PI * (k as f32 + 0.5);
        let window = (x / (2 * REACH) as f32).cos().powi(2);
        x.sin() / x * window
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(frequency: f32, rate: f32, length: usize) -> Vec<f32> {
        (0..length)
            .map(|n| (2.0 * PI * frequency * n as f32 / rate).sin())
            .collect()
    }

    #[test]
    fn keeps_low_and_high_tones_intact() {
        for frequency in [200.0, 4000.0, 8000.0, 11000.0] {
            let doubled = upsample(&tone(frequency, 24_000.0, 240));
            let wanted = tone(frequency, 48_000.0, 480);
            for n in 100..380 {
                assert!((doubled[n] - wanted[n]).abs() < 0.05, "{frequency} Hz");
            }
        }
    }
}
