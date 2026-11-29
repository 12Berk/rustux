use std::{env, path::PathBuf};

fn main() {
    let kernel = PathBuf::from(env::args().nth(1).expect("kullanim: builder <kernel-elf>"));
    let out = kernel.parent().unwrap().join("kernel-uefi.img");
    bootloader::UefiBoot::new(&kernel)
        .create_disk_image(&out)
        .expect("UEFI imaji olusturulamadi");
    println!("{}", out.display());
}
