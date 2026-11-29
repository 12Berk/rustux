use crate::console::{self, Color};
use crate::fs::Fs;
use crate::keyboard::{outb, Keyboard8042};
use alloc::{format, string::String, vec::Vec};

const BANNER: [&str; 5] = [
    r" ____            _",
    r"|  _ \ _   _ ___| |_ _   ___  __",
    r"| |_) | | | / __| __| | | \ \/ /",
    r"|  _ <| |_| \__ \ |_| |_| |>  <",
    r"|_| \_\\__,_|___/\__|\__,_/_/\_\",
];
const RAINBOW: [Color; 5] = [console::RED, console::ORANGE, console::YELLOW, console::GREEN, console::CYAN];

pub fn run() -> ! {
    let mut kb = Keyboard8042::new();
    let mut fs = Fs::new();
    fs.write(
        "readme.txt",
        String::from("Rustux'a hosgeldin!\n'help' yaz, 'edit notlar.txt' ile dosya duzenle.\n"),
    );
    banner();
    loop {
        prompt();
        let line = read_line(&mut kb);
        exec(&line, &mut fs, &mut kb);
    }
}

fn banner() {
    println!();
    for (i, l) in BANNER.iter().enumerate() {
        cprintln!(RAINBOW[i], "{}", l);
    }
    cprintln!(console::PURPLE, "  Rust kernel | x86_64 UEFI | 'help' yaz");
    println!();
}

fn prompt() {
    cprint!(console::GREEN, "rustux");
    cprint!(console::WHITE, "@");
    cprint!(console::CYAN, "i5-hx");
    cprint!(console::YELLOW, " > ");
}

fn read_line(kb: &mut Keyboard8042) -> String {
    let mut s = String::new();
    loop {
        match kb.read_char() {
            '\n' | '\r' => {
                println!();
                return s;
            }
            '\x08' | '\x7f' => {
                if s.pop().is_some() {
                    print!("\x08");
                }
            }
            c if (c as u32) >= 32 && (c as u32) < 127 => {
                s.push(c);
                print!("{}", c);
            }
            _ => {}
        }
    }
}

fn split_word(s: &str) -> (&str, &str) {
    let s = s.trim();
    match s.find(' ') {
        Some(i) => (&s[..i], s[i + 1..].trim_start()),
        None => (s, ""),
    }
}

fn err(msg: &str) {
    cprintln!(console::RED, "hata: {}", msg);
}
fn ok(msg: &str) {
    cprintln!(console::GREEN, "{}", msg);
}
fn usage(u: &str) {
    cprintln!(console::YELLOW, "kullanim: {}", u);
}

