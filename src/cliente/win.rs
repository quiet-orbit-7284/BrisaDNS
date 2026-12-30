#[repr(C)]
#[derive(Copy, Clone)]
struct Rect {
    l: i32,
    t: i32,
    r: i32,
    b: i32,
}
const _: () = assert!(core::mem::size_of::<Rect>() == 16);

#[repr(C)]
#[derive(Copy, Clone)]
struct Point {
    x: i32,
    y: i32,
}
const _: () = assert!(core::mem::size_of::<Point>() == 8);

#[repr(C)]
#[derive(Copy, Clone)]
struct Msg {
    win: *mut u8,
    msg: u32,
    wp: u64,
    lp: i64,
    time: u32,
    pt: Point,
    priv_: u32,
}
const _: () = assert!(core::mem::size_of::<Msg>() == 48);

#[repr(C)]
#[derive(Copy, Clone)]
struct Paint {
    dc: *mut u8,
    erase: i32,
    area: Rect,
    restore: i32,
    update: i32,
    rsv: [i8; 32],
}
const _: () = assert!(core::mem::size_of::<Paint>() == 72);

#[repr(C)]
#[derive(Copy, Clone)]
struct Class {
    style: u32,
    proc: *mut u8,
    a: i32,
    b: i32,
    inst: *mut u8,
    icon: *mut u8,
    cursor: *mut u8,
    back: *mut u8,
    menu: *mut u16,
    name: *mut u16,
}
const _: () = assert!(core::mem::size_of::<Class>() == 72);

#[repr(C)]
#[derive(Copy, Clone)]
struct Draw {
    type_: u32,
    id: u32,
    item: u32,
    action: u32,
    state: u32,
    win: *mut u8,
    dc: *mut u8,
    r: Rect,
    data: u64,
}
const _: () = assert!(core::mem::size_of::<Draw>() == 64);

#[repr(C)]
#[derive(Copy, Clone)]
struct Exec {
    cb: u32,
    flags: u32,
    win: *mut u8,
    verb: *mut u16,
    file: *mut u16,
    args: *mut u16,
    dir: *mut u16,
    show: i32,
    inst: *mut u8,
    ids: *mut u8,
    cls: *mut u16,
    key: *mut u8,
    hotkey: u32,
    icon: *mut u8,
    proc: *mut u8,
}
const _: () = assert!(core::mem::size_of::<Exec>() == 112);
const _: () = assert!(core::mem::offset_of!(Exec, cb) == 0);
const _: () = assert!(core::mem::offset_of!(Exec, flags) == 4);
const _: () = assert!(core::mem::offset_of!(Exec, win) == 8);
const _: () = assert!(core::mem::offset_of!(Exec, verb) == 16);
const _: () = assert!(core::mem::offset_of!(Exec, file) == 24);
const _: () = assert!(core::mem::offset_of!(Exec, args) == 32);
const _: () = assert!(core::mem::offset_of!(Exec, dir) == 40);
const _: () = assert!(core::mem::offset_of!(Exec, show) == 48);
const _: () = assert!(core::mem::offset_of!(Exec, inst) == 56);
const _: () = assert!(core::mem::offset_of!(Exec, ids) == 64);
const _: () = assert!(core::mem::offset_of!(Exec, cls) == 72);
const _: () = assert!(core::mem::offset_of!(Exec, key) == 80);
const _: () = assert!(core::mem::offset_of!(Exec, hotkey) == 88);
const _: () = assert!(core::mem::offset_of!(Exec, icon) == 96);
const _: () = assert!(core::mem::offset_of!(Exec, proc) == 104);

