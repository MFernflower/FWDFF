use framework_lib::chromium_ec::{CrosEc, CrosEcDriver};
use framework_lib::chromium_ec::commands::RgbS;
use framework_lib::chromium_ec::EcError;
use rand::Rng;
use std::thread;
use std::time::{Duration, Instant};

// Compile-time configuration variables
const FAN_SPEED_PERCENT: u32 = 42; // Set fan fixed speed percentage (0-100)
const SET_FIXED_FAN_SPEED: bool = false; // Set to true to enable fixed fan speed, false to disable
const ENABLE_LED_WRITE: bool = true; // Set to true to enable LED write, false to disable
const ENABLE_RGB_SCRAMBLE: bool = false; // Set to true to scramble the RGB payload 
const RGB_SCRAMBLE_SEC: u64 = 10; // Scramble the RGB payload after this many seconds
const RGBPAYLOAD: [RgbS; 8] = [   // Yellow-green monochromatic color scheme
    RgbS { r: 0xDD, g: 0xF2, b: 0x00 },
    RgbS { r: 0xDD, g: 0xF2, b: 0x00 },
    RgbS { r: 0xDD, g: 0xF2, b: 0x00 },
    RgbS { r: 0xDD, g: 0xF2, b: 0x00 },
    RgbS { r: 0xDD, g: 0xF2, b: 0x00 },
    RgbS { r: 0xDD, g: 0xF2, b: 0x00 },
    RgbS { r: 0xDD, g: 0xF2, b: 0x00 },
    RgbS { r: 0xDD, g: 0xF2, b: 0x00 },
];
// END

fn scramble_rgb_payload(payload: &mut [RgbS; 8]) {
    let mut rng = rand::thread_rng();

    for i in (1..payload.len()).rev() {
        let j = rng.gen_range(0..=i);
        payload.swap(i, j);
    }
}

fn main() -> Result<(), EcError> {
    let ec = CrosEc::new();

    if SET_FIXED_FAN_SPEED {
        ec.send_command(0x0024u16, 0, &FAN_SPEED_PERCENT.to_le_bytes())?; // override fan curve to a fixed percentage (0-100)
    }

    if ENABLE_LED_WRITE {
        let mut payload = RGBPAYLOAD;
        ec.rgbkbd_set_color(0, payload.to_vec())?;

        if ENABLE_RGB_SCRAMBLE {

            let scramble_interval = Duration::from_secs(RGB_SCRAMBLE_SEC);
            let mut next_scramble = Instant::now() + scramble_interval;

            loop {
                let now = Instant::now();

                if now >= next_scramble {
                    scramble_rgb_payload(&mut payload);
                    ec.rgbkbd_set_color(0, payload.to_vec())?;
                    next_scramble += scramble_interval;
                }

                thread::sleep(Duration::from_secs(1));
            }
        }
    }

    Ok(())
}
