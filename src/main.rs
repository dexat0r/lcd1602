#![no_std]
#![no_main]

use embedded_hal::delay::DelayNs;
use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    let en = pins.d7.into_output().downgrade();
    let rs = pins.d6.into_output().downgrade();
    let d4 = pins.d5.into_output().downgrade();
    let d5 = pins.d4.into_output().downgrade();
    let d6 = pins.d3.into_output().downgrade();
    let d7 = pins.d2.into_output().downgrade();

    let mut delay = arduino_hal::Delay::new();

    let mut lcd = hd44780u::LCD4Bit::new(rs, en, d4, d5, d6, d7);
    lcd.init(&mut delay);
    lcd.clear(&mut delay);

    loop {
        lcd.set_cursor(0, 0, &mut delay);
        lcd.write_str("blue yellow pink", &mut delay);
        lcd.set_cursor(0, 1, &mut delay);
        lcd.write_str("whatever man", &mut delay);
        delay.delay_ms(2000);
    }
}

/// https://cdn.sparkfun.com/assets/9/5/f/7/b/HD44780.pdf
mod hd44780u {
    use core::convert::Infallible;

    use arduino_hal::Delay;
    use embedded_hal::{delay::DelayNs, digital::OutputPin};

    pub struct LCD4Bit<RS, EN, D4, D5, D6, D7>
    where
        RS: OutputPin<Error = Infallible>,
        EN: OutputPin<Error = Infallible>,
        D4: OutputPin<Error = Infallible>,
        D5: OutputPin<Error = Infallible>,
        D6: OutputPin<Error = Infallible>,
        D7: OutputPin<Error = Infallible>,
    {
        rs: RS,
        en: EN,
        d4: D4,
        d5: D5,
        d6: D6,
        d7: D7,
    }

    impl<RS, EN, D4, D5, D6, D7> LCD4Bit<RS, EN, D4, D5, D6, D7>
    where
        RS: OutputPin<Error = Infallible>,
        EN: OutputPin<Error = Infallible>,
        D4: OutputPin<Error = Infallible>,
        D5: OutputPin<Error = Infallible>,
        D6: OutputPin<Error = Infallible>,
        D7: OutputPin<Error = Infallible>,
    {
        pub fn new(rs: RS, en: EN, d4: D4, d5: D5, d6: D6, d7: D7) -> Self {
            Self {
                rs,
                en,
                d4,
                d5,
                d6,
                d7,
            }
        }

        /// See pages 45-46 about initialization
        pub fn init(&mut self, delay: &mut Delay) {
            delay.delay_ms(50);

            self.write_nibble(0b0011, delay);
            delay.delay_ms(5);

            self.write_nibble(0b0011, delay);
            delay.delay_ms(150);

            self.write_nibble(0b0011, delay);
            self.write_nibble(0b0010, delay); // sets 4bit mode

            // see page 29 table 8
            self.command(0b0010_1000, delay); // set 2 line mode (font only available 5x10 dots)

            self.command(0b0000_1100, delay); // display on; cursor off; blink off
            self.command(0b0000_0110, delay); // input mode: incremetns after each char displayed
        }

        pub fn clear(&mut self, delay: &mut Delay) {
            self.command(0b0000_0001, delay);
            delay.delay_ms(2);
        }

        pub fn home(&mut self, delay: &mut Delay) {
            self.command(0b0000_0010, delay);
            delay.delay_ms(2);
        }

        // cursor is a position in ddram (display data RAM). see page 21, figure 8.
        pub fn set_cursor(&mut self, col: u8, row: u8, delay: &mut Delay) {
            // set ddram address instruction is 1AAA_AAAA, where AAA_AAAA is address
            let set_command = 0x80; // 1000_0000
            let first_line_start_address = 0x00; // first line shift
            let second_line_start_address = 0x40; // second line shift

            let base_address = match row {
                1 => second_line_start_address,
                _ => first_line_start_address,
            };

            let addr = base_address + col;
            self.command(set_command | addr, delay);
        }

        pub fn write_str(&mut self, s: &str, delay: &mut Delay) {
            for b in s.bytes() {
                self.write_char(b, delay);
            }
        }

        fn command(&mut self, cmd: u8, delay: &mut Delay) {
            // rs 0 -> instructions register
            let _ = self.rs.set_low();
            self.write_byte(cmd, delay);
        }

        fn write_char(&mut self, char: u8, delay: &mut Delay) {
            // rs 1 -> data register
            let _ = self.rs.set_high();
            self.write_byte(char, delay);
        }

        // in 4-bit mode you should firstly send lead 4 bits and then follows 4 bits
        fn write_byte(&mut self, byte: u8, delay: &mut Delay) {
            // 0x0F = 0000_1111
            let high = (byte >> 4) & 0x0F;
            let low = byte & 0x0F;

            self.write_nibble(high, delay);
            self.write_nibble(low, delay);
        }

        fn write_nibble(&mut self, nibble: u8, delay: &mut Delay) {
            // xxx0
            if (nibble & 0b0001) != 0 {
                let _ = self.d4.set_high();
            } else {
                let _ = self.d4.set_low();
            }

            // xx0x
            if (nibble & 0b0010) != 0 {
                let _ = self.d5.set_high();
            } else {
                let _ = self.d5.set_low();
            }

            // x0xx
            if (nibble & 0b0100) != 0 {
                let _ = self.d6.set_high();
            } else {
                let _ = self.d6.set_low();
            }

            // 0xxx
            if (nibble & 0b1000) != 0 {
                let _ = self.d7.set_high();
            } else {
                let _ = self.d7.set_low();
            }

            self.strobe_en(delay);
        }

        // each write you should set EN pin high and then low (it tells chip to prepare for
        // next bits)
        // see page 22, figure 9
        fn strobe_en(&mut self, delay: &mut Delay) {
            let _ = self.en.set_low();
            delay.delay_us(1);
            let _ = self.en.set_high();
            delay.delay_us(1);
            let _ = self.en.set_low();
            delay.delay_us(100);
        }
    }
}
