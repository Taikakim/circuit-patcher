//! Runs any circuit given as a parts list with its wiring: every sample, find the node voltages at which the currents into every
//! node add up to zero. Capacitors use the trapezoid rule, transistors and diodes Newton's method with SPICE's junction limiting.
//!
//! Kinds of part (`nodes` in this order; "0" is ground, "vp"/"vn" the +12/-12 V rails, input ports are nodes of the same name):
//!   res [a, b] ohms        cap [a, b] farads        pot [top, wiper, bottom] ohms + knob, optional taper "audio" or "reverse audio" and end ohms
//!   npn, pnp [c, b, e]     diode [anode, cathode]   opamp [in+, in-, out]        value = model name, see `models`
//!   norton [in+, in-, out, supply, ground]  an op-amp for currents (LM3900): out rises while more current flows into in+ than into in-
//!   ota [in+, in-, out, control, supply, low supply]  the control pin's current sets how strongly out follows in+ minus in- (LM13700, CA3080)
//!   sawcore, 11 pins, see `sawcore::PINS`: a sawtooth oscillator chip that follows each corner exactly inside a sample
//!   flipflops [clock, output, output, supply, ground]  a CMOS 4013 as a divider: one octave down, two octaves down
//!   chance [out, ground (, clock)]  a hissing transistor, or a new random voltage at every rise of the clock, see `chance`
//!   inverter [in, out, supply, low supply]  one gate of a CMOS chip without buffers (CD4069UB), used as an amplifier
//!   switch [a, b] formula: 0 = open (1 Gohm), 1 = closed (300 ohm, a CMOS switch), gradual in between
//!   latch [a] "set; reset", two formulas: node a is 1 or 0 and remembers which, see `latch`
//!   volts [a] formula: node a is held at this voltage     amps [a, b] formula: this current flows from a to b
//! Left out compared with ngspice's cards: series resistances inside transistors and diodes, and how their capacitance varies.
pub mod bank;
pub mod expr;
pub mod lu;

use crate::block::{Block, BlockSpec, Part};
use expr::MAX_DEPS;
pub use expr::{ohms, value};
pub(crate) use expr::{Expr, Name};
use lu::{dense, Sparse};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

