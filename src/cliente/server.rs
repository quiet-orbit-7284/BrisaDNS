#[repr(C)]
#[derive(Copy, Clone)]
struct Job {
    fd: u64,
    addr: Address,
    size: i32,
    n: i32,
    tcp: i32,
    q: [u8; 4096],
}
const _: () = assert!(core::mem::size_of::<Job>() == 4144);

static mut g_replyLock: *mut u8 = core::ptr::null_mut();

static mut g_switchingGate: i32 = 0;

unsafe fn begin_reply() {
    loop {
        while (core::sync::atomic::AtomicI32::from_ptr((&raw mut g_switchingGate)).load(Ordering::Acquire) != 0) {
            Sleep(3u32);
        }
        AcquireSRWLockShared(((&raw mut g_replyLock) as *mut u8));
        if !((core::sync::atomic::AtomicI32::from_ptr((&raw mut g_switchingGate)).load(Ordering::Acquire) != 0)) {
            return ;
        }
        ReleaseSRWLockShared(((&raw mut g_replyLock) as *mut u8));
    }
}

unsafe fn end_reply() {
    ReleaseSRWLockShared(((&raw mut g_replyLock) as *mut u8));
}

unsafe fn handle(mut job: *mut Job, mut p: *mut Plan, mut log_result: *mut u8) {
    let mut ans: [u8; 65535] = unsafe { core::mem::zeroed::<[u8; 65535]>() };
    let mut r: Result = unsafe { core::mem::zeroed::<Result>() };
    if !(((*job).tcp != 0)) {
        begin_reply();
        let mut m: i32 = client_resolve(p, (&raw mut (*job).q as *mut u8), (*job).n, (&raw mut ans as *mut u8), 0i32, (&raw mut r));
        if (m > 0i32) {
            sendto((*job).fd, (&raw mut ans as *mut u8), m, 0i32, ((&raw mut (*job).addr) as *mut u8), (*job).size);
            (core::mem::transmute::<*mut u8, unsafe extern "C" fn(*mut Result) -> ()>(log_result))((&raw mut r));
        }
        end_reply();
        return ;
    }
    let mut s: u64 = (*job).fd;
    if (deadline(s, 3000i32) != 0) {
        {
            let mut i: i32 = 0i32;
            while (i < 32i32) {
                {
                    let mut prefix: [u8; 2] = unsafe { core::mem::zeroed::<[u8; 2]>() };
                    if !((receive(s, (&raw mut prefix as *mut u8), 2i32) != 0)) {
                        break;
                    }
                    let mut n: i32 = word((&raw mut prefix as *mut u8));
                    if (((n < 17i32) || (n > 4096i32)) || !((receive(s, (&raw mut (*job).q as *mut u8), n) != 0))) {
                        break;
                    }
                    begin_reply();
                    let mut m: i32 = client_resolve(p, (&raw mut (*job).q as *mut u8), n, (&raw mut ans as *mut u8), 1i32, (&raw mut r));
                    if !((m != 0)) {
                        end_reply();
                        break;
                    }
                    put((&raw mut prefix as *mut u8), m);
                    (core::mem::transmute::<*mut u8, unsafe extern "C" fn(*mut Result) -> ()>(log_result))((&raw mut r));
                    let mut ok: i32 = (((sendall(s, (&raw mut prefix as *mut u8), 2i32) != 0) && (sendall(s, (&raw mut ans as *mut u8), m) != 0)) as i32);
                    end_reply();
                    if !((ok != 0)) {
                        break;
                    }
                }
                i += 1;
            }
        }
    }
    closesocket(s);
}

unsafe fn next_job(mut s: u64, mut tcp: i32, mut job: *mut Job) -> i32 {
    (*job).tcp = tcp;
    (*job).size = 28i32;
    if (tcp != 0) {
        (*job).fd = accept(s, ((&raw mut (*job).addr) as *mut u8), (&raw mut (*job).size));
        return (((*job).fd != ((-1i32) as u64)) as i32);
    }
    (*job).fd = s;
    (*job).n = recvfrom(s, (&raw mut (*job).q as *mut u8), 4096i32, 0i32, ((&raw mut (*job).addr) as *mut u8), (&raw mut (*job).size));
    return (((*job).n > 0i32) as i32);
}
