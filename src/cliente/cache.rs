// Cada posição tem exatamente a memória de uma resposta em uso. O índice
// ignora o identificador de transação, mas a chave inclui a pergunta e o EDNS.
struct CacheItem {
    born: u64,
    life_ms: u64,
    ttl: [u16; 24],
    count: usize,
    key: Box<[u8]>,
    answer: Box<[u8]>,
    result: Result,
}

const SLOTS: usize = 512;
type Cache = [Option<Box<CacheItem>>; SLOTS];
static CACHE: std::sync::Mutex<Cache> = std::sync::Mutex::new([const { None }; SLOTS]);

fn slot_for(key: &[u8]) -> usize {
    let h = key.iter().fold(2166136261u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(16777619)
    });
    h as usize % SLOTS
}

fn flush_cache() {
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    for slot in cache.iter_mut() {
        if let Some(mut old) = slot.take() {
            old.key.fill(0);
            old.answer.fill(0);
            old.result.name.fill(0);
            old.result.ip.fill(0);
        }
    }
}

// O leitor de registros já validou os quatro bytes do TTL.
unsafe fn readttl(v: *mut u8) -> u32 {
    u32::from_be(v.cast::<u32>().read_unaligned())
}

unsafe fn cacheable(q: *mut u8, n: i32, f: *mut Question) -> i32 {
    if !(17..=320).contains(&n) || !matches!((*f).type_, 1 | 28) { return 0 }
    let bytes = std::slice::from_raw_parts(q, n as usize);
    let end = (*f).end as usize;
    if bytes[3] & 16 != 0 || end > bytes.len() { return 0 }
    let ext = &bytes[end..];
    (ext.is_empty() || (ext.len() == 11 && ext[5..] == [0; 6])) as i32
}

// O resolvedor fornece uma área de saída para uma mensagem DNS inteira.
unsafe fn cached_answer(q: *mut u8, n: i32, a: *mut u8, r: *mut Result, tick: u64) -> i32 {
    if !(17..=320).contains(&n) { return 0 }
    let query = std::slice::from_raw_parts(q, n as usize);
    let key = &query[2..];
    let cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(c) = &cache[slot_for(key)] else { return 0 };
    let Some(elapsed) = tick.checked_sub(c.born) else { return 0 };
    if elapsed >= c.life_ms || c.key.as_ref() != key { return 0 }
    let out = std::slice::from_raw_parts_mut(a, c.answer.len());
    out.copy_from_slice(&c.answer);
    out[..2].copy_from_slice(&query[..2]);
    for &at in &c.ttl[..c.count] {
        let pos = usize::from(at);
        let field = &mut out[pos..pos+4];
        let ttl = u32::from_be_bytes([field[0], field[1], field[2], field[3]]);
        field.copy_from_slice(&ttl.saturating_sub((elapsed/1000) as u32).to_be_bytes());
    }
    *r = c.result;
    (*r).cached = 1;
    (*r).ms = 0;
    out.len() as i32
}

unsafe fn cache_response(q: *mut u8, n: i32, f: *mut Question, a: *mut u8, m: i32, r: *mut Result, tick: u64) {
    if !(17..=320).contains(&n) || !(17..=1500).contains(&m)
        || (*r).block != 0 || (*r).code != 0 || (*r).ip[0] == 0 { return }
    let answer = std::slice::from_raw_parts(a, m as usize);
    let mut ttl = [0; 24];
    let Some(seconds) = brisa_core::cache_ttl(answer, (*f).end as usize, &mut ttl) else { return };
    let key = &std::slice::from_raw_parts(q, n as usize)[2..];
    let item = Box::new(CacheItem {
        born: tick, life_ms: seconds as u64 * 1000, ttl,
        count: u16::from_be_bytes([answer[6], answer[7]]) as usize,
        key: key.into(), answer: answer.into(), result: *r,
    });
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    cache[slot_for(key)] = Some(item);
}
