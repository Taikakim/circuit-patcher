/* ------------------------------------------------------------
name: "faust_reverb"
Code generated with Faust 0.11.0 (https://faust.grame.fr)
Compilation options: -lang rust -os -double
------------------------------------------------------------ */


#[cfg(not(target_arch = "wasm32"))]
mod ffi {
    use core::ffi::c_double;

    #[cfg_attr(not(target_os = "windows"), link(name = "m"))]
    unsafe extern "C" {
        pub fn remainder(from: c_double, to: c_double) -> c_double;
        pub fn rint(val: c_double) -> c_double;
    }
}

fn remainder_f64(from: f64, to: f64) -> f64 {
    #[cfg(not(target_arch = "wasm32"))]
    unsafe { ffi::remainder(from, to) }
    #[cfg(target_arch = "wasm32")]
    libm::remainder(from, to)
}

fn rint_f64(val: f64) -> f64 {
    #[cfg(not(target_arch = "wasm32"))]
    unsafe { ffi::rint(val) }
    #[cfg(target_arch = "wasm32")]
    libm::rint(val)
}

#[repr(C)]
pub struct mydsp {
    fSampleRate: i32,
    fVec1606: [f64; 32768],
    fVec1619: [f64; 32768],
    fVec1632: [f64; 32768],
    fVec1645: [f64; 32768],
    fVec1658: [f64; 32768],
    fVec1671: [f64; 32768],
    fVec1684: [f64; 32768],
    fVec1698: [f64; 32768],
    fVec1711: [f64; 16384],
    fVec1722: [f64; 8192],
    fVec1733: [f64; 8192],
    fVec1744: [f64; 4096],
    fHslider2: FaustFloat,
    fHslider0: FaustFloat,
    fConst1: f64,
    fHslider1: FaustFloat,
    iConst2: i32,
    iConst4: i32,
    iConst6: i32,
    iConst8: i32,
    iConst10: i32,
    iConst12: i32,
    iConst14: i32,
    iConst16: i32,
    iConst18: i32,
    iConst20: i32,
    iConst22: i32,
    iConst24: i32,
    fRec0: f64,
    fRec1: f64,
    fRec2: f64,
    fRec3: f64,
    fRec4: f64,
    fRec5: f64,
    fRec6: f64,
    fRec7: f64,
    fRec8: f64,
    fRec9: f64,
    fRec10: f64,
    fRec11: f64,
    fRec12: f64,
    fRec13: f64,
    fRec14: f64,
    fRec15: f64,
    fRec16: [f64; 2],
    fRec16_1: [f64; 2],
    fRec17: [f64; 2],
    fRec17_1: [f64; 2],
    fRec18: [f64; 2],
    fRec18_1: [f64; 2],
    fRec19: [f64; 2],
    fRec19_1: [f64; 2],
    fIOTA: i32,
}

pub const FAUST_INPUTS: usize = 1;
pub const FAUST_OUTPUTS: usize = 1;
pub const FAUST_ACTIVES: usize = 3;
pub const FAUST_PASSIVES: usize = 0;

impl mydsp {
    pub fn new() -> mydsp {
        mydsp {
            fSampleRate: 0,
            fVec1606: [0.0f64; 32768],
            fVec1619: [0.0f64; 32768],
            fVec1632: [0.0f64; 32768],
            fVec1645: [0.0f64; 32768],
            fVec1658: [0.0f64; 32768],
            fVec1671: [0.0f64; 32768],
            fVec1684: [0.0f64; 32768],
            fVec1698: [0.0f64; 32768],
            fVec1711: [0.0f64; 16384],
            fVec1722: [0.0f64; 8192],
            fVec1733: [0.0f64; 8192],
            fVec1744: [0.0f64; 4096],
            fHslider2: 0.0 as FaustFloat,
            fHslider0: 0.0 as FaustFloat,
            fConst1: 0.0f64,
            fHslider1: 0.0 as FaustFloat,
            iConst2: 0,
            iConst4: 0,
            iConst6: 0,
            iConst8: 0,
            iConst10: 0,
            iConst12: 0,
            iConst14: 0,
            iConst16: 0,
            iConst18: 0,
            iConst20: 0,
            iConst22: 0,
            iConst24: 0,
            fRec0: 0.0f64,
            fRec1: 0.0f64,
            fRec2: 0.0f64,
            fRec3: 0.0f64,
            fRec4: 0.0f64,
            fRec5: 0.0f64,
            fRec6: 0.0f64,
            fRec7: 0.0f64,
            fRec8: 0.0f64,
            fRec9: 0.0f64,
            fRec10: 0.0f64,
            fRec11: 0.0f64,
            fRec12: 0.0f64,
            fRec13: 0.0f64,
            fRec14: 0.0f64,
            fRec15: 0.0f64,
            fRec16: [0.0f64; 2],
            fRec16_1: [0.0f64; 2],
            fRec17: [0.0f64; 2],
            fRec17_1: [0.0f64; 2],
            fRec18: [0.0f64; 2],
            fRec18_1: [0.0f64; 2],
            fRec19: [0.0f64; 2],
            fRec19_1: [0.0f64; 2],
            fIOTA: 0,
        }
    }

