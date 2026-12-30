#[repr(C)]
#[derive(Copy, Clone)]
struct EngineState {
    plan: Plan,
    sockets: [Listener; 4],
    stop: i32,
    busy: i32,
    broken: i32,
}
const _: () = assert!(core::mem::size_of::<EngineState>() == 271384);

#[repr(C)]
#[derive(Copy, Clone)]
struct Listener {
    s: u64,
    thread: *mut u8,
    tcp: i32,
}
const _: () = assert!(core::mem::size_of::<Listener>() == 24);

static mut g_engine: EngineState = unsafe { core::mem::zeroed::<EngineState>() };

unsafe extern "C" fn worker(mut arg: *mut u8) -> u32 {
    let mut j: *mut Job = (arg as *mut Job);
    handle(j, (&raw mut g_engine.plan), (log_result as *const () as *mut u8));
    HeapFree(GetProcessHeap(), 0u32, (j as *mut u8));
    (core::sync::atomic::AtomicI32::from_ptr((&raw mut g_engine.busy)).fetch_sub(1i32, Ordering::SeqCst) - 1i32);
    return 0u32;
}

unsafe extern "C" fn listener(mut arg: *mut u8) -> u32 {
    let mut l: *mut Listener = (arg as *mut Listener);
    while !((core::sync::atomic::AtomicI32::from_ptr((&raw mut g_engine.stop)).load(Ordering::Acquire) != 0)) {
        let mut rd: Set = Set { n: 1u32, s: [(*l).s, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] };
        let mut tv: [i32; 2] = [0i32, 150000i32];
        let mut rc: i32 = select(0i32, (&raw mut rd), core::ptr::null_mut::<Set>(), core::ptr::null_mut::<Set>(), (&raw mut tv as *mut i32));
        if (rc < 0i32) {
            core::sync::atomic::AtomicI32::from_ptr((&raw mut g_engine.broken)).store(1i32, Ordering::Release);
            break;
        }
        if !((rc != 0)) {
            continue;
        }
        let mut j: *mut Job = (HeapAlloc(GetProcessHeap(), 8u32, (core::mem::size_of::<Job>() as u64)) as *mut Job);
        if !(!(j).is_null()) {
            Sleep(50u32);
            continue;
        }
        if (next_job((*l).s, (*l).tcp, j) != 0) {
            if ((core::sync::atomic::AtomicI32::from_ptr((&raw mut g_engine.busy)).fetch_add(1i32, Ordering::SeqCst) + 1i32) <= 48i32) {
                let mut h: *mut u8 = thread((worker as *const () as *mut u8), (j as *mut u8));
                if !(h).is_null() {
                    CloseHandle(h);
                    continue;
                }
            }
            (core::sync::atomic::AtomicI32::from_ptr((&raw mut g_engine.busy)).fetch_sub(1i32, Ordering::SeqCst) - 1i32);
            if ((*j).tcp != 0) {
                closesocket((*j).fd);
            }
        }
        HeapFree(GetProcessHeap(), 0u32, (j as *mut u8));
    }
    return 0u32;
}

unsafe fn stop_engine() {
    core::sync::atomic::AtomicI32::from_ptr((&raw mut g_engine.stop)).store(1i32, Ordering::Release);
}

unsafe fn drained() -> i32 {
    {
        let mut i: i32 = 0i32;
        while (i < 4i32) {
            {
                let mut l: *mut Listener = ((&raw mut g_engine.sockets as *mut Listener)).wrapping_offset((i as isize));
                if (!((*l).thread).is_null() && (WaitForSingleObject((*l).thread, 0u32) != 0u32)) {
                    return 0i32;
                }
            }
            i += 1;
        }
    }
    if (core::sync::atomic::AtomicI32::from_ptr((&raw mut g_engine.busy)).load(Ordering::Acquire) != 0) {
        return 0i32;
    }
    {
        let mut i: i32 = 0i32;
        while (i < 4i32) {
            {
                let mut l: *mut Listener = ((&raw mut g_engine.sockets as *mut Listener)).wrapping_offset((i as isize));
                if !((*l).thread).is_null() {
                    CloseHandle((*l).thread);
                }
                if ((*l).s != ((-1i32) as u64)) {
                    closesocket((*l).s);
                }
                (*l).s = ((-1i32) as u64);
                (*l).thread = core::ptr::null_mut::<u8>();
            }
            i += 1;
        }
    }
    flush_cache();
    return 1i32;
}

