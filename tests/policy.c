#include <assert.h>
#include <stdio.h>
#include <string.h>
#define _WIN32
#include "../src/dns.h"
#include "../src/win.h"
#include "../src/net.h"
#include "../src/server.h"
#include "../src/windows_dns.h"
#include "../src/engine.h"
#include "../src/ui.h"
#include "../src/profile.h"
#include "../src/protection.h"
#include "../src/games.h"
#include "../src/switch.h"
static int filters,commits,aborts,closes,fail,lookupFail,port53,port853,port443,onlyTunnel,noV6;
static int split, bestIndex=17,seenOption,failCanary;
static byte pathID[10];
static Blob app,edgeBlob={10,pathID};
static int soft,vpncheck,absent;
int SHGetFolderPathW(H h,int dir,H tok,U flags,W *out){
    assert(!h && !tok && !flags && (dir==42 || dir==38));
    wcopy(out,260,L"C:\\Programs");return 0;
}
U GetFileAttributesW(Str path){
    assert(weq(path,L"C:\\Programs\\Microsoft\\Edge\\Application\\msedge.exe"));
    return absent?0xffffffff:0x80;
}
static int hasGuid(Guid g,Guid h){return !memcmp(&g,&h,16);}
U GetModuleFileNameW(H m,W *out,U cap){assert(!m && cap>10);wcopy(out,cap,L"brisa.exe");return 9;}
U FwpmGetAppIdFromFileName0(Str file,Blob **out){if(weq(file,L"brisa.exe"))*out=&app;else{assert(GetFileAttributesW(file)==0x80);*out=&edgeBlob;}return 0;}
U FwpmEngineOpen0(Str n,U a,void *u,const void *s,H *out){
    assert(!n && a==10 && !u && ((WfpSession*)s)->flags==1);*out=(H)1;return 0;
}
U FwpmTransactionBegin0(H h,U f){assert(h && !f);return 0;}
U FwpmTransactionCommit0(H h){assert(h);commits++;return 0;}
U FwpmTransactionAbort0(H h){assert(h);aborts++;return 0;}
U FwpmEngineClose0(H h){assert(h);closes++;return 0;}
void FwpmFreeMemory0(void **item){assert(*item);*item=0;}
U FwpmFilterGetById0(H h,u64 id,void **item){assert(h && id>0 && id<129);*item=(void*)1;return lookupFail;}
U FwpmSubLayerAdd0(H h,const void *ptr,void *sd){
    const WfpLayer *sub=ptr;assert(h && !sd && !sub->flags && hasGuid(sub->key,brisaLayer));return 0;
}
U FwpmFilterAdd0(H h,const void *ptr,void *sd,u64 *id){
    const WfpFilter *f=ptr;
    int v6=hasGuid(f->layer,connectLayer[1]);
    int pass=f->action.type==0x1002;
    assert(h && !sd && (pass || f->action.type==0x1001) && !f->flags && hasGuid(f->sub,brisaLayer));
    assert(v6 || hasGuid(f->layer,connectLayer[0]));
    int appNe=0,appEq=0,port=0,protocol=0,external=0,remote=0,luid=0;
    for(U i=0;i<f->count;i++){
        FCondition c=f->conditions[i];U value=c.v.value.number;
        if(hasGuid(c.field,remotePort)){assert(c.v.type==2 && c.op==0);port=value;}
        else if(hasGuid(c.field,ipProtocol)){assert(c.v.type==1 && c.op==0);protocol=value;}
        else if(hasGuid(c.field,connectionFlags)){assert(c.v.type==3 && value==1 && c.op==8);external++;}
        else if(hasGuid(c.field,appId)){assert(c.v.type==12 && c.v.value.ptr==(pass?&edgeBlob:&app));appNe=c.op==10;appEq=c.op==0;}
        else if(hasGuid(c.field,localInterface)){assert(c.v.type==4 && c.op==(pass?0:10) && *(u64*)c.v.value.ptr==42);luid++;}
        else if(hasGuid(c.field,remoteAddress)){
            assert(!c.op);
            if(c.v.type==0x101){byte *p=c.v.value.ptr;assert(v6 && p[0]==32 && p[16]==3);noV6++;}
            else{assert(c.v.type==(v6?11:3));remote++;}
        }else assert(0);
    }
    if(pass){
        assert(edgeEnabled && port==443 && appEq && remote==1 && (protocol==6 || protocol==17));
        assert(f->count==(vpncheck?5:4) && luid==vpncheck && (!vpncheck || !v6));
        assert(f->weight.type==1 && f->weight.value.number==1 && !f->flags);soft++;
    }else if(port==53){assert(external && !appNe && (protocol==6 || protocol==17));port53++;}
    else if(port==853){assert(external && (appNe?protocol==6:protocol==17));port853++;}
    else if(port==443){assert(appNe && remote);port443++;}
    else if(luid){assert(appEq && external);onlyTunnel++;}
    else assert(noV6 && v6 && external);
    *id=++filters;return fail && filters==fail;
}
static void test_shield(void){
    last.valid=1;wcopy(last.data.url,770,L"https://dns.nextdns.io/abcdef/SomeDevice");
    wcopy(last.data.ips,150,L"45.90.28.0");
    assert(weq(session_label(),L"NextDNS"));
    wcopy(book.rows[0].name,33,L"Filtro A");wcopy(book.rows[0].url,770,last.data.url);
    wcopy(book.rows[0].ips,150,last.data.ips);book.count=1;
    assert(weq(session_label(),L"Filtro A"));
    wcopy(last.data.url,770,L"tls://private.dns.controld.com");
    assert(weq(session_label(),L"Control D"));
    zero(&book,sizeof book);zero(&last,sizeof last);
    W xml[3000];
    assert(task_xml(xml,COUNT(xml),L"S-1-5-21",L"C:\\A&B\\Brisa.exe"));
    assert(task_matches(xml,L"c:\\a&b\\BRISA.EXE") && !task_matches(xml,L"C:\\A\\Brisa.exe"));
    assert(!task_matches(L"<LogonTrigger><Enabled>false</Enabled></LogonTrigger><Command>C:\\B</Command><Arguments>--login</Arguments>",L"C:\\B"));
    assert(!task_matches(L"<Command>C:\\B</Command><Arguments>--login</Arguments>",L"C:\\B"));
    assert(!task_matches(L"<LogonTrigger/><Command>C:\\B</Command><Arguments>--test</Arguments>",L"C:\\B"));
    int found=0;
    for(int k=0;xml[k];k++)if(xml[k]=='&'){assert(xml[k+1]=='a' && xml[k+2]=='m' && xml[k+3]=='p' && xml[k+4]==';');found++;}
    assert(found==1 && !task_xml(xml,24,L"S-1-5",L"C:\\a.exe") &&
           !task_xml(xml,COUNT(xml),L"S-1-5",L"C:\\%X%\\app.exe"));
    Shield shield={0};
    assert(shield_start(&shield,0,0) && !shield.engine && !filters);
    assert(shield_start(&shield,1,0) && shield.n==40 && filters==40 && commits==1);
    assert(port53==4 && port853==4 && port443==32 && !noV6 && !onlyTunnel);
    assert(shield_intact(&shield));lookupFail=1;assert(!shield_intact(&shield));shield_close(&shield);
    assert(closes==1 && !shield.engine && !shield.n);
    filters=port53=port853=port443=0;
    assert(shield_start(&shield,2,42) && filters==33 && onlyTunnel==2 && noV6==1 && commits==2);
    assert(port53==4 && port853==4 && port443==22);
    shield_close(&shield);assert(closes==2);
    filters=0;fail=5;
    assert(!shield_start(&shield,2,42) && !shield.engine && aborts==1 && closes==3 && commits==2);
    filters=fail=0;
    assert(!shield_start(&shield,2,0) && aborts==2 && closes==4);
    filters=noV6=onlyTunnel=0;
    assert(shield_start(&shield,VPN_SPLIT,42) && filters==33 && noV6==1 && onlyTunnel==2);
    shield_close(&shield);
    edgeEnabled=1;
    for(int mode=1;mode<=GAME_SINGLE;mode++){
        if(mode==GAME_PAIR)continue;
        vpncheck=mode>=2;
        soft=filters=port443=port53=port853=onlyTunnel=noV6=0;lookupFail=0;
        assert(shield_start(&shield,mode,vpncheck?42:0) && shield_intact(&shield));
        assert(port53==4 && port853==4 && port443==(vpncheck?22:32));
        assert(soft==2*port443 && noV6==vpncheck && onlyTunnel==2*vpncheck);
        assert(filters==(vpncheck?77:104));shield_close(&shield);
    }
    filters=0;fail=12;
    assert(!shield_start(&shield,VPN_FULL,42) && !shield.engine && aborts==3);
    filters=fail=0;absent=1;
    assert(!shield_start(&shield,VPN_FULL,42) && !filters);
    edgeEnabled=absent=0;
    puts("Edge passed: exact AppId + address + protocol + 443, tunnel requirement, IPv6 deny, missing path and rollback");
    puts("Policy passed: dynamic WFP transactions, rollback, deny scope, loss, 40 exclusive and 33 tunnel filters (simulated)");
}
U GetBestInterfaceEx(const void *a,U *index){assert(a);*index=(split==1 && ((const Address*)a)->data[0]==151) ||
        (split==2 && ((const Address*)a)->data[3]==17)?99:bestIndex;return 0;}
