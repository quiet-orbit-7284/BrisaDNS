// Brisa DNS. Wire format and policy shared by the Windows build and the tests.
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
typedef uint8_t byte;
typedef uint16_t u16;
typedef uint32_t u32;
typedef uint64_t u64;
#define COUNT(a) (int)(sizeof(a)/sizeof(*(a)))
#define MIN(a,b) ((a)<(b)?(a):(b))
#define MAXMSG 65535
#define MAXQ 4096
#define MAXRULE 1024
#define MAXTEXT 30000
static int len(const char *s){ int i=0; while(s[i]) ++i; return i; }
static int lower(int a){return a>='A' && a<='Z'?a+32:a;}
static int same(const char *a,const char *b){
    while(*a && lower(*a)==lower(*b)){a++;b++;}
    return lower(*a)==lower(*b);
}
static int begins(const char *s,const char *p){
    while(*p) if(lower(*s++)!=lower(*p++)) return 0;
    return 1;
}
static int slice(char *d,int cap,const char *s,int n){
    if(n<0 || n>=cap) return 0;
    for(int i=0;i<n;i++) d[i]=s[i];
    d[n]=0; return 1;
}
#define COPY(d,s) slice(d,COUNT(d),s,len(s))
static void bytes(void *dest,const void *src,int n){
    byte *d=dest; const byte *s=src; for(int j=0;j<n;j++) d[j]=s[j];
}
static void zero(void *dst,int n){byte *d=dst; while(n--) *d++=0;}
static int number(char *b,int n){
    int i=0; if(n>=10) i=number(b,n/10); b[i++]='0'+n%10; b[i]=0; return i;
}
static int word(const byte *b){return (b[0]<<8)+b[1];}
static void put(byte *b,int n){b[0]=(byte)(n>>8);b[1]=(byte)n;}
static int islabel(char c){
    c=lower(c); return (c>='a'&&c<='z') || (c>='0'&&c<='9') || c=='-' || c=='_';
}
static int domain(const char *s){
    int n=len(s),k=0;
    if(!n || n>253) return 0;
    for(int i=0;i<n;i++){
        if(s[i]=='.'){ if(!k) return 0; k=0; }
        else if(!islabel(s[i]) || ++k>63) return 0;
    }
    return k>0;
}
typedef struct {char name[256]; int end,type,limit;} Question;
// One IN question. Only an optional OPT pseudo-record may follow.
static int question(const byte *q,int n,Question *f){
    if(n<17 || n>MAXQ || (q[2]&0xfa) || (q[3]&0x4f) || word(q+4)!=1 ||
       word(q+6) || word(q+8) || word(q+10)>1) return 0;
    int i=12, w=0;
    while(i<n && q[i]){
        int k=q[i++];
        if(k>63 || i+k>=n || i+k>266) return 0;
        if(w) f->name[w++]='.';
        while(k--){
            char c=q[i++];
            if(!islabel(c)) return 0;
            f->name[w++]=lower(c);
        }
    }
    f->name[w]=0;
    if(i+5>n || word(q+i+3)!=1) return 0;
    f->type=word(q+i+1); f->end=i+=5;
    f->limit=512;
    if(word(q+10)){
        if(i+11>n || q[i] || word(q+i+1)!=41 || i+11+word(q+i+9)!=n) return 0;
        int sz=word(q+i+3); f->limit=sz<512?512:MIN(sz,4096);
    }else if(i!=n) return 0;
    return 1;
}
static int makequery(byte *q,const char *host,int type,int id){
    if(!domain(host)) return 0;
    zero(q,12); put(q,id); q[2]=1; q[5]=1;
    int w=12;
    for(const char *s=host; *s; ){
        int k=w++;
        while(*s && *s!='.') q[w++]=*s++;
        q[k]=w-k-1; if(*s) ++s;
    }
    q[w++]=0; put(q+w,type);put(q+w+2,1);return w+4;
}
static int reply(const byte *q,const Question *f,byte *a,int code){
    bytes(a,q,f->end); a[2]=0x80|(q[2]&1)|(code==16?2:0);
    a[3]=0x80|(q[3]&16)|(code&15); zero(a+6,6); return f->end;
}
static int skipname(const byte *p,int n,int i){
    int start=i;
    while(i<n && i-start<255){
        int k=p[i++];
        if(k==0) return i;
        if((k&192)==192) {
            if(i>=n) return -1;
            int dst=((k&63)<<8)+p[i];
            return dst>=12 && dst<start ? i+1 : -1;
        }
        if(k>63 || i+k>=n) return -1;
        i+=k;
    }
    return -1;
}
static int answer(const byte *q,const Question *f,const byte *a,int n){
    if(n<f->end || n>MAXMSG || word(q)!=word(a) || (a[2]&0xf8)!=128 || word(a+4)!=1) return 0;
    for(int i=12;i<f->end-4;i++) if(lower(q[i])!=lower(a[i])) return 0;
    if(word(a+f->end-4)!=f->type || word(a+f->end-2)!=1) return 0;
    if(a[2]&2) return 1;
    int off=f->end, count=word(a+6)+word(a+8)+word(a+10);
    for(int i=0;i<count;i++){
        off=skipname(a,n,off);
        if(off<0 || off+10>n) return 0;
        off+=10+word(a+off+8);
        if(off>n) return 0;
    }
    return off==n;
}
static void firstip(const byte *a,int n,int start,char out[64]){
    out[0]=0;
    for(int i=0;i<word(a+6);i++){
        int off=skipname(a,n,start);
        if(off<0 || off+10>n) return;
        int type=word(a+off), l=word(a+off+8); start=off+10+l;
        if(start>n) return;
        if(type==1 && l==4){
            int k=0;
            for(int x=0;x<4;x++){ if(x) out[k++]='.'; k+=number(out+k,a[off+10+x]); }
            return;
        }
        if(type==28 && l==16){
            int k=0;
            for(int x=0;x<16;x++){
                if(x && x%2==0) out[k++]=':';
                out[k++]="0123456789abcdef"[a[off+10+x]>>4];
                out[k++]="0123456789abcdef"[a[off+10+x]&15];
            }
            out[k]=0; return;
        }
    }
}
enum {DOH=1,DOT,PLAIN};
enum {COMPAT,EXCLUSIVE,VPN_FULL,VPN_SPLIT,GAME_PAIR,GAME_SINGLE};
// The last mode observes the Windows route without forcing a socket onto
// the physical NIC. Only an explicitly confirmed profile may select it.
static inline int game_filter(int mode){return mode==VPN_SPLIT || mode==GAME_SINGLE;}
static inline int two_links(int mode){return mode==VPN_SPLIT || mode==GAME_PAIR;}
static inline int has_filters(int mode){return mode==EXCLUSIVE || mode==VPN_FULL || game_filter(mode);}
typedef struct {int proto,port,systemRoute;u32 pin;u64 luid; char host[256],path[512],ip[2][64];} Endpoint;
typedef struct {char name[40],url[152],ips[96],key[16];} Preset;
// Keep numeric IDs stable for saved books, settings and login records.
enum {CD_OPEN_PRESET=4,CUSTOM_PRESET=12,CD_ADS_PRESET=13};
static const Preset presets[]={
 {"Cloudflare  /  DoH","https://cloudflare-dns.com/dns-query","1.1.1.1 1.0.0.1","cloudflare"},
 {"AdGuard  /  DoH","https://dns.adguard-dns.com/dns-query","94.140.14.14 94.140.15.15","adguard"},
 {"Quad9  /  DoH","https://dns.quad9.net/dns-query","9.9.9.9 149.112.112.112","quad9"},
 {"Google  /  DoH","https://dns.google/dns-query","8.8.8.8 8.8.4.4","google"},
 {"Control D p0  /  Sem filtros","https://freedns.controld.com/p0","76.76.2.11 76.76.10.11","controld"},
 {"Cloudflare  /  DoT","tls://one.one.one.one","1.1.1.1 1.0.0.1","cf-tls"},
 {"AdGuard  /  DoT","tls://dns.adguard-dns.com","94.140.14.14 94.140.15.15","adguard-tls"},
 {"Quad9  /  DoT","tls://dns.quad9.net","9.9.9.9 149.112.112.112","quad9-tls"},
 {"Google  /  DoT","tls://dns.google","8.8.8.8 8.8.4.4","google-tls"},
 {"NextDNS  /  DoH com ID do perfil","https://dns.nextdns.io/SEU-ID","45.90.28.0 45.90.30.0",""},
 {"Control D  /  ID do perfil","https://dns.controld.com/SEU-ID","76.76.2.22 76.76.10.22",""},
 {"DNS comum  /  sem TLS","udp://1.1.1.1","",""},
 {"Personalizado","","",""},
 {"Control D p2  /  Ads e rastreadores","https://freedns.controld.com/p2","76.76.2.11 76.76.10.11","controld-p2"}
};
static int parseip(const char *ip,byte raw[16]); // network backend
static int endpoint(Endpoint *r,const char *url,const char *ips){
    zero(r,sizeof(*r));
    if(begins(url,"https://")){r->proto=DOH;r->port=443;url+=8;}
    else if(begins(url,"tls://")){r->proto=DOT;r->port=853;url+=6;}
    else if(begins(url,"udp://")){r->proto=PLAIN;r->port=53;url+=6;}
    else return 0;
    const char *h=url; int v6=*url=='[';
    if(v6){h=++url;while(*url && *url!=']')url++; if(!*url) return 0;}
    else while(*url && *url!='/' && *url!=':')url++;
    if(!slice(r->host,256,h,url-h)) return 0;
    if(v6) url++;
    if(*url==':'){
        r->port=0; url++;
        while(*url>='0'&&*url<='9'){
            r->port=r->port*10+*url++-'0'; if(r->port>65535) return 0;
        }
        if(!r->port) return 0;
    }
    if(r->proto==DOH){
        if(*url!='/' || same(url,"/SEU-ID") || !COPY(r->path,url)) return 0;
        while(*url){ if(*url<=32 || *url>126 || *url=='#' || *url=='\\') return 0; url++; }
    }else if(*url) return 0;
    byte raw[16];
    if(r->proto==PLAIN) {
        if(*ips || !COPY(r->ip[0],r->host)) return 0;
    }else{
        if(v6 || !domain(r->host) || parseip(r->host,raw)) return 0;
        for(int k=0;k<2;k++){
            while(*ips==' ') ips++;
            const char *p=ips;
            while(*ips && *ips!=' ') ips++;
            if(!slice(r->ip[k],64,p,ips-p)) return 0;
        }
        while(*ips==' ')ips++;
        if(*ips) return 0;
    }
    if(!r->ip[0][0])return 0;
    for(int k=0;k<2 && r->ip[k][0];k++){
        int family=parseip(r->ip[k],raw); if(!family) return 0;
        if(r->port==53 && r->proto==PLAIN){
            int z=1;
            for(int i=0;i<15;i++) if(raw[i]) z=0;
            if((family==4 && (raw[0]==127 || raw[0]==0)) ||
               (family==6 && ((z && raw[15]<=1) || (raw[10]==255 && raw[11]==255 && raw[12]==127)))) return 0;
        }
    }
    return 1;
}
typedef struct {char suffix[254];int dest,sub;} Rule;
typedef struct {Endpoint primary; int count,mode,cache; Rule rules[MAXRULE];} Plan;
// First matching line wins. + returns to the selected resolver. - denies.
static int rules(Plan *p,const char *s){
    p->count=0;
    for(int line=1;*s;line++){
        char a[32],b[254]; int action=-99;
        while(*s==' '||*s=='\t'||*s=='\r')s++;
        if(*s && *s!='#' && *s!='\n'){
            const char *q=s;
            while(*s && *s!=' ' && *s!='\t' && *s!='\r' && *s!='\n')s++;
            if(!slice(a,32,q,s-q))return line;
            if(same(a,"-")) action=-1;
            if(same(a,"+")) action=0;
            for(int j=0;j<COUNT(presets);j++)
                if(*presets[j].key && same(a,presets[j].key)) action=j+1;
            while(*s==' '|| *s=='\t')s++;
            int sub=begins(s,"*."); if(sub)s+=2;
            q=s; while(*s && *s!=' ' && *s!='\t' && *s!='\r' && *s!='\n')s++;
            if(!slice(b,254,q,s-q) || !domain(b) || action==-99 || p->count>=MAXRULE) return line;
            Rule *r=p->rules+p->count++; r->dest=action;r->sub=sub;COPY(r->suffix,b);
            while(*s==' '||*s=='\t'||*s=='\r')s++;
            if(*s && *s!='#' && *s!='\n') return line;
        }
        while(*s && *s!='\n')s++;
        if(*s) s++;
    }
    return 0;
}
static int route(const Plan *p,const char *s){
    int n=len(s);
    for(int i=0;i<p->count;i++){
        const Rule *r=p->rules+i; int k=n-len(r->suffix);
        if(((k==0 && !r->sub) || (k>0 && s[k-1]=='.')) && same(s+k,r->suffix)) return r->dest;
    }
    return 0;
}