unsafe fn start_engine(mut mask: i32, mut port: i32) -> i32 {
    ({ let __slot = &raw mut g_engine.stop; *__slot = ({ let __slot = &raw mut g_engine.broken; *__slot = 0i32; *__slot }); *__slot });
    flush_cache();
    {
        let mut i: i32 = 0i32;
        while (i < 4i32) {
            g_engine.sockets[i as usize].s = ((-1i32) as u64);
            i += 1;
        }
    }
    {
        let mut i: i32 = 0i32;
        while (i < 4i32) {
            if ((mask & (1i32 << (i / 2i32))) != 0) {
                let mut l: *mut Listener = ((&raw mut g_engine.sockets as *mut Listener)).wrapping_offset((i as isize));
                (*l).tcp = (i % 2i32);
                (*l).s = local_socket((i / 2i32), (*l).tcp, port);
                if ((*l).s == ((-1i32) as u64)) {
                    return 0i32;
                }
            }
            i += 1;
        }
    }
    {
        let mut i: i32 = 0i32;
        while (i < 4i32) {
            {
                let mut l: *mut Listener = ((&raw mut g_engine.sockets as *mut Listener)).wrapping_offset((i as isize));
                if (((*l).s != ((-1i32) as u64)) && !(!(({ let __slot = &raw mut (*l).thread; *__slot = thread((listener as *const () as *mut u8), (l as *mut u8)); *__slot })).is_null())) {
                    return 0i32;
                }
            }
            i += 1;
        }
    }
    return 1i32;
}

unsafe fn loopcheck(mut mask: i32, mut port: i32) -> i32 {
    let mut q: [u8; 320] = unsafe { core::mem::zeroed::<[u8; 320]>() };
    let mut a: [u8; 65535] = unsafe { core::mem::zeroed::<[u8; 65535]>() };
    let mut f: Question = unsafe { core::mem::zeroed::<Question>() };
    let mut n: i32 = makequery((&raw mut q as *mut u8), cstr!("probe.brisa.invalid"), 1i32, 45589i32);
    if !((question((&raw mut q as *mut u8), n, (&raw mut f)) != 0)) {
        return 0i32;
    }
    {
        let mut family: i32 = 0i32;
        while (family < 2i32) {
            if ((mask & (1i32 << family)) != 0) {
                let mut local: Endpoint = Endpoint { proto: PLAIN, port: port, ..unsafe { core::mem::zeroed::<Endpoint>() } };
                slice((&raw mut local.ip[0usize] as *mut i8), ((64u64 / 1u64) as i32), (if (family != 0) { cstr!("::1") } else { cstr!("127.0.0.1") }), len((if (family != 0) { cstr!("::1") } else { cstr!("127.0.0.1") })));
                {
                    let mut tcp: i32 = 0i32;
                    while (tcp < 2i32) {
                        {
                            let mut m: i32 = exchange((&raw mut local), 0i32, (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), tcp);
                            if ((!((answer((&raw mut q as *mut u8), (&raw mut f), (&raw mut a as *mut u8), m) != 0)) || (((a[3usize] as i32) & 15i32) != 3i32)) || (((a[2usize] as i32) & 2i32) != 0)) {
                                return 0i32;
                            }
                        }
                        tcp += 1;
                    }
                }
            }
            family += 1;
        }
    }
    return 1i32;
}
