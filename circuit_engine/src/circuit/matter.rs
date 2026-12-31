// Owner: SENDAI (created 2026-12-29). Spec: SAO/docs/superpowers/specs/2026-12-23-modular-circuit-builder-design.md §14b
//! Which parts matter? Every part in turn is put a little off its printed value, the circuit plays the same sound again, and all bins from 20 Hz to
//! 20 kHz are compared. That hears what a slope at the resting point can't: harmonics and sidebands, with the controls moving. (The question is from
//! sindr's `sensitivity.rs`, which answers it for small signals. No code of it is used.)
use super::{bank::{self, bank}, knee, Bjt, Circuit, Dev, Spread, VT};
use crate::block::{Block, BlockSpec};
use std::{collections::BTreeMap, f64::consts::PI, sync::{atomic::{AtomicUsize, Ordering}, Mutex}};

const RATE: f64 = 96e3;
const N: usize = 1 << 15;
const BIN: f64 = RATE / N as f64;

/// How far off a part is put, in percent: the usual classes of parts.
pub const RESISTOR: f64 = 5.0;
pub const CAPACITOR: f64 = 10.0;
/// Saturation current; the gain goes along.
pub const TRANSISTOR: f64 = 20.0;

const ALONE: &str = "something runs by itself in it with these knobs (an oscillator, a clock or a whistle), so the smallest change moves everything";

#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub part: String,
    /// How much louder it gets, in dB.
    pub level: f64,
    /// Everything else that changes, all bins together, in dB below the sound. -20 is another sound, below -60 hardly anything.
    pub colour: f64,
}
impl Change {
    /// How far the sound moves altogether, level included, in dB below the sound.
    pub fn all(&self) -> f64 {
        10.0 * ((10f64.powf(self.level / 20.0) - 1.0).powi(2) + 10f64.powf(self.colour / 10.0)).log10()
    }
}
#[derive(Debug, Clone)]
pub struct Matter {
    /// The part that matters most comes first.
    pub parts: Vec<Change>,
    /// `colour` for a change of a millionth. Nothing near it means anything.
    pub floor: f64,
}

impl Circuit {
    fn put_off(&mut self, part: &str, by: Option<f64>) {
        for (r, d) in self.refs.iter().zip(&mut self.devs).filter(|(r, _)| *r == part) {
            debug_assert_eq!(r, part);
            let up = |percent: f64| 1.0 + by.unwrap_or(percent) / 100.0;
            match d {
                Dev::Res { g, .. } => *g /= up(RESISTOR),
                Dev::Pot { r, .. } => *r *= up(RESISTOR),
                Dev::Cap { c, .. } => *c *= up(CAPACITOR),
                Dev::Bjt { m, .. } => {
                    let is = m.is * up(TRANSISTOR);
                    *m = Bjt { is, bf: m.bf * up(TRANSISTOR), knee: knee(VT, is), ..*m };
                }
                Dev::Diode { is, nvt, knee: k, .. } => {
                    *is *= up(TRANSISTOR);
                    *k = knee(*nvt, *is);
                }
                _ => {}
            }
        }
    }
}

/// What is played into jack `at`: sawtooths into the sound inputs, slow movement into the controls, so that every bin and its sidebands are there.
fn played(spec: &BlockSpec, at: usize, i: usize, saws: &[Vec<f64>; 2], silent: bool) -> f64 {
    let jack = &spec.inputs[at];
    let nth = spec.inputs[..at].iter().filter(|p| p.signal == jack.signal).count();
    let slow = |cycles: usize| (2.0 * PI * (cycles * i % N) as f64 / N as f64).sin();
    match (jack.signal.as_str(), jack.id.as_str()) {
        (_, "voct") => 1.0,
        ("audio" | "gate", _) if silent => 0.0,
        _ if silent => 2.0,
        ("audio", _) => saws.get(nth).map_or(0.0, |s| s[i % N]),
        ("gate", _) => if i % (N / 2) < N / 4 { 5.0 } else { 0.0 },
        _ => 2.0 + 1.5 * slow([5, 11, 3][nth % 3]),
    }
}
/// A sawtooth of 10 V from tip to tip with nothing above 20 kHz.
fn saw(cycles: usize) -> Vec<f64> {
    let top = (20e3 / BIN) as usize / cycles;
    (0..N).map(|i| (1..=top).map(|k| (2.0 * PI * (k * cycles * i % N) as f64 / N as f64).sin() / k as f64).sum::<f64>() * -10.0 / PI).collect()
}

