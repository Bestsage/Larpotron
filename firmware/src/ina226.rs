use embassy_stm32::i2c::{self, I2c, Master};
use embassy_stm32::mode::Blocking;

pub const ADDR: u8= 0x40;
const REG_SHUNT: u8 = 0x01;
const REG_BUS: u8 = 0x02;
const REG_MFG_ID: u8 = 0xFE;
pub const EXPECTED_MFG_ID: u16 = 0x5449;
pub struct Ina226 {
    addr: u8
}
impl Ina226 {
    pub fn new(addr: u8) -> Self{
        Self{addr}
    }
    fn read_reg(&self, i2c: &mut I2c<'_, Blocking, Master>, reg: u8)
        -> Result<[u8; 2], i2c::Error> {
        let mut buf = [0u8; 2];
        i2c.blocking_write_read(self.addr, &[reg], &mut buf)?;
        Ok(buf)
    }
    pub fn manufacturer_id(&self, i2c: &mut I2c<'_, Blocking, Master>) -> Result<u16, i2c::Error> {
        let buf = self.read_reg(i2c, REG_MFG_ID)?;
        Ok(u16::from_be_bytes(buf))
    }
    pub fn bus_voltage_v(&self, i2c: &mut I2c<'_, Blocking, Master>) -> Result<f32, i2c::Error>{
        let raw = u16::from_be_bytes(self.read_reg(i2c, REG_BUS)?);
        Ok(raw as f32 * 0.00125)    }
    pub fn current_a(&self, i2c: &mut I2c<'_, Blocking, Master>) -> Result<f32, i2c::Error>{
        let raw = i16::from_be_bytes(self.read_reg(i2c, REG_SHUNT)?);
        Ok(raw as f32 * 0.00025)
    }


}