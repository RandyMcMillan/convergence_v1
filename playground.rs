use std::f64::consts::PI;
use std::io::{self, Write};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Exact Unix timestamp (seconds) for October 28, 2011, 00:00:00 UTC
const CONVERGENCE_EPOCH_SECS: f64 = 1_319_760_000.0;

/// Seconds in a standard day and Gregorian year
const SEC_PER_DAY: f64 = 86_400.0;
const SEC_PER_GREGORIAN_YEAR: f64 = 365.25 * SEC_PER_DAY;

/// Mayan Tun = 360 days; Tzolk'in = 260 days
const TUN_SECS: f64 = 360.0 * SEC_PER_DAY;
const TZOLKIN_SECS: f64 = 260.0 * SEC_PER_DAY;

/// Every Underworld is divided into 13 equal Heavens (7 Days, 6 Nights)
const HEAVENS_PER_CYCLE: usize = 13;

const HEAVEN_NAMES: [&str; 13] = [
    "1st Day",
    "1st Night",
    "2nd Day",
    "2nd Night",
    "3rd Day",
    "3rd Night",
    "4th Day",
    "4th Night",
    "5th Day (Breakthrough)",
    "5th Night (Crisis/Shift)",
    "6th Day (Flow/Integration)",
    "6th Night (Consolidation)",
    "7th Day (Fruition)",
];

#[derive(Debug, Clone)]
struct UnderworldCycle {
    level: i32,
    name: String,
    chart_start_label: &'static str,
    total_duration_secs: f64,
    heaven_duration_secs: f64,
}

impl UnderworldCycle {
    /// Aligns exact Mayan Tun (360-day) progression for Levels 1-8,
    /// Tzolk'in (260-day) for Level 9, and 20x compression for Levels 10+.
    fn new(level: i32) -> Self {
        let total_duration_secs = match level {
            // Levels 1..=8 scale by 13 * (20^(8 - level)) * 360-day Tun
            // Level 8 = 13 * 360 days = 4,680 days = 12.813 Gregorian years
            // Level 7 = 260 Tun = 256.26 Gregorian years
            // Level 6 = 5,200 Tun = 5,125.26 Gregorian years
            // Level 1 = 16.64 Billion Tun = 16.40 Billion Gregorian years
            l if l <= 8 => {
                let tun_multiplier = 13.0 * 20.0_f64.powi(8 - l);
                tun_multiplier * TUN_SECS
            }
            // Level 9 = 13 * 20 days = 260 days (Tzolk'in)
            9 => TZOLKIN_SECS,
            // Levels 10+ = Recursive 20x compression of the 260-day cycle
            l => TZOLKIN_SECS / 20.0_f64.powi(l - 9),
        };

        let heaven_duration_secs = total_duration_secs / (HEAVENS_PER_CYCLE as f64);

        let (name, chart_start_label) = match level {
            1 => ("Cellular Underworld", "Big Bang (~16.4 BYA)"),
            2 => ("Mammalian Underworld", "1st Animals (~820 MYA)"),
            3 => ("Familial Underworld", "1st Monkeys (~41 MYA)"),
            4 => ("Tribal Underworld", "1st Humans (~2.1 MYA)"),
            5 => ("Regional Underworld", "1st Language (~102 KYA)"),
            6 => ("National Underworld", "1st Writing (3115 BC)"),
            7 => ("Planetary Underworld", "1st Industry (1755 AD)"),
            8 => ("Galactic Underworld", "Jan 5, 1999"),
            9 => ("Universal Underworld", "Feb 11, 2011"),
            10 => ("Hyper-Dimensional (Ext. I)", "Oct 28, 2011 (13d loop)"),
            11 => ("Quantum Coherence (Ext. II)", "Oct 28, 2011 (15.6h loop)"),
            12 => ("Chronos-Pulse (Ext. III)", "Oct 28, 2011 (46.8m loop)"),
            13 => ("Sub-Second Wave (Ext. IV)", "Oct 28, 2011 (2.34m loop)"),
            14 => ("Millisecond Field (Ext. V)", "Oct 28, 2011 (7.02s loop)"),
            _ => ("Singularity Harmonic", "Oct 28, 2011 (20^-n loop)"),
        };

        Self {
            level,
            name: if level > 14 {
                format!("Extended Underworld L{}", level)
            } else {
                name.to_string()
            },
            chart_start_label,
            total_duration_secs,
            heaven_duration_secs,
        }
    }

    fn state_at(&self, unix_secs: f64) -> CycleState {
        let delta_from_convergence = unix_secs - CONVERGENCE_EPOCH_SECS;
        let cycle_pos = delta_from_convergence.rem_euclid(self.total_duration_secs);
        let cycle_progress = cycle_pos / self.total_duration_secs;

        let heaven_index = ((cycle_pos / self.heaven_duration_secs).floor() as usize).min(12);
        let heaven_pos = cycle_pos - (heaven_index as f64 * self.heaven_duration_secs);
        let heaven_progress = heaven_pos / self.heaven_duration_secs;

        let wave_angle = cycle_progress * 13.0 * PI;
        let polarity = wave_angle.sin();
        let cycle_number = (delta_from_convergence / self.total_duration_secs).floor() as i64;

        CycleState {
            cycle_number,
            heaven_name: HEAVEN_NAMES[heaven_index],
            heaven_progress_pct: heaven_progress * 100.0,
            polarity,
        }
    }
}

