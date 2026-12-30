#[repr(C)]
#[derive(Copy, Clone)]
struct WfpDisplay {
    name: *mut u16,
    description: *mut u16,
}
const _: () = assert!(core::mem::size_of::<WfpDisplay>() == 16);

#[repr(C)]
#[derive(Copy, Clone)]
struct WfpSession {
    key: Guid,
    label: WfpDisplay,
    flags: u32,
    timeout: u32,
    pid: u32,
    sid: *mut u8,
    username: *mut u16,
    kernel: i32,
}
const _: () = assert!(core::mem::size_of::<WfpSession>() == 72);

#[repr(C)]
#[derive(Copy, Clone)]
struct WfpLayer {
    key: Guid,
    label: WfpDisplay,
    flags: u32,
    provider: *mut Guid,
    data: Blob,
    weight: u16,
}
const _: () = assert!(core::mem::size_of::<WfpLayer>() == 72);

#[repr(C)]
#[derive(Copy, Clone)]
struct FValue {
    type_: u32,
    value: ValueState,
}
const _: () = assert!(core::mem::size_of::<FValue>() == 16);

#[repr(C)]
#[derive(Copy, Clone)]
union ValueState {
    number: u32,
    ptr: *mut u8,
}
const _: () = assert!(core::mem::size_of::<ValueState>() == 8);

#[repr(C)]
#[derive(Copy, Clone)]
struct FCondition {
    field: Guid,
    op: u32,
    v: FValue,
}
const _: () = assert!(core::mem::size_of::<FCondition>() == 40);

#[repr(C)]
#[derive(Copy, Clone)]
struct WfpFilter {
    key: Guid,
    label: WfpDisplay,
    flags: u32,
    provider: *mut Guid,
    data: Blob,
    layer: Guid,
    sub: Guid,
    weight: FValue,
    count: u32,
    conditions: *mut FCondition,
    action: ActionState,
    ctx: CtxState,
    reserved: *mut Guid,
    id: u64,
    effective: FValue,
}
const _: () = assert!(core::mem::size_of::<WfpFilter>() == 200);

#[repr(C)]
#[derive(Copy, Clone)]
struct ActionState {
    type_: u32,
    key: Guid,
}
const _: () = assert!(core::mem::size_of::<ActionState>() == 20);

#[repr(C)]
#[derive(Copy, Clone)]
union CtxState {
    context: u64,
    contextId: Guid,
}
const _: () = assert!(core::mem::size_of::<CtxState>() == 16);

#[repr(C)]
#[derive(Copy, Clone)]
struct Shield {
    engine: *mut u8,
    ids: [u64; 128],
    n: u32,
}
const _: () = assert!(core::mem::size_of::<Shield>() == 1040);

#[repr(C)]
#[derive(Copy, Clone)]
struct GlobalState {
    address: [u8; 16],
    bits: u8,
}
const _: () = assert!(core::mem::size_of::<GlobalState>() == 17);

static mut g_connectLayer: [Guid; 2] = [Guid { d: 3280820177u32, s: 1447u16, t: 19507u16, e: [144u8, 79u8, 127u8, 188u8, 238u8, 230u8, 14u8, 130u8] }, Guid { d: 1248999739u32, s: 12703u16, t: 17596u16, e: [132u8, 195u8, 186u8, 84u8, 220u8, 179u8, 182u8, 180u8] }];

static mut g_ipProtocol: Guid = Guid { d: 963768107u32, s: 25150u16, t: 20378u16, e: [140u8, 177u8, 110u8, 121u8, 184u8, 6u8, 185u8, 167u8] };

static mut g_remotePort: Guid = Guid { d: 3277480013u32, s: 53803u16, t: 19994u16, e: [145u8, 180u8, 104u8, 246u8, 116u8, 238u8, 103u8, 75u8] };

