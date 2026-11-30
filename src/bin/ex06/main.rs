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
    path::Path,
};

use anyhow::{Result, bail};
use data_processing::{
    lcg::Lcg,
    sound::{self, RATE, samples},
};
use rustfft::num_complex::Complex;

#[cfg(test)]
mod tests;

/// Below full scale, so neither loudspeaker nor microphone clip.
const AMPLITUDE: f64 = 0.9;
const SECONDS: f64 = 5.0;
/// The signals `signal` knows.
const KINDS: [&str; 5] = ["sine", "square", "triangle", "ramp", "noise"];
/// Rows of a spectrum reduced for plotting, since a plot cannot show more
/// and one row per bin is 55 000 points for five seconds.
const PLOT_ROWS: usize = 1000;
/// How much of a signal `write_wave` keeps.
const WAVE_SECONDS: f64 = 0.1;
/// How far to either side of its strongest line a spectrum is kept bin by
/// bin, in Hz.
const PEAK_HZ: f64 = 20.;
/// Where the search for that line starts. Below it sits the hum of a room,
/// which was the strongest line of every take in the lecture hall.
const HUM_HZ: f64 = 100.;
/// The time one row of an envelope covers, a few periods of a tuning fork.
const ENVELOPE_SECONDS: f64 = 0.01;

/// `wave`, a function of the time in seconds, sampled over `seconds`.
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

/// Writes the spectrum of `signal` twice: every bin to `out/ex06_<name>.dat`,
/// for reading a frequency off a peak, and at most `PLOT_ROWS` rows to
/// `out/ex06_<name>_plot.dat`, each the mean and the maximum over a run of
/// neighbouring bins. The maximum keeps the lines of a tone at their height,
/// the mean takes the scatter out of noise.
fn write_spectrum(name: &str, signal: &[f64]) -> Result<()> {
    fs::create_dir_all("out")?;
    let n = signal.len();
    let spectrum = power_spectrum(signal);

    let mut file = BufWriter::new(File::create(format!("out/ex06_{name}.dat"))?);
    writeln!(file, "f p")?;
    for (bin, power) in spectrum.iter().enumerate() {
        writeln!(file, "{} {power:e}", bin_frequency(bin, n))?;
    }

    let run = spectrum.len().div_ceil(PLOT_ROWS);
    let mut file = BufWriter::new(File::create(format!("out/ex06_{name}_plot.dat"))?);
    writeln!(file, "f mean max")?;
    for (i, bins) in spectrum.chunks(run).enumerate() {
        let first = i * run;
        let centre = (bin_frequency(first, n) + bin_frequency(first + bins.len() - 1, n)) / 2.;
        let mean = bins.iter().sum::<f64>() / bins.len() as f64;
        let max = bins.iter().copied().fold(0., f64::max);
        writeln!(file, "{centre} {mean:e} {max:e}")?;
    }

    // The reduced rows are too coarse to tell two tuning forks apart, so the
    // surroundings of the strongest line are kept bin by bin as well.
    let loudest = (0..spectrum.len())
        .filter(|&bin| bin_frequency(bin, n) >= HUM_HZ)
        .max_by(|&a, &b| spectrum[a].total_cmp(&spectrum[b]));
    let mut file = BufWriter::new(File::create(format!("out/ex06_{name}_peak.dat"))?);
    writeln!(file, "f p")?;
    if let Some(loudest) = loudest {
        let centre = bin_frequency(loudest, n);
        for (bin, power) in spectrum.iter().enumerate() {
            let frequency = bin_frequency(bin, n);
            if (frequency - centre).abs() <= PEAK_HZ {
                writeln!(file, "{frequency} {power:e}")?;
            }
        }
    }
    Ok(())
}

/// Writes how loud `signal` is over time to `out/ex06_<name>_envelope.dat`,
/// as the largest magnitude in each `ENVELOPE_SECONDS`. The beat of two
/// tuning forks shows there and not in the spectrum.
fn write_envelope(name: &str, signal: &[f64]) -> Result<()> {
    fs::create_dir_all("out")?;
    let mut file = BufWriter::new(File::create(format!("out/ex06_{name}_envelope.dat"))?);
    writeln!(file, "t peak")?;
    for (i, run) in signal.chunks(samples(ENVELOPE_SECONDS)).enumerate() {
        let peak = run.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        writeln!(file, "{} {peak}", i as f64 * ENVELOPE_SECONDS)?;
    }
    Ok(())
}

/// Everything the plots read of one recording.
fn analyze(name: &str, heard: &[f64]) -> Result<()> {
    write_spectrum(name, heard)?;
    write_envelope(name, heard)
}

