//! Produz recursos Win32 diretamente em Rust para o linker MSVC.
//! Os identificadores numéricos preservam o manifesto, os ícones e o instalador.
#[path = "tools/pack.rs"]
mod pack;
#[path = "tools/icons.rs"]
mod icons;
use std::{env, fs, path::PathBuf};

struct Resources(Vec<u8>);

impl Resources {
    fn new() -> Self {
        let mut data = Self(Vec::new());
        data.add(0, 0, &[]);
        data.add(24, 1, include_bytes!("src/manifest.xml"));
        data
    }
    // https://learn.microsoft.com/windows/win32/menurc/resourceheader
    fn add(&mut self, kind: u16, id: u16, data: &[u8]) {
        let size = u32::try_from(data.len()).unwrap();
        let flags = if kind == 0 { 0 } else { 0x30 };
        let tag = |n: u16| ((n as u32) << 16) | 0xffff;
        for word in [size, 32, tag(kind), tag(id), 0, flags, 0, 0] {
            self.0.extend(word.to_le_bytes());
        }
        self.0.extend(data);
        while self.0.len() % 4 != 0 { self.0.push(0); }
    }
    fn link(&self, binary: &str) {
        let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(format!("{binary}.res"));
        fs::write(&path, &self.0).unwrap();
        for flag in ["/MANIFEST:NO", "/STACK:3145728,65536", "/DYNAMICBASE", "/NXCOMPAT", "/HIGHENTROPYVA"] {
            println!("cargo:rustc-link-arg-bin={binary}={flag}");
        }
        println!("cargo:rustc-link-arg-bin={binary}={}", path.display());
    }
}

fn main() {
    for input in ["build.rs","tools/pack.rs","tools/icons.rs","rust/codec.rs","src/manifest.xml",
                  "src/dia.bin","src/noite.bin","src/glyphs.bin"] {
        println!("cargo:rerun-if-changed={input}");
    }
    println!("cargo:rerun-if-env-changed=BRISA_CLIENTE");
    if env::var("TARGET").unwrap() != "x86_64-pc-windows-msvc" { return; }
    let mut app = Resources::new();
    icons::insert(&mut app, 7);
    for (i, name) in ["dia", "noite", "glyphs"].iter().enumerate() {
        let raw = fs::read(format!("src/{name}.bin")).unwrap();
        assert_eq!(raw.len(), if i == 2 {31*4096} else {1624*432*3});
        app.add(10, 201+i as u16, &pack::verified(&raw));
    }
    app.link("BrisaDNS");
    if env::var_os("CARGO_FEATURE_INSTALADOR").is_some() {
        let file = PathBuf::from(env::var_os("BRISA_CLIENTE").expect("Defina BRISA_CLIENTE para o executável compilado"));
        println!("cargo:rerun-if-changed={}",file.display());
        let bytes = fs::read(file).expect("Ler o cliente");
        assert!(bytes.starts_with(b"MZ") && bytes.len()>=64000);
        let mut setup = Resources::new();
        icons::insert(&mut setup, 1);
        setup.add(10,101,&bytes);
        setup.link("InstalarBrisaDNS");
    }
}
