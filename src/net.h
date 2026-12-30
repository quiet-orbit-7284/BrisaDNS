// Keep IP parsing and address selection independent of the system resolver.
#ifdef _WIN32
typedef uintptr_t Sock;
#define BAD ((Sock)-1)
#define INET6 23
extern int inet_pton(int,const char*,void*);
extern Sock socket(int,int,int),accept(Sock,void*,int*);
extern int setsockopt(Sock,int,int,const void*,int),closesocket(Sock),
 bind(Sock,const void*,int),listen(Sock,int),connect(Sock,const void*,int),
 send(Sock,const void*,int,int),recv(Sock,void*,int,int),recvfrom(Sock,void*,int,int,void*,int*),
 sendto(Sock,const void*,int,int,const void*,int),ioctlsocket(Sock,int,u32*),WSAGetLastError(void);
extern int WSAStartup(u16,void*);
typedef struct {u32 n; Sock s[64];} Set;
extern int select(int,Set*,Set*,Set*,const int*);
#define SOL 65535
#define SNDT 0x1005
#define RCVT 0x1006
#define STOP closesocket
typedef int AddrLen;
static u64 now(void){return GetTickCount64();}
static int deadline(Sock s,int ms){
    return !setsockopt(s,SOL,SNDT,&ms,4) && !setsockopt(s,SOL,RCVT,&ms,4);
}
static int dial(Sock s,const void *addr,int n){
    u32 nb=1;
    if(ioctlsocket(s,0x8004667e,&nb)) return 0;
    if(connect(s,addr,n)){
        if(WSAGetLastError()!=10035) return 0;
        int tv[2]={2,0}; Set wr={1,{s}},ex=wr;
        if(select(0,0,&wr,&ex,tv)!=1 || !wr.n || ex.n) return 0;
    }
    nb=0;return !ioctlsocket(s,0x8004667e,&nb);
}
#else
#include <unistd.h>
#include <sys/socket.h>
#include <sys/time.h>
#include <arpa/inet.h>
#include <time.h>
#include <openssl/ssl.h>
typedef int Sock;
typedef socklen_t AddrLen;
#define BAD (-1)
#define INET6 AF_INET6
#define STOP close
static u64 now(void){struct timespec ts;clock_gettime(CLOCK_MONOTONIC,&ts);return (u64)ts.tv_sec*1000+ts.tv_nsec/1000000;}
static int deadline(Sock s,int ms){
    struct timeval tv={ms/1000,(ms%1000)*1000};
    return !setsockopt(s,SOL_SOCKET,SO_SNDTIMEO,&tv,sizeof tv) && !setsockopt(s,SOL_SOCKET,SO_RCVTIMEO,&tv,sizeof tv);
}
static int dial(Sock s,const void *a,int n){return !connect(s,a,n);}
#endif
static int parseip(const char *ip,byte raw[16]){
    zero(raw,16); if(inet_pton(2,ip,raw)==1) return 4;
    if(inet_pton(INET6,ip,raw)==1)return 6;
    return 0;
}
typedef struct {u16 af;byte port[2],data[24];} Address;
static int address(Address *a,const char *ip,int port){
    byte b[16];int kind=parseip(ip,b);
    if(!kind)return 0;
    zero(a,sizeof *a);a->af=kind==4?2:INET6;put(a->port,port);
    bytes(a->data+(kind==4?0:4),b,kind==4?4:16);
    return kind==4?16:28;
}
static int sendall(Sock fd,const byte *s,int n){
    while(n>0){int k=send(fd,s,n,0);if(k<=0)return 0; n-=k;s+=k;}
    return 1;
}
static int receive(Sock fd,byte *d,int n){
    u64 t=now();
    while(n>0){
        if(now()-t>4000) return 0;
        int k=recv(fd,d,n,0); if(k<=0)return 0;n-=k;d+=k;
    }
    return 1;
}
static Sock local_socket(int v6,int tcp,int port){
    Address a; int n=address(&a,v6?"::1":"127.0.0.1",port);
    Sock s=socket(a.af,tcp?1:2,0);
    if(s==BAD)return BAD;
#ifdef _WIN32
    int on=1;
    if(setsockopt(s,SOL,-5,&on,4)){STOP(s);return BAD;} // exclusive bind
#endif
    if(bind(s,(const void*)&a,n) || (tcp && listen(s,64))){STOP(s);return BAD;}
    return s;
}
#ifdef _WIN32
#include "schannel.h"
#else
typedef struct {Sock s;SSL_CTX *ctx;SSL *con;} Tunnel;
static int secure(Tunnel *t,const char *host){
    t->ctx=SSL_CTX_new(TLS_client_method());
    if(!t->ctx || !SSL_CTX_set_default_verify_paths(t->ctx)) return 0;
    SSL_CTX_set_verify(t->ctx,SSL_VERIFY_PEER,0);
    t->con=SSL_new(t->ctx);
    return t->con && SSL_set_fd(t->con,t->s)==1 && SSL_set_tlsext_host_name(t->con,host)==1 &&
        SSL_set1_host(t->con,host)==1 && SSL_connect(t->con)==1;
}
static void release(Tunnel *t){ if(t->con)SSL_free(t->con);if(t->ctx)SSL_CTX_free(t->ctx); }
static int tls_write(Tunnel *t,byte *p,int n){return SSL_write(t->con,p,n)==n;}
static int tls_read(Tunnel *t,byte *d,int cap){return SSL_read(t->con,d,cap);}
#endif
static int findcr(const byte *b,int i,int n){
    while(i+1<n){
        if(!b[i]) return -2;
        if(b[i]==13 && b[i+1]==10)return i;
        i++;
    }
    return -1;
}
// 0 means incomplete, -1 malformed. Bound HTTP framing independently of DNS.
static int http_body(const byte *b,int n,byte *out,int eof){
    int i=0,end,l=-1,chunks=0,ct=0;
    char line[2048];
    for(;;){
        if(i>16384)return -1;
        end=findcr(b,i,n); if(end==-1)return eof?-1:0;
        if(end<0 || !slice(line,sizeof line,(const char*)b+i,end-i))return -1;
        if(end==i){i+=2;break;}
        if(i==0){
            if(!begins(line,"HTTP/1.1 200 ") && !begins(line,"HTTP/1.0 200 "))return -1;
        }else{
            char *s=line;while(*s && *s!=':')s++;
            if(!*s)return -1;
            *s++=0;while(*s==' '||*s=='\t')s++;
            if(same(line,"content-length")){
                if(l>=0 || !*s)return -1;
                l=0;
                while(*s){
                    if(*s<'0'||*s>'9')return -1;
                    l=l*10+*s++-'0'; if(l>MAXMSG)return -1;
                }
            }else if(same(line,"transfer-encoding")){
                if(!same(s,"chunked"))return -1;
                chunks=1;
            }else if(same(line,"content-type")){
                if(!begins(s,"application/dns-message"))return -1;
                if(s[23] && s[23]!=';' && s[23]!=' ')return -1;
                ct=1;
            }
        }
        i=end+2;
    }
    if(!ct || (chunks && l>=0))return -1;
    if(!chunks){
        if(l<0){if(!eof)return 0;l=n-i;}
        if(l<12 || l>MAXMSG)return -1;
        if(n-i<l)return eof?-1:0;
        bytes(out,b+i,l);return l;
    }
    int w=0;
    for(int j=0;j<512;j++){
        end=findcr(b,i,n);
        if(end==-1)return eof?-1:0;
        if(end<=i || end-i>128 || b[i]==';')return -1;
        int m=0;
        while(i<end && b[i]!=';'){
            int c=lower(b[i++]);
            if(c>='0' && c<='9')m=16*m+c-'0';
            else if(c>='a' && c<='f')m=16*m+c-'a'+10;
            else return -1;
            if(m>MAXMSG-w)return -1;
        }
        i=end+2;
        if(n-i<m+2)return eof?-1:0;
        if(b[i+m]!=13 || b[i+m+1]!=10)return -1;
        if(!m)return w<12?-1:w;
        bytes(out+w,b+i,m);i+=m+2;w+=m;
    }
    return -1;
}
typedef struct {int age,life;} Freshness;
static int header_seconds(const char *d){
    while(*d==' '||*d=='\t')d++;
    int t=0;
    if(*d<'0'||*d>'9')return -1;
    while(*d>='0' && *d<='9'){
        if(t>100000000)return -1;
        t=t*10+*d++-'0';
    }
    while(*d==' '||*d=='\t')d++;
    return *d && *d!=','?-1:t;
}
static Freshness http_age(const byte *b,int n){
    Freshness h={0,0x7fffffff};
    int seen=0;
    for(int i=0;i<n;){
        int end=findcr(b,i,n);if(end<i)break;
        if(i==end)return h;
        char line[2048];
        if(!slice(line,2048,(const char*)b+i,end-i))break;
        if(begins(line,"age:")){
            int t=header_seconds(line+4);
            if(t<0 || seen++)break;
            h.age=t;
        }
        if(begins(line,"cache-control:")){
            for(char *s=line+14;*s;s++){
                if(begins(s,"no-store") || begins(s,"no-cache"))h.life=0;
                if(begins(s,"max-age")){
                    int t=s[7]=='='?header_seconds(s+8):0;
                    h.life=t<0?0:MIN(h.life,t);
                }
            }
        }
        i=end+2;
    }
    return (Freshness){0,0};
}
// RFC 8484 section 5.1. Account for HTTP Age before giving any answer to
// the OS, even if the in-process cache is disabled. Never rewrite OPT flags.
static void age_records(byte *a,int m,int start,Freshness h){
    if((a[2]&2) || (!h.age && h.life==0x7fffffff))return;
    int count=word(a+6)+word(a+8)+word(a+10);
    for(int i=0;i<count;i++){
        int o=skipname(a,m,start);
        if(o<0 || o+10>m)return;
        if(word(a+o)!=41 && word(a+o)!=250){
            byte *v=a+o+4;u32 ttl=((u32)word(v)<<16)|word(v+2);
            ttl=MIN(ttl,(u32)h.life);
            ttl=ttl>(u32)h.age?ttl-h.age:0;
            put(v,ttl>>16);put(v+2,ttl);
        }
        start=o+10+word(a+o+8);
    }
}
static int tls_dns(Tunnel *t,const Endpoint *e,const byte *q,int n,byte *a,Freshness *age){
    byte packet[8192]; int k=0;
    if(e->proto==DOT){put(packet,n); k=2;}
    else{
#define APPEND(str) do{const char *part=(str);int size=len(part);if(k+size>=COUNT(packet))return 0;bytes(packet+k,part,size);k+=size;}while(0)
        APPEND("POST ");APPEND(e->path);APPEND(" HTTP/1.1\r\nHost: ");APPEND(e->host);
        char b[20];
        if(e->port!=443){APPEND(":");number(b,e->port);APPEND(b);}
        APPEND("\r\nAccept: application/dns-message\r\nContent-Type: application/dns-message\r\nContent-Length: ");
        number(b,n);APPEND(b); APPEND("\r\nConnection: close\r\n\r\n");
#undef APPEND
    }
    if(k+n>COUNT(packet)) return 0;
    bytes(packet+k,q,n);
    if(!tls_write(t,packet,k+n)) return 0;
    byte buf[98304]; int used=0;u64 start=now();
    while(used<COUNT(buf) && now()-start<4500){
        int m=tls_read(t,buf+used,COUNT(buf)-used);
        if(m<0)return 0;
        used+=m;
        if(e->proto==DOT){
            if(used>=2 && used>=word(buf)+2){int l=word(buf);bytes(a,buf+2,l);return l;}
        }else{
            int r=http_body(buf,used,a,!m); if(r){if(r>0 && age)*age=http_age(buf,used);return r<0?0:r;}
        }
        if(!m)return 0;
    }
    return 0;
}
static int route_matches(const Endpoint *e,int idx){
    if(!e->luid)return e->pin==0;
#ifdef _WIN32
    Address dest;U index=0;u64 luid=0;
    if(!e->pin || address(&dest,e->ip[idx],e->port)!=16)return 0;
    return !GetBestInterfaceEx(&dest,&index) && index==e->pin &&
        !ConvertInterfaceIndexToLuid(index,&luid) && luid==e->luid;
#else
    (void)idx;return 0;
#endif
}
// A secondary address of the same resolver may have a different route
// during VPN setup. Never open a socket on that route. No OS fallback.
static int resolver_route(const Endpoint *e,int mode){
    if(!e->pin || !e->luid || !e->ip[0][0])return 0;
    int first=route_matches(e,0);
    if(two_links(mode) || mode==GAME_SINGLE)return first || (*e->ip[1] && route_matches(e,1));
    return first && (!*e->ip[1] || route_matches(e,1));
}
static int outgoing_socket(Sock fd,const Endpoint *e,int idx){
    if(!route_matches(e,idx))return 0;
#ifdef _WIN32
    // For app-routed VPNs, keep the system socket route. GetBestInterfaceEx
    // still has to match the chosen LAN, but cannot attest to VPN carriage.
    if(e->luid && !e->systemRoute){
        U networkIndex=__builtin_bswap32(e->pin);
        // IPPROTO_IP / IP_UNICAST_IF
        return !setsockopt(fd,0,31,&networkIndex,4);
    }
#else
    (void)fd;
#endif
    return 1;
}
static int exchange_age(const Endpoint *e,int idx,const byte *q,int n,byte *a,int tcp,Freshness *age){
    Address addr;int sz=address(&addr,e->ip[idx],e->port);
    if(!sz)return 0;
    int plain=e->proto==PLAIN;
    Sock fd=socket(addr.af,plain && !tcp?2:1,0);
    if(fd==BAD)return 0;
    int m=0;
    if(outgoing_socket(fd,e,idx) && deadline(fd,2500) && dial(fd,&addr,sz) && route_matches(e,idx)){
        if(!plain){
            Tunnel t={.s=fd};
            if(secure(&t,e->host)) m=tls_dns(&t,e,q,n,a,age);
            release(&t);
        }else if(!tcp){
            if(send(fd,q,n,0)==n)m=recv(fd,a,MAXMSG,0);
        }else{
            byte b[2]; put(b,n);
            if(sendall(fd,b,2) && sendall(fd,q,n) && receive(fd,b,2) && receive(fd,a,word(b))) m=word(b);
        }
    }
    STOP(fd);return route_matches(e,idx)?m:0;
}
static int exchange(const Endpoint *e,int idx,const byte *q,int n,byte *a,int tcp){
    return exchange_age(e,idx,q,n,a,tcp,0);
}
#include "analytics.h"
typedef struct {char name[256],ip[64];int type,code,dest,ms,proto,backup,block,ede,cached,internal,provider,sign,v4hint;} Result;
#include "cache.h"
static u32 canaryId;
static u32 canarySeen;
static int trafficPaused;
static void canary_name(char out[64],u32 id){
    bytes(out,"brisa-",6);
    for(int j=0;j<8;j++)out[6+j]="0123456789abcdef"[(id>>(j*4))&15];
    bytes(out+14,".example.com",13);
}
static int check_canary(const byte *q,const Question *f,byte *a,Result *r){
    u32 id=__atomic_load_n(&canaryId,__ATOMIC_ACQUIRE);
    if(!id || f->type!=1)return 0;
    char host[64];canary_name(host,id);
    if(!same(host,f->name))return 0;
    int k=reply(q,f,a,0);
    byte rr[]={0xc0,12,0,1,0,1,0,0,0,0,0,4,192,0,2,42};
    a[7]=1;bytes(a+k,rr,16);r->internal=1;
    __atomic_store_n(&canarySeen,id,__ATOMIC_RELEASE);return k+16;
}
static int resolve(const Plan *p,const byte *q,int n,byte *a,int tcp,Result *res){
    Question f; zero(res,sizeof *res);
    if(!question(q,n,&f)) return 0;
    u64 start=now(); COPY(res->name,f.name);res->type=f.type;res->dest=same(f.name,"probe.brisa.invalid")?-1:route(p,f.name);
    int local=check_canary(q,&f,a,res);if(local)return local;
    if(res->dest<0){res->code=3;res->block=LOCAL_BLOCK;return reply(q,&f,a,3);}
    if(p->mode)res->dest=0;
    const Endpoint *e=&p->primary; Endpoint override;
    if(res->dest>0){
        const Preset *alt=presets+res->dest-1;
        if(!endpoint(&override,alt->url,alt->ips))return 0;
        e=&override;
    }
    res->proto=e->proto;
    if((p->mode && e->proto==PLAIN) || __atomic_load_n(&trafficPaused,__ATOMIC_ACQUIRE) ||
       (p->mode>=VPN_FULL && !resolver_route(e,p->mode))){
        res->code=-2;return reply(q,&f,a,2);
    }
    int eligible=p->cache && cacheable(q,n,&f);
    if(eligible){
        int got=cached_answer(q,n,a,res,start);
        if(got)return !tcp && got>f.limit?reply(q,&f,a,16):got;
    }
    byte request[MAXQ];bytes(request,q,n);
    // RFC 8484: use a zero transaction ID on HTTPS, then reconstruct the client's ID.
    if(e->proto==DOH)put(request,0);
#ifdef _WIN32
    else if(e->proto==PLAIN && BCryptGenRandom(0,request,2,2)!=0){
        res->code=-1;return reply(q,&f,a,2);
    }
#endif
    for(int j=0;j<2 && *e->ip[j];j++){
        if(__atomic_load_n(&trafficPaused,__ATOMIC_ACQUIRE))break;
        if(p->mode>=VPN_FULL && !route_matches(e,j))continue;
        res->backup=j;
        Freshness age={0,0x7fffffff};int m=exchange_age(e,j,request,n,a,0,&age);
        if(!answer(request,&f,a,m))continue;
        if((a[2]&2) && e->proto==PLAIN){
            m=exchange(e,j,request,n,a,1); if(!answer(request,&f,a,m))continue;
        }
        if((a[3]&15)==2 && !j && *e->ip[1] && (p->mode<VPN_FULL || route_matches(e,1)))continue;
        if(__atomic_load_n(&trafficPaused,__ATOMIC_ACQUIRE))break;
        if(e->proto==DOH)age_records(a,m,f.end,age);
        put(a,word(q));res->ms=(int)(now()-start);res->code=a[3]&15;
        firstip(a,m,f.end,res->ip);
        res->ede=ede_filter(a,m,f.end);
        res->provider=provider_id(e);
        res->block=classify_answer(a,m,&f,res->provider,res->ede,&res->sign);
        if(eligible)cache_response(q,n,&f,a,m,res,now());
        if(!tcp && m>f.limit)return reply(q,&f,a,16);
        return m;
    }
    res->code=-1;res->ms=(int)(now()-start);return reply(q,&f,a,2);
}
