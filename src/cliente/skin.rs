#[repr(C)]
#[derive(Copy, Clone)]
struct DibHeader {
    size: u32,
    w: i32,
    h: i32,
    planes: u16,
    bits: u16,
    rest: [u32; 6],
}
const _: () = assert!(core::mem::size_of::<DibHeader>() == 40);

// A thread Win32 de desenho é a única dona das imagens descompactadas.
// O endereço retornado é válido até trocar o tema ou liberar as imagens.
#[derive(Default)]
struct CanvasBuffer {
    data: Vec<u8>,
    id: i32,
}

thread_local! {
    static IMAGES: std::cell::RefCell<[CanvasBuffer; 2]> = Default::default();
}
static mut g_hot: [i32; LASTID as usize] = [0; LASTID as usize];
static mut g_isCombo: [i32; LASTID as usize] = [0; LASTID as usize];

fn release_pixels() {
    IMAGES.with(|cache| *cache.borrow_mut() = Default::default());
}

unsafe fn pixels(id: i32, size: u32) -> *mut u8 {
    let index = match (id, size) {
        (201 | 202, 2_104_704) => 0,
        (203, n) if n == IC_COUNT as u32 * 4096 => 1,
        _ => return core::ptr::null_mut(),
    };
    IMAGES.with(|images| {
        let mut images = images.borrow_mut();
        let buf = &mut images[index];
        if buf.id == id { return buf.data.as_mut_ptr() }
        let resource = FindResourceW(g_instance, id as *mut u16, 10usize as *mut u16);
        if resource.is_null() { return core::ptr::null_mut() }
        let len = SizeofResource(g_instance, resource);
        if len == 0 || len >= size { return core::ptr::null_mut() }
        let handle = LoadResource(g_instance, resource);
        if handle.is_null() { return core::ptr::null_mut() }
        let data = LockResource(handle);
        if data.is_null() { return core::ptr::null_mut() }
        let packed = std::slice::from_raw_parts(data, len as usize);
        buf.id = 0;
        if buf.data.is_empty() && buf.data.try_reserve_exact(size as usize).is_err() {
            return core::ptr::null_mut()
        }
        buf.data.resize(size as usize, 0);
        if brisa_core::unpack(packed, &mut buf.data).is_none() {
            return core::ptr::null_mut()
        }
        buf.id = id;
        buf.data.as_mut_ptr()
    })
}

unsafe fn bitmap(mut dc: *mut u8, mut box_: Rect, mut bits: *mut u8, mut width: i32, mut height: i32, mut depth: i32) {
    let mut h: DibHeader = DibHeader { size: 40u32, w: width, h: (-height), planes: 1u16, bits: (depth as u16), ..unsafe { core::mem::zeroed::<DibHeader>() } };
    let mut old: i32 = SetStretchBltMode(dc, 4i32);
    SetBrushOrgEx(dc, 0i32, 0i32, core::ptr::null_mut::<Point>());
    StretchDIBits(dc, box_.l, box_.t, (box_.r - box_.l), (box_.b - box_.t), 0i32, 0i32, width, height, bits, ((&raw mut h) as *mut u8), 0u32, 13369376u32);
    SetStretchBltMode(dc, old);
}

unsafe fn landscape(mut dc: *mut u8) {
    let mut src: *mut u8 = pixels(((201u32 + g_options.dark) as i32), (((1624i32 * 432i32) * 3i32) as u32));
    let mut box_: Rect = rect(236i32, 84i32, 812i32, 216i32);
    if !(src).is_null() {
        bitmap(dc, box_, src, 1624i32, 432i32, 24i32);
    } else {
        shape(dc, box_, 40i32, (cor_hero() as u32), (cor_hero() as u32));
    }
}

unsafe fn blend(mut a: u32, mut b: u32, mut alpha: i32) -> u32 {
    let mut out: u32 = 0u32;
    {
        let mut i: i32 = 0i32;
        while (i < 24i32) {
            out |= (((((((a >> i) & 255u32) * ((255i32 - alpha) as u32)) + (((b >> i) & 255u32) * (alpha as u32))) + 127u32) / 255u32) << i);
            i += 8i32;
        }
    }
    return out;
}

unsafe fn draw_glyph(mut dc: *mut u8, mut icon: i32, mut x: i32, mut y: i32, mut side: i32, mut fore: u32, mut back: u32) {
    let mut all: *mut u8 = pixels(203i32, ((IC_COUNT * 4096i32) as u32));
    if ((!(!(all).is_null()) || (icon < 0i32)) || (icon >= IC_COUNT)) {
        return ;
    }
    let mut mask: *mut u8 = (all).wrapping_offset(((icon * 4096i32) as isize));
    let mut frame: [u32; 4096] = unsafe { core::mem::zeroed::<[u32; 4096]>() };
    let mut lut: [u32; 256] = unsafe { core::mem::zeroed::<[u32; 256]>() };
    {
        let mut i: i32 = 0i32;
        while (i < 256i32) {
            {
                let mut c: u32 = blend(back, fore, i);
                lut[i as usize] = ((((c & 255u32) << 16i32) | (c & 65280u32)) | ((c >> 16i32) & 255u32));
            }
            i += 1;
        }
    }
    {
        let mut i: i32 = 0i32;
        while (i < 4096i32) {
            frame[i as usize] = lut[(*(mask).wrapping_offset(i as isize)) as usize];
            i += 1;
        }
    }
    bitmap(dc, Rect { l: x, t: y, r: (x + side), b: (y + side) }, ((&raw mut frame as *mut u32) as *mut u8), 64i32, 64i32, 32i32);
}

