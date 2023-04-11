#![allow(unused_parens)]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_mut)]
#![allow(non_upper_case_globals)]

//! Faust JACK architecture file
pub use libm;

pub type F32 = f32;
pub type F64 = f64;

#[derive(Copy, Clone, Debug)]
pub struct ParamIndex(pub i32);

pub struct Soundfile<'a> {
    fBuffers: &'a &'a F32,
    fLength: &'a i32,
    fSR: &'a i32,
    fOffset: &'a i32,
    fChannels: i32,
}

pub trait FaustDsp {
    type T;

    fn new() -> Self
    where
        Self: Sized;
    fn metadata(&self, m: &mut dyn Meta);
    fn get_sample_rate(&self) -> i32;
    fn get_num_inputs(&self) -> i32;
    fn get_num_outputs(&self) -> i32;
    fn class_init(sample_rate: i32)
    where
        Self: Sized;
    fn instance_reset_params(&mut self);
    fn instance_clear(&mut self);
    fn instance_constants(&mut self, sample_rate: i32);
    fn instance_init(&mut self, sample_rate: i32);
    fn init(&mut self, sample_rate: i32);
    fn build_user_interface(&self, ui_interface: &mut dyn UI<Self::T>);
    fn build_user_interface_static(ui_interface: &mut dyn UI<Self::T>)
    where
        Self: Sized;
    fn get_param(&self, param: ParamIndex) -> Option<Self::T>;
    fn set_param(&mut self, param: ParamIndex, value: Self::T);
    fn compute(&mut self, count: i32, inputs: &[&[Self::T]], outputs: &mut [&mut [Self::T]]);

    // NOTE:
    // these seem to be created by the faust codegen,
    // but are not present here? weird, investigate.
    fn get_output_rate(&self, channel: i32) -> i32 {
        1
    }
    fn get_input_rate(&self, channel: i32) -> i32 {
        1
    }
}

pub trait Meta {
    // -- metadata declarations
    fn declare(&mut self, key: &str, value: &str);
}

pub trait UI<T> {
    // -- widget's layouts
    fn open_tab_box(&mut self, label: &str);
    fn open_horizontal_box(&mut self, label: &str);
    fn open_vertical_box(&mut self, label: &str);
    fn close_box(&mut self);

    // -- active widgets
    fn add_button(&mut self, label: &str, param: ParamIndex);
    fn add_check_button(&mut self, label: &str, param: ParamIndex);
    fn add_vertical_slider(
        &mut self,
        label: &str,
        param: ParamIndex,
        init: T,
        min: T,
        max: T,
        step: T,
    );
    fn add_horizontal_slider(
        &mut self,
        label: &str,
        param: ParamIndex,
        init: T,
        min: T,
        max: T,
        step: T,
    );
    fn add_num_entry(&mut self, label: &str, param: ParamIndex, init: T, min: T, max: T, step: T);

    // -- passive widgets
    fn add_horizontal_bargraph(&mut self, label: &str, param: ParamIndex, min: T, max: T);
    fn add_vertical_bargraph(&mut self, label: &str, param: ParamIndex, min: T, max: T);

    // -- metadata declarations
    fn declare(&mut self, param: Option<ParamIndex>, key: &str, value: &str);
}




#[cfg_attr(feature = "default-boxed", derive(default_boxed::DefaultBoxed))]
pub struct CrossoverFaust {
	fSampleRate: i32,
	fConst1: F32,
	fConst3: F32,
	fRec6: [F32;2],
	fConst4: F32,
	fRec7: [F32;2],
	fConst5: F32,
	fRec3: [F32;2],
	fRec4: [F32;2],
	fConst6: F32,
	fConst8: F32,
	fRec0: [F32;2],
	fConst9: F32,
	fRec1: [F32;2],
	fConst10: F32,
	fRec17: [F32;2],
	fRec18: [F32;2],
	fRec13: [F32;2],
	fRec14: [F32;2],
	fRec10: [F32;2],
	fRec11: [F32;2],
	fRec21: [F32;2],
	fRec22: [F32;2],
}

impl FaustDsp for CrossoverFaust {
	type T = F32;
		