static mut g_connectionFlags: Guid = Guid { d: 1663885883u32, s: 20839u16, t: 17244u16, e: [134u8, 215u8, 233u8, 3u8, 104u8, 74u8, 168u8, 12u8] };

static mut g_appId: Guid = Guid { d: 3616415367u32, s: 34372u16, t: 20133u16, e: [148u8, 55u8, 216u8, 9u8, 236u8, 239u8, 201u8, 113u8] };

static mut g_localInterface: Guid = Guid { d: 1289103945u32, s: 22979u16, t: 18793u16, e: [183u8, 243u8, 189u8, 165u8, 211u8, 40u8, 144u8, 164u8] };

static mut g_remoteAddress: Guid = Guid { d: 2989862554u32, s: 7524u16, t: 18872u16, e: [164u8, 76u8, 95u8, 243u8, 217u8, 9u8, 80u8, 69u8] };

static mut g_brisaLayer: Guid = Guid { d: 240972456u32, s: 31320u16, t: 18725u16, e: [135u8, 155u8, 240u8, 7u8, 73u8, 145u8, 90u8, 201u8] };

unsafe fn add_block(mut s: *mut Shield, mut family: i32, mut name_arg: *mut u16, mut parts: *mut FCondition, mut n: u32) -> i32 {
    let mut f: WfpFilter = WfpFilter { label: WfpDisplay { name: name_arg, description: w!("Brisa DNS | sessão temporária") }, layer: g_connectLayer[family as usize], sub: g_brisaLayer, count: n, conditions: parts, action: ActionState { type_: 4097u32, ..unsafe { core::mem::zeroed::<ActionState>() } }, ..unsafe { core::mem::zeroed::<WfpFilter>() } };
    if (((*s).n >= (((1024u64 / 8u64) as i32) as u32)) || (FwpmFilterAdd0((*s).engine, ((&raw mut f) as *mut u8), core::ptr::null_mut::<u8>(), (&raw mut (*s).ids[(*s).n as usize])) != 0)) {
        return 0i32;
    }
    ({ let __at = &raw mut (*s).n; let __old = *__at; *__at = __old.wrapping_add(1); __old });
    return 1i32;
}

unsafe fn number_condition(mut field: Guid, mut op: u32, mut type_: u32, mut value: u32) -> FCondition {
    return FCondition { field: field, op: op, v: FValue { type_: type_, value: ValueState { number: value } } };
}

unsafe fn pointer_condition(mut field: Guid, mut op: u32, mut type_: u32, mut value: *mut u8) -> FCondition {
    return FCondition { field: field, op: op, v: FValue { type_: type_, value: ValueState { ptr: value } } };
}

static mut g_edgeEnabled: i32 = 0;

static mut g_edgeFound: i32 = 0;

unsafe fn edge_path(mut out: *mut u16) -> i32 {
    let mut dirs: [i32; 2] = [42i32, 38i32];
    let mut tail: [u16; 39] = utf16::<39>("\\Microsoft\\Edge\\Application\\msedge.exe");
    {
        let mut i: i32 = 0i32;
        while (i < ((8u64 / 4u64) as i32)) {
            {
                let mut base: [u16; 260] = unsafe { core::mem::zeroed::<[u16; 260]>() };
                if (((SHGetFolderPathW(core::ptr::null_mut::<u8>(), dirs[i as usize], core::ptr::null_mut::<u8>(), 0u32, (&raw mut base as *mut u16)) != 0i32) || !((base[0usize] != 0))) || ((base[259usize] as i32) != 0)) {
                    i += 1;
                    continue;
                }
                let mut k: i32 = 0i32;
                while (base[k as usize] != 0) {
                    (*(out).wrapping_offset(k as isize)) = base[k as usize];
                    k += 1;
                }
                wcopy((out).wrapping_offset((k as isize)), (320i32 - k), (&raw mut tail as *mut u16));
                if !(((GetFileAttributesW(out) & 1040u32) != 0)) {
                    return 1i32;
                }
            }
            i += 1;
        }
    }
    return 0i32;
}

