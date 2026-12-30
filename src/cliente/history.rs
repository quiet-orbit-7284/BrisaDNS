#[repr(C)]
#[derive(Copy, Clone)]
struct Entry {
    r: Result,
    when: Time,
    owner: i32,
    serial: u64,
    stamp: u64,
    geo: [i8; 3],
}
const _: () = assert!(core::mem::size_of::<Entry>() == 416);

#[repr(C)]
#[derive(Copy, Clone)]
struct Stats {
    count: u32,
    blocked: u32,
    failed: u32,
    hits: u32,
    lastms: i32,
    top: i32,
    saved: i32,
    record: i32,
    capacity: i32,
    revision: u32,
    next: u64,
    epoch: u64,
    ring: *mut Entry,
    rank: [Ranking; 6],
    pageIP: [[i8; 64]; 2],
}
const _: () = assert!(core::mem::size_of::<Stats>() == 2520);

static mut g_capacities: [i32; 5] = [200i32, 1000i32, 5000i32, 10000i32, 50000i32];

static mut g_stats: Stats = unsafe { core::mem::zeroed::<Stats>() };

static mut g_statslock: *mut u8 = core::ptr::null_mut();

unsafe fn logindex(mut s: *mut Stats, mut row: i32) -> i32 {
    return (((((*s).top - (*s).saved) + (*s).capacity) + row) % (*s).capacity);
}

unsafe fn page_slot(mut r: *mut Result) -> i32 {
    if ((((((*r).dest != 0) || (((*r).provider != CONTROLD_DNS) && ((*r).provider != NEXT_DNS))) || ((*r).code != 0)) || !(((*r).ip[0usize] != 0))) || ((*r).block != 0)) {
        return (-1i32);
    }
    return (if ((*r).type_ == 1i32) { 0i32 } else { (if ((*r).type_ == 28i32) { 1i32 } else { (-1i32) }) });
}

unsafe fn match_page(mut s: *mut Stats, mut r: *mut Result) {
    let mut i: i32 = page_slot(r);
    if ((i >= 0i32) && (same((&raw mut (*s).pageIP[i as usize] as *mut i8), (&raw mut (*r).ip as *mut i8)) != 0)) {
        (*r).block = LIKELY_BLOCK;
        (*r).sign = KNOWN_PAGE;
    }
}

unsafe fn game_page(mut r: *mut Result) -> i32 {
    let mut k: i32 = page_slot(r);
    if (k < 0i32) {
        return 0i32;
    }
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    let mut marked: i32 = same((&raw mut g_stats.pageIP[k as usize] as *mut i8), (&raw mut (*r).ip as *mut i8));
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    return marked;
}

unsafe fn remember(mut s: *mut Stats, mut r: *mut Result, mut when: Time, mut owner: i32) {
    ({ let __at = &raw mut (*s).count; let __old = *__at; *__at = __old.wrapping_add(1); __old });
    (*s).lastms = (*r).ms;
    if ((*r).cached != 0) {
        ({ let __at = &raw mut (*s).hits; let __old = *__at; *__at = __old.wrapping_add(1); __old });
    }
    if ((*r).block != 0) {
        ({ let __at = &raw mut (*s).blocked; let __old = *__at; *__at = __old.wrapping_add(1); __old });
        rank_event((&raw mut (*s).rank as *mut Ranking), (*r).dest, (*r).block, owner, 1i32);
    } else {
        if (((*r).code < 0i32) || ((*r).code == 2i32)) {
            ({ let __at = &raw mut (*s).failed; let __old = *__at; *__at = __old.wrapping_add(1); __old });
        }
    }
    if (!(((*s).record != 0)) || !(!((*s).ring).is_null())) {
        return ;
    }
    let mut e: *mut Entry = ((*s).ring).wrapping_offset(((*s).top as isize));
    if ((*s).saved < (*s).capacity) {
        ({ let __at = &raw mut (*s).saved; let __old = *__at; *__at = __old.wrapping_add(1); __old });
    }
    (*e).r = (*r);
    (*e).when = when;
    (*e).owner = owner;
    (*e).serial = ({ let __at = &raw mut (*s).next; let __old = *__at; *__at = __old.wrapping_add(1); *__at });
    (*e).stamp = now();
    ({ let __slot = &raw mut (*e).geo[0usize]; *__slot = ({ let __slot = &raw mut (*e).geo[1usize]; *__slot = ({ let __slot = &raw mut (*e).geo[2usize]; *__slot = 0i8; *__slot }); *__slot }); *__slot });
    (*s).top = (((*s).top + 1i32) % (*s).capacity);
    ({ let __at = &raw mut (*s).revision; let __old = *__at; *__at = __old.wrapping_add(1); __old });
}

