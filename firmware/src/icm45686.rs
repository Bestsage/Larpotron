use embassy_stm32::gpio::Output;
use embassy_stm32::mode::Async;
use embassy_stm32::spi;
use embassy_stm32::spi::mode::Master;
use embassy_stm32::spi::Spi;

pub const EXPECTED_WHO_AM_I: u8 = 0xE9;
const REG_ACCEL_DATA: u8    = 0x00; // début du burst 12 octets (AX..GZ), p. 62
const REG_PWR_MGMT0: u8     = 0x10; // p. 70
const REG_ACCEL_CONFIG0: u8 = 0x1B; // p. 78
const ACCEL_SCALE: f32 = 32.0 / 32768.0;
const REG_GYRO_CONFIG0: u8  = 0x1C; // p. 79
const  GYRO_SCALE: f32 = 4000.0 / 32768.0;
const REG_WHO_AM_I: u8      = 0x72; // attendu: 0xE9
const MODE_OFF: u8 = 0b00;
const MODE_LP: u8  = 0b10;
const MODE_LN: u8  = 0b11;

// Partagés entre ACCEL_CONFIG0 et GYRO_CONFIG0
const ODR_1600HZ: u8 = 0b0101;
const ODR_800HZ: u8  = 0b0110;
const ODR_400HZ: u8  = 0b0111;
const ACCEL_FS_32G: u8    = 0b000;
const ACCEL_FS_16G: u8    = 0b001;
const GYRO_FS_4000DPS: u8 = 0b0000;
const GYRO_FS_2000DPS: u8 = 0b0001;
#[derive(Copy, Clone, defmt::Format)]
pub struct ImuSample {
    pub accel_g: [f32; 3],  // [x, y, z] en g
    pub gyro_dps: [f32; 3], // [x, y, z] en °/s
}
pub struct Icm45686<'d> { cs: Output<'d> }
impl<'d> Icm45686<'d> {
    pub fn new(mut cs: Output<'d>) -> Self {
        cs.set_high();
        Self{cs}
    }
    async fn read_reg(&mut self, spi: &mut Spi<'_, Async, Master>, reg: u8) -> Result<u8, spi::Error> {
        let mut buf = [reg | 0x80, 0x00];
        self.cs.set_low();
        let res = spi.transfer_in_place(&mut buf).await;
        self.cs.set_high();
        res?;
        Ok(buf[1])
    }
    async fn write_reg(&mut self, spi: &mut Spi<'_, Async, Master>, reg: u8, val: u8) -> Result<(), spi::Error> {
        let buf = [reg & 0x7F, val];
        self.cs.set_low();
        let res = spi.write(&buf).await;
        self.cs.set_high();
        res?;
        Ok(())
    }
    pub async fn setup(&mut self, spi: &mut Spi<'_, Async, Master>) -> Result<(), spi::Error>{
        self.write_reg(spi, REG_ACCEL_CONFIG0, (ACCEL_FS_32G << 4) | ODR_1600HZ).await?;
        self.write_reg(spi, REG_GYRO_CONFIG0, (GYRO_FS_4000DPS << 4) | ODR_1600HZ).await?;
        self.write_reg(spi, REG_PWR_MGMT0, (MODE_LN << 2) | MODE_LN).await?;
        embassy_time::Timer::after_millis(1).await;
        Ok(())
    }
    pub async fn who_am_i(&mut self, spi: &mut Spi<'_, Async, Master>) -> Result<u8, spi::Error> {
        self.read_reg(spi, REG_WHO_AM_I).await
    }
    pub async fn read_sample(&mut self, spi: &mut Spi<'_, Async, Master>) -> Result<ImuSample, spi::Error>{
        let mut buf = [0u8; 13];
        buf[0] = REG_ACCEL_DATA | 0x80;
        self.cs.set_low();
        let res = spi.transfer_in_place(&mut buf).await;
        self.cs.set_high();
        res?;
        let accel_g = [
            i16::from_le_bytes([buf[1], buf[2]]) as f32 * ACCEL_SCALE,
            i16::from_le_bytes([buf[3], buf[4]]) as f32 * ACCEL_SCALE,
            i16::from_le_bytes([buf[5], buf[6]]) as f32 * ACCEL_SCALE,
        ];
        let gyro_dps = [
            i16::from_le_bytes([buf[7],buf[8]]) as f32 * GYRO_SCALE,
            i16::from_le_bytes([buf[9],buf[10]]) as f32 * GYRO_SCALE,
            i16::from_le_bytes([buf[11],buf[12]]) as f32 * GYRO_SCALE
        ];
        Ok(ImuSample { accel_g, gyro_dps })
    }

}