#[repr(C)]
#[derive(Copy, Clone)]
struct Tray {
    cb: u32,
    win: *mut u8,
    id: u32,
    flags: u32,
    msg: u32,
    icon: *mut u8,
    tip: [u16; 128],
    state: u32,
    mask: u32,
    info: [u16; 256],
    timeout: u32,
    title: [u16; 64],
    flags2: u32,
    guid: [i8; 16],
    balloon: *mut u8,
}
const _: () = assert!(core::mem::size_of::<Tray>() == 976);
const _: () = assert!(core::mem::offset_of!(Tray, cb) == 0);
const _: () = assert!(core::mem::offset_of!(Tray, win) == 8);
const _: () = assert!(core::mem::offset_of!(Tray, id) == 16);
const _: () = assert!(core::mem::offset_of!(Tray, flags) == 20);
const _: () = assert!(core::mem::offset_of!(Tray, msg) == 24);
const _: () = assert!(core::mem::offset_of!(Tray, icon) == 32);
const _: () = assert!(core::mem::offset_of!(Tray, tip) == 40);
const _: () = assert!(core::mem::offset_of!(Tray, state) == 296);
const _: () = assert!(core::mem::offset_of!(Tray, mask) == 300);
const _: () = assert!(core::mem::offset_of!(Tray, info) == 304);
const _: () = assert!(core::mem::offset_of!(Tray, timeout) == 816);
const _: () = assert!(core::mem::offset_of!(Tray, title) == 820);
const _: () = assert!(core::mem::offset_of!(Tray, flags2) == 948);
const _: () = assert!(core::mem::offset_of!(Tray, guid) == 952);
const _: () = assert!(core::mem::offset_of!(Tray, balloon) == 968);

#[repr(C)]
#[derive(Copy, Clone)]
struct Blob {
    n: u32,
    ptr: *mut u8,
}
const _: () = assert!(core::mem::size_of::<Blob>() == 16);

#[repr(C)]
#[derive(Copy, Clone)]
struct Time {
    year: u16,
    month: u16,
    weekday: u16,
    day: u16,
    hour: u16,
    min: u16,
    sec: u16,
    ms: u16,
}
const _: () = assert!(core::mem::size_of::<Time>() == 16);

#[repr(C)]
#[derive(Copy, Clone)]
struct Guid {
    d: u32,
    s: u16,
    t: u16,
    e: [u8; 8],
}
const _: () = assert!(core::mem::size_of::<Guid>() == 16);
const _: () = assert!(core::mem::offset_of!(Guid, d) == 0);
const _: () = assert!(core::mem::offset_of!(Guid, s) == 4);
const _: () = assert!(core::mem::offset_of!(Guid, t) == 6);
const _: () = assert!(core::mem::offset_of!(Guid, e) == 8);

#[repr(C)]
#[derive(Copy, Clone)]
struct Settings {
    ver: u32,
    flags: u64,
    domain: *mut u16,
    names: *mut u16,
    list: *mut u16,
    opt: [u32; 4],
    profile: *mut u16,
}
const _: () = assert!(core::mem::size_of::<Settings>() == 64);
const _: () = assert!(core::mem::offset_of!(Settings, ver) == 0);
const _: () = assert!(core::mem::offset_of!(Settings, flags) == 8);
const _: () = assert!(core::mem::offset_of!(Settings, domain) == 16);
const _: () = assert!(core::mem::offset_of!(Settings, names) == 24);
const _: () = assert!(core::mem::offset_of!(Settings, list) == 32);
const _: () = assert!(core::mem::offset_of!(Settings, opt) == 40);
const _: () = assert!(core::mem::offset_of!(Settings, profile) == 56);

