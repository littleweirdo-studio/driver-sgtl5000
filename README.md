```
 ⢎⡑⡎⠑⢹⠁⡇ ⣏⡉⣎⣵⣎⣵⣎⣵ ⡏⢱⣏⡱⡇⡇⢸⣏⡉⣏⡱
 ⠢⠜⠣⠝⠸ ⠧⠤⠤⠜⠫⠜⠫⠜⠫⠜ ⠧⠜⠇⠱⠇⠸⠃⠧⠤⠇⠱
 an I2C driver for Embedded HAL
```

Embedded HAL I2C driver for the [SGTL5000 Audio Chip](https://www.nxp.com/products/audio/audio-converters/ultra-low-power-audio-codec:SGTL5000). 

The SGTL5000 is a low-power stereo codec designed to provide a comprehensive audio solution for portable products that require line-in, mic-in, line-out, headphone-out and digital I/O.

Featuring:

- Ultra-low-power with very high performance and functionality
- Capless headphone and an integrated PLL to allow clock reuse within the system that helps achieve a lower overall system cost.

> [!CAUTION]
> This project is actively being developed with frequent breaking changes. APIs may shift, features are incomplete, and stability is not guaranteed. Use at your own risk and expect regular updates that might require code adjustments. Have fun!

> [!IMPORTANT]
> **Hi Squeaky Things** can happen at any time. This driver let the [_Little Weirdo_](https://https://github.com/littleweirdo-studio/little-weirdo) squeak, squuuueak, squeeeeeaak, squeaaaaaaaaak!

## Features

- `#![no_std]` async driver using Embedded HAL's `I2c` trait
- Codec detection and initialization (chip ID/revision, power-up, clock and I2S setup)
- Headphone and line-out volume, mute, and input level controls
- Microphone preamp gain (0/20/30/40 dB) and bias voltage configuration
- ADC gain and input source selection (microphone or line-in)
- Configurable routing between ADC, I2S, DAC, and DAP
- Digital audio processing: parametric EQ filters (low/high-pass, band-pass, notch, shelves) with 12 or 24 dB/octave slopes, bass enhance, surround, and mixer controls
- Both SGTL5000 I2C addresses (0x0A and 0x2A)

## Usage

```rust
use driver_sgtl5000::{
    DapInput, DacInput, FilterType, I2sOutput, LowPassSlope, MicrophoneBiasVoltage,
    MicrophoneGain, SurroundMode, SGTL5000,
};

// Make sure you provide the NXP SGTL5000 with an MCLK signal first before using I2C.
async fn main() {
    // Setup the I2C peripheral.
    // Depending on your target system and selected pins, this must be adapted to your needs.
    let config = Config::default();
    let i2c = I2c::new(peripherals.I2C0, config)
        .with_sda(peripherals.GPIO17)
        .with_scl(peripherals.GPIO18);

    // Initialize the driver using the I2C peripheral.
    // Use `SGTL5000::new_alternate_address(i2c)` for I2C address 0x2A instead of 0x0A.
    let mut sgtl500 = SGTL5000::new(i2c);

    // Check that the codec responds with the expected chip ID and read its revision.
    if sgtl500.ready().await.unwrap() {
        println!(
            "SGTL5000 chip ID 0x{:02x}, revision 0x{:02x}",
            sgtl500.get_chip_id().await.unwrap(),
            sgtl500.get_chip_revision().await.unwrap(),
        );
    }

    // Initialize and power up the codec (44.1 kHz, 256*Fs MCLK, 16-bit I2S slave by default).
    sgtl500.init().await.unwrap();
    sgtl500.power_up().await.unwrap();
    sgtl500.set_i2s_sclk_32fs(false).await.unwrap();

    // Input path: microphone or line-in, ADC gain, preamp gain, and mic bias voltage.
    sgtl500
        .select_adc_input(driver_sgtl5000::AdcInputSources::Microphone)
        .await
        .unwrap();
    sgtl500.set_adc_gain(4).await.unwrap(); // 1.5 dB steps, 0..=15
    sgtl500.set_microphone_gain(20).await.unwrap(); // 0, 20, 30, or 40 dB
    sgtl500.configure_microphone(MicrophoneGain::Db20).await.unwrap();
    sgtl500
        .set_microphone_preamp_gain(MicrophoneGain::Db30)
        .await
        .unwrap();
    sgtl500
        .set_microphone_bias_voltage(MicrophoneBiasVoltage::V2_00)
        .await
        .unwrap();
    sgtl500.linein_level(10).await.unwrap(); // 0..=15

    // Output path: DAC/headphone and line-out levels, mutes, and input selection.
    sgtl500.dac_volume(0x3C).await.unwrap(); // 0x3C = 0 dB, 0xF0 = -90 dB
    sgtl500.headphone_volume(60).await.unwrap(); // 0..=127
    sgtl500.unmute_headphone().await.unwrap();
    sgtl500.unmute_linout().await.unwrap();
    sgtl500.lineout_level(20).await.unwrap(); // 13..=31
    sgtl500
        .select_headphone_input(driver_sgtl5000::HeadphoneInputSources::DAC)
        .await
        .unwrap();

    // Digital audio routing: ADC/I2S/DAP/DAC, I2S output, and the DAP mixer.
    sgtl500.set_dap_powered(true).await.unwrap();
    sgtl500.set_dap_enabled(true).await.unwrap();
    sgtl500.set_dap_input(DapInput::I2s).await.unwrap();
    sgtl500.set_dap_mixer_input(DapInput::Adc).await.unwrap();
    sgtl500.set_dap_mixer_enabled(true).await.unwrap();
    sgtl500.set_dac_input(DacInput::Dap).await.unwrap();
    sgtl500.set_i2s_output(I2sOutput::Dap).await.unwrap();

    // Or use the convenience routing helpers for audio processing and mixing.
    sgtl500.enable_audio_processing().await.unwrap();
    sgtl500.enable_bass_enhance().await.unwrap();
    sgtl500.enable_mixer().await.unwrap();
    sgtl500.set_main_channel_volume_level().await.unwrap();
    sgtl500.set_mix_channel_volume_level().await.unwrap();
    sgtl500.enable_surround().await.unwrap();
    sgtl500.set_surround_mode(SurroundMode::Stereo).await.unwrap();
    sgtl500.set_surround_depth(3).await.unwrap(); // 0..=7
    sgtl500.disable_surround().await.unwrap();

    // Parametric EQ filters: normalized cutoff/resonance 0..=65535.
    // (Configured bands are not active until `set_parametric_eq_enabled(true)`.)
    sgtl500.configure_low_pass(8_000, 32_768).await.unwrap();
    sgtl500
        .configure_low_pass_with_slope(8_000, 32_768, LowPassSlope::Db24)
        .await
        .unwrap();
    sgtl500
        .configure_filter_with_slope(4_000, 32_768, FilterType::HighPass, LowPassSlope::Db12)
        .await
        .unwrap();
    sgtl500
        .configure_filter_with_slope(16_000, 32_768, FilterType::BandPass, LowPassSlope::Db12)
        .await
        .unwrap();
    sgtl500
        .configure_filter_with_slope(1_000, 32_768, FilterType::Notch, LowPassSlope::Db12)
        .await
        .unwrap();
    // For shelves, resonance selects gain from -12 dB to +12 dB in 1 dB steps.
    sgtl500
        .configure_filter_with_slope(2_000, 40_000, FilterType::LowShelf, LowPassSlope::Db12)
        .await
        .unwrap();
    sgtl500
        .configure_filter_with_slope(20_000, 25_000, FilterType::HighShelf, LowPassSlope::Db12)
        .await
        .unwrap();
    sgtl500.set_parametric_eq_enabled(true).await.unwrap();

    // Bypass the processing, mute the outputs, and power off again when done.
    sgtl500.set_parametric_eq_enabled(false).await.unwrap();
    sgtl500.disable_audio_processing().await.unwrap();
    sgtl500.mute_headphone().await.unwrap();
    sgtl500.mute_lineout().await.unwrap();
}
```

## Examples

In the example folder you find two ESP32 examples:

1. loopback test (listen to input and stream it to the output).
2. play a wav-file continuously.

## Tests

Run the library unit tests on an {target} with (e.g. aarch64-apple-darwin):

```sh
cargo +stable test --lib --target {target}
```

ESP32-only development dependencies and linker flags are scoped to the Xtensa
target, so they are not built or applied for host tests.

## Credits

- Inspiration is taken from the teensy implementation of the SGTL5000 driver.
- [Small Braille ASCII Font](https://patorjk.com/software/taag/#p=display&f=Small+Braille&t=LITTLE+WEIRDO&x=rainbow1&v=1&h=1&w=80&we=false)

