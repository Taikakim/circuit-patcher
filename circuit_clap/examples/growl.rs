//! cargo run --release --example growl    does a preset play below the note? For held notes, how much of the sound does not repeat after
//! 1, 2, 3 and 4 periods of the note (0 = repeats exactly; first well above 0 and second near 0 = an octave below), as time goes by.
use circuit_clap::{doc::{factory, MACROS}, player::{Player, Rig}};

fn main() {
    for d in factory().into_iter().filter(|d| d.name.starts_with("Shared") || d.name == "Polivoks acid") {
        println!("{}", d.name);
        let m: [f32; MACROS] = d.macro_positions().map(|p| p.unwrap_or(0.5));
        for note in [28u8, 33, 36, 40, 45] {
            let (mut p, _tx) = Player::new();
            p.install(Some(Rig::build(&d, 48e3, false).unwrap()), 48e3);
            p.note_on(note, 0.8);
            let mut y = vec![0.0f32; 48000 / 256 * 256];
            y.chunks_mut(256).for_each(|x| { p.begin_block(&m); p.treat(x); });
            let period = 48e3 / (440.0 * 2f64.powf((note as f64 - 69.0) / 12.0));
            print!("  note {note}:");
            for from in [2400usize, 9600, 24000] {
                let n = 9600;
                let at = |t: f64| { let i = t as usize; y[i] as f64 * (1.0 - t.fract()) + y[i + 1] as f64 * t.fract() };
                let power: f64 = (from..from + n).map(|i| (y[i] as f64).powi(2)).sum();
                let off = |k: f64| (from..from + n).map(|i| (y[i] as f64 - at(i as f64 + k * period)).powi(2)).sum::<f64>() / (2.0 * power);
                print!("   {:4.0} ms {:5.1} dB {:.2} {:.2} {:.2} {:.2}", from as f64 / 48.0, 10.0 * (power / n as f64).log10(), off(1.0), off(2.0), off(3.0), off(4.0));
            }
            println!();
        }
    }
}
