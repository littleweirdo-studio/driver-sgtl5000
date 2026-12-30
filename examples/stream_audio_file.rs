#![no_std]
#![no_main]

use driver_sgtl5000::SGTL5000;
use embassy_executor::Spawner;
use esp_backtrace as _;
use esp_hal::i2c::master::{Config, I2c};
use esp_hal::i2s::master::Channels;
use esp_hal::i2s::master::{DataFormat, I2s};
use esp_hal::time::Rate;
use esp_hal::timer::timg::TimerGroup;
use esp_println::println;
esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: Spawner) {
    const AMOUNT_OF_SAMPLES_BUFFERING: usize = 1024;
    const BUFFER_SIZE: usize = 4 * AMOUNT_OF_SAMPLES_BUFFERING;

    // init CPU
    let config = esp_hal::Config::default().with_cpu_clock(esp_hal::clock::CpuClock::_240MHz);
    let peripherals = esp_hal::init(config);
    let timg0 = TimerGroup::new(peripherals.TIMG0);

    esp_rtos::start(timg0.timer0);

    let tx_buffer = esp_hal::dma_tx_stream_buffer!(BUFFER_SIZE, AMOUNT_OF_SAMPLES_BUFFERING);

    let dma_channel = peripherals.DMA_CH0;
    let mut i2s = I2s::new(
        peripherals.I2S0,
        dma_channel,
        esp_hal::i2s::master::TdmConfig::new_tdm_philips()
            .with_sample_rate(Rate::from_hz(44100))
            .with_data_format(DataFormat::Data16Channel16)
            .with_channels(Channels::STEREO),
    )
    .unwrap()
    .into_async();
    i2s = i2s.with_mclk(peripherals.GPIO42);

    let i2s_tx = i2s
        .i2s_tx
        .with_bclk(peripherals.GPIO40)
        .with_ws(peripherals.GPIO41)
        .with_dout(peripherals.GPIO38)
        .build();

    let config = Config::default();
    let i2c = I2c::new(peripherals.I2C0, config)
        .unwrap()
        .with_sda(peripherals.GPIO47)
        .with_scl(peripherals.GPIO48)
        .into_async();

    let mut sgtl500 = SGTL5000::new(i2c);

    println!("Check if the SGTL5000 is ready and respond to commands\n");
    println!(
        "--> SGTL5000 :: Chip Ready {:?}",
        sgtl500.ready().await.unwrap()
    );

    println!("Initialize the SGTL5000\n");
    println!(
        "--> SGTL5000 :: Chip Revision {:#x}",
        sgtl500.get_chip_revision().await.unwrap()
    );
    println!("-:= > SGTL5000 :: Codec init {:?}", sgtl500.init().await);
    println!(
        "-:= > SGTL5000 :: Codec power_up {:?}",
        sgtl500.power_up().await
    );

    println!(
        "--> SGTL5000 ::Volume to 80 {:?}",
        sgtl500.headphone_volume(30).await
    );

    let _ = sgtl500.enable_audio_processing().await;
    // sgtl500.enable_bass_enhance();

    let audio_sample = include_bytes!("sample.raw");

    let mut counter = 0;
    let mut transfer = i2s_tx.write(tx_buffer).unwrap();

    loop {
        let _waiting = transfer.wait_for_available_async().await;
        let avail = transfer.available_bytes();
        if avail > 0 {
            transfer.push_with(|buffer| {
                for i in 0..(buffer.len() / 4) {
                    // left
                    buffer[i * 4] = audio_sample[counter * 2];
                    buffer[i * 4 + 1] = audio_sample[counter * 2 + 1];
                    //right
                    buffer[i * 4 + 2] = audio_sample[counter * 2];
                    buffer[i * 4 + 3] = audio_sample[counter * 2 + 1];
                    counter = counter + 1;
                    if counter * 2 >= audio_sample.len() {
                        counter = 0;
                    }
                }
                buffer.len()
            });
        }
    }
}