/// How far the parts of one voice may lie from the printed values: plus or minus so many percent, and cents for the tuning.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Spread {
    /// resistors and pot tracks
    pub resistors: f64,
    pub capacitors: f64,
    /// transistors and diodes: saturation current by this much, current gain by twice as much
    pub transistors: f64,
    pub tuning: f64,
    /// Do parts make their own noise? See `bank/life.rs`; circuits solved one by one stay quiet.
    pub noise: bool,
    /// How far transistors wander from their pitch as they warm and cool, in cents rms.
    pub drift: f64,
    /// Another number, another set of parts.
    pub seed: u32,
}
impl Default for Spread {
    fn default() -> Self {
        Spread { resistors: 0.0, capacitors: 0.0, transistors: 0.0, tuning: 0.0, noise: false, drift: 0.0, seed: 1 }
    }
}
impl Spread {
    /// Between -1 and 1, small values more often than large ones, and always the same for the same part of the same voice.
    pub fn draw(&self, voice: usize, block: &str, part: &str) -> f64 {
        let mut h = 0xcbf29ce484222325u64 ^ ((self.seed as u64) << 32 | voice as u64);
        for b in block.bytes().chain([0]).chain(part.bytes()) {
            h = (h ^ b as u64).wrapping_mul(0x100000001b3);
        }
        let mut next = || {
            h = h.wrapping_add(0x9e3779b97f4a7c15);
            let z = (h ^ (h >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            let z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
        };
        next() + next() - 1.0
    }
}

const VT: f64 = 1.380649e-23 * 300.15 / 1.602176634e-19;
/// Volts moved by the last Newton pass. The error left is far smaller, since it shrinks with the square. Measured 2026-12-26 against 1e-10, sawtooth in,
/// 96 kHz: at 1e-4 the filters and effects differ by -82 dB (`filtdist`) or less, most below -140. Circuits that swing by themselves drift apart in phase
/// at any setting (`vco555` -69 dB here, -92 at 1e-5). 1e-5 took up to twice the passes.
const TOL: f64 = 1e-4;
/// With the parts' noise switched on: what this leaves is no louder than that, and op-amps' inner nodes tremble by more than 1e-4 V in every sample.
const TOL_NOISY: f64 = 3e-4;
/// Inside a loop between blocks, which itself settles to 1e-7 V. Against 1e-7 here (2026-12-27): the Wasp filter differs by 0.3 uV, others less.
const TOL_LOOP: f64 = 1e-5;
/// Draft. Against 1e-6 (2026-12-28, 43 circuits, 96 kHz, moving controls, bin by bin): 38 of them within 0.05 dB down to -80, `filtdist` 0.2 in the quietest;
/// not `blocks::stage::EXACT`, and `gritty_twin` is never twice the same (1.9 dB at 1e-4 too).
const TOL_DRAFT: f64 = 3e-3;
const RAIL: f64 = 12.0;
const NUDGE: f64 = 1.05;
/// Volts within a sample. A node that went further did not slide, it switched. A circuit with a memory could be thrown into its other state by
/// a first guess that goes on in that direction (the SH-101's envelope, whose attack was then over before it began).
const LEAP: f64 = 2.0;
const GMIN: f64 = 1e-12;
// Junction capacitances, of diodes and transistors, are taken as constant, and always step with backward Euler. They hardly
// change the sound, except an LED's across a big resistor, but without them a node between switched-off transistors has nothing that
// says where it is.
/// An op-amp whose inputs are volts apart amplifies nothing, but an exact 0 may be what the solver divides by. The answer is the same.
const LEAST_SLOPE: f64 = 1e-6;
const MOST_PASSES: usize = 50;
const MOST_SLICES: usize = 60; // attempts at a sample that has to be cut up

#[derive(Debug, Clone, Copy)]
struct Bjt {
    is: f64,
    bf: f64,
    br: f64,
    vaf: f64,
    ise: f64,
    ne: f64,
    ikf: f64,
    cje: f64,
    cjc: f64,
    cce: f64, // collector to emitter, inside chips
    knee: f64, // see `knee`
}
#[derive(Debug, Clone, Copy)]
struct Opamp {
    gm: f64,
    imax: f64,
    cc: f64,
    a0: f64,
    top: f64, // volts the output reaches, up and down; low is negative where the lowest is above 0 V
    low: f64,
    hiss: f64, // its own noise between the inputs, V per root Hz
    flip: f64, // with in+ below this voltage the output jumps up instead of following
}

mod bbd;
pub mod matter;
mod tape;
mod chance;
mod chip;
mod flipflops;
pub(crate) mod latch;
mod split;
mod arp4027;
mod jp4;
mod thyratron;
pub(crate) mod sawcore;
mod vco3340;
use chip::{Chip, What};

pub mod models {
    use super::{Bjt, Opamp};
    pub(super) fn bjt(name: &str) -> Option<Bjt> {
        Some(match name {
            "2N3904" => Bjt { is: 6.734e-15, bf: 416.4, br: 0.7371, vaf: 74.03, ise: 6.734e-15, ne: 1.259, ikf: 66.78e-3, cje: 4.493e-12, cjc: 3.638e-12, cce: 0.0, knee: 0.0 },
            // onsemi's card in the MMBT5089 data sheet
            "2N5088" => Bjt { is: 5.911e-15, bf: 1122.0, br: 1.271, vaf: 62.37, ise: 5.911e-15, ne: 1.394, ikf: 14.92e-3, cje: 4.973e-12, cjc: 4.017e-12, cce: 0.0, knee: 0.0 },
            // inside an LM3900: 30 nA into in- at 4 uA, gain 2800, 2.5 MHz, rising 0.4 V/us (datasheet typicals: 30 nA, 2800, 2.5 MHz, 0.5 V/us)
            "LM3900" => Bjt { is: 1e-15, bf: 133.0, br: 1.0, vaf: 72.0, ise: 0.0, ne: 1.5, ikf: 10e-3, cje: 0.5e-12, cjc: 0.5e-12, cce: 0.0, knee: 0.0 },
            "LM3900 gain" => Bjt { cce: 10e-12, ..bjt("LM3900")? },
            // the matched pairs on that chip
            "CA3046" => Bjt { is: 10e-15, bf: 145.7, br: 0.1, vaf: 100.0, ise: 114.286e-15, ne: 1.48, ikf: 46.7e-3, cje: 1.02e-12, cjc: 0.992e-12, cce: 0.0, knee: 0.0 },
            // CA3046 with a lower gain, for the 12 uA into each input at 1 mA that the data sheet of the MC1496 gives (onsemi)
            "MC1496" => Bjt { is: 10e-15, bf: 115.0, br: 0.1, vaf: 100.0, ise: 114.286e-15, ne: 1.48, ikf: 46.7e-3, cje: 1.02e-12, cjc: 0.992e-12, cce: 0.0, knee: 0.0 },
            // the two transistors of an LM13700's output buffer (data sheet, figure 16)
            "LM13700" => Bjt { is: 4.67e-16, bf: 100.0, br: 1.0, vaf: 100.0, ise: 0.0, ne: 1.5, ikf: 50e-3, cje: 1e-12, cjc: 0.5e-12, cce: 0.0, knee: 0.0 },
            // Philips' cards. Theirs have emission coefficients of 1.010 and 1.009, ours are 1: IS is set for the same voltage at 30 and 10 uA,
            // and for the BC557C also for the reverse Early effect at 0.5 V, which is left out here
            // inside the amplifier chips, for HQ: ours, for the data sheets' control pin voltages
            "LM13700 N" => Bjt { is: 4.67e-16, bf: 100.0, br: 1.0, vaf: 100.0, ise: 0.0, ne: 1.5, ikf: 1.0, cje: 1e-12, cjc: 0.5e-12, cce: 0.0, knee: 0.0 },
            "LM13700 P" => Bjt { is: 4.67e-16, bf: 60.0, br: 1.0, vaf: 60.0, ise: 0.0, ne: 1.5, ikf: 1.0, cje: 1e-12, cjc: 0.5e-12, cce: 0.0, knee: 0.0 },
            "CA3080 N" => Bjt { is: 5.9e-16, bf: 100.0, br: 1.0, vaf: 100.0, ise: 0.0, ne: 1.5, ikf: 1.0, cje: 1e-12, cjc: 0.5e-12, cce: 0.0, knee: 0.0 },
            "CA3080 P" => Bjt { is: 5.9e-16, bf: 60.0, br: 1.0, vaf: 60.0, ise: 0.0, ne: 1.5, ikf: 1.0, cje: 1e-12, cjc: 0.5e-12, cce: 0.0, knee: 0.0 },
            // The input of its current mirror, larger than the rest: 500 uA out for 500 uA in on +-15 V, as the data sheet says. The 9.57 mS that
            // follow (there 9.6) were not fitted. The other one is for a chip between 0 and 14.4 V. ASSUMED there: the same ratio.
            "CA3080 mirror" => Bjt { is: 5.9e-16 * 1.1079, ..bjt("CA3080 N")? },
            "CA3080 mirror 14 V" => Bjt { is: 5.9e-16 * 1.0091, ..bjt("CA3080 N")? },
            "BC547C" => Bjt { is: 3.82e-14, bf: 458.7, br: 11.57, vaf: 52.64, ise: 2.642e-15, ne: 1.581, ikf: 0.1371, cje: 12.29e-12, cjc: 4.42e-12, cce: 0.0, knee: 0.0 },
            "BC557C" => Bjt { is: 4.73e-14, bf: 516.7, br: 12.45, vaf: 26.03, ise: 3.88e-15, ne: 1.408, ikf: 0.08039, cje: 12.6e-12, cjc: 7.8e-12, cce: 0.0, knee: 0.0 },
            // inside the filter chip. Both gains as in the PSpice card T. Stinchcombe used; 0.62 V at 1 mA and 3 pF at 6 V from the data sheet
            "2SC1623" => Bjt { is: 3.9e-14, bf: 206.7, br: 4.21, vaf: 100.0, ise: 0.0, ne: 1.5, ikf: 0.1, cje: 10e-12, cjc: 6e-12, cce: 0.0, knee: 0.0 },
            "2N3906" => Bjt { is: 1.41e-15, bf: 180.7, br: 4.977, vaf: 18.7, ise: 0.0, ne: 1.5, ikf: 80e-3, cje: 8.063e-12, cjc: 9.728e-12, cce: 0.0, knee: 0.0 },
            _ => return None,
        })
    }
    /// A transistor's saturation current, current gain, Early voltage and collector capacitance, for `blocks::stage`.
    pub(crate) fn main_values(name: &str) -> Option<[f64; 4]> {
        bjt(name).map(|m| [m.is, m.bf, m.vaf, m.cjc])
    }
    pub fn names(kind: &str) -> &'static [&'static str] {
        match kind {
            "npn" => &["2N3904", "2N5088", "BC547C", "CA3046", "LM13700", "MC1496", "2SC1623"],
            "pnp" => &["2N3906", "BC557C"],
            "diode" => &["1N4148", "1N270", "BAT85", "red LED", "yellow LED", "green LED", "VTL5C3 LED"],
            "opamp" => &["TL072", "NE5532", "LM358", "UA741", "TL074 +-15V", "4558 +-15 V", "4558 0/-15 V", "570 0/-15 V", "570 +15 V", "1458 +-15 V", "UA741 9 V", "LM308 9 V", "AN6550 5 V", "LM358 +14.4 V", "LM358 -5/+15 V", "CA3160 +-6 V", "LM301 10 pF", "LM301 30 pF"],
            "norton" => &["LM3900"],
            "ota" => &["LM13700", "CA3080"],
            "inverter" => &["CD4069 5 V"],
            "triode" => &["12AX7", "12AT7"],
            "pentode" => &["6AU6", "EF86"],
            "vco" => &["AS3340"],
            "sawcore" => super::sawcore::NAMES,
            "flipflops" => super::flipflops::NAMES,
            "chance" => super::chance::NAMES,
            "bbd" => &["MN3004", "MN3005", "MN3007", "MN3205"],
            "tape" => super::tape::NAMES,
            _ => &[],
        }
    }
    /// (IS, N, farads)
    pub(super) fn diode(name: &str) -> Option<(f64, f64, f64)> {
        Some(match name {
            "1N4148" => (2.52e-9, 1.752, 4e-12),
            // germanium: 0.2 V at 0.1 mA, 0.3 V at 1 mA. Typical figures, no curve of a real one; 0.8 pF from the data sheet
            "1N270" => (1.1e-6, 1.7, 0.8e-12),
            // Schottky, 0.24 V at 1 mA (card in Bob Cordell's collection)
            "BAT85" => (0.2e-6, 1.0, 7e-12),
            // 1.70, 1.92 and 2.06 V at 1 mA; red as in the common QTLP690C card, the others moved to typical voltages
            "red LED" => (1e-22, 1.5, 50e-12),
            "yellow LED" => (3e-25, 1.5, 50e-12),
            "green LED" => (1e-26, 1.5, 50e-12),
            // inside a VTL5C3 vactrol: 1.5 V at 2 mA from the data sheet's curve (its 4.5 ohm is a part of its own); capacitance as the others
            "VTL5C3 LED" => (5e-16, 2.0, 50e-12),
            _ => return None,
        })
    }
    /// 1.23 V on the control pin at 10 uA, 120 mV more for ten times the current (LM13700 data sheet, figure 10)
    pub(super) const OTA_IS: f64 = 4.67e-16;
    /// The control pin of an amplifier set by a current: saturation current, and volts for e times the current. LM13700: two junctions in a row.
    /// CA3080: one, 0.71 V at 500 uA and 60 mV for ten times the current (Intersil FN475, table and figure 27).
    pub(super) fn control_pin(name: &str) -> (f64, f64) {
        if name == "CA3080" { (5.9e-16, super::VT) } else { (OTA_IS, 2.0 * super::VT) }
    }
    /// One CMOS gate without buffers: what flows from its output to the low supply, as two transistors pulling against each other. TI's data
    /// sheet of the CD4069UB (SCHS054E), at 5 V: 1 mA with 0.4 V left over, about 4 mA at most (figures 4 and 6), and it turns over at
    /// half the supply (figure 2). Threshold 1.5 V and 0.76 mA/V2 give 1.0 and 4.7 mA. ASSUMED: 6 % more current per volt, so a gain of about 30.
    /// The same numbers are too strong at 10 and 15 V, hence "5 V". Left out: input capacitance (10 pF) and what flows below the threshold.
    pub(super) fn inverter([input, out, top, low]: [&String; 4]) -> String {
        let pull = |open: String, across: String| format!("0.76m*(max({open},0)*min({across},max({open},0))-0.5*min({across},max({open},0))*min({across},max({open},0)))*(1+0.06*max({across},0))");
        let down = pull(format!("({input}-{low}-1.5)"), format!("({out}-{low})"));
        let up = pull(format!("({top}-{input}-1.5)"), format!("({top}-{out})"));
        format!("{down}-{up}")
    }
    /// Farads between grid and plate, grid and cathode, plate and cathode (Tung-Sol's data sheets, without a shield). A pentode's screen counts as the cathode.
    pub(super) fn tube_farads(name: &str) -> [f64; 3] {
        match name {
            "12AX7" => [1.7e-12, 1.6e-12, 0.46e-12],
            "12AT7" => [1.5e-12, 2.2e-12, 0.5e-12],
            "EF86" => [0.05e-12, 3.8e-12, 5.3e-12], // Philips
            _ => [0.003e-12, 5.5e-12, 5e-12],
        }
    }
    /// What the grid takes from the cathode. Ten times as much every 0.26 V and 10 nA at -1.35 V: measured on a 6SL7 (Valley and Wallman, Vacuum Tube
    /// Amplifiers, figure 11-4). ASSUMED: about 2 kohm once the grid is positive (N. Koren's value for the 12AX7, a rough estimate as he says), and the same for
    /// both tubes.
    fn grid(g: &str, k: &str) -> String {
        format!("0.34m*pwr(ln(1+exp(min(5.8*({g}-{k}+0.46),200)))/5.8,1.5)")
    }
    /// Formulas of a triode, for plate, grid and cathode: current from plate to cathode and from grid to cathode. K. Dempwolf's and U. Zoelzer's shape (DAFx 2011) with
    /// a contact potential of the grid, and no current without plate voltage. 12AX7: fitted to 72 points of Tung-Sol's plate curves (1954; 0.046 mA rms off, 0.12
    /// at worst) together with the 18 finished stages in its table: their gain comes out 4 % low on average, 12 % at worst, and where the table says 5 % distortion it makes 3.9 %
    /// on average. The exponent found, 1.497, is the 1.5 of theory. Left out: noise, the slow drift of the cathode, microphony.
    pub(super) fn triode(name: &str, [plate, g, k]: [&String; 3]) -> [String; 2] {
        let across = format!("({plate}-{k})");
        if name == "12AT7" {
            // Fitted to 20 points of Ei's sheet for the ECC81: half of them within 5.4 %. The 5 V below which the current stops are ASSUMED, the sheet does not show it.
            return [format!("2.3642m*pwr(ln(1+exp(min(1.0297*({across}/54.4712+{g}-{k}),200)))/1.0297,1.5638)*(1-exp(-max({across},0)/5))"), grid(g, k)];
        }
        [
            format!("1.1423m*pwr(ln(1+exp(min(2.3463*({across}/96.155+{g}-{k}+0.4085),200)))/2.3463,1.497)*(1-exp(-max({across},0)/0.8353))"),
            grid(g, k),
        ]
    }
    /// A pentode's, for plate, grid, screen and cathode: from plate, screen and grid to the cathode. The third grid is at the cathode. The screen and the grid decide how much the
    /// cathode gives, the plate voltage how it is shared; the more it is, the further right the knee. 6AU6: fitted to 57 points of Tung-Sol's curves at 100 and
    /// 150 V (1960), 0.27 mA rms off, and the screen's share to one more; currents and steepness of the typical values in its table come out within 8 %.
    pub(super) fn pentode(name: &str, [plate, g, screen, k]: [&String; 4]) -> [String; 3] {
        if name == "EF86" {
            // Fitted to 101 points traced from Philips's curves (1953) and its table of finished stages, whose gains from 200 V up come out within 6 %; and to what E. Barbour found at
            // very low screen voltages, which the sheet does not show: next to nothing flows below 2 V.
            // The grid's current is the shape of `grid`, 0.46 V later: ASSUMED, so that his filter starts to whistle at 17 to 20 V on the screen, as he says it does; 0.3 uA flow at -0.5 V then
            // (that curve belongs to another tube, and with it the filter would never whistle). (boomstar_diff/spice/tubes/thyratron_voice.py)
            let across = format!("max({plate}-{k},0)");
            let low = format!("(max({screen}-{k},0)/22.953679)");
            let all = format!("(0.70602886*pwr(ln(1+exp(min(3.2697325*(({screen}-{k})/36.704544+{g}-{k}+0.83506346),200)))/3.2697325,1.6306870)*(1+{across}/4374.2828)*(1-exp(-{low}*{low})))"); // mA
            let share = format!("(0.85709887*{across}/({across}+0.26869768*pwr(0.1+{all},1.3451953)))");
            return [format!("1m*{all}*{share}"), format!("1m*{all}*(1-{share})"), format!("0.34m*pwr(ln(1+exp(min(5.8*({g}-{k}),200)))/5.8,1.5)")];
        }
        let all = format!("(pwr(ln(1+exp(min(1.700656*(({screen}-{k})/40.842656+{g}-{k}),200)))/1.700656,1.331067)*4.119266)"); // mA
        let across = format!("max({plate}-{k},0)");
        let share = format!("(0.735857*{across}/({across}+1.636426*pwr(0.1+{all},0.386413)))");
        [format!("1m*{all}*{share}"), format!("1m*{all}*(1-{share})"), grid(g, k)]
    }
    /// Formulas of an LM13700 half or a CA3080, for its nodes in the order of the part: current from the low supply to the output, and into in+ and in-.
    /// The control current is shared by a transistor pair: tanh. The output gives out 0.65 V before either supply and pulls
    /// back when pushed further, as the transistors of figure 16 do in ngspice (figure 5 has 0.5 to 1 V). The inputs take
    /// 1 % of the pair's current (figures 3 and 9). Left out: output resistance (15 Mohm at 100 uA), 5 pF at the pins, supply current, and
    /// what happens when an input comes closer than 1.5 V to a supply.
    pub(super) fn ota(name: &str, [plus, minus, out, control, top, low]: [&String; 6]) -> [String; 3] {
        let vt2 = 2.0 * super::VT;
        let (is, nvt) = control_pin(name);
        // how far from the supplies the output stops: the CA3080 reaches 13.5 and -14.4 V on +-15 V
        let (over, under) = if name == "CA3080" { (1.5, 0.6) } else { (0.65, 0.65) };
        let i = format!("{is}*exp(min(({control}-{low})/{nvt},32))");
        let t = format!("tanh(({plus}-{minus})/{vt2})");
        [
            format!("0.5*{i}*((1+{t})*tanh(({top}-{over}-{out})/0.1)-(1-{t})*tanh(({out}-{low}-{under})/0.1))"),
            format!("0.005*{i}*(1+{t})"),
            format!("0.005*{i}*(1-{t})"),
        ]
    }
    const NEVER: f64 = f64::NEG_INFINITY;
    /// TL07x: swing from the graphs of the TL082, the same design (TI SNOSBW5C, figures 7 and 8): 1 V below the upper supply, 2 V above
    /// the lower. Where it flips is from ngspice, with the chip's transistors wired as on page 11 there: 0.5 to 0.7 V above the lower
    /// supply, whatever the JFETs (the data sheet's 3 V is how far it works well). Not measured on a real one. It never locks up,
    /// so a low in- alone does nothing special. Left out: the current limit (20 mA).
    /// Noise: data sheets' typical values at 1 kHz; those of the 741 and the LM308 are ASSUMED.
    pub(super) fn opamp(name: &str) -> Option<Opamp> {
        Some(match name {
            "TL072" => Opamp { gm: 1e-3, imax: 0.69e-3, cc: 53e-12, a0: 2e5, top: 11.0, low: 10.0, hiss: 18e-9, flip: -11.4 },
            "TL074 +-15V" => Opamp { gm: 1e-3, imax: 0.69e-3, cc: 53e-12, a0: 2e5, top: 14.0, low: 13.0, hiss: 18e-9, flip: -14.4 },
            // data sheet of the NJM4558: 3 MHz, 1 V/us, +-14 V
            "4558 +-15 V" => Opamp { gm: 1e-3, imax: 53e-6, cc: 53e-12, a0: 1e5, top: 14.0, low: 14.0, hiss: 8e-9, flip: NEVER },
            // the same between ground and -15 V, 1 V short of either end
            "4558 0/-15 V" => Opamp { top: -1.0, low: 14.0, ..opamp("4558 +-15 V")? },
            // inside an NE570 compander: like a 741, 1 MHz and 0.5 V/us (Philips' data sheet)
            "570 0/-15 V" => Opamp { top: -1.0, low: 14.0, ..opamp("UA741")? },
            "570 +15 V" => Opamp { top: 14.0, low: -1.0, ..opamp("UA741")? },
            "NE5532" => Opamp { gm: 1e-3, imax: 0.144e-3, cc: 16e-12, a0: 1e5, top: 10.5, low: 10.5, hiss: 5e-9, flip: NEVER },
            // CMOS output that reaches its supplies: data sheet (Intersil/Harris), 4 MHz, 10 V/us, gain 320000.
            // On +-6 V; 25 mV less here, because the limit of this model gives a little
            "CA3160 +-6 V" => Opamp { gm: 0.754e-3, imax: 0.3e-3, cc: 30e-12, a0: 3.2e5, top: 5.975, low: 5.975, hiss: 40e-9, flip: NEVER },
            "LM358" => Opamp { gm: 1e-3, imax: 80e-6, cc: 160e-12, a0: 1e5, top: 10.5, low: 10.5, hiss: 40e-9, flip: NEVER },
            // on one supply, or two unlike ones: 1.5 V short of the upper end, 20 mV (0.7 V when it has to sink more) of the lower (data sheet)
            "LM358 +14.4 V" => Opamp { top: 12.9, low: -0.02, ..opamp("LM358")? },
            "LM358 -5/+15 V" => Opamp { top: 13.5, low: 4.3, ..opamp("LM358")? },
            "UA741" => Opamp { gm: 1e-3, imax: 80e-6, cc: 160e-12, a0: 2e5, top: 10.5, low: 10.5, hiss: 22e-9, flip: NEVER },
            // National's LM301A on +-15 V with 10 pF outside: a third of the usual 30 pF, so three times 1 MHz and 0.5 V/us (data sheet graphs)
            // the same with the usual 30 pF: 1 MHz, 0.5 V/us
            "LM301 30 pF" => Opamp { cc: 160e-12, ..opamp("LM301 10 pF")? },
            "LM301 10 pF" => Opamp { gm: 1e-3, imax: 80e-6, cc: 53e-12, a0: 1.6e5, top: 14.0, low: 14.0, hiss: 25e-9, flip: NEVER },
            // two of the 741 in one case; +-14 V is typical in its data sheet
            "1458 +-15 V" => Opamp { top: 14.0, low: 14.0, ..opamp("UA741")? },
            // On one 9 V battery, 1 V short of either end, as both do on +-15 V (data sheets). LM308: 0.3 V/us and 1 MHz with the usual
            // 30 pF (National's graphs); left out: the diodes between its inputs, and that it gives no more than 6 mA
            "UA741 9 V" => Opamp { top: 8.0, low: -1.0, ..opamp("UA741")? },
            // Matsushita's 4558 for low supplies, on 5 V. No data sheet found: speed of the 4558, 0.8 V short of either end taken as typical
            "AN6550 5 V" => Opamp { top: 4.2, low: -0.8, ..opamp("4558 +-15 V")? },
            "LM308 9 V" => Opamp { gm: 0.19e-3, imax: 9e-6, cc: 30e-12, a0: 3e5, top: 8.0, low: -1.0, hiss: 35e-9, flip: NEVER },
            _ => return None,
        })
    }
}

/// A formula that is a straight line in the unknown voltages: value at 0 V and slopes, worked out once per sample.
type Line = (f64, [f64; MAX_DEPS]);

#[derive(Clone)]
enum Dev {
    /// conductance fixed by a value, or one half of a pot
    Res { a: usize, b: usize, g: f64, j: [usize; 4] },
    Pot { a: usize, w: usize, b: usize, r: f64, end: f64, taper: Taper, knob: usize, g: [f64; 2], j: [usize; 8] },
    Cap { a: usize, b: usize, c: f64, g: f64, i: usize, j: [usize; 4] },
    Bjt { c: usize, b: usize, e: usize, m: Bjt, sign: f64, lim: usize, j: [usize; 9] },
    Diode { a: usize, b: usize, is: f64, nvt: f64, c: f64, knee: f64, lim: usize, j: [usize; 4] },
    /// x = the compensation node inside: tanh input stage into cc, clamp at +-`clip`, 50 ohm output. That node is far faster than a
    /// sample, so it always steps with backward Euler: the trapezoid rule would ring on the clamp.
    Opamp { p: usize, m: usize, o: usize, x: usize, k: Opamp, lim: usize, j: [usize; 5] },
    /// The supply side of an LM3900, see `norton`. Nodes: inner node, output, supply, ground.
    Norton { n: [usize; 4], j: [usize; NORTON.len()] },
    /// `still` = a straight line whose slopes only change with the knobs
    Volts { node: usize, f: Expr, line: Option<Line>, still: bool, jn: usize, j: Vec<usize> },
    Amps { a: usize, b: usize, f: Expr, line: Option<Line>, still: bool, j: Vec<(usize, usize)> },
}

#[derive(Clone)]
struct State {
    v: Vec<f64>,  // every node
    ic: Vec<f64>, // capacitor currents, then what each oscillator chip remembers
}

/// Finished circuits kept for the next build, see `build_voice`. Enough for 32 voices with four circuits each.
const KEEP: usize = 128;
/// How an oscillator with its printed values is tuned, see `trim`: for each of its cores the pitch in octaves at 1 V and 5 V, and how far each of
/// those moves (first index) with the logarithm of each trimmer; then the length of a period, if that is needed too.
struct Pitch {
    notes: Vec<[f64; 2]>,
    slope: Vec<[[f64; 2]; 2]>,
    period: Option<f64>,
}
/// The kinds of parts that become a `Chip`.
const CHIPS: [&str; 6] = ["vco", "sawcore", "bbd", "tape", "flipflops", "chance"];

#[derive(Clone)]
pub struct Circuit {
    names: Vec<String>,
    refs: Vec<String>, // part of each device
    devs: Vec<Dev>,
    otas: Vec<(usize, usize, usize, f64, f64)>, // output, control pin, low supply, and `control_pin`
    noise: bool,
    calm: Option<usize>, // the knob "hiss", if there is one: how much of the parts' noise there is
    drift: f64,
    luck: u64, // where this voice's random numbers start
    chips: Vec<Chip>,
    n_cap: usize,
    latches: Vec<latch::Latch>,
    fix: Vec<[f64; 2]>, // what jumps in this sample add to each output, before them and after
    values: Vec<(usize, f64)>, // nodes that hold a number, see `blocks::stage`
    fixed: Vec<(usize, Expr)>, // nodes that follow inputs and knobs only
    late: Vec<(usize, Expr)>, // the same from the solution, for nodes nothing else looks at
    inputs: Vec<usize>,
    outputs: Vec<usize>,
    defaults: Vec<f64>,
    row: Vec<usize>, // node -> unknown, usize::MAX if its voltage is given
    unknown: Vec<usize>,
    h: f64,
    euler: bool,
    power: f64, // 1 except while switching on
    lu: Option<Sparse>,
    none: usize, // the slot for entries that do not exist
    key: (f64, bool), // step and knobs that `raw` and `base` belong to
    key_knobs: Vec<f64>,
    kept: Vec<Kept>,
    split: Vec<split::Stage>, // the same again in stages, for `bank`; empty: it runs in one
    still: Vec<f64>, // the inputs at rest
    whole: f64, // a sample
    trying: bool, // only to see whether a latch changes: then nothing but that needs to be right
    pulls_was: Vec<f64>,
    raw: Vec<f64>,
    base: Vec<f64>, // `raw` after `Sparse::reduce`
    jac: Vec<f64>,
    full: Vec<f64>,
    f0: Vec<f64>,
    f: Vec<f64>,
    dx: Vec<f64>,
    lim: Vec<f64>, // junction voltages as held back: b-e, b-c and one spare per transistor, one per diode
    args: Vec<f64>,
    exps: Vec<f64>,
    range: Vec<(f64, f64)>, // where each unknown can be at all
    reach: Vec<f64>, // most volts each unknown may move per pass
    room: Vec<f64>,  // the same, while a node keeps turning round
    moved: Vec<f64>,
    start: State,
    s: State,
    old_v: Vec<f64>,
    t: State,
    hold: State,
    x_now: Vec<f64>, // inputs and knobs of the trial, and of the committed sample before it
    k_now: Vec<f64>,
    x_was: Vec<f64>,
    k_was: Vec<f64>,
    x_mid: Vec<f64>,
    k_mid: Vec<f64>,
    pub cut: u64, // samples that needed slices since `prepare`
    tol: f64,
    quick: bool, // Draft: see TOL_DRAFT
    ok: bool,
    turn: Turn,
    tips: Option<usize>, // the unknown its file says tips over
    patience: f64,  // seconds it may take to settle, 1.5 unless its file says otherwise: big coupling capacitors take longer
    alone: bool,    // its file says that it oscillates by itself
    nudge: Option<usize>, // the one node to push at the start, if its file names it
    restless: bool, // so, or it found no rest while it was built
    by_dense: bool, // the last pass went through `dense`, which leaves no pivots
    failed: u64,
    pub passes: u64, // Newton passes since `prepare`, for judging cost
}

fn at(node: &str) -> bool {
    !node.is_empty() && node.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Sudden turns, as of an oscillator whose comparator is made of parts: the state the circuit is in ceases to exist and it falls into another
/// one, far away. Where that happens the determinant of the equations goes through zero, and shortly before, its square falls in a
/// straight line. So the moment is known in advance, to a small part of a sample. The other state is found from where the last such
/// fall went. A determinant of the wrong sign is an answer on the ridge between the two states, where no real circuit stays.
/// Watched is not the determinant itself, which jumps when a diode switches anywhere, but the last three pivots of the elimination: the determinant
/// less what has nothing to do with the last nodes. The elimination leaves the most entangled nodes for last, and those are the loop that turns.
/// If they ever are not in the loop, no turn is foreseen and the sample is cut into slices as in any other circuit.
#[derive(Clone, Default)]
struct Turn {
    tip: Option<usize>, // the node that tips over, if the file names it
    ask: bool,          // a turn is due: look first whether the state really ends
    sign: f64,       // of a sound answer; 0 = leave all this alone: a circuit that comes to rest, or one still being built
    now: f64,        // one over the last pivots: of the trial, the committed sample and the two before. NaN = not comparable
    was: [f64; 3],
    falls: Vec<Vec<f64>>, // how far every node fell, up to one for each direction
    last: usize,     // which of them came last
    fell: bool,      // the trial has a fall in it, and here is how far
    fall: Vec<f64>,
    try_fall: Option<usize>, // start searching from there
    bend: Vec<f64>, // how far each node was from going straight on in the committed sample
}
const SOON: f64 = 8.0; // samples: a circuit that cannot be solved has turned if a turn was this close
const BEND: f64 = 1e-4;
/// A named tipping node has two states, below -1 and above 1 (its file scales it so). Newton's method would jump from one into the other whenever a
/// step is large; the real thing leaves a state only when that has ceased to exist. So it is held on its side of `EDGE`, and only if it gets stuck
/// is it looked at right on the edge: does it still want to go over?
const EDGE: f64 = 1.001;
const TIP: f64 = 4.0; // well inside either state
const LEAP_PASSES: usize = 15; // the guess is good or useless

impl Turn {
    /// When the next turn is due, in samples after the committed one. Infinite if none is in sight.
    fn due(&self) -> f64 {
        // Squares of the pivots, as shares of the latest: a parabola through three of them. A wrong alarm would throw the circuit into
        // the other state, which often exists too. A turn comes on over several samples, so they must have fallen twice in a row.
        if self.tip.is_some() { // its own slope alone, chosen to fall in a straight line: two points do
            let y = (self.was[0] / self.was[1]).powi(2);
            return if y > 1.0 { 1.0 / (y - 1.0) } else { f64::INFINITY };
        }
        let [y1, y2] = [1, 2].map(|i| (self.was[0] / self.was[i]).powi(2));
        if !(y1 > 1.0 && y2 > y1) {
            return f64::INFINITY;
        }
        let line = 1.0 / (y1 - 1.0);
        let (a, b) = (1.5 - 2.0 * y1 + 0.5 * y2, 0.5 - y1 + 0.5 * y2);
        // the first zero of 1 + a t + b t^2 for t > 0; not a number = none
        let t = 2.0 / ((a * a - 4.0 * b).sqrt() - a);
        if t > 0.0 && line < 4.0 { t } else { line }
    }
    fn is_due(&self) -> bool {
        !self.falls.is_empty() && self.due() <= 1.0 && self.falls.iter().any(|f| self.bends(f))
    }
    /// Where a circuit is about to tip over, the voltages bend towards the side they will fall to.
    fn bends(&self, fall: &[f64]) -> bool {
        if let (Some(n), false) = (self.tip, self.bend.is_empty()) {
            return self.bend[n] * fall[n] > BEND * fall[n] * fall[n]; // the others show nothing before it happens
        }
        let (mut along, mut full) = (0.0, 0.0);
        for (b, f) in self.bend.iter().zip(fall) {
            along += b * f;
            full += f * f;
        }
        along > BEND * full
    }
    /// An input jumped: the voltages of before say nothing about where things are heading.
    fn start_over(&mut self) {
        (self.now, self.was) = (f64::NAN, [f64::NAN; 3]);
        self.bend.clear();
    }
    fn commit(&mut self) {
        if !self.fell {
            self.was = [self.now, self.was[0], self.was[1]];
            return;
        }
        self.was = [f64::NAN; 3];
        let same = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>() > 0.0;
        self.last = match self.falls.iter().position(|f| same(f, &self.fall)) {
            Some(i) => i,
            None if self.falls.len() < 2 => {
                self.falls.push(self.fall.clone());
                self.falls.len() - 1
            }
            None => 1 - self.last,
        };
        self.falls[self.last].copy_from_slice(&self.fall);
        self.fell = false;
    }
    fn forget(&mut self) {
        (self.now, self.was, self.fell) = (f64::NAN, [f64::NAN; 3], false);
        self.falls.clear();
        self.bend.clear();
    }
}

/// Nodes without a way for direct current from ground, a supply, a jack or the output of a chip.
fn loose(spec: &BlockSpec) -> Vec<&str> {
    let mut held: Vec<&str> = ["0", "vp", "vn"].into_iter().chain(spec.inputs.iter().map(|p| p.id.as_str())).collect();
    held.extend(spec.parts.iter().filter_map(|p| match p.kind.as_str() {
        "volts" | "latch" => p.nodes.first(),
        "opamp" | "norton" => p.nodes.get(2),
        _ => None,
    }).map(String::as_str));
    loop {
        let before = held.len();
        for p in spec.parts.iter().filter(|p| !matches!(p.kind.as_str(), "cap" | "volts" | "latch" | "opamp")) {
            if p.nodes.iter().any(|n| held.contains(&n.as_str())) {
                p.nodes.iter().for_each(|n| if !held.contains(&n.as_str()) { held.push(n) });
            }
        }
        if held.len() == before { break }
    }
    let mut loose: Vec<&str> = spec.parts.iter().flat_map(|p| &p.nodes).map(String::as_str).filter(|n| !held.contains(n)).collect();
    loose.sort();
    loose.dedup();
    loose
}

impl Circuit {
    /// `bom` replaces part values by reference, e.g. {"C18": "22n"}. Errors name the part.
    pub fn build(spec: &BlockSpec, bom: &BTreeMap<String, String>) -> Result<Circuit, String> {
        Self::build_voice(spec, bom, "", 0, &Spread::default())
    }

    /// Solved less exactly, for Draft.
    pub fn quick(mut self) -> Circuit {
        (self.quick, self.tol) = (true, TOL_DRAFT);
        self
    }

    /// `build` with the part values of one voice of the block called `id`. An oscillator is then tuned the way its builder would: its two
    /// trimmers are turned until it plays what the printed values play.
    pub fn build_voice(spec: &BlockSpec, bom: &BTreeMap<String, String>, id: &str, voice: usize, spread: &Spread) -> Result<Circuit, String> {
        // Finding the resting point takes up to half a second, and the window asks for the same circuits again after every edit: so finished ones are kept.
        // Without tolerances all voices of all blocks are alike but for their random numbers. (Noise also decides how exactly the resting
        // point is found, so it belongs to the key.)
        type Kept = Vec<(String, Circuit)>;
        static KEPT: std::sync::Mutex<Kept> = std::sync::Mutex::new(Vec::new());
        let kept = || KEPT.lock().unwrap_or_else(|e| e.into_inner());
        let own = (spread.resistors, spread.capacitors, spread.transistors) != (0.0, 0.0, 0.0);
        // the tuning is the engine's business, and the drift is put in below: neither changes a part
        let parts = Spread { tuning: 0.0, drift: 0.0, ..*spread };
        let key = format!("{spec:?}{bom:?}{}{:?}", spread.noise, own.then_some((id, voice, parts)));
        let found = {
            let mut all = kept();
            all.iter().position(|k| k.0 == key).map(|i| { let k = all.remove(i); let c = k.1.clone(); all.push(k); c })
        };
        if let Some(mut c) = found {
            c.draw_luck(spec, id, voice, spread);
            return Ok(c);
        }
        let c = Self::build_in_order(spec, bom, id, voice, spread, bank::frozen::order(&spec.kind))?;
        let mut all = kept();
        if all.len() == KEEP {
            all.remove(0); // the one not asked for the longest
        }
        all.push((key, c.clone()));
        Ok(c)
    }
    /// What `unplanned` draws for this voice of this block besides its part values.
    fn draw_luck(&mut self, spec: &BlockSpec, id: &str, voice: usize, spread: &Spread) {
        let seed = |what: &str| spread.draw(voice, id, what).to_bits();
        (self.drift, self.luck) = (spread.drift, seed("noise"));
        let mut chips = self.chips.iter_mut();
        for p in spec.parts.iter().filter(|p| CHIPS.contains(&p.kind.as_str())) {
            match &mut chips.next().unwrap().what {
                What::Chance(c) => c.seed = seed(&p.id),
                What::Tape(t) => t.seed = seed(&p.id),
                What::Bbd(b) => (b.clock, b.own) = (seed(&format!("{} clock", p.nodes[4])), seed(&format!("{} noise", p.id))),
                _ => {}
            }
        }
    }
    fn build_in_order(spec: &BlockSpec, bom: &BTreeMap<String, String>, id: &str, voice: usize, spread: &Spread, order: Option<lu::Order>) -> Result<Circuit, String> {
        let mut c = Self::unplanned(spec, bom, id, voice, spread)?;
        let still = vec![0.0; spec.inputs.len()];
        let part = |what: &str| spec.parts.iter().find(|p| p.trim.as_deref() == Some(what));
        let place = |c: &Self, p: &Part| c.refs.iter().position(|r| *r == p.id).unwrap();
        let at: Vec<[usize; 2]> = [("pitch", "scale"), ("pitch2", "scale2")].iter().map_while(|(p, s)| Some([place(&c, part(p)?), place(&c, part(s)?)])).collect();
        let (false, Some(jack)) = (at.is_empty(), spec.inputs.iter().position(|p| p.id == "voct")) else {
            c.start(spec, &still, order)?;
            c.split = split::stages(&c, spec, bom, id, voice, spread);
            return Ok(c);
        };
        let charge = match (part("current"), part("charge")) {
            (Some(ota), Some(cap)) => {
                let at = |n: &String| c.names.iter().position(|m| m == n).unwrap();
                Some([at(&ota.nodes[3]), at(&ota.nodes[5]), place(&c, cap)])
            }
            _ => None,
        };
        if spread.resistors != 0.0 || spread.capacitors != 0.0 || spread.transistors != 0.0 {
            let ideal = Self::printed_pitch(spec, bom, &at, jack, charge, &order)?;
            c.trim(&at, &ideal, jack, charge);
            if let Some([_, _, cap]) = charge {
                // The current is right now. How far the triangle goes depends on more parts, so listen to it as well: both trimmed ones at 440 Hz or so
                let trimmed = at[0].map(|i| c.siemens(i));
                let heard = c.settle(&still).and_then(|_| c.plan(order.clone())).ok().and_then(|_| c.period(jack, cap));
                let ratio = match (ideal.period, heard) { (Some(want), Some(is)) if (0.5..2.0).contains(&(is / want)) => is / want, _ => 1.0 };
                c = Self::unplanned(spec, bom, id, voice, spread)?;
                c.put(at[0], [trimmed[0] * ratio, trimmed[1]]);
            }
        }
        c.start(spec, &still, order)?;
        Ok(c)
    }
    /// `settle` and `plan`. What goes wrong is told with the parts at that node, so that it can be found in a drawing, and with the nodes that nothing
    /// holds: the solver itself names whichever node runs furthest away.
    fn start(&mut self, spec: &BlockSpec, still: &[f64], order: Option<lu::Order>) -> Result<(), String> {
        self.settle(still).and_then(|_| self.plan(order)).map_err(|e| {
            let on = |node: &str| spec.parts.iter().filter(|p| p.nodes.iter().any(|n| n == node)).map(|p| p.id.as_str()).collect::<Vec<_>>().join(", ");
            let node = e.split('\'').nth(1).unwrap_or("?");
            let mut told = match node.strip_suffix(".x") {
                Some(chip) => e.replace(&format!("node '{node}'"), chip), // inside an op-amp
                None if on(node).is_empty() => e.clone(),
                None => format!("{e}. On it: {}", on(node)),
            };
            for n in loose(spec).iter().filter(|n| **n != node).take(4) {
                told += &format!(". Nothing sets the voltage of '{n}' (on it: {})", on(n));
            }
            told
        })
    }

    /// The code that runs this circuit with its wiring fixed: the file for `bank/frozen/`.
    pub fn freeze(spec: &BlockSpec) -> Result<String, String> {
        let mut c = Self::build_in_order(spec, &BTreeMap::new(), "", 0, &Spread::default(), None)?;
        c.prepare(192e3);
        Ok(bank::frozen_file(c, &spec.kind))
    }

    /// What the trimmers of every voice are turned towards. The same for all voices, and finding it lets the circuit settle six times, so it is kept.
    fn printed_pitch(spec: &BlockSpec, bom: &BTreeMap<String, String>, at: &[[usize; 2]], jack: usize, charge: Option<[usize; 3]>, order: &Option<lu::Order>) -> Result<Arc<Pitch>, String> {
        static KNOWN: std::sync::Mutex<Vec<(String, Arc<Pitch>)>> = std::sync::Mutex::new(Vec::new());
        let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner()); // held while measuring: the other voices need the same one
        let key = format!("{spec:?}{bom:?}");
        if let Some(k) = known.iter().find(|k| k.0 == key) {
            return Ok(k.1.clone());
        }
        let mut c = Self::unplanned(spec, bom, "", 0, &Spread::default())?;
        let notes = c.notes(at.len(), jack, charge)?;
        let first: Vec<[f64; 2]> = at.iter().map(|two| two.map(|i| c.siemens(i))).collect();
        let mut slope = vec![[[0.0; 2]; 2]; at.len()];
        for which in 0..2 {
            at.iter().zip(&first).for_each(|(at, g)| { let mut g = *g; g[which] *= f64::exp(0.001); c.put(*at, g) });
            let moved = c.notes(at.len(), jack, charge)?;
            slope.iter_mut().zip(moved.iter().zip(&notes)).for_each(|(s, (m, n))| (0..2).for_each(|v| s[v][which] = (m[v] - n[v]) / 0.001));
        }
        let period = charge.and_then(|[_, _, cap]| {
            let mut c = Self::unplanned(spec, bom, "", 0, &Spread::default()).ok()?;
            c.settle(&vec![0.0; spec.inputs.len()]).and_then(|_| c.plan(order.clone())).ok()?;
            c.period(jack, cap)
        });
        let new = Arc::new(Pitch { notes, slope, period });
        if known.len() == 16 {
            known.remove(0);
        }
        known.push((key, new.clone()));
        Ok(new)
    }

    /// Pitches of the first `count` oscillators in octaves (from anywhere) at 1 V and 5 V, from the current that charges the capacitor: a chip's, or
    /// `charge` = the control pin and lower supply of the OTA that does it, and the capacitor.
    fn notes(&mut self, count: usize, jack: usize, charge: Option<[usize; 3]>) -> Result<Vec<[f64; 2]>, String> {
        let mut out = vec![[0.0; 2]; count];
        for (n, volts) in [1.0, 5.0].into_iter().enumerate() {
            let mut x = vec![0.0; self.inputs.len()];
            x[jack] = volts;
            self.settle_until(&x, charge.map(|c| c[0]))?;
            let v = &self.s.v;
            if let Some([pin, low, cap]) = charge {
                let Dev::Cap { c, .. } = &self.devs[cap] else { return Err("only a capacitor can be charged".into()) };
                out[0][n] = (v[pin] - v[low]) / (2.0 * VT * std::f64::consts::LN_2) - c.log2();
                continue;
            }
            let mut all = self.chips.iter_mut().filter_map(|o| Some((o.charging(o.n.map(|n| v[n]))?, *o.farads()?)));
            for out in &mut out {
                let (i, c) = all.next().ok_or("no oscillator chip to tune")?;
                out[n] = (i / c).log2();
            }
        }
        Ok(out)
    }

    /// Seconds between two rises of the voltage on this capacitor, at 3 V; None if it stands still.
    fn period(&mut self, jack: usize, cap: usize) -> Option<f64> {
        let Dev::Cap { a, b, .. } = self.devs[cap] else { return None };
        let (mut x, knobs, mut out) = (vec![0.0; self.inputs.len()], self.defaults.clone(), vec![0.0; self.outputs.len()]);
        x[jack] = 3.0;
        let h = 1.0 / 96e3;
        self.prepare(96e3);
        let y: Vec<f64> = (0..2400).map(|_| { self.eval(&x, &knobs, &mut out); self.commit(); self.s.v[a] - self.s.v[b] }).skip(400).collect();
        let (lo, hi) = y.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
        let mid = 0.5 * (lo + hi);
        let up: Vec<f64> = (1..y.len()).filter(|i| y[i - 1] < mid && y[*i] >= mid).map(|i| i as f64 - (y[i] - mid) / (y[i] - y[i - 1])).collect();
        (up.len() > 2 && hi - lo > 0.1).then(|| h * (up[up.len() - 1] - up[0]) / (up.len() - 1) as f64)
    }

    fn siemens(&self, dev: usize) -> f64 {
        if let Dev::Res { g, .. } = self.devs[dev] { g } else { 0.0 }
    }
    fn put(&mut self, at: [usize; 2], new: [f64; 2]) {
        at.iter().zip(new).for_each(|(at, new)| if let Dev::Res { g, .. } = &mut self.devs[*at] { *g = new });
    }

    /// Turns each oscillator's two resistors until its pitches are the printed ones, to 0.02 cents. The first step takes the slopes of the printed
    /// circuit; what each step then did corrects them (Broyden's method), so one look at the circuit per step is enough. An oscillator that cannot be
    /// tuned (a changed part that stops it) stays as it is.
    fn trim(&mut self, at: &[[usize; 2]], ideal: &Pitch, jack: usize, charge: Option<[usize; 3]>) {
        struct One { at: [usize; 2], first: [f64; 2], g: [f64; 2], slope: [[f64; 2]; 2], last: Option<([f64; 2], [f64; 2])>, over: bool }
        let mut all: Vec<One> = at.iter().zip(&ideal.slope).map(|(at, slope)| {
            let g = at.map(|i| self.siemens(i));
            One { at: *at, first: g, g, slope: *slope, last: None, over: false }
        }).collect();
        for _ in 0..12 {
            let Ok(notes) = self.notes(all.len(), jack, charge) else { return all.iter().for_each(|o| self.put(o.at, o.first)) };
            for (o, (is, want)) in all.iter_mut().zip(notes.iter().zip(&ideal.notes)) {
                let e = [is[0] - want[0], is[1] - want[1]];
                if o.over || e.iter().all(|e| e.abs() < 2e-5) {
                    o.last = None; // nothing was turned, so the next look says nothing about the slopes
                    continue;
                }
                let j = &mut o.slope;
                if let Some((step, before)) = o.last {
                    let long = step[0] * step[0] + step[1] * step[1];
                    for v in 0..2 {
                        let wrong = (e[v] - before[v] - j[v][0] * step[0] - j[v][1] * step[1]) / long;
                        (0..2).for_each(|k| j[v][k] += wrong * step[k]);
                    }
                }
                let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
                let step = [(j[0][1] * e[1] - j[1][1] * e[0]) / det, (j[1][0] * e[0] - j[0][0] * e[1]) / det];
                o.g = [o.g[0] * step[0].exp(), o.g[1] * step[1].exp()];
                if !o.g.iter().zip(o.first).all(|(g, f)| (0.5..2.0).contains(&(g / f))) {
                    (o.g, o.over) = (o.first, true);
                }
                o.last = (!o.over).then_some((step, e));
                self.put(o.at, o.g);
            }
            if all.iter().all(|o| o.last.is_none()) {
                return;
            }
        }
    }

    fn unplanned(spec: &BlockSpec, bom: &BTreeMap<String, String>, id: &str, voice: usize, spread: &Spread) -> Result<Circuit, String> {
        let mut names: Vec<String> = ["0", "vp", "vn"].map(String::from).into();
        names.extend(spec.inputs.iter().map(|p| p.id.clone()));
        let given = names.len();
        for r in bom.keys() {
            if !spec.parts.iter().any(|p| &p.id == r) {
                return Err(format!("no part called '{r}'"));
            }
        }
        for (i, p) in spec.parts.iter().enumerate() {
            if spec.parts[..i].iter().any(|q| q.id == p.id) {
                return Err(format!("two parts are called '{}'", p.id));
            }
            for n in &p.nodes {
                if !at(n) {
                    return Err(format!("{}: '{n}' is not a node name", p.id));
                }
                if !names.contains(n) {
                    names.push(n.clone());
                }
            }
        }
        if let Some(k) = spec.knobs.iter().find(|k| names.contains(&k.id)) {
            return Err(format!("'{}' is both a knob and a node", k.id));
        }
        let node = |n: &str, names: &[String]| names.iter().position(|m| m == n).unwrap();
        let name_of = |s: &str, names: &[String]| names.iter().position(|m| m == s).map(Name::Node).or_else(|| spec.knobs.iter().position(|k| k.id == s).map(Name::Knob));
        let val = |p: &Part| bom.get(&p.id).cloned().unwrap_or_else(|| p.value.clone());
        let text_of = |p: &Part| match (p.kind.as_str(), &p.nodes[..]) {
            ("switch", [a, b]) => format!("(1n+3.33m*min(max({},0),1))*({a}-{b})", val(p)).replace("-0)", ")"),
            _ => val(p),
        };
        let formula = |p: &Part, names: &[String]| Expr::parse(&text_of(p), &|s| name_of(s, names)).map_err(|e| format!("{}: {e}", p.id));

        // Formula sources that depend only on given nodes give their node a known voltage.
        let mut known = vec![false; names.len()];
        known[..given].fill(true);
        let mut fixed: Vec<(usize, Expr)> = Vec::new();
        let mut is_fixed = vec![false; spec.parts.len()];
        let mut values = vec![];
        for (i, p) in spec.parts.iter().enumerate().filter(|(_, p)| p.kind == "value") {
            let ([n], Ok(x)) = (&p.nodes[..], val(p).parse::<f64>()) else { return Err(format!("{}: value takes one node and a number", p.id)) };
            let n = node(n, &names);
            if std::mem::replace(&mut known[n], true) {
                return Err(format!("{}: node '{}' already has a voltage", p.id, names[n]));
            }
            is_fixed[i] = true;
            values.push((n, x));
        }
        let mut latches = vec![];
        for (i, p) in spec.parts.iter().enumerate().filter(|(_, p)| p.kind == "latch") {
            let [n] = &p.nodes[..] else { return Err(format!("{}: latch takes one node", p.id)) };
            let n = node(n, &names);
            if std::mem::replace(&mut known[n], true) {
                return Err(format!("{}: node '{}' already has a voltage", p.id, names[n]));
            }
            is_fixed[i] = true;
            let text = val(p);
            let read = |t: &str| Expr::parse(t, &|s| name_of(s, &names)).map_err(|e| format!("{}: {e}", p.id));
            let (set, reset) = latch::split(&text).map_err(|e| format!("{}: {e}", p.id))?;
            latches.push(latch::Latch { n, set: read(set)?, reset: read(reset)? });
        }
        loop {
            let before = fixed.len();
            for (i, p) in spec.parts.iter().enumerate().filter(|(_, p)| p.kind == "volts") {
                let [n] = &p.nodes[..] else { return Err(format!("{}: volts takes one node", p.id)) };
                let (n, f) = (node(n, &names), formula(p, &names)?);
                if !is_fixed[i] && f.deps.iter().all(|d| known[*d]) {
                    if known[n] {
                        return Err(format!("{}: node '{}' already has a voltage", p.id, names[n]));
                    }
                    known[n] = true;
                    is_fixed[i] = true;
                    fixed.push((n, f));
                }
            }
            if fixed.len() == before {
                break;
            }
        }
        // And one whose node nothing else looks at, such as an output, need not be solved for: it is worked out from the solution, once.
        let reads: Vec<Vec<usize>> = spec.parts.iter().map(|p| {
            let mut n: Vec<usize> = p.nodes.iter().map(|n| node(n, &names)).collect();
            if matches!(p.kind.as_str(), "volts" | "amps" | "switch") {
                n.extend(formula(p, &names)?.deps);
            }
            if let Some(l) = latches.iter().find(|l: &&latch::Latch| p.kind == "latch" && l.n == n[0]) {
                n.extend(l.set.deps.iter().chain(&l.reset.deps));
            }
            Ok(n)
        }).collect::<Result<_, String>>()?;
        let mut late: Vec<(usize, Expr)> = Vec::new();
        while let Some((i, n)) = spec.parts.iter().enumerate().filter(|(i, p)| p.kind == "volts" && !is_fixed[*i]).map(|(i, _)| (i, reads[i][0]))
            .find(|(i, n)| !known[*n] && !reads[*i][1..].contains(n) && !reads.iter().enumerate().any(|(j, r)| j != *i && (!is_fixed[j] || spec.parts[j].kind == "latch") && r.contains(n))) {
            is_fixed[i] = true;
            known[n] = true;
            late.insert(0, (n, formula(&spec.parts[i], &names)?));
        }

        let (mut devs, mut refs, mut n_cap, mut n_lim, mut chips, mut otas) = (Vec::new(), Vec::new(), 0, 0, Vec::<Chip>::new(), vec![]);
        for (_, p) in spec.parts.iter().enumerate().filter(|(i, _)| !is_fixed[*i]) {
            let n: Vec<usize> = p.nodes.iter().map(|n| node(n, &names)).collect();
            let text = val(p);
            let want = |k: usize| if n.len() == k { Ok(()) } else { Err(format!("{}: {} takes {k} nodes, not {}", p.id, p.kind, n.len())) };
            let read = if matches!(p.kind.as_str(), "res" | "pot") { ohms } else { value };
            let number = || read(&text).filter(|v| *v > 0.0 && v.is_finite()).ok_or_else(|| format!("{}: '{text}' is not a value", p.id));
            let unknown = || format!("{}: no {} model called '{text}'", p.id, p.kind);
            refs.push(p.id.clone());
            let made = match p.kind.as_str() {
                "res" => { want(2)?; Dev::Res { a: n[0], b: n[1], g: 1.0 / number()?, j: [0; 4] } }
                "pot" => {
                    want(3)?;
                    let k = p.knob.as_ref().and_then(|k| spec.knobs.iter().position(|s| &s.id == k)).ok_or_else(|| format!("{}: a pot needs a knob", p.id))?;
                    Dev::Pot { a: n[0], w: n[1], b: n[2], r: number()?, end: p.end.unwrap_or(1.0), taper: Taper::of(p.taper.as_deref()).map_err(|e| format!("{}: {e}", p.id))?, knob: k, g: [0.0; 2], j: [0; 8] }
                }
                "cap" => { want(2)?; n_cap += 1; Dev::Cap { a: n[0], b: n[1], c: number()?, g: 0.0, i: n_cap - 1, j: [0; 4] } }
                "npn" | "pnp" => {
                    want(3)?;
                    n_lim += 3;
                    let sign = if p.kind == "npn" { 1.0 } else { -1.0 };
                    Dev::Bjt { c: n[0], b: n[1], e: n[2], m: models::bjt(&text).map(|m| Bjt { knee: knee(VT, m.is), ..m }).ok_or_else(unknown)?, sign, lim: n_lim - 3, j: [0; 9] }
                }
                "diode" => {
                    want(2)?;
                    n_lim += 1;
                    let (is, nn, c) = models::diode(&text).ok_or_else(unknown)?;
                    Dev::Diode { a: n[0], b: n[1], is, nvt: nn * VT, c, knee: knee(nn * VT, is), lim: n_lim - 1, j: [0; 4] }
                }
                "opamp" => {
                    want(3)?;
                    names.push(format!("{}.x", p.id));
                    known.push(false);
                    n_lim += 1;
                    Dev::Opamp { p: n[0], m: n[1], o: n[2], x: names.len() - 1, k: models::opamp(&text).ok_or_else(unknown)?, lim: n_lim - 1, j: [0; 5] }
                }
                "norton" => {
                    want(5)?;
                    if !models::names("norton").contains(&text.as_str()) {
                        return Err(unknown());
                    }
                    names.push(format!("{}.x", p.id));
                    known.push(false);
                    let x = names.len() - 1;
                    let [plus, minus, out, top, ground] = n[..] else { unreachable!() };
                    let mut npn = |c, b, e, model: &str| {
                        n_lim += 3;
                        let m = models::bjt(model).unwrap();
                        Dev::Bjt { c, b, e, m: Bjt { knee: knee(VT, m.is), ..m }, sign: 1.0, lim: n_lim - 3, j: [0; 9] }
                    };
                    // output and load (the first one listed is the part's current in the window), then a current mirror from in+, which takes its
                    // current away from in-, and the gain transistor on in-
                    let inside = [Dev::Norton { n: [x, out, top, ground], j: [0; NORTON.len()] }, npn(plus, plus, ground, "LM3900"), npn(minus, plus, ground, "LM3900")];
                    for d in inside {
                        devs.push(d);
                        refs.push(p.id.clone());
                    }
                    npn(x, minus, ground, "LM3900 gain")
                }
                "ota" => {
                    want(6)?;
                    if !models::names("ota").contains(&text.as_str()) {
                        return Err(unknown());
                    }
                    let amps = |a, b, f: String| Ok::<_, String>(Dev::Amps { a, b, f: Expr::parse(&f, &|s| name_of(s, &names)).map_err(|e| format!("{}: {e}", p.id))?, line: None, still: false, j: vec![] });
                    let [out, plus, minus] = models::ota(&text, [&p.nodes[0], &p.nodes[1], &p.nodes[2], &p.nodes[3], &p.nodes[4], &p.nodes[5]]);
                    // the output (listed first: the part's current in the window), then what the inputs draw
                    for d in [amps(n[5], n[2], out)?, amps(n[0], n[5], plus)?, amps(n[1], n[5], minus)?] {
                        devs.push(d);
                        refs.push(p.id.clone());
                    }
                    // the control pin: one or two junctions down to the low supply
                    n_lim += 1;
                    let (is, nvt) = models::control_pin(&text);
                    otas.push((n[2], n[3], n[5], is, nvt));
                    Dev::Diode { a: n[3], b: n[5], is, nvt, c: 0.0, knee: knee(nvt, is), lim: n_lim - 1, j: [0; 4] }
                }
                "inverter" => {
                    want(4)?;
                    if !models::names("inverter").contains(&text.as_str()) {
                        return Err(unknown());
                    }
                    let f = models::inverter([&p.nodes[0], &p.nodes[1], &p.nodes[2], &p.nodes[3]]);
                    let f = Expr::parse(&f, &|s| name_of(s, &names)).map_err(|e| format!("{}: {e}", p.id))?;
                    Dev::Amps { a: n[1], b: n[3], f, line: None, still: false, j: vec![] }
                }
                "triode" | "pentode" => {
                    let three = p.kind == "triode";
                    want(if three { 3 } else { 4 })?;
                    if !models::names(&p.kind).contains(&text.as_str()) {
                        return Err(unknown());
                    }
                    let k = n[n.len() - 1];
                    // the plate's current first, it is the one shown in the window
                    let f: Vec<(usize, String)> = if three {
                        n.iter().copied().zip(models::triode(&text, [&p.nodes[0], &p.nodes[1], &p.nodes[2]])).collect()
                    } else {
                        [n[0], n[2], n[1]].into_iter().zip(models::pentode(&text, [&p.nodes[0], &p.nodes[1], &p.nodes[2], &p.nodes[3]])).collect()
                    };
                    for (a, f) in f {
                        devs.push(Dev::Amps { a, b: k, f: Expr::parse(&f, &|s| name_of(s, &names)).map_err(|e| format!("{}: {e}", p.id))?, line: None, still: false, j: vec![] });
                        refs.push(p.id.clone());
                    }
                    let [gp, gk, pk] = models::tube_farads(&text);
                    n_cap += 3;
                    let cap = |a, b, c, i| Dev::Cap { a, b, c, g: 0.0, i, j: [0; 4] };
                    for d in [cap(n[1], n[0], gp, n_cap - 3), cap(n[1], k, gk, n_cap - 2)] {
                        devs.push(d);
                        refs.push(p.id.clone());
                    }
                    cap(n[0], k, pk, n_cap - 1)
                }
                "vco" => {
                    want(16)?;
                    if !models::names("vco").contains(&text.as_str()) {
                        return Err(unknown());
                    }
                    chips.push(Chip::new(&n, devs.len(), What::Vco { c: 0.0 }));
                    for (a, b, ohms) in vco3340::INSIDE {
                        devs.push(Dev::Res { a: n[a], b: n[b], g: 1.0 / ohms, j: [0; 4] });
                        refs.push(p.id.clone());
                    }
                    let (a, b, ohms) = vco3340::CAP;
                    Dev::Res { a: n[a], b: n[b], g: 1.0 / ohms, j: [0; 4] }
                }
                "sawcore" => {
                    want(if text == jp4::NAME { jp4::PINS } else if text == thyratron::NAME { thyratron::PINS } else { sawcore::PINS })?;
                    let core = if text == arp4027::NAME { What::Arp(arp4027::Core { c: 0.0, slow: 0.0 }) } else if text == jp4::NAME { What::Jp4(jp4::Core { c: 0.0, ramp: 0.0 }) } else if text == thyratron::NAME { What::Gas(thyratron::Core { c: 0.0, more: 0.0 }) } else { What::Saw(sawcore::Core::new(&text).ok_or_else(unknown)?) };
                    chips.push(Chip::new(&n, devs.len(), core));
                    let inside: &[_] = if text == jp4::NAME { &jp4::INSIDE } else if text == thyratron::NAME { &thyratron::INSIDE } else { &sawcore::INSIDE };
                    let mut inside: Vec<Dev> = inside.iter().map(|&(a, b, ohms)| Dev::Res { a: n[a], b: n[b], g: 1.0 / ohms, j: [0; 4] }).collect();
                    let last = inside.pop().unwrap();
                    for d in inside {
                        devs.push(d);
                        refs.push(p.id.clone());
                    }
                    last
                }
                "flipflops" => {
                    want(flipflops::PINS)?;
                    if !flipflops::NAMES.contains(&text.as_str()) {
                        return Err(unknown());
                    }
                    chips.push(Chip::new(&n, devs.len(), What::FlipFlops));
                    let [first, last] = flipflops::INSIDE.map(|(a, b, ohms)| Dev::Res { a: n[a], b: n[b], g: 1.0 / ohms, j: [0; 4] });
                    devs.push(first);
                    refs.push(p.id.clone());
                    last
                }
                "chance" => {
                    let c = chance::Chance::new(&text, spread.draw(voice, id, &p.id).to_bits()).ok_or_else(unknown)?;
                    want(c.pins())?;
                    chips.push(Chip::new(&n, devs.len(), What::Chance(c)));
                    Dev::Res { a: n[0], b: n[1], g: 1.0 / c.ohms(), j: [0; 4] }
                }
                "bbd" => {
                    if n.len() != bbd::PINS + 1 { want(bbd::PINS)?; } // one more: how much of its noise is taken away
                    let kind = bbd::kind(&text).ok_or_else(unknown)?;
                    let seed = |what: &str| spread.draw(voice, id, what).to_bits();
                    chips.push(Chip::new(&n, devs.len(), What::Bbd(bbd::Bbd::new(kind, seed(&format!("{} clock", p.nodes[4])), seed(&format!("{} noise", p.id))))));
                    let out = |pin: usize| Dev::Res { a: n[pin], b: n[3], g: 1.0 / bbd::INSIDE, j: [0; 4] };
                    devs.push(out(1));
                    refs.push(p.id.clone());
                    out(2)
                }
                "tape" => {
                    want(tape::pins(&text))?;
                    let seed = spread.draw(voice, id, &p.id).to_bits();
                    chips.push(Chip::new(&n, devs.len(), What::Tape(Box::new(tape::Tape::new(&text, seed).ok_or_else(unknown)?))));
                    let head = |pin: usize| Dev::Res { a: n[pin], b: n[4], g: 1.0 / tape::INSIDE, j: [0; 4] };
                    for pin in 0..3 {
                        devs.push(head(pin));
                        refs.push(p.id.clone());
                    }
                    head(3)
                }
                "volts" => Dev::Volts { node: n[0], f: formula(p, &names)?, line: None, still: false, jn: 0, j: vec![] },
                "amps" | "switch" => { want(2)?; Dev::Amps { a: n[0], b: n[1], f: formula(p, &names)?, line: None, still: false, j: vec![] } }
                k => return Err(format!("{}: unknown kind of part '{k}'", p.id)),
            };
            devs.push(made);
        }
        let off = |percent: f64, part: &str, what: &str| 1.0 + percent / 100.0 * spread.draw(voice, id, &format!("{part}{what}"));
        // transistors on one chip are alike
        let alike: Vec<&String> = spec.parts.iter().filter(|p| ["norton", "ota", "inverter", "triode", "pentode", "vco", "sawcore", "flipflops", "chance", "bbd", "tape"].contains(&p.kind.as_str()) || p.value.starts_with("CA3080 ") || p.value.starts_with("LM13700 ")).map(|p| &p.id).collect();
        for (d, r) in devs.iter_mut().zip(&refs).filter(|(_, r)| !alike.contains(r)) {
            match d {
                Dev::Res { g, .. } => *g /= off(spread.resistors, r, ""),
                Dev::Pot { r: track, .. } => *track *= off(spread.resistors, r, ""),
                Dev::Cap { c, .. } => *c *= off(spread.capacitors, r, ""),
                Dev::Bjt { m, .. } => {
                    m.is *= off(spread.transistors, r, "");
                    m.bf *= off(2.0 * spread.transistors, r, " gain");
                    m.knee = knee(VT, m.is);
                }
                Dev::Diode { is, nvt, knee: k, .. } => {
                    *is *= off(spread.transistors, r, "");
                    *k = knee(*nvt, *is);
                }
                _ => {}
            }
        }
        for o in &mut chips {
            let on = |n: usize| devs.iter().filter_map(|d| if let Dev::Cap { a, b, c, .. } = d { (*a == n || *b == n).then_some(*c) } else { None }).sum::<f64>();
            if let Some((n, farads)) = o.more_farads() {
                *farads = on(n);
            }
            let n = o.n[o.capacitor()];
            let Some(farads) = o.farads() else { continue };
            // the chip works out this capacitor's voltage by itself, so it has to know what is there
            *farads = on(n);
            if *farads <= 0.0 {
                return Err(format!("{}: no capacitor at pin {}", refs[o.dev], o.capacitor() + 1));
            }
        }
        let unknown: Vec<usize> = (0..names.len()).filter(|n| !known[*n]).collect();
        let mut row = vec![usize::MAX; names.len()];
        unknown.iter().enumerate().for_each(|(i, n)| row[*n] = i);
        let mut held = vec![false; names.len()];
        let varies = |n: usize| n != 0 && !values.iter().any(|v| v.0 == n);
        for (d, r) in devs.iter_mut().zip(&refs) {
            match d {
                Dev::Volts { node, f, line, still, .. } => {
                    if known[*node] || std::mem::replace(&mut held[*node], true) {
                        return Err(format!("{r}: node '{}' already has a voltage", names[*node]));
                    }
                    *line = f.is_affine(&|n| !known[n]).then_some((0.0, [0.0; MAX_DEPS]));
                    *still = f.is_affine(&varies);
                }
                Dev::Amps { f, line, still, .. } => {
                    *line = f.is_affine(&|n| !known[n]).then_some((0.0, [0.0; MAX_DEPS]));
                    *still = f.is_affine(&varies);
                }
                _ => {}
            }
        }
        let port = |p: &crate::block::Port| names.iter().position(|n| n == &p.id).ok_or_else(|| format!("output '{}' is not a node", p.id));
        let outputs = spec.outputs.iter().map(port).collect::<Result<Vec<_>, _>>()?;
        let (n, nn) = (unknown.len(), names.len());
        let on_junction = |n: usize| devs.iter().any(|d| match d {
            Dev::Bjt { c, b, e, .. } => [*c, *b, *e].contains(&n),
            Dev::Diode { a, b, .. } => [*a, *b].contains(&n),
            _ => false,
        });
        let defaults: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
        // Nodes that touch only straight parts and op-amps go where the equations say: the op-amps' own guard (`aim`) is enough, and holding
        // back an amplifier's input but not its output would send it round in circles.
        let bent = |n: usize| devs.iter().any(|d| match d {
            Dev::Bjt { c, b, e, .. } => [*c, *b, *e].contains(&n),
            Dev::Diode { a, b, .. } => [*a, *b].contains(&n),
            Dev::Norton { n: on, .. } => on.contains(&n),
            Dev::Volts { node, f, .. } => *node == n || f.deps.contains(&n),
            Dev::Amps { a, b, f, .. } => [*a, *b].contains(&n) || f.deps.contains(&n),
            _ => false,
        });
        let tips = match &spec.tips {
            Some(t) => Some(names.iter().position(|n| n == t).map(|n| row[n]).filter(|r| *r != usize::MAX).ok_or(format!("'{t}' is not a node that can tip over"))?),
            None => None,
        };
        let tip = tips.map(|t: usize| unknown[t]);
        let nudge = match &spec.nudge {
            Some(t) => Some(names.iter().position(|n| n == t).ok_or(format!("'{t}' is not a node that can be nudged"))?),
            None => None,
        };
        let reach = unknown.iter().map(|n| if held[*n] || !bent(*n) || on_junction(*n) && !names[*n].ends_with(".x") { f64::INFINITY } else { 24.0 }).collect();
        // What an amplifier's inner node can reach. A pass that aims past it would only have to come back.
        let mut range = vec![(f64::NEG_INFINITY, f64::INFINITY); n];
        for p in spec.parts.iter().filter(|p| p.kind == "norton") {
            let supply = |n: &str| fixed.iter().find(|f| names[f.0] == n).filter(|f| f.1.deps.is_empty()).map(|f| f.1.eval(&[], &defaults).0).or(if n == "0" { Some(0.0) } else { None });
            let x = names.iter().position(|n| *n == format!("{}.x", p.id)).unwrap();
            if let (Some(top), Some(ground)) = (supply(&p.nodes[3]), supply(&p.nodes[4])) {
                range[row[x]] = (ground - 1.0, top + 1.0);
            }
        }
        let zero = State { v: vec![0.0; nn], ic: vec![0.0; n_cap + chip::STATE * chips.len() + if latches.is_empty() { 0 } else { 2 * outputs.len() }] };
        let (xs, ks): (Vec<f64>, Vec<f64>) = (vec![0.0; spec.inputs.len()], spec.knobs.iter().map(|k| k.default).collect());
        let mut c = Circuit {
            names, refs, devs, otas, noise: spread.noise, calm: spec.knobs.iter().position(|k| k.id == "hiss"), drift: spread.drift, luck: spread.draw(voice, id, "noise").to_bits(), chips, n_cap, fix: vec![[0.0; 2]; outputs.len()], latches, values, fixed, late, inputs: (3..given).collect(), outputs, defaults: spec.knobs.iter().map(|k| k.default).collect(), row, unknown,
            turn: Turn { tip, ..Turn::default() }, alone: spec.runs_alone, nudge, patience: spec.settles.unwrap_or(1.5), tips, restless: false, by_dense: false, h: 1.0, euler: true, power: 1.0, lu: None, none: n * n, key: (0.0, true), key_knobs: ks.clone(), kept: vec![], split: vec![], still: vec![0.0; spec.inputs.len()], whole: 0.0, trying: false, pulls_was: vec![], raw: vec![0.0; n * n + 1], base: vec![0.0; n * n + 1], jac: vec![0.0; n * n + 1], full: vec![0.0; n * n], f0: vec![0.0; n + 1], f: vec![0.0; n + 1], dx: vec![0.0; n],
            lim: vec![0.0; n_lim], args: vec![0.0; n_lim], exps: vec![0.0; n_lim], reach, range, room: vec![0.0; n], moved: vec![0.0; n], start: zero.clone(), s: zero.clone(), old_v: vec![0.0; nn], t: zero.clone(), hold: zero, x_now: xs.clone(), k_now: ks.clone(), x_was: xs.clone(), k_was: ks.clone(), x_mid: xs, k_mid: ks, cut: 0, tol: if spread.noise { TOL_NOISY } else { TOL }, quick: false, ok: true, failed: 0, passes: 0,
        };
        c.slots();
        Ok(c)
    }

    /// Where each device's slopes go: a full matrix until the sparse plan exists.
    fn slots(&mut self) {
        let n = self.unknown.len();
        let (row, lu) = (&self.row, &self.lu);
        let none = lu.as_ref().map_or(n * n, |l| l.used);
        let s = |r: usize, c: usize| match (row[r], row[c]) {
            (usize::MAX, _) | (_, usize::MAX) => none,
            (r, c) => lu.as_ref().map_or(r * n + c, |l| l.at(r, c)),
        };
        let pair = |a, b| [s(a, a), s(a, b), s(b, a), s(b, b)];
        // a held node's own balance is replaced by "voltage = formula": currents into it need no entry
        let held: Vec<usize> = self.devs.iter().filter_map(|d| if let Dev::Volts { node, .. } = d { Some(*node) } else { None }).collect();
        for d in &mut self.devs {
            match d {
                Dev::Res { a, b, j, .. } | Dev::Cap { a, b, j, .. } | Dev::Diode { a, b, j, .. } => *j = pair(*a, *b),
                Dev::Pot { a, w, b, j, .. } => {
                    j[..4].copy_from_slice(&pair(*a, *w));
                    j[4..].copy_from_slice(&pair(*w, *b));
                }
                Dev::Bjt { c, b, e, j, .. } => {
                    let k = [*c, *b, *e];
                    (0..9).for_each(|i| j[i] = s(k[i / 3], k[i % 3]));
                }
                Dev::Opamp { p, m, o, x, j, .. } => *j = [s(*x, *p), s(*x, *m), s(*x, *x), s(*o, *x), s(*o, *o)],
                Dev::Norton { n, j } => *j = NORTON.map(|(r, c)| s(n[r], n[c])),
                Dev::Volts { node, f, jn, j, .. } => {
                    *jn = s(*node, *node);
                    *j = f.deps.iter().map(|d| s(*node, *d)).collect();
                }
                Dev::Amps { a, b, f, j, .. } => *j = f.deps.iter().map(|d| (s(*a, *d), s(*b, *d))).collect(),
            }
        }
        if !held.is_empty() {
            let drop = |r: usize, slot: &mut usize| if held.contains(&r) { *slot = none };
            for d in &mut self.devs {
                match d {
                    Dev::Res { a, b, j, .. } | Dev::Cap { a, b, j, .. } | Dev::Diode { a, b, j, .. } => (0..4).for_each(|i| drop([*a, *a, *b, *b][i], &mut j[i])),
                    Dev::Pot { a, w, b, j, .. } => (0..8).for_each(|i| drop([*a, *a, *w, *w, *w, *w, *b, *b][i], &mut j[i])),
                    Dev::Bjt { c, b, e, j, .. } => (0..9).for_each(|i| drop([*c, *b, *e][i / 3], &mut j[i])),
                    Dev::Opamp { o, x, j, .. } => (0..5).for_each(|i| drop([*x, *x, *x, *o, *o][i], &mut j[i])),
                    Dev::Norton { n, j } => j.iter_mut().zip(NORTON).for_each(|(j, (r, _))| drop(n[r], j)),
                    Dev::Amps { a, b, j, .. } => j.iter_mut().for_each(|j| {
                        drop(*a, &mut j.0);
                        drop(*b, &mut j.1);
                    }),
                    Dev::Volts { .. } => {}
                }
            }
        }
    }

    /// The resting point: turn the supply and all fixed voltages up from zero, then let time run with ever longer steps, knobs
    /// at their defaults. A step that fails is retried smaller. A circuit that oscillates by itself never rests: long steps keep
    /// failing while short ones go on well. After 1.5 seconds or 600 tries of that (300 if its file names the node that tips; more if the file says that it settles slowly) it
    /// starts from there.
    fn settle(&mut self, inputs: &[f64]) -> Result<(), String> {
        self.settle_until(inputs, None)
    }
    /// `settle`, but over as soon as this node has: for an oscillator's pitch it does not matter that the rest goes on moving. If the power is up already
    /// it carries on from there.
    fn settle_until(&mut self, inputs: &[f64], node: Option<usize>) -> Result<(), String> {
        let knobs = self.defaults.clone();
        self.key = (0.0, true); // a trimmer may have moved
        (self.turn.sign, self.restless) = (0.0, false);
        let on = node.is_some() && self.power == 1.0 && self.s.v[1] != 0.0;
        if !on {
            for s in [&mut self.s, &mut self.t] {
                s.v.fill(0.0);
                s.ic.fill(0.0);
            }
            self.old_v.fill(0.0);
        }
        self.euler = true;
        self.h = 1e-6;
        let (mut power, mut step, mut quiet) = (if on { 1.0 } else { 0.0 }, 0.02, 0.0);
        let (mut tries, mut turned_back, mut ran) = (0, 0, 0.0);
        let mut changes = 50; // an oscillator would go on
        while power < 1.0 || self.h < 1e4 {
            self.power = f64::min(power + step, 1.0);
            self.chips(0.0);
            self.advance(inputs, &knobs);
            tries += 1;
            if self.ok {
                if let (Some(n), true) = (node, power == 1.0) {
                    quiet = if (self.t.v[n] - self.s.v[n]).abs() < 1e-9 { quiet + self.h } else { 0.0 };
                    if quiet > 1e-4 {
                        self.commit();
                        return Ok(());
                    }
                }
                self.commit();
                if power == 1.0 {
                    self.change_over(&knobs, None, &mut changes);
                    ran += self.h;
                    self.h *= 2.0;
                } else {
                    step *= 1.5;
                }
                power = self.power;
            } else {
                if power == 1.0 {
                    turned_back += 1;
                    if turned_back > 20 && (ran > self.patience || tries as f64 > f64::min(self.patience / 1.5 * if self.tips.is_some() { 300.0 } else { 600.0 }, 1400.0)) {
                        self.restless = true;
                        break;
                    }
                    self.h *= 0.2;
                } else {
                    step *= 0.2;
                }
                if tries > 1500 || self.h < 1e-14 || step < 1e-9 {
                    let worst = (0..self.dx.len()).max_by(|a, b| self.dx[*a].abs().total_cmp(&self.dx[*b].abs()));
                    return Err(format!("the circuit finds no resting point (stuck at node '{}')", worst.map_or("?", |i| &self.names[self.unknown[i]])));
                }
            }
        }
        self.start = self.s.clone();
        self.start.ic[..self.n_cap].fill(0.0);
        Ok(())
    }

    /// From the resting point: which entries of the matrix are ever used, and in which order to solve it.
    fn plan(&mut self, order: Option<lu::Order>) -> Result<(), String> {
        let (inputs, knobs) = (self.still.clone(), self.defaults.clone());
        self.euler = false;
        self.h = 1.0 / 192e3;
        self.reset();
        self.advance(&inputs, &knobs);
        let n = self.unknown.len();
        let (mut pattern, mut moving) = (vec![false; n * n + 1], vec![false; n * n + 1]);
        let mut mark = |j: &[usize], moves: bool| j.iter().for_each(|j| {
            pattern[*j] = true;
            moving[*j] |= moves;
        });
        for d in &self.devs {
            match d {
                Dev::Res { j, .. } | Dev::Cap { j, .. } => mark(j, false),
                Dev::Pot { j, .. } => mark(j, false),
                Dev::Diode { j, .. } => mark(j, true),
                Dev::Bjt { j, .. } => mark(j, true),
                Dev::Norton { j, .. } => mark(j, true),
                Dev::Opamp { j, .. } => {
                    mark(&j[..3], true);
                    mark(&j[3..], false);
                }
                Dev::Volts { jn, j, still, .. } => {
                    mark(&[*jn], false);
                    mark(j, !still);
                }
                Dev::Amps { j, still, .. } => j.iter().for_each(|j| mark(&[j.0, j.1], !still)),
            }
        }
        let lu = Sparse::plan(n, &self.jac[..n * n], &pattern[..n * n], &moving[..n * n], order, self.tips).map_err(|r| format!("node '{}' is not connected to anything that sets its voltage", self.names[self.unknown[r]]))?;
        self.raw = vec![0.0; lu.used + 1];
        self.base = vec![0.0; lu.used + 1];
        self.none = lu.used;
        self.key.0 = 0.0;
        self.jac = vec![0.0; lu.used + 1];
        self.lu = Some(lu);
        self.slots();
        // With the power off nothing amplifies, so nothing can run away: that is the sign of a sound answer.
        self.power = 0.0;
        for s in [&mut self.s, &mut self.t] {
            s.v.fill(0.0);
            s.ic.fill(0.0);
        }
        self.old_v.fill(0.0);
        self.advance(&inputs, &knobs);
        // A filter that whistles can pass through the wrong sign and be right. Only a circuit that runs by itself is watched.
        let sound = if self.turn.now.is_finite() { self.turn.now.signum() } else { 0.0 };
        self.power = 1.0;
        if self.alone && !self.restless {
            // It found the point where the oscillator is balanced like a pencil on its tip. A real one leaves it by its own noise.
            match self.nudge {
                Some(n) => self.start.v[n] *= NUDGE,
                None => self.start.v.iter_mut().skip(3).for_each(|v| *v *= NUDGE),
            }
            self.restless = true;
        }
        self.turn.sign = if self.restless && self.latches.is_empty() { sound } else { 0.0 };
        self.reset();
        (self.failed, self.passes) = (0, 0);
        Ok(())
    }

    /// Find the trial state one step after the committed one.
    fn advance(&mut self, inputs: &[f64], knobs: &[f64]) {
        // always from the same starting guess, so that trying a sample again gives exactly the same answer
        for ((t, s), o) in self.t.v.iter_mut().zip(&self.s.v).zip(&self.old_v) {
            *t = if self.euler { *s } else { 2.0 * s - o }; // carry on in the same direction
        }
        if let Some(i) = self.turn.try_fall {
            self.t.v.iter_mut().zip(&self.turn.falls[i]).for_each(|(t, d)| *t += d);
        }
        let v = &mut self.t.v;
        (v[0], v[1], v[2]) = (0.0, self.power * RAIL, -self.power * RAIL);
        for (n, x) in self.inputs.iter().zip(inputs) {
            v[*n] = *x;
        }
        for (n, x) in &self.values {
            v[*n] = *x;
        }
        for l in &self.latches {
            v[l.n] = self.s.v[l.n];
        }
        for (n, f) in &self.fixed {
            v[*n] = self.power * f.value(v, knobs);
        }
        self.linear(knobs);
        if self.key != (self.h, self.euler) || self.key_knobs != knobs {
            self.stepped(knobs);
        }
        for d in &self.devs {
            match d {
                // never start far up the exponential: coming down again takes one V_T per pass
                Dev::Bjt { c, b, e, sign, lim, m, .. } => {
                    self.lim[*lim] = (sign * (self.t.v[*b] - self.t.v[*e])).min(m.knee);
                    self.lim[lim + 1] = (sign * (self.t.v[*b] - self.t.v[*c])).min(m.knee);
                }
                Dev::Diode { a, b, lim, knee, .. } => self.lim[*lim] = (self.t.v[*a] - self.t.v[*b]).min(*knee),
                Dev::Opamp { p, m, k, lim, .. } => self.lim[*lim] = (self.t.v[*p] - self.t.v[*m] + k.push(self.s.v[*p])) * k.gm / k.imax,
                _ => {}
            }
        }
        self.ok = false;
        self.moved.fill(0.0);
        self.room.copy_from_slice(&self.reach);
        self.turn.now = f64::NAN;
        let last_resort = self.euler && self.turn.try_fall.is_none();
        // which state the tipping node is held in; 0 = free, as long as the power comes up and when it is known to turn
        let mut side = match self.tips {
            Some(i) if self.power == 1.0 && self.turn.try_fall.is_none() => self.s.v[self.unknown[i]].signum(),
            _ => 0.0,
        };
        let (mut on_edge, mut last_big) = (false, 0.0f64);
        // coming to rest: patience while the power comes up; after that an oscillator's long steps are bound to fail
        let settling = if self.tips.is_some() && self.power == 1.0 && self.h > 1e-7 { 48 } else { 4 * MOST_PASSES };
        for pass in 0..if self.lu.is_none() { settling } else if self.turn.try_fall.is_some() { LEAP_PASSES } else if last_resort && self.tips.is_some() { 4 * MOST_PASSES } else { MOST_PASSES } {
            self.passes += 1;
            let limited = self.curved(knobs);
            let n = self.unknown.len();
            // self.f holds what is left over in each balance
            self.f[..n].iter_mut().for_each(|f| *f = -*f);
            let fall = self.tips.map_or(0.0, |i| self.f[i]);
            let solved = self.newton_step(knobs);
            if !solved {
                break;
            }
            let big = self.dx.iter().fold(0.0f64, |m, d| m.max(d.abs()));
            // Near the answer the error is squared in every pass, so two passes tell how far off the next would find it: if that is nothing, it need not be made.
            let next = if limited || self.latches.is_empty() || self.lu.is_none() { f64::INFINITY } else { big * (big / last_big) * (big / last_big) };
            last_big = if limited { 0.0 } else { big };
            // A node between switched-off transistors hangs on almost nothing and would be sent billions of volts away: hold
            // such nodes back one by one (never the whole step, or the others freeze). A node that keeps jumping back and
            // forth over the bend of a curve gets half the room each time it turns round. Not the one that tips over, once a sample is in slices: when its state is
            // gone, jumping about is how it finds the other one.
            for (i, n) in self.unknown.iter().enumerate() {
                let (d, before, room) = (self.dx[i], self.moved[i], &mut self.room[i]);
                if self.reach[i] < f64::INFINITY && !(last_resort && self.tips == Some(i)) && d * before < 0.0 && d.abs() > 0.5 * before.abs() {
                    *room = 0.5 * before.abs();
                } else {
                    *room = (4.0 * *room).min(self.reach[i]);
                }
                let (v, (low, high)) = (&mut self.t.v[*n], self.range[i]);
                self.moved[i] = (*v + d.clamp(-*room, *room)).max(low).min(high) - *v;
                *v += self.moved[i];
            }
            if let Some(i) = self.tips {
                let q = &mut self.t.v[self.unknown[i]];
                if side == 0.0 {
                    if last_resort && pass % 24 == 23 && self.dx[i].abs() > self.tol {
                        // Right where a state ceases to exist, the slope is zero and Newton's method does not know where to go. The current left over does.
                        *q = TIP * fall.signum();
                        continue;
                    }
                } else if on_edge && fall * side < 0.0 {
                    if !last_resort {
                        break; // it turns within this sample: when, is for others to find out
                    }
                    (side, on_edge) = (-side, false);
                    *q = TIP * side;
                    continue;
                } else {
                    on_edge = pass % 12 == if self.turn.ask { 1 } else { 10 } && self.dx[i].abs() > self.tol;
                    if on_edge {
                        *q = EDGE * side;
                        continue;
                    }
                    if *q * side < EDGE {
                        *q = EDGE * side;
                    }
                }
            }
            if self.trying && !limited && big >= self.tol {
                let pulls = self.pulls(&self.t.v, knobs);
                let settled = pass > 0 && pulls.iter().zip(&self.pulls_was).all(|(a, b)| (a - b).abs() < 1e-7);
                let changes = pulls.iter().any(|p| *p > 0.0);
                self.pulls_was = pulls;
                if settled && changes {
                    self.ok = true;
                    break;
                }
            }
            if (big < self.tol || next < 0.1 * self.tol) && !limited {
                if let (Some(lu), false) = (&self.lu, self.by_dense) {
                    self.turn.now = lu.per_last();
                }
                self.ok = !(self.turn.now * self.turn.sign < 0.0);
                break;
            }
        }
        if !self.ok && !self.t.v.iter().all(|v| v.is_finite()) {
            self.t.v.copy_from_slice(&self.s.v);
        }
        for (n, f) in &self.late {
            self.t.v[*n] = self.power * f.value(&self.t.v, knobs);
        }
        for d in &self.devs {
            let (i, c, now, was) = match d {
                Dev::Cap { a, b, c, i, .. } => (*i, *c, self.t.v[*a] - self.t.v[*b], self.s.v[*a] - self.s.v[*b]),
                _ => continue,
            };
            self.t.ic[i] = if self.euler { c / self.h * (now - was) } else { 2.0 * c / self.h * (now - was) - self.s.ic[i] };
        }
    }

    /// What the oscillator chips do in the next `h` seconds, from the last sample's voltages. 0 = the resting point.
    fn chips(&mut self, h: f64) {
        for (k, o) in self.chips.iter_mut().enumerate() {
            let at = self.n_cap + k * chip::STATE;
            let state = std::array::from_fn(|i| self.s.ic[at + i]);
            o.run(o.n.map(|n| self.s.v[n]), state, h, self.power);
            if h == 0.0 {
                self.s.ic[at..at + chip::STATE].copy_from_slice(&o.next);
            }
        }
        if h == 0.0 {
            self.remember();
        }
    }
    fn remember(&mut self) {
        for (k, o) in self.chips.iter().enumerate() {
            self.t.ic[self.n_cap + k * chip::STATE..][..chip::STATE].copy_from_slice(&o.next);
        }
    }

    /// One sample. A jump too big to solve in one go is cut into slices of time, with inputs and knobs sliding across, as SPICE
    /// does; those slices use backward Euler, which cannot ring.
    fn sample(&mut self, inputs: &[f64], knobs: &[f64]) {
        if !self.latches.is_empty() {
            return self.sample_with_latches(inputs, knobs);
        }
        if !self.turn_round(inputs, knobs, 1.0) {
            self.advance(inputs, knobs);
            if !self.ok {
                self.sample_by_hand(inputs, knobs);
            }
        }
    }
    /// A sample that cannot be solved in one go.
    fn sample_by_hand(&mut self, inputs: &[f64], knobs: &[f64]) {
        if self.turn_round(inputs, knobs, SOON) {
            return;
        }
        self.sample_in_slices(inputs, knobs);
        self.turn.now = f64::NAN;
        if self.ok && self.turn.sign != 0.0 && self.turn.due() < 2.0 {
            self.fell(self.turn.due().min(1.0));
        }
    }
    fn fell(&mut self, at: f64) {
        let turn = &mut self.turn;
        turn.fall.clear();
        turn.fall.extend(self.t.v.iter().zip(self.s.v.iter().zip(&self.old_v)).map(|(t, (s, o))| t - (s + at * (s - o))));
        turn.fell = turn.fall.iter().any(|d| d.abs() > 0.1) && turn.bends(&turn.fall);
    }
    /// A sample with a turn in it, if one is due within `soon` samples: straight on to that moment, then the rest of the sample from the other side.
    fn turn_round(&mut self, inputs: &[f64], knobs: &[f64], soon: f64) -> bool {
        let at = self.turn.due();
        if at > soon || jumped(&self.x_was, inputs) || !self.turn.falls.iter().any(|f| self.turn.bends(f)) {
            return false;
        }
        if self.turn.tip.is_some() && soon == 1.0 {
            // Not every state that weakens ends: a reset that lets go looks the same.
            self.turn.ask = true;
            self.advance(inputs, knobs);
            self.turn.ask = false;
            if self.ok {
                return true;
            }
        }
        self.ok = false;
        let (at, whole) = (if at < 1.5 { at.min(1.0) } else { 0.5 }, self.h); // no telling: the middle is the best guess
        self.hold.v.copy_from_slice(&self.s.v);
        self.euler = true;
        let n = self.turn.falls.len();
        // The fall itself takes a moment, since small capacitors have to follow. Near the end of the sample it gets more time than is left,
        // and starts from as much further along: before a turn an oscillator moves one way, after it back.
        'found: for least in [0.1, 0.4, 1.0] {
            if least > 0.1 && least <= 1.0 - at {
                continue; // tried already
            }
            let rest = f64::max(1.0 - at, least);
            let from = at + (rest - (1.0 - at));
            for ((s, was), o) in self.s.v.iter_mut().zip(&self.hold.v).zip(&self.old_v) {
                *s = was + from * (was - o);
            }
            for ((n, was), x) in self.inputs.iter().zip(&self.x_was).zip(inputs) {
                self.s.v[*n] = was + at * (x - was);
            }
            self.h = whole * rest;
            for i in 1..=n {
                let i = (self.turn.last + i) % n; // mostly they take turns
                if !self.turn.bends(&self.turn.falls[i]) {
                    continue;
                }
                self.turn.try_fall = Some(i);
                self.advance(inputs, knobs);
                let (mut along, mut full) = (0.0, 0.0);
                for ((t, s), d) in self.t.v.iter().zip(&self.s.v).zip(&self.turn.falls[i]) {
                    along += (t - s) * d;
                    full += d * d;
                }
                self.ok &= along > 0.5 * full; // else it only slid back to where it came from
                if self.ok {
                    break 'found;
                }
            }
        }
        self.turn.try_fall = None;
        self.s.v.copy_from_slice(&self.hold.v);
        self.h = whole;
        self.euler = false;
        if self.ok {
            self.fell(at);
        }
        self.ok
    }
    fn sample_in_slices(&mut self, inputs: &[f64], knobs: &[f64]) {
        let whole = self.h;
        self.hold.v.copy_from_slice(&self.s.v);
        self.hold.ic.copy_from_slice(&self.s.ic);
        self.euler = true;
        let (mut done, mut slice) = (0.0, 0.25);
        let (mut x, mut k) = (std::mem::take(&mut self.x_mid), std::mem::take(&mut self.k_mid));
        for _ in 0..MOST_SLICES {
            let to = f64::min(done + slice, 1.0);
            let mix = |mid: &mut [f64], a: &[f64], b: &[f64]| mid.iter_mut().zip(a.iter().zip(b)).for_each(|(m, (a, b))| *m = a + (b - a) * to);
            mix(&mut x, &self.x_was, inputs);
            mix(&mut k, &self.k_was, knobs);
            self.h = whole * (to - done);
            self.advance(&x, &k);
            if self.ok {
                done = to;
                if done == 1.0 {
                    break;
                }
                self.s.v.copy_from_slice(&self.t.v);
                self.s.ic.copy_from_slice(&self.t.ic);
                slice *= 2.0;
            } else {
                slice *= 0.25;
                if slice < 1e-9 {
                    break;
                }
            }
        }
        self.ok = done == 1.0;
        if !self.ok {
            // give up on this one: stay at the last slice that worked rather than at a half-finished guess
            std::mem::swap(&mut self.t, &mut self.s);
        }
        (self.x_mid, self.k_mid) = (x, k);
        self.s.v.copy_from_slice(&self.hold.v);
        self.s.ic.copy_from_slice(&self.hold.ic);
        self.h = whole;
        self.euler = false;
        self.cut += 1;
    }

