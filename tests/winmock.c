// Link the actual Windows x64 object to controlled substitutes for selected Win32
// APIs. POSIX loopback and threads are real. No system DNS settings are touched.
#include <stdint.h>
#include <uchar.h>
#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <assert.h>
#include <pthread.h>
#include <unistd.h>
#include <arpa/inet.h>
#include <sys/socket.h>
#include <sys/select.h>
#include <sys/ioctl.h>
#include <errno.h>
#define ABI __attribute__((ms_abi))
typedef uint32_t U;
typedef uint64_t Q;
typedef void *H;
typedef char16_t W;
typedef const W *S;
typedef struct {U size; int pad; Q flags; W *domain,*ns,*list;U opt[4];W *profile;} Settings;
typedef struct {Q a,b;} Guid;
typedef struct {U n;Q fd[64];} Set;
extern ABI void win_start(void);
static int opened,committed,aborted,closed,filters;
static int openChoice=-1,testingGame,gameReports,cleanups,canaryRequests;
static int test, backup, called, ready, expected, run, lastWritten;
static Q timeOffset;
static int nameReads,denyName,consentPrompts,requestedStop;
typedef struct {U cb;H win;U id,flags,msg;H icon;W tip[128];U state,mask;W info[256];U timeout;W title[64];U flags2;char guid[16];H balloon;} Note;
static int mainShown,notices,icon,added,refreshCount,failTray;
static U savedTray[3];static int refusePrefs;
static Note latest,alert;
static S runCommand=u"\"C:\\Test folder\\BrisaDNS.exe\" --login";
typedef struct {U size;unsigned char *ptr;} Blob;
typedef struct {U version,idx; W url[770],ips[150],rules[30001];} Pref;
typedef struct {Pref data;U valid,local;W guid[40],label[130];} Last;
static Last lastProfile;
typedef struct {Last base;W lan[40];} TestPair;
static int booksWritten, preferencesWritten, refuseBook, forceBusy;
static U cryptSize,bookSize;
static unsigned char dbCopy[65536];
static Pref latestPrefs;
static S guid=u"{12121212-3434-5656-7878-909012121212}";
static W names[2][1024]={u"8.8.8.8 1.1.1.1",u""};
static S lanGuid=u"{12121212-3434-5656-7878-404040404040}";
static W landns[2][1024]={u"192.168.1.1",u"2001:db8::1"};
static unsigned char snap[9000];
static int eq(S a,S b){while(*a && *a==*b){a++;b++;}return *a==*b;}
static int copy(W *d,S s){int i=0;do{d[i]=s[i];}while(s[i++]);return i*2;}
static int has(S a,S b){for(;*a;a++){int i=0;while(b[i] && a[i]==b[i])i++;if(!b[i])return 1;}return 0;}
// Simulate retained registry data from a previous Windows session.
typedef struct {U count,mask;Guid id;W guid[40],orig[2][1024];} Stored;
_Static_assert(sizeof(Stored)==4200,"journal compatibility");
static int boot_ui(void){return test>=70 && test<=79;}
static int boot_ok(void){return test==70 || test==74 || test==78;}
static int boot_pair(void){return test==58 || test==68 || test==81;}
static int boot_helper(void){return (test>=57 && test<=69) || (test>=80 && test<=83);}
static int savedSize;
static unsigned char previous[9000];
static void interrupted(void){
    Stored entries[2]={0};
    int count=boot_pair()?2:1;
    entries[0].count=test==62 || test==77?3:count;
    entries[0].mask=boot_ui() || test==61?1:3;
    entries[0].id=(Guid){test==60?111:123,456};
    copy(entries[0].guid,guid);
    copy(entries[0].orig[0],test==66?u"127.0.0.1":u"8.8.8.8,1.1.1.1");
    if(test!=67){
        copy(names[0],test==59 || test==73?u"192.0.2.91":u"127.0.0.1");
        if(!boot_ui() && !boot_pair())copy(names[1],u"::1");
    }
    if(count==2){
        entries[1].count=2;entries[1].mask=3;entries[1].id=(Guid){789,456};
        copy(entries[1].guid,lanGuid);copy(entries[1].orig[0],landns[0]);
        copy(entries[1].orig[1],landns[1]);
        copy(landns[1],test==68?u"2001:db8::beef":u"::1");
    }
    backup=savedSize=test==65?0:count*sizeof(Stored);
    memcpy(snap,entries,backup);memcpy(previous,snap,backup);
}
#include "device_utf.h"
#include "logon_mock.h"
ABI int win_GetComputerNameExW(int format,W *dest,U *len){
    assert(format==1 && *len>=128);nameReads++;
    if(denyName)return 0;
    *len=copy(dest,u"PC-GAMES")/2-1;return 1;
}
ABI int win_WideCharToMultiByte(U cp,U flags,S src,int len,char *out,int cap,const char *fallback,int *used){
    assert(cp==65001 && flags==0x80 && len==-1 && !used && !fallback);return mock_encode(src,out,cap);
}
ABI int win_MultiByteToWideChar(U cp,U flags,const char *src,int len,W *out,int cap){
    assert(cp==65001 && flags==8 && len==-1);return mock_decode(src,out,cap);
}
ABI int win_BCryptGenRandom(H h,void *out,U len,U flags){assert(!h && flags==2);memset(out,0xa1,len);return 0;}
ABI int win_SetDefaultDllDirectories(U flags){assert(flags==0x800);return 1;}
ABI W *win_GetCommandLineW(void){return (W*)u"BrisaDNS.exe";}
ABI S *win_CommandLineToArgvW(S s,int *n){
    (void)s;
    static S args[]={u"BrisaDNS.exe",u"--apply",u"123",0,u"3",u"1",0,u"3"};
    if(test>=84 && test<88){
        *n=6;args[3]=guid;args[5]=u"5";
    }else if(boot_helper()){
        *n=boot_pair()?8:6;
        args[1]=test==64?u"--apply":u"--resume";
        args[3]=guid;args[5]=test==81?u"3":test>=80?u"1":boot_pair()?u"4":u"0";args[6]=lanGuid;
    }else if(test>=47 && test<=50){
        *n=8;args[3]=guid;args[5]=u"4";args[6]=test==50?guid:lanGuid;
    }else if(test>=27){
        *n=test==75 || test==46 || test==53 || test==54 || test==55 || test==30 || test==31 || test==32 || test==34 || test==36 || test==37?1:2;args[1]=u"--login";
    }else if(test>=19){
        *n=8;args[3]=guid;args[5]=u"3";args[6]=test==22?guid:lanGuid;
        if(test==23)args[7]=u"1";
        if(test==24)args[4]=u"1";
    }else if(test>=14){*n=6;args[3]=guid;if(test>=17)args[5]=u"2";}
    else if(test==9 || test==10)*n=1;
    else if(test>=11){*n=2;args[1]=u"--login";}
    else if(!test){*n=2;args[1]=u"--autoteste";}
    else{*n=5;args[3]=guid;if(test==6)args[4]=u"1";}
    if(test==14 || test==19 || test==80 || test==81 || test==85){
        static S withEdge[9];for(int i=0;i<*n;i++)withEdge[i]=args[i];
        withEdge[(*n)++]=u"--edge";return withEdge;
    }
    return args;
}
ABI int win_MessageBoxW(H h,S s,S title,U flags){
    (void)h;(void)title;
    if((test==10 || test>=35) && flags==0x124)return 6;
    if(test==46 && has(title,u"Preparar jogo")){
        assert(testingGame && flags==(testingGame==1?64u:48u));gameReports++;return 1;
    }
    for(;*s;s++)putchar(*s>127?'?':*s);
    puts("");assert(flags==64);return 1;
}
ABI void win_ExitProcess(U code){
    assert(!comDepth && code==(U)expected);
    if(test>=84 && test<88){
        assert(!backup && !*names[1] && eq(landns[0],u"192.168.1.1"));
        if(test==86)assert(code==13 && !called && !ready && !opened);
        else if(test==87)assert(code==18 && !called && !ready && aborted && closed);
        else{
            assert(ready && opened && committed && closed && called==4);
            assert(filters==(test==85?77:33) && eq(names[0],u"8.8.8.8,1.1.1.1"));
        }
        puts("Single helper passed: one interface with filters, optional Edge, guarded rejection and restoration");
    }else if(boot_helper() || boot_ui()){
        assert(!memcmp(previous,snap,savedSize));
        if(test>=80){
            assert(opened && closed && committed==(test!=82));
            assert(filters==(test==80?104:test==81?77:test==82?6:40));
            puts("Protected resume passed: filter install, Edge exception and fail-closed checks");
        }else assert(!opened && !filters);
        if(boot_ui()){
            assert(!called && !lastWritten && backup==(boot_ok()?0:savedSize));
        }else if(code){
            assert(!called && !ready && backup==savedSize);
            if(test==59)assert(eq(names[0],u"192.0.2.91"));
            if(test==68)assert(eq(landns[1],u"2001:db8::beef"));
            puts("Resume refused: no DNS writes, journal preserved");
        }else{
            assert(ready && !backup && !*names[1]);
            assert(eq(names[0],test==69?u"192.0.2.52":u"8.8.8.8,1.1.1.1"));
            if(boot_pair())assert(eq(landns[0],u"192.168.1.1") && eq(landns[1],u"2001:db8::1"));
            assert(called==(boot_pair()?6:test==67?4:test==69?1:2));
            puts("Resume helper passed: previous snapshot reused until disconnect");
        }
    }else if(test>=47 && test<=50){
        assert(!opened && !committed && !closed && !filters && !backup);
        assert(ready==(test==47 || test==48));
        assert(eq(names[0],test==50?u"8.8.8.8 1.1.1.1":u"8.8.8.8,1.1.1.1") && !*names[1]);
        assert(eq(landns[0],test==48?u"192.0.2.87":u"192.168.1.1") && eq(landns[1],u"2001:db8::1"));
        if(test==50)assert(!called);
        else assert(called>=7);
        puts("Game pair passed: two adapters without WFP, restore, external change, rollback and rejection");
    }else if(test>=27){assert(!called && !backup);if(test==31 || test==38)assert(mainShown==1);}
    else if(test>=19){
        assert((test==25)==!!backup);
        if(test==25)assert(backup==4200 && eq(landns[0],u"127.0.0.1"));
        else if(test==22 || test==23)assert(!ready && !called && !opened);
        else{
            assert(opened && closed && committed && filters==(test==19?77:33));
            assert(ready==(test!=20));
            assert(eq(names[0],u"8.8.8.8,1.1.1.1") && !*names[1]);
            assert(eq(landns[0],test==21?u"192.0.2.87":u"192.168.1.1"));
            assert(eq(landns[1],u"2001:db8::1"));
        }
    }else if(test>=14){
        assert(!backup && !names[1][0]);
        if(test==17)assert(!opened && !called && !ready);
        else{
            assert(opened && closed);
            if(test==15)assert(!ready && !called && aborted && !committed);
            else assert(ready && called==4 && !aborted && committed && filters==(test==14?104:test==18?33:40) && eq(names[0],u"8.8.8.8,1.1.1.1"));
        }
    }
    if(test && test<9){
        assert((backup!=0)==(test==5));
        assert(ready==(test!=2 && test!=4 && test!=7));
        if(test==3)assert(eq(names[0],u"192.0.2.1"));
        else if(test==5)assert(eq(names[0],u"127.0.0.1"));
        else if(test==4 || test==7)assert(eq(names[0],u"8.8.8.8 1.1.1.1") && !called);
        else if(test==8)assert(!names[0][0]);
        else assert(eq(names[0],u"8.8.8.8,1.1.1.1"));
        assert(!names[1][0]);
    }
    printf("OK Windows ABI simulation %d (exit %u)\n",test,code);exit(0);
}
ABI H win_GetProcessHeap(void){return (H)1;}
ABI H win_HeapAlloc(H h,U f,Q n){(void)h;(void)f;return calloc(1,n);}
ABI int win_HeapFree(H h,U f,H p){(void)h;(void)f;free(p);return 1;}
ABI int win_CloseHandle(H h){(void)h;return 1;}
ABI void win_Sleep(U ms){usleep(1000*ms);}
ABI Q win_GetTickCount64(void){struct timespec t;clock_gettime(1,&t);return timeOffset+t.tv_sec*1000+t.tv_nsec/1000000;}
ABI U win_GetLastError(void){return test==31 || test==38 || test==63?183:(test==44 || test==71) && consentPrompts?1223:0;}
ABI H win_FindWindowW(S cls,S title){
    assert((test==31 || test==38) && eq(cls,u"BrisaDNS.Native") && eq(title,u"Brisa DNS"));return (H)90;
}
ABI int win_PostMessageW(Q id,U msg,Q wp,Q lp){
    if(test==38){assert(id==90 && msg==0x8021 && !wp && !lp);mainShown++;return 1;}
    assert(test==31 && id==90 && msg==0x111 && wp==24 && !lp);mainShown++;return 1;
}
ABI H win_CreateMutexW(H h,int own,S name){(void)h;(void)name;assert(own);return (H)1;}
ABI H win_OpenProcess(U f,int inherit,U pid){(void)f;(void)inherit;assert(pid==123);return (H)1;}
ABI H win_OpenEventW(U f,int inherit,S s){(void)f;(void)inherit;(void)s;return (H)2;}
typedef struct {U cb,flags;H window;S verb,file,args,dir;int show;H inst,ids;S cls;H key;U hotkey;H icon,proc;} TestExec;
ABI U win_GetCurrentProcessId(void){return 123;}
ABI H win_CreateEventW(H attributes,int manual,int initial,S name){
    assert((test==44 || test==45 || test==46 || boot_ui()) && !attributes && manual && !initial && name);
    static int n;return ++n==1?(H)101:(H)102;
}
// The saved interface points to loopback even while Windows is still
// asking for consent. A normal UDP client must wait for readiness.
static void query_during_resume(int online){
    unsigned char q[]={0,27,1,0,0,1,0,0,0,0,0,0,4,'b','o','o','t',4,'t','e','s','t',0,0,1,0,1};
    struct sockaddr_in to={.sin_family=AF_INET,.sin_port=htons(55335),.sin_addr.s_addr=htonl(INADDR_LOOPBACK)};
    int fd=socket(AF_INET,SOCK_DGRAM,0);assert(fd>=0);
    struct timeval limit={2,0};
    setsockopt(fd,SOL_SOCKET,SO_RCVTIMEO,&limit,sizeof limit);
    assert(sendto(fd,q,sizeof q,0,(void*)&to,sizeof to)==sizeof q);
    unsigned char answer[512];
    int n=recv(fd,answer,sizeof answer,0);close(fd);
    assert(n>=12 && answer[1]==27 && (answer[3]&15)==(online?0:2));
    if(online)assert(n==(int)sizeof q+16 && answer[n-4]==192 && answer[n-1]==1);
}
ABI int win_ShellExecuteExW(TestExec *request){
    assert((test==44 || test==45 || test==46 || boot_ui()) && request->window==(H)90 && eq(request->verb,u"runas"));
    if(boot_ui()){
        assert(comDepth==1 && !consentPrompts++ && !called && backup==4200);
        assert(eq(request->args,u"--resume 123 {12121212-3434-5656-7878-909012121212} 1 0"));
        query_during_resume(0);
        if(test==71)return 0;
        assert(boot_ok());request->proc=(H)103;return 1;
    }
    assert(eq(request->file,u"C:\\Test folder\\BrisaDNS.exe") && eq(request->args,u"--apply 123 {12121212-3434-5656-7878-909012121212} 1 0"));
    assert(comDepth==1 && !consentPrompts++ && !called && !backup);
    if(test==44)return 0;
    request->proc=(H)103;return 1;
}
ABI int win_GetExitCodeProcess(H h,U *rc){assert((test==45 || test==46 || boot_ok()) && requestedStop && h==(H)103);if(boot_ok())backup=0;*rc=0;return 1;}
ABI int win_SetEvent(H h){
    if((test==45 || test==46 || boot_ok())){assert(h==(H)101);requestedStop=1;}
    else ready=1;
    return 1;
}
ABI U win_WaitForMultipleObjects(U n,H *h,int all,U time){
    (void)h;assert(n==2 && !all);
    if(!time || (test==16 && time==2000))return 258;
    assert(ready && backup && eq(names[0],u"127.0.0.1"));
    if(test!=6 && test!=24)assert(eq(names[1],u"::1"));
    if(boot_helper() && test==69)copy(names[0],u"192.0.2.52");
    if(test>=84)assert(backup==4200 && time==2000);
    if(test>=19 && test<84 && (!boot_helper() || boot_pair())){
        assert(backup==8400 && eq(landns[0],u"127.0.0.1") && eq(landns[1],u"::1"));
        if(test==21 || test==48)copy(landns[0],u"192.0.2.87");
        if(test==26 && time==2000)return 258;
    }
    if(test==3)copy(names[0],u"192.0.2.1");
    return 0;
}
ABI U win_GetModuleFileNameW(H file,W *out,U cap){
    assert(!file && cap>30);return copy(out,u"C:\\Test folder\\BrisaDNS.exe")/2-1;
}
ABI int win_CryptUnprotectData(Blob *in,H title,H e,H h,H prompt,U f,Blob *out){
    (void)title;(void)e;(void)h;(void)prompt;assert(f==1 && (in->size==sizeof lastProfile || in->size==sizeof(TestPair) || in->size==bookSize));
    if(in->size==sizeof lastProfile && (((test==41 || test==74) && timeOffset<5000) || test==42))return 0;
    *out=*in;return 1;
}
ABI int win_CryptProtectData(Blob *in,H title,H e,H h,H prompt,U f,Blob *out){
    (void)title;(void)e;(void)h;(void)prompt;assert(f==1 && in->size>0);
    cryptSize=in->size;*out=*in;return 1;
}
ABI int win_wsprintfW(W *out,S format,...){
    __builtin_ms_va_list v;__builtin_ms_va_start(v,format);
    if(has(format,u"SYSTEM")){
        S part=__builtin_va_arg(v,S);copy(out,part);
        S selected=__builtin_va_arg(v,S);
        if(eq(selected,lanGuid))copy(out,eq(part,u"Tcpip6")?u"Lan6":u"Lan");
        else assert(eq(selected,guid));
    }else if(eq(format,u"NextDNS %d")){
        int n=__builtin_va_arg(v,int);assert(n>=2 && n<=9);copy(out,u"NextDNS 0");out[8]='0'+n;
    }else if(has(format,u"Brisa DNS  ·  ") || eq(format,u"%s  ·  %s")){
        W *dst=out;
        while(*format){
            if(format[0]=='%' && format[1]=='s'){
                S item=__builtin_va_arg(v,S);while(*item)*dst++=*item++;
                format+=2;
            }else *dst++=*format++;
        }
        *dst=0;
    }else if(has(format,u"--resume") && boot_ui()){
        assert(__builtin_va_arg(v,U)==123 && eq(__builtin_va_arg(v,S),guid));
        assert(__builtin_va_arg(v,U)==1 && __builtin_va_arg(v,U)==0);
        copy(out,u"--resume 123 {12121212-3434-5656-7878-909012121212} 1 0");
    }else if(has(format,u"--apply") && (test==44 || test==45 || test==46 || boot_ui())){
        assert(__builtin_va_arg(v,U)==123 && eq(__builtin_va_arg(v,S),guid));
        assert(__builtin_va_arg(v,U)==1 && __builtin_va_arg(v,U)==0);
        copy(out,u"--apply 123 {12121212-3434-5656-7878-909012121212} 1 0");
    }else if(has(format,u"--login")){
        assert(eq(__builtin_va_arg(v,S),u"C:\\Test folder\\BrisaDNS.exe"));
        copy(out,runCommand);
    }else out[0]=0;
    __builtin_ms_va_end(v);return out[0]?1:0;
}
ABI U win_GetBestInterfaceEx(const void *dest,U *out){
    if(test==88){
        assert(dest && out);*out=timeOffset>=5000?17:19;routeCalls++;return 0;
    }
    if(test==51){
        const unsigned char *ip=(const unsigned char*)dest+4;
        assert(ip[0]==45 && ip[1]==90 && (ip[2]==28 || ip[2]==30));routeCalls++;
        *out=ip[2]==30 && timeOffset>=5000?17:22;return 0;
    }
    assert(test==35 && dest && out);routeCalls++;*out=timeOffset<140000?22:17;return 0;
}
ABI U win_ConvertInterfaceIndexToLuid(U idx,Q *out){
    assert((test==35 || test==51 || test==88) && idx==17);*out=12345;return 0;
}
ABI U win_GetAdaptersAddresses(U af,U flag,H unused,void *dst,U *n){
    adapterCalls++;(void)af;(void)flag;(void)unused;assert(*n>=232);
    char *p=dst;*(U*)p=448;
    *(char**)(p+16)="{12121212-3434-5656-7878-909012121212}";
    *(S*)(p+72)=test>=18 && (test<84 || test==86)?u"X-VPN Adapter":u"Ethernet";*(U*)(p+92)=(test==6 || test==24 || test==44 || test==45 || test==46 || boot_ui())?128:384;
    *(U*)(p+100)=6;*(U*)(p+104)=test!=76 && (test!=35 || timeOffset>=130000);*(Q*)(p+224)=12345;*(U*)(p+4)=17;
    if(test>=19 && test<84){
        char *q=p+448;*(char**)(p+8)=q;*(U*)q=448;*(U*)(q+4)=22;
        *(char**)(q+16)="{12121212-3434-5656-7878-404040404040}";
        *(S*)(q+72)=u"Wi-Fi";*(U*)(q+92)=384;*(U*)(q+100)=71;*(U*)(q+104)=1;*(Q*)(q+224)=5555;
    }
    return 0;
}
ABI U win_ConvertInterfaceLuidToGuid(Q *luid,Guid *id){assert(*luid==12345 || *luid==5555);id->a=(*luid==5555?789:123);id->b=456;return 0;}
ABI U win_SetInterfaceDnsSettings(Guid id,const Settings *s){
    assert((id.a==123 || id.a==789) && id.b==456 && s->size==1 && s->flags>=2 && s->flags<4 && backup);
    called++;int v6=s->flags==3;
    if(id.a==789){
        if((test==20 || test==49) && v6)return 5;
        if(test==25 && !v6 && eq(s->ns,u"192.168.1.1"))return 5;
        copy(landns[v6],s->ns);return 0;
    }
    if(test==2 && v6)return 5;
    if(test==5 && !v6 && called>2)return 5;
    copy(names[v6],s->ns);return 0;
}
ABI int win_DnsFlushResolverCache(void){if(testingGame)cleanups++;return 1;}
ABI int win_WinHttpGetIEProxyConfigForCurrentUser(H cfg){assert(cfg && testingGame);return 1;}
ABI int win_WinHttpGetDefaultProxyConfiguration(H cfg){assert(cfg && testingGame);*(U*)cfg=1;return 1;}
ABI void win_DnsFree(H list,int type){assert(list && type==1);}
ABI int win_DnsQuery_W(S host,uint16_t type,U flags,H servers,H *out,H r){
    assert(test==46 && testingGame && !servers && !r && type==1 && flags==0x1148);
    assert(eq(host,u"brisa-1a1a1a1a.example.com."));
    canaryRequests++;
    if(testingGame==2)return 5;
    // The mock system resolver actually sends the probe to the running proxy.
    unsigned char q[]={0,19,1,0,0,1,0,0,0,0,0,0,14,'b','r','i','s','a','-','1','a','1','a','1','a','1','a',
                       7,'e','x','a','m','p','l','e',3,'c','o','m',0,0,1,0,1};
    int fd=socket(AF_INET,SOCK_DGRAM,0);assert(fd>=0);
    struct timeval timeout={2,0};
    setsockopt(fd,SOL_SOCKET,SO_RCVTIMEO,&timeout,sizeof timeout);
    struct sockaddr_in to={.sin_family=AF_INET,.sin_port=htons(55335),.sin_addr.s_addr=htonl(INADDR_LOOPBACK)};
    assert(sendto(fd,q,sizeof q,0,(void*)&to,sizeof to)==sizeof q);
    unsigned char a[256];
    int n=recv(fd,a,sizeof a,0);close(fd);
    assert(n==(int)sizeof q+16 && a[n-4]==192 && !a[n-3] && a[n-2]==2 && a[n-1]==42);
    static struct {H next,name;uint16_t type,length;U flags,ttl,reserved;unsigned char ip[4];} rec={.type=1,.length=4};
    memcpy(rec.ip,a+n-4,4);*out=&rec;return 0;
}
ABI int win_RegCreateKeyExW(H h,S k,U r,W *c,U o,U a,H sa,H *out,U *d){
    (void)h;(void)k;(void)r;(void)c;(void)o;(void)a;(void)sa;(void)d;
    *out=(H)123;return 0;
}
static U edgeOption=2;
ABI int win_SHGetFolderPathW(H h,int dir,H tok,U flags,W *out){
    assert(!h && !tok && !flags && dir==42);copy(out,u"C:\\Program Files (x86)");return 0;
}
ABI U win_GetFileAttributesW(S path){
    assert(eq(path,u"C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe"));return 0x80;
}
ABI int win_RegGetValueW(H h,S sub,S name,U flags,U *kind,H out,U *sz){
    (void)h;(void)kind;
    if(eq(name,u"ReconectarAoAbrir1")){
        assert(flags==8 && *sz==4);
        if(openChoice<0)return 2;
        *(U*)out=openChoice;return 0;
    }
    if(testingGame && eq(name,u"NameServer")){assert(eq(sub,u"Tcpip"));*sz=copy(out,u"127.0.0.1");return 0;}
    if(eq(name,u"NameServer")){
        assert(flags==2 && *sz==2048);if(test==7)return 5;
        if(has(sub,u"Lan")){*sz=copy(out,landns[eq(sub,u"Lan6")]);return 0;}
        *sz=copy(out,names[eq(sub,u"Tcpip6")]);return 0;
    }
    if(eq(name,u"TarefaLogin1")){assert(flags==2);if(!marker)return 2;*sz=copy(out,oldPath?u"\"C:\\Old folder\\BrisaDNS.exe\" --login":runCommand);return 0;}
    if(eq(name,u"EdgeDoH1")){assert(flags==8 && *sz==4);if(edgeOption==2)return 2;*(U*)out=edgeOption;return 0;}
    if(eq(name,u"Bandeja1")){
        if(!savedTray[0])return 2;
        assert(*sz==12 && flags==8);memcpy(out,savedTray,12);return 0;
    }
    if(eq(name,u"ServicosDNS1")){
        if(!bookSize)return 2;
        assert(*sz>=bookSize);memcpy(out,dbCopy,bookSize);*sz=bookSize;return 0;
    }
    if(test==43 && eq(name,u"Protecao3")){
        U mode[]={1,1,1,0};assert(flags==8 && *sz==sizeof mode);memcpy(out,mode,sizeof mode);return 0;
    }
    if((test==51 || test==52) && eq(name,u"Protecao3")){
        U mode[]={1,4,1,0};assert(flags==8 && *sz==sizeof mode);memcpy(out,mode,sizeof mode);return 0;
    }
    if((test==35 || test==44 || test==45 || test==46 || boot_ui()) && eq(name,u"Protecao3")){
        U mode[]={1,test==35?2:0,1,0};assert(flags==8 && *sz==sizeof mode);memcpy(out,mode,sizeof mode);return 0;
    }
    if(eq(name,u"Protecao3") || eq(name,u"Preferencias1") || eq(name,u"Painel2"))return 2;
    if(eq(name,u"Brisa DNS")){
        assert(flags==2);
        if(!run)return 2;
        if(test==53){*sz=copy(out,u"\"C:\\Test folder\\BrisaDNS.exe\"");return 0;}
        *sz=copy(out,test==39?u"\"c:\\test FOLDER\\Brisadns.exe\" --login":runCommand);return 0;
    }
    if(eq(name,u"UltimaConexao2")){
        if((!run && !marker) || test<11)return 2;
        if(test==88 || test==89){
            TestPair data={.base=lastProfile};
            if(test==89)copy(data.lan,lanGuid);
            assert(*sz>=sizeof data);*sz=sizeof data;memcpy(out,&data,sizeof data);return 0;
        }
        if(test==51 || test==52){
            TestPair data={.base=lastProfile};copy(data.lan,test==51?lanGuid:u"{55555555-3434-5656-7878-909012121212}");
            assert(*sz>=sizeof data);*sz=sizeof data;memcpy(out,&data,sizeof data);return 0;
        }
        assert(*sz>=sizeof lastProfile);
        memcpy(out,&lastProfile,sizeof lastProfile);*sz=sizeof lastProfile;return 0;
    }
    assert(eq(name,u"OriginalDNS1") && flags==8);
    if(testingGame){
        assert(test==46 && *sz>=4200);
        memset(out,0,4200);((U*)out)[0]=((U*)out)[1]=1;
        copy((W*)((char*)out+24),guid);*sz=4200;return 0;
    }
    if(!backup)return 2;
    assert(*sz>=(U)backup);*sz=backup;memcpy(out,snap,backup);
    if(test==83 && committed)((Stored*)out)->id.b++;
    return 0;
}
ABI int win_RegSetValueExW(H k,S name,U r,U t,H data,U size){
    (void)k;(void)r;
    if(eq(name,u"TarefaLogin1")){assert(t==1 && eq(data,runCommand) && scheduled);if(denyMarker)return 5;oldPath=0;marker=1;return 0;}
    if(eq(name,u"ReconectarAoAbrir1")){assert(t==3 && size==4);openChoice=*(U*)data;return 0;}
    if(eq(name,u"EdgeDoH1")){assert(t==3 && size==4);edgeOption=*(U*)data;return 0;}
    if(eq(name,u"Brisa DNS")){
        assert(t==1 && eq(data,runCommand));run=1;return 0;
    }
    if(eq(name,u"ServicosDNS1")){
        assert(t==3 && cryptSize==size && size>40000 && size<65536);
        cryptSize=0;if(refuseBook)return 5;booksWritten++;memcpy(dbCopy,data,size);bookSize=size;return 0;
    }
    if(eq(name,u"Preferencias1")){
        assert(t==3 && size==sizeof(Pref) && cryptSize==size);cryptSize=0;latestPrefs=*(Pref*)data;
        preferencesWritten++;return 0;
    }
    if(eq(name,u"Bandeja1")){
        assert(t==3 && size==12);
        if(refusePrefs)return 5;
        memcpy(savedTray,data,12);return 0;
    }
    if(eq(name,u"Protecao3")){assert(t==3 && size==16);return 0;}
    if(eq(name,u"Painel2")){assert(t==3 && size==12);return 0;}
    if(eq(name,u"UltimaConexao2")){
        assert(t==3 && size==sizeof lastProfile);
        Last *p=data;assert(p->valid && ((test==45 || test==46 || boot_ok())?!p->local && eq(p->guid,guid):p->local) && eq(p->data.url,lastWritten?u"udp://127.0.0.1:55332":lastProfile.data.url));
        assert(eq(p->data.rules,u"- test.invalid"));
        lastWritten++;return 0;
    }
    assert((test<57 || test==84 || test==85) && size<sizeof snap && t==3);
    if(test==4)return 5;
    backup=size;memcpy(snap,data,size);return 0;
}
ABI int win_RegDeleteValueW(H k,S name){
    (void)k;if(eq(name,u"TarefaLogin1"))marker=0;else if(eq(name,u"Brisa DNS"))run=0;else if(eq(name,u"OriginalDNS1"))backup=0;
    return 0;
}
ABI int win_RegCloseKey(H k){(void)k;return 0;}
ABI int win_RegFlushKey(H k){(void)k;return 0;}
ABI int win_WSAStartup(int ver,H data){(void)data;assert(ver==514);return 0;}
ABI int win_inet_pton(int af,const char *ip,H d){return inet_pton(af==23?10:af,ip,d);}
ABI Q win_socket(int af,int type,int proto){return (Q)socket(af==23?10:af,type,proto);}
ABI int win_closesocket(Q s){return close(s);}
// Route mock port 53 to a nonprivileged test port on loopback only.
static H loop_addr(H addr,struct sockaddr_in *copy){
    if(test!=44 && test!=45 && test!=46 && !boot_ui())return addr;
    *copy=*(struct sockaddr_in*)addr;
    assert(copy->sin_family==AF_INET && ntohl(copy->sin_addr.s_addr)==INADDR_LOOPBACK);
    if(ntohs(copy->sin_port)==53)copy->sin_port=htons(55335);
    return copy;
}
ABI int win_bind(Q s,H a,int n){if((test==40 || test==78) && !bindCalls++)return -1;struct sockaddr_in x;return bind(s,loop_addr(a,&x),n);}
ABI int win_listen(Q s,int n){return listen(s,n);}
ABI Q win_accept(Q s,H a,socklen_t *n){return (Q)accept(s,a,n);}
ABI int win_connect(Q s,H a,int n){struct sockaddr_in x;return connect(s,loop_addr(a,&x),n);}
ABI int win_setsockopt(Q s,int level,int opt,int *v,int n){
    assert(level==65535 && n==4);
    if(opt==-5)return 0;
    struct timeval tv={*v/1000,*v%1000*1000};
    return setsockopt(s,SOL_SOCKET,opt==0x1005?SO_SNDTIMEO:SO_RCVTIMEO,&tv,sizeof tv);
}
ABI int win_send(Q s,H b,int n,int f){return send(s,b,n,f);}
ABI int win_sendto(Q s,H b,int n,int f,H d,int l){struct sockaddr_in x;return sendto(s,b,n,f,loop_addr(d,&x),l);}
ABI int win_recv(Q s,H b,int n,int f){return recv(s,b,n,f);}
ABI int win_recvfrom(Q s,H b,int n,int f,H d,socklen_t *l){return recvfrom(s,b,n,f,d,l);}
ABI int win_ioctlsocket(Q s,U req,U *v){assert(req==0x8004667e);return ioctl(s,FIONBIO,v);}
ABI int win_WSAGetLastError(void){return errno==EINPROGRESS?10035:-1;}
ABI int win_select(int n,Set *r,Set *w,Set *e,const int *t){
    assert(n==0);
    int s=(r?r:w)->fd[0];fd_set a,b;FD_ZERO(&a);FD_ZERO(&b);FD_SET(s,&a);FD_SET(s,&b);
    struct timeval tv={t[0],t[1]};
    int k=select(s+1,r?&a:0,w?&a:0,e?&b:0,&tv);
    if(e)e->n=FD_ISSET(s,&b)?1:0;
    return k;
}
typedef U (ABI *Task)(H);
struct Thread {Task task;H arg;int done;};
static void *runner(H p){struct Thread *t=p;t->task(t->arg);__atomic_store_n(&t->done,1,5);return 0;}
ABI H win_CreateThread(H attr,Q stack,Task task,H arg,U f,U *id){
    (void)attr;(void)stack;(void)f;(void)id;
    createdThreads++;if(test==51 || test==88){assert(timeOffset>=5000);return 0;}if(test==35){assert(timeOffset>=140000);return 0;}
    struct Thread *t=calloc(1,sizeof *t);t->task=task;t->arg=arg;
    pthread_t p;assert(!pthread_create(&p,0,runner,t));pthread_detach(p);return t;
}
ABI U win_WaitForSingleObject(H h,U ms){
    if(test==70 && ms==3000){assert(requestedStop && h==(H)103);return 0;}
    assert(!ms);
    if((test==45 || test==46 || boot_ok()) && h==(H)103)return requestedStop?0:258;
    if((test==45 || test==46 || boot_ok()) && h==(H)102)return 0;
    return __atomic_load_n(&((struct Thread*)h)->done,5)?0:258;
}
int main(int argc,char **argv){
    assert(argc==2);test=atoi(argv[1]);
    if(test==8)names[0][0]=0;
    if(test==27 || test==29){savedTray[0]=1;savedTray[1]=0;savedTray[2]=test==29;}
    if(test==28)failTray=1;
    if(test>=11){
        run=1;lastProfile.valid=lastProfile.data.version=1;
        copy(lastProfile.data.url,u"udp://127.0.0.1:55331");
        copy(lastProfile.data.rules,u"- test.invalid");
        copy(lastProfile.guid,u"{99999999-3434-5656-7878-909012121212}");
        if(test==33){
            lastProfile.data.idx=9;lastProfile.data.version=3;
            copy(lastProfile.data.url,u"https://dns.nextdns.io/demo33/PC%20de%20Jo%C3%A3o");
            copy(lastProfile.data.ips,u"45.90.28.0 45.90.30.0");
        }
        if(test==88 || test==89){
            copy(lastProfile.guid,guid);copy(lastProfile.label,u"Ethernet");
            lastProfile.data.version=test==88?7:5;
            lastProfile.data.idx=9;copy(lastProfile.data.url,u"https://dns.nextdns.io/abc123/PC");
            copy(lastProfile.data.ips,u"45.90.28.0");
        }
        if(test==12)lastProfile.data.idx=500;
        if(test==43)lastProfile.data.version=4;
        if(test==56)lastProfile.data.version=2;
        if(test==51 || test==52){
            lastProfile.data.version=6;lastProfile.data.idx=9;
            copy(lastProfile.label,u"X-VPN Adapter");
            copy(lastProfile.data.url,u"https://dns.nextdns.io/demo51/PC");
            copy(lastProfile.data.ips,u"45.90.28.0 45.90.30.0");
        }
        if(test==30 || test==32 || test==34 || test==36 || test==37)openChoice=0;
        if(test==54)run=0;
        if(test==46)copy(lastProfile.label,u"X-VPN Adapter");
        if(test==44 || test==45 || test==46 || boot_ui()){lastProfile.data.version=2;copy(lastProfile.guid,guid);run=0;scheduled=marker=1;}
        if(test==35){
            copy(lastProfile.guid,guid);lastProfile.data.version=4;lastProfile.data.idx=9;
            copy(lastProfile.data.url,u"https://dns.nextdns.io/demo35");
            copy(lastProfile.data.ips,u"45.90.28.0");
        }
        if(test==13 || test==40){lastProfile.local=1;run=0;scheduled=marker=1;}
    }
    expected=test==2?17:test==4?16:test==5?12:test==7?15:0;
    if(test>=14)expected=test==15?18:test==16?19:test==17?13:0;
    if(test>=19)expected=test==20?17:test==22||test==23?13:test==25?12:test==26?19:0;
    if(test==49)expected=17;
    if(test==50 || test==86)expected=13;
    if(test==87)expected=18;
    if(boot_helper() || boot_ui()){
        interrupted();
        if(boot_helper()){
            int ok=test==57 || test==58 || test==67 || test==69 || test==80 || test==81;
            expected=ok?0:test==63?11:test==64?12:test==82?18:20;
        }
        if(boot_ui()){
            copy(lastProfile.label,u"X-VPN Adapter");
            if(test==72)copy(lastProfile.guid,lanGuid);
        }
    }
    win_start();abort();
}
// Smoke test for startup, page switching and reading user input, without GDI.
static struct {W text[1024];int visible,enabled,list,selection;} widget[96];
typedef long long (ABI *Proc)(H,U,Q,Q);
static Proc dispatch;
ABI U win_RegisterClassW(void *p){dispatch=*(Proc*)((char*)p+8);assert(dispatch);return 1;}
ABI H win_CreateWindowExW(U ext,S cls,S text,U style,int x,int y,int w,int h,H parent,Q id,H inst,H data){
    (void)ext;(void)style;(void)inst;(void)data;
    if(!parent){assert(eq(cls,u"BrisaDNS.Native"));return (H)90;}
    assert(parent==(H)90 && id>0 && id<90 && x>=0 && x+w<=1080 && y>=0 && (y+h<=722||eq(cls,u"COMBOBOX")));
    copy(widget[id].text,text);return (H)id;
}
ABI int win_GetWindowTextW(Q id,W *dst,int cap){
    int k=0;while(k<cap-1 && widget[id].text[k]){dst[k]=widget[id].text[k];k++;}
    dst[k]=0;return k;
}
ABI int win_SetWindowTextW(Q id,S s){copy(widget[id].text,s);return 1;}
ABI Q win_SendMessageW(Q id,U m,Q wp,Q lp){
    (void)lp;
    if(m==0x184)widget[id].list=0;
    if(m==0x180)return widget[id].list++;
    if(m==0x186){assert((int)wp<widget[id].list);widget[id].selection=wp;}
    if(m==0x188)return widget[id].selection;
    if(m==0x14b)widget[id].list=0;
    if(m==0x143)return widget[id].list++;
    if(m==0x14e){assert((int)wp<widget[id].list);widget[id].selection=wp;}
    if(m==0x147)return widget[id].selection;
    if(m==0x100c)return (Q)-1;
    return 0;
}
ABI int win_ShowWindow(Q id,U show){
    if(id==90 && show)mainShown++;
    widget[id].visible=!!show;return 1;
}
ABI int win_IsWindowVisible(Q id){return widget[id].visible;}
ABI int win_SetForegroundWindow(Q id){assert(id==90);return 1;}
ABI U win_RegisterWindowMessageW(S name){assert(eq(name,u"TaskbarCreated"));return 0xc012;}
ABI H win_LoadIconW(H mod,Q id){assert(mod && id>0 && id<=7);return (H)id;}
ABI int win_Shell_NotifyIconW(U op,Note *v){
    assert(sizeof(Note)==976 && v->cb==sizeof(Note) && v->win==(H)90 && v->id==1 && op<3);
    if(failTray)return 0;
    if(op==2)return 1;
    assert(v->msg==0x8020);
    if(v->flags==0x10){
        assert(op==1 && added && v->title[0] && v->info[0] && (v->flags2&0x80));
        assert(!has(v->info,u"https://") && !has(v->info,u"example.com"));
        notices++;alert=*v;
    }else{
        assert(v->flags==7 && (Q)v->icon>=2 && (Q)v->icon<=7 && has(v->tip,u"Brisa DNS"));
        if(!op)added++;
        refreshCount++;latest=*v;icon=(Q)v->icon;
    }
    return 1;
}
ABI int win_EnableWindow(Q id,int enabled){widget[id].enabled=enabled;return 1;}
ABI int win_GetSystemMetrics(int which){return which?1080:1920;}
ABI int win_GetDeviceCaps(H dc,U metric){(void)dc;assert(metric==88);return 96;}
ABI H win_LocalFree(H data){(void)data;return 0;}
ABI Q win_ok(void){return 1;}
ABI void win_GetLocalTime(void *p){memset(p,0,16);}
static pthread_rwlock_t *rw(H *key){
    static pthread_mutex_t init=PTHREAD_MUTEX_INITIALIZER;
    pthread_mutex_lock(&init);if(!*key){*key=malloc(sizeof(pthread_rwlock_t));assert(!pthread_rwlock_init(*key,0));}
    pthread_mutex_unlock(&init);return *key;
}
ABI void win_AcquireSRWLockExclusive(H *k){assert(!pthread_rwlock_wrlock(rw(k)));}
ABI void win_AcquireSRWLockShared(H *k){assert(!pthread_rwlock_rdlock(rw(k)));}
ABI void win_ReleaseSRWLockExclusive(H *k){assert(!pthread_rwlock_unlock(rw(k)));}
ABI void win_ReleaseSRWLockShared(H *k){assert(!pthread_rwlock_unlock(rw(k)));}
ABI unsigned char win_TryAcquireSRWLockExclusive(H *k){return !forceBusy && !pthread_rwlock_trywrlock(rw(k));}
static void click(int id){dispatch((H)90,0x111,id,0);}
static void save_service(S label,S url){
    click(57);copy(widget[53].text,label);copy(widget[55].text,url);click(59);
}
static void verify_dns(int tcp,unsigned char value){
    unsigned char question[]={0,29,0x12,0x34,1,0,0,1,0,0,0,0,0,0,6,'s','w','i','t','c','h',4,'t','e','s','t',0,0,1,0,1};
    unsigned char out[64]={0};
    assert(sizeof(question)==31 && send(tcp,question,sizeof question,0)==31);
    assert(recv(tcp,out,47,MSG_WAITALL)==47 && out[1]==45 && out[2]==0x12 && out[3]==0x34);
    assert(out[46]==value);
}
static void wait_change(void){
    assert(!widget[6].enabled);
    for(int i=0;i<500 && !widget[6].enabled;i++){dispatch((H)90,0x113,1,0);usleep(5000);}
    assert(widget[6].enabled && eq(widget[6].text,u"Desconectar"));
}
static void live_change(void){
    int tcp=socket(AF_INET,SOCK_STREAM,0);
    struct timeval tv={5,0};setsockopt(tcp,SOL_SOCKET,SO_RCVTIMEO,&tv,sizeof tv);
    struct sockaddr_in addr={.sin_family=AF_INET,.sin_port=htons(5354),.sin_addr.s_addr=htonl(INADDR_LOOPBACK)};
    assert(!connect(tcp,(struct sockaddr*)&addr,sizeof addr));
    verify_dns(tcp,1);
    click(46);assert(widget[52].visible && widget[52].list==5);
    save_service(u"Outra conta",u"udp://127.0.0.1:55332");
    save_service(u"Indisponível",u"udp://127.0.0.1:55333");
    assert(booksWritten==2 && widget[52].list==7);
    click(1);assert(eq(widget[47].text,u"Indisponível") && eq(widget[48].text,u"Outra conta"));
    click(47);wait_change();
    assert(preferencesWritten==0 && lastWritten==1 && eq(widget[11].text,u"udp://127.0.0.1:55331"));
    verify_dns(tcp,1);
    forceBusy=1;click(611);wait_change();forceBusy=0;
    assert(lastWritten==1 && !preferencesWritten);verify_dns(tcp,1);
    click(48);wait_change();
    assert(preferencesWritten==1 && lastWritten==2 && !widget[48].enabled);
    assert(eq(widget[11].text,u"udp://127.0.0.1:55332") && eq(latestPrefs.url,widget[11].text));
    assert(eq(latestPrefs.rules,u"- test.invalid") && !called);
    verify_dns(tcp,2);verify_dns(tcp,2);close(tcp);
    puts("Live switch passed: old TCP session, failed candidate, busy timeout, new answer, cache reset and login");
}
static void type_edit(int id,S value){
    copy(widget[id].text,value);
    dispatch((H)90,0x111,0x3000000|id,0);
    dispatch((H)90,0x111,0x2000000|id,0);
}
ABI int win_GetMessageW(void){
    if(boot_ui()){
        assert(backup==4200 && !consentPrompts && !called && !lastWritten);
        if(test==75){
            assert(mainShown && !createdThreads && eq(widget[6].text,u"Cancelar"));click(6);
        }else if(test==76){
            assert(!createdThreads && icon==4);timeOffset+=610000;dispatch((H)90,0x113,1,0);
        }else if(test==79){
            assert(createdThreads==1);copy(names[0],u"192.0.2.98");
        }
        if(boot_ok() || test==71 || test==79){
            if(test==74)assert(!createdThreads);
            for(int i=0;i<400 && !consentPrompts && icon!=7;i++){
                timeOffset+=80;dispatch((H)90,0x113,1,0);usleep(10000);
            }
            assert(consentPrompts==(test!=79) && !lastWritten && !called);
            if(boot_ok()){
                assert(!mainShown && icon==3 && eq(widget[6].text,u"Desconectar"));
                query_during_resume(1);
                if(test==78)assert(bindCalls>=3);
                if(test==70){
                    assert(dispatch((H)90,0x11,0,0)==1 && !requestedStop);
                    dispatch((H)90,0x16,0,0);assert(!requestedStop);
                    dispatch((H)90,0x16,1,0);assert(requestedStop);
                    backup=0; // helper's restore after the stop event
                }else{
                    click(6);assert(requestedStop);
                    for(int j=0;j<200 && icon!=2;j++){dispatch((H)90,0x113,1,0);usleep(10000);}
                    assert(!backup && icon==2);
                }
                puts("Interrupted login passed: saved profile, loopback, one consent and shutdown");return 0;
            }
            for(int i=0;i<200 && icon!=7;i++){dispatch((H)90,0x113,1,0);usleep(10000);}
        }else assert(!createdThreads);
        timeOffset+=620000;dispatch((H)90,0x113,1,0);
        assert(icon==7 && widget[5].enabled && consentPrompts==(test==71) && !called);
        assert(eq(widget[6].text,u"Retomar") && widget[6].enabled);
        puts("Recovery held: no automatic overwrite or repeated consent");return 0;
    }
    if(test==88 || test==89){
        assert(!mainShown && icon==4 && !called && !createdThreads);
        assert(eq(widget[11].text,u"https://dns.nextdns.io/abc123") && eq(widget[65].text,u"PC"));
        timeOffset+=5500;dispatch((H)90,0x113,1,0);
        if(test==88){
            assert(widget[36].selection==5 && widget[7].selection==0 && !widget[44].visible);
            assert(createdThreads==1 && routeCalls>=2 && !called);
        }else{
            assert(widget[36].selection==3 && widget[44].visible && !routeCalls && !createdThreads);
            click(6);assert(icon==2 && !called);
        }
        puts("Single startup passed: saved physical adapter waits for route, previous pair never downgraded");return 0;
    }
    if(test==56){
        assert(!mainShown && icon==4 && widget[36].selection==0 && !createdThreads && !consentPrompts);
        assert(eq(widget[11].text,lastProfile.data.url) && widget[7].selection==-1);
        click(6);assert(icon==2 && !called);
        puts("Missing mode passed: saved compatibility restored without guessing the adapter");return 0;
    }
    if(test==51 || test==52){
        assert(!mainShown && icon==4 && !createdThreads && !called && widget[7].selection==0);
        assert(eq(widget[11].text,u"https://dns.nextdns.io/demo51") && eq(widget[65].text,u"PC") && widget[44].visible);
        timeOffset+=5500;dispatch((H)90,0x113,1,0);
        if(test==51){
            assert(widget[44].selection==0 && routeCalls>=3 && createdThreads==1 && !called);
            puts("Paired login passed: X-VPN recreated, pinned alternate route, saved LAN and NextDNS");
        }else{
            assert(widget[44].selection==-1 && !routeCalls && !createdThreads && !called);
            click(6);assert(!called && icon==2);
            puts("Missing LAN passed: no substitute adapter selected");
        }
        return 0;
    }
    if(test==53 || test==54 || test==55){
        assert(mainShown==1 && !consentPrompts && !createdThreads);
        if(test==54){
            assert(icon==2 && eq(widget[6].text,u"Conectar"));click(26);assert(!widget[77].visible);
        }else{
            assert(icon==4 && eq(widget[6].text,u"Cancelar"));click(6);click(26);
            assert(widget[77].visible && widget[77].enabled && widget[76].enabled);
            click(77);assert(!openChoice);click(77);assert(openChoice==1);
            dispatch((H)90,0x8021,0,0);assert(!createdThreads && !consentPrompts && icon==2);
        }
        puts("Opening preference passed: plain Run command, cancel and disabled registration");return 0;
    }
    if(test==44 || test==45 || test==46 || boot_ui()){
        assert(mainShown==(test==46) && !run && marker && !lastWritten && !called);
        if(test==46){
            assert(!createdThreads && icon==4 && eq(widget[6].text,u"Cancelar"));
            assert(eq(widget[11].text,lastProfile.data.url));
            timeOffset+=2500;dispatch((H)90,0x113,1,0);
        }
        for(int i=0;i<300 && !consentPrompts;i++){dispatch((H)90,0x113,1,0);usleep(10000);}
        assert(consentPrompts==1 && !called && !backup);
        if((test==45 || test==46 || boot_ok())){
            assert(mainShown==(test==46) && lastWritten==(test!=46) && icon==3 && eq(widget[6].text,u"Desconectar"));
            if(test==46){
                click(35);assert(widget[78].visible && widget[78].enabled && !widget[81].visible);
                for(int j=1;j<=2;j++){
                    testingGame=j;click(78);assert(!widget[78].enabled);
                    for(int k=0;k<300 && gameReports!=j;k++){dispatch((H)90,0x113,1,0);usleep(10000);}
                    assert(gameReports==j && canaryRequests==j && cleanups==j && icon==3);
                    testingGame=0;
                }
                puts("Game preflight passed: active UDP loopback, Windows canary, site test and missing path");
                click(1);
            }
            click(6);assert(requestedStop);
        }else assert(mainShown==1 && !lastWritten && !requestedStop);
        for(int i=0;i<200 && !eq(widget[6].text,u"Conectar");i++){dispatch((H)90,0x113,1,0);usleep(10000);}
        timeOffset+=610000;dispatch((H)90,0x113,1,0);
        assert(consentPrompts==1 && eq(widget[6].text,u"Conectar") && icon==2 && !called && !backup);
        if(test==46)puts("Plain launch passed: previous compatibility profile reconnected without --login, one consent, no profile rewrite");
        puts(test==44?"Consent cancel passed: no retry or automatic change":"Consent granted passed: saved adapter, ready event, disconnect");
        return 0;
    }
    if(test==41 || test==42){
        assert(!mainShown && icon==4 && !called && !createdThreads && !lastWritten);
        timeOffset+=2000;dispatch((H)90,0x113,1,0);
        assert(!mainShown && icon==4 && !called && !createdThreads && !lastWritten);
        timeOffset+=4000;dispatch((H)90,0x113,1,0);
        timeOffset+=25000;dispatch((H)90,0x113,1,0);
        if(test==41){
            assert(!mainShown && icon==4 && eq(widget[11].text,lastProfile.data.url));
            click(6);
        }else assert(mainShown && icon==2 && !eq(widget[11].text,lastProfile.data.url));
        assert(!called && !createdThreads && !lastWritten && run);
        puts("DPAPI passed: no alternate profile, no adapter change and no saved data overwritten");return 0;
    }
    if(test==43){
        assert(mainShown && icon==2 && !called && !createdThreads && !lastWritten);
        puts("Mode mismatch passed: no downgrade to the current protection mode");return 0;
    }
    if(test==35){
        assert(!mainShown && widget[7].selection==-1 && icon==4 && !routeCalls && !createdThreads);
        timeOffset+=130000;dispatch((H)90,0x113,1,0);
        assert(widget[7].selection==0 && routeCalls && !createdThreads && !called && icon==4);
        timeOffset+=10000;dispatch((H)90,0x113,1,0);
        assert(routeCalls>=6 && createdThreads==1 && !called);
        puts("Delayed VPN passed: missing adapter, wrong route, correct route, one probe requested");return 0;
    }
    if(test==36 || test==37 || test==39){
        if(test==36){
            click(26);assert(widget[76].visible && widget[76].enabled);click(76);
        }else if(test==37)dispatch((H)90,0x8021,0,0);
        assert(eq(widget[6].text,u"Cancelar") && eq(widget[11].text,lastProfile.data.url) && !createdThreads);
        click(6);dispatch((H)90,0x8021,0,0);
        timeOffset+=150000;dispatch((H)90,0x113,1,0);
        assert(eq(widget[6].text,u"Conectar") && !called && !createdThreads);
        puts("Login passed: saved connection, cancel and duplicate login");return 0;
    }
    if(test==40){
        assert(!mainShown && createdThreads==1 && !lastWritten);
        for(int i=0;i<400 && !lastWritten;i++){timeOffset+=30;dispatch((H)90,0x113,1,0);usleep(10000);}
        assert(bindCalls>=3 && lastWritten==1 && !called && eq(widget[6].text,u"Desconectar"));
        click(6);
        for(int i=0;i<200 && !eq(widget[6].text,u"Conectar");i++){dispatch((H)90,0x113,1,0);usleep(10000);}
        assert(eq(widget[6].text,u"Conectar"));
        puts("Busy port passed: bind initially failed, retry connected the local proxy");return 0;
    }
    if(test==32){
        assert(!nameReads && !widget[68].visible && !widget[65].visible);
        click(46);click(62);assert(widget[68].visible && widget[69].visible && widget[70].visible);
        assert(!*widget[68].text && !nameReads);
        type_edit(55,u"demo31");type_edit(68,u"Outro aparelho");
        type_edit(55,u"dEMo32");assert(!*widget[68].text);click(69);
        assert(eq(widget[68].text,u"PC-GAMES") && nameReads==1 && !booksWritten);
        click(59);click(60);
        assert(booksWritten==1 && preferencesWritten==1 && eq(latestPrefs.url,u"https://dns.nextdns.io/demo32/PC-GAMES"));
        assert(eq(widget[11].text,u"https://dns.nextdns.io/demo32") && eq(widget[65].text,u"PC-GAMES"));
        click(1);click(48);assert(eq(latestPrefs.url,u"https://cloudflare-dns.com/dns-query") && !*widget[65].text);
        click(47);assert(eq(widget[65].text,u"PC-GAMES") && eq(latestPrefs.url,u"https://dns.nextdns.io/demo32/PC-GAMES"));
        click(46);type_edit(68,u"Máquina de João + 1");click(59);click(60);
        assert(eq(latestPrefs.url,u"https://dns.nextdns.io/demo32/M%C3%A1quina%20de%20Jo%C3%A3o%20%2B%201"));
        assert(eq(widget[68].text,u"Máquina de João + 1") && eq(widget[65].text,widget[68].text));
        click(70);click(59);click(60);assert(eq(latestPrefs.url,u"https://dns.nextdns.io/demo32"));
        assert(!*widget[65].text && !*widget[68].text && nameReads==1);
        assert(!notices && !has(latest.tip,u"PC-GAMES") && !has(latest.tip,u"demo32"));
        puts("Device profile passed: opt-in, label, Unicode, quick switch, other provider and removal");
        return 0;
    }
    if(test==33){
        assert(!mainShown && !nameReads && !called && !notices && icon==4);
        assert(eq(widget[11].text,u"https://dns.nextdns.io/demo33") && eq(widget[65].text,u"PC de João"));
        assert(!widget[66].enabled && !widget[67].enabled && !has(latest.tip,u"João"));
        timeOffset+=610000;dispatch((H)90,0x113,1,0);
        assert(!called && !nameReads && !has(alert.info,u"João") && !has(alert.info,u"demo33"));
        click(2);click(15);assert(eq(latestPrefs.url,lastProfile.data.url));
        puts("Device login passed: persisted profile and no fresh hostname read");
        return 0;
    }
    if(test==34){
        click(2);assert(!widget[65].visible);
        widget[10].selection=9;dispatch((H)90,0x111,0x1000a,0);
        assert(widget[65].visible && widget[66].visible && widget[67].visible);
        type_edit(11,u"https://dns.nextdns.io/demo34/PC%20Antigo");
        assert(eq(widget[65].text,u"PC Antigo") && eq(widget[11].text,u"https://dns.nextdns.io/demo34"));
        denyName=1;click(66);assert(nameReads==1 && eq(widget[65].text,u"PC Antigo"));
        denyName=0;click(66);click(15);assert(nameReads==2 && eq(latestPrefs.url,u"https://dns.nextdns.io/demo34/PC-GAMES"));
        type_edit(11,u"demo35");assert(!*widget[65].text);
        click(15);assert(eq(latestPrefs.url,u"https://dns.nextdns.io/demo35"));
        type_edit(65,u"PC/2");click(15);assert(preferencesWritten==2);
        click(67);click(15);assert(eq(latestPrefs.url,u"https://dns.nextdns.io/demo35"));
        type_edit(11,u"https://dns.nextdns.io/demo35/%FF");click(15);assert(preferencesWritten==3);
        click(67);click(15);assert(preferencesWritten==4 && eq(latestPrefs.url,u"https://dns.nextdns.io/demo35"));
        type_edit(11,u"https://dns.nextdns.io.invalid/demo35");click(66);click(15);assert(preferencesWritten==4);
        widget[10].selection=1;dispatch((H)90,0x111,0x1000a,0);click(15);
        assert(!widget[65].visible && !widget[66].visible && !*widget[65].text);
        assert(eq(latestPrefs.url,u"https://dns.adguard-dns.com/dns-query"));
        puts("Device editor passed: paste, read failure, removal and cross-profile isolation");
        return 0;
    }
    if(test==30){
        assert(mainShown==1 && icon==2 && !notices && widget[90].visible);
        click(46);assert(widget[62].visible);click(62);
        assert(eq(widget[53].text,u"NextDNS") && widget[54].selection==9);
        assert(!widget[55].text[0] && eq(widget[56].text,u"45.90.28.0 45.90.30.0"));
        click(59);assert(!booksWritten);
        copy(widget[55].text,u"https://dns.nextdns.io.invalid/abcd12");click(59);assert(!booksWritten);
        copy(widget[55].text,u"  C2ke6y ");click(59);
        assert(booksWritten==1 && eq(widget[47].text,u"NextDNS") && eq(widget[55].text,u"https://dns.nextdns.io/c2ke6y"));
        click(60);assert(preferencesWritten==1 && eq(latestPrefs.url,u"https://dns.nextdns.io/c2ke6y"));
        assert(eq(latestPrefs.ips,u"45.90.28.0 45.90.30.0") && latestPrefs.idx==9);
        click(62);assert(eq(widget[53].text,u"NextDNS 2"));
        copy(widget[55].text,u"https://dns.nextdns.io/demo02/PC%20Casa");click(59);
        assert(booksWritten==2 && eq(widget[47].text,u"NextDNS 2") && eq(widget[48].text,u"NextDNS"));
        click(2);widget[10].selection=9;dispatch((H)90,0x111,0x1000a,0);
        copy(widget[11].text,u"demo03");click(15);
        assert(preferencesWritten==2 && eq(latestPrefs.url,u"https://dns.nextdns.io/demo03"));
        assert(!called && !notices && icon==2 && !has(latest.tip,u"demo03"));
        puts("NextDNS passed: dedicated button, two IDs, DoH URL, bootstrap, bad hostname, quick selection and server editor");
        return 0;
    }
    if(test==27 || test==28 || test==29){
        assert(widget[90].visible==(test!=29) && !notices);
        if(test==28){
            assert(!added);failTray=0;timeOffset+=4000;
            dispatch((H)90,0x113,1,0);assert(added==1 && widget[90].visible);
        }
        assert(added && icon==4);
        timeOffset+=610000;dispatch((H)90,0x113,1,0);
        assert(icon==2 && !called && notices==(test==28));
        assert(widget[90].visible);
        return 0;
    }
    if(test==11){
        assert(!mainShown && icon==4 && !notices);
        assert(eq(widget[11].text,u"udp://127.0.0.1:55331"));
        assert(eq(widget[16].text,u"- test.invalid"));
        timeOffset+=500;dispatch((H)90,0x113,1,0);
        assert(widget[7].selection==-1 && eq(widget[6].text,u"Cancelar"));
        timeOffset+=130000;dispatch((H)90,0x113,1,0);
        assert(!called && icon==4 && eq(widget[6].text,u"Cancelar"));
        timeOffset+=480000;dispatch((H)90,0x113,1,0);
        assert(!called && eq(widget[6].text,u"Conectar"));
        assert(timerInterval==200 && priorityChanges==2);
        assert(mainShown && icon==2 && notices==1 && has(alert.title,u"Falha ao conectar"));
        dispatch((H)90,0x8020,1,0x405);assert(widget[90].visible);
        return 0;
    }
    if(test==12){assert(mainShown && !notices && icon==2);assert(eq(widget[6].text,u"Conectar") && !called);return 0;}
    if(test==13){
        assert(!mainShown && !widget[90].visible && added && icon==4 && !notices);
        assert(priorityChanges==2 && timerInterval==50 && adapterCalls==1 && createdThreads==1 && !run && marker);
        puts("Fast login passed: first probe started before message loop, one adapter read, high then normal priority");
        timeOffset+=500;
        for(int i=0;i<300 && !lastWritten;i++){dispatch((H)90,0x113,1,0);usleep(10000);}
        assert(lastWritten==1 && !called && widget[7].selection==1 && eq(widget[6].text,u"Desconectar"));
        assert(!mainShown && notices==1 && has(alert.title,u"Proxy local conectado") && icon==6);
        assert(has(latest.tip,u"Proxy local ativo"));
        dispatch((H)90,0xc012,0,0);assert(added==2 && notices==1 && icon==6);
        dispatch((H)90,0x8020,1,0x202);assert(mainShown==1);
        live_change();assert(notices==1 && icon==6);
        dispatch((H)90,0x5,1,0);assert(!widget[90].visible);
        dispatch((H)90,0x111,6,0);
        for(int i=0;i<100 && !eq(widget[6].text,u"Conectar");i++){dispatch((H)90,0x113,1,0);usleep(10000);}
        assert(eq(widget[6].text,u"Conectar"));
        assert(notices==2 && icon==2 && has(alert.title,u"Proxy local desconectado"));
        assert(has(latest.tip,u"DNS desconectado") && !widget[90].visible);
        puts("Tray passed: hidden login, proxy online, Explorer restart, open, minimize, disconnect, no duplicates");
        return 0;
    }
    if(test==10){
        assert(eq(widget[47].text,u"Cloudflare") && !widget[47].enabled && widget[48].enabled);
        click(51);assert(eq(widget[47].text,u"Control D") && !widget[48].visible);
        click(51);click(48);assert(preferencesWritten==1 && !widget[48].enabled);
        assert(eq(widget[11].text,u"https://dns.adguard-dns.com/dns-query"));
        click(46);assert(widget[52].visible && widget[52].list==5);
        save_service(u"Foco",u"https://dns.nextdns.io/demo1");assert(!booksWritten);
        click(57);copy(widget[53].text,u"Foco");copy(widget[55].text,u"https://dns.nextdns.io/demo1");copy(widget[56].text,u"45.90.28.0");
        click(59);assert(booksWritten==1 && widget[52].list==6 && eq(widget[47].text,u"Foco"));
        copy(widget[53].text,u"Foco 2");click(59);assert(booksWritten==2 && widget[52].list==6);
        refuseBook=1;copy(widget[53].text,u"Erro");click(59);assert(eq(widget[47].text,u"Foco 2"));
        refuseBook=0;click(58);assert(widget[52].list==5 && booksWritten==3);
        click(1);assert(!widget[48].enabled && !called);
        dispatch((H)90,0x111,35,0);
        assert(widget[36].visible && widget[36].list==6 && widget[36].selection==1);
        assert(widget[71].visible && has(widget[71].text,u"Edge pr"));
        click(71);assert(!edgeOption && eq(widget[71].text,u"Edge restrito"));click(71);assert(edgeOption==1);
        assert(widget[42].visible && widget[43].visible && !widget[39].enabled);
        dispatch((H)90,0x111,40,0);assert(eq(widget[40].text,u"Modo claro"));
        dispatch((H)90,0x111,40,0);assert(eq(widget[40].text,u"Modo escuro"));
        dispatch((H)90,0x111,41,0);assert(eq(widget[41].text,u"Sair da tela cheia"));
        dispatch((H)90,0x111,41,0);assert(eq(widget[41].text,u"Tela cheia   F11"));
        dispatch((H)90,0x111,37,0);assert(eq(widget[37].text,u"Cache desligado"));
        widget[36].selection=2;dispatch((H)90,0x111,0x10024,0);
        assert(widget[7].selection==-1 && !widget[31].enabled && !widget[34].enabled);
        dispatch((H)90,0x111,6,0);assert(!called && eq(widget[6].text,u"Conectar"));
        widget[36].selection=3;dispatch((H)90,0x111,0x10024,0);
        assert(widget[81].visible && !widget[81].enabled && eq(widget[81].text,u"Preferir IPv4"));
        widget[36].selection=4;dispatch((H)90,0x111,0x10024,0);
        assert(!widget[81].visible);
        assert(!widget[71].enabled && widget[44].list==1 && eq(widget[71].text,u"Edge livre"));
        widget[36].selection=5;dispatch((H)90,0x111,0x10024,0);
        assert(widget[81].visible && !widget[81].enabled && widget[71].enabled);
        click(1);assert(!widget[44].visible && widget[7].selection==0 && !widget[81].visible);
        click(35);assert(widget[81].visible && widget[36].selection==5);
        widget[36].selection=3;dispatch((H)90,0x111,0x10024,0);
        assert(widget[45].visible && widget[44].list==1 && widget[44].selection==0);
        dispatch((H)90,0x111,1,0);assert(widget[44].visible && widget[7].selection==-1);
        dispatch((H)90,0x111,6,0);assert(!called && eq(widget[6].text,u"Conectar"));
        dispatch((H)90,0x111,35,0);
        widget[36].selection=1;dispatch((H)90,0x111,0x10024,0);
        dispatch((H)90,0x111,26,0);assert(widget[27].visible);
        assert(widget[63].visible && widget[64].visible && eq(widget[63].text,u"Desativar"));
        click(63);assert(savedTray[0]==1 && !savedTray[1] && savedTray[2]==1);
        click(64);assert(!savedTray[2] && eq(widget[64].text,u"Ativar") && !run);
        refusePrefs=1;click(63);assert(!savedTray[1] && eq(widget[63].text,u"Ativar"));
        refusePrefs=0;click(63);click(64);assert(savedTray[1] && savedTray[2]);
        dispatch((H)90,0x111,27,0);assert(run);
        assert(widget[74].visible && !scheduled && !marker);
        denyCreate=0;denyMarker=1;click(74);assert(run && !scheduled && !marker);
        denyMarker=0;click(74);assert(!run && scheduled && marker && !widget[74].visible);
        denyDelete=1;click(27);assert(scheduled && marker && !run);
        denyDelete=0;click(27);assert(!scheduled && !marker && !run);
        click(27);assert(!run && scheduled && marker);
        int before=taskReads;
        scheduled=0;click(26);assert(widget[75].visible && !widget[76].enabled && taskReads>before);
        click(75);assert(scheduled && marker && !run);
        taskOff=1;click(26);click(75);assert(!taskOff && scheduled && marker && !run);
        badCommand=1;click(26);click(75);assert(!badCommand && scheduled && marker && !run);
        oldPath=1;click(26);assert(widget[75].visible);click(75);assert(!oldPath && scheduled && marker && !run);
        denyRead=1;click(75);assert(!scheduled && !marker && run);
        denyRead=0;click(75);assert(scheduled && marker && !run);
        puts("Repair passed: missing, disabled, modified, moved, unreadable and fallback registration");
        scheduled=0;click(27);assert(!scheduled && !marker && !run);
        puts("Login task passed: create, legacy upgrade, denied registration, rollback, denied and repeated removal");
        dispatch((H)90,0x111,28,0);
        dispatch((H)90,0x111,25,0);assert(widget[33].visible && widget[33].list==6 && widget[73].visible);
        click(73);
        dispatch((H)90,0x111,4,0);assert(widget[29].visible && widget[29].list==5);
        widget[29].selection=4;dispatch((H)90,0x111,0x1001d,0);
        dispatch((H)90,0x111,19,0);assert(eq(widget[19].text,u"Parar registro"));
        dispatch((H)90,0x111,19,0);return 0;
    }
    assert(widget[1].visible && widget[6].visible && widget[6].enabled && !widget[10].visible);
    assert(widget[7].list==2 && widget[10].list==14);
    assert(widget[79].visible && widget[80].visible);
    click(80);assert(widget[52].visible && !widget[79].visible);
    click(1);click(79);assert(widget[36].visible && !widget[80].visible);
    int tabs[]={1,46,2,3,4,25,35,26};
    for(int i=0;i<8;i++){
        click(tabs[i]);assert(widget[40].visible && widget[41].visible && widget[5].visible);
    }
    click(1);assert(!called && widget[6].enabled);
    puts("Navigation passed: eight sections, global theme and full screen, network and quick links");
    assert(eq(widget[11].text,u"https://cloudflare-dns.com/dns-query"));
    dispatch((H)90,0x111,2,0);
    assert(widget[10].visible && !widget[6].visible);
    widget[10].selection=13;dispatch((H)90,0x111,0x1000a,0);
    assert(eq(widget[11].text,u"https://freedns.controld.com/p2") && eq(widget[12].text,u"76.76.2.11 76.76.10.11"));
    widget[10].selection=12;dispatch((H)90,0x111,0x1000a,0);
    assert(!widget[11].text[0] && !widget[12].text[0]);
    widget[10].selection=9;dispatch((H)90,0x111,0x1000a,0);
    assert(!widget[11].text[0] && eq(widget[12].text,u"45.90.28.0 45.90.30.0"));
    dispatch((H)90,0x111,3,0);
    assert(widget[16].visible && !widget[11].visible);
    copy(widget[16].text,u"- test.invalid");dispatch((H)90,0x111,17,0);
    dispatch((H)90,0x111,4,0);assert(widget[21].visible && !widget[16].visible);
    dispatch((H)90,0x111,1,0);assert(widget[6].visible && !widget[21].visible);
    return 0;
}

