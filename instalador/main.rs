//! Instalação por usuário. Os diálogos e o destino são os mesmos do Brisa 0.22.
//! Os mutexes ficam abertos até a saída para cobrir a substituição e o atalho.
#![cfg_attr(windows, windows_subsystem = "windows")]
#![allow(non_snake_case)]
use std::ptr::null_mut;
use std::ffi::c_void;

type H = *mut c_void;
type W = *const u16;
const HKLM: H = 0x80000002u32 as i32 as isize as H;
const HKCU: H = 0x80000001u32 as i32 as isize as H;
const KEY: &str = r"Software\BrisaDNS";
const APP: &str = "Brisa DNS";
const YES: i32 = 6;
const NO: i32 = 7;

#[repr(C)]
struct Guid(u32,u16,u16,[u8;8]);
#[repr(C)]
struct Com(*const *const c_void);

#[cfg_attr(windows,link(name="kernel32"))]
extern "system" {
    fn GetLastError() -> u32;
    fn CreateMutexW(attr:H,owned:i32,name:W) -> H;
    fn GetModuleHandleW(name:W) -> H;
    fn FindResourceW(module:H,id:W,kind:W) -> H;
    fn SizeofResource(module:H,res:H) -> u32;
    fn LoadResource(module:H,res:H) -> H;
    fn LockResource(res:H) -> H;
    fn CreateDirectoryW(path:W,attr:H) -> i32;
    fn GetFileAttributesW(path:W) -> u32;
    fn GetCurrentProcessId() -> u32;
    fn CreateFileW(path:W,access:u32,share:u32,attr:H,mode:u32,flags:u32,template:H) -> H;
    fn WriteFile(file:H,p:H,n:u32,written:*mut u32,overlap:H) -> i32;
    fn CloseHandle(file:H) -> i32;
    fn FlushFileBuffers(file:H) -> i32;
    fn MoveFileExW(src:W,dst:W,flags:u32) -> i32;
    fn DeleteFileW(path:W) -> i32;
    fn RemoveDirectoryW(path:W) -> i32;
    #[cfg(windows)] fn SetDefaultDllDirectories(flags:u32) -> i32;
}
#[cfg_attr(windows,link(name="user32"))]
extern "system" {
    fn MessageBoxW(parent:H,text:W,title:W,flags:u32) -> i32;
    #[cfg(windows)] fn SetProcessDPIAware() -> i32;
}
#[cfg_attr(windows,link(name="shell32"))]
extern "system" { fn SHGetFolderPathW(parent:H,id:i32,token:H,flags:u32,out:*mut u16) -> i32; }
#[cfg_attr(windows,link(name="advapi32"))]
extern "system" {
    fn RegGetValueW(root:H,key:W,name:W,flags:u32,kind:*mut u32,out:H,n:*mut u32) -> i32;
}
#[cfg_attr(windows,link(name="ole32"))]
extern "system" {
    fn CoInitializeEx(p:H,flags:u32) -> i32;
    fn CoUninitialize();
    fn CoCreateInstance(cls:*const Guid,outer:H,ctx:u32,iid:*const Guid,out:*mut *mut Com) -> i32;
}

