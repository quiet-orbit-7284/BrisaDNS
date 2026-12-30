// Exercise the setup code with a virtual filesystem and mocked IShellLink.
#include <assert.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>
typedef uint8_t byte;
typedef uint16_t W;
typedef uint32_t U;
typedef void *H;
typedef const W *Str;
typedef struct {U d;W s,t;byte e[8];} Guid;
typedef struct {void **v;} Com;
#define HKLM ((H)(intptr_t)(int)0x80000002)
#define HKCU ((H)(intptr_t)(int)0x80000001)
#define APPKEY L"Software\\BrisaDNS"
#define LOGIN_TASK L"TarefaLogin1"
#define WINID(n) ((Str)(uintptr_t)(n))
extern int install(void);
int wsprintfW(W*,Str,...);
static int weq(Str a,Str b){while(*a && *a==*b){a++;b++;}return *a==*b;}
static void wcopy(W *d,int n,Str s){while(n-->1 && *s)*d++=*s++;*d=0;}
static int locks,notice,state,exists,linked,confirm,written,flushed,deleted,moved,shortcut_set,created;
static Str target=L"C:\\User\\Programs\\BrisaDNS\\BrisaDNS.exe";
static Str link=L"C:\\Menu\\Brisa DNS.lnk";
static byte data[80000]={'M','Z'};
H CreateMutexW(H h,int lock,Str name){assert(!h && lock && name);
    assert(weq(name,locks?L"Global\\BrisaDNS.Net.v1":L"Local\\BrisaDNS.UI.v1"));locks++;return (H)1;}
U GetLastError(void){return state==1 || (state==13 && locks==2)?183:0;}
int RegGetValueW(H h,Str path,Str name,U f,U *kind,void *out,U *size){
    assert(path && !kind && size);
    if(h==HKLM){assert(f==8 && !out && weq(name,L"OriginalDNS1"));return state==2 || state==11 || state==12?0:state==14?5:2;}
    assert(h==HKCU && f==2);
    if(weq(name,LOGIN_TASK)){
        assert(weq(path,APPKEY));if(state!=10)return 2;
        wsprintfW(out,L"\"%s\" --login",target);return 0;
    }
    assert(weq(name,L"Brisa DNS"));
    if(state==8){wsprintfW(out,L"\"%s\" --login",target);return 0;}
    return 2;
}
int SHGetFolderPathW(H parent,int dir,H token,U flags,W *dst){
    assert(!parent && !token && !flags && (dir==28 || dir==2));
    wcopy(dst,260,dir==28?L"C:\\User":L"C:\\Menu");return 0;
}
int wsprintfW(W *out,Str fmt,...){
    __builtin_va_list a;__builtin_va_start(a,fmt);int i=0;
    for(;*fmt;fmt++){
        if(*fmt!='%'){out[i++]=*fmt;continue;}
        fmt++;
        if(*fmt=='s'){Str s=__builtin_va_arg(a,Str);while(*s)out[i++]=*s++;}
        else{assert(*fmt=='u' && __builtin_va_arg(a,U)==1);out[i++]='1';}
    }
    __builtin_va_end(a);out[i]=0;return i;
}
U GetFileAttributesW(Str file){
    if(weq(file,target))return exists?0x80:0xffffffffu;
    return state==9?0x410:0x10;
}
U GetCurrentProcessId(void){return 1;}
int MessageBoxW(H w,Str msg,Str title,U flags){
    assert(!w && msg && title);
    if(flags==0x223)return state==7||state==8||state==10||state==11?7:6;
    if(flags==0x124){
        for(;*msg;msg++)if(weq(msg,L"O backup de DNS pendente será preservado. Abra o Brisa pelo menu Iniciar para retomar a conexão."))notice++;
        confirm++;return state==3?7:6;
    }
    return 1;
}
int CreateDirectoryW(Str p,void *sec){assert(p && !sec);return 1;}
H GetModuleHandleW(Str s){assert(!s);return (H)1;}
H FindResourceW(H m,Str id,Str type){assert(m && id==WINID(101) && type==WINID(10));return (H)2;}
U SizeofResource(H m,H r){assert(m && r);return sizeof data;}
H LoadResource(H m,H r){assert(m && r);return data;}
H LockResource(H r){assert(r==data);return r;}
H CreateFileW(Str path,U a,U b,void *c,U d,U e,H f){
    assert(weq(path,L"C:\\User\\Programs\\BrisaDNS\\1.tmp") && a==0x40000000 && !b && !c && d==1 && e==0x80 && !f);
    created++;return (H)3;
}
int WriteFile(H file,const void *src,U n,U *out,void *e){
    assert(file==(H)3 && src==data && n==sizeof data && !e);written++;*out=state==4?n-1:n;return 1;
}
int FlushFileBuffers(H h){assert(h==(H)3);flushed++;return 1;}
int CloseHandle(H h){assert(h==(H)3);return 1;}
int MoveFileExW(Str from,Str to,U flags){assert(from && weq(to,target) && flags==9 && flushed);moved++;exists=1;return 1;}
int DeleteFileW(Str file){
    if(weq(file,target)){assert(state==7);exists=0;}
    else if(weq(file,link)){assert(state==7);linked=0;}
    else assert(state==4);
    deleted++;return 1;
}
int RemoveDirectoryW(Str dir){assert(dir && !exists && !linked);return 1;}
static U release_obj(Com *o){assert(o);return 0;}
static int set_path(Com *o,Str path){assert(o && exists && weq(path,target));shortcut_set++;return 0;}
static int save(Com *o,Str p,int remember){assert(o && weq(p,link) && remember && shortcut_set);linked=1;return 0;}
static int query(Com *o,const Guid *id,Com **out){
    assert(o && id->d==0x10b);static void *vt[7]={[2]=release_obj,[6]=save};static Com pf={vt};*out=&pf;return 0;
}
int CoCreateInstance(const Guid *id,H unk,U f,const Guid *iid,void **out){
    assert(id->d==0x21401 && iid->d==0x214f9 && !unk && f==1);
    static void *vt[21]={[0]=query,[2]=release_obj,[20]=set_path};static Com sh={vt};*out=&sh;return 0;
}
int CoInitializeEx(H h,U f){assert(!h && f==2);return state==6?-1:0;}
void CoUninitialize(void){}
int main(void){
    int expected[]={0,2,0,0,1,0,6,0,4,1,4,3,0,2,3};
    for(state=0;state<15;state++){
        locks=notice=0;
        exists=linked=state==5 || state==7 || state==8 || state==10 || state==11 || state==12;
        confirm=written=flushed=deleted=moved=shortcut_set=created=0;
        assert(install()==expected[state]);
        assert(notice==(state==2 || state==12));
        if(state==11)assert(exists && linked && !confirm);
        if(!state || state==5 || state==2 || state==12)assert(exists && linked && written==1 && moved==1 && confirm==1);
        else if(state==4)assert(deleted==1 && written && !moved && !exists);
        else if(state==6)assert(exists && !linked);
        else if(state==7)assert(!exists && !linked && deleted==2);
        else assert(!created && !deleted && !written);
    }
    puts("Setup passed: 15 simulated cases including pending upgrade, locked helper, guarded removal, upgrade, cancel, busy, pending recovery, short write, removal and folder checks");
}
void ExitProcess(U code){(void)code;abort();}
