#![no_std]
//!
//! Embedded Hal I2C Driver for the NXP SGTL5000 codec chip
//!
//! Example usage:
//! ``` no_run
//! use driver_sgtl5000::SGTL5000;
//!
//! // Make sure you provide the NXP SGTL5000 with a MCLK signal first before using I2C.
//! fn main() {
//!     
//!     ...
//!
//!     // Setup the I2C peripherals.
//!     // Depending  on your target system and selected pins, this must be adapted to you needs
//!     let mut config = Config::default();
//!     let mut i2c = I2c::new(peripherals.I2C0, config)
//!         .with_sda(peripherals.GPIO17)
//!         .with_scl(peripherals.GPIO18);
//!
//!     // Initialize the driver using the I2C peripheral
//!     let mut sgtl500 = SGTL5000::new(i2c);
//!     // Check if the codec is ready!
//!     sgtl500.ready();
//!     // Initalized the codec
//!     sgtl500.init();
//!     // Do stuff with the codec
//!     sgtl500.headphone_volume(60);
//!     sgtl500.headphone_unmute();
//!
//!     ...
//! }
//! ```
//!
use registers::*;

#[derive(Debug, Copy, Clone)]
pub struct SGTL5000<I2C> {
    i2c: I2C,
    address: u8,
}

pub mod registers {

    pub const SGTL5000_I2C_ADDR_CS_LOW: u8 = 0x0A;
    pub const SGTL5000_I2C_ADDR_CS_HIGH: u8 = 0x2A;
    pub const SGTL5000_CHIP_ID: u8 = 0xA0;

    pub const CHIP_ID: u16 = 0x0000;
    pub const CHIP_DIG_POWER: u16 = 0x0002;
    pub const CHIP_CLK_CTRL: u16 = 0x0004;
    pub const CHIP_I2S_CTRL: u16 = 0x0006;

    pub const CHIP_SSS_CTRL: u16 = 0x000A;
    // 14	DAP_MIX_LRSWAP	DAP Mixer Input Swap
    //				0x0 = Normal Operation
    //				0x1 = Left and Right channels for the DAP MIXER Input are swapped.
    // 13	DAP_LRSWAP	DAP Mixer Input Swap
    //				0x0 = Normal Operation
    //				0x1 = Left and Right channels for the DAP Input are swapped
    // 12	DAC_LRSWAP	DAC Input Swap
    //				0x0 = Normal Operation
    //				0x1 = Left and Right channels for the DAC are swapped
    // 10	I2S_LRSWAP	I2S_DOUT Swap
    //				0x0 = Normal Operation
    //				0x1 = Left and Right channels for the I2S_DOUT are swapped
    // 9:8	DAP_MIX_SELECT	Select data source for DAP mixer
    //				0x0 = ADC
    //				0x1 = I2S_IN
    //				0x2 = Reserved
    //				0x3 = Reserved
    // 7:6	DAP_SELECT	Select data source for DAP
    //				0x0 = ADC
    //				0x1 = I2S_IN
    //				0x2 = Reserved
    //				0x3 = Reserved
    // 5:4	DAC_SELECT	Select data source for DAC (default=1)
    //				0x0 = ADC
    //				0x1 = I2S_IN
    //				0x2 = Reserved
    //				0x3 = DAP
    // 1:0	I2S_SELECT	Select data source for I2S_DOUT
    //				0x0 = ADC
    //				0x1 = I2S_IN
    //				0x2 = Reserved
    //				0x3 = DAP

    pub const CHIP_ADCDAC_CTRL: u16 = 0x000E;
    pub const CHIP_DAC_VOL: u16 = 0x0010;
    pub const CHIP_PAD_STRENGTH: u16 = 0x0014;
    pub const CHIP_ANA_ADC_CTRL: u16 = 0x0020;
    pub const CHIP_ANA_HP_CTRL: u16 = 0x0022;

    ///
    pub const CHIP_ANA_CTRL: u16 = 0x0024;
    pub const CHIP_ANA_CTRL_ADC_MUTE_BIT: u8 = 0;
    pub const CHIP_ANA_CTRL_SELECT_ADC_BIT: u8 = 2;
    pub const CHIP_ANA_CTRL_MUTE_HP_BIT: u8 = 4;
    pub const CHIP_ANA_CTRL_SELECT_HP_INPUT_BIT: u8 = 6;
    pub const CHIP_ANA_CTRL_MUTE_LO_BIT: u8 = 8;