fn wide(text:&str) -> Vec<u16> { text.encode_utf16().chain(Some(0)).collect() }
fn read(buf:&[u16]) -> Option<String> {
    let n=buf.iter().position(|&x|x==0)?;
    String::from_utf16(&buf[..n]).ok()
}
fn ask(text:&str,flags:u32) -> i32 {
    unsafe { MessageBoxW(null_mut(),wide(text).as_ptr(),wide("Brisa DNS   /   Instalação").as_ptr(),flags) }
}
fn mutex(name:&str) -> bool {
    let name=wide(name);
    unsafe { !CreateMutexW(null_mut(),1,name.as_ptr()).is_null() && GetLastError()!=183 }
}
fn special(id:i32) -> Option<String> {
    let mut buf=[0;260];
    if unsafe {SHGetFolderPathW(null_mut(),id,null_mut(),0,buf.as_mut_ptr())}!=0 {return None}
    read(&buf).filter(|p|!p.is_empty())
}
fn directory(name:&str) -> bool {
    let p=wide(name);
    unsafe {
        if CreateDirectoryW(p.as_ptr(),null_mut())==0 && GetLastError()!=183 {return false}
        // Aceita apenas uma pasta real, sem redirecionamento por reparse point.
        GetFileAttributesW(p.as_ptr()) & 0x410 == 0x10
    }
}
fn startup(exe:&str) -> bool {
    let wanted=format!("\"{exe}\" --login");
    for (key,name) in [(KEY,"TarefaLogin1"),(r"Software\Microsoft\Windows\CurrentVersion\Run",APP)] {
        let mut buf=[0u16;300];
        let mut bytes=std::mem::size_of_val(&buf) as u32;
        let rc=unsafe {RegGetValueW(HKCU,wide(key).as_ptr(),wide(name).as_ptr(),2,null_mut(),buf.as_mut_ptr().cast(),&mut bytes)};
        if rc==0 && read(&buf).is_some_and(|s|s.eq_ignore_ascii_case(&wanted)) {return true}
    }
    false
}

// A memória de um recurso do módulo principal permanece válida até a saída.
fn payload() -> Option<&'static [u8]> {
    unsafe {
        let module=GetModuleHandleW(std::ptr::null());
        let res=FindResourceW(module,101usize as W,10usize as W);
        if res.is_null() {return None}
        let n=SizeofResource(module,res);
        let data=LoadResource(module,res);
        if data.is_null() || n<64000 {return None}
        let p=LockResource(data);
        if p.is_null(){return None}
        let image=std::slice::from_raw_parts(p.cast(),n as usize);
        image.starts_with(b"MZ").then_some(image)
    }
}
fn unpack(dir:&str,exe:W) -> bool {
    let Some(bytes)=payload() else{return false};
    let temp=wide(&format!(r"{}\{}.tmp",dir,unsafe {GetCurrentProcessId()}));
    unsafe {
        let file=CreateFileW(temp.as_ptr(),0x40000000,0,null_mut(),1,0x80,null_mut());
        if file as isize == -1 {return false}
        let mut n=0;
        let ok=WriteFile(file,bytes.as_ptr() as H,bytes.len() as u32,&mut n,null_mut())!=0 &&
            n as usize==bytes.len() && FlushFileBuffers(file)!=0;
        CloseHandle(file);
        if ok && MoveFileExW(temp.as_ptr(),exe,9)!=0 {return true}
        DeleteFileW(temp.as_ptr());
        false
    }
}

// IShellLinkW e IPersistFile. As duas interfaces têm a mesma base IUnknown.
unsafe fn release(obj:*mut Com) {
    if !obj.is_null() {
        let drop:unsafe extern "system" fn(*mut Com)->u32=std::mem::transmute(*(*obj).0.add(2));
        drop(obj);
    }
}
fn shortcut(exe:W,link:W) -> bool {
    const CLASS:Guid=Guid(0x21401,0,0,[192,0,0,0,0,0,0,70]);
    const SHELL:Guid=Guid(0x214f9,0,0,[192,0,0,0,0,0,0,70]);
    const PERSIST:Guid=Guid(0x10b,0,0,[192,0,0,0,0,0,0,70]);
    unsafe {
        if CoInitializeEx(null_mut(),2)<0 {return false}
        let (mut obj,mut file)=(null_mut::<Com>(),null_mut::<Com>());
        let ok=CoCreateInstance(&CLASS,null_mut(),1,&SHELL,&mut obj)>=0 && !obj.is_null() && {
            let set_path:unsafe extern "system" fn(*mut Com,W)->i32=std::mem::transmute(*(*obj).0.add(20));
            let query:unsafe extern "system" fn(*mut Com,*const Guid,*mut *mut Com)->i32=std::mem::transmute(*(*obj).0);
            set_path(obj,exe)>=0 && query(obj,&PERSIST,&mut file)>=0 && !file.is_null() && {
                let save:unsafe extern "system" fn(*mut Com,W,i32)->i32=std::mem::transmute(*(*file).0.add(6));
                save(file,link,1)>=0
            }
        };
        release(file);
        release(obj);
        CoUninitialize();
        ok
    }
}