#[repr(C)]
#[derive(Copy, Clone)]
struct Adapter {
    size: u32,
    idx: u32,
    next: *mut Adapter,
    name: *mut i8,
    unicast: *mut u8,
    a: *mut u8,
    m: *mut u8,
    dns: *mut u8,
    suffix: *mut u16,
    desc: *mut u16,
    label: *mut u16,
    mac: [u8; 8],
    maclen: u32,
    flags: u32,
    mtu: u32,
    type_: u32,
    status: u32,
    idx6: u32,
    zones: [u32; 16],
    prefix: *mut u8,
    tx: u64,
    rx: u64,
    wins: *mut u8,
    gateway: *mut u8,
    metric: u32,
    metric6: u32,
    luid: u64,
}
const _: () = assert!(core::mem::size_of::<Adapter>() == 232);
const _: () = assert!(core::mem::offset_of!(Adapter, size) == 0);
const _: () = assert!(core::mem::offset_of!(Adapter, idx) == 4);
const _: () = assert!(core::mem::offset_of!(Adapter, next) == 8);
const _: () = assert!(core::mem::offset_of!(Adapter, name) == 16);
const _: () = assert!(core::mem::offset_of!(Adapter, unicast) == 24);
const _: () = assert!(core::mem::offset_of!(Adapter, a) == 32);
const _: () = assert!(core::mem::offset_of!(Adapter, m) == 40);
const _: () = assert!(core::mem::offset_of!(Adapter, dns) == 48);
const _: () = assert!(core::mem::offset_of!(Adapter, suffix) == 56);
const _: () = assert!(core::mem::offset_of!(Adapter, desc) == 64);
const _: () = assert!(core::mem::offset_of!(Adapter, label) == 72);
const _: () = assert!(core::mem::offset_of!(Adapter, mac) == 80);
const _: () = assert!(core::mem::offset_of!(Adapter, maclen) == 88);
const _: () = assert!(core::mem::offset_of!(Adapter, flags) == 92);
const _: () = assert!(core::mem::offset_of!(Adapter, mtu) == 96);
const _: () = assert!(core::mem::offset_of!(Adapter, type_) == 100);
const _: () = assert!(core::mem::offset_of!(Adapter, status) == 104);
const _: () = assert!(core::mem::offset_of!(Adapter, idx6) == 108);
const _: () = assert!(core::mem::offset_of!(Adapter, zones) == 112);
const _: () = assert!(core::mem::offset_of!(Adapter, prefix) == 176);
const _: () = assert!(core::mem::offset_of!(Adapter, tx) == 184);
const _: () = assert!(core::mem::offset_of!(Adapter, rx) == 192);
const _: () = assert!(core::mem::offset_of!(Adapter, wins) == 200);
const _: () = assert!(core::mem::offset_of!(Adapter, gateway) == 208);
const _: () = assert!(core::mem::offset_of!(Adapter, metric) == 216);
const _: () = assert!(core::mem::offset_of!(Adapter, metric6) == 220);
const _: () = assert!(core::mem::offset_of!(Adapter, luid) == 224);

#[repr(C)]
#[derive(Copy, Clone)]
struct Tracking {
    size: u32,
    flags: u32,
    win: *mut u8,
    time: u32,
}
const _: () = assert!(core::mem::size_of::<Tracking>() == 24);

#[repr(C)]
#[derive(Copy, Clone)]
struct Notice {
    from: *mut u8,
    id: u64,
    code: i32,
}
const _: () = assert!(core::mem::size_of::<Notice>() == 24);

#[repr(C)]
#[derive(Copy, Clone)]
struct LVItem {
    mask: u32,
    item: i32,
    sub: i32,
    state: u32,
    maskstate: u32,
    text: *mut u16,
    cap: i32,
    image: i32,
    data: i64,
    indent: i32,
    group: i32,
    columns: u32,
    idx: *mut u32,
    formats: *mut i32,
    groupIndex: i32,
}
const _: () = assert!(core::mem::size_of::<LVItem>() == 88);

#[repr(C)]
#[derive(Copy, Clone)]
struct DisplayInfo {
    header: Notice,
    item: LVItem,
}
const _: () = assert!(core::mem::size_of::<DisplayInfo>() == 112);

#[repr(C)]
#[derive(Copy, Clone)]
struct LVColumn {
    mask: u32,
    fmt: i32,
    width: i32,
    text: *mut u16,
    cap: i32,
    sub: i32,
    image: i32,
    order: i32,
    min: i32,
    defaultWidth: i32,
    ideal: i32,
}
const _: () = assert!(core::mem::size_of::<LVColumn>() == 56);