    pub const CHIP_LINREG_CTRL: u16 = 0x0026;
    pub const CHIP_REF_CTRL: u16 = 0x0028;
    pub const CHIP_MIC_CTRL: u16 = 0x002A;
    pub const CHIP_LINE_OUT_CTRL: u16 = 0x002C;
    pub const CHIP_LINE_OUT_VOL: u16 = 0x002E;
    pub const CHIP_ANA_POWER: u16 = 0x0030;
    pub const CHIP_PLL_CTRL: u16 = 0x0032;
    pub const CHIP_CLK_TOP_CTRL: u16 = 0x0034;
    pub const SHIP_ANA_STATUS: u16 = 0x0036;
    pub const CHIP_ANA_TEST1: u16 = 0x0038;
    pub const CHIP_ANA_TEST2: u16 = 0x003A;
    pub const CHIP_SHORT_CTRL: u16 = 0x003C;
    pub const DAP_CONTROL: u16 = 0x0100;
    pub const DAP_PEQ: u16 = 0x0102;
    pub const DAP_BASS_ENHANCE: u16 = 0x0104;
    pub const DAP_BASS_ENHANCE_CTRL: u16 = 0x0106;
    pub const DAP_AUDIO_EQ: u16 = 0x0108;
    pub const DAP_SGTL_SURROUND: u16 = 0x010A;
    pub const DAP_FILTER_COEF_ACCESS: u16 = 0x010C;
    pub const DAP_COEF_WR_B0_MSB: u16 = 0x010E;
    pub const DAP_COEF_WR_B0_LSB: u16 = 0x0110;
    pub const DAP_AUDIO_EQ_BASS_BAND0: u16 = 0x0116;
    pub const DAP_AUDIO_EQ_BAND1: u16 = 0x0118;
    pub const DAP_AUDIO_EQ_BAND2: u16 = 0x011A;
    pub const DAP_AUDIO_EQ_BAND3: u16 = 0x011C;
    pub const DAP_AUDIO_EQ_TREBLE_BAND4: u16 = 0x011E;
    pub const DAP_MAIN_CHAN: u16 = 0x0120;
    pub const DAP_MIX_CHAN: u16 = 0x0122;
    pub const DAP_AVC_CTRL: u16 = 0x0124;
    pub const DAP_AVC_THRESHOLD: u16 = 0x0126;
    pub const DAP_AVC_ATTACK: u16 = 0x0128;
    pub const DAP_AVC_DECAY: u16 = 0x012A;
    pub const DAP_COEF_WR_B1_MSB: u16 = 0x012C;
    pub const DAP_COEF_WR_B1_LSB: u16 = 0x012E;
    pub const DAP_COEF_WR_B2_MSB: u16 = 0x0130;
    pub const DAP_COEF_WR_B2_LSB: u16 = 0x0132;
    pub const DAP_COEF_WR_A1_MSB: u16 = 0x0134;
    pub const DAP_COEF_WR_A1_LSB: u16 = 0x0136;
    pub const DAP_COEF_WR_A2_MSB: u16 = 0x0138;
    pub const DAP_COEF_WR_A2_LSB: u16 = 0x013A;
}

pub enum AdcInputSources {
    Microphone = 0,
    LineIn = 1,
}

pub enum HeadphoneInputSources {
    DAC = 0,
    LineIn = 1,
}

/// Signal feeding the digital audio processor (DAP).
#[derive(Debug, Copy, Clone)]
pub enum DapInput {
    Adc,
    I2s,
}

/// Signal feeding the DAC.
#[derive(Debug, Copy, Clone)]
pub enum DacInput {
    Adc,
    I2s,
    Dap,
}

/// Signal feeding the I2S output.
#[derive(Debug, Copy, Clone)]
pub enum I2sOutput {
    Adc,
    I2s,
    Dap,
}

/// A normalized filter cutoff could not be represented safely by the codec.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum FilterParameterError {
    ZeroCutoff,
    Unrepresentable,
}

/// Filter response implemented by the SGTL5000 parametric equalizer.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum FilterType {
    /// Attenuate frequencies above the cutoff.
    LowPass,
    /// Attenuate frequencies below the cutoff.
    HighPass,
    /// Pass frequencies around the cutoff and attenuate frequencies above and below.
    BandPass,
    /// Attenuate frequencies around the cutoff while passing frequencies above and below.
    Notch,
}

/// Roll-off for an SGTL5000 filter response.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LowPassSlope {
    /// One biquad section (12 dB/octave).
    Db12,
    /// Two cascaded biquad sections (24 dB/octave).
    Db24,
}

/// An error configuring a filter response.
#[derive(Debug)]
pub enum FilterError<E> {
    Parameters(FilterParameterError),
    I2c(E),
}

// The SGTL5000 doubles each signed Q1.19 coefficient in the biquad.
const BIQUAD_SCALE: i64 = 1 << 18;

fn rounded_div(numerator: i64, denominator: i64) -> i64 {
    if numerator < 0 {
        -((-numerator + denominator / 2) / denominator)
    } else {
        (numerator + denominator / 2) / denominator
    }
}

fn filter_coefficients(
    cutoff: u16,
    resonance: u16,
    filter_type: FilterType,
) -> Result<[i32; 5], FilterParameterError> {
    if cutoff == 0 {
        return Err(FilterParameterError::ZeroCutoff);
    }

    // Match little_weirdo's normalized cutoff and quadratic resonance mapping.
    let one = 1_i64 << 16;
    let g = i64::from(cutoff) * one / i64::from(u16::MAX);
    let r = i64::from(resonance) * one / i64::from(u16::MAX);
    let q = one / 2 + ((one * 19 / 2) * ((r * r) >> 16) >> 16);
    let damping = one * one / q;
    let one_squared = one * one;
    let g_squared = g * g;
    let gd = g * damping;
    let denominator = one_squared + g_squared + gd;

    // Transfer functions of the fixed-point state-variable filter section,
    // expressed in the codec's biquad form with positive feedback coefficients.
    let numerator = match filter_type {
        FilterType::LowPass => [g_squared, 2 * g_squared, g_squared],
        FilterType::HighPass => [one_squared, -2 * one_squared, one_squared],
        FilterType::BandPass => [g * one, 0, -g * one],
        FilterType::Notch => [
            one_squared + g_squared,
            2 * (g_squared - one_squared),
            one_squared + g_squared,
        ],
    };
    let [b0, b1, b2] = numerator.map(|value| rounded_div(value * BIQUAD_SCALE, denominator));
    let a1 = rounded_div(2 * (one_squared - g_squared) * BIQUAD_SCALE, denominator);
    let a2 = rounded_div(-(one_squared - gd + g_squared) * BIQUAD_SCALE, denominator);

    // Reject unstable coefficients and inaccurate unity-DC responses.
    let dc_denominator = BIQUAD_SCALE - a1 - a2;
    let dc_numerator = b0 + b1 + b2;
    let has_unity_dc = matches!(filter_type, FilterType::LowPass | FilterType::Notch);
    if (b0 == 0 && b1 == 0 && b2 == 0)
        || a1 + a2 >= BIQUAD_SCALE
        || a2 - a1 >= BIQUAD_SCALE
        || a2 <= -BIQUAD_SCALE
        || (has_unity_dc && (dc_numerator - dc_denominator).abs() * 20 > dc_denominator)
        || [b0, b1, a1, a2]
            .iter()
            .any(|&v| !(-(1 << 19)..(1 << 19)).contains(&v))
        || !(-(1 << 19)..(1 << 19)).contains(&b2)
    {
        return Err(FilterParameterError::Unrepresentable);
    }
    Ok([b0 as i32, b1 as i32, b2 as i32, a1 as i32, a2 as i32])
}

