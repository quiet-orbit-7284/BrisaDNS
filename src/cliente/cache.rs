#[repr(C)]
#[derive(Copy, Clone)]
struct CacheItem {
    born: u64,
    seconds: i32,
    n: i32,
    m: i32,
    count: i32,
    ttl: [u16; 24],
    query: [u8; 320],
    data: [u8; 1500],
    result: Result,
}
const _: () = assert!(core::mem::size_of::<CacheItem>() == 2264);

static mut g_entries: [CacheItem; 512] = unsafe { core::mem::zeroed::<[CacheItem; 512]>() };

static mut g_occupied: [u8; 512] = unsafe { core::mem::zeroed::<[u8; 512]>() };

static mut g_cachelock: *mut u8 = core::ptr::null_mut();

unsafe fn flush_cache() {
    AcquireSRWLockExclusive(((&raw mut g_cachelock) as *mut u8));
    {
        let mut i: i32 = 0i32;
        while (i < 512i32) {
            {
                if !((g_occupied[i as usize] != 0)) {
                    i += 1;
                    continue;
                }
                zero(((&raw mut g_entries[i as usize]) as *mut u8), 2264i32);
                g_occupied[i as usize] = 0u8;
            }
            i += 1;
        }
    }
    ReleaseSRWLockExclusive(((&raw mut g_cachelock) as *mut u8));
}

unsafe fn slot_for(mut q: *mut u8, mut n: i32) -> *mut CacheItem {
    let mut h: u32 = 2166136261u32;
    {
        let mut i: i32 = 2i32;
        while (i < n) {
            h = ((h ^ ((*(q).wrapping_offset(i as isize)) as u32)) * 16777619u32);
            i += 1;
        }
    }
    return ((&raw mut g_entries as *mut CacheItem)).wrapping_offset(((h % 512u32) as isize));
}

unsafe fn readttl(mut v: *mut u8) -> u32 {
    return (((word(v) as u32) << 16i32) | (word((v).wrapping_offset((2isize))) as u32));
}

unsafe fn cacheable(mut q: *mut u8, mut n: i32, mut f: *mut Question) -> i32 {
    return (((((n <= 320i32) && (((*f).type_ == 1i32) || ((*f).type_ == 28i32))) && !(((((*(q).wrapping_offset(3isize)) as i32) & 16i32) != 0))) && ((n == (*f).end) || (((n == ((*f).end + 11i32)) && !((readttl(((q).wrapping_offset(((*f).end as isize))).wrapping_offset((5isize))) != 0))) && !((word(((q).wrapping_offset(((*f).end as isize))).wrapping_offset((9isize))) != 0))))) as i32);
}

unsafe fn cached_answer(mut q: *mut u8, mut n: i32, mut a: *mut u8, mut r: *mut Result, mut tick: u64) -> i32 {
    let mut c: *mut CacheItem = slot_for(q, n);
    let mut m: i32 = 0i32;
    AcquireSRWLockExclusive(((&raw mut g_cachelock) as *mut u8));
    if (((((g_occupied[((c).offset_from((&raw mut g_entries as *mut CacheItem)) as i64) as usize] as i32) != 0) && ((*c).n == n)) && (tick >= (*c).born)) && ((tick - (*c).born) < (((*c).seconds as u64) * 1000u64))) {
        let mut j: i32 = 2i32;
        while ((j < n) && (((*c).query[j as usize] as i32) == ((*(q).wrapping_offset(j as isize)) as i32))) {
            j += 1;
        }
        if (j == n) {
            m = (*c).m;
            bytes(a, (&raw mut (*c).data as *mut u8), m);
            put(a, word(q));
            let mut age: u32 = (((tick - (*c).born) / 1000u64) as u32);
            {
                let mut i: i32 = 0i32;
                while (i < (*c).count) {
                    {
                        let mut ttl: *mut u8 = (a).wrapping_offset((((*c).ttl[i as usize] as i32) as isize));
                        let mut left: u32 = (readttl(ttl) - age);
                        put(ttl, ((left >> 16i32) as i32));
                        put((ttl).wrapping_offset((2isize)), (left as i32));
                    }
                    i += 1;
                }
            }
            (*r) = (*c).result;
            (*r).cached = 1i32;
            (*r).ms = 0i32;
        }
    }
    ReleaseSRWLockExclusive(((&raw mut g_cachelock) as *mut u8));
    return m;
}

unsafe fn cache_response(mut q: *mut u8, mut n: i32, mut f: *mut Question, mut a: *mut u8, mut m: i32, mut r: *mut Result, mut tick: u64) {
    if ((((n > 320i32) || ((*r).block != 0)) || ((*r).code != 0)) || !(((*(&raw mut (*r).ip as *mut i8)) != 0))) {
        return ;
    }
    let mut offsets: [u16; 24] = unsafe { core::mem::zeroed::<[u16; 24]>() };
    let mut seconds: i32 = brisa_core::brisa_cache_ttl(a, m, (*f).end, (&raw mut offsets as *mut u16));
    if !((seconds != 0)) {
        return ;
    }
    let mut rrs: i32 = word((a).wrapping_offset((6isize)));
    let mut c: *mut CacheItem = slot_for(q, n);
    AcquireSRWLockExclusive(((&raw mut g_cachelock) as *mut u8));
    g_occupied[((c).offset_from((&raw mut g_entries as *mut CacheItem)) as i64) as usize] = 1u8;
    (*c).born = tick;
    (*c).n = n;
    (*c).m = m;
    (*c).seconds = seconds;
    (*c).count = rrs;
    (*c).result = (*r);
    bytes((&raw mut (*c).query as *mut u8), q, n);
    bytes((&raw mut (*c).data as *mut u8), a, m);
    {
        let mut i: i32 = 0i32;
        while (i < rrs) {
            {
                (*c).ttl[i as usize] = offsets[i as usize];
            }
            i += 1;
        }
    }
    ReleaseSRWLockExclusive(((&raw mut g_cachelock) as *mut u8));
}
