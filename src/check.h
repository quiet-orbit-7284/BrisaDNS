// The same offline checks are available on Windows, without administrator rights.
#define CHECK(expr) do{if(!(expr))return __LINE__;}while(0)
static int selftest(void){
    static Plan p; byte q[512],a[512];Result r; Question f;
    int n=makequery(q,"www.Example.org",1,234);
    CHECK(n==33 && question(q,n,&f) && same(f.name,"www.example.org"));
    CHECK(!question(q,n-1,&f) && !question(q,10,&f));
    CHECK(rules(&p,"# test\r\n + ok.ads.test\r\n- ads.test\r\nquad9 *.test\r\n")==0);
    CHECK(route(&p,"a.ads.test")==-1 && route(&p,"ads.test")==-1);
    CHECK(route(&p,"ok.ads.test")==0 && route(&p,"notads.test")==3 && route(&p,"test")==0);
    CHECK(rules(&p,"\r\n- a..b")==2 && rules(&p,"- abc\nno bad")==2);
    CHECK(rules(&p,"- example.org")==0);
    CHECK(resolve(&p,q,n,a,0,&r)==n && r.dest==-1 && word(a)==234 && (a[3]&15)==3);
    CHECK(r.block==LOCAL_BLOCK && !block_reason(a,n,n,0));
    int sign;
    CHECK(classify_answer(a,n,&f,CONTROLD_DNS,0,&sign)==LIKELY_BLOCK && sign==EMPTY_NEGATIVE);
    CHECK(classify_answer(a,n,&f,NEXT_DNS,0,&sign)==ALLOW);
    byte cname[]={192,12,0,5,0,1,0,0,0,60,0,22,9,'b','l','o','c','k','p','a','g','e',7,'n','e','x','t','d','n','s',2,'i','o',0};
    byte page[512];reply(q,&f,page,0);page[7]=1;bytes(page+n,cname,sizeof cname);
    CHECK(classify_answer(page,n+sizeof cname,&f,NEXT_DNS,0,&sign)==DNS_BLOCK && sign==NEXT_PAGE);
    int company=owner_of("ads.google.com");CHECK(company>0 && !owner_of("notgoogle.com"));
    Ranking ranking[FILTERS]={0};int order[2];
    rank_event(ranking,-1,LOCAL_BLOCK,company,1);
    CHECK(ranking[LOCAL_FILTER].total==1 && ranking[PRIMARY_FILTER].total==0);
    CHECK(top_items(ranking[ALL_BLOCKS].company,COUNT(owners),order,2)==1 && order[0]==company);
    CHECK(countries[owners[company].country].iso[0]=='U');
    CHECK(answer(q,&f,a,n));a[1]++;CHECK(!answer(q,&f,a,n));a[1]--;
    a[13]++;CHECK(!answer(q,&f,a,n));
    q[12]=0xc0;CHECK(!question(q,n,&f));
    for(int i=0;i<COUNT(presets);i++)if(*presets[i].key)
        CHECK(endpoint(&p.primary,presets[i].url,presets[i].ips));
    CHECK(endpoint(&p.primary,"https://dns.nextdns.io/abcdef","45.90.28.0 45.90.30.0"));
    CHECK(provider_id(&p.primary)==NEXT_DNS);
    CHECK(endpoint(&p.primary,presets[CD_ADS_PRESET].url,presets[CD_ADS_PRESET].ips) &&
        provider_id(&p.primary)==CONTROLD_DNS && same(p.primary.path,"/p2"));
    CHECK(endpoint(&p.primary,presets[CD_OPEN_PRESET].url,presets[CD_OPEN_PRESET].ips) &&
        provider_id(&p.primary)==CD_OPEN);
    CHECK(!endpoint(&p.primary,"https://dns.nextdns.io/SEU-ID","45.90.28.0"));
    CHECK(!endpoint(&p.primary,"https://dns.google/a\r\nx","8.8.8.8"));
    CHECK(!endpoint(&p.primary,"https://dns.google/dns-query",""));
    CHECK(!endpoint(&p.primary,"udp://127.0.0.1","") && !endpoint(&p.primary,"udp://[::1]",""));
    CHECK(endpoint(&p.primary,"udp://[2001:db8::1]:5555","") && p.primary.port==5555);
    const char *body="HTTP/1.1 200 OK\r\nContent-Type: application/dns-message\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nabcd\r\n8\r\nefghijkl\r\n0\r\n\r\n";
    CHECK(http_body((const byte*)body,len(body),a,0)==12 && a[11]=='l');
    CHECK(!http_body((const byte*)body,len(body)-1,a,0));
    CHECK(http_body((const byte*)"HTTP/1.1 302 Moved\r\n\r\n",22,a,1)<0);
    n=makequery(q,"example.org",1,42);CHECK(question(q,n,&f));
    CHECK(rules(&p,"google example.org")==0);
    p.mode=1;p.cache=1;p.primary.proto=PLAIN;
    CHECK(resolve(&p,q,n,a,0,&r)==n && r.code==-2 && !r.dest && (a[3]&15)==2);
    p.mode=2;p.primary.proto=DOH;p.primary.pin=0;p.primary.luid=0;
    CHECK(resolve(&p,q,n,a,0,&r)==n && r.code==-2 && !r.dest && (a[3]&15)==2);
    p.mode=GAME_PAIR;
    CHECK(resolve(&p,q,n,a,0,&r)==n && r.code==-2 && !r.dest && (a[3]&15)==2);
    p.mode=GAME_SINGLE;
    CHECK(!two_links(p.mode) && has_filters(p.mode) && game_filter(p.mode));
    CHECK(resolve(&p,q,n,a,0,&r)==n && r.code==-2 && !r.dest && (a[3]&15)==2);
    p.mode=VPN_SPLIT;
    CHECK(resolve(&p,q,n,a,0,&r)==n && r.code==-2 && !r.dest && (a[3]&15)==2);
    int k=reply(q,&f,a,0);
    byte rr[]={0xc0,12,0,1,0,1,0,0,0,60,0,4,192,0,2,42};
    a[7]=1;bytes(a+k,rr,16);
    const char *header="HTTP/1.1 200 OK\r\nAge: 5\r\nCache-Control: public, max-age=35\r\n\r\n";
    Freshness h=http_age((const byte*)header,len(header));CHECK(h.age==5 && h.life==35);
    age_records(a,k+16,k,h);CHECK(readttl(a+k+6)==30);
    zero(&r,sizeof r);COPY(r.ip,"192.0.2.42");COPY(r.name,"example.org");r.proto=DOH;
    cache_response(q,n,&f,a,k+16,&r,100);
    put(q,12);CHECK(cached_answer(q,n,a,&r,1100)==k+16 && word(a)==12 && r.cached && readttl(a+k+6)==29);
    CHECK(!cached_answer(q,n,a,&r,30100));
    q[3]=16;CHECK(!cacheable(q,n,&f) && !cached_answer(q,n,a,&r,1200));q[3]=0;
    CHECK(resolve(&p,q,n,a,0,&r)==n && r.code==-2 && !r.cached);
    header="HTTP/1.1 200 OK\r\nCache-Control: private, no-store\r\n\r\n";
    CHECK(!http_age((const byte*)header,len(header)).life);
    flush_cache();CHECK(!cached_answer(q,n,a,&r,1200));
    char canary[64];canary_name(canary,0xabcdef12);
    n=makequery(q,canary,1,233);
    canaryId=0xabcdef12;
    CHECK(resolve(&p,q,n,a,0,&r)==n+16 && canarySeen==canaryId && r.internal && a[n+15]==42);
    canaryId=canarySeen=0;
    p.mode=p.cache=0;
    return 0;
}
#undef CHECK