#[cfg(test)]
fn low_pass_coefficients(cutoff: u16, resonance: u16) -> Result<[i32; 5], FilterParameterError> {
    filter_coefficients(cutoff, resonance, FilterType::LowPass)
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use core::future::Future;
    use core::task::{Context, Poll};
    use embedded_hal::i2c::{ErrorKind, ErrorType};
    use embedded_hal_async::i2c::{I2c, Operation};
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::task::{Wake, Waker};
    use std::vec::Vec;

    #[derive(Default)]
    struct MockI2c {
        registers: BTreeMap<u16, u16>,
        writes: Vec<(u16, u16)>,
        calls: usize,
        fail_on: Option<usize>,
    }

    impl ErrorType for MockI2c {
        type Error = ErrorKind;
    }

    impl I2c for MockI2c {
        async fn transaction(
            &mut self,
            address: u8,
            operations: &mut [Operation<'_>],
        ) -> Result<(), Self::Error> {
            assert_eq!(address, SGTL5000_I2C_ADDR_CS_LOW);
            self.calls += 1;
            if self.fail_on == Some(self.calls) {
                return Err(ErrorKind::Bus);
            }
            match operations {
                [Operation::Write(bytes)] => {
                    let register = u16::from_be_bytes([bytes[0], bytes[1]]);
                    let value = u16::from_be_bytes([bytes[2], bytes[3]]);
                    self.registers.insert(register, value);
                    self.writes.push((register, value));
                }
                [Operation::Write(bytes), Operation::Read(buffer)] => {
                    let register = u16::from_be_bytes([bytes[0], bytes[1]]);
                    buffer.copy_from_slice(
                        &self
                            .registers
                            .get(&register)
                            .copied()
                            .unwrap_or(0)
                            .to_be_bytes(),
                    );
                }
                _ => panic!("unexpected I2C operation"),
            }
            Ok(())
        }
    }

    struct NoopWake;
    impl Wake for NoopWake {
        fn wake(self: Arc<Self>) {}
    }

    fn run<F: Future>(future: F) -> F::Output {
        let waker = Waker::from(Arc::new(NoopWake));
        let mut context = Context::from_waker(&waker);
        let mut future = std::boxed::Box::pin(future);
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("mock I2C unexpectedly blocked"),
        }
    }

    fn response(coefficients: [i32; 5], frequency: f64) -> f64 {
        let [b0, b1, b2, a1, a2] = coefficients.map(|c| f64::from(c) / BIQUAD_SCALE as f64);
        let w = 2.0 * std::f64::consts::PI * frequency;
        let (s1, c1) = w.sin_cos();
        let (s2, c2) = (2.0 * w).sin_cos();
        let numerator = (b0 + b1 * c1 + b2 * c2).hypot(b1 * s1 + b2 * s2);
        let denominator = (1.0 - a1 * c1 - a2 * c2).hypot(a1 * s1 + a2 * s2);
        numerator / denominator
    }

    #[test]
    fn low_pass_matches_fixed_point_section_and_has_second_order_rolloff() {
        let cutoff = 8_000;
        let g = f64::from(cutoff) / f64::from(u16::MAX);
        let natural_frequency = g.atan() / std::f64::consts::PI;
        let flat = low_pass_coefficients(cutoff, 0).unwrap();
        let resonant = low_pass_coefficients(cutoff, u16::MAX).unwrap();

        assert!((response(flat, 0.001) - 1.0).abs() < 0.01);
        assert!((response(flat, natural_frequency) - 0.5).abs() < 0.01);
        assert!((response(resonant, natural_frequency) - 10.0).abs() < 0.05);
        let ratio = response(flat, 0.12) / response(flat, 0.24);
        assert!(ratio > 4.0 && ratio < 6.0, "rolloff ratio: {ratio}");
    }

    #[test]
    fn filter_types_match_state_variable_responses() {
        let cutoff = 8_000;
        let natural_frequency =
            (f64::from(cutoff) / f64::from(u16::MAX)).atan() / std::f64::consts::PI;
        let low_pass = filter_coefficients(cutoff, 0, FilterType::LowPass).unwrap();
        let high_pass = filter_coefficients(cutoff, 0, FilterType::HighPass).unwrap();
        let band_pass = filter_coefficients(cutoff, 0, FilterType::BandPass).unwrap();
        let notch = filter_coefficients(cutoff, 0, FilterType::Notch).unwrap();

        assert!((response(low_pass, 0.0) - 1.0).abs() < 0.01);
        assert!(response(high_pass, 0.0) < 0.01);
        assert!((response(high_pass, 0.5) - 1.0).abs() < 0.01);
        assert!(response(band_pass, 0.0) < 0.01);
        assert!(response(band_pass, 0.5) < 0.01);
        assert!((response(band_pass, natural_frequency) - 0.5).abs() < 0.02);
        assert!((response(notch, 0.0) - 1.0).abs() < 0.01);
        assert!(response(notch, natural_frequency) < 0.01);
        assert!((response(notch, 0.5) - 1.0).abs() < 0.01);
    }

    #[test]
    fn quantized_coefficients_reject_zero_and_remain_stable_at_extremes() {
        assert_eq!(
            low_pass_coefficients(0, 0),
            Err(FilterParameterError::ZeroCutoff)
        );
        assert_eq!(
            low_pass_coefficients(1, u16::MAX),
            Err(FilterParameterError::Unrepresentable)
        );
        assert_eq!(
            low_pass_coefficients(100, u16::MAX),
            Err(FilterParameterError::Unrepresentable)
        );
        for resonance in [0, u16::MAX / 2, u16::MAX] {
            for cutoff in 1..=u16::MAX {
                if let Ok([b0, _, _, a1, a2]) = low_pass_coefficients(cutoff, resonance) {
                    assert!(b0 > 0);
                    assert!(i64::from(a1) + i64::from(a2) < BIQUAD_SCALE);
                    assert!(i64::from(a2) - i64::from(a1) < BIQUAD_SCALE);
                    assert!(i64::from(a2) > -BIQUAD_SCALE);
                }
            }
            assert!(low_pass_coefficients(u16::MAX, resonance).is_ok());
        }
    }

    #[test]
    fn configures_coefficients_without_changing_routing_or_enabling_dap() {
        let mut mock = MockI2c::default();
        mock.registers.insert(DAP_PEQ, 0x00f6);
        mock.registers.insert(CHIP_SSS_CTRL, 0xa595);
        let mut codec = SGTL5000::new(mock);
        run(codec.configure_low_pass(8_000, 32_000)).unwrap();
        let coefficients = low_pass_coefficients(8_000, 32_000).unwrap();
        let pairs = [
            (DAP_COEF_WR_B0_MSB, DAP_COEF_WR_B0_LSB),
            (DAP_COEF_WR_B1_MSB, DAP_COEF_WR_B1_LSB),
            (DAP_COEF_WR_B2_MSB, DAP_COEF_WR_B2_LSB),
            (DAP_COEF_WR_A1_MSB, DAP_COEF_WR_A1_LSB),
            (DAP_COEF_WR_A2_MSB, DAP_COEF_WR_A2_LSB),
        ];
        for (c, (msb, lsb)) in coefficients.into_iter().zip(pairs) {
            let bits = c as u32 & 0x000f_ffff;
            assert_eq!(codec.i2c.registers[&msb], (bits >> 4) as u16);
            assert_eq!(codec.i2c.registers[&lsb], (bits & 15) as u16);
        }
        assert_eq!(codec.i2c.writes[11], (DAP_FILTER_COEF_ACCESS, 0x0100));
        assert_eq!(codec.i2c.registers[&DAP_PEQ], 0x00f1);
        assert_eq!(codec.i2c.registers[&CHIP_SSS_CTRL], 0xa595);
        assert!(!codec.i2c.registers.contains_key(&DAP_CONTROL));
        assert!(!codec.i2c.registers.contains_key(&DAP_AUDIO_EQ));
    }

    #[test]
    fn configures_two_high_pass_sections_for_24_db_per_octave() {
        let mut mock = MockI2c::default();
        mock.registers.insert(DAP_PEQ, 0x00f6);
        let mut codec = SGTL5000::new(mock);

        run(codec.configure_filter_with_slope(
            8_000,
            32_000,
            FilterType::HighPass,
            LowPassSlope::Db24,
        ))
        .unwrap();

        assert_eq!(codec.i2c.registers[&DAP_PEQ], 0x00f2);
        assert_eq!(codec.i2c.writes[11], (DAP_FILTER_COEF_ACCESS, 0x0100));
        assert_eq!(codec.i2c.writes[12], (DAP_FILTER_COEF_ACCESS, 0x0101));
        assert_eq!(codec.i2c.writes[23], (DAP_FILTER_COEF_ACCESS, 0x0101));
        assert_eq!(codec.i2c.writes[24], (DAP_PEQ, 0x00f2));
    }

    #[test]
    fn dap_controls_preserve_unrelated_bits_and_support_bypass() {
        let mut mock = MockI2c::default();
        mock.registers.insert(CHIP_SSS_CTRL, 0xa50c);
        mock.registers.insert(CHIP_DIG_POWER, 0x0063);
        mock.registers.insert(DAP_CONTROL, 0x0010);
        mock.registers.insert(DAP_AUDIO_EQ, 0x0080);
        let mut codec = SGTL5000::new(mock);
        run(codec.set_dap_powered(true)).unwrap();
        run(codec.set_dap_input(DapInput::I2s)).unwrap();
        run(codec.set_dac_input(DacInput::Dap)).unwrap();
        run(codec.set_i2s_output(I2sOutput::Dap)).unwrap();
        run(codec.set_dap_enabled(true)).unwrap();
        run(codec.set_parametric_eq_enabled(true)).unwrap();
        assert_eq!(codec.i2c.registers[&CHIP_SSS_CTRL], 0xa57f);
        assert_eq!(codec.i2c.registers[&CHIP_DIG_POWER], 0x0073);
        assert_eq!(codec.i2c.registers[&DAP_CONTROL], 0x0011);
        assert_eq!(codec.i2c.registers[&DAP_AUDIO_EQ], 0x0081);
        run(codec.set_parametric_eq_enabled(false)).unwrap();
        assert_eq!(codec.i2c.registers[&DAP_AUDIO_EQ], 0x0080);
        assert_eq!(codec.i2c.registers[&DAP_CONTROL], 0x0011);
    }

    #[test]
    fn surround_controls_toggle_and_set_depth_without_changing_other_bits() {
        let mut mock = MockI2c::default();
        mock.registers.insert(DAP_SGTL_SURROUND, 0xa508);
        let mut codec = SGTL5000::new(mock);

        run(codec.set_surround_depth(5)).unwrap();
        assert_eq!(codec.i2c.registers[&DAP_SGTL_SURROUND], 0xa558);
        run(codec.enable_surround()).unwrap();
        assert_eq!(codec.i2c.registers[&DAP_SGTL_SURROUND], 0xa55b);
        run(codec.disable_surround()).unwrap();
        assert_eq!(codec.i2c.registers[&DAP_SGTL_SURROUND], 0xa558);
        run(codec.set_surround_enabled(true)).unwrap();
        assert_eq!(codec.i2c.registers[&DAP_SGTL_SURROUND], 0xa55b);

        run(codec.set_surround_depth(8)).unwrap();
        assert_eq!(codec.i2c.registers[&DAP_SGTL_SURROUND], 0xa50b);
    }

    #[test]
    fn invalid_parameters_and_i2c_errors_are_reported() {
        let mut codec = SGTL5000::new(MockI2c::default());
        assert!(matches!(
            run(codec.configure_low_pass(0, 0)),
            Err(FilterError::Parameters(FilterParameterError::ZeroCutoff))
        ));
        assert_eq!(codec.i2c.calls, 0);
        codec.i2c.fail_on = Some(3);
        assert!(matches!(
            run(codec.configure_low_pass(8_000, 0)),
            Err(FilterError::I2c(ErrorKind::Bus))
        ));
        assert_eq!(codec.i2c.registers[&DAP_FILTER_COEF_ACCESS], 0);
        codec.i2c.fail_on = Some(4);
        assert_eq!(run(codec.set_dap_enabled(true)), Err(ErrorKind::Bus));
    }
}