    /// The voltage changes that would cancel `f` if every part were a straight line.
    fn newton_step(&mut self, knobs: &[f64]) -> bool {
        let n = self.unknown.len();
        self.by_dense = false;
        if let Some(lu) = &mut self.lu {
            if lu.solve(&mut self.jac, &mut self.f[..n], &mut self.dx) {
                return true;
            }
            // a pivot vanished: do this one the slow way, from the unreduced equations
            self.by_dense = true;
            std::mem::swap(&mut self.raw, &mut self.base);
            self.curved(knobs);
            std::mem::swap(&mut self.raw, &mut self.base);
            self.f[..n].iter_mut().for_each(|f| *f = -*f);
            let lu = self.lu.as_ref().unwrap();
            for r in 0..n {
                for c in 0..n {
                    let s = lu.at(r, c);
                    self.full[r * n + c] = if s < lu.used { self.jac[s] } else { 0.0 };
                }
            }
        } else {
            self.full.copy_from_slice(&self.jac[..n * n]);
        }
        dense(n, &mut self.full, &mut self.f[..n], &mut self.dx)
    }

    /// `conductances`, or what it found before for this step. After every change of a `latch` the same two short steps follow, and then a whole one again.
    fn stepped(&mut self, knobs: &[f64]) {
        if self.latches.is_empty() || self.lu.is_none() || self.power != 1.0 {
            return self.conductances(knobs);
        }
        if self.key_knobs != knobs || self.key.0 == 0.0 {
            self.kept.clear();
        }
        let key = (self.h, self.euler);
        let lu = self.lu.as_mut().unwrap();
        if let Some(k) = self.kept.iter().find(|k| k.key == key) {
            self.raw.copy_from_slice(&k.raw);
            self.base.copy_from_slice(&k.base);
            lu.reduced().copy_from_slice(&k.inv);
            for d in &mut self.devs {
                if let Dev::Cap { c, g, .. } = d {
                    *g = if self.euler { *c / self.h } else { 2.0 * *c / self.h };
                }
            }
            self.key = key;
            return;
        }
        self.conductances(knobs);
        if self.kept.len() < 3 && latch::comes_back(key, self.whole) {
            self.kept.push(Kept { key, raw: self.raw.clone(), base: self.base.clone(), inv: self.lu.as_mut().unwrap().reduced().to_vec() });
        }
    }

