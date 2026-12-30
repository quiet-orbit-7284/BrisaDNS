// The saved provider list is separate from the currently applied settings,
// adapter IDs, rules, and the last connection used for automatic startup.
#define SERVICE_LIMIT 24
#define QUICK_COUNT 4
#define MENU_BASE 610
#define BOOK_VALUE L"ServicosDNS1"
typedef struct {U preset;W name[33],url[770],ips[150];} Service;
typedef struct {U version,count;Service rows[SERVICE_LIMIT];} ServiceList;
static ServiceList book;
static int bookLocked,editing=-1,quickOffset,activeService=-1;
static struct {
    H thread;int active,ok,ms;u64 deadline;
    Plan candidate;Service item;
} changeDNS;
static int valid_label(Str s){
    int n=0;
    while(n<33 && s[n]){
        W c=s[n++];
        if(c<32 || c==127 || c=='&' || c==0x202e || (c>=0x2066 && c<=0x2069))return 0;
    }
    return n>0 && n<33 && s[0]!=' ' && s[n-1]!=' ';
}
static int same_label(Str a,Str b){
    while(*a && lower(*a)==lower(*b)){a++;b++;}
    return !*a && !*b;
}
static int service_endpoint(const Service *s,Endpoint *e){
    char url[770],ips[150];
    return s->preset<(U)COUNT(presets) && !s->url[769] && !s->ips[149] &&
        to_ascii_text(url,770,s->url) && to_ascii_text(ips,150,s->ips) &&
        endpoint(e,url,ips) && (e->proto!=PLAIN || e->port!=5354);
}
static int service_index(const ServiceList *b,Str url,Str ips){
    for(U i=0;i<b->count;i++)if(weq(b->rows[i].url,url) && weq(b->rows[i].ips,ips))return (int)i;
    return -1;
}
static int valid_book(const ServiceList *b){
    if(b->version!=1 || b->count>SERVICE_LIMIT)return 0;
    for(U j=0;j<b->count;j++){
        const Service *s=b->rows+j;Endpoint e;
        if(!valid_label(s->name) || !service_endpoint(s,&e))return 0;
        for(U i=0;i<j;i++){
            const Service *other=b->rows+i;
            if(same_label(s->name,other->name) ||
               (weq(s->url,other->url) && weq(s->ips,other->ips)))return 0;
        }
    }
    return 1;
}
// Move a new or edited entry to the first quick slot. Operate on a copy
// so failed writes and duplicate checks never affect the current list.
static int place_service(ServiceList *b,int index,const Service *s){
    if(index< -1 || index>=(int)b->count || b->count>SERVICE_LIMIT)return 0;
    if(index<0){
        if(b->count==SERVICE_LIMIT)return 0;
        index=b->count++;
    }
    for(int i=index;i>0;i--)b->rows[i]=b->rows[i-1];
    b->rows[0]=*s;return valid_book(b);
}
static int remove_service(ServiceList *b,int index){
    if(index<0 || index>=(int)b->count || b->count>SERVICE_LIMIT)return 0;
    for(int i=index;i+1<(int)b->count;i++)b->rows[i]=b->rows[i+1];
    zero(b->rows+--b->count,sizeof(Service));return 1;
}
static int store_book(ServiceList *b){
    if(bookLocked || !valid_book(b))return 0;
    Blob plain={sizeof *b,(byte*)b},cipher={0};
    if(!CryptProtectData(&plain,L"Brisa DNS",0,0,0,1,&cipher))return 0;
    int ok=putval(HKCU,BOOK_VALUE,cipher.ptr,cipher.n,0);
    LocalFree(cipher.ptr);
    if(ok)book=*b;
    return ok;
}
static void init_book(int hasPrefs){
    byte temp[65536];U n=sizeof temp;
    int result=RegGetValueW(HKCU,APPKEY,BOOK_VALUE,8,0,temp,&n);
    if(!result){
        Blob cipher={n,temp},plain={0};
        if(CryptUnprotectData(&cipher,0,0,0,0,1,&plain)){
            int ok=plain.n==sizeof book && valid_book((ServiceList*)plain.ptr);
            if(ok)bytes(&book,plain.ptr,sizeof book);
            LocalFree(plain.ptr);
            if(ok)return;
        }
    }
    bookLocked=result!=2 && result!=3;
    zero(&book,sizeof book);book.version=1;
    Str names[]={L"Cloudflare",L"AdGuard",L"Quad9",L"Google",L"Control D"};
    for(int i=0;i<COUNT(names);i++){
        Service *s=&book.rows[book.count++];s->preset=i;
        wcopy(s->name,33,names[i]);wide(s->url,770,presets[i].url);wide(s->ips,150,presets[i].ips);
    }
    if(hasPrefs && !bookLocked && service_index(&book,prefs.url,prefs.ips)<0){
        ServiceList first=book;Service s={.preset=prefs.idx};
        wcopy(s.name,33,L"Meu DNS");wcopy(s.url,770,prefs.url);wcopy(s.ips,150,prefs.ips);
        if(place_service(&first,-1,&s) && !store_book(&first))
            say(L"Seu DNS está preservado em Servidores. Salve uma cópia em Meus DNS.",1);
    }
}
static int can_change(void){
    return !leaving && !loginPending && !changeDNS.active && !diagThread && !geoThread &&
        (state==IDLE || (state==ONLINE && !is_paused() && !firstPath));
}
static void sync_active(void){
    W url[770],ips[150];
    if(!read_address(URL,url)){activeService=-1;return;}
    GetWindowTextW(ctrl[IPS],ips,150);
    activeService=service_index(&book,url,ips);
}
static void quick_labels(void){
    if(quickOffset>=(int)book.count)quickOffset=0;
    for(int k=0;k<QUICK_COUNT;k++){
        int i=quickOffset+k;
        SetWindowTextW(ctrl[QUICK1+k],i<(int)book.count?book.rows[i].name:L"");
    }
}