impl<I2C: embedded_hal_async::i2c::I2c> SGTL5000<I2C> {
    /// Create new builder with a default I2C address of 0x0A (normal configuration)
    #[allow(clippy::new_ret_no_self)]
    pub fn new(i2c: I2C) -> Self {
        Self::new_custom_address(i2c, SGTL5000_I2C_ADDR_CS_LOW)
    }

    /// Create a new I2C interface with the alternate address 0x2A as specified in the datasheet (when CTRL_ADR0_CS is high).
    pub fn new_alternate_address(i2c: I2C) -> Self {
        Self::new_custom_address(i2c, SGTL5000_I2C_ADDR_CS_HIGH)
    }

    fn new_custom_address(i2c: I2C, address: u8) -> Self {
        SGTL5000 { i2c, address }
    }

    pub async fn ready(&mut self) -> Result<bool, I2C::Error> {
        if self.get_chip_id().await? == SGTL5000_CHIP_ID {
            return Ok(true);
        }
        Ok(false)
    }

    pub async fn get_chip_id(&mut self) -> Result<u8, I2C::Error> {
        let chip_id_and_revision = self.read_configuration(CHIP_ID).await?;
        Ok(chip_id_and_revision[0])
    }

    pub async fn get_chip_revision(&mut self) -> Result<u8, I2C::Error> {
        let chip_id_and_revision = self.read_configuration(CHIP_ID).await?;
        Ok(chip_id_and_revision[1])
    }

