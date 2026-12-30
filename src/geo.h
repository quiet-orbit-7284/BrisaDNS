// Only a deliberate, confirmed click may start this task. The numeric address
// comes from the DNS wire decoder, never from free-form input.
static int public_ip(const char *ip){
    byte b[16];int af=parseip(ip,b);
    if(af==4){
        if(!b[0] || b[0]==10 || b[0]==127 || b[0]>=224)return 0;
        if(b[0]==100 && b[1]>=64 && b[1]<=127)return 0;
        if(b[0]==169 && b[1]==254)return 0;
        if(b[0]==172 && b[1]>=16 && b[1]<=31)return 0;
        if(b[0]==192 && (b[1]==168 || (b[1]==0 && (b[2]==0 || b[2]==2)) || (b[1]==88 && b[2]==99)))return 0;
        if(b[0]==198 && (b[1]==18 || b[1]==19 || (b[1]==51 && b[2]==100)))return 0;
        if(b[0]==203 && b[1]==0 && b[2]==113)return 0;
        return 1;
    }
    if(af!=6 || (b[0]&224)!=32)return 0;
    if(b[0]==32 && (b[1]==2 || (b[1]==1 && ((b[2]==13 && b[3]==184)||b[2]<2))))return 0;
    if(b[0]==63 && (b[1]&240)==240)return 0;
    return 1;
}
static const char *space_skip(const char *p){
    while(*p==' '||*p=='\r'||*p=='\n'||*p=='\t')p++;
    return p;
}
static int geo_json(const char *text,char out[3]){
    const char *p=space_skip(text);
    if(*p!='{')return 0;
    for(;*p;p++)if(begins(p,"\"country\"")){
        p=space_skip(p+9);if(*p!=':')return 0;
        p=space_skip(p+1);
        if(p[0]!='\"' || p[1]<'A'||p[1]>'Z'||p[2]<'A'||p[2]>'Z'||p[3]!='\"')return 0;
        out[0]=p[1];out[1]=p[2];out[2]=0;return 1;
    }
    return 0;
}
typedef struct {char ip[64],out[3];u64 epoch;int self;} GeoLookup;
static GeoLookup lookup;
static H geoThread;
static U lookup_worker(void *arg){
    GeoLookup *g=arg;
    if(!g->self && !public_ip(g->ip))return 1;
    W path[70]={L'/'};if(!g->self)wide(path+1,69,g->ip);
    H http=WinHttpOpen(L"BrisaDNS/0.10",1,0,0,0),conn=0,req=0;
    U ok=0,status=0,sz=4,policy=0;
    if(http && WinHttpSetTimeouts(http,3500,3500,3500,3500))conn=WinHttpConnect(http,L"api.country.is",443,0);
    if(conn)req=WinHttpOpenRequest(conn,L"GET",path,0,0,0,0x00800000);
    // Never follow redirects. Use Windows' normal TLS checks.
    if(req && WinHttpSetOption(req,88,&policy,4) && WinHttpSendRequest(req,0,0,0,0,0,0)
        && WinHttpReceiveResponse(req,0) && WinHttpQueryHeaders(req,0x20000013,0,&status,&sz,0) && status==200){
        char body[2048];U n=0,take=0;
        while(n<sizeof body-1 && WinHttpReadData(req,body+n,sizeof body-1-n,&take)){
            if(!take){body[n]=0;ok=geo_json(body,g->out);break;}
            n+=take;
        }
    }
    if(req)WinHttpCloseHandle(req);
    if(conn)WinHttpCloseHandle(conn);
    if(http)WinHttpCloseHandle(http);
    return !ok;
}