unsafe fn symbol(mut dc: *mut u8, mut which: i32, mut x: i32, mut y: i32, mut size_arg: i32, mut color: u32, mut back: u32) {
    draw_glyph(dc, which, (g_ox + px(x)), (g_oy + px(y)), px(size_arg), color, back);
}

unsafe fn badge(mut dc: *mut u8, mut x: i32, mut y: i32, mut icon: i32, mut color: u32, mut back: u32) {
    shape(dc, rect(x, y, 38i32, 38i32), 22i32, back, back);
    symbol(dc, icon, (x + 9i32), (y + 9i32), 20i32, color, back);
}

unsafe fn field(mut dc: *mut u8, mut x: i32, mut y: i32, mut w: i32) {
    shape(dc, rect(x, y, w, 39i32), 16i32, (cor_paper() as u32), (cor_field() as u32));
}

unsafe fn size_combo(mut id: i32) {
    SendMessageW(g_ctrl[id as usize], 339u32, 0u64, (px(27i32) as i64));
    SendMessageW(g_ctrl[id as usize], 339u32, ((-1i32) as u64), (px(31i32) as i64));
    if ((id == ADAPTER) || (id == LAN)) {
        SendMessageW(g_ctrl[id as usize], 352u32, (px(450i32) as u64), 0i64);
    }
}

unsafe fn combo_face(mut win: *mut u8, mut id: i32, mut dc: *mut u8, mut r: Rect) {
    let mut text: [u16; 300] = unsafe { core::mem::zeroed::<[u16; 300]>() };
    GetWindowTextW(win, (&raw mut text as *mut u16), ((600u64 / 2u64) as i32));
    let mut dis: i32 = (!((IsWindowEnabled(win) != 0)) as i32);
    let mut focus: i32 = ((GetFocus() == win) as i32);
    let mut back: u32 = ((if (dis != 0) { cor_bg() } else { cor_paper() }) as u32);
    fillbox(dc, r, (cor_paper() as u32));
    shape(dc, r, 16i32, back, ((if ((focus != 0) || (g_hot[id as usize] != 0)) { cor_green() } else { cor_field() }) as u32));
    draw_glyph(dc, IC_DOWN, (r.r - px(27i32)), ((r.b - px(15i32)) / 2i32), px(15i32), (cor_sub() as u32), back);
    r.l += px(12i32);
    r.r -= px(32i32);
    label(dc, r, 7i32, ((if ((dis != 0) || !((text[0usize] != 0))) { cor_sub() } else { cor_ink() }) as u32), (if (((*(&raw mut text as *mut u16)) as i32) != 0) { (&raw mut text as *mut u16) } else { (if (id == LAN) { w!("Selecione o Wi-Fi ou Ethernet") } else { (if (id == ADAPTER) { w!("Selecione o adaptador") } else { w!("Selecione") }) }) }), 0i32);
}

unsafe extern "C" fn component(mut win: *mut u8, mut msg: u32, mut wp: u64, mut lp: i64, mut id: u64, mut data: u64) -> i64 {
    let _ = data;
    if (msg == 130u32) {
        RemoveWindowSubclass(win, (component as *const () as *mut u8), id);
        return DefSubclassProc(win, msg, wp, lp);
    }
    if ((msg == 512u32) && !((g_hot[id as usize] != 0))) {
        let mut t: Tracking = Tracking { size: 24u32, flags: 2u32, win: win, time: 0u32 };
        if (TrackMouseEvent((&raw mut t)) != 0) {
            g_hot[id as usize] = 1i32;
            InvalidateRect(win, core::ptr::null_mut::<Rect>(), 0i32);
        }
    } else {
        if (((msg == 675u32) || (msg == 24u32)) || (msg == 10u32)) {
            if (g_hot[id as usize] != 0) {
                g_hot[id as usize] = 0i32;
                InvalidateRect(win, core::ptr::null_mut::<Rect>(), 0i32);
            }
        } else {
            if (((msg == 32u32) && (IsWindowEnabled(win) != 0)) && !((g_isCombo[id as usize] != 0))) {
                SetCursor(LoadCursorW(core::ptr::null_mut::<u8>(), (32649u64 as usize as *mut u16)));
                return 1i64;
            }
        }
    }
    if (g_isCombo[id as usize] != 0) {
        if (msg == 20u32) {
            return 1i64;
        }
        if ((msg == 15u32) || (msg == 792u32)) {
            let mut ps: Paint = unsafe { core::mem::zeroed::<Paint>() };
            let mut r: Rect = unsafe { core::mem::zeroed::<Rect>() };
            GetClientRect(win, (&raw mut r));
            let mut dc: *mut u8 = (if (msg == 15u32) { BeginPaint(win, (&raw mut ps)) } else { (wp as usize as *mut u8) });
            if !(dc).is_null() {
                combo_face(win, (id as i32), dc, r);
            }
            if (msg == 15u32) {
                EndPaint(win, (&raw mut ps));
            }
            return 0i64;
        }
        if (((((msg == 7u32) || (msg == 8u32)) || (msg == 334u32)) || (msg == 331u32)) || (msg == 335u32)) {
            let mut ret: i64 = DefSubclassProc(win, msg, wp, lp);
            InvalidateRect(win, core::ptr::null_mut::<Rect>(), 0i32);
            return ret;
        }
    }
    return DefSubclassProc(win, msg, wp, lp);
}