	fn new() -> CrossoverFaust { 
		CrossoverFaust {
			fSampleRate: 0,
			fConst1: 0.0,
			fConst3: 0.0,
			fRec6: [0.0;2],
			fConst4: 0.0,
			fRec7: [0.0;2],
			fConst5: 0.0,
			fRec3: [0.0;2],
			fRec4: [0.0;2],
			fConst6: 0.0,
			fConst8: 0.0,
			fRec0: [0.0;2],
			fConst9: 0.0,
			fRec1: [0.0;2],
			fConst10: 0.0,
			fRec17: [0.0;2],
			fRec18: [0.0;2],
			fRec13: [0.0;2],
			fRec14: [0.0;2],
			fRec10: [0.0;2],
			fRec11: [0.0;2],
			fRec21: [0.0;2],
			fRec22: [0.0;2],
		}
	}
	fn metadata(&self, m: &mut dyn Meta) { 
		m.declare("filename", "crossover.dsp");
		m.declare("filters.lib/crossover2LR4:author", "Dario Sanfilippo");
		m.declare("filters.lib/crossover2LR4:copyright", "Copyright (C) 2022 Dario Sanfilippo <sanfilippo.dario@gmail.com>");
		m.declare("filters.lib/crossover2LR4:license", "MIT-style STK-4.3 license");
		m.declare("filters.lib/crossover3LR4:author", "Dario Sanfilippo");
		m.declare("filters.lib/crossover3LR4:copyright", "Copyright (C) 2022 Dario Sanfilippo <sanfilippo.dario@gmail.com>");
		m.declare("filters.lib/crossover3LR4:license", "MIT-style STK-4.3 license");
		m.declare("filters.lib/highpassLR4:author", "Dario Sanfilippo");
		m.declare("filters.lib/highpassLR4:copyright", "Copyright (C) 2022 Dario Sanfilippo <sanfilippo.dario@gmail.com>");
		m.declare("filters.lib/highpassLR4:license", "MIT-style STK-4.3 license");
		m.declare("filters.lib/lowpass0_highpass1", "Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/lowpassLR4:author", "Dario Sanfilippo");
		m.declare("filters.lib/lowpassLR4:copyright", "Copyright (C) 2022 Dario Sanfilippo <sanfilippo.dario@gmail.com>");
		m.declare("filters.lib/lowpassLR4:license", "MIT-style STK-4.3 license");
		m.declare("filters.lib/name", "Faust Filters Library");
		m.declare("filters.lib/svf:author", "Oleg Nesterov");
		m.declare("filters.lib/svf:copyright", "Copyright (C) 2020 Oleg Nesterov <oleg@redhat.com>");
		m.declare("filters.lib/svf:license", "MIT-style STK-4.3 license");
		m.declare("filters.lib/version", "0.3");
		m.declare("maths.lib/author", "GRAME");
		m.declare("maths.lib/copyright", "GRAME");
		m.declare("maths.lib/license", "LGPL with exception");
		m.declare("maths.lib/name", "Faust Math Library");
		m.declare("maths.lib/version", "2.5");
		m.declare("name", "crossover");
		m.declare("platform.lib/name", "Generic Platform Library");
		m.declare("platform.lib/version", "0.3");
		m.declare("routes.lib/name", "Faust Signal Routing Library");
		m.declare("routes.lib/version", "0.2");
		m.declare("signals.lib/name", "Faust Signal Routing Library");
		m.declare("signals.lib/version", "0.3");
	}

	fn get_sample_rate(&self) -> i32 {
		return self.fSampleRate;
	}
	fn get_num_inputs(&self) -> i32 {
		return 2;
	}
	fn get_num_outputs(&self) -> i32 {
		return 3;
	}
	