    pub async fn init(&mut self) -> Result<bool, I2C::Error> {
        // VDDD is externally driven with 1.8V
        self.update_configuration(CHIP_ANA_POWER, 0x42, 0x60)
            .await?;
        // VDDA & VDDIO both over 3.1V
        self.update_configuration(CHIP_LINREG_CTRL, 0x00, 0x6C)
            .await?;
        // VAG=1.575, normal ramp, +12.5% bias current
        self.update_configuration(CHIP_REF_CTRL, 0x01, 0xF2).await?;
        // LO_VAGCNTRL=1.65V, OUT_CURRENT=0.54mA
        self.update_configuration(CHIP_LINE_OUT_CTRL, 0x0F, 0x22)
            .await?;
        // allow up to 125mA
        self.update_configuration(CHIP_SHORT_CTRL, 0x44, 0x46)
            .await?;
        // enable zero cross detectors
        self.update_configuration(CHIP_ANA_CTRL, 0b0000_0001, 0b0011_0011)
            .await?;

        //SGTL is I2S Slave, so we can power up: lineout, hp, adc, dac
        self.update_configuration(CHIP_ANA_POWER, 0x6A, 0xFF)
            .await?;

        Ok(true)
    }

    pub async fn power_up(&mut self) -> Result<bool, I2C::Error> {
        // power up all digital stuff
        self.update_configuration(CHIP_DIG_POWER, 0x00, 0x73)
            .await?;
        self.update_configuration(CHIP_LINE_OUT_VOL, 0x1D, 0x1D)
            .await?;

        // ADC --> IS2_OUT, I2S_IN --> DAC, ADC --> DAP (not enabled), ADC --> DAP MIXER (not enabled)
        self.update_configuration(CHIP_SSS_CTRL, 0b_00_00_00_00, 0b_00_01_00_00)
            .await?;

        // unmute dac
        self.update_configuration(CHIP_ADCDAC_CTRL, 0x00, 0x00)
            .await?;

        // digital gain, 0dB
        self.update_configuration(CHIP_DAC_VOL, 0x3C, 0x3C).await?;

        // headphone volume (lowest level)
        self.update_configuration(CHIP_ANA_HP_CTRL, 0x7F, 0x7F)
            .await?;

        // enable analog with ZCD
        self.update_configuration(CHIP_ANA_CTRL, 0b0000_0000, 0b0000_0010)
            .await?;

        self.init_clock_and_i2s().await?;
        Ok(true)
    }

