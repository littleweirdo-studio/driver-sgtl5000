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

fn low_pass_coefficients(cutoff: u16, resonance: u16) -> Result<[i32; 5], FilterParameterError> {
    filter_coefficients(cutoff, resonance, FilterType::LowPass)
}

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

#[test]
fn initialization_keeps_both_zero_cross_detectors_enabled() {
    let mut codec = SGTL5000::new(MockI2c::default());
    run(codec.init()).unwrap();
    run(codec.power_up()).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_ANA_CTRL] & 0x0137, 0x0022);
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
    let natural_frequency = (f64::from(cutoff) / f64::from(u16::MAX)).atan() / std::f64::consts::PI;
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
fn shelf_coefficients_match_gain_for_both_slopes() {
    let cutoff = 8_000;
    for kind in [FilterType::LowShelf, FilterType::HighShelf] {
        for (slope, sections) in [(LowPassSlope::Db12, 2), (LowPassSlope::Db24, 4)] {
            for gain_db in -12..=12 {
                let control = (((gain_db + 12) * 65_535 + 12) / 24) as u16;
                let coefficients = shelf_coefficients(cutoff, control, kind, slope);
                let shelf_frequency = if kind == FilterType::LowShelf {
                    0.0
                } else {
                    0.5
                };
                let target_gain = 10.0_f64.powf(f64::from(gain_db) / 20.0);
                let actual_gain = response(coefficients, shelf_frequency).powi(sections);
                assert!((actual_gain / target_gain - 1.0).abs() < 0.001);
                for frequency in [0.001, 0.03, 0.22] {
                    let g = f64::from(cutoff) / f64::from(u16::MAX);
                    let frequency_tangent = (std::f64::consts::PI * frequency).tan();
                    let gain = 10.0_f64.powf(f64::from(gain_db) / (20.0 * f64::from(sections)));
                    let numerator = match kind {
                        FilterType::LowShelf => (gain * g).hypot(frequency_tangent),
                        FilterType::HighShelf => g.hypot(gain * frequency_tangent),
                        _ => unreachable!(),
                    };
                    let expected = (numerator / g.hypot(frequency_tangent)).powi(sections);
                    let actual = response(coefficients, frequency).powi(sections);
                    assert!(
                        (actual - expected).abs() < 0.001 * expected,
                        "{kind:?} {gain_db} dB at {frequency}: expected {expected}, got {actual}"
                    );
                }
            }
        }
    }
}

#[test]
fn shelf_extremes_fit_codec_coefficients_and_zero_cutoff_is_stable() {
    for kind in [FilterType::LowShelf, FilterType::HighShelf] {
        for slope in [LowPassSlope::Db12, LowPassSlope::Db24] {
            for control in [0, u16::MAX / 2, u16::MAX] {
                for cutoff in 0..=u16::MAX {
                    let coefficients = shelf_coefficients(cutoff, control, kind, slope);
                    assert!(coefficients
                        .iter()
                        .all(|&c| (-(1 << 19)..(1 << 19)).contains(&c)));
                    assert!(i64::from(coefficients[3]) < BIQUAD_SCALE);
                }
            }
        }
    }
}

