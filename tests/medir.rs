//! Amostra apenas o processo lançado por este teste. Execute no Windows x64
//! de testes, sem perfil prévio do Brisa e sem outras instâncias.
use std::{ffi::c_void, os::windows::io::AsRawHandle, process::{Child, Command},
          thread::sleep, time::{Duration, Instant}, fmt::Write};
type Handle = *mut c_void;
#[repr(C)]
#[derive(Default)]
struct Memory {
    cb:u32, faults:u32, peak:usize, working:usize, peak_page:usize, page:usize,
    peak_nonpage:usize, nonpage:usize, swap:usize, peak_swap:usize, private:usize,
}
#[repr(C)]
#[derive(Debug,Default,PartialEq,Eq)]
struct Rect { left:i32, top:i32, right:i32, bottom:i32 }
#[link(name="kernel32")]
extern "system" {
    fn K32GetProcessMemoryInfo(h:Handle,out:*mut Memory,n:u32)->i32;
    fn QueryProcessCycleTime(h:Handle,out:*mut u64)->i32;
    fn GetProcessTimes(h:Handle,start:*mut u64,end:*mut u64,kernel:*mut u64,user:*mut u64)->i32;
}
#[link(name="user32")]
extern "system" {
    fn FindWindowW(class:*const u16,title:*const u16)->Handle;
    fn GetWindowThreadProcessId(w:Handle,pid:*mut u32)->u32;
    fn SendMessageTimeoutW(w:Handle,msg:u32,wp:usize,lp:isize,flags:u32,ms:u32,result:*mut usize)->isize;
    fn ShowWindowAsync(w:Handle,mode:i32)->i32;
    fn IsWindowVisible(w:Handle)->i32;
    fn IsIconic(w:Handle)->i32;
    fn GetDlgItem(w:Handle,id:i32)->Handle;
    fn GetWindowRect(w:Handle,r:*mut Rect)->i32;
}