    /// The slopes that only change with the knobs and the step: resistors, pots, capacitors. Prepared for the solver.
    fn conductances(&mut self, knobs: &[f64]) {
        self.key = (self.h, self.euler);
        self.key_knobs.copy_from_slice(knobs);
        self.raw.fill(0.0);
        let (raw, h, none) = (&mut self.raw, self.h, self.none);
        let mut stamp = |j: &[usize], g: f64| {
            raw[j[0]] += g;
            raw[j[1]] -= g;
            raw[j[2]] -= g;
            raw[j[3]] += g;
        };
        for d in &mut self.devs {
            match d {
                Dev::Res { g, j, .. } => stamp(j, *g),
                Dev::Pot { r, end, taper, knob, g, j, .. } => {
                    let x = turn(knobs[*knob], *taper);
                    *g = [1.0 / (*end + *r * (1.0 - x)), 1.0 / (*end + *r * x)];
                    stamp(&j[..4], g[0]);
                    stamp(&j[4..], g[1]);
                }
                Dev::Cap { c, g, j, .. } => {
                    *g = if self.euler { *c / h } else { 2.0 * *c / h };
                    stamp(j, *g);
                }
                Dev::Bjt { m, j, .. } => {
                    stamp(&[j[4], j[5], j[7], j[8]], m.cje / h);
                    stamp(&[j[4], j[3], j[1], j[0]], m.cjc / h);
                    stamp(&[j[0], j[2], j[6], j[8]], m.cce / h);
                }
                Dev::Diode { c, j, .. } => stamp(j, *c / h),
                Dev::Opamp { k, j, .. } => {
                    stamp(&[j[2], none, none, none], k.cc / h + k.gm / k.a0);
                    stamp(&[j[4], j[3], none, none], 1.0 / 50.0);
                }
                Dev::Norton { .. } | Dev::Volts { .. } | Dev::Amps { .. } => {}
            }
        }
        for d in &self.devs {
            match d {
                Dev::Volts { jn, j, f, still, .. } => {
                    raw[*jn] = 1.0;
                    if *still {
                        j.iter().zip(f.eval(&self.t.v, knobs).1).for_each(|(j, g)| raw[*j] -= g);
                    }
                }
                Dev::Amps { j, f, still: true, .. } => for (j, g) in j.iter().zip(f.eval(&self.t.v, knobs).1) {
                    raw[j.0] += g;
                    raw[j.1] -= g;
                },
                _ => {}
            }
        }
        self.base.copy_from_slice(&self.raw);
        if let Some(lu) = &mut self.lu {
            lu.reduce(&mut self.base); // if a pivot vanished here, `solve` finds nonsense or fails, and `dense` takes over
        }
    }

