// Session-only. This is a DNS policy, not an exemption in Windows Filtering
// Platform. The proxy cannot identify the application behind a DNS packet.
static int prefer4;
static inline int game_ipv4(void){return __atomic_load_n(&prefer4,__ATOMIC_ACQUIRE);}
static inline void set_game_ipv4(int on){__atomic_store_n(&prefer4,on,__ATOMIC_RELEASE);}
#ifdef _WIN32
static int game_page(const Result *r);
#else
static int game_page(const Result *r){(void)r;return 0;}
#endif
static int game_public4(const byte *ip){
    if(!ip[0] || ip[0]>=224 || ip[0]==10 || ip[0]==127)return 0;
    if(ip[0]==100 && (ip[1]&192)==64)return 0;
    if(ip[0]==169 && ip[1]==254)return 0;
    if(ip[0]==172 && (ip[1]&240)==16)return 0;
    if(ip[0]==192 && (ip[1]==168 || (!ip[1] && (!ip[2] || ip[2]==2)) ||
        (ip[1]==88 && ip[2]==99)))return 0;
    if(ip[0]==198 && (ip[1]==18 || ip[1]==19 || (ip[1]==51 && ip[2]==100)))return 0;
    return !(ip[0]==203 && ip[1]==0 && ip[2]==113);
}
// Validate the entire chain. An address from an unrelated owner, OPT with
// options, DNSSEC material, a mixed RRset or a negative answer is ineligible.
static int game_chain(const byte *q,const Question *f,const byte *a,int m,const Result *r){
    if(r->dest || r->block || r->ede || r->code || r->sign || !r->ip[0] ||
       !answer(q,f,a,m) || (a[2]&2) || (a[3]&127) || word(a+8) ||
       !word(a+6) || word(a+6)>64 || word(a+10)>1 || game_page(r))return 0;
    int pos=f->end,found=0;
    char owner[256],current[256],next[256];COPY(current,f->name);
    for(int i=0;i<word(a+6);i++){
        int rr=skipname(a,m,pos);
        if(rr<0 || rr+10>m || word(a+rr+2)!=1 ||
           !dns_label_text(a,pos,rr,owner) || !same(owner,current))return 0;
        int type=word(a+rr),size=word(a+rr+8);pos=rr+10+size;
        if(pos>m)return 0;
        const byte *data=a+rr+10;
        if(type==5){
            if(found || !dns_label_text(a,rr+10,pos,next) || same(current,next) ||
               same(f->name,next) || same(next,"blockpage.nextdns.io"))return 0;
            COPY(current,next);
        }else if(type==28 && f->type==28 && size==16 && (data[0]&224)==32)found=1;
        else if(type==1 && f->type==1 && size==4 && game_public4(data))found=1;
        else return 0;
    }
    if(!found)return 0;
    if(!word(a+10))return pos==m;
    return m==pos+11 && !a[pos] && word(a+pos+1)==41 &&
        !readttl(a+pos+5) && !word(a+pos+9);
}
// Keep the positive raw AAAA in the ordinary cache. Never cache the synthetic
// response. A confirmation goes through the same rules, cache and VPN pin,
// without re-entering this wrapper. No IP address is invented or redirected.
static int game_answer(const Plan *p,const byte *q,int n,byte *a,int m,Result *r){
    Question f;
    if(!question(q,n,&f) || f.type!=28 || q[2]!=1 || q[3] ||
       !cacheable(q,n,&f) || !game_chain(q,&f,a,m,r))return m;
    byte query[320],v4[MAXMSG];Result other;
    bytes(query,q,n);put(query+f.end-4,1);
    f.type=1;
    int k=resolve(p,query,n,v4,1,&other);
    r->ms+=other.ms;
    if(other.code==-2 || __atomic_load_n(&trafficPaused,__ATOMIC_ACQUIRE) ||
       !resolver_route(&p->primary,p->mode)){
        r->code=-2;r->ip[0]=0;return reply(q,&f,a,2);
    }
    if(!game_ipv4() || !game_chain(query,&f,v4,k,&other))return m;
    r->v4hint=1;r->ip[0]=0;
    return reply(q,&f,a,0); // NODATA, not NXDOMAIN. Keep the original AAAA question.
}
static int client_resolve(const Plan *p,const byte *q,int n,byte *a,int tcp,Result *r){
    int m=resolve(p,q,n,a,tcp,r);
    if(m>0 && r->type==28 && game_filter(p->mode) && game_ipv4() &&
       p->primary.pin && p->primary.luid && (p->primary.proto==DOH || p->primary.proto==DOT))
        return game_answer(p,q,n,a,m,r);
    return m;
}
