#[repr(C)]
#[derive(Copy, Clone)]
struct SecHandle {
    lo: u64,
    hi: u64,
}
const _: () = assert!(core::mem::size_of::<SecHandle>() == 16);

#[repr(C)]
#[derive(Copy, Clone)]
struct SecBuf {
    size: u32,
    type_: u32,
    data: *mut u8,
}
const _: () = assert!(core::mem::size_of::<SecBuf>() == 16);

#[repr(C)]
#[derive(Copy, Clone)]
struct SecDesc {
    version: u32,
    count: u32,
    buf: *mut SecBuf,
}
const _: () = assert!(core::mem::size_of::<SecDesc>() == 16);

#[repr(C)]
#[derive(Copy, Clone)]
struct Sizes {
    header: u32,
    trailer: u32,
    maximum: u32,
    buffers: u32,
    block: u32,
}
const _: () = assert!(core::mem::size_of::<Sizes>() == 20);

#[repr(C)]
#[derive(Copy, Clone)]
struct SchannelCred {
    version: u32,
    ncert: u32,
    certs: *mut u8,
    roots: *mut u8,
    nmaps: u32,
    maps: *mut u8,
    nalgs: u32,
    algs: *mut u8,
    protocols: u32,
    min: u32,
    max: u32,
    life: u32,
    flags: u32,
    format: u32,
}
const _: () = assert!(core::mem::size_of::<SchannelCred>() == 80);

#[repr(C)]
#[derive(Copy, Clone)]
struct Tunnel {
    s: u64,
    cred: SecHandle,
    ctx: SecHandle,
    sizes: Sizes,
    hasCred: i32,
    hasCtx: i32,
    used: i32,
    buf: [u8; 65536],
}
const _: () = assert!(core::mem::size_of::<Tunnel>() == 65608);

const DATA_BUF: i32 = 1;
const TOKEN_BUF: i32 = 2;
const EXTRA_BUF: i32 = 5;
const TRAILER_BUF: i32 = 6;
const HEADER_BUF: i32 = 7;
const CONTINUE_CTX: i32 = 590610;
const INCOMPLETE: i32 = -2146893032;
const EXPIRED_CTX: i32 = 590615;

unsafe fn release(mut t: *mut Tunnel) {
    if ((*t).hasCtx != 0) {
        DeleteSecurityContext((&raw mut (*t).ctx));
    }
    if ((*t).hasCred != 0) {
        FreeCredentialsHandle((&raw mut (*t).cred));
    }
}

unsafe fn fill(mut t: *mut Tunnel) -> i32 {
    if ((*t).used == ((65536u64 / 1u64) as i32)) {
        return 0i32;
    }
    let mut k: i32 = recv((*t).s, ((&raw mut (*t).buf as *mut u8)).wrapping_offset(((*t).used as isize)), (((65536u64 / 1u64) as i32) - (*t).used), 0i32);
    if (k <= 0i32) {
        return 0i32;
    }
    (*t).used += k;
    return 1i32;
}

unsafe fn keep(mut t: *mut Tunnel, mut extra: u32) -> i32 {
    if (extra > ((*t).used as u32)) {
        return 0i32;
    }
    if (extra != 0) {
        bytes((&raw mut (*t).buf as *mut u8), (((&raw mut (*t).buf as *mut u8)).wrapping_offset(((*t).used as isize))).wrapping_offset(-(extra as isize)), (extra as i32));
    }
    (*t).used = (extra as i32);
    return 1i32;
}

unsafe fn secure(mut t: *mut Tunnel, mut host: *mut i8) -> i32 {
    let mut conf: SchannelCred = SchannelCred { version: 4u32, protocols: 2048u32, flags: 4194352u32, ..unsafe { core::mem::zeroed::<SchannelCred>() } };
    let mut expiry: u64 = 0u64;
    let mut got: u32 = 0u32;
    if (AcquireCredentialsHandleA(core::ptr::null_mut::<i8>(), cstr!("Microsoft Unified Security Protocol Provider"), 2u32, core::ptr::null_mut::<u8>(), ((&raw mut conf) as *mut u8), core::ptr::null_mut::<u8>(), core::ptr::null_mut::<u8>(), (&raw mut (*t).cred), (&raw mut expiry)) != 0) {
        return 0i32;
    }
    (*t).hasCred = 1i32;
    let mut local_start: u64 = now();
    {
        let mut round: i32 = 0i32;
        while ((round < 128i32) && ((now() - local_start) < 4500u64)) {
            {
                if ((((*t).hasCtx != 0) && !(((*t).used != 0))) && !((fill(t) != 0))) {
                    return 0i32;
                }
                let mut in_: [SecBuf; 2] = [SecBuf { size: ((*t).used as u32), type_: (TOKEN_BUF as u32), data: (&raw mut (*t).buf as *mut u8) }, unsafe { core::mem::zeroed::<SecBuf>() }];
                let mut out: SecBuf = SecBuf { size: 0u32, type_: (TOKEN_BUF as u32), data: core::ptr::null_mut::<u8>() };
                let mut di: SecDesc = SecDesc { version: 0u32, count: 2u32, buf: (&raw mut in_ as *mut SecBuf) };
                let mut dout: SecDesc = SecDesc { version: 0u32, count: 1u32, buf: (&raw mut out) };
                let mut rc: i32 = InitializeSecurityContextA((&raw mut (*t).cred), (if ((*t).hasCtx != 0) { (&raw mut (*t).ctx) } else { core::ptr::null_mut::<SecHandle>() }), host, 33052u32, 0u32, 16u32, (if ((*t).hasCtx != 0) { (&raw mut di) } else { core::ptr::null_mut::<SecDesc>() }), 0u32, (&raw mut (*t).ctx), (&raw mut dout), (&raw mut got), (&raw mut expiry));
                if ((rc == 0i32) || (rc == CONTINUE_CTX)) {
                    (*t).hasCtx = 1i32;
                }
                if !(out.data).is_null() {
                    let mut ok: i32 = ((!((out.size != 0)) || (sendall((*t).s, out.data, (out.size as i32)) != 0)) as i32);
                    FreeContextBuffer(out.data);
                    if !((ok != 0)) {
                        return 0i32;
                    }
                }
                if (rc == INCOMPLETE) {
                    if !((fill(t) != 0)) {
                        return 0i32;
                    }
                    round += 1;
                    continue;
                }
                if ((rc != 0i32) && (rc != CONTINUE_CTX)) {
                    return 0i32;
                }
                if !((keep(t, (if (in_[1usize].type_ == (EXTRA_BUF as u32)) { in_[1usize].size } else { 0u32 })) != 0)) {
                    return 0i32;
                }
                if (rc == 0i32) {
                    return ((((got & 16u32) != 0) && !((QueryContextAttributesA((&raw mut (*t).ctx), 4u32, ((&raw mut (*t).sizes) as *mut u8)) != 0))) as i32);
                }
            }
            round += 1;
        }
    }
    return 0i32;
}