unsafe fn doh_rule(mut s: *mut Shield, mut family: i32, mut d: *mut FCondition, mut edge: *mut Blob, mut mode_arg: u32, mut luid: u64) -> i32 {
    if !((add_block(s, family, w!("Brisa DNS | DoH conhecido"), d, 3u32) != 0)) {
        return 0i32;
    }
    if !(!(edge).is_null()) {
        return 1i32;
    }
    let mut vpn: i32 = ((mode_arg >= (VPN_FULL as u32)) as i32);
    if ((vpn != 0) && ((family != 0) || !((luid != 0)))) {
        return 0i32;
    }
    let mut match_: [FCondition; 5] = [(*(d).wrapping_offset(0isize)), pointer_condition(g_appId, 0u32, 12u32, (edge as *mut u8)), (*(d).wrapping_offset(2isize)), number_condition(g_ipProtocol, 0u32, 1u32, 6u32), pointer_condition(g_localInterface, 0u32, 4u32, ((&raw mut luid) as *mut u8))];
    let mut f: WfpFilter = WfpFilter { label: WfpDisplay { name: w!("Brisa DNS | Microsoft Edge"), description: w!("DNS próprio do Edge na porta 443") }, layer: g_connectLayer[family as usize], sub: g_brisaLayer, weight: FValue { type_: 1u32, value: ValueState { number: 1u32 } }, count: ((if (vpn != 0) { 5i32 } else { 4i32 }) as u32), conditions: (&raw mut match_ as *mut FCondition), action: ActionState { type_: 4098u32, ..unsafe { core::mem::zeroed::<ActionState>() } }, ..unsafe { core::mem::zeroed::<WfpFilter>() } };
    {
        let mut proto: i32 = 0i32;
        while (proto < 2i32) {
            {
                match_[3usize].v.value.number = ((if (proto != 0) { 17i32 } else { 6i32 }) as u32);
                if (((*s).n >= (((1024u64 / 8u64) as i32) as u32)) || (FwpmFilterAdd0((*s).engine, ((&raw mut f) as *mut u8), core::ptr::null_mut::<u8>(), (&raw mut (*s).ids[(*s).n as usize])) != 0)) {
                    return 0i32;
                }
                ({ let __at = &raw mut (*s).n; let __old = *__at; *__at = __old.wrapping_add(1); __old });
            }
            proto += 1;
        }
    }
    return 1i32;
}

