//! Aufgabe 6, `exercises/Angaben06.pdf`: test signals, what a few physical
//! systems make of them, and the power spectra of both.
//!
//! A signal is a `Vec<f64>` of samples in `[-1, 1]` at `sound::RATE`, the
//! form `data_processing::sound` plays, records and stores. Every signal
//! below starts at phase 0, so the periodic ones begin like a sine does.

use std::{
    f64::consts::TAU,
    fs::{self, File},
    io::{BufWriter, Write},
};

use anyhow::{Result, bail};
use data_processing::{
    lcg::Lcg,
    sound::{self, RATE, samples},
};
use rustfft::num_complex::Complex;

#[cfg(test)]
mod tests;

const AMPLITUDE: f64 = 0.9;
const SECONDS: f64 = 5.0;

/// Below full scale, so neither loudspeaker nor microphone clip.
fn sampled(seconds: f64, wave: impl Fn(f64) -> f64) -> Vec<f64> {
    (0..sound::samples(seconds))
        .map(|i| wave(i as f64 / RATE as f64))
        .collect()
}

/// A sine of `freq` Hz, `seconds` long.
fn sine(freq: f64, seconds: f64) -> Vec<f64> {
    sampled(seconds, |t| (TAU * freq * t).sin())
}

/// A square wave of `freq` Hz: 1 over the first half of each period, -1 over
/// the second.
fn square(freq: f64, seconds: f64) -> Vec<f64> {
    sampled(seconds, |t| match (freq * t).fract() {
        ..0.5 => 1.,
        _ => -1.,
    })
}

/// A triangle wave of `freq` Hz, with the zeros and the peaks of the sine of
/// that frequency and straight lines between them.
fn triangle(freq: f64, seconds: f64) -> Vec<f64> {
    sampled(seconds, |t| {
        let phase = (freq * t).fract();
        match phase {
            ..0.25 => 4. * phase,
            ..0.75 => -4. * phase + 2.,
            _ => 4. * phase - 4.,
        }
    })
}

/// A sine whose frequency moves linearly from `from` Hz to `to` Hz over its
/// `seconds`.
fn ramp(from: f64, to: f64, seconds: f64) -> Vec<f64> {
    let slope = (to - from) / seconds;
    sampled(seconds, |t| {
        (TAU * (from * t + slope * t.powi(2) / 2.)).sin()
    })
}

/// White noise, every sample uniform in `[-1, 1)` and drawn from `rng`.
fn noise(seconds: f64, rng: &mut Lcg) -> Vec<f64> {
    (0..samples(seconds))
        .map(|_| 2. * rng.uni01() - 1.)
        .collect()
}

/// The squared magnitude of the Fourier transform of `signal`, for the bins
/// `0..=n / 2` of its `n` samples. The bins above mirror these for a real
/// signal. `rustfft` does the transform.
fn power_spectrum(signal: &[f64]) -> Vec<f64> {
    let n = signal.len();
    let mut planner = rustfft::FftPlanner::new();
    let fft = planner.plan_fft_forward(n);

    let mut buffer: Vec<Complex<f64>> = signal.iter().map(|&s| Complex { re: s, im: 0. }).collect();
    fft.process(&mut buffer);
    buffer[..=n / 2].iter().map(|c| c.norm_sqr()).collect()
}

/// The frequency in Hz that `bin` of the spectrum of `n` samples stands for.
fn bin_frequency(bin: usize, n: usize) -> f64 {
    bin as f64 * RATE as f64 / n as f64
}

fn signal(kind: &str) -> anyhow::Result<Vec<f64>> {
    let wave = match kind {
        "sine" => sine(440., SECONDS),
        "square" => square(440., SECONDS),
        "triangle" => triangle(440., SECONDS),
        "ramp" => ramp(30., 8000., SECONDS),
        "noise" => noise(SECONDS, &mut Lcg::ansi_c(1)),
        _ => bail!("unknown signal {kind}"),
    };
    Ok(wave.iter().map(|x| AMPLITUDE * x).collect())
}

fn write_spectrum(name: &str, signal: &[f64]) -> Result<()> {
    fs::create_dir_all("out")?;
    let mut file = BufWriter::new(File::create(format!("out/ex06_{name}.dat"))?);
    for (bin, power) in power_spectrum(signal).iter().enumerate() {
        writeln!(file, "{} {power:e}", bin_frequency(bin, signal.len()))?;
    }
    Ok(())
}

fn save(name: &str, heard: &[f64]) -> Result<()> {
    fs::create_dir_all("data/sound")?;
    sound::write_wav(format!("data/sound/{name}.wav"), heard)?;
    write_spectrum(name, heard)?;
    let peak = heard.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    println!("{name}: {} samples, peal {peak:.3}", heard.len());
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        // The signal itself, no sound card involved.
        ["synth", kind] => write_spectrum(kind, &signal(kind)?)?,
        // Through loudspeaker, system and microphone.
        ["play", kind, name] => save(name, &sound::play_and_record(&signal(kind)?)?)?,
        // Microphone only, for the tuning forks.
        ["record", seconds, name] => save(name, &sound::record(seconds.parse()?)?)?,
        // A recording made earlier or by a bare arecord.
        ["analyze", name] => {
            write_spectrum(name, &sound::read_wav(format!("data/sound/{name}.wav"))?)?
        }
        ["check"] => {
            let rms = |s: &[f64]| (s.iter().map(|x| x * x).sum::<f64>() / s.len() as f64).sqrt();
            let second = RATE as usize;

            // Steady noise must stay steady. A suppressor fades it out.
            let heard = sound::play_and_record(&signal("noise")?)?;
            for (i, chunk) in heard.chunks(second).enumerate() {
                println!("noise, second {i}: rms {:.4}", rms(chunk));
            }

            // A quarter of the amplitude must give a quarter of the level.
            let level = |amplitude: f64| -> anyhow::Result<f64> {
                let tone: Vec<f64> = sine(1000., 3.).iter().map(|x| amplitude * x).collect();
                let heard = sound::play_and_record(&tone)?;
                Ok(rms(&heard[second..2 * second]))
            };
            println!("level ratio {:.2}, should be 4", level(0.8)? / level(0.2)?);
        }
        _ => bail!(
            "usage: ex06 synth <kind> | play <kind> <name> | record <seconds> <name> | analyze <name>"
        ),
    }
    Ok(())
}
