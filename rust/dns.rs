//! Análise do formato DNS. Os índices vêm de pacotes de até 65.535 bytes.
//! O módulo inteiro é independente de plataforma e não faz alocações.
use core::mem::MaybeUninit;

#[inline(always)]
fn word(p: &[u8], i: usize) -> Option<usize> {
    Some(usize::from(u16::from_be_bytes([*p.get(i)?, *p.get(i + 1)?])))
}

#[inline(always)]
fn dword(p: &[u8], i: usize) -> Option<u32> {
    Some(((word(p, i)? as u32) << 16) | word(p, i + 2)? as u32)
}

pub struct Fields {
    pub end: i32,
    pub kind: i32,
    pub limit: i32,
}

// Uma pergunta IN sem compressão, seguida por no máximo um registro OPT.
#[inline(always)]
pub fn question(q: &[u8], name: &mut [MaybeUninit<u8>]) -> Option<Fields> {
    if !(17..=4096).contains(&q.len())
        || *q.get(2)? & 0xfa != 0 || *q.get(3)? & 0x4f != 0
        || word(q, 4)? != 1 || dword(q, 6)? != 0 || word(q, 10)? > 1
    {
        return None;
    }
    let (mut i, mut w) = (12, 0);
    loop {
        let size = usize::from(*q.get(i)?);
        i += 1;
        if size == 0 {
            break;
        }
        if size > 63 || i + size > 266 {
            return None;
        }
        if w != 0 {
            name.get_mut(w)?.write(b'.');
            w += 1;
        }
        for &c in q.get(i..i + size)? {
            if !c.is_ascii_alphanumeric() && c != b'_' && c != b'-' {
                return None;
            }
            name.get_mut(w)?.write(c.to_ascii_lowercase());
            w += 1;
        }
        i += size;
    }
    let kind = word(q, i)? as i32;
    if word(q, i + 2)? != 1 {
        return None;
    }
    let end = i + 4;
    let mut limit = 512;
    if word(q, 10)? == 1 {
        if *q.get(end)? != 0 || word(q, end + 1)? != 41
            || end + 11 + word(q, end + 9)? != q.len()
        {
            return None;
        }
        limit = word(q, end + 3)?.clamp(512, 4096) as i32;
    } else if end != q.len() {
        return None;
    }
    name.get_mut(w)?.write(0);
    Some(Fields { end: end as i32, kind, limit })
}

// Retorna a posição após o nome codificado. Não segue ponteiros de compressão.
#[inline(always)]
pub fn skip_name(p: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    while i - start < 255 {
        let size = usize::from(*p.get(i)?);
        i += 1;
        if size == 0 {
            return Some(i);
        }
        if size >= 192 {
            let dest = ((size & 63) << 8) | usize::from(*p.get(i)?);
            if dest >= 12 && dest < start && i - start < 255 {
                return Some(i + 1);
            }
            return None;
        }
        if size > 63 {
            return None;
        }
        i += size;
    }
    None
}

#[inline(always)]
fn record(p: &[u8], start: usize) -> Option<(usize, usize)> {
    let fields = skip_name(p, start)?;
    let next = fields + 10 + word(p, fields + 8)?;
    (next <= p.len()).then_some((fields, next))
}

// q contém somente o cabeçalho e a pergunta validados, sem o OPT.
#[inline(always)]
pub fn answer(q: &[u8], kind: i32, a: &[u8]) -> Option<()> {
    let end = q.len();
    if end < 17 || a.len() < end || word(q, 0)? != word(a, 0)?
        || *a.get(2)? & 0xf8 != 128 || word(a, 4)? != 1
        || word(a, end - 4)? as i32 != kind || word(a, end - 2)? != 1
    {
        return None;
    }
    for i in 12..end - 4 {
        if !q.get(i)?.eq_ignore_ascii_case(a.get(i)?) {
            return None;
        }
    }
    // O chamador repete a consulta por TCP quando TC está definido.
    if *a.get(2)? & 2 != 0 {
        return Some(());
    }
    let count = word(a, 6)? + word(a, 8)? + word(a, 10)?;
    let mut pos = end;
    for _ in 0..count {
        pos = record(a, pos)?.1;
    }
    (pos == a.len()).then_some(())
}

// O cache só aceita respostas positivas simples, com no máximo 24 TTLs.
// A decisão de armazenar também depende do perfil e do bloqueio, tratados em C.
#[inline(always)]
pub fn cache_ttl(a: &[u8], end: usize, offsets: &mut [u16]) -> Option<i32> {
    let count = word(a, 6)?;
    if end < 17 || end > a.len() || a.len() > 1500 || *a.get(2)? & 2 != 0
        || word(a, 8)? != 0 || word(a, 10)? > 1 || !(1..=24).contains(&count)
    {
        return None;
    }
    let mut seconds = 120;
    let mut pos = end;
    for index in 0..count {
        let (at, next) = record(a, pos)?;
        let kind = word(a, at)?;
        let len = next - at - 10;
        if word(a, at + 2)? != 1 || !matches!((kind, len), (1, 4) | (28, 16) | (5, 1..=255)) {
            return None;
        }
        let ttl = dword(a, at + 4)?;
        if ttl == 0 || ttl > 0x7fff_ffff {
            return None;
        }
        seconds = seconds.min(ttl);
        *offsets.get_mut(index)? = (at + 4) as u16;
        pos = next;
    }
    if word(a, 10)? == 1 {
        if *a.get(pos)? != 0 || word(a, pos + 1)? != 41
            || dword(a, pos + 5)? != 0 || word(a, pos + 9)? != 0
        {
            return None;
        }
        pos += 11;
    }
    (pos == a.len()).then_some(seconds as i32)
}
