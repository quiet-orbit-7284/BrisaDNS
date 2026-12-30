// Standalone per-user installer. No administrator privileges or script host.
#include <stdint.h>
typedef uint8_t byte;
typedef uint16_t u16;
typedef uint64_t u64;
#include "win.h"
#define TITLE L"Brisa DNS   /   Instalação"
uintptr_t __stack_chk_guard;
__attribute__((noreturn, no_stack_protector)) void __stack_chk_fail(void){ExitProcess(0xc0000409);}
typedef struct {void **v;} Com;
typedef int (*QueryFn)(Com*,const Guid*,Com**);
typedef int (*SetPathFn)(Com*,Str);
typedef int (*SaveFn)(Com*,Str,int);
typedef U (*ReleaseFn)(Com*);
static int shortcut(Str exe,Str link){
    static const Guid cls={0x21401,0,0,{0xc0,0,0,0,0,0,0,0x46}};
    static const Guid iid={0x214f9,0,0,{0xc0,0,0,0,0,0,0,0x46}};
    static const Guid pf={0x10b,0,0,{0xc0,0,0,0,0,0,0,0x46}};
    if(CoInitializeEx(0,2)<0)return 0;
    Com *s=0,*f=0;
    int ok=CoCreateInstance(&cls,0,1,&iid,(void**)&s)>=0 &&
        ((SetPathFn)s->v[20])(s,exe)>=0 &&
        ((QueryFn)s->v[0])(s,&pf,&f)>=0 &&
        ((SaveFn)f->v[6])(f,link,1)>=0;
    if(f)((ReleaseFn)f->v[2])(f);
    if(s)((ReleaseFn)s->v[2])(s);
    CoUninitialize();return ok;
}
static int folder(Str dir){
    if(!CreateDirectoryW(dir,0) && GetLastError()!=183)return 0;
    return (GetFileAttributesW(dir)&0x410)==0x10;
}
static int unpack(Str tmp,Str exe){
    H mod=GetModuleHandleW(0),r=FindResourceW(mod,WINID(101),WINID(10));
    if(!r)return 0;
    U n=SizeofResource(mod,r),done=0;
    H load=LoadResource(mod,r);const byte *p=load?LockResource(load):0;
    if(!p || n<64000 || p[0]!='M' || p[1]!='Z')return 0;
    H out=CreateFileW(tmp,0x40000000,0,0,1,0x80,0);
    if(out==(H)-1)return 0;
    int ok=WriteFile(out,p,n,&done,0) && done==n && FlushFileBuffers(out);
    CloseHandle(out);
    if(ok && MoveFileExW(tmp,exe,9))return 1;
    DeleteFileW(tmp);return 0;
}
static int startup(Str exe){
    W path[280],value[300];U n=sizeof value;
    wsprintfW(path,L"\"%s\" --login",exe);
    if(!RegGetValueW(HKCU,APPKEY,LOGIN_TASK,2,0,value,&n)){
        value[299]=0;if(same_path(path,value))return 1;
    }
    n=sizeof value;
    if(RegGetValueW(HKCU,L"Software\\Microsoft\\Windows\\CurrentVersion\\Run",L"Brisa DNS",2,0,value,&n))return 0;
    value[299]=0;
    return same_path(path,value);
}
static int install(void){
    H guard=CreateMutexW(0,1,L"Local\\BrisaDNS.UI.v1");
    if(!guard || GetLastError()==183){
        MessageBoxW(0,L"Desconecte e feche o Brisa, inclusive na bandeja, antes de continuar.",TITLE,48);return 2;
    }
    // Also exclude a network helper from another session or a UI that
    // has exited while its helper is finishing the restore.
    H net=CreateMutexW(0,1,L"Global\\BrisaDNS.Net.v1");
    if(!net || GetLastError()==183){
        MessageBoxW(0,L"Aguarde o Brisa terminar a operação de rede e tente novamente.",TITLE,48);return 2;
    }
    U n=0;
    int backup=RegGetValueW(HKLM,APPKEY,L"OriginalDNS1",8,0,0,&n);
    if(backup && backup!=2 && backup!=3){
        MessageBoxW(0,L"Verifique a restauração do DNS antes de instalar ou remover o Brisa.",TITLE,48);return 3;
    }
    W base[260],startdir[260],programs[300],dir[300],exe[300],link[300],temp[320],ask[650];
    if(SHGetFolderPathW(0,28,0,0,base) || SHGetFolderPathW(0,2,0,0,startdir))return 1;
    wsprintfW(programs,L"%s\\Programs",base);wsprintfW(dir,L"%s\\BrisaDNS",programs);
    if(wsprintfW(exe,L"%s\\BrisaDNS.exe",dir)>245 || wsprintfW(link,L"%s\\Brisa DNS.lnk",startdir)>258)return 1;
    wsprintfW(temp,L"%s\\%u.tmp",dir,GetCurrentProcessId());
    int exists=GetFileAttributesW(exe)!=0xffffffffu;
    if(exists){
        int choice=MessageBoxW(0,L"O Brisa já está instalado para este usuário.\n\nSim    Atualizar ou reparar\nNão    Abrir a opção de remoção\nCancelar    Sair",TITLE,0x223);
        if(choice==7){
            if(!backup){
                MessageBoxW(0,L"Existe um backup pendente. Use Restaurar DNS no Brisa antes de remover o aplicativo.",TITLE,48);return 3;
            }
            if(startup(exe)){
                MessageBoxW(0,L"Abra o Brisa, desative o início com o Windows em Opções e feche o app antes de remover.",TITLE,48);return 4;
            }
            wsprintfW(ask,L"Remover o aplicativo e o atalho do menu Iniciar?\n\n%s\n\nAs preferências do usuário serão mantidas.",exe);
            if(MessageBoxW(0,ask,TITLE,0x124)!=6)return 0;
            if(!DeleteFileW(exe))return 1;
            if(!DeleteFileW(link) && GetLastError()!=2){
                MessageBoxW(0,L"Aplicativo removido. Não foi possível apagar o atalho do menu Iniciar.",TITLE,48);return 5;
            }
            RemoveDirectoryW(dir);
            MessageBoxW(0,L"Brisa DNS removido. Preferências preservadas.",TITLE,64);return 0;
        }
        if(choice!=6)return 0;
    }
    wsprintfW(ask,L"Instalar o Brisa DNS 0.22 beta para seu usuário e criar um atalho no menu Iniciar?\n\n%s\n\nA instalação mantém o DNS e a inicialização do Windows como estão.%s",exe,
        !backup?L"\n\nO backup de DNS pendente será preservado. Abra o Brisa pelo menu Iniciar para retomar a conexão.":L"");
    if(MessageBoxW(0,ask,TITLE,0x124)!=6)return 0;
    if(!folder(programs) || !folder(dir) || !unpack(temp,exe))return 1;
    if(!shortcut(exe,link)){
        wsprintfW(ask,L"Aplicativo instalado sem atalho. Abra o arquivo abaixo.\n\n%s",exe);
        MessageBoxW(0,ask,TITLE,48);return 6;
    }
    MessageBoxW(0,L"Instalação concluída. Procure Brisa DNS no menu Iniciar. Execute este instalador novamente para atualizar ou remover.",TITLE,64);
    return 0;
}
__attribute__((no_stack_protector)) void start(void){
    if(BCryptGenRandom(0,(byte*)&__stack_chk_guard,sizeof __stack_chk_guard,2)!=0)ExitProcess(7);
    SetDefaultDllDirectories(0x800);SetProcessDPIAware();
    int status=install();
    if(status==1)MessageBoxW(0,L"Não foi possível concluir. Confira a pasta do usuário, espaço livre e permissões.",TITLE,16);
    ExitProcess(status);
}

#ifdef __MINGW32__
// Mantém uma realocação de imagem mesmo quando todas as instruções são relativas.
static void (*const entry_reference)(void) __attribute__((used))=start;
#endif