#[test]
fn configures_four_sections_for_a_24_db_shelf() {
    let mut codec = SGTL5000::new(MockI2c::default());
    run(codec.configure_filter_with_slope(
        8_000,
        u16::MAX,
        FilterType::HighShelf,
        LowPassSlope::Db24,
    ))
    .unwrap();
    assert_eq!(codec.i2c.registers[&DAP_PEQ] & 7, 4);
    for band in 0..4 {
        assert!(codec
            .i2c
            .writes
            .contains(&(DAP_FILTER_COEF_ACCESS, 0x0100 | band)));
    }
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

    run(codec.configure_filter_with_slope(8_000, 32_000, FilterType::HighPass, LowPassSlope::Db24))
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
fn mixer_and_i2s_clock_controls_preserve_other_settings() {
    let mut mock = MockI2c::default();
    mock.registers.insert(CHIP_SSS_CTRL, 0xa57f);
    mock.registers.insert(DAP_CONTROL, 0x0081);
    mock.registers.insert(CHIP_I2S_CTRL, 0x0030);
    let mut codec = SGTL5000::new(mock);

    run(codec.set_dap_mixer_input(DapInput::Adc)).unwrap();
    run(codec.set_dap_mixer_enabled(true)).unwrap();
    run(codec.set_i2s_sclk_32fs(true)).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_SSS_CTRL], 0xa47f);
    assert_eq!(codec.i2c.registers[&DAP_CONTROL], 0x0091);
    assert_eq!(codec.i2c.registers[&CHIP_I2S_CTRL], 0x0130);

    run(codec.set_dap_mixer_input(DapInput::I2s)).unwrap();
    run(codec.set_dap_mixer_enabled(false)).unwrap();
    run(codec.set_i2s_sclk_32fs(false)).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_SSS_CTRL], 0xa57f);
    assert_eq!(codec.i2c.registers[&DAP_CONTROL], 0x0081);
    assert_eq!(codec.i2c.registers[&CHIP_I2S_CTRL], 0x0030);
}

#[test]
fn mixer_control_propagates_i2c_errors() {
    let mut mock = MockI2c::default();
    mock.fail_on = Some(2);
    let mut codec = SGTL5000::new(mock);
    assert_eq!(run(codec.set_dap_mixer_enabled(true)), Err(ErrorKind::Bus));
}

#[test]
fn microphone_selection_propagates_i2c_read_errors() {
    let mut mock = MockI2c::default();
    mock.fail_on = Some(1);
    let mut codec = SGTL5000::new(mock);
    assert_eq!(
        run(codec.select_adc_input(AdcInputSources::Microphone)),
        Err(ErrorKind::Bus)
    );
}

#[test]
fn microphone_gain_uses_documented_steps_and_preserves_bias() {
    let mut mock = MockI2c::default();
    mock.registers.insert(CHIP_MIC_CTRL, 0x8324);
    let mut codec = SGTL5000::new(mock);
    for (gain, expected) in [
        (MicrophoneGain::Db0, 0x8324),
        (MicrophoneGain::Db20, 0x8325),
        (MicrophoneGain::Db30, 0x8326),
        (MicrophoneGain::Db40, 0x8327),
    ] {
        run(codec.set_microphone_preamp_gain(gain)).unwrap();
        assert_eq!(codec.i2c.registers[&CHIP_MIC_CTRL], expected);
    }
    run(codec.set_microphone_gain(20)).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_MIC_CTRL], 0x8325);
    let calls = codec.i2c.calls;
    assert_eq!(
        run(codec.set_microphone_gain(10)),
        Err(InputGainError::InvalidValue)
    );
    assert_eq!(codec.i2c.calls, calls);
}

#[test]
fn microphone_bias_voltage_preserves_resistor_gain_and_other_bits() {
    let mut mock = MockI2c::default();
    mock.registers.insert(CHIP_MIC_CTRL, 0x8303);
    let mut codec = SGTL5000::new(mock);
    for (voltage, expected) in [
        (MicrophoneBiasVoltage::V1_25, 0x8303),
        (MicrophoneBiasVoltage::V1_50, 0x8313),
        (MicrophoneBiasVoltage::V1_75, 0x8323),
        (MicrophoneBiasVoltage::V2_00, 0x8333),
        (MicrophoneBiasVoltage::V2_25, 0x8343),
        (MicrophoneBiasVoltage::V2_50, 0x8353),
        (MicrophoneBiasVoltage::V2_75, 0x8363),
        (MicrophoneBiasVoltage::V3_00, 0x8373),
    ] {
        run(codec.set_microphone_bias_voltage(voltage)).unwrap();
        assert_eq!(codec.i2c.registers[&CHIP_MIC_CTRL], expected);
    }
    for offset in [1, 2] {
        codec.i2c.fail_on = Some(codec.i2c.calls + offset);
        assert_eq!(
            run(codec.set_microphone_bias_voltage(MicrophoneBiasVoltage::V1_25)),
            Err(ErrorKind::Bus)
        );
    }
}