/// The strength of every bin of every output, one after the other.
fn heard(spec: &BlockSpec, bom: &BTreeMap<String, String>, knobs: &[f64], saws: &[Vec<f64>; 2], silent: bool, off: &[(&str, Option<f64>)]) -> Result<Vec<f64>, String> {
    let mut c = Circuit::unplanned(spec, bom, "", 0, &Spread::default())?;
    for (part, by) in off {
        c.put_off(part, *by);
    }
    c.start(spec, &vec![0.0; spec.inputs.len()], bank::frozen::order(&spec.kind))?;
    if c.restless || spec.runs_alone {
        return Err(ALONE.into());
    }
    c.prepare(RATE);
    let mut c = bank(vec![c]);
    let (mut x, mut out) = (vec![0.0; spec.inputs.len()], vec![0.0; spec.outputs.len()]);
    let mut kept = vec![(vec![0.0; N], vec![0.0; N]); out.len()];
    for i in 0..5 * N / 2 {
        x.iter_mut().enumerate().for_each(|(at, x)| *x = played(spec, at, i, saws, silent));
        c.eval(&x, knobs, &mut out);
        c.commit();
        if let Some(w) = i.checked_sub(3 * N / 2) {
            let window = 0.5 - 0.5 * (2.0 * PI * w as f64 / N as f64).cos();
            kept.iter_mut().zip(&out).for_each(|(k, o)| k.0[w] = o * window);
        }
    }
    if c.failures() > 0 {
        return Err(format!("{} samples did not settle", c.failures()));
    }
    Ok(kept.iter_mut().flat_map(|(re, im)| { fft(re, im); ((20.0 / BIN) as usize..(20e3 / BIN) as usize).map(|i| re[i].hypot(im[i])).collect::<Vec<_>>() }).collect())
}

fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut half = 1;
    while half < n {
        for k in 0..half {
            let (s, c) = (-PI * k as f64 / half as f64).sin_cos();
            for a in (k..n).step_by(2 * half) {
                let b = a + half;
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        half *= 2;
    }
}

fn power(x: &[f64]) -> f64 {
    x.iter().map(|x| x * x).sum()
}
/// Level in dB, and what is left with the level made equal.
fn apart(a: &[f64], b: &[f64]) -> (f64, f64) {
    let gain = (power(b) / power(a)).sqrt();
    let left = a.iter().zip(b).map(|(a, b)| (b / gain - a).powi(2)).sum::<f64>();
    (20.0 * gain.log10(), 10.0 * (left / power(a)).max(1e-20).log10())
}

/// Ask for every resistor, pot, capacitor, transistor and diode, with the knobs as given. `threads` at a time; `go_on` is asked before every part.
/// `Err` for circuits that play by themselves, and where nothing comes out.
pub fn matter(spec: &BlockSpec, bom: &BTreeMap<String, String>, knobs: &[f64], threads: usize, go_on: &(dyn Fn() -> bool + Sync)) -> Result<Matter, String> {
    let saws = [saw(45), saw(114)]; // 132 and 334 Hz
    let plain = heard(spec, bom, knobs, &saws, false, &[])?;
    let silence = heard(spec, bom, knobs, &saws, true, &[])?;
    if plain.iter().all(|x| *x < 1e-3) {
        return Err("nothing comes out with these knobs".into());
    }
    let asked: Vec<&str> = spec.parts.iter().filter(|p| matches!(p.kind.as_str(), "res" | "pot" | "cap" | "npn" | "pnp" | "diode")).map(|p| p.id.as_str()).collect();
    let first = asked.first().ok_or("it has no such parts")?;
    let floor = apart(&plain, &heard(spec, bom, knobs, &saws, false, &[(first, Some(1e-4))])?).1;
    if floor > -80.0 || power(&silence) > 1e-6 * power(&plain) {
        return Err(ALONE.into());
    }
    let (next, found) = (AtomicUsize::new(0), Mutex::new(Ok(vec![])));
    std::thread::scope(|s| {
        for _ in 0..threads.clamp(1, asked.len()) {
            // starting a big circuit takes more stack than threads usually get
            let one = std::thread::Builder::new().stack_size(8 << 20).spawn_scoped(s, || while let (Some(part), true) = (asked.get(next.fetch_add(1, Ordering::Relaxed)), go_on()) {
                let one = heard(spec, bom, knobs, &saws, false, &[(part, None)]).map_err(|e| format!("{part}: {e}"));
                let mut found = found.lock().unwrap();
                match (one, &mut *found) {
                    (Ok(b), Ok(all)) => { let (level, colour) = apart(&plain, &b); all.push(Change { part: part.to_string(), level, colour }) }
                    (Err(e), Ok(_)) => *found = Err(e),
                    _ => break,
                }
            });
            if one.is_err() {
                break; // no more threads to be had
            }
        }
    });
    let mut parts: Vec<Change> = found.into_inner().unwrap()?;
    if parts.len() < asked.len() {
        return Err("stopped".into());
    }
    parts.sort_by(|a, b| b.all().total_cmp(&a.all()));
    Ok(Matter { parts, floor })
}

/// What the tolerances of all parts together do to the sound, from builds that were really played.
#[derive(Debug, Clone)]
pub struct Builds {
    /// Level in dB and colour of every random build against the printed values. Each part is anywhere within its class, all equally likely.
    pub random: Vec<Change>,
    /// Every part at the end of its class that makes it quieter by itself, and louder. Parts that work on each other can still go further than this.
    pub worst: [Change; 2],
    /// The usual difference in level (one standard deviation, dB) as the single parts of `Matter` would have it. Far from what `random` shows means
    /// that the parts work on each other, and that their list tells less than it seems to.
    pub expected: f64,
}
impl Builds {
    /// One standard deviation of the level, in dB.
    pub fn usual(&self) -> f64 {
        let n = self.random.len() as f64;
        let mean = self.random.iter().map(|c| c.level).sum::<f64>() / n;
        (self.random.iter().map(|c| (c.level - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt()
    }
}

/// `n` random builds and the two worst for the level. `m` is the answer of `matter` for the same circuit, values and knobs.
pub fn builds(spec: &BlockSpec, bom: &BTreeMap<String, String>, knobs: &[f64], m: &Matter, n: usize, threads: usize) -> Result<Builds, String> {
    let n = n.max(2);
    let saws = [saw(45), saw(114)];
    let class = |part: &str| match spec.parts.iter().find(|p| p.id == part).map(|p| p.kind.as_str()) {
        Some("res" | "pot") => RESISTOR,
        Some("cap") => CAPACITOR,
        _ => TRANSISTOR,
    };
    let mut seed = 1u64;
    let mut dice = || { // splitmix64, -1 to 1
        seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) as f64 / u64::MAX as f64 * 2.0 - 1.0
    };
    let mut all: Vec<Vec<(&str, Option<f64>)>> = [-1.0, 1.0].iter().map(|way| m.parts.iter().map(|c| (c.part.as_str(), Some(way * c.level.signum() * class(&c.part)))).collect()).collect();
    all.extend((0..n).map(|_| m.parts.iter().map(|c| (c.part.as_str(), Some(dice() * class(&c.part)))).collect()));
    let plain = heard(spec, bom, knobs, &saws, false, &[])?;
    let (next, found) = (AtomicUsize::new(0), Mutex::new(vec![None; all.len()]));
    std::thread::scope(|s| -> Result<(), String> {
        for _ in 0..threads.clamp(1, all.len()) {
            std::thread::Builder::new().stack_size(8 << 20).spawn_scoped(s, || while let (at, Some(off)) = { let at = next.fetch_add(1, Ordering::Relaxed); (at, all.get(at)) } {
                let part = match at { 0 => "all towards quiet".into(), 1 => "all towards loud".into(), _ => format!("build {}", at - 1) };
                let one = heard(spec, bom, knobs, &saws, false, off).map_err(|e| format!("{part}: {e}"));
                found.lock().unwrap()[at] = Some(one.map(|b| { let (level, colour) = apart(&plain, &b); Change { part, level, colour } }));
            }).map_err(|e| e.to_string())?;
        }
        Ok(())
    })?;
    let mut done = found.into_inner().unwrap().into_iter().map(|c| c.ok_or("stopped".to_string())?).collect::<Result<Vec<Change>, String>>()?;
    let random = done.split_off(2);
    // evenly spread between the ends: the standard deviation is the end over the root of three
    let expected = (m.parts.iter().map(|c| c.level.powi(2)).sum::<f64>() / 3.0).sqrt();
    Ok(Builds { random, worst: done.try_into().unwrap(), expected })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ask(kind: &str, set: &[(&str, f64)]) -> Result<Matter, String> {
        let spec = crate::blocks::spec(kind).unwrap();
        let knobs: Vec<f64> = spec.knobs.iter().map(|k| set.iter().find(|s| s.0 == k.id).map_or(k.default, |s| s.1)).collect();
        matter(&spec, &Default::default(), &knobs, 4, &|| true)
    }
    #[test]
    fn the_parts_that_matter_come_first() {
        let m = ask("arp2600_vca", &[]).unwrap();
        let place = |r: &str| m.parts.iter().position(|c| c.part == r).unwrap();
        // the pair and the mirror under it have to match; the slider of a control that is turned down can't be heard
        ["Q9", "Q10", "Q12", "Q13"].iter().for_each(|q| assert!(place(q) < 8, "{q} is number {}", place(q)));
        assert!(m.parts[place("R188")].all() < -120.0 && m.floor < -150.0);
        // R26 turns current into volts: 5 % more is 0.42 dB, and nothing else
        let r = &m.parts[place("R26")];
        assert!((r.level - 0.424).abs() < 0.01 && r.colour < -50.0, "{r:?}");
    }
    #[test]
    fn what_plays_by_itself_is_not_compared() {
        for kind in ["prism", "arp2600_vco", "sh101_vco", "jp8_vco", "jp4_vco", "tube_vco", "chip_vco"] {
            assert_eq!(ask(kind, &[]).unwrap_err(), ALONE, "{kind}");
        }
    }
    #[test]
    fn a_loose_part_is_named() {
        let mut spec = crate::blocks::spec("arp2600_vca").unwrap();
        assert!(super::super::loose(&spec).is_empty());
        // half of the pair and its resistor come off, and hang together
        for p in spec.parts.iter_mut().filter(|p| p.id == "R20" || p.id == "Q9") {
            p.nodes.iter_mut().filter(|n| !["0", "vp15", "vn15"].contains(&n.as_str())).for_each(|n| *n = "loose".into());
        }
        let e = Circuit::build(&spec, &Default::default()).err().unwrap();
        assert!(e.contains("stuck at A1)") && e.contains("Nothing sets the voltage of 'loose' (on it: R20, Q9)"), "{e}");
    }

    #[test]
    fn random_builds_stay_between_the_worst_ones() {
        let spec = crate::blocks::spec("paired_ladder").unwrap();
        let (bom, knobs) = (BTreeMap::new(), spec.knobs.iter().map(|k| k.default).collect::<Vec<_>>());
        let m = matter(&spec, &bom, &knobs, 4, &|| true).unwrap();
        let b = builds(&spec, &bom, &knobs, &m, 24, 4).unwrap();
        assert!(b.random.iter().all(|c| b.worst[0].level < c.level && c.level < b.worst[1].level), "{b:?}");
        assert!((0.5..2.0).contains(&(b.usual() / b.expected)), "{} against {}", b.usual(), b.expected);
    }
}