    /// What stays put during one sample: the currents capacitors remember, and formulas that are straight lines.
    fn linear(&mut self, knobs: &[f64]) {
        let (row, s) = (&self.row, &self.s);
        self.f0.fill(0.0);
        let last = self.f0.len() - 1;
        let r = |n: usize| row[n].min(last);
        for o in &self.chips {
            o.n.iter().zip(o.src).for_each(|(n, i)| self.f0[r(*n)] -= i);
        }
        let v = &self.t.v;
        let work_out = |f: &Expr| {
            let (y, g) = f.eval(v, knobs);
            (y - f.deps.iter().zip(&g).map(|(d, g)| v[*d] * g).sum::<f64>(), g)
        };
        for d in &mut self.devs {
            match d {
                Dev::Cap { a, b, c, i, .. } => {
                    let hist = if self.euler { *c / self.h * (s.v[*a] - s.v[*b]) } else { 2.0 * *c / self.h * (s.v[*a] - s.v[*b]) + s.ic[*i] };
                    flow(&mut self.f0, r(*a), r(*b), -hist);
                }
                Dev::Opamp { x, k, .. } => self.f0[r(*x)] -= k.cc / self.h * s.v[*x],
                Dev::Volts { f, line: Some(l), .. } | Dev::Amps { f, line: Some(l), .. } => *l = work_out(f),
                _ => {}
            }
        }
    }

