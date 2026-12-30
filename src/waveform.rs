//! Leading-order (Newtonian, quasi-circular) inspiral of a compact binary.

use std::{f64::consts::PI, fmt::Write};

/// GM☉/c³ in seconds.
const SOLAR_MASS: f64 = 4.925_490_947e-6;
const POINTS_PER_CYCLE: f64 = 24.0;

pub const WIDTH: f64 = 1000.0;
pub const HEIGHT: f64 = 100.0;

pub struct Chirp {
    chirp_mass: f64,
    /// Time to coalescence at the first and last plotted instants, in seconds.
    start: f64,
    end: f64,
}

impl Chirp {
    /// From a gravitational-wave frequency (Hz) to the innermost stable circular orbit, for
    /// masses in solar masses. `None` if the binary starts beyond that orbit.
    pub fn new(mass_1: f64, mass_2: f64, start_frequency: f64) -> Option<Self> {
        let total = (mass_1 + mass_2) * SOLAR_MASS;
        let chirp_mass = (mass_1 * mass_2).powf(0.6) / (mass_1 + mass_2).powf(0.2) * SOLAR_MASS;
        let isco = 1.0 / (6f64.powf(1.5) * PI * total);
        let time = |frequency: f64| {
            5.0 / 256.0 * chirp_mass * (PI * frequency * chirp_mass).powf(-8.0 / 3.0)
        };
        (start_frequency < isco).then(|| Self {
            chirp_mass,
            start: time(start_frequency),
            end: time(isco),
        })
    }

    /// Accumulated phase between time to coalescence `tau` and coalescence.
    fn phase(&self, tau: f64) -> f64 {
        2.0 * (tau / (5.0 * self.chirp_mass)).powf(0.625)
    }

    /// SVG path in a `WIDTH` by `HEIGHT` box; coalescence is at the right edge.
    pub fn path(&self) -> String {
        let (first, last) = (self.phase(self.start), self.phase(self.end));
        let steps = ((first - last) / (2.0 * PI) * POINTS_PER_CYCLE).ceil();
        let mut path = String::new();
        for step in 0..=steps as usize {
            // Equal steps in phase resolve every cycle equally well.
            let phase = first + (last - first) * step as f64 / steps;
            let tau = 5.0 * self.chirp_mass * (phase / 2.0).powf(1.6);
            // Strain grows as f^(2/3), that is as tau^(-1/4); normalised to 1 at the end.
            let strain = (tau / self.end).powf(-0.25) * (phase - last).sin();
            let command = if step == 0 { 'M' } else { 'L' };
            let x = self.x(tau) * WIDTH;
            let y = HEIGHT / 2.0 * (1.0 - 0.96 * strain);
            write!(path, "{command}{x:.1} {y:.1}").expect("writing to a string cannot fail");
        }
        path
    }

    /// Where the frequency has covered 0/`steps`, 1/`steps`, … of its rise, on a
    /// logarithmic scale, as fractions of the width.
    pub fn frequency_steps(&self, steps: u32) -> Vec<f64> {
        (0..=steps)
            .map(|step| {
                // Frequency goes as tau^(-3/8), so equal ratios of one are equal ratios
                // of the other.
                let covered = f64::from(step) / f64::from(steps);
                self.x(self.start * (self.end / self.start).powf(covered))
            })
            .collect()
    }

    /// Axis ticks as (fraction of the width, label).
    pub fn ticks(&self) -> Vec<(f64, String)> {
        let rough = self.start / 4.0;
        let magnitude = 10f64.powf(rough.log10().floor());
        let step = [5.0, 2.0, 1.0]
            .into_iter()
            .map(|multiple| multiple * magnitude)
            .find(|step| *step <= rough)
            .unwrap_or(magnitude);
        let decimals = (-magnitude.log10().round()).max(0.0) as usize;
        (0..=(self.start / step) as usize)
            .rev()
            .map(|n| {
                let tau = n as f64 * step;
                let label = if n == 0 {
                    "0".to_owned()
                } else {
                    format!("\u{2212}{tau:.decimals$}")
                };
                (self.x(tau), label)
            })
            .collect()
    }

    fn x(&self, tau: f64) -> f64 {
        1.0 - tau / self.start
    }
}