fn exec(line: &str, fs: &mut Fs, kb: &mut Keyboard8042) {
    let (cmd, rest) = split_word(line);
    let (a, b) = split_word(rest);
    match cmd {
        "" => {}
        "help" | "yardim" => help(),
        "clear" | "cls" => console::clear(),
        "ls" | "dir" => ls(fs),
        "touch" | "new" => {
            if a.is_empty() {
                usage("touch <dosya>")
            } else {
                match fs.create(a) {
                    Ok(()) => ok("dosya olusturuldu"),
                    Err(e) => err(e),
                }
            }
        }
        "cat" | "type" => {
            if a.is_empty() {
                usage("cat <dosya>")
            } else {
                match fs.read(a) {
                    Some(c) => {
                        print!("{}", c);
                        if !c.is_empty() && !c.ends_with('\n') {
                            println!();
                        }
                    }
                    None => err("dosya bulunamadi"),
                }
            }
        }
        "write" => {
            if a.is_empty() {
                usage("write <dosya> <metin>")
            } else {
                fs.write(a, format!("{}\n", b));
                ok("yazildi");
            }
        }
        "append" => {
            if a.is_empty() {
                usage("append <dosya> <metin>")
            } else {
                match fs.append(a, &format!("{}\n", b)) {
                    Ok(()) => ok("eklendi"),
                    Err(e) => err(e),
                }
            }
        }
        "edit" | "nano" => {
            if a.is_empty() {
                usage("edit <dosya>")
            } else {
                edit(fs, kb, a)
            }
        }
        "rm" | "del" => {
            if a.is_empty() {
                usage("rm <dosya>")
            } else {
                match fs.remove(a) {
                    Ok(()) => ok("silindi"),
                    Err(e) => err(e),
                }
            }
        }
        "mv" | "ren" => {
            if a.is_empty() || b.is_empty() {
                usage("mv <eski> <yeni>")
            } else {
                match fs.rename(a, b) {
                    Ok(()) => ok("yeniden adlandirildi"),
                    Err(e) => err(e),
                }
            }
        }
        "cp" | "copy" => {
            if a.is_empty() || b.is_empty() {
                usage("cp <kaynak> <hedef>")
            } else {
                match fs.copy(a, b) {
                    Ok(()) => ok("kopyalandi"),
                    Err(e) => err(e),
                }
            }
        }
        "echo" => println!("{}", rest),
        "color" | "renk" => set_color(a),
        "mem" => mem(),
        "info" | "ver" => info(),
        "reboot" => {
            outb(0x64, 0xFE);
            loop {
                core::hint::spin_loop();
            }
        }
        "halt" | "shutdown" => {
            cprintln!(console::ORANGE, "Sistem durduruldu. Guc tusuyla kapatabilirsin.");
            loop {
                unsafe { core::arch::asm!("hlt") };
            }
        }
        _ => err(&format!("bilinmeyen komut: {} ('help' yaz)", cmd)),
    }
}

fn help() {
    let rows: [(&str, &str, Color); 15] = [
        ("ls", "dosyalari listele", console::CYAN),
        ("touch <d>", "bos dosya olustur", console::GREEN),
        ("cat <d>", "dosyayi goster", console::CYAN),
        ("write <d> <metin>", "dosyanin uzerine yaz", console::GREEN),
        ("append <d> <metin>", "dosyaya satir ekle", console::GREEN),
        ("edit <d>", "satir editoru ac", console::YELLOW),
        ("rm <d>", "dosya sil", console::RED),
        ("mv <a> <b>", "yeniden adlandir", console::ORANGE),
        ("cp <a> <b>", "kopyala", console::ORANGE),
        ("echo <metin>", "ekrana yaz", console::WHITE),
        ("color <renk>", "yazi rengini degistir", console::MAGENTA),
        ("mem / info", "bellek ve sistem bilgisi", console::PURPLE),
        ("clear", "ekrani temizle", console::WHITE),
        ("reboot", "yeniden baslat", console::RED),
        ("halt", "sistemi durdur", console::RED),
    ];
    for (c, d, col) in rows.iter() {
        cprint!(*col, "  {:<20}", c);
        println!("{}", d);
    }
}

fn ls(fs: &Fs) {
    let mut n = 0;
    for (name, content) in fs.iter() {
        cprint!(console::CYAN, "  {:<24}", name);
        cprintln!(console::GRAY, "{:>6} bayt", content.len());
        n += 1;
    }
    if n == 0 {
        cprintln!(console::GRAY, "  (bos)");
    }
}

fn set_color(name: &str) {
    let c = match name {
        "white" | "beyaz" => console::WHITE,
        "red" | "kirmizi" => console::RED,
        "green" | "yesil" => console::GREEN,
        "yellow" | "sari" => console::YELLOW,
        "blue" | "mavi" => console::BLUE,
        "magenta" | "pembe" => console::MAGENTA,
        "cyan" | "turkuaz" => console::CYAN,
        "orange" | "turuncu" => console::ORANGE,
        "purple" | "mor" => console::PURPLE,
        _ => {
            usage("color <beyaz|kirmizi|yesil|sari|mavi|pembe|turkuaz|turuncu|mor>");
            return;
        }
    };
    console::set_default_fg(c);
    ok("renk degisti");
}

