//! Teste exclusivo da conta vazia e descartável do executor Windows do GitHub.
//! Só responde a caixas de diálogo do instalador filho que o teste abriu.
use std::{env, ffi::c_void, fs, path::PathBuf, process::Command, thread::sleep, time::Duration};

type H = *mut c_void;
#[link(name="user32")]
extern "system" {
    fn FindWindowW(class: *const u16, title: *const u16) -> H;
    fn GetWindowThreadProcessId(w: H, pid: *mut u32) -> u32;
    fn GetDlgItem(w: H, id: i32) -> H;
    fn IsWindowVisible(w: H) -> i32;
    fn PostMessageW(w: H, msg: u32, wp: usize, lp: isize) -> i32;
}

const SIM: i32 = 6;
const NAO: i32 = 7;
const OK: i32 = 1;
const CANCELAR: i32 = 2;

// Na caixa MB_OK de botão único o Windows também pode usar IDCANCEL,
// para permitir o fechamento por Esc. Nunca usar essa regra em uma escolha.
unsafe fn identificador(janela: H, pedido: i32) -> i32 {
    if pedido == OK && IsWindowVisible(GetDlgItem(janela, OK)) == 0
        && IsWindowVisible(GetDlgItem(janela, SIM)) == 0 && IsWindowVisible(GetDlgItem(janela, NAO)) == 0
    {
        CANCELAR
    } else {
        pedido
    }
}

fn instalar(respostas: &[i32]) {
    let titulo: Vec<_> = "Brisa DNS   /   Instalação\0".encode_utf16().collect();
    let mut processo = Command::new(r"build\Instalar-BrisaDNS.exe").spawn().unwrap();
    let mut etapa = 0;
    let mut anterior = std::ptr::null_mut();
    let mut visto = std::ptr::null_mut();
    for tentativa in 0..600 {
        if let Some(status) = processo.try_wait().unwrap() {
            assert!(status.success(), "Saída inesperada do instalador {status}");
            assert_eq!(etapa, respostas.len());
            return
        }
        unsafe {
            let janela = FindWindowW(std::ptr::null(), titulo.as_ptr());
            let mut dono = 0;
            if !janela.is_null() &&
                GetWindowThreadProcessId(janela, &mut dono) != 0 && dono == processo.id() &&
                IsWindowVisible(janela) != 0 {
                if janela != visto || tentativa % 100 == 0 {
                    let botoes: Vec<_> = (1..=10).filter(|&id| {
                        let item = GetDlgItem(janela, id);
                        !item.is_null() && IsWindowVisible(item) != 0
                    }).collect();
                    println!("Etapa {etapa}, janela {janela:?}, botões {botoes:?}");
                    visto = janela;
                }
                if janela != anterior && etapa < respostas.len() {
                    let id = identificador(janela, respostas[etapa]);
                    let botao = GetDlgItem(janela, id);
                    if !botao.is_null() && IsWindowVisible(botao) != 0 {
                        // Esperar a caixa de diálogo entrar no laço modal antes de BM_CLICK.
                        sleep(Duration::from_millis(350));
                        assert_ne!(PostMessageW(botao, 0xf5, 0, 0), 0);
                        anterior = janela;
                        etapa += 1;
                    }
                } else if janela == anterior && tentativa % 40 == 0 {
                    let id = identificador(janela, respostas[etapa - 1]);
                    let botao = GetDlgItem(janela, id);
                    if !botao.is_null() {
                        assert_ne!(PostMessageW(janela, 0x111, id as usize, botao as isize), 0);
                    }
                }
            }
        }
        sleep(Duration::from_millis(50));
    }
    let dir = PathBuf::from(env::var_os("LOCALAPPDATA").unwrap()).join(r"Programs\BrisaDNS");
    println!("Arquivos instalados antes de encerrar o teste: {:?}",dir.read_dir().map(|it| it.flatten().map(|item| item.file_name()).collect::<Vec<_>>()));
    let _ = processo.kill();
    let _ = processo.wait();
    panic!("O instalador não terminou na etapa {etapa} de {respostas:?}");
}

fn main() {
    assert_eq!(env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
    assert_eq!(env::var("BRISA_VM_TEMPORARIA").as_deref(), Ok("github-hosted"));
    let dir = PathBuf::from(env::var_os("LOCALAPPDATA").unwrap()).join(r"Programs\BrisaDNS");
    let link = PathBuf::from(env::var_os("APPDATA").unwrap())
        .join(r"Microsoft\Windows\Start Menu\Programs\Brisa DNS.lnk");
    assert!(!dir.try_exists().unwrap() && !link.try_exists().unwrap());
    let exe = dir.join("BrisaDNS.exe");
    let esperado = fs::read(r"build\BrisaDNS.exe").unwrap();
    instalar(&[SIM, OK]);
    assert!(fs::read(&exe).unwrap() == esperado);
    assert!(link.metadata().unwrap().len() > 76);
    let destino = Command::new("pwsh").args(["-NoProfile","-Command",
        "(New-Object -ComObject WScript.Shell).CreateShortcut($env:BRISA_LINK).TargetPath"])
        .env("BRISA_LINK", &link).output().unwrap();
    assert!(destino.status.success());
    assert!(exe.to_string_lossy().eq_ignore_ascii_case(String::from_utf8_lossy(&destino.stdout).trim()));
    println!("Instalação real e atalho do menu Iniciar conferidos.");

    // Somente na pasta criada acima, repor o binário da versão anterior já verificado.
    let antigo = fs::read(r"build\anterior\BrisaDNS.exe").unwrap();
    assert_ne!(antigo.len(), esperado.len());
    fs::write(&exe, &antigo).unwrap();
    instalar(&[CANCELAR]);
    assert!(fs::read(&exe).unwrap() == antigo);
    instalar(&[SIM, SIM, OK]);
    assert!(fs::read(&exe).unwrap() == esperado);
    assert!(link.is_file());
    instalar(&[NAO, SIM, OK]);
    assert!(!exe.try_exists().unwrap() && !link.try_exists().unwrap());
    println!("Cancelamento, atualização da 0.22 e remoção conferidos no Windows.");
}
