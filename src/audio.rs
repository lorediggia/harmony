use rodio::Source;
use std::{f32::consts::PI, time::Duration};

const SAMPLE_RATE: u32 = 44100;

pub struct Tone {
    freq: f32,
    harmonics: &'static [f32],
    envelope: fn(f32) -> f32,
    gain: f32,
    secs: u32,
    sample: u32,
}

impl Tone {
    pub fn piano(freq: f32) -> Self {
        Self { freq, harmonics: &[1.0, 0.18, 0.06], envelope: |t| (-t * 3.5).exp(), gain: 0.15, secs: 2, sample: 0 }
    }

    pub fn guitar(freq: f32) -> Self {
        Self {
            freq,
            harmonics: &[1.0, 0.45, 0.22, 0.08],
            envelope: |t| (-t * 5.5).exp() * 0.7 + (-t * 1.2).exp() * 0.3,
            gain: 0.1,
            secs: 3,
            sample: 0,
        }
    }
}

impl Iterator for Tone {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.sample >= SAMPLE_RATE * self.secs {
            return None;
        }
        let t = self.sample as f32 / SAMPLE_RATE as f32;
        self.sample += 1;
        let wave: f32 = (1..).zip(self.harmonics).map(|(n, amp)| amp * (t * self.freq * (2 * n) as f32 * PI).sin()).sum();
        Some(wave * (self.envelope)(t) * self.gain)
    }
}

impl Source for Tone {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { 1 }
    fn sample_rate(&self) -> u32 { SAMPLE_RATE }
    fn total_duration(&self) -> Option<Duration> { Some(Duration::from_secs(self.secs as u64)) }
}