#[derive(Debug)]
struct CycleState {
    cycle_number: i64,
    heaven_name: &'static str,
    heaven_progress_pct: f64,
    polarity: f64,
}

fn format_duration(secs: f64) -> String {
    const SEC_PER_MIN: f64 = 60.0;
    const SEC_PER_HOUR: f64 = 3_600.0;

    if secs >= 1_000_000_000.0 * SEC_PER_GREGORIAN_YEAR {
        format!(
            "{:.2} Billion Years",
            secs / (1_000_000_000.0 * SEC_PER_GREGORIAN_YEAR)
        )
    } else if secs >= 1_000_000.0 * SEC_PER_GREGORIAN_YEAR {
        format!(
            "{:.2} Million Years",
            secs / (1_000_000.0 * SEC_PER_GREGORIAN_YEAR)
        )
    } else if secs >= 10_000.0 * SEC_PER_GREGORIAN_YEAR {
        format!(
            "{:.0} Thousand Years",
            secs / (1_000.0 * SEC_PER_GREGORIAN_YEAR)
        )
    } else if secs >= 1_000.0 * SEC_PER_GREGORIAN_YEAR {
        format!("{:.0} Years", secs / SEC_PER_GREGORIAN_YEAR)
    } else if secs >= SEC_PER_GREGORIAN_YEAR {
        format!("{:.1} Years", secs / SEC_PER_GREGORIAN_YEAR)
    } else if secs >= SEC_PER_DAY {
        format!("{:.2} Days", secs / SEC_PER_DAY)
    } else if secs >= SEC_PER_HOUR {
        format!("{:.2} Hours", secs / SEC_PER_HOUR)
    } else if secs >= SEC_PER_MIN {
        format!("{:.2} Minutes", secs / SEC_PER_MIN)
    } else if secs >= 1.0 {
        format!("{:.3} Seconds", secs)
    } else {
        format!("{:.3} ms", secs * 1_000.0)
    }
}

fn progress_bar(pct: f64, width: usize) -> String {
    let filled = ((pct / 100.0) * width as f64).round() as usize;
    let filled = filled.min(width);
    let empty = width - filled;
    format!("[{}{}]", "█".repeat(filled), "░".repeat(empty))
}

fn current_unix_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("System clock before Unix epoch")
        .as_secs_f64()
}

fn main() {
    let cycles: Vec<UnderworldCycle> = (1..=14).map(UnderworldCycle::new).collect();

    println!("===================================================================================================");
    println!("  ALIGNED MAYAN UNDERWORLD HARMONIC CLOCK (TUN-CALIBRATED 1-9 + EXTENDED 10-14)");
    println!("  Convergence Anchor: October 28, 2011 00:00:00 UTC");
    println!("===================================================================================================\n");

    println!(
        "{:<4} | {:<27} | {:<18} | {:<16} | {}",
        "LVL", "UNDERWORLD CYCLE", "TOTAL DURATION", "7th DAY (1/13)", "CHART START / ANCHOR"
    );
    println!("{}", "-".repeat(99));

    for c in &cycles {
        let marker = if c.level == 9 {
            "*"
        } else if c.level > 9 {
            "+"
        } else {
            " "
        };
        println!(
            "{}{:<3} | {:<27} | {:<18} | {:<16} | {}",
            marker,
            c.level,
            c.name,
            format_duration(c.total_duration_secs),
            format_duration(c.heaven_duration_secs),
            c.chart_start_label
        );
    }

    println!("\nLive Harmonic Ticker (Levels 8 through 14) — Press Ctrl+C to stop:\n");

    loop {
        let now = current_unix_secs();
        let days_post_2011 = (now - CONVERGENCE_EPOCH_SECS) / SEC_PER_DAY;

        println!(
            "--- Unix: {:.2} | Days Post-Oct 28, 2011: {:.4} ---",
            now, days_post_2011
        );

        for c in &cycles[7..=13] {
            let state = c.state_at(now);
            let bar = progress_bar(state.heaven_progress_pct, 10);
            let wave = if state.polarity >= 0.0 {
                format!("▲ +{:.2}", state.polarity)
            } else {
                format!("▼ {:.2}", state.polarity)
            };

            println!(
                "L{:<2} {:<26} | Iter {:+<7} | {:<26} | {} {:>5.1}% | {}",
                c.level,
                c.name,
                state.cycle_number,
                state.heaven_name,
                bar,
                state.heaven_progress_pct,
                wave
            );
        }

        println!();
        let _ = io::stdout().flush();
        thread::sleep(Duration::from_secs(1));
    }
}