unsafe fn install_blocks(mut s: *mut Shield, mut mode_arg: u32, mut luid: u64, mut app: *mut Blob, mut edge: *mut Blob) -> i32 {
    let mut external: FCondition = number_condition(g_connectionFlags, 8u32, 3u32, 1u32);
    {
        let mut f: i32 = 0i32;
        while (f < 2i32) {
            {
                {
                    let mut type_: i32 = 0i32;
                    while (type_ < 2i32) {
                        {
                            let mut port: i32 = 0i32;
                            while (port < 2i32) {
                                {
                                    let mut c: [FCondition; 4] = [external, number_condition(g_ipProtocol, 0u32, 1u32, ((if (type_ != 0) { 17i32 } else { 6i32 }) as u32)), number_condition(g_remotePort, 0u32, 2u32, ((if (port != 0) { 853i32 } else { 53i32 }) as u32)), pointer_condition(g_appId, 10u32, 12u32, (app as *mut u8))];
                                    if !((add_block(s, f, w!("Brisa DNS | saída DNS"), (&raw mut c as *mut FCondition), ((if ((port != 0) && !((type_ != 0))) { 4i32 } else { 3i32 }) as u32)) != 0)) {
                                        return 0i32;
                                    }
                                }
                                port += 1;
                            }
                        }
                        type_ += 1;
                    }
                }
                if (mode_arg >= (VPN_FULL as u32)) {
                    let mut c: [FCondition; 3] = [external, pointer_condition(g_appId, 0u32, 12u32, (app as *mut u8)), pointer_condition(g_localInterface, 10u32, 4u32, ((&raw mut luid) as *mut u8))];
                    if (!((luid != 0)) || !((add_block(s, f, (if (mode_arg == (GAME_SINGLE as u32)) { w!("Brisa DNS | apenas na rede selecionada") } else { w!("Brisa DNS | apenas pelo túnel") }), (&raw mut c as *mut FCondition), 3u32) != 0))) {
                        return 0i32;
                    }
                }
            }
            f += 1;
        }
    }
    static mut s_v4: [u32; 22] = [16843009u32, 16777217u32, 16843010u32, 16777218u32, 16843011u32, 16777219u32, 1586236942u32, 1586237199u32, 1586236943u32, 1586237200u32, 1586237068u32, 1586237069u32, 151587081u32, 2507174000u32, 134744072u32, 134743044u32, 1280049675u32, 1280051723u32, 1280049686u32, 1280051734u32, 760880128u32, 760880640u32];
    static mut s_v6: [[u8; 16]; 10] = [[38u8, 6u8, 71u8, 0u8, 71u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 17u8, 17u8], [38u8, 6u8, 71u8, 0u8, 71u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 16u8, 1u8], [32u8, 1u8, 72u8, 96u8, 72u8, 96u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 136u8, 136u8], [32u8, 1u8, 72u8, 96u8, 72u8, 96u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 136u8, 68u8], [38u8, 32u8, 0u8, 254u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 254u8], [38u8, 32u8, 0u8, 254u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 9u8], [42u8, 16u8, 80u8, 192u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 10u8, 209u8, 0u8, 255u8], [42u8, 16u8, 80u8, 192u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 10u8, 210u8, 0u8, 255u8], [42u8, 7u8, 168u8, 192u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8], [42u8, 7u8, 168u8, 193u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]];
    let mut d: [FCondition; 3] = [number_condition(g_remotePort, 0u32, 2u32, 443u32), pointer_condition(g_appId, 10u32, 12u32, (app as *mut u8)), unsafe { core::mem::zeroed::<FCondition>() }];
    {
        let mut i: i32 = 0i32;
        while (i < ((88u64 / 4u64) as i32)) {
            {
                d[2usize] = number_condition(g_remoteAddress, 0u32, 3u32, s_v4[i as usize]);
                if !((doh_rule(s, 0i32, (&raw mut d as *mut FCondition), edge, mode_arg, luid) != 0)) {
                    return 0i32;
                }
            }
            i += 1;
        }
    }
    if (mode_arg < (VPN_FULL as u32)) {
        {
            let mut i: i32 = 0i32;
            while (i < ((160u64 / 16u64) as i32)) {
                {
                    d[2usize] = pointer_condition(g_remoteAddress, 0u32, 11u32, (&raw mut s_v6[i as usize] as *mut u8));
                    if !((doh_rule(s, 1i32, (&raw mut d as *mut FCondition), edge, mode_arg, luid) != 0)) {
                        return 0i32;
                    }
                }
                i += 1;
            }
        }
    }
    if (mode_arg >= (VPN_FULL as u32)) {
        let mut global: GlobalState = GlobalState { address: [32u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], bits: 3u8 };
        let mut c: [FCondition; 2] = [external, pointer_condition(g_remoteAddress, 0u32, 257u32, ((&raw mut global) as *mut u8))];
        if !((add_block(s, 1i32, w!("Brisa DNS | IPv6 público"), (&raw mut c as *mut FCondition), 2u32) != 0)) {
            return 0i32;
        }
    }
    return 1i32;
}

unsafe fn shield_close(mut s: *mut Shield) {
    if !((*s).engine).is_null() {
        FwpmEngineClose0((*s).engine);
    }
    zero((s as *mut u8), 1040i32);
}

