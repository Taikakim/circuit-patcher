//! cargo run --release --example levels    how loud every factory preset is as saved, over two seconds of notes: peak and average in dB, 0 = full scale. Presets with an audio input hear a 110 Hz saw at -6 dB.
use circuit_clap::{doc::{factory, MACROS}, player::{Player, Rig}};

fn main() {
    for d in factory() {
        let m: [f32; MACROS] = d.macro_positions().map(|p| p.unwrap_or(0.5));
        let (mut p, _tx) = Player::new();
        p.install(Some(Rig::build(&d, 48e3, false).unwrap()), 48e3);
        let (mut peak, mut sum) = (0.0f32, 0.0f64);
        for b in 0..375usize {
            match b % 94 { 0 => p.note_on([33, 36, 45, 40][b / 94 % 4], 0.8), 70 => p.note_off([33, 36, 45, 40][b / 94 % 4]), _ => {} }
            p.begin_block(&m);
            let mut x: [f32; 256] = std::array::from_fn(|i| ((b * 256 + i) as f32 * 110.0 / 48e3).fract() - 0.5);
            p.treat(&mut x);
            if b > 40 { x.iter().for_each(|v| { peak = peak.max(v.abs()); sum += (*v as f64).powi(2) }); }
        }
        println!("{:6.1} {:6.1}  {}", 20.0 * peak.log10(), 10.0 * (sum / (334.0 * 256.0)).log10(), d.name);
    }
}
