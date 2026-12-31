//! The reverb, written in Faust: `faust/make.sh` turns `faust/faust_reverb.dsp` into the Rust in `src/blocks/faust/`.
//! Whose library functions are in there, and under which licences, is in the `metadata` of the generated file.
use crate::block::Block;

/// What the block puts out at most, in volts, as if it ran on the supply of the circuits. The reverb is linear: a loop around it
/// with more gain than loss would grow without end.
const SUPPLY: f64 = 12.0;

// What the generated code expects around it.

type FaustFloat = f64;
#[derive(Clone, Copy)]
pub struct ParamIndex(pub i32);
pub trait Meta { fn declare(&mut self, key: &str, value: &str); }
#[allow(dead_code)]
pub trait UI<T> {
    fn open_tab_box(&mut self, _: &str) {}
    fn open_horizontal_box(&mut self, _: &str) {}
    fn open_vertical_box(&mut self, _: &str) {}
    fn close_box(&mut self) {}
    fn add_button(&mut self, _: &str, _: ParamIndex) {}
    fn add_check_button(&mut self, _: &str, _: ParamIndex) {}
    fn add_vertical_slider(&mut self, _: &str, _: ParamIndex, _: T, _: T, _: T, _: T) {}
    fn add_horizontal_slider(&mut self, _: &str, _: ParamIndex, _: T, _: T, _: T, _: T) {}
    fn add_num_entry(&mut self, _: &str, _: ParamIndex, _: T, _: T, _: T, _: T) {}
    fn add_horizontal_bargraph(&mut self, _: &str, _: ParamIndex, _: T, _: T) {}
    fn add_vertical_bargraph(&mut self, _: &str, _: ParamIndex, _: T, _: T) {}
    fn declare(&mut self, _: Option<ParamIndex>, _: &str, _: &str) {}
}
#[allow(dead_code)]
pub trait FaustDsp {
    type T;
    fn new() -> Self where Self: Sized;
    fn metadata(&self, m: &mut dyn Meta);
    fn get_sample_rate(&self) -> i32;
    fn get_num_inputs(&self) -> i32;
    fn get_num_outputs(&self) -> i32;
    fn class_init(sample_rate: i32) where Self: Sized;
    fn instance_reset_params(&mut self);
    fn instance_clear(&mut self);
    fn instance_constants(&mut self, sample_rate: i32);
    fn instance_init(&mut self, sample_rate: i32);
    fn init(&mut self, sample_rate: i32);
    fn build_user_interface(&self, ui: &mut dyn UI<Self::T>);
    fn build_user_interface_static(ui: &mut dyn UI<Self::T>) where Self: Sized;
    fn get_param(&self, param: ParamIndex) -> Option<Self::T>;
    fn set_param(&mut self, param: ParamIndex, value: Self::T);
    fn compute(&mut self, count: i32, inputs: &[&[Self::T]], outputs: &mut [&mut [Self::T]]);
}

#[allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, clippy::all)]
mod reverb {
    use super::{FaustDsp, FaustFloat, Meta, ParamIndex, UI};
    include!("faust/reverb.rs");
}

/// The engine may ask several times per sample (`eval`) before it keeps the last answer (`commit`); a Faust program moves on each
/// time it is asked, and 2.4 MB of delay lines are too much to copy for every try. So `eval` gives what the last `commit` worked
/// out, one inner sample late: 5 us at 192 kHz, and nothing next to the 25 ms of the first echo.
///
/// It does so in and out of loops. `in_loop` would not tell: `Engine::adopt` hands a playing block to a patch where it sits in a
/// loop without calling it again.
pub struct Reverb {
    program: Box<reverb::mydsp>,
    x: [f64; 1],
    y: [f64; 1],
}

impl Default for Reverb {
    fn default() -> Self {
        // Straight to the heap: `mydsp::new()` goes over the stack, and voices are built on threads that have 2 MB of it.
        // SAFETY: the generated struct holds numbers and arrays of numbers only, for which all zeros is a value.
        Reverb { program: unsafe { Box::<reverb::mydsp>::new_zeroed().assume_init() }, x: [0.0], y: [0.0] }
    }
}

impl Block for Reverb {
    fn prepare(&mut self, sample_rate: f64) {
        self.program.init(sample_rate.round() as i32);
        self.reset();
    }
    fn reset(&mut self) {
        self.program.instance_clear();
        (self.x, self.y) = ([0.0], [0.0]);
    }
    fn eval(&mut self, x: &[f64], k: &[f64], y: &mut [f64]) {
        self.x.copy_from_slice(x);
        // the program's sliders are the knobs of the block's JSON, in the same order
        k.iter().enumerate().for_each(|(i, v)| self.program.set_param(ParamIndex(i as i32), *v));
        y.copy_from_slice(&self.y);
    }
    fn commit(&mut self) {
        self.program.frame(&self.x, &mut self.y);
        self.y[0] = self.y[0].clamp(-SUPPLY, SUPPLY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Sliders(Vec<(String, [f64; 3])>);
    impl UI<f64> for Sliders {
        fn add_horizontal_slider(&mut self, name: &str, at: ParamIndex, start: f64, min: f64, max: f64, _: f64) {
            assert_eq!(at.0 as usize, self.0.len(), "{name}: out of order");
            self.0.push((name.to_string(), [min, max, start]));
        }
    }

    /// Knobs reach the program by their place in the list only, so a slider that moved would be turned by another knob.
    #[test]
    fn knobs_are_the_sliders_of_the_program() {
        let mut sliders = Sliders::default();
        reverb::mydsp::build_user_interface_static(&mut sliders);
        let spec = crate::blocks::spec("faust_reverb").unwrap();
        let knobs: Vec<_> = spec.knobs.iter().map(|k| (k.id.clone(), [k.min, k.max, k.default])).collect();
        assert_eq!(sliders.0, knobs);
    }
}
