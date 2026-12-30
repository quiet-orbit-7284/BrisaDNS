// Local packet fixtures for the optional IPv4 preference. Real DNS parser,
// cache, decision code and classification. No VPN, domains or external I/O.
#include <stdio.h>
#include <assert.h>
#include <string.h>
#include "../src/dns.h"
#include "../src/net.h"
enum {PASS,MIXED,V6LOCAL,ALIAS,UNRELATED,BLOCKED,DNS_AD,SIGNED,BAD_SIZE,EMPTY,
    EDNS_DO,OPT_PLAIN,REFUSED,NX,TIMEOUT,TRUNCATED,PRIVATE,BAD_CLASS,EXTRA,PAUSE,
    REROUTE,OTHER_SERVICE,FILTER,EDE,TOGGLE_OFF,CYCLE,SOA};
static Plan testPlan;
static inline void set_game_ipv4(int on);
static int sample6,sample4,requests,currentRoute=1,hit;
static byte original[1024];static int originalSize;
static int mock_route(const Endpoint *e,int mode){
    assert(e==&testPlan.primary && e->pin==23 && e->luid==4567 && game_filter(mode));
    return currentRoute;
}
static int mock_resolve(const Plan *p,const byte *q,int n,byte *a,int tcp,Result *r){
    assert(p==&testPlan);
    Question f;assert(question(q,n,&f) && same(f.name,"service.example.org"));
    zero(r,sizeof *r);
    r->type=f.type;COPY(r->name,f.name);
    int v6=f.type==28,which=v6?sample6:sample4;
    requests++;
    if(requests>1)assert(requests==2 && !v6 && f.type==1 && tcp);
    int k=0;
    if(p->cache && cacheable(q,n,&f))k=cached_answer(q,n,a,r,1000);
    if(k){hit++;goto done;}
    r->provider=NEXT_DNS;
    if(which==PAUSE)trafficPaused=1;
    if(which==REROUTE)currentRoute=0;
    if(which==TOGGLE_OFF)set_game_ipv4(0);
    if(which==OTHER_SERVICE)r->dest=1;
    if(which==TIMEOUT){r->code=-1;k=reply(q,&f,a,2);goto done;}
    if(which==NX || which==REFUSED){r->code=which==NX?3:5;k=reply(q,&f,a,r->code);goto done;}
    k=reply(q,&f,a,which==TRUNCATED?16:0);
    if(which==TRUNCATED || which==EMPTY)goto done;
    if(which==DNS_AD)a[3]|=32;
    if(which==ALIAS || which==CYCLE){
        byte alias[]={0xc0,12,0,5,0,1,0,0,0,60,0,6,3,'c','d','n',0xc0,20};
        if(which==CYCLE){alias[11]=2;alias[12]=0xc0;alias[13]=12;}
        int size=12+alias[11];bytes(a+k,alias,size);k+=size;a[7]++;
    }
    for(int i=0;i<(which==MIXED?2:1);i++){
        byte rec[]={0xc0,12,0,0,0,1,0,0,0,60,0,0,0x26,0x06,0x47,0x00,0,0,0,0,0,0,0,0,0,0,0,1};
        if(which==ALIAS)rec[1]=f.end+12;
        if(which==UNRELATED)rec[1]=20;
        if(which==BAD_CLASS)rec[5]=3;
        rec[3]=which==SIGNED?46:f.type;
        rec[11]=which==BAD_SIZE?3:v6?16:4;
        if(!v6){rec[12]=93;rec[13]=184;rec[14]=216;rec[15]=34;}
        if(which==BLOCKED)zero(rec+12,16);
        if(which==V6LOCAL || i)rec[12]=0xfd;
        if(which==PRIVATE)rec[12]=10;
        a[7]++;bytes(a+k,rec,12+rec[11]);k+=12+rec[11];
    }
    if(which==SOA){a[7]--;a[9]++;}
    if(which==EDNS_DO || which==OPT_PLAIN || which==EDE || which==EXTRA){
        byte opts[]={0,0,41,4,208,0,0,0,0,0,0,0,15,0,2,0,15};
        if(which==EDNS_DO)opts[7]=128;
        if(which==EXTRA)opts[2]=1;
        if(which==EDE)opts[10]=6;
        bytes(a+k,opts,11+opts[10]);k+=11+opts[10];a[11]++;
    }
    firstip(a,k,f.end,r->ip);
    r->ede=ede_filter(a,k,f.end);
    r->block=classify_answer(a,k,&f,r->provider,r->ede,&r->sign);
    if(which==FILTER)r->block=LOCAL_BLOCK;
    if(p->cache && cacheable(q,n,&f))cache_response(q,n,&f,a,k,r,1000);
done:
    if(requests==1){bytes(original,a,k);originalSize=k;}
    return k;
}
#define resolve mock_resolve
#define resolver_route mock_route
#include "../src/game_ipv4.h"
#undef resolve
#undef resolver_route
static void check(int six,int four,int qflag,int expected,int calls){
    sample6=six;sample4=four;requests=trafficPaused=0;currentRoute=1;
    byte q[320],a[MAXMSG];Result r;
    int n=makequery(q,"service.example.org",qflag==1?1:28,7890);
    if(qflag==16 || qflag==32)q[3]|=qflag;
    if(qflag>=100){
        byte opt[]={0,0,41,4,208,0,0,0,0,0,0,0,8,0,0};
        if(qflag==101)opt[7]=128;
        if(qflag==102)opt[10]=4;
        bytes(q+n,opt,11+opt[10]);q[11]=1;n+=11+opt[10];
    }
    Question f;assert(question(q,n,&f));
    for(int tcp=0;tcp<=1;tcp++){
        requests=0;currentRoute=1;trafficPaused=0;
        int k=client_resolve(&testPlan,q,n,a,tcp,&r);
        assert(requests==calls && answer(q,&f,a,k));
        if(expected==1){
            assert(r.v4hint && !r.block && !r.code && !*r.ip && k==f.end);
            assert(!word(a+6) && !word(a+8) && !word(a+10) && !(a[3]&63) && word(a+f.end-4)==28);
        }else if(expected==-2)assert(!r.v4hint && r.code==-2 && (a[3]&15)==2);
        else assert(!r.v4hint && k==originalSize && !memcmp(a,original,k));
        if(four==TOGGLE_OFF)set_game_ipv4(1);
    }
}
int main(void){
    testPlan.primary=(Endpoint){.proto=DOH,.pin=23,.luid=4567};
    testPlan.mode=GAME_SINGLE;check(PASS,PASS,0,0,1);
    set_game_ipv4(1);
    for(int mode=0;mode<=GAME_SINGLE;mode++){
        testPlan.mode=mode;
        int ok=mode==3 || mode==5;
        check(PASS,PASS,0,ok,1+ok);
    }
    testPlan.primary.proto=PLAIN;check(PASS,PASS,0,0,1);
    testPlan.primary.proto=DOT;testPlan.primary.pin=0;check(PASS,PASS,0,0,1);
    testPlan.primary.pin=23;check(PASS,PASS,0,1,2);
    check(ALIAS,ALIAS,0,1,2);check(OPT_PLAIN,OPT_PLAIN,100,1,2);
    int skip[]={UNRELATED,BLOCKED,DNS_AD,SIGNED,BAD_SIZE,EMPTY,EDNS_DO,REFUSED,NX,TIMEOUT,
        TRUNCATED,BAD_CLASS,EXTRA,OTHER_SERVICE,FILTER,EDE,CYCLE,SOA};
    for(int j=0;j<COUNT(skip);j++){
        check(skip[j],PASS,0,0,1);check(PASS,skip[j],0,0,2);
    }
    check(MIXED,PASS,0,0,1);check(V6LOCAL,PASS,0,0,1);check(PASS,PRIVATE,0,0,2);
    check(PASS,PAUSE,0,-2,2);check(PASS,REROUTE,0,-2,2);check(PASS,TOGGLE_OFF,0,0,2);
    check(PASS,PASS,1,0,1);check(PASS,PASS,16,0,1);check(PASS,PASS,32,0,1);
    check(PASS,PASS,101,0,1);check(PASS,PASS,102,0,1);
    testPlan.cache=1;check(PASS,PASS,0,1,2);assert(hit==2);
    set_game_ipv4(0);check(PASS,PASS,0,0,1);assert(hit==4);
    puts("Game IPv4 passed: UDP, TCP, two guarded game modes, DNSSEC, aliases, EDNS, filters, VPN loss and raw cache");
}
