//! Compactador executado somente durante a compilação.
#[path = "../rust/codec.rs"]
mod codec;

use std::{env, fs};

fn literals(out: &mut Vec<u8>, src: &[u8]) {
    if !src.is_empty() {
        assert!(src.len() <= 128);
        out.push((src.len() - 1) as u8);
        out.extend_from_slice(src);
    }
}

fn pack(src: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut table = vec![usize::MAX; 1 << 18];
    let (mut pos, mut start) = (0, 0);
    while pos < src.len() {
        let (mut len, mut distance) = (0, 0);
        if pos + 2 < src.len() {
            let key = u32::from_le_bytes([src[pos], src[pos + 1], src[pos + 2], 0]);
            let slot = (key.wrapping_mul(0x9e37_79b1) >> 14) as usize;
            let prev = core::mem::replace(&mut table[slot], pos);
            if prev < pos && pos - prev <= 65535 {
                distance = pos - prev;
                while len < 130 && pos + len < src.len() && src[pos + len] == src[prev + len] {
                    len += 1;
                }
            }
        }
        if len >= 4 {
            literals(&mut out, &src[start..pos]);
            out.push((128 + len - 3) as u8);
            out.extend_from_slice(&(distance as u16).to_le_bytes());
            pos += len;
            start = pos;
        } else {
            pos += 1;
            if pos - start == 128 {
                literals(&mut out, &src[start..pos]);
                start = pos;
            }
        }
    }
    literals(&mut out, &src[start..]);
    out
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let src = fs::read(&args[1]).expect("recurso de entrada");
    let packed = pack(&src);
    assert!(packed.len() < src.len(), "recurso sem redução de tamanho");
    let mut decoded = vec![0; src.len()];
    assert!(codec::unpack(&packed, &mut decoded).is_some() && decoded == src,
            "o recurso não foi recuperado sem perda");
    println!("{}: {} → {} bytes", args[1], src.len(), packed.len());
    fs::write(&args[2], packed).expect("recurso compactado");
}