    pub fn metadata(&self, m: &mut dyn Meta) {
        m.declare("compile_options", "-lang rust -os -double");
        m.declare("delays.lib/name", "Faust Delay Library");
        m.declare("delays.lib/version", "1.3.6");
        m.declare("filename", "faust_reverb.dsp");
        m.declare("filters.lib/allpass_comb:author", "Julius O. Smith III");
        m.declare("filters.lib/allpass_comb:copyright", "Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
        m.declare("filters.lib/allpass_comb:license", "LicenseRef-STK-4.3");
        m.declare("filters.lib/name", "Faust Filters Library");
        m.declare("filters.lib/version", "1.13.12");
        m.declare("maths.lib/author", "GRAME");
        m.declare("maths.lib/copyright", "GRAME");
        m.declare("maths.lib/license", "LicenseRef-LGPL-2.1-or-later-with-Faust-exception");
        m.declare("maths.lib/name", "Faust Math Library");
        m.declare("maths.lib/version", "2.9.9");
        m.declare("name", "faust_reverb");
        m.declare("platform.lib/name", "Generic Platform Library");
        m.declare("platform.lib/version", "1.3.2");
        m.declare("reverbs.lib/mono_freeverb:author", "Romain Michon");
        m.declare("reverbs.lib/name", "Faust Reverb Library");
        m.declare("reverbs.lib/version", "1.6.7");
    }

    pub fn get_sample_rate(&self) -> i32 {
        self.fSampleRate
    }

    pub fn get_num_inputs(&self) -> i32 {
        FAUST_INPUTS as i32
    }

    pub fn get_num_outputs(&self) -> i32 {
        FAUST_OUTPUTS as i32
    }

    pub fn class_init(sample_rate: i32) {
    }

    pub fn instance_constants(&mut self, sample_rate: i32) {
        self.fSampleRate = sample_rate;
        let fConst0: f64 = f64::min(768000.0f64, f64::max(50.0f64, ((self.fSampleRate) as f64)));
        self.fConst1 = (44100.0f64 / fConst0);
        let iConst0: i32 = ((fConst0) as i32);
        let iConst1: i32 = (iConst0).wrapping_mul(1617i32);
        self.iConst2 = i32::max(0i32, ((((((((iConst1).wrapping_sub((iConst1).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32));
        let iConst3: i32 = (iConst0).wrapping_mul(1557i32);
        self.iConst4 = i32::max(0i32, ((((((((iConst3).wrapping_sub((iConst3).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32));
        let iConst5: i32 = (iConst0).wrapping_mul(1491i32);
        self.iConst6 = i32::max(0i32, ((((((((iConst5).wrapping_sub((iConst5).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32));
        let iConst7: i32 = (iConst0).wrapping_mul(1422i32);
        self.iConst8 = i32::max(0i32, ((((((((iConst7).wrapping_sub((iConst7).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32));
        let iConst9: i32 = (iConst0).wrapping_mul(1356i32);
        self.iConst10 = i32::max(0i32, ((((((((iConst9).wrapping_sub((iConst9).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32));
        let iConst11: i32 = (iConst0).wrapping_mul(1277i32);
        self.iConst12 = i32::max(0i32, ((((((((iConst11).wrapping_sub((iConst11).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32));
        let iConst13: i32 = (iConst0).wrapping_mul(1188i32);
        self.iConst14 = i32::max(0i32, ((((((((iConst13).wrapping_sub((iConst13).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32));
        let iConst15: i32 = (iConst0).wrapping_mul(1116i32);
        self.iConst16 = i32::max(0i32, ((((((((iConst15).wrapping_sub((iConst15).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32));
        let iConst17: i32 = (iConst0).wrapping_mul(556i32);
        self.iConst18 = i32::min(8192i32, i32::max(0i32, ((((((((iConst17).wrapping_sub((iConst17).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32)));
        let iConst19: i32 = (iConst0).wrapping_mul(441i32);
        self.iConst20 = i32::min(8192i32, i32::max(0i32, ((((((((iConst19).wrapping_sub((iConst19).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32)));
        let iConst21: i32 = (iConst0).wrapping_mul(341i32);
        self.iConst22 = i32::min(8192i32, i32::max(0i32, ((((((((iConst21).wrapping_sub((iConst21).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32)));
        let iConst23: i32 = (iConst0).wrapping_mul(225i32);
        self.iConst24 = i32::min(8192i32, i32::max(0i32, ((((((((iConst23).wrapping_sub((iConst23).wrapping_rem(44100i32))) as f64) * 2.2675736961451248e-5f64) + 0.5f64)) as i32)).wrapping_add(-1i32)));
    }

    pub fn instance_reset_params(&mut self) {
        self.fHslider2 = ((0.3f64) as FaustFloat);
        self.fHslider0 = ((0.4f64) as FaustFloat);
        self.fHslider1 = ((0.6f64) as FaustFloat);
    }

    pub fn instance_clear(&mut self) {
        for lDelay0 in 0..32768i32 {
            self.fVec1606[(lDelay0) as usize] = 0.0f64;
        }
        for lDelay1 in 0..32768i32 {
            self.fVec1619[(lDelay1) as usize] = 0.0f64;
        }
        for lDelay2 in 0..32768i32 {
            self.fVec1632[(lDelay2) as usize] = 0.0f64;
        }
        for lDelay3 in 0..32768i32 {
            self.fVec1645[(lDelay3) as usize] = 0.0f64;
        }
        for lDelay4 in 0..32768i32 {
            self.fVec1658[(lDelay4) as usize] = 0.0f64;
        }
        for lDelay5 in 0..32768i32 {
            self.fVec1671[(lDelay5) as usize] = 0.0f64;
        }
        for lDelay6 in 0..32768i32 {
            self.fVec1684[(lDelay6) as usize] = 0.0f64;
        }
        for lDelay7 in 0..32768i32 {
            self.fVec1698[(lDelay7) as usize] = 0.0f64;
        }
        for lDelay8 in 0..16384i32 {
            self.fVec1711[(lDelay8) as usize] = 0.0f64;
        }
        for lDelay9 in 0..8192i32 {
            self.fVec1722[(lDelay9) as usize] = 0.0f64;
        }
        for lDelay10 in 0..8192i32 {
            self.fVec1733[(lDelay10) as usize] = 0.0f64;
        }
        for lDelay11 in 0..4096i32 {
            self.fVec1744[(lDelay11) as usize] = 0.0f64;
        }
        self.fRec0 = 0.0f64;
        self.fRec1 = 0.0f64;
        self.fRec2 = 0.0f64;
        self.fRec3 = 0.0f64;
        self.fRec4 = 0.0f64;
        self.fRec5 = 0.0f64;
        self.fRec6 = 0.0f64;
        self.fRec7 = 0.0f64;
        self.fRec8 = 0.0f64;
        self.fRec9 = 0.0f64;
        self.fRec10 = 0.0f64;
        self.fRec11 = 0.0f64;
        self.fRec12 = 0.0f64;
        self.fRec13 = 0.0f64;
        self.fRec14 = 0.0f64;
        self.fRec15 = 0.0f64;
        for lRec12 in 0..2i32 {
            self.fRec16[(lRec12) as usize] = 0.0f64;
        }
        for lRec13 in 0..2i32 {
            self.fRec16_1[(lRec13) as usize] = 0.0f64;
        }
        for lRec16 in 0..2i32 {
            self.fRec17[(lRec16) as usize] = 0.0f64;
        }
        for lRec17 in 0..2i32 {
            self.fRec17_1[(lRec17) as usize] = 0.0f64;
        }
        for lRec20 in 0..2i32 {
            self.fRec18[(lRec20) as usize] = 0.0f64;
        }
        for lRec21 in 0..2i32 {
            self.fRec18_1[(lRec21) as usize] = 0.0f64;
        }
        for lRec24 in 0..2i32 {
            self.fRec19[(lRec24) as usize] = 0.0f64;
        }
        for lRec25 in 0..2i32 {
            self.fRec19_1[(lRec25) as usize] = 0.0f64;
        }
        self.fIOTA = 0i32;
    }

    pub fn instance_init(&mut self, sample_rate: i32) {
        self.instance_constants(sample_rate);
        self.instance_reset_params();
        self.instance_clear();
    }

    pub fn init(&mut self, sample_rate: i32) {
        Self::class_init(sample_rate);
        self.instance_init(sample_rate);
    }

    pub fn build_user_interface(&self, ui_interface: &mut dyn UI<FaustFloat>) {
        Self::build_user_interface_static(ui_interface);
    }

    pub fn build_user_interface_static(ui_interface: &mut dyn UI<FaustFloat>) {
        ui_interface.open_vertical_box("faust_reverb");
        ui_interface.declare(Some(ParamIndex(0)), "0", "");
        ui_interface.add_horizontal_slider("size", ParamIndex(0), 0.6 as FaustFloat, 0.0 as FaustFloat, 1.0 as FaustFloat, 0.001 as FaustFloat);
        ui_interface.declare(Some(ParamIndex(1)), "1", "");
        ui_interface.add_horizontal_slider("damp", ParamIndex(1), 0.4 as FaustFloat, 0.0 as FaustFloat, 1.0 as FaustFloat, 0.001 as FaustFloat);
        ui_interface.declare(Some(ParamIndex(2)), "2", "");
        ui_interface.add_horizontal_slider("mix", ParamIndex(2), 0.3 as FaustFloat, 0.0 as FaustFloat, 1.0 as FaustFloat, 0.001 as FaustFloat);
        ui_interface.close_box();
    }

    pub fn get_param(&self, param: ParamIndex) -> Option<FaustFloat> {
        match param.0 {
            0 => Some(self.fHslider1),
            1 => Some(self.fHslider0),
            2 => Some(self.fHslider2),
            _ => None,
        }
    }

    pub fn set_param(&mut self, param: ParamIndex, value: FaustFloat) {
        match param.0 {
            0 => { self.fHslider1 = value },
            1 => { self.fHslider0 = value },
            2 => { self.fHslider2 = value },
            _ => {},
        }
    }

    pub fn frame(&mut self, inputs: &[FaustFloat], outputs: &mut [FaustFloat]) {
        // signal_fir_fastlane_step2a: executable base slice
        // io: inputs=1 outputs=1
        // signals: 1
        let fSlow0: f64 = ((self.fHslider2) as f64);
        let fSlow1: f64 = (1.0f64 - fSlow0);
        let fSlow2: f64 = f64::powf((0.9f64 * ((self.fHslider0) as f64)), self.fConst1);
        let fSlow3: f64 = (1.0f64 - fSlow2);
        let fSlow4: f64 = ((0.28f64 * ((self.fHslider1) as f64)) + 0.7f64);
        let fRecCur0: f64 = ((fSlow2 * self.fRec0) + (fSlow3 * self.fRec1));
        let fRecCur2: f64 = ((fSlow2 * self.fRec2) + (fSlow3 * self.fRec3));
        let fRecCur4: f64 = ((fSlow2 * self.fRec4) + (fSlow3 * self.fRec5));
        let fRecCur6: f64 = ((fSlow2 * self.fRec6) + (fSlow3 * self.fRec7));
        let fRecCur8: f64 = ((fSlow2 * self.fRec8) + (fSlow3 * self.fRec9));
        let fRecCur10: f64 = ((fSlow2 * self.fRec10) + (fSlow3 * self.fRec11));
        let fRecCur12: f64 = ((fSlow2 * self.fRec12) + (fSlow3 * self.fRec13));
        let fRecCur14: f64 = ((fSlow2 * self.fRec14) + (fSlow3 * self.fRec15));
        let fTemp0: f64 = ((inputs[(0i32) as usize]) as f64);
        let fTemp1: f64 = (0.1f64 * fTemp0);
        let iTemp0: i32 = (self.fIOTA & 32767i32);
        self.fVec1606[(iTemp0) as usize] = (fTemp1 + (fSlow4 * fRecCur0));
        let fRecCur1: f64 = self.fVec1606[(((self.fIOTA).wrapping_sub(self.iConst16) & 32767i32)) as usize];
        self.fVec1619[(iTemp0) as usize] = (fTemp1 + (fSlow4 * fRecCur2));
        let fRecCur3: f64 = self.fVec1619[(((self.fIOTA).wrapping_sub(self.iConst14) & 32767i32)) as usize];
        self.fVec1632[(iTemp0) as usize] = (fTemp1 + (fSlow4 * fRecCur4));
        let fRecCur5: f64 = self.fVec1632[(((self.fIOTA).wrapping_sub(self.iConst12) & 32767i32)) as usize];
        self.fVec1645[(iTemp0) as usize] = (fTemp1 + (fSlow4 * fRecCur6));
        let fRecCur7: f64 = self.fVec1645[(((self.fIOTA).wrapping_sub(self.iConst10) & 32767i32)) as usize];
        self.fVec1658[(iTemp0) as usize] = (fTemp1 + (fSlow4 * fRecCur8));
        let fRecCur9: f64 = self.fVec1658[(((self.fIOTA).wrapping_sub(self.iConst8) & 32767i32)) as usize];
        self.fVec1671[(iTemp0) as usize] = (fTemp1 + (fSlow4 * fRecCur10));
        let fRecCur11: f64 = self.fVec1671[(((self.fIOTA).wrapping_sub(self.iConst6) & 32767i32)) as usize];
        self.fVec1684[(iTemp0) as usize] = (fTemp1 + (fSlow4 * fRecCur12));
        let fRecCur13: f64 = self.fVec1684[(((self.fIOTA).wrapping_sub(self.iConst4) & 32767i32)) as usize];
        self.fVec1698[(iTemp0) as usize] = (fTemp1 + (fSlow4 * fRecCur14));
        let fRecCur15: f64 = self.fVec1698[(((self.fIOTA).wrapping_sub(self.iConst2) & 32767i32)) as usize];
        let fTemp2: f64 = (self.fRec1 + (self.fRec3 + (self.fRec5 + (self.fRec7 + (self.fRec9 + (self.fRec11 + (self.fRec13 + ((0.5f64 * self.fRec16[(1i32) as usize]) + self.fRec15))))))));
        self.fVec1711[((self.fIOTA & 16383i32)) as usize] = fTemp2;
        let fRecBody14: f64 = self.fVec1711[(((self.fIOTA).wrapping_sub(self.iConst18) & 16383i32)) as usize];
        let fRecBody15: f64 = (-0.5f64 * fTemp2);
        self.fRec16[(0i32) as usize] = fRecBody14;
        self.fRec16_1[(0i32) as usize] = fRecBody15;
        let fTemp3: f64 = (self.fRec16[(1i32) as usize] + ((0.5f64 * self.fRec17[(1i32) as usize]) + self.fRec16_1[(0i32) as usize]));
        let iTemp1: i32 = (self.fIOTA & 8191i32);
        self.fVec1722[(iTemp1) as usize] = fTemp3;
        let fRecBody18: f64 = self.fVec1722[(((self.fIOTA).wrapping_sub(self.iConst20) & 8191i32)) as usize];
        let fRecBody19: f64 = (-0.5f64 * fTemp3);
        self.fRec17[(0i32) as usize] = fRecBody18;
        self.fRec17_1[(0i32) as usize] = fRecBody19;
        let fTemp4: f64 = (self.fRec17[(1i32) as usize] + ((0.5f64 * self.fRec18[(1i32) as usize]) + self.fRec17_1[(0i32) as usize]));
        self.fVec1733[(iTemp1) as usize] = fTemp4;
        let fRecBody22: f64 = self.fVec1733[(((self.fIOTA).wrapping_sub(self.iConst22) & 8191i32)) as usize];
        let fRecBody23: f64 = (-0.5f64 * fTemp4);
        self.fRec18[(0i32) as usize] = fRecBody22;
        self.fRec18_1[(0i32) as usize] = fRecBody23;
        let fTemp5: f64 = (self.fRec18[(1i32) as usize] + ((0.5f64 * self.fRec19[(1i32) as usize]) + self.fRec18_1[(0i32) as usize]));
        self.fVec1744[((self.fIOTA & 4095i32)) as usize] = fTemp5;
        let fRecBody26: f64 = self.fVec1744[(((self.fIOTA).wrapping_sub(self.iConst24) & 4095i32)) as usize];
        let fRecBody27: f64 = (-0.5f64 * fTemp5);
        self.fRec19[(0i32) as usize] = fRecBody26;
        self.fRec19_1[(0i32) as usize] = fRecBody27;
        outputs[(0i32) as usize] = ((((fSlow1 * fTemp0) + (fSlow0 * (self.fRec19[(1i32) as usize] + self.fRec19_1[(0i32) as usize])))) as FaustFloat);
        self.fRec0 = fRecCur0;
        self.fRec2 = fRecCur2;
        self.fRec4 = fRecCur4;
        self.fRec6 = fRecCur6;
        self.fRec8 = fRecCur8;
        self.fRec10 = fRecCur10;
        self.fRec12 = fRecCur12;
        self.fRec14 = fRecCur14;
        self.fRec1 = fRecCur1;
        self.fRec3 = fRecCur3;
        self.fRec5 = fRecCur5;
        self.fRec7 = fRecCur7;
        self.fRec9 = fRecCur9;
        self.fRec11 = fRecCur11;
        self.fRec13 = fRecCur13;
        self.fRec15 = fRecCur15;
        self.fRec16[(1i32) as usize] = self.fRec16[(0i32) as usize];
        self.fRec16_1[(1i32) as usize] = self.fRec16_1[(0i32) as usize];
        self.fRec17[(1i32) as usize] = self.fRec17[(0i32) as usize];
        self.fRec17_1[(1i32) as usize] = self.fRec17_1[(0i32) as usize];
        self.fRec18[(1i32) as usize] = self.fRec18[(0i32) as usize];
        self.fRec18_1[(1i32) as usize] = self.fRec18_1[(0i32) as usize];
        self.fRec19[(1i32) as usize] = self.fRec19[(0i32) as usize];
        self.fRec19_1[(1i32) as usize] = self.fRec19_1[(0i32) as usize];
        self.fIOTA = (self.fIOTA).wrapping_add(1i32);
    }

    pub fn compute(&mut self, _count: usize, _inputs: &[impl AsRef<[FaustFloat]>], _outputs: &mut [impl AsMut<[FaustFloat]>]) {
    }

}
// `FaustDsp` keeps the legacy block-processing contract. With `-ec` and/or `-os`,
// `control()` and `frame()` are public inherent methods on `mydsp`, intentionally not trait methods.
impl FaustDsp for mydsp {
    type T = FaustFloat;
    fn new() -> Self where Self: Sized { Self::new() }
    fn metadata(&self, m: &mut dyn Meta) { self.metadata(m) }
    fn get_sample_rate(&self) -> i32 { self.get_sample_rate() }
    fn get_num_inputs(&self) -> i32 { self.get_num_inputs() }
    fn get_num_outputs(&self) -> i32 { self.get_num_outputs() }
    fn class_init(sample_rate: i32) where Self: Sized { Self::class_init(sample_rate); }
    fn instance_reset_params(&mut self) { self.instance_reset_params() }
    fn instance_clear(&mut self) { self.instance_clear() }
    fn instance_constants(&mut self, sample_rate: i32) { self.instance_constants(sample_rate) }
    fn instance_init(&mut self, sample_rate: i32) { self.instance_init(sample_rate) }
    fn init(&mut self, sample_rate: i32) { self.init(sample_rate) }
    fn build_user_interface(&self, ui: &mut dyn UI<Self::T>) { self.build_user_interface(ui) }
    fn build_user_interface_static(ui: &mut dyn UI<Self::T>) where Self: Sized { Self::build_user_interface_static(ui); }
    fn get_param(&self, param: ParamIndex) -> Option<Self::T> { self.get_param(param) }
    fn set_param(&mut self, param: ParamIndex, value: Self::T) { self.set_param(param, value) }
    fn compute(&mut self, count: i32, inputs: &[&[Self::T]], outputs: &mut [&mut [Self::T]]) { self.compute(usize::try_from(count).expect("DSP block length must be non-negative"), inputs, outputs) }
}