U ConvertInterfaceIndexToLuid(U index,u64 *id){*id=index==17?42:91;return 0;}
int setsockopt(Sock fd,int level,int name,const void *v,int n){
    assert(fd==19 && !level && name==31 && *(U*)v==0x11000000u && n==4);seenOption++;return 0;
}
static void test_route(void){
    Endpoint e;
    assert(endpoint(&e,"https://dns.example.org/dns-query","192.0.2.17 192.0.2.18"));
    assert(!vpn_path(&e,VPN_FULL));
    e.pin=17;e.luid=42;
    assert(vpn_path(&e,VPN_FULL) && outgoing_socket(19,&e,1) && seenOption==1);
    split=1;assert(!vpn_path(&e,VPN_FULL) && vpn_path(&e,VPN_SPLIT));split=0;
    split=2;
    assert(!vpn_path(&e,VPN_FULL) && vpn_path(&e,GAME_PAIR) && vpn_path(&e,VPN_SPLIT));
    assert(!outgoing_socket(19,&e,0) && outgoing_socket(19,&e,1));
    e.systemRoute=1;seenOption=0;
    assert(vpn_path(&e,GAME_SINGLE) && !outgoing_socket(19,&e,0) && outgoing_socket(19,&e,1) && !seenOption);
    bestIndex=99;assert(!vpn_path(&e,GAME_SINGLE) && !outgoing_socket(19,&e,1));
    e.systemRoute=0;bestIndex=17;
    split=0;seenOption=1;
    RouteWatch watchTest={0};
    assert(!probe_due(&watchTest,100,1) && !probe_due(&watchTest,1600,0));
    assert(!probe_due(&watchTest,3100,1) && probe_due(&watchTest,4600,1));
    assert(!probe_due(&watchTest,6100,1) && !probe_due(&watchTest,7600,1));
    assert(!probe_due(&watchTest,19700,0) && !probe_due(&watchTest,21200,1) && probe_due(&watchTest,22700,1));
    puts("Route recovery passed: two stable checks, loss, cooldown and blocked off-tunnel IP");
    e.luid=77;assert(!vpn_path(&e,VPN_FULL) && !outgoing_socket(19,&e,0));
    e.luid=42;bestIndex=2;assert(!vpn_path(&e,VPN_SPLIT) && !vpn_path(&e,VPN_FULL) && !outgoing_socket(19,&e,1) && seenOption==1);
    assert(looks_tunnel(L"X-VPN Adapter") && !looks_tunnel(L"Realtek Ethernet"));
    puts("Policy passed: interface pin in network byte order, wrong route, wrong LUID and absent VPN (simulated)");
}
static void test_files(void){
    static Plan p;Transfer t;char data[PROFILE_CAP];
    int n=encode_profile(data,2,1,0,4,L"https://dns.example.org/id",L"192.0.2.1",L"- ads.example.org\r\nquad9 *.example.com");
    assert(decode_profile(data,n,&t,&p) && p.count==2 && !strcmp(t.head,"BRISA1 2104") && same(t.ips,"192.0.2.1"));
    for(int i=0;i<12;i++){char c=data[i];data[i]=0;assert(!decode_profile(data,n,&t,&p));data[i]=c;}
    data[7]='3';assert(decode_profile(data,n,&t,&p) && t.head[7]=='3');
    data[7]='4';assert(decode_profile(data,n,&t,&p) && t.head[7]=='4');
    data[7]='5';assert(decode_profile(data,n,&t,&p) && t.head[7]=='5');
    data[7]='6';assert(!decode_profile(data,n,&t,&p));data[7]='2';
    data[8]='9';assert(!decode_profile(data,n,&t,&p));
    n=encode_profile(data,2,1,0,4,L"udp://192.0.2.1",L"",L"");
    assert(!decode_profile(data,n,&t,&p));data[7]='0';assert(decode_profile(data,n,&t,&p));
    n=encode_profile(data,1,1,0,4,L"https://dns.example.org/id",L"192.0.2.1",L"start powershell.exe");
    assert(!decode_profile(data,n,&t,&p) && !decode_profile(data,PROFILE_CAP,&t,&p));
    puts("Policy passed: profile round trip and refusal of malformed, oversized and incompatible profiles");
}
int BCryptGenRandom(H h,byte *p,U n,U f){assert(!h && n==4 && f==2);memset(p,7,n);return 0;}
void DnsFree(void *p,int type){assert(p && type==1);}
int DnsQuery_W(Str name,u16 type,U flags,void *e,void **list,void *r){
    assert(type==1 && flags==0x1148 && !e && !r);
    static ARecord rec={.type=1,.dataLen=4,.a={192,0,2,42}};
    assert(weq(name,L"brisa-70707070.example.com."));
    byte q[300],a[320];Question f;Result res={0};
    int n=makequery(q,"brisa-70707070.example.com",1,99);
    assert(question(q,n,&f));
    if(failCanary!=1)assert(check_canary(q,&f,a,&res)==n+16 && res.internal);
    rec.a[3]=failCanary==2?77:42;
    *list=&rec;return 0;
}
static U expect,denyIndex;
int DnsQueryEx(void *request,void *result,void *cancel){
    QueryRequest *q=request;QueryResult *r=result;
    assert(!cancel && q->version==1 && r->version==1 && !q->callback && !q->servers);
    assert(q->index==expect);expect=22;
    if(q->index==denyIndex){r->status=5;return 0;}
    return DnsQuery_W(q->name,q->type,q->options,0,&r->records,0);
}
static int freed;
H GlobalFree(H p){assert(p);freed++;return 0;}
int WinHttpGetIEProxyConfigForCurrentUser(void *p){
    *(UserProxy*)p=(UserProxy){1,(W*)L"PAC",(W*)L"LOCAL",(W*)L"bypass"};return 1;
}
int WinHttpGetDefaultProxyConfiguration(void *p){
    *(MachineProxy*)p=(MachineProxy){3,(W*)L"proxy",0};return 1;
}
static void test_game(void){
    Result site={.code=0,.ip="192.0.2.9"};
    assert(weq(site_result(&site,0),L"Resolução IPv4 confirmada"));
    assert(contains_ci(site_result(&site,1),"omitido"));
    site.block=LOCAL_BLOCK;assert(contains_ci(site_result(&site,0),"regra local"));
    site.block=DNS_BLOCK;assert(contains_ci(site_result(&site,0),"provedor"));
    site.block=0;site.code=3;assert(contains_ci(site_result(&site,0),"nxdomain"));
    ProxyStatus s=proxy_status();
    assert(freed==4 && s.machine==1 && s.manual==1 && s.discover==1 && s.pac==1);
    Entry list[5]={0};Stats history={.ring=list,.capacity=5,.record=1,.saved=5,.top=0};
    list[0].stamp=1;list[0].r.block=LOCAL_BLOCK;
    for(int i=1;i<5;i++)list[i].stamp=120001+i;
    list[1].r.code=3;list[2].r.code=-1;list[3].r.block=LIKELY_BLOCK;COPY(list[3].r.name,"example.org");
    GameStats g=recent_results(&history,120005);
    assert(g.total==4 && g.failure==1 && g.blocked==1 && g.nx==1 && same(g.latest.name,"example.org"));
    COPY(list[1].r.name,"login.marvelrivals.com");
    COPY(list[2].r.name,"notmarvelrivals.com");
    COPY(list[4].r.name,"launcher.easebar.com");
    list[4].r.type=28;COPY(list[4].r.ip,"2606:1000::1");
    g=recent_results(&history,120005);
    assert(g.related==2 && g.public6==1 && !g.hints && g.issue.code==3 && same(g.issue.name,"login.marvelrivals.com"));
    assert(!game_domain("marvelrivals.com.attacker.invalid") && !game_domain("noteasebar.com"));
    list[4].r.v4hint=1;g=recent_results(&history,120005);
    assert(g.related==2 && !g.public6 && g.hints==1 && weq(status_text(&list[4].r),L"Pref. IPv4"));
    history.record=0;assert(!recent_results(&history,120005).total);
    puts("Policy passed: proxy status read only, 120-second local diagnostics, recording disabled");
}
static int restore_item, fakebytes;
static Last saved_last;
int RegGetValueW(H h,Str path,Str name,U type,U *kind,void *out,U *size){
    assert(h==HKCU && weq(path,APPKEY) && weq(name,LAST_VALUE) && type==8 && !kind);
    assert(*size>=(U)fakebytes);bytes(out,&saved_last,fakebytes);*size=fakebytes;return 0;
}
int CryptUnprotectData(Blob *in,W **name,Blob *entropy,void *reserved,void *prompt,U flags,Blob *out){
    assert(!name && !entropy && !reserved && !prompt && flags==1);
    *out=*in;return 1;
}
H LocalFree(H p){assert(p);return 0;}
I SendMessageW(H h,U m,Q w,I l){
    assert(h==(H)44 && m==CB_SET && !l);restore_item=(int)w;return 0;
}
static void test_saved_cards(void){
    ctrl[LAN]=(H)44;lanChosen=0;chosen=1;cardcount=2;options.mode=VPN_SPLIT;
    wcopy(cards[0].guid,40,L"ethernet");wcopy(cards[1].guid,40,L"tunnel");
    wcopy(cards[1].label,130,L"X-VPN");
    remember_attempt();saved_last=attempt;fakebytes=sizeof saved_last;
    assert(load_last() && last.data.version==5 && match_card(&last,cards,cardcount)==1);
    lanCount=0;assert(!select_saved_lan(last.lanGuid) && restore_item==-1);
    lanCount=1;lanMap[0]=0;assert(select_saved_lan(last.lanGuid) && restore_item==0);
    wcopy(cards[0].guid,40,L"wifi");assert(!select_saved_lan(last.lanGuid));
    fakebytes=LEGACY_LAST;assert(!load_last());
    saved_last.data.version=6;fakebytes=sizeof saved_last;
    assert(load_last());cards[1].tunnel=1;cards[1].mask=1;cards[1].luid=43;cards[1].idx=123;
    wcopy(cards[1].guid,40,L"new tunnel");assert(match_card(&last,cards,2)==1);
    cards[2]=cards[1];assert(match_card(&last,cards,3)<0);
    cards[1].tunnel=0;assert(match_card(&last,cards,2)<0);cards[1].tunnel=1;
    last.data.version=2;assert(match_card(&last,cards,2)<0);
    last.data.version=6;wcopy(cards[1].label,130,L"Another VPN");assert(match_card(&last,cards,2)<0);
    fakebytes=LEGACY_LAST;assert(!load_last());
    saved_last.data.version=4;assert(load_last() && !*last.lanGuid);
    saved_last.data.version=5;fakebytes=sizeof saved_last;
    wcopy(saved_last.lanGuid,40,saved_last.guid);assert(!load_last());
    chosen=0;options.mode=GAME_SINGLE;remember_attempt();saved_last=attempt;fakebytes=sizeof saved_last;
    assert(load_last() && last.data.version==7 && !*last.lanGuid && match_card(&last,cards,2)==0);
    wcopy(cards[0].guid,40,L"other");assert(match_card(&last,cards,2)==-1);
    fakebytes=LEGACY_LAST;assert(!load_last());fakebytes=sizeof saved_last;
    wcopy(saved_last.lanGuid,40,L"other");assert(!load_last());
    saved_last.lanGuid[0]=0;saved_last.local=1;assert(!load_last());
    puts("Single LAN passed: saved identity, missing LAN, stale pair, truncated or local profile rejected");
    puts("Policy passed: split login requires the saved pair, rejects duplicates and truncation, loads legacy records");
}
static void test_providers(void){
    ServiceList list={.version=1};
    Service s={.preset=9};Endpoint e;
    wcopy(s.ips,150,L"45.90.28.0 45.90.30.0");
    wcopy(s.url,770,L"https://dns.nextdns.io/SEU-ID");
    assert(!service_endpoint(&s,&e) && !valid_label(L"") && !valid_label(L"X&Y"));
    for(int i=0;i<SERVICE_LIMIT;i++){
        char name[32],url[128];snprintf(name,sizeof name,"Config %d",i);
        snprintf(url,sizeof url,"https://dns.nextdns.io/demo%02d",i);
        wide(s.name,33,name);wide(s.url,770,url);
        assert(place_service(&list,-1,&s) && list.count==(U)i+1);
        assert(service_index(&list,s.url,s.ips)==0);
    }
    assert(!place_service(&list,-1,&s));
    ServiceList scratch=list;
    assert(!place_service(&scratch,1,&s));
    scratch=list;wcopy(s.name,33,L"Other");assert(!place_service(&scratch,1,&s));
    scratch=list;wcopy(s.url,770,L"https://dns.nextdns.io/different");wcopy(s.name,33,L"config 23");
    assert(!place_service(&scratch,1,&s));
    wcopy(s.name,33,L"Estúdio");assert(place_service(&list,1,&s) && list.count==24);
    assert(remove_service(&list,0) && list.count==23 && !list.rows[23].name[0]);
    assert(!remove_service(&list,-1) && !remove_service(&list,23));
    scratch=list;scratch.count=25;assert(!valid_book(&scratch));
    scratch=list;scratch.rows[0].ips[149]='Z';assert(!valid_book(&scratch));
    scratch=list;scratch.version=99;assert(!valid_book(&scratch));
    static Plan plan;plan.mode=EXCLUSIVE;
    assert(endpoint(&plan.primary,"udp://192.0.2.20","") && !valid_candidate(&plan));
    assert(endpoint(&plan.primary,"https://dns.example.org/path","192.0.2.20") && valid_candidate(&plan));
    plan.mode=VPN_SPLIT;assert(!valid_candidate(&plan));
    plan.primary.luid=42;plan.primary.pin=17;bestIndex=17;split=1;
    assert(valid_candidate(&plan));plan.mode=VPN_FULL;assert(!valid_candidate(&plan));
    split=0;assert(valid_candidate(&plan));bestIndex=31;assert(!valid_candidate(&plan));
    puts("Policy passed: 24 profiles, distinct IDs, malformed list, duplicate rejection and VPN switch checks");
}
#include "device_utf.h"
int WideCharToMultiByte(U cp,U flags,Str src,int n,char *out,int cap,const char *alt,int *used){
    assert(cp==65001 && flags==0x80 && n==-1 && !alt && !used);return mock_encode(src,out,cap);
}
int MultiByteToWideChar(U cp,U flags,const char *src,int n,W *out,int cap){
    assert(cp==65001 && flags==8 && n==-1);return mock_decode(src,out,cap);
}
static void test_device(void){
    W url[770]=L"abc123",label[512];
    assert(with_device(url,L"João & Cia #1 + 100% 🖥"));
    assert(weq(url,L"https://dns.nextdns.io/abc123/Jo%C3%A3o%20%26%20Cia%20%231%20%2B%20100%25%20%F0%9F%96%A5"));
    assert(extract_device(url,label) && weq(label,L"João & Cia #1 + 100% 🖥"));
    assert(with_device(url,L"PC Gamer") && weq(url,L"https://dns.nextdns.io/abc123/PC%20Gamer"));
    assert(with_device(url,L"") && weq(url,L"https://dns.nextdns.io/abc123"));
    assert(!with_device(url,L"x/y") && !with_device(url,L"..") && !with_device(url,L"\r\nabc") && !with_device(url,L"PC\u202e"));
    assert(!extract_device(L"https://dns.nextdns.io/abc123/%ff",label));
    assert(!extract_device(L"https://dns.nextdns.io/abc123/%C0%AF",label));
    assert(!extract_device(L"https://dns.nextdns.io/abc123/%E2%80%AE",label));
    assert(!extract_device(L"https://dns.nextdns.io/abc123/%0D%0A",label));
    label[0]=0xd800;label[1]=0;assert(!with_device(url,label));
    for(int i=0;i<511;i++)label[i]='Z';
    label[511]=0;assert(!with_device(url,label));
    label[504]=0;assert(!with_device(url,label));label[503]=0;
    assert(with_device(url,label) && extract_device(url,label));
    assert(label[502]=='Z' && !label[503]);
    wcopy(url,770,L"https://dns.google/dns-query");assert(!with_device(url,L"PC"));
    assert(weq(url,L"https://dns.google/dns-query"));
    puts("Policy passed: isolated device labels, UTF-8 round trip, forbidden controls and URL path boundary");
}
static void test_nextdns(void){
    W v[770];char ascii[770];Endpoint e;
    const W *reject[]={L"",L" ",L"123",L"1234567",L"ab12_3",L"abc-12",L"SEU-ID",
        L"https://dns.nextdns.io/",L"http://dns.nextdns.io/c2ke6y",L"tls://c2ke6y.dns.nextdns.io",
        L"https://dns.nextdns.io.extra/c2ke6y",L"https://dns.nextdns.io@invalid/c2ke6y",
        L"https://dns.nextdns.io/c2ke6y?debug",L"https://dns.nextdns.io/c2ke6y/Pc/extra",
        L"https://dns.nextdns.io/c2ke6y/%",L"https://dns.nextdns.io/c2ke6y/%01\r\n",
        L"https://dns.nextdns.io/c2ke6y/PC%2Z",L"https://dns.nextdns.io/c2ke6y/%2e.",
        L"https://dns.nextdns.io/c2ke6y/%2F",L"https://dns.nextdns.io/c2ke6y/%0A",L"abc123\u202e"};
    for(int i=0;i<COUNT(reject);i++){
        wcopy(v,770,reject[i]);assert(!nextdns_url(v) && weq(v,reject[i]));
    }
    wcopy(v,770,L" \t C2KE6y  ");assert(nextdns_url(v) && weq(v,L"https://dns.nextdns.io/c2ke6y"));
    wcopy(v,770,L"HTTPS://DNS.NEXTDNS.IO/C2ke6y/Test%20PC");
    assert(nextdns_url(v) && weq(v,L"https://dns.nextdns.io/c2ke6y/Test%20PC"));
    assert(to_ascii_text(ascii,sizeof ascii,v) && endpoint(&e,ascii,presets[NEXTDNS_PRESET].ips));
    assert(e.proto==DOH && same(e.host,"dns.nextdns.io") && !strcmp(e.path,"/c2ke6y/Test%20PC"));
    assert(same(e.ip[0],"45.90.28.0") && same(e.ip[1],"45.90.30.0"));
    for(int i=35;i<769;i++)v[i]='y';
    v[769]=0;assert(!nextdns_url(v));
    puts("Policy passed: NextDNS ID and device path, bootstrap pair, invalid input and URL rejection");
}
static int alerts,updates,mark;
static Str expectedAlert;
u64 GetTickCount64(void){return 100;}
H LoadIconW(H module,Str id){assert(module && (Q)id<=7);return (H)id;}
int IsWindowVisible(H win){(void)win;return 0;}
int ShowWindow(H win,int display){(void)win;(void)display;assert(0);return 0;}
int wsprintfW(W *dest,Str format,...){(void)format;dest[0]=0;return 0;}
int Shell_NotifyIconW(U op,Tray *item){
    if(item->flags==0x10){
        assert(op==1 && expectedAlert && weq(item->title,expectedAlert));
        expectedAlert=0;alerts++;
    }else{mark=(int)(Q)item->icon;updates++;}
    return 1;
}
int InvalidateRect(H w,const Rect *r,int erase){(void)w;(void)r;(void)erase;return 1;}
static void test_indicator(void){
    instance=mainwin=(H)1;
    engine.plan.mode=VPN_SPLIT;COPY(engine.plan.primary.host,"dns.nextdns.io");
    localOnly=0;state=IDLE;tray_add();assert(mark==2 && !alerts);
    state=PROBING;tray_sync();state=IDLE;tray_sync();assert(updates==1 && !alerts);
    state=CHECKING;tray_sync();state=APPLYING;tray_sync();assert(mark==4 && !alerts);
    state=ONLINE;firstPath=pathRequired=pathOnly=trafficPaused=1;diagThread=(H)1;
    tray_sync();assert(mark==4 && !alerts);
    diagThread=0;pathOnly=0;loginLaunching=1;guard=(H)1;pathRetryUntil=30100;
    assert(defer_login_check() && retryingPath && pathRetryAt==2100 && trafficPaused);
    tray_sync();assert(mark==4 && !alerts);
    retryingPath=0;pathRetryUntil=100;assert(!defer_login_check() && trafficPaused);
    pathRetryUntil=30100;loginLaunching=0;assert(!defer_login_check() && !retryingPath);
    guard=0;pathRetryUntil=pathRetryAt=0;
    firstPath=pathRequired=pathOnly=trafficPaused=0;diagThread=0;
    expectedAlert=L"Brisa DNS · DNS conectado";tray_sync();tray_sync();
    assert(mark==3 && alerts==1 && weq(indicator.provider,L"NextDNS"));
    tray_add();assert(mark==3 && alerts==1);
    expectedAlert=L"Brisa DNS · DNS suspenso";
    pathRequired=trafficPaused=1;tray_sync();tray_sync();assert(mark==5 && alerts==2);
    diagThread=(H)1;pathOnly=1;tray_sync();assert(mark==4 && alerts==2);
    diagThread=0;pathOnly=0;tray_sync();assert(mark==5 && alerts==2);
    expectedAlert=L"Brisa DNS · Conexão retomada";
    pathRequired=trafficPaused=0;tray_sync();assert(alerts==3 && mark==3);
    state=REVERTING;tray_sync();state=STOPPING;tray_sync();assert(mark==4 && alerts==3);
    expectedAlert=L"Brisa DNS · DNS desconectado";state=IDLE;tray_sync();tray_sync();assert(mark==2 && alerts==4);
    trayPrefs.alerts=0;state=ONLINE;tray_sync();assert(mark==3 && alerts==4);
    state=NEEDS_RESTORE;tray_sync();assert(mark==7 && alerts==4);
    state=IDLE;tray_sync();trayPrefs.alerts=1;tray_sync();assert(mark==2 && alerts==4);
    loginArgument=loginPending=loginEnabled=1;assert(start_hidden());
    trayPrefs.background=0;assert(!start_hidden());trayPrefs.background=1;trayon=0;assert(!start_hidden());
    puts("Policy passed: tray status, validation, VPN interruption, recovery, mute and no duplicate notifications");
}
int main(void){
    test_shield();test_route();test_files();
    assert(check_path() && !canaryId);
    failCanary=1;assert(!check_path());failCanary=2;assert(!check_path());
    failCanary=0;diag.vpn=17;diag.lan=22;expect=17;
    assert(check_path() && !diag.failure && !canaryId);
    expect=denyIndex=17;assert(!check_path() && diag.failure==2);
    expect=17;denyIndex=22;assert(!check_path() && diag.failure==3);
    engine.plan.mode=GAME_SINGLE;chosen=0;cards[0].idx=22;
    prepare_path_test();assert(!diag.vpn && diag.lan==22);
    expect=22;denyIndex=0;assert(check_path());
    denyIndex=22;assert(!check_path() && diag.failure==3);
    engine.plan.mode=0;
    test_game();test_saved_cards();test_providers();test_nextdns();test_indicator();test_device();
    puts("Policy passed: Windows path validation rejects missing query and unrelated answer (simulated)");
}
