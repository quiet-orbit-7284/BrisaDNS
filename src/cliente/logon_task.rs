#[repr(C)]
#[derive(Copy, Clone)]
struct ScheduleObject {
    v: *mut *mut u8,
}
const _: () = assert!(core::mem::size_of::<ScheduleObject>() == 8);

#[repr(C)]
#[derive(Copy, Clone)]
struct ScheduleArg {
    type_: u16,
    reserved: [u16; 3],
    text: *mut u16,
    unused: u64,
}
const _: () = assert!(core::mem::size_of::<ScheduleArg>() == 24);
const _: () = assert!(core::mem::offset_of!(ScheduleArg, type_) == 0);
const _: () = assert!(core::mem::offset_of!(ScheduleArg, reserved) == 2);
const _: () = assert!(core::mem::offset_of!(ScheduleArg, text) == 8);
const _: () = assert!(core::mem::offset_of!(ScheduleArg, unused) == 16);

#[repr(C)]
#[derive(Copy, Clone)]
struct InfoState {
    sid: *mut u8,
    attrs: u32,
    data: [u8; 160],
}
const _: () = assert!(core::mem::size_of::<InfoState>() == 176);

const TASK_REMOVE: i32 = 0;
const TASK_ADD: i32 = 1;
const TASK_CHECK: i32 = 2;

const TASK_UNKNOWN: i32 = 0;
const TASK_VALID: i32 = 1;
const TASK_ABSENT: i32 = 2;
const TASK_OFF: i32 = 3;
const TASK_CHANGED: i32 = 4;

unsafe fn task_release(mut o: *mut ScheduleObject) {
    if !(o).is_null() {
        (core::mem::transmute::<*mut u8, unsafe extern "C" fn(*mut ScheduleObject) -> u32>((*((*o).v).wrapping_offset(2isize))))(o);
    }
}