unsafe fn weq(mut a: *mut u16, mut b: *mut u16) -> i32 {
    while ((((*a) as i32) != 0) && (((*a) as i32) == ((*b) as i32))) {
        a = a.wrapping_add(1);
        b = b.wrapping_add(1);
    }
    return ((((*a) as i32) == ((*b) as i32)) as i32);
}

unsafe fn same_path(mut a: *mut u16, mut b: *mut u16) -> i32 {
    while ((((*a) as i32) != 0) && ((((*a) as i32) == ((*b) as i32)) || (((((((*a) as i32) < 128i32) && (((*b) as i32) < 128i32)) && ((((*a) as i32) | 32i32) == (((*b) as i32) | 32i32))) && ((((*a) as i32) | 32i32) >= 97i32)) && ((((*a) as i32) | 32i32) <= 122i32)))) {
        a = a.wrapping_add(1);
        b = b.wrapping_add(1);
    }
    return ((((*a) as i32) == ((*b) as i32)) as i32);
}

unsafe fn to_ascii_text(mut dest: *mut i8, mut cap: i32, mut s: *mut u16) -> i32 {
    let mut j: i32 = 0i32;
    while ((*s) != 0) {
        if ((j >= (cap - 1i32)) || (((*s) as i32) > 127i32)) {
            return 0i32;
        }
        (*(dest).wrapping_offset(({ let __at = &raw mut j; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = ((*({ let __at = &raw mut s; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as i8);
    }
    (*(dest).wrapping_offset(j as isize)) = 0i8;
    return 1i32;
}

unsafe fn wide(mut dest: *mut u16, mut cap: i32, mut s: *mut i8) {
    let mut j: i32 = 0i32;
    while ((((*s) as i32) != 0) && (j < (cap - 1i32))) {
        (*(dest).wrapping_offset(({ let __at = &raw mut j; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = (((*({ let __at = &raw mut s; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as u8) as u16);
    }
    (*(dest).wrapping_offset(j as isize)) = 0u16;
}

unsafe fn wcopy(mut dest: *mut u16, mut cap: i32, mut s: *mut u16) {
    let mut j: i32 = 0i32;
    while ((((*s) as i32) != 0) && (j < (cap - 1i32))) {
        (*(dest).wrapping_offset(({ let __at = &raw mut j; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = (*({ let __at = &raw mut s; let __old = *__at; *__at = __old.wrapping_add(1); __old }));
    }
    (*(dest).wrapping_offset(j as isize)) = 0u16;
}

unsafe fn thread(mut fn_: *mut u8, mut v: *mut u8) -> *mut u8 {
    return CreateThread(core::ptr::null_mut::<u8>(), 0u64, fn_, v, 0u32, core::ptr::null_mut::<u32>());
}

unsafe fn putval(mut root: *mut u8, mut key_arg: *mut u16, mut p: *mut u8, mut size_arg: u32, mut flush: i32) -> i32 {
    let mut h: *mut u8 = core::ptr::null_mut::<u8>();
    if (RegCreateKeyExW(root, w!("Software\\BrisaDNS"), 0u32, core::ptr::null_mut::<u16>(), 0u32, 131103u32, core::ptr::null_mut::<u8>(), (&raw mut h), core::ptr::null_mut::<u32>()) != 0) {
        return 0i32;
    }
    let mut ok: i32 = (!(((if !(p).is_null() { RegSetValueExW(h, key_arg, 0u32, 3u32, p, size_arg) } else { RegDeleteValueW(h, key_arg) }) != 0)) as i32);
    if ((flush != 0) && (ok != 0)) {
        ok = (!((RegFlushKey(h) != 0)) as i32);
    }
    RegCloseKey(h);
    return ok;
}