/// The names of the recordings in `data/sound`, sorted. None if the folder
/// is missing, which is the state before the first measurement.
fn takes() -> Result<Vec<String>> {
    let Ok(entries) = fs::read_dir("data/sound") else {
        return Ok(Vec::new());
    };
    let mut names = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "wav")
            && let Some(name) = path.file_stem().and_then(|s| s.to_str())
        {
            names.push(name.to_string());
        }
    }
    names.sort();
    Ok(names)
}

/// Rebuilds all of `out/ex06_*` from the generators and from the recordings
/// in `data/sound`, and lists those in `out/ex06_takes.dat`. `typst/ex06.typ`
/// plots what the list names, since Typst cannot ask whether a file exists.
fn data() -> Result<()> {
    KINDS.iter().try_for_each(|kind| synth(kind))?;
    let takes = takes()?;
    for name in &takes {
        analyze(name, &sound::read_wav(format!("data/sound/{name}.wav"))?)?;
    }
    let list: String = takes.iter().map(|name| format!("{name}\n")).collect();
    fs::write("out/ex06_takes.dat", format!("name\n{list}"))?;
    Ok(())
}

/// Writes the start of `signal` against the time to `out/ex06_<name>_wave.dat`.
fn write_wave(name: &str, signal: &[f64]) -> Result<()> {
    fs::create_dir_all("out")?;
    let mut file = BufWriter::new(File::create(format!("out/ex06_{name}_wave.dat"))?);
    writeln!(file, "t x")?;
    for (i, x) in signal.iter().take(samples(WAVE_SECONDS)).enumerate() {
        writeln!(file, "{} {x}", i as f64 / RATE as f64)?;
    }
    Ok(())
}

/// The spectrum and the start of a generated signal, no sound card involved.
fn synth(kind: &str) -> Result<()> {
    let wave = signal(kind)?;
    write_wave(kind, &wave)?;
    write_spectrum(kind, &wave)
}

/// `name`, or `name_2`, `name_3`, ... if a recording of that name exists.
/// A take cannot be repeated once the lab is left, so none is overwritten.
fn free_name(name: &str) -> String {
    (1..)
        .map(|i| match i {
            1 => name.to_string(),
            _ => format!("{name}_{i}"),
        })
        .find(|n| !Path::new(&format!("data/sound/{n}.wav")).exists())
        .expect("the range has no end")
}

fn rms(signal: &[f64]) -> f64 {
    (signal.iter().map(|x| x * x).sum::<f64>() / signal.len() as f64).sqrt()
}

/// Keeps a recording and its spectrum, and prints how loud it was. After
/// `play_and_record` the last quarter second is the room alone, so its level
/// against the whole tells whether the signal stood out.
fn save(name: &str, heard: &[f64]) -> Result<()> {
    fs::create_dir_all("data/sound")?;
    let name = &free_name(name);
    sound::write_wav(format!("data/sound/{name}.wav"), heard)?;
    analyze(name, heard)?;
    let peak = heard.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    let tail = &heard[heard.len().saturating_sub(RATE as usize / 4)..];
    println!(
        "{name}: {:.1} s, peak {peak:.3}, rms {:.4}, last quarter second {:.4}",
        heard.len() as f64 / RATE as f64,
        rms(heard),
        rms(tail)
    );
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        // The signals themselves, all of them or one.
        ["synth"] => KINDS.iter().try_for_each(|kind| synth(kind))?,
        ["synth", kind] => synth(kind)?,
        // Through loudspeaker, system and microphone.
        ["play", kind, name] => save(name, &sound::play_and_record(&signal(kind)?)?)?,
        // Microphone only, for the tuning forks.
        ["record", seconds, name] => save(name, &sound::record(seconds.parse()?)?)?,
        // A recording made earlier or by a bare arecord.
        ["analyze", name] => analyze(name, &sound::read_wav(format!("data/sound/{name}.wav"))?)?,
        // All the plots read, from the generators and from every recording.
        ["data"] => data()?,
        ["check"] => {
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
                // The level of the tone alone, since the hum of a room can
                // outweigh it in the rms. One second has bins of 1 Hz, so
                // the tone sits around bin 1000.
                let spectrum = power_spectrum(&heard[second..2 * second]);
                Ok(spectrum[995..=1005].iter().sum::<f64>().sqrt())
            };
            println!("level ratio {:.2}, should be 4", level(0.8)? / level(0.2)?);
        }
        _ => bail!(
            "usage: ex06 synth [<kind>] | play <kind> <name> | record <seconds> <name> | analyze <name> | data | check"
        ),
    }
    Ok(())
}