unsafe fn shield_start(mut s: *mut Shield, mut mode_arg: u32, mut luid: u64) -> i32 {
    if !((mode_arg != 0)) {
        return 1i32;
    }
    if ((mode_arg > (VPN_SPLIT as u32)) && (mode_arg != (GAME_SINGLE as u32))) {
        return 0i32;
    }
    let mut session: WfpSession = WfpSession { label: WfpDisplay { name: w!("Brisa DNS"), description: w!("Proteção da sessão") }, flags: 1u32, timeout: 4000u32, ..unsafe { core::mem::zeroed::<WfpSession>() } };
    let mut layer: WfpLayer = WfpLayer { key: g_brisaLayer, label: WfpDisplay { name: w!("Brisa DNS"), description: w!("Bloqueios temporários") }, weight: 28672u16, ..unsafe { core::mem::zeroed::<WfpLayer>() } };
    let mut path: [u16; 1024] = unsafe { core::mem::zeroed::<[u16; 1024]>() };
    let mut app: *mut Blob = core::ptr::null_mut::<Blob>();
    let mut n: u32 = GetModuleFileNameW(core::ptr::null_mut::<u8>(), (&raw mut path as *mut u16), (((2048u64 / 2u64) as i32) as u32));
    if ((!((n != 0)) || (n >= (((2048u64 / 2u64) as i32) as u32))) || (FwpmGetAppIdFromFileName0((&raw mut path as *mut u16), (&raw mut app)) != 0)) {
        return 0i32;
    }
    let mut edge: *mut Blob = core::ptr::null_mut::<Blob>();
    let mut browser: [u16; 320] = unsafe { core::mem::zeroed::<[u16; 320]>() };
    if ((g_edgeEnabled != 0) && ((((!((edge_path((&raw mut browser as *mut u16)) != 0)) || (FwpmGetAppIdFromFileName0((&raw mut browser as *mut u16), (&raw mut edge)) != 0)) || !(!(edge).is_null())) || !(((*edge).n != 0))) || !(!((*edge).ptr).is_null()))) {
        if !(edge).is_null() {
            FwpmFreeMemory0(((&raw mut edge) as *mut *mut u8));
        }
        FwpmFreeMemory0(((&raw mut app) as *mut *mut u8));
        return 0i32;
    }
    let mut ok: i32 = 0i32;
    if (!((FwpmEngineOpen0(core::ptr::null_mut::<u16>(), 10u32, core::ptr::null_mut::<u8>(), ((&raw mut session) as *mut u8), (&raw mut (*s).engine)) != 0)) && !((FwpmTransactionBegin0((*s).engine, 0u32) != 0))) {
        ok = (((!((FwpmSubLayerAdd0((*s).engine, ((&raw mut layer) as *mut u8), core::ptr::null_mut::<u8>()) != 0)) && (install_blocks(s, mode_arg, luid, app, edge) != 0)) && !((FwpmTransactionCommit0((*s).engine) != 0))) as i32);
        if !((ok != 0)) {
            FwpmTransactionAbort0((*s).engine);
        }
    }
    FwpmFreeMemory0(((&raw mut app) as *mut *mut u8));
    if !(edge).is_null() {
        FwpmFreeMemory0(((&raw mut edge) as *mut *mut u8));
    }
    if !((ok != 0)) {
        shield_close(s);
    }
    return ok;
}

unsafe fn shield_intact(mut s: *mut Shield) -> i32 {
    {
        let mut i: u32 = 0u32;
        while (i < (*s).n) {
            {
                let mut item: *mut u8 = core::ptr::null_mut::<u8>();
                if ((FwpmFilterGetById0((*s).engine, (*s).ids[i as usize], (&raw mut item)) != 0) || !(!(item).is_null())) {
                    return 0i32;
                }
                FwpmFreeMemory0((&raw mut item));
            }
            i += 1;
        }
    }
    return 1i32;
}