    async fn init_clock_and_i2s(&mut self) -> Result<bool, I2C::Error> {
        // 44.1 kHz, 256*Fs
        self.update_configuration(CHIP_CLK_CTRL, 0x00, 0x04).await?;
        // SCLK=64*Fs, 16bit, I2S format
        self.update_configuration(CHIP_I2S_CTRL, 0x00, 0x30).await?;
        Ok(true)
    }
    async fn update_configuration(
        &mut self,
        register: u16,
        upper: u8,
        lower: u8,
    ) -> Result<bool, I2C::Error> {
        self.i2c
            .write(
                self.address,
                &[
                    ((register >> 8) & 0xFF) as u8,
                    (register & 0xFF) as u8,
                    upper,
                    lower,
                ],
            )
            .await?;
        Ok(true)
    }

    async fn modify_configuration_bit(
        &mut self,
        register: u16,
        position: u8,
        value: bool,
    ) -> Result<bool, I2C::Error> {
        let mut analog_control_configuration = self.read_configuration(register).await.unwrap();
        self.set_configuration_bit(&mut analog_control_configuration, position, value);
        self.update_configuration(
            register,
            analog_control_configuration[0],
            analog_control_configuration[1],
        )
        .await?;
        Ok(true)
    }

    async fn read_configuration(&mut self, register: u16) -> Result<[u8; 2], I2C::Error> {
        let mut read_buffer: [u8; 2] = [0; 2];
        self.i2c
            .write_read(
                self.address,
                &[((register >> 8) & 0xFF) as u8, (register & 0xFF) as u8],
                &mut read_buffer,
            )
            .await?;
        Ok(read_buffer)
    }

    async fn modify_configuration(
        &mut self,
        register: u16,
        mask: u16,
        value: u16,
    ) -> Result<(), I2C::Error> {
        let current = u16::from_be_bytes(self.read_configuration(register).await?);
        let updated = (current & !mask) | (value & mask);
        let [upper, lower] = updated.to_be_bytes();
        self.update_configuration(register, upper, lower).await?;
        Ok(())
    }

    /// Power the DAP independently of its signal routing and processing enable.
    pub async fn set_dap_powered(&mut self, powered: bool) -> Result<(), I2C::Error> {
        self.modify_configuration(CHIP_DIG_POWER, 1 << 4, u16::from(powered) << 4)
            .await
    }

    /// Enable or disable the DAP. A disabled DAP passes no audio.
    pub async fn set_dap_enabled(&mut self, enabled: bool) -> Result<(), I2C::Error> {
        self.modify_configuration(DAP_CONTROL, 1, u16::from(enabled))
            .await
    }

    /// Select the DAP input without changing the other signal routes.
    pub async fn set_dap_input(&mut self, input: DapInput) -> Result<(), I2C::Error> {
        let value = match input {
            DapInput::Adc => 0,
            DapInput::I2s => 1,
        };
        self.modify_configuration(CHIP_SSS_CTRL, 0x00c0, value << 6)
            .await
    }

    /// Select the DAC input without changing the other signal routes.
    pub async fn set_dac_input(&mut self, input: DacInput) -> Result<(), I2C::Error> {
        let value = match input {
            DacInput::Adc => 0,
            DacInput::I2s => 1,
            DacInput::Dap => 3,
        };
        self.modify_configuration(CHIP_SSS_CTRL, 0x0030, value << 4)
            .await
    }

    /// Select the I2S output source without changing the other signal routes.
    pub async fn set_i2s_output(&mut self, output: I2sOutput) -> Result<(), I2C::Error> {
        let value = match output {
            I2sOutput::Adc => 0,
            I2sOutput::I2s => 1,
            I2sOutput::Dap => 3,
        };
        self.modify_configuration(CHIP_SSS_CTRL, 0x0003, value)
            .await
    }

    /// Load a single 12 dB/octave low-pass section into PEQ band 0.
    ///
    /// `cutoff` and `resonance` are normalized 0..=65535 controls matching
    /// little_weirdo, not Hz or Q. Cutoff 0 and configurations that cannot
    /// be represented safely or within 5% of unity DC gain are rejected.
    /// The effective cutoff depends on the sample rate; see the README. DAP
    /// power must already be on.
    ///
    /// This replaces band 0 and selects one PEQ section, but does not enable
    /// PEQ, the DAP, or change routing. Other previously enabled PEQ bands
    /// are no longer active. Reconfiguration can cause an audible transient;
    /// mute or bypass the output first. An I2C error can leave the filter
    /// partially configured; retry before enabling it.
    pub async fn configure_low_pass(
        &mut self,
        cutoff: u16,
        resonance: u16,
    ) -> Result<(), FilterError<I2C::Error>> {
        self.configure_low_pass_with_slope(cutoff, resonance, LowPassSlope::Db12)
            .await
    }

