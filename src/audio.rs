//! Original procedural ambience. The audio callback performs no allocation or locking.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc,
};

#[derive(Default)]
pub struct AudioControls {
    pub master: AtomicU32,
    pub ambient: AtomicU32,
    pub effects: AtomicU32,
    pub rain: AtomicU32,
    pub water: AtomicU32,
    pub cabin: AtomicU32,
    pub lantern: AtomicU32,
    pub moving: AtomicU32,
    pub surface: AtomicU32,
}
impl AudioControls {
    pub fn set(value: &AtomicU32, v: f32) {
        value.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }
    fn get(value: &AtomicU32) -> f32 {
        f32::from_bits(value.load(Ordering::Relaxed))
    }
}
pub struct AudioEngine {
    pub controls: Arc<AudioControls>,
    _stream: cpal::Stream,
}
impl AudioEngine {
    pub fn start() -> Result<Self, String> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("no output device")?;
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        let channels = config.channels() as usize;
        let rate = config.sample_rate().0 as f32;
        let controls = Arc::new(AudioControls::default());
        AudioControls::set(&controls.master, 0.5);
        AudioControls::set(&controls.ambient, 0.5);
        AudioControls::set(&controls.effects, 0.5);
        let format = config.sample_format();
        let config = config.into();
        let stream = match format {
            cpal::SampleFormat::F32 => {
                build_stream::<f32>(&device, &config, Arc::clone(&controls), channels, rate)
            }
            cpal::SampleFormat::I16 => {
                build_stream::<i16>(&device, &config, Arc::clone(&controls), channels, rate)
            }
            cpal::SampleFormat::U16 => {
                build_stream::<u16>(&device, &config, Arc::clone(&controls), channels, rate)
            }
            _ => return Err(format!("unsupported output sample format: {format:?}")),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self {
            controls,
            _stream: stream,
        })
    }
}
fn build_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    shared: Arc<AudioControls>,
    channels: usize,
    rate: f32,
) -> Result<cpal::Stream, String>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    let mut synth = Synth::new(rate);
    device
        .build_output_stream(
            config,
            move |out: &mut [T], _| {
                let targets = [
                    AudioControls::get(&shared.master),
                    AudioControls::get(&shared.ambient),
                    AudioControls::get(&shared.effects),
                    AudioControls::get(&shared.rain),
                    AudioControls::get(&shared.water),
                    AudioControls::get(&shared.cabin),
                    AudioControls::get(&shared.lantern),
                    AudioControls::get(&shared.moving),
                    AudioControls::get(&shared.surface),
                ];
                for frame in out.chunks_mut(channels) {
                    let sample = T::from_sample(synth.sample(targets));
                    for v in frame {
                        *v = sample;
                    }
                }
            },
            |err| eprintln!("Audio output stopped: {err}"),
            None,
        )
        .map_err(|e| e.to_string())
}
struct Synth {
    rate: f32,
    phase: f32,
    noise: u32,
    low: f32,
    smooth: [f32; 9],
}
impl Synth {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            phase: 0.0,
            noise: 1234567,
            low: 0.0,
            smooth: [0.0; 9],
        }
    }
    fn sample(&mut self, targets: [f32; 9]) -> f32 {
        for (s, t) in self.smooth.iter_mut().zip(targets) {
            *s += (t - *s) * (4.0 / self.rate);
        }
        self.phase = (self.phase + 1.0 / self.rate).rem_euclid(1000.0);
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        let n = self.noise as f32 / u32::MAX as f32 * 2.0 - 1.0;
        self.low += (n - self.low) * 0.015;
        let [master, ambient, effects, rain, water, cabin, lantern, moving, surface] = self.smooth;
        let wind = self.low * (0.09 + 0.025 * (self.phase * 0.3).sin()) * (1.0 - cabin * 0.8);
        let rainfall = (n * 0.018 + self.low * 0.08) * rain * (1.0 - cabin * 0.85);
        let brook = self.low * 0.055 * water;
        let flame = self.low * 0.025 * lantern;
        let room = (self.phase * std::f32::consts::TAU * 76.0).sin() * 0.002 * cabin;
        let beat = (self.phase * 2.7).fract();
        let foot = n * (1.0 - beat * 10.0).max(0.0) * moving * (0.025 + surface * 0.02);
        ((wind + rainfall + brook + flame + room) * ambient + foot * effects) * master
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn output_is_bounded_and_mutes() {
        let mut s = Synth::new(48000.0);
        for _ in 0..48000 {
            let v = s.sample([1.0; 9]);
            assert!(v.is_finite() && v.abs() < 0.5);
        }
        for _ in 0..200000 {
            s.sample([0.0; 9]);
        }
        assert!(s.sample([0.0; 9]).abs() < 0.0001);
    }
}