ABI int win_GetMonitorInfoW(H monitor,int *info){
    assert(monitor && info[0]==40);info[1]=info[2]=0;info[3]=1920;info[4]=1080;return 1;
}
ABI int win_GetWindowRect(H h,int *box){
    assert(h);box[0]=box[1]=0;box[2]=1096;box[3]=761;return 1;
}
ABI int win_MoveWindow(Q id,int x,int y,int w,int h,int show){
    assert(id<90 && x>=0 && y>=0 && x+w<=1920 && (h>=340 || y+h<=1080) && show);return 1;
}

static Blob fake;
ABI U win_FwpmEngineOpen0(S a,U b,H c,H s,H *h){
    assert(!a && b==10 && !c && s);*h=(H)9;opened++;return 0;
}
ABI U win_FwpmGetAppIdFromFileName0(S path,Blob **out){assert(path);fake.size=8;fake.ptr=(unsigned char*)path;*out=&fake;return 0;}
ABI U win_FwpmTransactionBegin0(H h,U b){assert(opened && h && !b);return 0;}
ABI U win_FwpmTransactionCommit0(H h){assert(h && !called);committed++;return 0;}
ABI U win_FwpmTransactionAbort0(H h){assert(h);aborted++;return 0;}
ABI U win_FwpmSubLayerAdd0(H h,H layer,H sd){assert(h && layer && !sd);return 0;}
ABI U win_FwpmFilterAdd0(H h,H f,H sd,Q *id){
    assert(h && f && !sd && !called);*id=++filters;return (test==15 || test==82 || test==87) && filters==6;
}
ABI U win_FwpmFilterGetById0(H h,Q id,H *item){assert(h && id && item);return 5;}
ABI U win_FwpmEngineClose0(H h){assert(h && ((test==82 || test==83) || ((test==25 || !backup) && !names[1][0])));closed++;return 0;}
ABI void win_FwpmFreeMemory0(H *item){assert(*item);*item=0;}