    /// Fill `jac` and `f` (the sum of currents leaving each node) at the trial voltages. True if a junction was held back.
    fn curved(&mut self, knobs: &[f64]) -> bool {
        let (v, row) = (&self.t.v, &self.row);
        let last = self.f0.len() - 1;
        let r = |n: usize| row[n].min(last);
        self.jac.copy_from_slice(&self.base);
        self.f.copy_from_slice(&self.f0);
        let (f, jac, h) = (&mut self.f, &mut self.jac, self.h);
        let mut limited = false;
        let was = &self.s.v;
        let change = |a: usize, b: usize| (v[a] - v[b]) - (was[a] - was[b]);
        for d in &self.devs {
            match d {
                Dev::Bjt { c, b, e, m, sign, lim, .. } => {
                    let l = &mut self.lim[*lim..lim + 2];
                    limited |= limit(&mut l[0], sign * (v[*b] - v[*e]), VT, m.knee) | limit(&mut l[1], sign * (v[*b] - v[*c]), VT, m.knee);
                    self.args[*lim..lim + 3].copy_from_slice(&m.args(l[0], l[1]));
                }
                Dev::Diode { a, b, nvt, knee, lim, .. } => {
                    let l = &mut self.lim[*lim];
                    limited |= limit(l, v[*a] - v[*b], *nvt, *knee);
                    self.args[*lim] = *l / nvt;
                }
                _ => {}
            }
        }
        exp_all(&self.args, &mut self.exps);
        for d in &self.devs {
            match d {
                Dev::Res { a, b, g, .. } => flow(f, r(*a), r(*b), g * (v[*a] - v[*b])),
                Dev::Pot { a, w, b, g, .. } => {
                    flow(f, r(*a), r(*w), g[0] * (v[*a] - v[*w]));
                    flow(f, r(*w), r(*b), g[1] * (v[*w] - v[*b]));
                }
                Dev::Cap { a, b, g, .. } => flow(f, r(*a), r(*b), g * (v[*a] - v[*b])),
                Dev::Bjt { c, b, e, m, sign, lim, j } => {
                    let (ube, ubc) = (sign * (v[*b] - v[*e]), sign * (v[*b] - v[*c]));
                    let (vbe, vbc) = (self.lim[*lim], self.lim[lim + 1]);
                    let (ic, ib, g) = m.currents(vbe, vbc, &self.exps[*lim..lim + 3]);
                    let [gce, gcc, gbe, gbc] = g; // slopes of ic and ib against vbe and vbc
                    let ic = ic + gce * (ube - vbe) + gcc * (ubc - vbc);
                    let ib = ib + gbe * (ube - vbe) + gbc * (ubc - vbc);
                    f[r(*c)] += sign * ic;
                    f[r(*b)] += sign * ib;
                    f[r(*e)] -= sign * (ic + ib);
                    flow(f, r(*b), r(*e), m.cje / h * change(*b, *e));
                    flow(f, r(*b), r(*c), m.cjc / h * change(*b, *c));
                    flow(f, r(*c), r(*e), m.cce / h * change(*c, *e));
                    let (dc, db) = ([-gcc, gce + gcc, -gce], [-gbc, gbe + gbc, -gbe]);
                    for i in 0..3 {
                        jac[j[i]] += dc[i];
                        jac[j[3 + i]] += db[i];
                        jac[j[6 + i]] -= dc[i] + db[i];
                    }
                }
                Dev::Diode { a, b, is, nvt, c, lim, j, .. } => {
                    let u = v[*a] - v[*b];
                    let (l, e) = (&self.lim[*lim], self.exps[*lim]);
                    let g = is * e / nvt + GMIN;
                    flow(f, r(*a), r(*b), is * (e - 1.0) + GMIN * *l + g * (u - *l) + c / h * change(*a, *b));
                    jac[j[0]] += g;
                    jac[j[1]] -= g;
                    jac[j[2]] -= g;
                    jac[j[3]] += g;
                }
                Dev::Opamp { p, m, o, x, k, lim, j } => {
                    let u = k.gm * (v[*p] - v[*m] + k.push(was[*p])) / k.imax;
                    let (at, stop) = aim(k, h, k.cc / h * was[*x], self.lim[*lim], u);
                    self.lim[*lim] = at;
                    limited |= at != u;
                    let t = curve(at);
                    let slope = (1.0 - t * t).max(LEAST_SLOPE);
                    let g = k.gm * slope;
                    let t = t + slope * (u - at);
                    let over = if stop != 0.0 { v[*x] - k.stop(stop) } else { 0.0 };
                    f[r(*x)] += (k.cc / h + k.gm / k.a0) * v[*x] - k.imax * t + 1e-2 * over;
                    jac[j[0]] -= g;
                    jac[j[1]] += g;
                    jac[j[2]] += if stop != 0.0 { 1e-2 } else { 0.0 };
                    f[r(*o)] += (v[*o] - v[*x]) / 50.0;
                }
                Dev::Norton { n, j } => {
                    let (i, g) = norton(n.map(|n| v[n]));
                    n.iter().zip(i).for_each(|(n, i)| f[r(*n)] += i);
                    j.iter().zip(g).for_each(|(j, g)| jac[*j] += g);
                }
                Dev::Amps { a, b, f: e, line: Some(l), still, j } => {
                    flow(f, r(*a), r(*b), straight(e, l, v));
                    if *still {
                        continue;
                    }
                    for (j, g) in j.iter().zip(&l.1) {
                        jac[j.0] += g;
                        jac[j.1] -= g;
                    }
                }
                Dev::Amps { a, b, f: e, j, .. } => {
                    let (i, g) = e.eval(v, knobs);
                    flow(f, r(*a), r(*b), i);
                    for (j, g) in j.iter().zip(g) {
                        jac[j.0] += g;
                        jac[j.1] -= g;
                    }
                }
                Dev::Volts { .. } => {}
            }
        }
        for d in &self.devs {
            if let Dev::Volts { node, f: e, line, still, j, .. } = d {
                if let Some(l) = line {
                    f[r(*node)] = v[*node] - straight(e, l, v);
                    if !still {
                        j.iter().zip(&l.1).for_each(|(j, g)| jac[*j] -= g);
                    }
                    continue;
                }
                let (u, g) = e.eval(v, knobs);
                f[r(*node)] = v[*node] - u;
                for (j, g) in j.iter().zip(g) {
                    jac[*j] -= g;
                }
            }
        }
        limited
    }