fn mem() {
    let h = crate::ALLOCATOR.lock();
    let (used, total) = (h.used(), h.size());
    drop(h);
    cprintln!(
        console::PURPLE,
        "heap: {} KiB kullanilan / {} MiB toplam",
        used / 1024,
        total / (1024 * 1024)
    );
}

fn cpu_brand() -> String {
    let mut b = [0u8; 48];
    for i in 0..3u32 {
        let r = unsafe { core::arch::x86_64::__cpuid(0x8000_0002 + i) };
        let o = i as usize * 16;
        b[o..o + 4].copy_from_slice(&r.eax.to_le_bytes());
        b[o + 4..o + 8].copy_from_slice(&r.ebx.to_le_bytes());
        b[o + 8..o + 12].copy_from_slice(&r.ecx.to_le_bytes());
        b[o + 12..o + 16].copy_from_slice(&r.edx.to_le_bytes());
    }
    String::from(
        core::str::from_utf8(&b)
            .unwrap_or("?")
            .trim_matches(|c| c == '\0' || c == ' '),
    )
}

fn info() {
    cprint!(console::CYAN, "OS   : ");
    println!("Rustux 0.1 (Rust, x86_64, UEFI)");
    cprint!(console::GREEN, "CPU  : ");
    println!("{}", cpu_brand());
    cprint!(console::YELLOW, "Dosya: ");
    println!("RAM tabanli (reboot'ta silinir)");
}

// ---------- satir editoru ----------
fn edit_help() {
    cprintln!(console::YELLOW, "Normal satir yazarsan sona eklenir. Komutlar:");
    println!("  :l          satirlari listele");
    println!("  :d N        N. satiri sil");
    println!("  :r N metin  N. satiri degistir");
    println!("  :i N metin  N. satirdan once ekle");
    println!("  :w          kaydet ve cik");
    println!("  :q          kaydetmeden cik");
}

fn edit_list(lines: &[String]) {
    if lines.is_empty() {
        cprintln!(console::GRAY, "  (bos dosya)");
    }
    for (i, l) in lines.iter().enumerate() {
        cprint!(console::GRAY, "{:>3} ", i + 1);
        println!("{}", l);
    }
}

fn edit(fs: &mut Fs, kb: &mut Keyboard8042, name: &str) {
    let mut lines: Vec<String> = fs
        .read(name)
        .map(|s| s.lines().map(String::from).collect())
        .unwrap_or_default();
    cprintln!(console::MAGENTA, "--- editor: {} (:h yardim) ---", name);
    edit_list(&lines);
    loop {
        cprint!(console::MAGENTA, "edit> ");
        let l = read_line(kb);
        let Some(cmd) = l.strip_prefix(':') else {
            lines.push(l);
            continue;
        };
        let (c, rest) = split_word(cmd);
        let (n_str, text) = split_word(rest);
        let n = n_str.parse::<usize>().unwrap_or(0);
        match c {
            "w" => {
                let mut out = lines.join("\n");
                if !out.is_empty() {
                    out.push('\n');
                }
                fs.write(name, out);
                ok("kaydedildi");
                return;
            }
            "q" => {
                cprintln!(console::ORANGE, "kaydedilmedi");
                return;
            }
            "l" => edit_list(&lines),
            "h" => edit_help(),
            "d" => {
                if n >= 1 && n <= lines.len() {
                    lines.remove(n - 1);
                } else {
                    err("gecersiz satir no");
                }
            }
            "r" => {
                if n >= 1 && n <= lines.len() {
                    lines[n - 1] = String::from(text);
                } else {
                    err("gecersiz satir no");
                }
            }
            "i" => {
                if n >= 1 && n <= lines.len() + 1 {
                    lines.insert(n - 1, String::from(text));
                } else {
                    err("gecersiz satir no");
                }
            }
            _ => err("bilinmeyen editor komutu (:h)"),
        }
    }
}
