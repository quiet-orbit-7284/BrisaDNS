// Conversão dos literais e campos de tamanho fixo em tempo de compilação.
// O último elemento é reservado para o terminador NUL da API.
const fn utf8<const N: usize>(text: &str) -> [i8; N] {
    let bytes = text.as_bytes();
    assert!(bytes.len() < N);
    let mut buf = [0; N];
    let mut i = 0;
    while i < bytes.len() {
        buf[i] = bytes[i] as i8;
        i += 1;
    }
    buf
}

const fn utf16<const N: usize>(text: &str) -> [u16; N] {
    let input = text.as_bytes();
    let mut out = [0; N];
    let (mut at, mut pos) = (0, 0);
    while at < input.len() {
        let lead = input[at];
        at += 1;
        let (mut code, mut extra) = match lead {
            0..=127 => (lead as u32, 0),
            192..=223 => ((lead & 31) as u32, 1),
            224..=239 => ((lead & 15) as u32, 2),
            _ => ((lead & 7) as u32, 3),
        };
        while extra > 0 {
            code = (code << 6) | ((input[at] & 63) as u32);
            at += 1;
            extra -= 1;
        }
        if code >= 0x10000 {
            code -= 0x10000;
            out[pos] = 0xd800 | (code >> 10) as u16;
            pos += 1;
            code = 0xdc00 | (code & 1023);
        }
        out[pos] = code as u16;
        pos += 1;
    }
    assert!(pos < N);
    out
}

// Estes endereços têm duração estática. Os literais são somente para leitura,
// inclusive ao chamar uma função antiga cuja assinatura omite const.
macro_rules! w {
    ($s:literal) => {{
        static TEXT: [u16; $s.len()+1] = utf16($s);
        TEXT.as_ptr() as *mut u16
    }};
}
macro_rules! cstr {
    ($s:literal) => {{
        concat!($s, "\0").as_ptr() as *mut i8
    }};
}
