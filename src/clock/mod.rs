//! RINEX Clock files parser & analysis
pub mod record;

use record::fmt_e19;
pub use record::{ClockKey, ClockProfile, ClockProfileType, ClockType, Record};

use std::{
    io::{BufWriter, Write},
    str::FromStr,
};

use crate::{
    fmt_rinex,
    prelude::{FormattingError, TimeScale, Version, DOMES},
};

/// Clocks `RINEX` specific header fields
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct HeaderFields {
    /// Site name
    pub site: Option<String>,
    /// Site DOMES ID#
    pub domes: Option<DOMES>,
    /// IGS code
    pub igs: Option<String>,
    /// Full name
    pub full_name: Option<String>,
    /// Station reference clock
    pub ref_clock: Option<String>,
    /// Timescale is either a GNSS timescale or UTC / TAI.
    /// Timescale is omitted in SBAS or COMPASS files.
    pub timescale: Option<TimeScale>,
    /// Reference clocks used in measurement / analysis process
    pub work_clock: Vec<WorkClock>,
    /// Types of clock profiles encountered in this file
    pub codes: Vec<ClockProfileType>,
}

/// Clock used in the analysis and evaluation of this file
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct WorkClock {
    /// Name of this local clock
    pub name: String,
    /// Clock site DOMES ID#
    pub domes: Option<DOMES>,
    /// Possible clock constraint [s]
    pub constraint: Option<f64>,
}

impl WorkClock {
    pub(crate) fn parse(version: Version, content: &str) -> Self {
        const LIMIT: Version = Version { major: 3, minor: 4 };
        if version < LIMIT {
            let (name, rem) = content.split_at(4);
            let (domes, rem) = rem.split_at(36);
            let constraint = rem.split_at(20).0;
            Self {
                name: name.trim().to_string(),
                domes: if let Ok(domes) = DOMES::from_str(domes.trim()) {
                    Some(domes)
                } else {
                    None
                },
                constraint: if let Ok(value) = constraint.trim().parse::<f64>() {
                    Some(value)
                } else {
                    None
                },
            }
        } else {
            let (name, rem) = content.split_at(10);
            let (domes, rem) = rem.split_at(10);
            let constraint = rem.split_at(40).0;
            Self {
                name: name.trim().to_string(),
                domes: if let Ok(domes) = DOMES::from_str(domes.trim()) {
                    Some(domes)
                } else {
                    None
                },
                constraint: if let Ok(value) = constraint.trim().parse::<f64>() {
                    Some(value)
                } else {
                    None
                },
            }
        }
    }
}

impl HeaderFields {
    /// Formats [HeaderFields] into [BufWriter].
    pub(crate) fn format<W: Write>(
        &self,
        w: &mut BufWriter<W>,
        version: Version,
    ) -> Result<(), FormattingError> {
        if let Some(site) = &self.site {
            let domes = self.domes.map(|d| d.to_string()).unwrap_or_default();
            writeln!(
                w,
                "{}",
                fmt_rinex(&format!("{:<4} {}", site, domes), "STATION NAME / NUM")
            )?;
        }
        if let Some(r) = &self.ref_clock {
            writeln!(w, "{}", fmt_rinex(r, "STATION CLK REF"))?;
        }
        if self.igs.is_some() || self.full_name.is_some() {
            writeln!(
                w,
                "{}",
                fmt_rinex(
                    &format!(
                        "{:<5}{}",
                        self.igs.as_deref().unwrap_or(""),
                        self.full_name.as_deref().unwrap_or("")
                    ),
                    "ANALYSIS CENTER"
                )
            )?;
        }
        let modern = version >= Version { major: 3, minor: 4 };
        for clk in self.work_clock.iter() {
            let domes = clk.domes.map(|d| d.to_string()).unwrap_or_default();
            let cst = clk.constraint.map(fmt_e19).transpose()?.unwrap_or_default();
            let line = if modern {
                format!("{:<10}{:<10}{:>40}", clk.name, domes, cst)
            } else {
                format!("{:<4} {:<35}{:>20}", clk.name, domes, cst)
            };
            writeln!(w, "{}", fmt_rinex(&line, "ANALYSIS CLK REF"))?;
        }
        if !self.codes.is_empty() {
            let mut line = format!("{:6}", self.codes.len());
            for (nth, code) in self.codes.iter().enumerate() {
                if nth > 0 && nth % 9 == 0 {
                    writeln!(w, "{}", fmt_rinex(&line, "# / TYPES OF DATA"))?;
                    line = String::from("      ");
                }
                line.push_str(&format!("{:>6}", code.to_string()));
            }
            writeln!(w, "{}", fmt_rinex(&line, "# / TYPES OF DATA"))?;
        }

        // possible timescale
        if let Some(ts) = self.timescale {
            writeln!(
                w,
                "{}",
                fmt_rinex(&format!("   {:x}", ts), "TIME SYSTEM ID")
            )?;
        }

        Ok(())
    }

    /// Defines a new [WorkClock]
    pub(crate) fn work_clock(&self, clk: WorkClock) -> Self {
        let mut s = self.clone();
        s.work_clock.push(clk);
        s
    }

    /// Defines [TimeScale]
    pub(crate) fn timescale(&self, ts: TimeScale) -> Self {
        let mut s = self.clone();
        s.timescale = Some(ts);
        s
    }

    /// Defines clock site
    pub(crate) fn site(&self, site: &str) -> Self {
        let mut s = self.clone();
        s.site = Some(site.to_string());
        s
    }

    /// Defines [DOMES] site number
    pub(crate) fn domes(&self, domes: DOMES) -> Self {
        let mut s = self.clone();
        s.domes = Some(domes);
        s
    }

    /// Defines IGS special code
    pub(crate) fn igs(&self, igs: &str) -> Self {
        let mut s = self.clone();
        s.igs = Some(igs.to_string());
        s
    }

    /// Defines clock site full name
    pub(crate) fn full_name(&self, name: &str) -> Self {
        let mut s = self.clone();
        s.full_name = Some(name.to_string());
        s
    }

    /// Defines site reference clock
    pub(crate) fn refclock(&self, clk: &str) -> Self {
        let mut s = self.clone();
        s.ref_clock = Some(clk.to_string());
        s
    }
}
