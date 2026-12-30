// A short-lived elevated helper owns the DNS change. The UI, packet parser,
// TLS and local sockets stay in the original, unelevated process.
#include "firewall.h"
#define SNAP L"OriginalDNS1"
typedef struct {W guid[40],label[130];Guid id;U mask,rank,idx,idx6;u64 luid;int tunnel,lan;} Card;
static Card cards[64];static int cardcount;
static int contains_ci(Str a,const char *b){
    if(!a)return 0;
    for(;*a;a++){
        int i=0;while(b[i] && lower(a[i])==b[i])i++;
        if(!b[i])return 1;
    }
    return 0;
}
static int looks_tunnel(Str s){
    return contains_ci(s,"vpn")||contains_ci(s,"wireguard")||contains_ci(s,"wintun")||
        contains_ci(s,"tap-windows")||contains_ci(s,"tun adapter")||contains_ci(s,"tun device");
}
static int readcards(void){
    U n=65536;cardcount=0;
    for(int i=0;i<3 && n<=4194304;i++){
        Adapter *base=HeapAlloc(GetProcessHeap(),8,n);
        if(!base)return 0;
        U ret=GetAdaptersAddresses(0,0x80|2|4,0,base,&n);
        if(!ret){
            for(Adapter *a=base;a && cardcount<COUNT(cards);a=a->next){
                if(a->size<sizeof(Adapter)||a->status!=1||a->type==24||!(a->flags&384)||
                    !a->name || len(a->name)!=38 || !a->label)continue;
                Card c={0};
                if(ConvertInterfaceLuidToGuid(&a->luid,&c.id))continue;
                c.idx=a->idx;c.idx6=a->idx6;c.luid=a->luid;
                c.tunnel=a->type==23 || a->type==131 || looks_tunnel(a->label)||looks_tunnel(a->desc);
                c.lan=!c.tunnel && (a->type==6 || a->type==71) && (a->flags&128);
                c.mask=(a->flags>>7)&3; c.rank=(!a->gateway?2:0)+(a->type==6||a->type==71?0:1);
                wide(c.guid,COUNT(c.guid),a->name);wcopy(c.label,COUNT(c.label),a->label);
                int j=cardcount++;
                while(j && cards[j-1].rank>c.rank){cards[j]=cards[j-1];j--;}
                cards[j]=c;
            }
        }
        HeapFree(GetProcessHeap(),0,base);
        if(ret!=111)break;
    }
    return cardcount;
}
typedef struct {U version,mask;Guid id;W guid[40],orig[2][1024];} Snapshot;
// A single registry value is the recovery journal. Version 1 is the legacy
// one-adapter layout. Version 2 must contain both snapshots, never just one.
typedef struct {Snapshot net[2];} Backup;
static int original(Backup *b){
    U size=sizeof *b;
    int rc=RegGetValueW(HKLM,APPKEY,SNAP,8,0,b,&size);
    if(rc==2 || rc==3)return 0;
    if(rc || (size!=sizeof(Snapshot) && size!=sizeof *b))return -1;
    U n=size/sizeof(Snapshot);
    for(U i=0;i<n;i++){
        const Snapshot *c=b->net+i;
        if(c->version!=n || c->mask>3 || !c->mask || !*c->guid ||
            c->guid[38] || c->orig[0][1023] || c->orig[1][1023])return -1;
    }
    if(n==2 && same_path(b->net[0].guid,b->net[1].guid))return -1;
    return n;
}
static int identical(const void *a,const void *b,U n){
    for(U i=0;i<n;i++)if(((const byte*)a)[i]!=((const byte*)b)[i])return 0;
    return 1;
}
static int journal(Backup *b,int count){
    U size=count*sizeof(Snapshot);
    if(count<1 || count>2)return 0;
    for(int i=0;i<count;i++)b->net[i].version=count;
    if(!putval(HKLM,SNAP,b,size,1))return 0;
    Backup check={0};
    if(original(&check)!=count)return 0;
    return identical(b,&check,size);
}
static Str loopip(int family){return family?L"::1":L"127.0.0.1";}
static int readstatic(const Snapshot *b,int family,W *dest){
    W path[220];
    wsprintfW(path,L"SYSTEM\\CurrentControlSet\\Services\\%s\\Parameters\\Interfaces\\%s",
              family?L"Tcpip6":L"Tcpip",b->guid);
    U size=2048;
    int rc=RegGetValueW(HKLM,path,L"NameServer",2,0,dest,&size);
    if(rc==2){*dest=0;return 1;} // key exists, value absent: automatic DNS
    if(rc || size>2048 || (size&1))return 0;
    if(!size)*dest=0;
    // Normalize space/comma separators used by different Windows versions.
    int j=0;
    for(int i=0;dest[i];){
        if(dest[i]==','||dest[i]==' '||dest[i]=='\t'){i++;continue;}
        if(j)dest[j++]=',';
        while(dest[i] && dest[i]!=',' && dest[i]!=' ' && dest[i]!='\t'){
            W ch=dest[i++];
            if(!((ch>='0'&&ch<='9')||(ch>='a'&&ch<='f')||(ch>='A'&&ch<='F')||ch=='.'||ch==':'||ch=='%'))return 0;
            dest[j++]=(ch>='A'&&ch<='F')?ch+32:ch;
        }
    }
    dest[j]=0;
    if(family && weq(dest,L"0:0:0:0:0:0:0:1"))wcopy(dest,1024,L"::1");
    return 1;
}
// Only resume a restorable journal. Automatic DNS is the empty list.
// Check every address, including expanded IPv6 loopback and scoped IPv6.
static int safe_original(Str s,int family){
    while(*s){
        char ip[64];byte raw[16];int n=0;
        while(*s && *s!=',' && *s!='%'){
            if(*s>127 || n>=63)return 0;
            ip[n++]=(char)*s++;
        }
        ip[n]=0;
        if(parseip(ip,raw)!=(family?6:4))return 0;
        if(family){
            byte local[16]={[15]=1};
            if(identical(raw,local,16))return 0;
        }else if(raw[0]==127)return 0;
        if(*s=='%'){
            if(!family)return 0;
            s++;if(*s<'0'||*s>'9')return 0;
            while(*s>='0' && *s<='9')s++;
        }
        if(*s && (*s++!=',' || !*s))return 0;
    }
    return 1;
}
// The UI checks this before its probe and the helper repeats it under
// the machine-wide lock. Each family may have been restored independently.
static int resumable(const Snapshot *b,const Card *c){
    if(!c || !same_path(b->guid,c->guid) || b->mask!=c->mask ||
       !identical(&b->id,&c->id,sizeof(Guid)))return 0;
    for(int f=0;f<2;f++)if(b->mask&(1u<<f)){
        W live[1024];
        if(!safe_original(b->orig[f],f) || !readstatic(b,f,live) ||
           (!weq(live,loopip(f)) && !weq(live,b->orig[f])))return 0;
    }
    return 1;
}
static int apply_family(Snapshot *b,int f,Str value){
    Settings ds={.ver=1,.flags=2u+(U)f,.names=(W*)value};
    if(SetInterfaceDnsSettings(b->id,&ds))return 0;
    W check[1024];
    for(int j=0;j<20;j++){
        if(readstatic(b,f,check) && weq(check,value))return 1;
        Sleep(50);
    }
    return 0;
}
static int restore_one(Snapshot *b){
    int ok=1;
    for(int f=0;f<2;f++)if(b->mask&(1u<<f)){
        W live[1024];
        if(!readstatic(b,f,live)){ok=0;continue;}
        // Another program or the user can change a server while we run.
        // Leave any external change alone.
        if(weq(live,loopip(f)) && !apply_family(b,f,b->orig[f]))ok=0;
    }
    return ok;
}
static int restore(Backup *b,int count){
    // Undo the physical adapter first, even if the virtual one vanished.
    int failed=0;Backup remaining={0};
    for(int i=count-1;i>=0;i--){
        if(!restore_one(b->net+i))remaining.net[failed++]=b->net[i];
    }
    DnsFlushResolverCache();
    if(!failed)return putval(HKLM,SNAP,0,0,1);
    // If only one restore failed, a later retry must not touch the other.
    if(failed<count)journal(&remaining,failed);
    return 0;
}
static Card *find_card(Str guid){
    if(guid)for(int i=0;i<cardcount;i++)if(same_path(guid,cards[i].guid))return cards+i;
    return 0;
}
static void evname(W *b,U pid,int ready){wsprintfW(b,L"Local\\BrisaDNS.%u.%s",pid,ready?L"Ready":L"Stop");}
static U helper(Str guid,U pid,U mask,U mode,Str second,U othermask,int resume){
    H lock=CreateMutexW(0,1,L"Global\\BrisaDNS.Net.v1");
    if(!lock || GetLastError()==183)return 11;
    Backup saved={0};
    int state=original(&saved);
    if(!pid)return state==0?0:state>0 && restore(&saved,state)?0:12;
    int count=two_links(mode)?2:1;
    if(resume){
        if(state!=count)return 20;
        byte wsa[512];
        if(WSAStartup(0x202,wsa))return 20;
    }else if(state!=0)return 12;
    readcards();
    Card *selected[]={find_card(guid),find_card(second)};
    Card *c=selected[0],*lan=selected[1];
    if(!c || c->mask!=mask || mode>GAME_SINGLE ||
       (mode==GAME_SINGLE?(!c->lan || !c->idx || !c->luid):mode>=VPN_FULL && (!c->tunnel || !(c->mask&1) || !c->luid)))return 13;
    if(count==2 && (!lan || !lan->lan || lan->mask!=othermask || c==lan ||
       !lan->luid || c->luid==lan->luid))return 13;
    if(count==1 && (second || othermask))return 13;
    W name[96];evname(name,pid,0);
    H events[2]={OpenProcess(0x100000,0,pid),OpenEventW(0x100000,0,name)};
    evname(name,pid,1);H ready=OpenEventW(2,0,name);
    if(!events[0]||!events[1]||!ready || WaitForMultipleObjects(2,events,0,0)!=258)return 14;
    for(int i=0;i<count;i++){
        Snapshot *b=saved.net+i;
        if(resume){
            if(!resumable(b,selected[i]))return 20;
            continue;
        }
        b->id=selected[i]->id;b->mask=selected[i]->mask;
        wcopy(b->guid,40,selected[i]->guid);
        for(int f=0;f<2;f++)if(b->mask&(1u<<f)){
            if(!readstatic(b,f,b->orig[f]) || weq(b->orig[f],loopip(f)))return 15;
        }
    }
    Shield shield={0};
    // GAME_PAIR manages the adapter pair only. It must not install global
    // WFP blocks, change the user's IPv6 policy or create Edge exceptions.
    if(has_filters(mode) && !shield_start(&shield,mode,c->luid))return 18;
    // Never take a fresh snapshot of our own loopback addresses.
    if(resume){
        Backup check;
        if(original(&check)!=count || !identical(&saved,&check,count*sizeof(Snapshot))){
            shield_close(&shield);return 20;
        }
    }else if(!journal(&saved,count)){shield_close(&shield);return 16;}
    int ok=1;
    for(int i=0;i<count && ok;i++){
        Snapshot *b=saved.net+i;
        for(int f=0;f<2 && ok;f++)if(b->mask&(1u<<f)){
            W live[1024];
            ok=readstatic(b,f,live);
            if(ok && resume && weq(live,loopip(f)))continue;
            ok=ok && weq(live,b->orig[f]) && apply_family(b,f,loopip(f));
        }
    }
    int lost=0;
    if(ok){
        DnsFlushResolverCache();
        ok=SetEvent(ready);
        while(ok){
            U result=WaitForMultipleObjects(2,events,0,has_filters(mode)?2000:WAIT_FOREVER);
            if(result!=258){if(result>1)ok=0;break;}
            if(!shield_intact(&shield)){lost=1;break;}
        }
    }
    int restored=restore(&saved,count);
    shield_close(&shield);
    if(!restored)return 12;
    if(lost)return 19;
    return ok?0:17;
}
static U launchError;
static H elevated(H window,const Card *c,H *stop,H *ready,U mode,const Card *lan,int resume){
    launchError=0;
    W path[1024],args[180]=L"--restore",name[96];
    U n=GetModuleFileNameW(0,path,COUNT(path));
    if(!n || n>=COUNT(path))return 0;
    if(c){
        U pid=GetCurrentProcessId();
        evname(name,pid,0);*stop=CreateEventW(0,1,0,name);
        if(!*stop || GetLastError()==183)return 0;
        evname(name,pid,1);*ready=CreateEventW(0,1,0,name);
        if(!*ready || GetLastError()==183)return 0;
        if(two_links(mode) && lan)wsprintfW(args,resume?L"--resume %u %s %u %u %s %u":L"--apply %u %s %u %u %s %u",pid,c->guid,c->mask,mode,lan->guid,lan->mask);
        else wsprintfW(args,resume?L"--resume %u %s %u %u":L"--apply %u %s %u %u",pid,c->guid,c->mask,mode);
        if(has_filters(mode) && edgeEnabled){
            int k=0;while(args[k])k++;
            if(k+8>COUNT(args))return 0;
            wcopy(args+k,COUNT(args)-k,L" --edge");
        }
    }
    Exec e={.cb=sizeof e,.flags=0x40|0x100|0x400,.win=window,.verb=L"runas",.file=path,.args=args,.show=0};
    // A logon launch can reach the shell before any COM use in the UI.
    int started=CoInitializeEx(0,2|4)>=0;
    int ok=ShellExecuteExW(&e);
    if(!ok)launchError=GetLastError();
    if(started)CoUninitialize();
    return ok?e.proc:0;
}
static U decimal(Str s){
    u64 n=0;
    while(*s){ if(*s<'0'||*s>'9')return 0;n=n*10+*s++-'0';if(n>0xffffffff)return 0; }
    return (U)n;
}