unsafe fn tls_write(mut t: *mut Tunnel, mut p: *mut u8, mut n: i32) -> i32 {
    let mut b: [u8; 32768] = unsafe { core::mem::zeroed::<[u8; 32768]>() };
    let mut z: Sizes = (*t).sizes;
    if (((((n as u32) > z.maximum) || (z.header > 8192u32)) || (z.trailer > 8192u32)) || (n > 16384i32)) {
        return 0i32;
    }
    bytes(((&raw mut b as *mut u8)).wrapping_offset((z.header as isize)), p, n);
    let mut sb: [SecBuf; 4] = [SecBuf { size: z.header, type_: (HEADER_BUF as u32), data: (&raw mut b as *mut u8) }, SecBuf { size: (n as u32), type_: (DATA_BUF as u32), data: ((&raw mut b as *mut u8)).wrapping_offset((z.header as isize)) }, SecBuf { size: z.trailer, type_: (TRAILER_BUF as u32), data: (((&raw mut b as *mut u8)).wrapping_offset((z.header as isize))).wrapping_offset((n as isize)) }, unsafe { core::mem::zeroed::<SecBuf>() }];
    let mut d: SecDesc = SecDesc { version: 0u32, count: 4u32, buf: (&raw mut sb as *mut SecBuf) };
    if (EncryptMessage((&raw mut (*t).ctx), 0u32, (&raw mut d), 0u32) != 0) {
        return 0i32;
    }
    return sendall((*t).s, (&raw mut b as *mut u8), (((sb[0usize].size + sb[1usize].size) + sb[2usize].size) as i32));
}

unsafe fn tls_read(mut t: *mut Tunnel, mut dst: *mut u8, mut cap: i32) -> i32 {
    let mut local_start: u64 = now();
    {
        let mut j: i32 = 0i32;
        while ((j < 128i32) && ((now() - local_start) < 4500u64)) {
            {
                if (!(((*t).used != 0)) && !((fill(t) != 0))) {
                    return (-1i32);
                }
                let mut b: [SecBuf; 4] = [SecBuf { size: ((*t).used as u32), type_: (DATA_BUF as u32), data: (&raw mut (*t).buf as *mut u8) }, unsafe { core::mem::zeroed::<SecBuf>() }, unsafe { core::mem::zeroed::<SecBuf>() }, unsafe { core::mem::zeroed::<SecBuf>() }];
                let mut d: SecDesc = SecDesc { version: 0u32, count: 4u32, buf: (&raw mut b as *mut SecBuf) };
                let mut qop: u32 = 0u32;
                let mut rc: i32 = DecryptMessage((&raw mut (*t).ctx), (&raw mut d), 0u32, (&raw mut qop));
                if (rc == INCOMPLETE) {
                    if !((fill(t) != 0)) {
                        return (-1i32);
                    }
                    j += 1;
                    continue;
                }
                if (rc == EXPIRED_CTX) {
                    return 0i32;
                }
                if (rc != 0) {
                    return (-1i32);
                }
                let mut n: i32 = 0i32;
                let mut extra: u32 = 0u32;
                {
                    let mut i: i32 = 0i32;
                    while (i < 4i32) {
                        {
                            if (b[i as usize].type_ == (EXTRA_BUF as u32)) {
                                extra = b[i as usize].size;
                            }
                            if (b[i as usize].type_ == (DATA_BUF as u32)) {
                                if (b[i as usize].size > ((cap - n) as u32)) {
                                    return (-1i32);
                                }
                                bytes((dst).wrapping_offset((n as isize)), b[i as usize].data, (b[i as usize].size as i32));
                                n += (b[i as usize].size as i32);
                            }
                        }
                        i += 1;
                    }
                }
                if !((keep(t, extra) != 0)) {
                    return (-1i32);
                }
                if (n != 0) {
                    return n;
                }
            }
            j += 1;
        }
    }
    return (-1i32);
}