	fn class_init(sample_rate: i32) {
	}
	fn instance_reset_params(&mut self) {
	}
	fn instance_clear(&mut self) {
		for l0 in 0..2 {
			self.fRec6[(l0) as usize] = 0.0;
		}
		for l1 in 0..2 {
			self.fRec7[(l1) as usize] = 0.0;
		}
		for l2 in 0..2 {
			self.fRec3[(l2) as usize] = 0.0;
		}
		for l3 in 0..2 {
			self.fRec4[(l3) as usize] = 0.0;
		}
		for l4 in 0..2 {
			self.fRec0[(l4) as usize] = 0.0;
		}
		for l5 in 0..2 {
			self.fRec1[(l5) as usize] = 0.0;
		}
		for l6 in 0..2 {
			self.fRec17[(l6) as usize] = 0.0;
		}
		for l7 in 0..2 {
			self.fRec18[(l7) as usize] = 0.0;
		}
		for l8 in 0..2 {
			self.fRec13[(l8) as usize] = 0.0;
		}
		for l9 in 0..2 {
			self.fRec14[(l9) as usize] = 0.0;
		}
		for l10 in 0..2 {
			self.fRec10[(l10) as usize] = 0.0;
		}
		for l11 in 0..2 {
			self.fRec11[(l11) as usize] = 0.0;
		}
		for l12 in 0..2 {
			self.fRec21[(l12) as usize] = 0.0;
		}
		for l13 in 0..2 {
			self.fRec22[(l13) as usize] = 0.0;
		}
	}
	fn instance_constants(&mut self, sample_rate: i32) {
		self.fSampleRate = sample_rate;
		let mut fConst0: F32 = F32::min(1.92e+05, F32::max(1.0, ((self.fSampleRate) as F32)));
		self.fConst1 = F32::tan(251.32741 / fConst0);
		let mut fConst2: F32 = self.fConst1 * (self.fConst1 + 1.4142135) + 1.0;
		self.fConst3 = 2.0 / fConst2;
		self.fConst4 = self.fConst1 / fConst2;
		self.fConst5 = 1.0 / fConst2;
		self.fConst6 = F32::tan(43982.297 / fConst0);
		let mut fConst7: F32 = self.fConst6 * (self.fConst6 + 1.4142135) + 1.0;
		self.fConst8 = 2.0 / fConst7;
		self.fConst9 = self.fConst6 / fConst7;
		self.fConst10 = 1.0 / fConst7;
	}
	fn instance_init(&mut self, sample_rate: i32) {
		self.instance_constants(sample_rate);
		self.instance_reset_params();
		self.instance_clear();
	}
	fn init(&mut self, sample_rate: i32) {
		CrossoverFaust::class_init(sample_rate);
		self.instance_init(sample_rate);
	}
	
	fn build_user_interface(&self, ui_interface: &mut dyn UI<Self::T>) {
		Self::build_user_interface_static(ui_interface);
	}
	
	fn build_user_interface_static(ui_interface: &mut dyn UI<Self::T>) {
		ui_interface.open_vertical_box("crossover");
		ui_interface.close_box();
	}
	
	fn get_param(&self, param: ParamIndex) -> Option<Self::T> {
		match param.0 {
			_ => None,
		}
	}
	
	fn set_param(&mut self, param: ParamIndex, value: Self::T) {
		match param.0 {
			_ => {}
		}
	}
	
