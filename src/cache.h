// Positive cache scoped to one immutable proxy session. Exact question bytes
// include case, flags and EDNS. Avoid DNSSEC records, responses with other
// sections, EDNS options, truncation, errors, redirects and negative answers.
#define CACHE_SLOTS 512
typedef struct {
    u64 born;
    int seconds,n,m,count;u16 ttl[24];
    byte query[320],data[1500];Result result;
} CacheItem;
static CacheItem entries[CACHE_SLOTS];
#ifdef _WIN32
static H cachelock;
#define LOCK_CACHE() AcquireSRWLockExclusive(&cachelock)
#define UNLOCK_CACHE() ReleaseSRWLockExclusive(&cachelock)
#else
#include <pthread.h>
static pthread_mutex_t cachelock=PTHREAD_MUTEX_INITIALIZER;
#define LOCK_CACHE() pthread_mutex_lock(&cachelock)
#define UNLOCK_CACHE() pthread_mutex_unlock(&cachelock)
#endif
static void flush_cache(void){
    LOCK_CACHE();
    zero(entries,sizeof entries);
    UNLOCK_CACHE();
}
static CacheItem *slot_for(const byte *q,int n){
    u32 h=2166136261u;
    for(int i=2;i<n;i++)h=(h^q[i])*16777619u;
    return entries+(h%CACHE_SLOTS);
}
static u32 readttl(const byte *v){return ((u32)word(v)<<16)|word(v+2);}
static int cacheable(const byte *q,int n,const Question *f){
    return n<=320 && (f->type==1 || f->type==28) && !(q[3]&16) &&
        (n==f->end || (n==f->end+11 && !readttl(q+f->end+5) && !word(q+f->end+9)));
}
static int cached_answer(const byte *q,int n,byte *a,Result *r,u64 tick){
    CacheItem *c=slot_for(q,n);
    int m=0;LOCK_CACHE();
    if(c->n==n && tick>=c->born && tick-c->born<(u64)c->seconds*1000){
        int j=2;while(j<n && c->query[j]==q[j])j++;
        if(j==n){
            m=c->m;bytes(a,c->data,m);put(a,word(q));
            u32 age=(u32)((tick-c->born)/1000);
            for(int i=0;i<c->count;i++){
                byte *ttl=a+c->ttl[i];u32 left=readttl(ttl)-age;
                put(ttl,left>>16);put(ttl+2,left);
            }
            *r=c->result;r->cached=1;r->ms=0;
        }
    }
    UNLOCK_CACHE();return m;
}
static void cache_response(const byte *q,int n,const Question *f,const byte *a,int m,const Result *r,u64 tick){
    if(n>320 || m>1500 || m<f->end || r->block || r->code || (a[2]&2) ||
       word(a+8) || word(a+10)>1 || !*r->ip)return;
    int k=f->end,rrs=word(a+6);u16 offsets[24];u32 seconds=120;
    if(rrs<1 || rrs>24)return;
    for(int j=0;j<rrs;j++){
        int o=skipname(a,m,k);
        if(o<0 || o+10>m)return;
        int type=word(a+o),l=word(a+o+8);
        if(word(a+o+2)!=1 || (type!=1 && type!=28 && type!=5))return;
        u32 t=readttl(a+o+4);if(t<1 || t>0x7fffffff)return;
        if(t<seconds)seconds=t;
        offsets[j]=o+4;k=o+10+l;
        if(k>m)return;
    }
    if(word(a+10)){
        if(k+11!=m || a[k] || word(a+k+1)!=41 || word(a+k+9) || readttl(a+k+5))return;
    }else if(k!=m)return;
    CacheItem *c=slot_for(q,n);
    LOCK_CACHE();
    c->born=tick;c->n=n;c->m=m;c->seconds=seconds;c->count=rrs;c->result=*r;
    bytes(c->query,q,n);bytes(c->data,a,m);
    for(int i=0;i<rrs;i++){
        c->ttl[i]=offsets[i];
    }
    UNLOCK_CACHE();
}
