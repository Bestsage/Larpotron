#![no_std]
#![no_main]

mod board;
mod pyro;
mod ina226;
mod icm45686;

use defmt::info;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};
use embassy_stm32::adc::{Adc, SampleTime};
use embassy_stm32::i2c;
use embassy_stm32::i2c::I2c;
use embassy_stm32::time::Hertz;
use embassy_stm32::{bind_interrupts, dma, peripherals};
use embassy_stm32::spi::{self, Spi};

bind_interrupts!(struct Irqs {
        DMA1_CHANNEL1 => dma::InterruptHandler<peripherals::DMA1_CH1>;
        DMA1_CHANNEL2 => dma::InterruptHandler<peripherals::DMA1_CH2>;
    });

use crate::icm45686::Icm45686;
use crate::pyro::PyroChannel;
use crate::pyro::OutputMode::SmartPyro;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(board::config());
    let mut pyro1_sense = p.PA1;
    let mut pyro2_sense = p.PA0;

    let mut i2c_config = i2c::Config::default();
    i2c_config.frequency = Hertz(400_000);
    let mut i2c = I2c::new_blocking(p.I2C1, p.PA15, p.PB7, i2c_config);

    let mut led = Output::new(p.PA9, Level::Low, Speed::Low);

    let mut spi1_config = spi::Config::default();
    spi1_config.frequency = Hertz(10_000_000);
    let mut spi1 = Spi::new(
        p.SPI1,
        p.PA5,
        p.PA7,
        p.PA6,
        p.DMA1_CH1,
        p.DMA1_CH2,
        Irqs,
        spi1_config,
    );

    let mut  cs_imu = Output::new(p.PA4, Level::High, Speed::VeryHigh);
    let mut cs_brm = Output::new(p.PB1, Level::High, Speed::VeryHigh);
    let mut cs_mgm = Output::new(p.PC4, Level::High, Speed::VeryHigh);


    let mut icm = Icm45686::new(cs_imu);

    let mut pyro1 = PyroChannel::new(
        Output::new(p.PC14, Level::Low, Speed::Low),
        SmartPyro { max_duration_ms: 500 },
    );

    let mut pyro2 = PyroChannel::new(
        Output::new(p.PC13, Level::Low, Speed::Low),
        SmartPyro { max_duration_ms: 500 },
    );

    let mut adc = Adc::new(p.ADC1, Default::default());

    let ina = ina226::Ina226::new(ina226::ADDR);

    assert_eq!(ina.manufacturer_id(&mut i2c), Ok(ina226::EXPECTED_MFG_ID));
    assert_eq!(icm.who_am_i(&mut spi1).await, Ok(icm45686::EXPECTED_WHO_AM_I));
    info!("Larpotron boot!");

    loop {

        //::after_millis(500).await;
        info!("tick");
        led.toggle();
        let raw1 = adc.blocking_read(&mut pyro1_sense, SampleTime::CYCLES92_5);
        let raw2 = adc.blocking_read(&mut pyro2_sense, SampleTime::CYCLES92_5);
        pyro1.update(raw1);
        pyro2.update(raw2);
        ina.current_a(&mut i2c);
        if let Ok(v) = ina.bus_voltage_v(&mut i2c) {
            info!("Vbus: {} V", v);
        }
        if let Ok(i) = ina.current_a(&mut i2c) {
            info!("I: {} A", i);
        }

    }
}