    pub fn nodes(&self) -> &[String] {
        &self.names
    }
    /// Steady current through each part at the given node voltages, in amps: from the first node to the second, or into the
    /// collector. None for capacitors and voltage sources.
    pub fn currents(&self, v: &[f64], knobs: &[f64]) -> Vec<(&str, Option<f64>)> {
        let i = |d: &Dev| match d {
            Dev::Res { a, b, g, .. } => Some(g * (v[*a] - v[*b])),
            Dev::Pot { a, w, r, end, taper, knob, .. } => Some((v[*a] - v[*w]) / (end + r * (1.0 - turn(knobs[*knob], *taper)))),
            Dev::Bjt { c, b, e, m, sign, .. } => {
                let (be, bc) = (sign * (v[*b] - v[*e]), sign * (v[*b] - v[*c]));
                Some(sign * m.currents(be, bc, &m.args(be, bc).map(f64::exp)).0)
            }
            Dev::Diode { a, b, is, nvt, .. } => Some(is * (((v[*a] - v[*b]) / nvt).exp() - 1.0)),
            Dev::Opamp { o, x, .. } => Some((v[*x] - v[*o]) / 50.0),
            Dev::Norton { n, .. } => Some(-norton(n.map(|n| v[n])).0[1]), // out of the output pin
            Dev::Amps { f, .. } => Some(f.eval(v, knobs).0),
            Dev::Cap { .. } | Dev::Volts { .. } => None,
        };
        let mut all: Vec<_> = self.refs.iter().map(String::as_str).zip(self.devs.iter().map(i)).collect();
        for (o, i) in self.chips.iter().filter_map(|o| Some((o, o.charging(o.n.map(|n| v[n]))?))) {
            all[o.dev].1 = Some(i); // what charges its capacitor
        }
        all
    }
    /// The part behind each entry of `currents`. Sources with a known voltage are not in it.
    pub fn part_refs(&self) -> &[String] {
        &self.refs
    }
    pub fn size(&self) -> (usize, usize) {
        (self.unknown.len(), self.lu.as_ref().map_or(0, |l| l.cost()))
    }
}

/// Entries of `norton`'s slopes: (node whose balance, node whose voltage).
const NORTON: [(usize, usize); 11] = [(0, 0), (0, 2), (1, 0), (1, 1), (1, 2), (1, 3), (2, 0), (2, 1), (2, 2), (3, 1), (3, 3)];
/// Currents leaving the four nodes, and their slopes. A 4 uA load from the supply to the inner node, which gives up 0.8 V below the
/// supply; an output that follows the inner node, pulls up hard and pulls down with 1.3 mA. Nothing flows without a supply.
#[inline(always)]
fn norton([x, o, top, ground]: [f64; 4]) -> ([f64; 4], [f64; NORTON.len()]) {
    #[inline(always)]
    fn tanh(x: f64) -> (f64, f64) {
        let e = exp_one(2.0 * if x > 20.0 { 20.0 } else if x < -20.0 { -20.0 } else { x });
        let t = (e - 1.0) / (e + 1.0);
        (t, 1.0 - t * t)
    }
    let (load, dl) = tanh((top - 0.8 - x) / 0.2);
    let (load, dl) = (4e-6 * load, 4e-6 / 0.2 * dl);
    let u = (x - o) / 0.05;
    let e = exp_one(if u < 0.0 { u } else { 0.0 });
    let (y, dy) = (1.3e-3 * (e + if u > 0.0 { u } else { 0.0 }), 1.3e-3 / 0.05 * if u > 0.0 { 1.0 } else { e });
    let left = if top > o { top - o } else { 0.0 };
    let (s, ds) = tanh(left / 0.2);
    let ds = if top > o { ds / 0.2 } else { 0.0 };
    let (up, ux, uo, ut) = (y * s, dy * s, -dy * s - y * ds, y * ds);
    let (down, dd) = tanh((o - ground) / 0.1);
    let (down, dd) = (1.3e-3 * down, 1.3e-3 / 0.1 * dd);
    ([-load, down - up, load + up, -down], [dl, -dl, -ux, dd - uo, -ut, -dd, ux - dl, uo, dl + ut, -dd, dd])
}

