use pc_keyboard::{layouts, DecodedKey, HandleControl, Keyboard, ScancodeSet1};

pub fn inb(port: u16) -> u8 {
    let v: u8;
    unsafe {
        core::arch::asm!("in al, dx", out("al") v, in("dx") port, options(nomem, nostack, preserves_flags));
    }
    v
}

pub fn outb(port: u16, v: u8) {
    unsafe {
        core::arch::asm!("out dx, al", in("dx") port, in("al") v, options(nomem, nostack, preserves_flags));
    }
}

/// PS/2 (i8042) klavye. Laptop dahili klavyeleri genelde bunu emule eder.
pub struct Keyboard8042 {
    kb: Keyboard<layouts::Us104Key, ScancodeSet1>,
}

impl Keyboard8042 {
    pub fn new() -> Self {
        for _ in 0..1000 {
            if inb(0x64) & 1 == 0 {
                break;
            }
            inb(0x60);
        }
        Self {
            kb: Keyboard::new(ScancodeSet1::new(), layouts::Us104Key, HandleControl::Ignore),
        }
    }

    /// Bir karakter gelene kadar bekler (polling).
    pub fn read_char(&mut self) -> char {
        loop {
            let status = inb(0x64);
            if status & 1 == 0 {
                core::hint::spin_loop();
                continue;
            }
            let sc = inb(0x60);
            if status & 0x20 != 0 {
                continue; // fare verisi
            }
            if let Ok(Some(ev)) = self.kb.add_byte(sc) {
                if let Some(DecodedKey::Unicode(c)) = self.kb.process_keyevent(ev) {
                    return c;
                }
            }
        }
    }
}
