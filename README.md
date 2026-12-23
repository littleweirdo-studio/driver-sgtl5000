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
> **Hi Squeaky Things** can happen at any time. This driver let the [_Little Weirdo_](https://github.com/hi-squeaky-things/little-weirdo) squeak, squuuueak, squeeeeeaak, squeaaaaaaaaak!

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

## DAC volume

Use `codec.dac_volume(value).await?` to set both DAC channels to the same raw
register value. `0x3C` is 0 dB, `0xF0` is -90 dB, and `0xFC` through `0xFF`
mute the channels. Values below `0x3C` are reserved and return an error without
writing to the codec. The separate DAC mute bits are not changed.

## DAP filters

The codec can apply low-pass, high-pass, band-pass, notch, low-shelf, and
high-shelf responses in its digital audio processor (DAP). Each response
supports 12 or 24 dB slope choices. Coefficients are calculated
with integer arithmetic, and the codec filters the audio. The `cutoff` and
`resonance` inputs are normalized `u16` controls compatible with little_weirdo,
not Hz and Q:

- `g = cutoff / 65535`, with natural frequency `sample_rate * atan(g) / π`.
  The maximum is one quarter of the sample rate (11,025 Hz at 44.1 kHz).
- Resonance maps quadratically from Q = 0.5 to Q = 10. A high Q can produce
  significant gain and clipping. The natural frequency is not necessarily the
  -3 dB frequency when Q changes.
- For shelves, `resonance` instead selects -12 to +12 dB gain in 1 dB steps
  using the same normalized mapping as little_weirdo. The 12/24 slope choices
  use two/four first-order sections, preserving the total shelf gain. At zero
  cutoff, low shelf is unity and high shelf is constant gain. Codec coefficient
  quantization limits accuracy at very low nonzero cutoffs.
- For the other responses, zero cutoff, unstable settings, and coefficients
  outside the codec's 20-bit range return a parameter error. Low-pass and notch responses are also
  rejected if quantization changes their unity DC gain by more than 5%.

The following example assumes the codec has already been initialized and
powered up, with I2S and the analog output configured. The caller chooses the
routing explicitly; configuring the filter alone does not route or enable DAP.

```rust
use driver_sgtl5000::{DacInput, DapInput, FilterError, SGTL5000};
use embedded_hal_async::i2c::I2c;

async fn enable_playback_filter<I: I2c>(
    codec: &mut SGTL5000<I>,
) -> Result<(), FilterError<I::Error>> {
    codec.set_dap_powered(true).await.map_err(FilterError::I2c)?;
    codec.configure_low_pass(8_000, 32_000).await?;
    codec.set_parametric_eq_enabled(true).await.map_err(FilterError::I2c)?;
    codec.set_dap_input(DapInput::I2s).await.map_err(FilterError::I2c)?;
    codec.set_dap_enabled(true).await.map_err(FilterError::I2c)?;
    codec.set_dac_input(DacInput::Dap).await.map_err(FilterError::I2c)?;
    Ok(())
}
```

Use `configure_low_pass_with_slope(cutoff, resonance, LowPassSlope::Db24)` to
select the 24 dB slope; `configure_low_pass` remains the 12 dB convenience
method for low-pass filtering. Use `configure_filter_with_slope` to select
another response:

```rust
use driver_sgtl5000::{FilterType, LowPassSlope};

codec
    .configure_filter_with_slope(
        8_000,
        32_000,
        FilterType::Notch,
        LowPassSlope::Db24,
    )
    .await?;
```

These methods replace PEQ bands starting at 0 and select up to four sections.
Use `set_parametric_eq_enabled(false)` to bypass the EQ while leaving the DAP
and routing active. For other routes, use `set_dap_input`, `set_dac_input`,
and `set_i2s_output`. A disabled DAP passes no audio. Enabling PEQ replaces
any selected tone or graphic EQ mode. Mute or bypass before changing
coefficients to avoid transients. An I2C error may leave a partial
configuration: retry successfully before enabling the filter.

For DAP mixing, select the second source with `set_dap_mixer_input` and enable
it with `set_dap_mixer_enabled`; these preserve the other routing and DAP
control bits. Set the mixer channel level separately. Use
`set_i2s_sclk_32fs(true)` when the codec's I2S bit clock is 32 times the
sample rate, or `false` for 64 times the sample rate.

Microphone preamp gain uses the documented 0, 20, 30, and 40 dB steps.
`configure_microphone` configures the bias and gain; `set_microphone_preamp_gain`
preserves the current bias. `set_adc_gain` controls both ADC channels in 1.5 dB
steps from 0 to 15 and rejects out-of-range values. `set_microphone_bias_voltage`
selects the nominal 1.25–3.00 V bias in 0.25 V steps without changing the bias
resistor or preamp gain; the achievable voltage depends on the supply.

## Surround

Surround processing is controlled separately from DAP power, enable, and
routing. Set its depth with `set_surround_depth(0..=7)`, then turn it on or off
with `set_surround_enabled(true/false)` (or `enable_surround` /
`disable_surround`). Select mono or stereo with
`set_surround_mode(SurroundMode::Mono)` or
`set_surround_mode(SurroundMode::Stereo)`. The mode setting preserves the depth;
the depth uses the codec's 3-bit width setting and does not itself enable
surround or the DAP. The DAP must be powered, enabled, and routed to the desired
output for the effect to be heard.

## Credits

- Inspiration is taken from the teensy implementation of the SGTL5000 driver.
- [Small Braille ASCII Font](https://patorjk.com/software/taag/#p=display&f=Small+Braille&t=LITTLE+WEIRDO&x=rainbow1&v=1&h=1&w=80&we=false)