    /// Configure a 12 or 24 dB/octave low-pass filter using one or two
    /// cascaded, identical PEQ biquad sections.
    ///
    /// This configures PEQ bands starting at band 0 and selects only those
    /// bands. It does not enable PEQ, the DAP, or change routing.
    pub async fn configure_low_pass_with_slope(
        &mut self,
        cutoff: u16,
        resonance: u16,
        slope: LowPassSlope,
    ) -> Result<(), FilterError<I2C::Error>> {
        self.configure_filter_with_slope(cutoff, resonance, FilterType::LowPass, slope)
            .await
    }

    /// Configure a low-pass, high-pass, band-pass, or notch filter.
    ///
    /// The cutoff and resonance use the normalized 0..=65535 controls from
    /// little_weirdo. The selected response uses one section at 12 dB/octave
    /// or two cascaded identical sections at 24 dB/octave.
    ///
    /// DAP power must already be on. This replaces PEQ bands starting at band
    /// 0 and selects only those sections; it does not enable PEQ or change
    /// routing.
    ///
    /// # Errors
    ///
    /// Returns [`FilterError::Parameters`] for zero or unrepresentable
    /// coefficients and [`FilterError::I2c`] when an I2C operation fails.
    pub async fn configure_filter_with_slope(
        &mut self,
        cutoff: u16,
        resonance: u16,
        filter_type: FilterType,
        slope: LowPassSlope,
    ) -> Result<(), FilterError<I2C::Error>> {
        let coefficients =
            filter_coefficients(cutoff, resonance, filter_type).map_err(FilterError::Parameters)?;
        let sections: u8 = match slope {
            LowPassSlope::Db12 => 1,
            LowPassSlope::Db24 => 2,
        };
        for band in 0..sections {
            self.write_filter_section(coefficients, band).await?;
        }
        self.modify_configuration(DAP_PEQ, 0x0007, u16::from(sections))
            .await
            .map_err(FilterError::I2c)
    }

    async fn write_filter_section(
        &mut self,
        coefficients: [i32; 5],
        band: u8,
    ) -> Result<(), FilterError<I2C::Error>> {
        self.modify_configuration(DAP_FILTER_COEF_ACCESS, 0x000f, u16::from(band))
            .await
            .map_err(FilterError::I2c)?;
        let registers = [
            (DAP_COEF_WR_B0_MSB, DAP_COEF_WR_B0_LSB),
            (DAP_COEF_WR_B1_MSB, DAP_COEF_WR_B1_LSB),
            (DAP_COEF_WR_B2_MSB, DAP_COEF_WR_B2_LSB),
            (DAP_COEF_WR_A1_MSB, DAP_COEF_WR_A1_LSB),
            (DAP_COEF_WR_A2_MSB, DAP_COEF_WR_A2_LSB),
        ];
        for (coefficient, (msb, lsb)) in coefficients.into_iter().zip(registers) {
            let bits = (coefficient as u32) & 0x000f_ffff;
            let [upper, lower] = ((bits >> 4) as u16).to_be_bytes();
            self.update_configuration(msb, upper, lower)
                .await
                .map_err(FilterError::I2c)?;
            self.update_configuration(lsb, 0, (bits & 0xf) as u8)
                .await
                .map_err(FilterError::I2c)?;
        }
        self.update_configuration(DAP_FILTER_COEF_ACCESS, 0x01, band)
            .await
            .map_err(FilterError::I2c)?;
        Ok(())
    }

    /// Enable PEQ or bypass the EQ stage without changing routing or DAP power.
    /// Enabling PEQ replaces any selected tone-control or graphic-EQ mode.
    pub async fn set_parametric_eq_enabled(&mut self, enabled: bool) -> Result<(), I2C::Error> {
        self.modify_configuration(DAP_AUDIO_EQ, 0x0003, u16::from(enabled))
            .await
    }

    fn set_configuration_bit(&mut self, configuration: &mut [u8; 2], position: u8, value: bool) {
        if value {
            if position < 8 {
                configuration[1] = configuration[1] | 1 << position;
            } else {
                configuration[0] = configuration[0] | 1 << (position - 8);
            }
        } else {
            if position < 8 {
                configuration[1] = configuration[1] & !(1 << position);
            } else {
                configuration[1] = configuration[1] & !(1 << (position - 8));
            }
        }
    }

    /// volume 0 --> 127
    pub async fn headphone_volume(&mut self, value: u8) -> Result<bool, I2C::Error> {
        let hp_volume = match value {
            0x00 => 0x7F,
            0x80..=u8::MAX => 0x00,
            0x01..=0x7F => 0x80 - value,
        };
        self.update_configuration(CHIP_ANA_HP_CTRL, hp_volume, hp_volume)
            .await?;
        Ok(true)
    }

    pub async fn mute_headphone(&mut self) -> Result<bool, I2C::Error> {
        self.modify_configuration_bit(CHIP_ANA_CTRL, CHIP_ANA_CTRL_MUTE_HP_BIT, true)
            .await?;
        Ok(true)
    }

    pub async fn unmute_headphone(&mut self) -> Result<bool, I2C::Error> {
        self.modify_configuration_bit(CHIP_ANA_CTRL, CHIP_ANA_CTRL_MUTE_HP_BIT, false)
            .await?;
        Ok(true)
    }

    pub async fn mute_lineout(&mut self) -> Result<bool, I2C::Error> {
        self.modify_configuration_bit(CHIP_ANA_CTRL, CHIP_ANA_CTRL_MUTE_LO_BIT, true)
            .await?;
        Ok(true)
    }

    pub async fn unmute_linout(&mut self) -> Result<bool, I2C::Error> {
        self.modify_configuration_bit(CHIP_ANA_CTRL, CHIP_ANA_CTRL_MUTE_LO_BIT, false)
            .await?;
        Ok(true)
    }