/// e^x for a whole list, written so that the compiler can do several at once. Relative error below 1e-14 for |x| < 700.
fn exp_all(x: &[f64], y: &mut [f64]) {
    x.iter().zip(y).for_each(|(x, y)| *y = exp_one(*x));
}
#[inline(always)]
fn exp_one(x: f64) -> f64 {
        const ROUND: f64 = 6755399441055744.0; // adding it leaves the nearest whole number in the lowest bits
        let x = if x > 700.0 { 700.0 } else if x < -700.0 { -700.0 } else { x };
        let t = x * std::f64::consts::LOG2_E + ROUND;
        let k = t - ROUND;
        let r = (x - k * 6.93147180369123816490e-01) - k * 1.90821492927058770002e-10;
        let p = 1.0 / 39916800.0;
        let p = p * r + 1.0 / 3628800.0;
        let p = p * r + 1.0 / 362880.0;
        let p = p * r + 1.0 / 40320.0;
        let p = p * r + 1.0 / 5040.0;
        let p = p * r + 1.0 / 720.0;
        let p = p * r + 1.0 / 120.0;
        let p = p * r + 1.0 / 24.0;
        let p = p * r + 1.0 / 6.0;
        let p = p * r + 0.5;
        let p = p * r + 1.0;
        let p = p * r + 1.0;
        p * f64::from_bits(t.to_bits().wrapping_add(1023) << 52)
}

fn straight(f: &Expr, l: &Line, v: &[f64]) -> f64 {
    l.0 + f.deps.iter().zip(&l.1).map(|(d, g)| v[*d] * g).sum::<f64>()
}

fn flow(f: &mut [f64], a: usize, b: usize, i: f64) {
    f[a] += i;
    f[b] -= i;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Taper {
    Linear,
    Audio,
    /// also sold as antilog, or C: quick at first, fine at the end
    ReverseAudio,
}
impl Taper {
    pub fn of(name: Option<&str>) -> Result<Taper, String> {
        Ok(match name {
            None => Taper::Linear,
            Some("audio") => Taper::Audio,
            Some("reverse audio") => Taper::ReverseAudio,
            Some(t) => return Err(format!("no pot taper called '{t}'")),
        })
    }
}

/// How far along its track a pot's wiper sits. Half way: 10 % with audio taper, 90 % with reverse audio.
pub fn turn(knob: f64, taper: Taper) -> f64 {
    let x = knob.clamp(0.0, 1.0);
    let audio = |x: f64| (81f64.powf(x) - 1.0) / 80.0;
    match taper {
        Taper::Linear => x,
        Taper::Audio => audio(x),
        Taper::ReverseAudio => 1.0 - audio(1.0 - x),
    }
}

/// An input that moved this far (volts) within a sample did not slide there, it jumped.
fn jumped(was: &[f64], now: &[f64]) -> bool {
    was.iter().zip(now).any(|(a, b)| (a - b).abs() > 0.1)
}

/// The outcome of `conductances` for one step.
#[derive(Clone)]
struct Kept { key: (f64, bool), raw: Vec<f64>, base: Vec<f64>, inv: Vec<f64> }

/// Where a junction's current starts to run away.
fn knee(vt: f64, is: f64) -> f64 {
    vt * (vt / (std::f64::consts::SQRT_2 * is)).ln()
}

/// SPICE's pnjlim: a junction's current is exponential, so its voltage may only rise by a little per pass. Returns true if held.
fn limit(last: &mut f64, new: f64, vt: f64, crit: f64) -> bool {
    let mut v = new;
    if new > crit && (new - *last).abs() > 2.0 * vt {
        v = if *last > 0.0 {
            let arg = 1.0 + (new - *last) / vt;
            if arg > 0.0 { *last + vt * arg.ln() } else { crit }
        } else {
            vt * (new / vt).max(1.0).ln()
        };
    }
    *last = v;
    (v - new).abs() > 1e-9
}

/// The same for an op-amp. Within one sample its inner node is a fixed curve of its input voltage: a steep ramp between two flat stops.
/// Seen from one stop the solution seems to lie far beyond the other, and back again, for ever; so stop on the ramp on the way.
/// Voltages in units of the input stage's linear range. `keep` = what the inner node still holds of the sample before.
/// Returns where to put the straight stand-in, and which stop holds the inner node there: -1, 0 or 1.
#[inline(always)]
fn aim(k: &Opamp, h: f64, keep: f64, last: f64, new: f64) -> (f64, f64) {
    let [top, low] = [k.top, k.low].map(|v| v * (k.cc / h + k.gm / k.a0));
    let near = 0.999 * top.min(low) - keep.abs();
    let stop = |u: f64| {
        // tanh(u) is never above u: this near the middle it can't be at a stop, and that is where feedback keeps it
        if k.imax * u.abs() < near { return 0.0 }
        let i = k.imax * curve(u) + keep;
        (i > top) as i32 as f64 - (i < -low) as i32 as f64
    };
    // the input voltage at which the inner node gets the current `i`, as far as the input stage can give it
    let input = |i: f64| {
        let t = (i / k.imax).clamp(-0.96, 0.96);
        0.5 * ((1.0 + t) / (1.0 - t)).ln()
    };
    // Across the middle from further out than 1 (Newton's method on tanh overshoots from 1.09 on): look at the middle first. From there it cannot
    // overshoot; otherwise the guess may jump to and fro for ever, as with an op-amp that races at full speed.
    let new = if last.abs() > 1.0 && last * new < 0.0 {
        0.0
    } else if last.abs() < 2.0 && new.abs() > 2.0 {
        2.0 * new.signum()
    } else {
        new
    };
    let (from, to) = (stop(last), stop(new));
    if from * to < 0.0 {
        let middle = if low < 0.0 { 0.5 * (top - low) } else { 0.0 };
        return (input(middle - keep), 0.0);
    }
    if from == 0.0 && to != 0.0 {
        // look at the corner first: the ramp is not quite straight, and may have overshot it
        let corner = input(if to > 0.0 { top } else { -low } - keep);
        if (last - corner).abs() > 1e-9 && (new - last) * (corner - last) > 0.0 {
            return (corner, 0.0);
        }
    }
    (new, to)
}
#[inline(always)]
fn curve(u: f64) -> f64 {
    let e = exp_one(2.0 * if u > 20.0 { 20.0 } else if u < -20.0 { -20.0 } else { u });
    (e - 1.0) / (e + 1.0)
}

impl Opamp {
    /// Volts added between the inputs once in+ was too low in the last sample: more than any signal, so the output goes up.
    #[inline(always)]
    fn push(&self, plus: f64) -> f64 {
        if plus < self.flip { 60.0 } else { 0.0 }
    }
    /// Voltage of the inner node's stop: 1 = upper, -1 = lower
    #[inline(always)]
    fn stop(&self, which: f64) -> f64 {
        if which > 0.0 { self.top } else { -self.low }
    }
}
impl Bjt {
    fn args(&self, vbe: f64, vbc: f64) -> [f64; 3] {
        [vbe / VT, vbc / VT, vbe / (self.ne * VT)]
    }
    /// Gummel-Poon: collector and base current, and their slopes [dic/dvbe, dic/dvbc, dib/dvbe, dib/dvbc].
    /// `e` = the exponentials of `args`.
    fn currents(&self, vbe: f64, vbc: f64, e: &[f64]) -> (f64, f64, [f64; 4]) {
        let (ef, er, el) = (e[0], e[1], e[2]);
        let (fi, fg) = (self.is * (ef - 1.0) + GMIN * vbe, self.is * ef / VT + GMIN);
        let (ri, rg) = (self.is * (er - 1.0) + GMIN * vbc, self.is * er / VT + GMIN);
        let (li, lg) = (self.ise * (el - 1.0), self.ise * el / (self.ne * VT));
        let q1 = 1.0 / (1.0 - vbc / self.vaf);
        let q2 = fi / self.ikf;
        let root = (1.0 + 4.0 * q2).max(1e-12).sqrt();
        let qb = q1 * (1.0 + root) / 2.0;
        let (qb_be, qb_bc) = (q1 * fg / (self.ikf * root), q1 * qb / self.vaf);
        let it = (fi - ri) / qb;
        let ic = it - ri / self.br;
        let ib = fi / self.bf + li + ri / self.br;
        (ic, ib, [(fg - it * qb_be) / qb, (-rg - it * qb_bc) / qb - rg / self.br, fg / self.bf + lg, rg / self.br])
    }
}

impl Block for Circuit {
    fn prepare(&mut self, sample_rate: f64) {
        self.h = 1.0 / sample_rate;
        self.whole = self.h;
        self.split.iter_mut().for_each(|s| s.prepare(sample_rate));
        self.kept.clear();
        (self.failed, self.passes, self.cut) = (0, 0, 0);
        self.reset();
    }
    fn reset(&mut self) {
        self.s.v.copy_from_slice(&self.start.v);
        self.s.ic.copy_from_slice(&self.start.ic);
        self.t.v.copy_from_slice(&self.start.v);
        self.t.ic.copy_from_slice(&self.start.ic);
        self.old_v.copy_from_slice(&self.start.v);
        self.turn.forget();
        self.x_was.copy_from_slice(&self.still);
        self.k_was.copy_from_slice(&self.defaults);
        self.ok = true;
    }
    fn eval(&mut self, inputs: &[f64], knobs: &[f64], outputs: &mut [f64]) {
        self.x_now.copy_from_slice(inputs);
        self.k_now.copy_from_slice(knobs);
        self.chips(self.h);
        self.turn.fell = false;
        self.fix.fill([0.0; 2]);
        self.sample(inputs, knobs);
        self.remember();
        for (o, n) in outputs.iter_mut().zip(&self.outputs) {
            *o = self.t.v[*n];
        }
        if !self.latches.is_empty() {
            let at = self.fixes();
            for (k, (o, f)) in outputs.iter_mut().zip(&self.fix).enumerate() {
                let [now, next] = [self.s.ic[at + 2 * k + 1] + f[0], f[1]];
                (self.t.ic[at + 2 * k], self.t.ic[at + 2 * k + 1]) = (now, next);
                *o = self.s.v[self.outputs[k]] + now;
            }
        }
    }
    fn commit(&mut self) {
        if self.turn.sign != 0.0 {
            self.turn.bend.clear();
            self.turn.bend.extend(self.t.v.iter().zip(self.s.v.iter().zip(&self.old_v)).map(|(t, (s, o))| t - 2.0 * s + o));
        }
        // nothing carries on in the direction of a fall
        let jump = self.turn.sign != 0.0 && jumped(&self.x_was, &self.x_now);
        self.old_v.copy_from_slice(if self.turn.fell || jump || self.turn.sign == 0.0 && self.t.v.iter().zip(&self.s.v).any(|(t, s)| (t - s).abs() > LEAP) { &self.t.v } else { &self.s.v });
        self.turn.commit();
        if jump {
            self.turn.start_over();
        }
        self.s.v.copy_from_slice(&self.t.v);
        self.s.ic.copy_from_slice(&self.t.ic);
        self.failed += !self.ok as u64;
        self.x_was.copy_from_slice(&self.x_now);
        self.k_was.copy_from_slice(&self.k_now);
    }
    fn failures(&self) -> u64 {
        self.failed
    }
    fn in_loop(&mut self, yes: bool) {
        self.tol = if yes { TOL_LOOP } else if self.quick { TOL_DRAFT } else if self.noise { TOL_NOISY } else { TOL };
    }
    fn taps(&self) -> &[f64] {
        &self.s.v
    }
    fn cap_currents(&self) -> &[f64] {
        &self.s.ic
    }
    fn rest(&self) -> &[f64] {
        &self.start.v
    }
    fn take_state(&mut self, v: &[f64], ic: &[f64], rest: &[f64]) -> bool {
        if v.len() != self.s.v.len() || rest.len() != v.len() || ic.len() != self.s.ic.len() {
            return false;
        }
        for (i, x) in self.s.v.iter_mut().enumerate() {
            *x = self.start.v[i] + (v[i] - rest[i]);
        }
        self.old_v.copy_from_slice(&self.s.v);
        self.turn.forget();
        self.s.ic.copy_from_slice(ic);
        self.chips.iter().enumerate().for_each(|(k, o)| o.taken_over(&mut self.s.ic[self.n_cap + k * chip::STATE]));
        true
    }
}

#[cfg(test)]
mod kept {
    use super::*;
    /// A copy of a kept circuit plays, to the last bit, what one built from the start plays: with the random numbers of its own voice and block.
    #[test]
    fn copies_play_like_new_ones() {
        let quiet = Spread { noise: false, drift: 0.0, ..Spread::default() };
        let live = Spread { noise: true, drift: 3.0, seed: 7, ..Spread::default() };
        let loose = Spread { resistors: 2.0, capacitors: 5.0, transistors: 10.0, noise: true, ..live };
        std::thread::scope(|s| for kind in ["echo3205", "tapeecho", "sh101_lfo", "acid_filter", "sh101_vco"] {
            s.spawn(move || {
                let spec = crate::blocks::spec(kind).unwrap();
                let none = BTreeMap::new();
                let play = |c: Circuit| {
                    let mut c = c;
                    c.prepare(192e3);
                    let mut b = bank::bank(vec![c]);
                    let (n, m) = (spec.inputs.len(), spec.outputs.len());
                    let knobs: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
                    let mut y = vec![0.0; m];
                    (0..3000).flat_map(|i| { b.eval(&vec![(i as f64 * 0.01).sin(); n], &knobs, &mut y); b.commit(); y.clone() }).collect::<Vec<f64>>()
                };
                for (id, voice, spread) in [("a", 0, quiet), ("b", 1, live), ("c", 0, live), ("c", 0, loose), ("d", 1, loose), ("d", 1, loose)] {
                    let own = play(Circuit::build_in_order(&spec, &none, id, voice, &spread, bank::frozen::order(kind)).unwrap());
                    let kept = play(Circuit::build_voice(&spec, &none, id, voice, &spread).unwrap());
                    assert!(own.iter().zip(&kept).all(|(a, b)| a.to_bits() == b.to_bits()), "{kind} {id} {voice}");
                }
            });
        });
    }
}

#[cfg(test)]
mod looped {
    use super::*;
    /// In a feedback loop between blocks a circuit is asked several times per sample. The code written for its wiring answers what the general solver does.
    #[test]
    fn both_solvers_agree() {
        std::thread::scope(|s| for kind in ["buzzy_filter", "ladder", "growler_parts", "gritty_multi", "brass_filter"] {
            s.spawn(move || {
                let spec = crate::blocks::spec(kind).unwrap();
                let knobs: Vec<f64> = spec.knobs.iter().map(|k| k.default).collect();
                let play = |fast: bool| {
                    let mut c = Circuit::build(&spec, &BTreeMap::new()).unwrap();
                    c.prepare(192e3);
                    let mut b: Box<dyn Block> = if fast { Box::new(bank::Alone::new(c)) } else { Box::new(c) };
                    b.in_loop(true);
                    let (mut x, mut y) = (vec![0.0; spec.inputs.len()], vec![0.0; spec.outputs.len()]);
                    let out: Vec<f64> = (0..20000).map(|i| {
                        let saw = 5.0 * ((i as f64 * 110.0 / 192e3).fract() - 0.5);
                        for guess in [0.3, 0.0] { // the second one counts
                            x[0] = saw + guess;
                            b.eval(&x, &knobs, &mut y);
                        }
                        b.commit();
                        y[0]
                    }).collect();
                    assert_eq!(b.failures(), 0, "{kind}");
                    assert!(b.taps().len() == b.rest().len());
                    out
                };
                let (a, b) = (play(true), play(false));
                let far = a.iter().zip(&b).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
                let loud = b[10000..].iter().fold(0.0f64, |m, x| m.max(x.abs()));
                eprintln!("{kind}: {far:.1e} of {loud:.2} V");
                assert!(far < 1e-5 && loud > 1e-3, "{kind}: {far} of {loud}");
            });
        });
    }
}