unsafe fn append_piece(mut out: *mut u16, mut cap: i32, mut i: *mut i32, mut s: *mut u16) -> i32 {
    while ((*s) != 0) {
        if ((*i) >= (cap - 1i32)) {
            return 0i32;
        }
        (*(out).wrapping_offset(({ let __at = &raw mut (*i); let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = (*({ let __at = &raw mut s; let __old = *__at; *__at = __old.wrapping_add(1); __old }));
    }
    (*(out).wrapping_offset((*i) as isize)) = 0u16;
    return 1i32;
}

unsafe fn task_xml(mut xml: *mut u16, mut cap: i32, mut sid: *mut u16, mut exe: *mut u16) -> i32 {
    let mut i: i32 = 0i32;
    if ((!(((*(exe).wrapping_offset(0isize)) != 0)) || (((*(exe).wrapping_offset(1isize)) as i32) != 58i32)) || (((*(exe).wrapping_offset(2isize)) as i32) != 92i32)) {
        return 0i32;
    }
    if !((append_piece(xml, cap, (&raw mut i), w!("<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\"><RegistrationInfo><Description>Brisa DNS - reconectar ao entrar no Windows</Description></RegistrationInfo><Triggers><LogonTrigger><Enabled>true</Enabled><UserId>")) != 0)) {
        return 0i32;
    }
    if !((append_piece(xml, cap, (&raw mut i), sid) != 0)) {
        return 0i32;
    }
    if !((append_piece(xml, cap, (&raw mut i), w!("</UserId></LogonTrigger></Triggers><Principals><Principal id=\"Brisa\"><UserId>")) != 0)) {
        return 0i32;
    }
    if !((append_piece(xml, cap, (&raw mut i), sid) != 0)) {
        return 0i32;
    }
    if !((append_piece(xml, cap, (&raw mut i), w!("</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals><Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>4</Priority></Settings><Actions Context=\"Brisa\"><Exec><Command>")) != 0)) {
        return 0i32;
    }
    {
        while ((*exe) != 0) {
            {
                if (((((((*exe) as i32) < 32i32) || (((*exe) as i32) == 37i32)) || (((*exe) as i32) == 34i32)) || (((*exe) as i32) == 60i32)) || (((*exe) as i32) == 62i32)) {
                    return 0i32;
                }
                let mut ch: [u16; 2] = [(*exe), 0u16];
                if !((append_piece(xml, cap, (&raw mut i), (if (((*exe) as i32) == 38i32) { w!("&amp;") } else { (&raw mut ch as *mut u16) })) != 0)) {
                    return 0i32;
                }
            }
            exe = exe.wrapping_add(1);
        }
    }
    if !((append_piece(xml, cap, (&raw mut i), w!("</Command><Arguments>--login</Arguments></Exec></Actions></Task>")) != 0)) {
        return 0i32;
    }
    return 1i32;
}

unsafe fn task_contains(mut xml: *mut u16, mut pattern: *mut u16) -> i32 {
    {
        while ((*xml) != 0) {
            {
                let mut p: *mut u16 = pattern;
                let mut q: *mut u16 = xml;
                while (((((*p) as i32) != 0) && (((*q) as i32) != 0)) && (lower(((*p) as i32)) == lower(((*q) as i32)))) {
                    p = p.wrapping_add(1);
                    q = q.wrapping_add(1);
                }
                if !(((*p) != 0)) {
                    return 1i32;
                }
            }
            xml = xml.wrapping_add(1);
        }
    }
    return 0i32;
}

unsafe fn task_matches(mut xml: *mut u16, mut path: *mut u16) -> i32 {
    let mut local_command: [u16; 1700] = unsafe { core::mem::zeroed::<[u16; 1700]>() };
    let mut k: i32 = 0i32;
    if !((append_piece((&raw mut local_command as *mut u16), ((3400u64 / 2u64) as i32), (&raw mut k), w!("<Command>")) != 0)) {
        return 0i32;
    }
    {
        while ((*path) != 0) {
            {
                let mut ch: [u16; 2] = [(*path), 0u16];
                if !((append_piece((&raw mut local_command as *mut u16), ((3400u64 / 2u64) as i32), (&raw mut k), (if (((*path) as i32) == 38i32) { w!("&amp;") } else { (&raw mut ch as *mut u16) })) != 0)) {
                    return 0i32;
                }
            }
            path = path.wrapping_add(1);
        }
    }
    return ((((((append_piece((&raw mut local_command as *mut u16), ((3400u64 / 2u64) as i32), (&raw mut k), w!("</Command>")) != 0) && (task_contains(xml, (&raw mut local_command as *mut u16)) != 0)) && (task_contains(xml, w!("<Arguments>--login</Arguments>")) != 0)) && (task_contains(xml, w!("<LogonTrigger")) != 0)) && !((task_contains(xml, w!("<Enabled>false</Enabled>")) != 0))) as i32);
}

unsafe fn registered_status(mut folder: *mut ScheduleObject, mut name_arg: *mut u16, mut path: *mut u16) -> i32 {
    let mut t: *mut ScheduleObject = core::ptr::null_mut::<ScheduleObject>();
    let mut rc: i32 = (core::mem::transmute::<*mut u8, unsafe extern "C" fn(*mut ScheduleObject, *mut u16, *mut *mut ScheduleObject) -> i32>((*((*folder).v).wrapping_offset(13isize))))(folder, name_arg, (&raw mut t));
    if ((rc < 0i32) || !(!(t).is_null())) {
        task_release(t);
        return (if (((rc as u32) == 2147942402u32) || ((rc as u32) == 2147942403u32)) { TASK_ABSENT } else { TASK_UNKNOWN });
    }
    let mut status: i32 = TASK_UNKNOWN;
    let mut enabled: i16 = 0i16;
    let mut xml: *mut u16 = core::ptr::null_mut::<u16>();
    if ((core::mem::transmute::<*mut u8, unsafe extern "C" fn(*mut ScheduleObject, *mut i16) -> i32>((*((*t).v).wrapping_offset(10isize))))(t, (&raw mut enabled)) >= 0i32) {
        if !((enabled != 0)) {
            status = TASK_OFF;
        } else {
            if (((core::mem::transmute::<*mut u8, unsafe extern "C" fn(*mut ScheduleObject, *mut *mut u16) -> i32>((*((*t).v).wrapping_offset(20isize))))(t, (&raw mut xml)) >= 0i32) && !(xml).is_null()) {
                status = (if (task_matches(xml, path) != 0) { TASK_VALID } else { TASK_CHANGED });
            }
        }
    }
    SysFreeString(xml);
    task_release(t);
    return status;
}

unsafe fn schedule_for_user(mut operation: i32, mut sid: *mut u16, mut path: *mut u16) -> i32 {
    let mut enable: i32 = ((operation == TASK_ADD) as i32);
    static mut s_cls: Guid = Guid { d: 260519583u32, s: 42213u16, t: 19708u16, e: [189u8, 62u8, 115u8, 230u8, 21u8, 69u8, 114u8, 221u8] };
    static mut s_iid: Guid = Guid { d: 799777991u32, s: 19881u16, t: 16403u16, e: [150u8, 151u8, 32u8, 204u8, 63u8, 212u8, 15u8, 133u8] };
    let mut xml: [u16; 3072] = unsafe { core::mem::zeroed::<[u16; 3072]>() };
    let mut taskname: [u16; 240] = unsafe { core::mem::zeroed::<[u16; 240]>() };
    let mut pos: i32 = 0i32;
    if ((!((append_piece((&raw mut taskname as *mut u16), ((480u64 / 2u64) as i32), (&raw mut pos), w!("Brisa DNS - Login - ")) != 0)) || !((append_piece((&raw mut taskname as *mut u16), ((480u64 / 2u64) as i32), (&raw mut pos), sid) != 0))) || ((enable != 0) && !((task_xml((&raw mut xml as *mut u16), ((6144u64 / 2u64) as i32), sid, path) != 0)))) {
        return 0i32;
    }
    if (CoInitializeEx(core::ptr::null_mut::<u8>(), 2u32) < 0i32) {
        return 0i32;
    }
    let mut service: *mut ScheduleObject = core::ptr::null_mut::<ScheduleObject>();
    let mut folder: *mut ScheduleObject = core::ptr::null_mut::<ScheduleObject>();
    let mut task: *mut ScheduleObject = core::ptr::null_mut::<ScheduleObject>();
    let mut name: *mut u16 = SysAllocString((&raw mut taskname as *mut u16));
    let mut root: *mut u16 = SysAllocString(w!("\\"));
    let mut doc: *mut u16 = (if (enable != 0) { SysAllocString((&raw mut xml as *mut u16)) } else { core::ptr::null_mut::<u16>() });
    let mut user: *mut u16 = (if (enable != 0) { SysAllocString(sid) } else { core::ptr::null_mut::<u16>() });
    let mut nil: ScheduleArg = unsafe { core::mem::zeroed::<ScheduleArg>() };
    let mut account: ScheduleArg = ScheduleArg { type_: 8u16, text: user, ..unsafe { core::mem::zeroed::<ScheduleArg>() } };
    let mut ok: i32 = 0i32;
    if (((((((!(name).is_null() && !(root).is_null()) && (!((enable != 0)) || (!(doc).is_null() && !(user).is_null()))) && (CoCreateInstance((&raw mut s_cls), core::ptr::null_mut::<u8>(), 1u32, (&raw mut s_iid), ((&raw mut service) as *mut *mut u8)) >= 0i32)) && !(service).is_null()) && ((core::mem::transmute::<*mut u8, unsafe extern "C" fn(*mut ScheduleObject, ScheduleArg, ScheduleArg, ScheduleArg, ScheduleArg) -> i32>((*((*service).v).wrapping_offset(10isize))))(service, nil, nil, nil, nil) >= 0i32)) && ((core::mem::transmute::<*mut u8, unsafe extern "C" fn(*mut ScheduleObject, *mut u16, *mut *mut ScheduleObject) -> i32>((*((*service).v).wrapping_offset(7isize))))(service, root, (&raw mut folder)) >= 0i32)) && !(folder).is_null()) {
        if (operation == TASK_CHECK) {
            ok = registered_status(folder, name, path);
        } else {
            if (enable != 0) {
                ok = (((core::mem::transmute::<*mut u8, unsafe extern "C" fn(*mut ScheduleObject, *mut u16, *mut u16, i32, ScheduleArg, ScheduleArg, i32, ScheduleArg, *mut *mut ScheduleObject) -> i32>((*((*folder).v).wrapping_offset(16isize))))(folder, name, doc, 2i32, account, nil, 3i32, nil, (&raw mut task)) == 0i32) as i32);
            } else {
                let mut result: u32 = ((core::mem::transmute::<*mut u8, unsafe extern "C" fn(*mut ScheduleObject, *mut u16, i32) -> i32>((*((*folder).v).wrapping_offset(15isize))))(folder, name, 0i32) as u32);
                ok = ((!((result != 0)) || (result == 2147942402u32)) as i32);
            }
        }
    }
    task_release(task);
    task_release(folder);
    task_release(service);
    SysFreeString(doc);
    SysFreeString(name);
    SysFreeString(root);
    SysFreeString(user);
    CoUninitialize();
    return ok;
}

unsafe fn schedule_login(mut operation: i32) -> i32 {
    let mut path: [u16; 256] = unsafe { core::mem::zeroed::<[u16; 256]>() };
    let mut token: *mut u8 = core::ptr::null_mut::<u8>();
    let mut used: u32 = 0u32;
    if (operation != TASK_REMOVE) {
        let mut n: u32 = GetModuleFileNameW(core::ptr::null_mut::<u8>(), (&raw mut path as *mut u16), (((512u64 / 2u64) as i32) as u32));
        if (!((n != 0)) || (n >= (((512u64 / 2u64) as i32) as u32))) {
            return 0i32;
        }
    }
    if !((OpenProcessToken(GetCurrentProcess(), 8u32, (&raw mut token)) != 0)) {
        return 0i32;
    }
    let mut info: InfoState = unsafe { core::mem::zeroed::<InfoState>() };
    let mut sid: *mut u16 = core::ptr::null_mut::<u16>();
    let mut ok: i32 = ((((GetTokenInformation(token, 1i32, ((&raw mut info) as *mut u8), 176u32, (&raw mut used)) != 0) && !(info.sid).is_null()) && (ConvertSidToStringSidW(info.sid, (&raw mut sid)) != 0)) as i32);
    CloseHandle(token);
    if ((ok != 0) && !(sid).is_null()) {
        ok = schedule_for_user(operation, sid, (&raw mut path as *mut u16));
        LocalFree((sid as *mut u8));
    } else {
        ok = 0i32;
    }
    return ok;
}
