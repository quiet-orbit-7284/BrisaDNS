// Session aggregates have a fixed size, independent of the opt-in history.
static const int capacities[]={200,1000,5000,10000,50000};
typedef struct {Result r;Time when;int owner;u64 serial,stamp;char geo[3];} Entry;
typedef struct {
    U count,blocked,failed,hits;
    int lastms,top,saved,record,capacity;
    U revision;
    u64 next,epoch;
    Entry *ring;
    Ranking rank[FILTERS];
    char pageIP[2][64];
} Stats;
static Stats stats;
static H statslock;
static int logindex(const Stats *s,int row){
    return (s->top-s->saved+s->capacity+row)%s->capacity;
}
static int page_slot(const Result *r){
    if(r->dest || (r->provider!=CONTROLD_DNS && r->provider!=NEXT_DNS) ||
        r->code || !r->ip[0] || r->block)return -1;
    return r->type==1?0:r->type==28?1:-1;
}
static void match_page(const Stats *s,Result *r){
    int i=page_slot(r);
    if(i>=0 && same(s->pageIP[i],r->ip)){
        r->block=LIKELY_BLOCK;r->sign=KNOWN_PAGE;
    }
}
static int game_page(const Result *r){
    int k=page_slot(r);if(k<0)return 0;
    AcquireSRWLockExclusive(&statslock);
    int marked=same(stats.pageIP[k],r->ip);
    ReleaseSRWLockExclusive(&statslock);
    return marked;
}
static void remember(Stats *s,const Result *r,Time when,int owner){
    s->count++;s->lastms=r->ms;if(r->cached)s->hits++;
    if(r->block){
        s->blocked++;rank_event(s->rank,r->dest,r->block,owner,1);
    }
    else if(r->code<0 || r->code==2)s->failed++;
    if(!s->record || !s->ring)return;
    Entry *e=s->ring+s->top;
    if(s->saved<s->capacity)s->saved++;
    e->r=*r;e->when=when;e->owner=owner;e->serial=++s->next;e->stamp=now();
    e->geo[0]=e->geo[1]=e->geo[2]=0;
    s->top=(s->top+1)%s->capacity;s->revision++;
}
static void reset_entries(Stats *s,int reset_counters){
    if(s->ring)zero(s->ring,sizeof(Entry)*s->capacity);
    s->saved=s->top=0;s->revision++;s->epoch++;
    if(reset_counters){
        zero(s->rank,sizeof s->rank);zero(s->pageIP,sizeof s->pageIP);
        s->count=s->blocked=s->failed=s->hits=0;s->lastms=0;
    }
}
static void migrate_entries(Stats *s,Entry *array,int capacity){
    int n=MIN(s->saved,capacity);
    for(int i=0;i<n;i++){
        array[i]=s->ring[logindex(s,s->saved-n+i)];
    }
    s->ring=array;s->capacity=capacity;s->saved=n;s->top=n%capacity;s->revision++;
}
static int resize_history(int idx){
    if(idx<0 || idx>=COUNT(capacities))return 0;
    int cap=capacities[idx];
    if(stats.capacity==cap)return 1;
    Entry *a=HeapAlloc(GetProcessHeap(),8,sizeof(Entry)*cap);
    if(!a)return 0;
    AcquireSRWLockExclusive(&statslock);
    Entry *old=stats.ring;
    migrate_entries(&stats,a,cap);
    ReleaseSRWLockExclusive(&statslock);
    if(old)HeapFree(GetProcessHeap(),0,old);
    return 1;
}
static void log_result(Result *r){
    if(r->internal || same(r->name,"probe.brisa.invalid"))return;
    Time when;GetLocalTime(&when);
    int owner=0;
    AcquireSRWLockExclusive(&statslock);
    match_page(&stats,r);
    if(stats.record || r->block)owner=owner_of(r->name);
    remember(&stats,r,when,owner);
    ReleaseSRWLockExclusive(&statslock);
}
static void clear_history(int recording){
    AcquireSRWLockExclusive(&statslock);
    reset_entries(&stats,0);stats.record=recording;
    ReleaseSRWLockExclusive(&statslock);
}
static void session_reset(void){
    AcquireSRWLockExclusive(&statslock);
    reset_entries(&stats,1);
    ReleaseSRWLockExclusive(&statslock);
}