	fn compute(&mut self, count: i32, inputs: &[&[Self::T]], outputs: &mut[&mut[Self::T]]) {
		let (inputs0, inputs1) = if let [inputs0, inputs1, ..] = inputs {
			let inputs0 = inputs0[..count as usize].iter();
			let inputs1 = inputs1[..count as usize].iter();
			(inputs0, inputs1)
		} else {
			panic!("wrong number of inputs");
		};
		let (outputs0, outputs1, outputs2) = if let [outputs0, outputs1, outputs2, ..] = outputs {
			let outputs0 = outputs0[..count as usize].iter_mut();
			let outputs1 = outputs1[..count as usize].iter_mut();
			let outputs2 = outputs2[..count as usize].iter_mut();
			(outputs0, outputs1, outputs2)
		} else {
			panic!("wrong number of outputs");
		};
		let zipped_iterators = inputs0.zip(inputs1).zip(outputs0).zip(outputs1).zip(outputs2);
		for ((((input0, input1), output0), output1), output2) in zipped_iterators {
			let mut fTemp0: F32 = 0.5 * (*input0 + *input1);
			let mut fTemp1: F32 = self.fRec6[1] + self.fConst1 * (fTemp0 - self.fRec7[1]);
			self.fRec6[0] = self.fConst3 * fTemp1 - self.fRec6[1];
			let mut fTemp2: F32 = self.fRec7[1] + self.fConst4 * fTemp1;
			self.fRec7[0] = 2.0 * fTemp2 - self.fRec7[1];
			let mut fRec8: F32 = self.fConst5 * fTemp1;
			let mut fRec9: F32 = fTemp2;
			let mut fTemp3: F32 = self.fRec3[1] + self.fConst1 * (fRec9 - self.fRec4[1]);
			self.fRec3[0] = self.fConst3 * fTemp3 - self.fRec3[1];
			let mut fTemp4: F32 = self.fRec4[1] + self.fConst4 * fTemp3;
			self.fRec4[0] = 2.0 * fTemp4 - self.fRec4[1];
			let mut fRec5: F32 = fTemp4;
			let mut fTemp5: F32 = self.fRec0[1] + self.fConst6 * (fRec5 - self.fRec1[1]);
			self.fRec0[0] = self.fConst8 * fTemp5 - self.fRec0[1];
			let mut fTemp6: F32 = self.fRec1[1] + self.fConst9 * fTemp5;
			self.fRec1[0] = 2.0 * fTemp6 - self.fRec1[1];
			let mut fRec2: F32 = self.fConst10 * fTemp5;
			*output0 = fRec5 - 2.828427 * fRec2;
			let mut fTemp7: F32 = fRec9 + 1.4142135 * fRec8;
			let mut fTemp8: F32 = self.fRec17[1] + self.fConst1 * (fTemp0 - (fTemp7 + self.fRec18[1]));
			self.fRec17[0] = self.fConst3 * fTemp8 - self.fRec17[1];
			let mut fTemp9: F32 = self.fRec18[1] + self.fConst4 * fTemp8;
			self.fRec18[0] = 2.0 * fTemp9 - self.fRec18[1];
			let mut fRec19: F32 = self.fConst5 * fTemp8;
			let mut fRec20: F32 = fTemp9;
			let mut fTemp10: F32 = fRec9 + fRec20;
			let mut fTemp11: F32 = fRec8 + fRec19;
			let mut fTemp12: F32 = 1.4142135 * fTemp11 + fTemp10;
			let mut fTemp13: F32 = self.fRec13[1] + self.fConst6 * (fTemp0 - (fTemp12 + self.fRec14[1]));
			self.fRec13[0] = self.fConst8 * fTemp13 - self.fRec13[1];
			let mut fTemp14: F32 = self.fRec14[1] + self.fConst9 * fTemp13;
			self.fRec14[0] = 2.0 * fTemp14 - self.fRec14[1];
			let mut fRec15: F32 = self.fConst10 * fTemp13;
			let mut fRec16: F32 = fTemp14;
			let mut fTemp15: F32 = self.fRec10[1] + self.fConst6 * (fRec16 - self.fRec11[1]);
			self.fRec10[0] = self.fConst8 * fTemp15 - self.fRec10[1];
			let mut fTemp16: F32 = self.fRec11[1] + self.fConst9 * fTemp15;
			self.fRec11[0] = 2.0 * fTemp16 - self.fRec11[1];
			let mut fRec12: F32 = fTemp16;
			*output1 = fRec12;
			let mut fTemp17: F32 = fRec16 + fTemp10;
			let mut fTemp18: F32 = fRec15 + fTemp11;
			let mut fTemp19: F32 = 1.4142135 * fTemp18 + fTemp17;
			let mut fTemp20: F32 = self.fRec21[1] + self.fConst6 * (fTemp0 - (fTemp19 + self.fRec22[1]));
			self.fRec21[0] = self.fConst8 * fTemp20 - self.fRec21[1];
			let mut fTemp21: F32 = self.fRec22[1] + self.fConst9 * fTemp20;
			self.fRec22[0] = 2.0 * fTemp21 - self.fRec22[1];
			let mut fRec23: F32 = self.fConst10 * fTemp20;
			let mut fRec24: F32 = fTemp21;
			*output2 = fTemp0 - (1.4142135 * (fRec23 + fTemp18) + fRec24 + fTemp17);
			self.fRec6[1] = self.fRec6[0];
			self.fRec7[1] = self.fRec7[0];
			self.fRec3[1] = self.fRec3[0];
			self.fRec4[1] = self.fRec4[0];
			self.fRec0[1] = self.fRec0[0];
			self.fRec1[1] = self.fRec1[0];
			self.fRec17[1] = self.fRec17[0];
			self.fRec18[1] = self.fRec18[0];
			self.fRec13[1] = self.fRec13[0];
			self.fRec14[1] = self.fRec14[0];
			self.fRec10[1] = self.fRec10[0];
			self.fRec11[1] = self.fRec11[0];
			self.fRec21[1] = self.fRec21[0];
			self.fRec22[1] = self.fRec22[0];
		}
	}

}