fn refuse(message:&str,code:i32) -> i32 {ask(message,48);code}

#[no_mangle]
pub extern "C" fn install() -> i32 {
    if !mutex(r"Local\BrisaDNS.UI.v1") {
        return refuse("Desconecte e feche o Brisa, inclusive na bandeja, antes de continuar.",2)
    }
    if !mutex(r"Global\BrisaDNS.Net.v1") {
        return refuse("Aguarde o Brisa terminar a operação de rede e tente novamente.",2)
    }
    let mut size=0;
    let backup=match unsafe {
        RegGetValueW(HKLM,wide(KEY).as_ptr(),wide("OriginalDNS1").as_ptr(),8,null_mut(),null_mut(),&mut size)
    } {
        0=>true,
        2|3=>false,
        _=>return refuse("Verifique a restauração do DNS antes de instalar ou remover o Brisa.",3),
    };
    let (Some(base),Some(menu))=(special(28),special(2)) else{return 1};
    let programs=format!(r"{base}\Programs");
    let dir=format!(r"{programs}\BrisaDNS");
    let exe=format!(r"{dir}\BrisaDNS.exe");
    let path=wide(&exe);
    let link=wide(&format!(r"{menu}\Brisa DNS.lnk"));
    if path.len()>246 || link.len()>259 {return 1}
    if unsafe {GetFileAttributesW(path.as_ptr())}!=u32::MAX {
        let choice=ask("O Brisa já está instalado para este usuário.\n\nSim    Atualizar ou reparar\nNão    Abrir a opção de remoção\nCancelar    Sair",0x223);
        if choice==NO {
            if backup {return refuse("Existe um backup pendente. Use Restaurar DNS no Brisa antes de remover o aplicativo.",3)}
            if startup(&exe) {return refuse("Abra o Brisa, desative o início com o Windows em Opções e feche o app antes de remover.",4)}
            if ask(&format!("Remover o aplicativo e o atalho do menu Iniciar?\n\n{exe}\n\nAs preferências do usuário serão mantidas."),0x124)!=YES {return 0}
            unsafe {
                if DeleteFileW(path.as_ptr())==0 {return 1}
                if DeleteFileW(link.as_ptr())==0 && GetLastError()!=2 {
                    return refuse("Aplicativo removido. Não foi possível apagar o atalho do menu Iniciar.",5)
                }
                RemoveDirectoryW(wide(&dir).as_ptr());
            }
            ask("Brisa DNS removido. Preferências preservadas.",64);
            return 0
        }
        if choice!=YES {return 0}
    }
    let notice=if backup {"\n\nO backup de DNS pendente será preservado. Abra o Brisa pelo menu Iniciar para retomar a conexão."} else {""};
    if ask(&format!("Instalar o Brisa DNS 0.23 beta para seu usuário e criar um atalho no menu Iniciar?\n\n{exe}\n\nA instalação mantém o DNS e a inicialização do Windows como estão.{notice}"),0x124)!=YES {return 0}
    if !directory(&programs) || !directory(&dir) || !unpack(&dir,path.as_ptr()) {return 1}
    if !shortcut(path.as_ptr(),link.as_ptr()) {
        return refuse(&format!("Aplicativo instalado sem atalho. Abra o arquivo abaixo.\n\n{exe}"),6)
    }
    ask("Instalação concluída. Procure Brisa DNS no menu Iniciar. Execute este instalador novamente para atualizar ou remover.",64);
    0
}

#[cfg(windows)]
fn main() {
    unsafe {SetDefaultDllDirectories(0x800);SetProcessDPIAware();}
    if std::env::args_os().nth(1).as_deref()==Some(std::ffi::OsStr::new("--autoteste-ci")) {
        std::process::exit(if payload().is_some(){0}else{1})
    }
    let status=install();
    if status==1 {ask("Não foi possível concluir. Confira a pasta do usuário, espaço livre e permissões.",16);}
    std::process::exit(status)
}
#[cfg(not(windows))]
fn main() {}