#[test]
fn adc_gain_preserves_attenuation_and_rejects_invalid_values() {
    let mut mock = MockI2c::default();
    mock.registers.insert(CHIP_ANA_ADC_CTRL, 0x8100);
    let mut codec = SGTL5000::new(mock);
    for (step, expected) in [(0, 0x8100), (10, 0x81aa), (15, 0x81ff)] {
        run(codec.set_adc_gain(step)).unwrap();
        assert_eq!(codec.i2c.registers[&CHIP_ANA_ADC_CTRL], expected);
    }
    assert_eq!(
        run(codec.set_adc_gain(16)),
        Err(InputGainError::InvalidValue)
    );
    codec.i2c.fail_on = Some(codec.i2c.calls + 1);
    assert_eq!(
        run(codec.set_adc_gain(1)),
        Err(InputGainError::I2c(ErrorKind::Bus))
    );
}

#[test]
fn dac_volume_writes_both_channels_without_changing_mute_bits() {
    let mut mock = MockI2c::default();
    mock.registers.insert(CHIP_ADCDAC_CTRL, 0x030c);
    let mut codec = SGTL5000::new(mock);

    for (value, expected) in [
        (0x3c, 0x3c3c),
        (0xf0, 0xf0f0),
        (0xfc, 0xfcfc),
        (0xff, 0xffff),
    ] {
        run(codec.dac_volume(value)).unwrap();
        assert_eq!(codec.i2c.writes.last(), Some(&(CHIP_DAC_VOL, expected)));
    }
    assert_eq!(codec.i2c.calls, 4);
    assert_eq!(codec.i2c.registers[&CHIP_ADCDAC_CTRL], 0x030c);
}

#[test]
fn dac_volume_rejects_reserved_values_and_reports_i2c_errors() {
    let mut codec = SGTL5000::new(MockI2c::default());
    for value in [0x00, 0x3b] {
        assert_eq!(
            run(codec.dac_volume(value)),
            Err(DacVolumeError::ReservedValue)
        );
    }
    assert_eq!(codec.i2c.calls, 0);

    codec.i2c.fail_on = Some(1);
    assert_eq!(
        run(codec.dac_volume(0x3c)),
        Err(DacVolumeError::I2c(ErrorKind::Bus))
    );
    assert!(codec.i2c.writes.is_empty());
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

    run(codec.set_surround_mode(SurroundMode::Mono)).unwrap();
    assert_eq!(codec.i2c.registers[&DAP_SGTL_SURROUND], 0xa55a);
    run(codec.set_surround_mode(SurroundMode::Stereo)).unwrap();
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

#[test]
fn line_levels_clamp_and_preserve_unrelated_bits() {
    let mut mock = MockI2c::default();
    mock.registers.insert(CHIP_ANA_ADC_CTRL, 0x8100);
    let mut codec = SGTL5000::new(mock);
    run(codec.linein_level(20)).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_ANA_ADC_CTRL], 0x81ff);
    run(codec.linein_level(10)).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_ANA_ADC_CTRL], 0x81aa);

    run(codec.lineout_level(5)).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_LINE_OUT_VOL], 0x0d0d);
    run(codec.lineout_level(40)).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_LINE_OUT_VOL], 0x1f1f);
}

#[test]
fn lineout_mute_controls_update_high_register_byte() {
    let mut mock = MockI2c::default();
    mock.registers.insert(CHIP_ANA_CTRL, 0x0000);
    let mut codec = SGTL5000::new(mock);
    run(codec.mute_lineout()).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_ANA_CTRL], 0x0100);
    run(codec.unmute_lineout()).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_ANA_CTRL], 0x0000);
}

#[test]
fn disabling_audio_processing_restores_default_routing() {
    let mut codec = SGTL5000::new(MockI2c::default());
    run(codec.enable_audio_processing()).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_SSS_CTRL], 0x0073);
    assert_eq!(codec.i2c.registers[&DAP_CONTROL], 0x0001);
    run(codec.disable_audio_processing()).unwrap();
    assert_eq!(codec.i2c.registers[&CHIP_SSS_CTRL], 0x0010);
    assert_eq!(codec.i2c.registers[&DAP_CONTROL], 0x0000);
}