unsafe fn reset_entries(mut s: *mut Stats, mut reset_counters: i32) {
    if !((*s).ring).is_null() {
        zero(((*s).ring as *mut u8), (((core::mem::size_of::<Entry>() as u64) * ((*s).capacity as u64)) as i32));
    }
    ({ let __slot = &raw mut (*s).saved; *__slot = ({ let __slot = &raw mut (*s).top; *__slot = 0i32; *__slot }); *__slot });
    ({ let __at = &raw mut (*s).revision; let __old = *__at; *__at = __old.wrapping_add(1); __old });
    ({ let __at = &raw mut (*s).epoch; let __old = *__at; *__at = __old.wrapping_add(1); __old });
    if (reset_counters != 0) {
        zero(((&raw mut (*s).rank as *mut Ranking) as *mut u8), 2328i32);
        zero(((&raw mut (*s).pageIP as *mut [i8; 64]) as *mut u8), 128i32);
        ({ let __slot = &raw mut (*s).count; *__slot = ({ let __slot = &raw mut (*s).blocked; *__slot = ({ let __slot = &raw mut (*s).failed; *__slot = ({ let __slot = &raw mut (*s).hits; *__slot = 0u32; *__slot }); *__slot }); *__slot }); *__slot });
        (*s).lastms = 0i32;
    }
}

unsafe fn migrate_entries(mut s: *mut Stats, mut array: *mut Entry, mut capacity: i32) {
    let mut n: i32 = (if ((*s).saved < capacity) { (*s).saved } else { capacity });
    {
        let mut i: i32 = 0i32;
        while (i < n) {
            {
                (*(array).wrapping_offset(i as isize)) = (*((*s).ring).wrapping_offset(logindex(s, (((*s).saved - n) + i)) as isize));
            }
            i += 1;
        }
    }
    (*s).ring = array;
    (*s).capacity = capacity;
    (*s).saved = n;
    (*s).top = (n % capacity);
    ({ let __at = &raw mut (*s).revision; let __old = *__at; *__at = __old.wrapping_add(1); __old });
}

unsafe fn resize_history(mut idx: i32) -> i32 {
    if ((idx < 0i32) || (idx >= ((20u64 / 4u64) as i32))) {
        return 0i32;
    }
    let mut cap: i32 = g_capacities[idx as usize];
    if (g_stats.capacity == cap) {
        return 1i32;
    }
    let mut a: *mut Entry = (HeapAlloc(GetProcessHeap(), 8u32, ((core::mem::size_of::<Entry>() as u64) * (cap as u64))) as *mut Entry);
    if !(!(a).is_null()) {
        return 0i32;
    }
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    let mut old: *mut Entry = g_stats.ring;
    migrate_entries((&raw mut g_stats), a, cap);
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    if !(old).is_null() {
        HeapFree(GetProcessHeap(), 0u32, (old as *mut u8));
    }
    return 1i32;
}

unsafe extern "C" fn log_result(mut r: *mut Result) {
    if (((*r).internal != 0) || (same((&raw mut (*r).name as *mut i8), cstr!("probe.brisa.invalid")) != 0)) {
        return ;
    }
    let mut when: Time = unsafe { core::mem::zeroed::<Time>() };
    GetLocalTime((&raw mut when));
    let mut owner: i32 = 0i32;
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    match_page((&raw mut g_stats), r);
    if ((g_stats.record != 0) || ((*r).block != 0)) {
        owner = owner_of((&raw mut (*r).name as *mut i8));
    }
    remember((&raw mut g_stats), r, when, owner);
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
}

unsafe fn clear_history(mut recording: i32) {
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    reset_entries((&raw mut g_stats), 0i32);
    g_stats.record = recording;
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
}

unsafe fn session_reset() {
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    reset_entries((&raw mut g_stats), 1i32);
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
}