struct App(Child);
impl Drop for App {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _=self.0.kill();
            let _=self.0.wait();
        }
    }
}
impl App {
    fn launch(file:&str, flags:&[&str])->Self {
        Self(Command::new(file).args(flags).spawn().expect("Abrir o Brisa"))
    }
    fn running(&mut self) {
        assert!(self.0.try_wait().unwrap().is_none(),"O cliente encerrou durante a medição");
    }
    fn window(&mut self)->Handle {
        let class:Vec<u16>="BrisaDNS.Native".encode_utf16().chain(Some(0)).collect();
        for _ in 0..150 {
            self.running();
            let mut pid=0;
            unsafe {
                let w=FindWindowW(class.as_ptr(),std::ptr::null());
                if !w.is_null() && GetWindowThreadProcessId(w,&mut pid)!=0 &&
                    self.0.id()==pid && IsWindowVisible(w)!=0 {return w}
            }
            sleep(Duration::from_millis(100));
        }
        panic!("A janela principal não apareceu");
    }
    fn cycles(&self)->u64 {
        let mut n=0;
        assert_ne!(unsafe {QueryProcessCycleTime(self.0.as_raw_handle(),&mut n)},0);
        n
    }
    fn ticks(&self)->u64 {
        let (mut a,mut b,mut k,mut u)=(0,0,0,0);
        assert_ne!(unsafe {GetProcessTimes(self.0.as_raw_handle(),&mut a,&mut b,&mut k,&mut u)},0);
        k+u
    }
    fn measure(&mut self, label:&str, raw:&mut String)->Sample {
        let mut ws=0.;
        let mut private=0.;
        let mut peak=0usize;
        let start=Instant::now();
        let cpu=self.ticks();
        let cycles=self.cycles();
        let mut n=0;
        while start.elapsed()<Duration::from_secs(10) {
            self.running();
            let mut m=Memory::default();
            let size=std::mem::size_of::<Memory>() as u32;
            m.cb=size;
            assert_ne!(unsafe {K32GetProcessMemoryInfo(self.0.as_raw_handle(),&mut m,size)},0);
            peak=peak.max(m.working);
            ws+=m.working as f64;
            private+=m.private as f64;
            n+=1;
            writeln!(raw,"{label},{},{},{},{},{}",start.elapsed().as_millis(),m.working,m.private,self.ticks()-cpu,self.cycles()-cycles).unwrap();
            sleep(Duration::from_millis(200));
        }
        self.running();
        let elapsed=start.elapsed().as_secs_f64();
        let load=(self.ticks()-cpu) as f64/100000./elapsed;
        let rate=(self.cycles()-cycles) as f64/1_000_000./elapsed;
        Sample{ws:ws/(n as f64*1048576.),private:private/(n as f64*1048576.),peak:peak as f64/1048576.,load,rate}
    }
    fn wait(&mut self) {
        for _ in 0..300 {
            if let Some(code)=self.0.try_wait().unwrap() {
                assert!(code.success(),"Saída inesperada {code}");return
            }
            sleep(Duration::from_millis(100));
        }
        panic!("Tempo de encerramento esgotado");
    }
}
fn send(w:Handle,msg:u32,wp:usize) {
    let mut result=0;
    assert_ne!(unsafe {SendMessageTimeoutW(w,msg,wp,0,2,5000,&mut result)},0);
}
type Layout=Vec<Vec<(i32,Rect)>>;
fn layout(w:Handle)->Layout {
    let mut all=Vec::new();
    // Conexão, servidores, regras, histórico, rankings, opções, proteção e serviços.
    for page in [1,2,3,4,25,26,35,46] {
        send(w,0x111,page);
        sleep(Duration::from_millis(150));
        let mut list=Vec::new();
        unsafe {
            let mut base=Rect::default();
            assert_ne!(GetWindowRect(w,&mut base),0);
            for id in 1..82 {
                let child=GetDlgItem(w,id);
                if child.is_null() || IsWindowVisible(child)==0 {continue}
                let mut r=Rect::default();
                assert_ne!(GetWindowRect(child,&mut r),0);
                r.left-=base.left; r.right-=base.left;
                r.top-=base.top; r.bottom-=base.top;
                list.push((id,r));
            }
        }
        assert!(!list.is_empty(),"Nenhum controle visível na página {page}");
        all.push(list);
    }
    send(w,0x111,1);
    all
}
#[derive(Clone,Copy)]
struct Sample { ws:f64, private:f64, peak:f64, load:f64, rate:f64 }
fn main() {
    let mut csv=String::from("versao,rodada,cenario,ms,working_set_bytes,private_bytes,cpu_100ns,ciclos\n");
    let mut reference=None;
    let mut scenarios=std::collections::BTreeMap::<String,Vec<Sample>>::new();
    let old=("0.22.0",r"build\anterior\BrisaDNS.exe");
    let new=("0.23.0",r"build\BrisaDNS.exe");
    for (turn,order) in [[old,new],[new,old]].into_iter().enumerate() {
        for (version,file) in order {
            let mut app=App::launch(file,&[]);
            let w=app.window();
            sleep(Duration::from_secs(2));
            let open=app.measure(&format!("{version},{turn},janela"),&mut csv);
            scenarios.entry(format!("{version} · Janela aberta")).or_default().push(open);
            let current=layout(w);
            if let Some(base)=&reference { assert_eq!(base,&current,"Mudança no layout dos controles") }
            else {reference=Some(current)}
            unsafe {ShowWindowAsync(w,6);}
            sleep(Duration::from_secs(2));
            let mode=unsafe {
                if IsWindowVisible(w)==0 {"Bandeja"}
                else if IsIconic(w)!=0 {"Minimizado"}
                else {panic!("A janela não minimizou")}
            };
            let hidden=app.measure(&format!("{version},{turn},{mode}"),&mut csv);
            scenarios.entry(format!("{version} · {mode}")).or_default().push(hidden);
            send(w,0x111,24);
            sleep(Duration::from_millis(350));
            assert_ne!(unsafe {IsWindowVisible(w)},0);
            send(w,0x10,0);
            app.wait();
        }
        let mut load=App::launch(new.1,&["--autoteste-carga"]);
        sleep(Duration::from_secs(1));
        let sample=load.measure(&format!("0.23.0,{turn},carga"),&mut csv);
        load.wait();
        scenarios.entry("0.23.0 · DNS local UDP e TCP".to_string()).or_default().push(sample);
    }
    let mut table=String::from("## RAM e CPU no Windows Server 2022 x64\n\n| Versão e cenário | RAM residente média (MiB) | Pico observado (MiB) | Memória privada média (MiB) | CPU média (% de 1 núcleo) | Milhões de ciclos/s |\n| --- | ---: | ---: | ---: | ---: | ---: |\n");
    for (scenario,rows) in &scenarios {
        assert_eq!(rows.len(),2);
        let (a,b)=(rows[0],rows[1]);
        let values=format!("{:.2} | {:.2} | {:.2} | {:.3} | {:.3}",(a.ws+b.ws)/2.,a.peak.max(b.peak),(a.private+b.private)/2.,(a.load+b.load)/2.,(a.rate+b.rate)/2.);
        writeln!(table,"| {scenario} | {} |",values.replace('.',",")).unwrap();
    }
    table.push_str("\nDuas rodadas de 10 segundos por cenário, com amostras de memória a cada 200 ms. Os dois aplicativos rodaram no mesmo computador virtual, em ordem alternada, sem conexão ativa nos testes de interface. A CPU é o tempo de usuário e de kernel do processo dividido pelo tempo real. O valor 0,000 indica que o contador não registrou tempo de CPU no intervalo. A coluna de ciclos mostra atividade mesmo quando o contador de tempo não avançou. A RAM residente inclui páginas compartilhadas. O pico é o maior valor amostrado. Memória privada indica o compromisso de memória do processo.\n\nO teste adicional de carga da 0.23 usa 6.000 pares de consultas locais UDP e TCP por rodada, com pausa de 20 ms a cada dez pares, sem servidor externo ou VPN. O processo inclui o cliente de teste e o proxy. Os resultados não representam uma medição de latência da internet.\n");
    println!("{table}");
    println!("Layout de oito páginas conferido nas duas versões.");
    std::fs::write("build/DESEMPENHO.md",table).unwrap();
    std::fs::write("build/medicoes.csv",csv).unwrap();
}
