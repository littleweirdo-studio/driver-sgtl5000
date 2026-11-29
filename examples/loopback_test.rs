#![no_std]
#![no_main]

use core::num;

use driver_sgtl5000::SGTL5000;
use embassy_executor::Spawner;
use embassy_sync::{
    blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel, pubsub::PubSubChannel,
    watch::Watch,
};
use embassy_time::{Duration, Timer};
use esp_alloc::heap_allocator;
use esp_backtrace as _;
use esp_hal::i2c::master::{Config, I2c};
use esp_hal::timer::timg::TimerGroup;
use esp_hal::{
    clock::CpuClock,
    ram,
    system::{Cpu, CpuControl, Stack},
};
use esp_println::println;
esp_bootloader_esp_idf::esp_app_desc!();
use esp_hal::i2s::master::Channels;
use esp_hal::time::Rate;
use esp_hal::{
    delay::Delay,
    gpio::NoPin,
    i2s::master::{DataFormat, I2s},
    xtensa_lx_rt::entry,
};

#[esp_rtos::main]
async fn main(spawner: Spawner) {
    const SAMPLE_RATE: u32 = 44100;
    const AMOUNT_OF_SAMPLES_BUFFERING: usize = 1024;
    const BUFFER_SIZE: usize = 4 * AMOUNT_OF_SAMPLES_BUFFERING;

    // init CPU
    let mut config = esp_hal::Config::default().with_cpu_clock(esp_hal::clock::CpuClock::_240MHz);
    let peripherals = esp_hal::init(config);
    let timg0 = TimerGroup::new(peripherals.TIMG0);

    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let tx_buffer = esp_hal::dma_tx_stream_buffer!(BUFFER_SIZE, AMOUNT_OF_SAMPLES_BUFFERING);
    let rx_buffer = esp_hal::dma_rx_stream_buffer!(BUFFER_SIZE, AMOUNT_OF_SAMPLES_BUFFERING);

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

    let mut i2s_tx = i2s
        .i2s_tx
        .with_bclk(peripherals.GPIO40)
        .with_ws(peripherals.GPIO41)
        .with_dout(peripherals.GPIO38)
        .build();

    let mut i2s_rx = i2s.i2s_rx.with_din(peripherals.GPIO39).build();

    let mut config = Config::default();
    let mut i2c = I2c::new(peripherals.I2C0, config)
        .unwrap()
        .with_sda(peripherals.GPIO47)
        .with_scl(peripherals.GPIO48)
        .into_async();

    let mut sgtl500 = SGTL5000::new(i2c);

    println!("Check if the SGTL5000 is ready and respond to commands\n");
    let _init_result = sgtl500.init().await;
    println!("-:= > SGTL5000 :: Codec init {:?}", _init_result);
    let _power_up_result = sgtl500.power_up().await;
    println!("-:= > SGTL5000 :: Codec power_up {:?}", _power_up_result);
    let _ = sgtl500.headphone_volume(60).await;
    if let Err(error) = sgtl500.dac_volume(0x3c).await {
        println!("failed to set initial DAC volume: {:?}", error);
    }
    let _ = sgtl500
        .select_adc_input(driver_sgtl5000::AdcInputSources::Microphone)
        .await;
    let _ = sgtl500.set_microphone_gain(30).await;
    let _ = sgtl500.lineout_level(20).await;
    let _ = sgtl500.linein_level(10).await;
    let _ = sgtl500.enable_audio_processing().await;

    let _ = sgtl500.set_dap_powered(true).await;
    if let Err(error) = sgtl500.set_parametric_eq_enabled(false).await {
        println!(
            "failed to bypass the external filter during startup: {:?}",
            error
        );
    }
    let _ = sgtl500.set_dap_input(driver_sgtl5000::DapInput::Adc).await;

    let _ = sgtl500.set_dap_enabled(true).await;

    let _ = sgtl500.set_dac_input(driver_sgtl5000::DacInput::Dap).await;

    println!("recording start");
    println!("start!");

    let mut transfer = i2s_tx.write(tx_buffer).unwrap();
    let mut receiver = i2s_rx.read(rx_buffer).unwrap();
    let audio_sample = core::cell::RefCell::new([0u8; SAMPLE_RATE as usize * 4]);
    //  let mut audio_sample = include_bytes!("sample.raw");
    let mut buffer_receiver = [0u8; BUFFER_SIZE];
    let mut buffer_transfer = [0u8; BUFFER_SIZE];

    let mut counter = 0;
    let mut counter2 = 0;
    let mut stop = false;
    loop {
        let tx_fut = async {
            loop {
                let waiting = transfer.wait_for_available_async().await;
                match waiting {
                    Ok(_) => {}
                    Err(e) => println!("tx {:?}", e),
                }
                let avail_transfer = transfer.available_bytes();

                if (avail_transfer > 0) {
                    let avail = usize::min(BUFFER_SIZE, avail_transfer);
                    let samples = audio_sample.borrow();
                    for i in 0..(avail / 4) {
                        // left
                        buffer_transfer[i * 4] = samples[counter * 4];
                        buffer_transfer[i * 4 + 1] = samples[counter * 4 + 1];
                        //right
                        buffer_transfer[i * 4 + 2] = samples[counter * 4 + 2];
                        buffer_transfer[i * 4 + 3] = samples[counter * 4 + 3];
                        counter = counter + 1;
                        if counter * 4 >= samples.len() {
                            counter = 0;
                        }
                    }
                    // transfer.push(&buffer_transfer[0..avail]);
                    transfer.push(&buffer_transfer[0..avail]);
                }
            }
        };

        let rx_fut = async {
            loop {
                let waiting = receiver.wait_for_available_async().await;
                match waiting {
                    Ok(_) => {}
                    Err(e) => println!("rx {:?}", e),
                }
                let avail_receiver = receiver.available_bytes();

                if (avail_receiver > 0) {
                    receiver.pop(&mut buffer_receiver[..avail_receiver]);
                    let mut samples = audio_sample.borrow_mut();
                    if counter2 + avail_receiver > samples.len() {
                        counter2 = 0;
                        stop = false;
                    }
                    if !stop {
                        for i in 0..(avail_receiver) {
                            samples[counter2 + i] = buffer_receiver[i];
                        }
                        counter2 = counter2 + avail_receiver;
                    }
                }
            }
        };
        embassy_futures::join::join(tx_fut, rx_fut).await;
    }
}