    pub async fn linein_level(&mut self, level: u8) -> Result<bool, I2C::Error> {
        let level = if level > 15 { 15 } else { level };
         self.update_configuration(CHIP_ANA_ADC_CTRL, 0x0, (level << 4) | level)
            .await?;
        Ok(true)
    }

    pub async fn lineout_level(&mut self, level: u8) -> Result<bool, I2C::Error> {
        let level = if level > 31 { 31 } else if level < 13 { 13 } else { level };
        self.update_configuration(CHIP_LINE_OUT_VOL, (level<<8)|level,(level<<8)|level )
            .await?;
        Ok(true)
    }

    pub async fn select_adc_input(&mut self, input: AdcInputSources) -> Result<bool, I2C::Error> {
        self.modify_configuration_bit(
            CHIP_ANA_CTRL,
            CHIP_ANA_CTRL_SELECT_ADC_BIT,
            (input as u8) == 1,
        )
        .await?;
        Ok(true)
    }
    pub async fn select_headphone_input(
        &mut self,
        input: HeadphoneInputSources,
    ) -> Result<bool, I2C::Error> {
        self.modify_configuration_bit(
            CHIP_ANA_CTRL,
            CHIP_ANA_CTRL_SELECT_HP_INPUT_BIT,
            (input as u8) == 1,
        )
        .await?;
        Ok(true)
    }

    // 0, 10, 20, 30 DB (0, 10, 100, 1000 x amplification)
    pub async fn set_microphone_gain(&mut self, db: u8) -> Result<bool, I2C::Error> {
        let mut _set_db_level = 0x0;
        if db <= 30 {
            _set_db_level = db / 10;
        }

        //fixed bias resistor = 2KOhm, ,biasvolt = 3v, variable pre-gain.
        //// mic on board =   self.update_configuration(CHIP_MIC_CTRL,0b00_00_00_11 , 0b00_10_00_10).await;
        //self.update_configuration(CHIP_MIC_CTRL,0b00_00_00_11 , 0b00_10_00_10).await;
        self.update_configuration(CHIP_MIC_CTRL, 0b00_00_00_11, 0b00_10_00_10)
            .await?;
        Ok(true)
    }

    pub async fn enable_audio_processing(&mut self) -> Result<bool, I2C::Error> {
        // DAP --> IS2_DOUT = 0bxx_xx_xx_11
        // DAP --> ADC = 0bxx_11_xx_xx
        // I2S_IN --> DAP = 0x01_xx_xx_xx
        // ADC --> DAP (MIX) = (upper) 0bxx_xx_xx_00

        //
        self.update_configuration(CHIP_SSS_CTRL, 0b00_00_00_00, 0b01_11_00_11)
            .await?;
        self.update_configuration(DAP_CONTROL, 0x00, 0b00_0_0_000_1)
            .await?;

        //        self.update_configuration(DAP_AVC_CTRL, 0b00_01_00_01, 0b00_0_0000_1).await;
        Ok(true)
    }

    pub async fn enable_bass_enhance(&mut self) -> Result<bool, I2C::Error> {
        self.update_configuration(DAP_BASS_ENHANCE, 0b0000000_0, 0b0_111_000_1)
            .await?;
        self.update_configuration(DAP_BASS_ENHANCE_CTRL, 0b0_011_1111, 0b0_0000111)
            .await?;
        Ok(true)
    }

    pub async fn disable_audio_processing(&mut self) -> Result<bool, I2C::Error> {
        self.update_configuration(DAP_CONTROL, 0x00, 0x00).await?;
      self.update_configuration(CHIP_SSS_CTRL, 0x00, 0b10_00_00_00).await?;

        Ok(true)
    }

    pub async fn enable_mixer(&mut self) -> Result<bool, I2C::Error> {
        self.update_configuration(DAP_CONTROL, 0x00, 0b0001_0001)
            .await?;
        Ok(true)
    }

    pub async fn enable_surround(&mut self) -> Result<bool, I2C::Error> {
        self.set_surround_enabled(true).await
    }

    pub async fn disable_surround(&mut self) -> Result<bool, I2C::Error> {
        self.set_surround_enabled(false).await
    }

    /// Enable or disable SGTL5000 surround processing without changing its depth.
    pub async fn set_surround_enabled(&mut self, enabled: bool) -> Result<bool, I2C::Error> {
        self.modify_configuration(DAP_SGTL_SURROUND, 0x0003, if enabled { 0x0003 } else { 0 })
            .await?;
        Ok(true)
    }

    /// Set surround depth using the codec's 3-bit width value (0..=7).
    ///
    /// This does not enable surround processing or change other surround
    /// settings. Values above 7 wrap to the corresponding 3-bit value.
    pub async fn set_surround_depth(&mut self, depth: u8) -> Result<bool, I2C::Error> {
        self.modify_configuration(DAP_SGTL_SURROUND, 0x0070, u16::from(depth & 0x07) << 4)
            .await?;
        Ok(true)
    }

    //sets the mix channel volume level (100%)
    pub async fn set_mix_channel_volume_level(&mut self) -> Result<bool, I2C::Error> {
        self.update_configuration(DAP_MIX_CHAN, 0x80, 0x00).await?;
        Ok(true)
    }

    //sets the mix channel volume level (100%)
    pub async fn set_main_channel_volume_level(&mut self) -> Result<bool, I2C::Error> {
        self.update_configuration(DAP_MAIN_CHAN, 0x80, 0x00).await?;
        Ok(true)
    }
}
