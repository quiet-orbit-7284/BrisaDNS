#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include "../src/dns.h"
#include "../src/net.h"
#include "../src/win.h"
#include "../src/history.h"
#include "../src/geo.h"
static void check_domains(void){
    assert(!owner_of("notgoogle.com") && !owner_of("google.com.example"));
    int a=owner_of("WWW.google.COM"),b=owner_of("pagead2.googlesyndication.com");
    assert(a && a==b && a==owner_of("ad.doubleclick.net") && owners[a].country==US);
    assert(owner_of("g1.globo.com") && owners[owner_of("g1.globo.com")].country==BR);
    int count=0;
    for(int i=1;i<COUNT(owners);i++){
        const char *s=owners[i].domains;
        while(*s){
            char b[256];const char *q=s;while(*s && *s!=' ')s++;
            assert(slice(b,256,q,s-q) && domain(b) && owner_of(b)==i);count++;if(*s)s++;
        }
    }
    printf("Catalog checked: %d companies/services, %d mappings\n",COUNT(owners)-1,count);
}
static void check_packets(void){
    byte q[512],a[1024];
    int n=makequery(q,"ad.doubleclick.net",1,42);Question f;assert(question(q,n,&f));
    reply(q,&f,a,3);
    assert(!ede_filter(a,n,n) && !block_reason(a,n,n,0));
    reply(q,&f,a,5);assert(!block_reason(a,n,n,0));
    for(int i=0;i<=20;i++){
        reply(q,&f,a,3);a[11]=1;
        byte opt[]={0,0,41,4,208,0,0,0,0,0,10,0,12,0,0,0,15,0,2,0,i};
        bytes(a+n,opt,sizeof opt);
        int m=n+sizeof opt;assert(answer(q,&f,a,m));
        int ede=ede_filter(a,m,n);assert(ede==(i>=15 && i<=17?i:0));
        assert(block_reason(a,m,n,ede)==(ede?DNS_BLOCK:ALLOW));
        int sign=0;
        assert(classify_answer(a,m,&f,CONTROLD_DNS,ede,&sign)==(ede?DNS_BLOCK:ALLOW));
        for(int j=n;j<m;j++)assert(!ede_filter(a,j,n));
        a[m-3]=3;assert(!ede_filter(a,m,n));
    }
    for(int v=0;v<2;v++){
        int l=v?16:4;byte rr[28]={0xc0,12,0,v?28:1,0,1,0,0,0,60,0,l};
        reply(q,&f,a,0);a[7]=1;bytes(a+n,rr,12+l);int m=n+12+l;
        assert(answer(q,&f,a,m) && block_reason(a,m,n,0)==LIKELY_BLOCK);
        a[m-1]=1;assert(!block_reason(a,m,n,0));
        a[7]=2;bytes(a+m,rr,12+l);assert(!block_reason(a,m+12+l,n,0));
    }
}
static void check_providers(void){
    Endpoint e;
    assert(endpoint(&e,"https://dns.nextdns.io/demo12/PC","45.90.28.0") && provider_id(&e)==NEXT_DNS);
    assert(endpoint(&e,"tls://demo12.dns.nextdns.io","45.90.28.0") && provider_id(&e)==NEXT_DNS);
    assert(endpoint(&e,"https://dns.controld.com/demo","76.76.2.22") && provider_id(&e)==CONTROLD_DNS);
    assert(endpoint(&e,"https://freedns.controld.com/p2","76.76.2.11") && provider_id(&e)==CONTROLD_DNS);
    assert(endpoint(&e,"https://notcontrold.com/dns.nextdns.io","76.76.2.22") && !provider_id(&e));
    byte q[300],a[1024];Question f;int sign;
    int n=makequery(q,"ad.doubleclick.net",1,1);assert(question(q,n,&f));
    for(int rc=1;rc<7;rc++){
        reply(q,&f,a,rc);
        int expected=rc==3 || rc==5;
        assert(classify_answer(a,n,&f,CONTROLD_DNS,0,&sign)==(expected?LIKELY_BLOCK:ALLOW));
        assert(sign==(expected?EMPTY_NEGATIVE:NO_SIGN));
        assert(!classify_answer(a,n,&f,NEXT_DNS,0,&sign));
        assert(!classify_answer(a,n,&f,CD_OPEN,0,&sign));
        assert(!classify_answer(a,n,&f,OTHER_DNS,0,&sign));
        a[3]|=32;assert(!classify_answer(a,n,&f,CONTROLD_DNS,0,&sign));a[3]&=~32;
        a[9]=1;assert(!classify_answer(a,n,&f,CONTROLD_DNS,0,&sign));
    }
    reply(q,&f,a,3);a[11]=1;
    byte opt[11]={0,0,41,4,208};bytes(a+n,opt,11);
    assert(classify_answer(a,n+11,&f,CONTROLD_DNS,0,&sign)==LIKELY_BLOCK);
    a[n+5]=1;assert(!classify_answer(a,n+11,&f,CONTROLD_DNS,0,&sign));
    byte cname[]={192,12,0,5,0,1,0,0,1,44,0,22,9,'b','L','O','C','k','p','a','g','e',7,'n','e','x','t','d','n','s',2,'i','o',0};
    byte addr[]={192,12,0,1,0,1,0,0,1,44,0,4,192,0,2,123};
    reply(q,&f,a,0);a[7]=2;bytes(a+n,cname,sizeof cname);
    addr[1]=n+12;bytes(a+n+sizeof cname,addr,sizeof addr);
    int m=n+sizeof cname+sizeof addr;
    assert(answer(q,&f,a,m));
    assert(classify_answer(a,m,&f,NEXT_DNS,0,&sign)==DNS_BLOCK && sign==NEXT_PAGE);
    assert(!classify_answer(a,m,&f,CONTROLD_DNS,0,&sign));
    a[n+13]='x';assert(!classify_answer(a,m,&f,NEXT_DNS,0,&sign));a[n+13]='b';
    a[n+1]=15;assert(!classify_answer(a,m,&f,NEXT_DNS,0,&sign));a[n+1]=12;
    a[n+12]=192;a[n+13]=n+12;
    assert(!classify_answer(a,m,&f,NEXT_DNS,0,&sign));
    n=makequery(q,"x.nextdns.io",1,2);assert(question(q,n,&f));
    reply(q,&f,a,0);a[7]=1;bytes(a+n,cname,22);a[n+11]=12;a[n+22]=192;a[n+23]=14;
    assert(answer(q,&f,a,n+24) && classify_answer(a,n+24,&f,NEXT_DNS,0,&sign)==DNS_BLOCK);
    for(int j=0;j<n+24;j++)assert(!classify_answer(a,j,&f,NEXT_DNS,0,&sign));
    reply(q,&f,a,0);a[7]=1;addr[1]=12;zero(addr+12,4);bytes(a+n,addr,sizeof addr);
    for(int i=0;i<3;i++){
        assert(classify_answer(a,n+sizeof addr,&f,i,0,&sign)==LIKELY_BLOCK && sign==NULL_IP);
        assert(classify_answer(a,n+sizeof addr,&f,i,15,&sign)==DNS_BLOCK && sign==NO_SIGN);
    }
    Result r={.type=1,.provider=CONTROLD_DNS,.ip="192.0.2.123"};
    Stats st={0};COPY(st.pageIP[0],r.ip);r.dest=1;match_page(&st,&r);assert(!r.block);
    r.dest=0;match_page(&st,&r);assert(r.block==LIKELY_BLOCK && r.sign==KNOWN_PAGE);
    remember(&st,&r,(Time){0},1);assert(st.rank[LIKELY_FILTER].total==1 && !st.rank[CONFIRMED_FILTER].total);
    reset_entries(&st,1);assert(!*st.pageIP[0] && !st.rank[LIKELY_FILTER].total);
    puts("Providers passed: Control D, NextDNS CNAME, generic null IP, EDE, manual and negative controls");
}
static void check_history(void){
    Time t={0};Stats s={0};int cap=50000;
    Entry *big=calloc(cap,sizeof(Entry));Entry *small=calloc(200,sizeof(Entry));assert(big&&small);
    migrate_entries(&s,big,cap);Result q={.block=LOCAL_BLOCK,.dest=-1};
    remember(&s,&q,t,1);assert(!s.saved && s.rank[0].total==1 && s.blocked==1);
    reset_entries(&s,0);assert(s.rank[0].total==1);
    reset_entries(&s,1);assert(!s.rank[0].total);
    s.record=1;
    for(int i=0;i<100123;i++){
        q.dest=(i%5==0)?-1:(i%5==1)?0:2;
        q.block=(int[]){LOCAL_BLOCK,DNS_BLOCK,LIKELY_BLOCK,ALLOW,ALLOW}[i%5];
        int owner=i%5==0?owner_of("globo.com"):i%5==1?1:0;
        remember(&s,&q,t,owner);
    }
    assert(s.saved==cap && s.ring[logindex(&s,0)].serial==50124);
    assert(s.rank[0].total==60075 && s.rank[0].possible==20025 && s.rank[0].unknown==20025);
    assert(s.rank[PRIMARY_FILTER].total==20025 && s.rank[LOCAL_FILTER].total==20025);
    assert(s.rank[OTHER_FILTER].total==20025 && s.rank[CONFIRMED_FILTER].total==40050);
    assert(s.rank[0].nation[US]==20025 && s.rank[0].nation[BR]==20025);
    migrate_entries(&s,small,200);
    assert(s.saved==200 && s.rank[0].total==60075 && s.rank[0].possible==20025);
    assert(s.ring[logindex(&s,0)].serial==99924 && s.ring[logindex(&s,199)].serial==100123);
    migrate_entries(&s,big,cap);assert(s.saved==200 && s.rank[LOCAL_FILTER].total==20025);
    reset_entries(&s,1);assert(!s.saved && !s.blocked && !s.count && !s.rank[0].total && s.record);
    int order[3];int totals[]={1000,6,10,1,3,8,9,6};assert(top_items(totals,8,order,3)==3);
    assert(order[0]==2 && order[1]==6 && order[2]==5);
    free(big);free(small);
}
static int geo_calls,geo_read;
static Str geo_path;
H WinHttpOpen(Str agent,U proxy,Str x,Str y,U f){
    assert(agent && proxy==1 && !x && !y && !f);geo_calls++;return (H)1;
}
int WinHttpSetTimeouts(H h,int a,int b,int c,int d){return h && a && b && c && d;}
H WinHttpConnect(H h,Str host,u16 port,U reserved){
    assert(h && weq(host,L"api.country.is") && port==443 && !reserved);return (H)2;
}
H WinHttpOpenRequest(H h,Str method,Str path,Str ver,Str ref,Str *accept,U flags){
    assert(h && weq(method,L"GET") && weq(path,geo_path) && !ver && !ref && !accept && flags==0x800000);
    geo_read=0;return (H)3;
}
int WinHttpSetOption(H h,U opt,void *v,U size){return h && opt==88 && size==4 && *(U*)v==0;}
int WinHttpSendRequest(H h,Str hdr,U n,void*body,U len,U all,Q ctxdummy){return h && !hdr && !n && !body && !len && !all && !ctxdummy;}
int WinHttpReceiveResponse(H h,void *p){return h&&!p;}
int WinHttpQueryHeaders(H h,U info,Str s,void *p,U *size,U *i){
    assert(h && info==0x20000013 && !s && !i && *size==4);*(U*)p=200;return 1;
}
int WinHttpReadData(H h,void *data,U cap,U *n){
    const char *parts[]={"{\"ip\":\"8.8.8.8\",\"cou","ntry\":\"BR\"}",""};
    assert(h && cap>128 && geo_read<3);const char *s=parts[geo_read++];*n=len(s);bytes(data,s,*n);return 1;
}
int WinHttpCloseHandle(H h){return h!=0;}
static void check_geo_worker(void){
    GeoLookup g={0};
    COPY(g.ip,"127.0.0.1");assert(lookup_worker(&g)!=0 && !geo_calls);
    COPY(g.ip,"8.8.8.8");geo_path=L"/8.8.8.8";
    assert(!lookup_worker(&g) && same(g.out,"BR") && geo_calls==1);
    g.self=1;geo_path=L"/";assert(!lookup_worker(&g) && geo_calls==2);
}
static void check_geo(void){
    char out[3];
    assert(geo_json("{\"ip\":\"8.8.8.8\", \"country\" : \"BR\"}",out) && same(out,"BR"));
    assert(!geo_json("{\"country\":null}",out) && !geo_json("{\"country\":\"ABC\"}",out));
    assert(!geo_json("<html>",out) && !geo_json("{\"country\":\"",out));
    assert(public_ip("8.8.8.8") && public_ip("2606:4700:4700::1111"));
    const char *bad[]={"","::1","::","0.0.0.0","192.168.1.1","10.7.7.7","100.64.0.2","169.254.0.5","172.16.1.2","127.0.0.2","fc00::1","2001:db8::1","fe80::1","::ffff:8.8.8.8","example.org","198.51.100.5","255.255.255.255"};
    for(int i=0;i<COUNT(bad);i++)assert(!public_ip(bad[i]));
}
int main(void){check_domains();check_packets();check_providers();check_history();check_geo();check_geo_worker();puts("Analytics suite passed.");return 0;}
