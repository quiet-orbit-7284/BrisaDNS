// Windows SSPI / Schannel client. Only the server name is used for certificate
// and SNI checks. The connected socket was opened using the bootstrap address.
typedef struct {u64 lo,hi;} SecHandle;
typedef struct {u32 size,type;void *data;} SecBuf;
typedef struct {u32 version,count;SecBuf *buf;} SecDesc;
typedef struct {u32 header,trailer,maximum,buffers,block;} Sizes;
typedef struct {
    u32 version,ncert; void *certs,*roots;u32 nmaps;void *maps;
    u32 nalgs;void *algs;u32 protocols,min,max,life,flags,format;
} SchannelCred;
_Static_assert(sizeof(SchannelCred)==80,"Schannel ABI");
extern int AcquireCredentialsHandleA(char*,char*,u32,void*,void*,void*,void*,SecHandle*,u64*),
    InitializeSecurityContextA(SecHandle*,SecHandle*,const char*,u32,u32,u32,SecDesc*,u32,SecHandle*,SecDesc*,u32*,u64*),
    DeleteSecurityContext(SecHandle*),FreeCredentialsHandle(SecHandle*),FreeContextBuffer(void*),
    QueryContextAttributesA(SecHandle*,u32,void*),EncryptMessage(SecHandle*,u32,SecDesc*,u32),
    DecryptMessage(SecHandle*,SecDesc*,u32,u32*);
enum { DATA_BUF=1,TOKEN_BUF=2,EXTRA_BUF=5,TRAILER_BUF=6,HEADER_BUF=7,
       CONTINUE_CTX=0x90312,INCOMPLETE=(int)0x80090318,EXPIRED_CTX=0x90317 };
typedef struct {
    Sock s;SecHandle cred,ctx;Sizes sizes;
    int hasCred,hasCtx,used;byte buf[65536];
} Tunnel;
static void release(Tunnel *t){
    if(t->hasCtx)DeleteSecurityContext(&t->ctx);
    if(t->hasCred)FreeCredentialsHandle(&t->cred);
}
static int fill(Tunnel *t){
    if(t->used==COUNT(t->buf))return 0;
    int k=recv(t->s,t->buf+t->used,COUNT(t->buf)-t->used,0);
    if(k<=0)return 0;
    t->used+=k;return 1;
}
static int keep(Tunnel *t,u32 extra){
    if(extra>(u32)t->used)return 0;
    if(extra) bytes(t->buf,t->buf+t->used-extra,extra);
    t->used=extra;return 1;
}
static int secure(Tunnel *t,const char *host){
    // SCHANNEL_CRED_VERSION, TLS 1.2 client. No client certificate, automatic
    // system trust/name validation, strong crypto. No validation bypass.
    SchannelCred conf={.version=4,.protocols=0x800,.flags=0x00400030};
    u64 expiry=0;u32 got=0;
    if(AcquireCredentialsHandleA(0,"Microsoft Unified Security Protocol Provider",2,0,
       &conf,0,0,&t->cred,&expiry))return 0;
    t->hasCred=1;
    u64 start=now();
    for(int round=0;round<128 && now()-start<4500;round++){
        if(t->hasCtx && !t->used && !fill(t)) return 0;
        SecBuf in[2]={{t->used,TOKEN_BUF,t->buf},{0}},out={0,TOKEN_BUF,0};
        SecDesc di={0,2,in},dout={0,1,&out};
        // ISC_REQ_SEQUENCE_DETECT | REPLAY_DETECT | CONFIDENTIALITY |
        // ALLOCATE_MEMORY | STREAM
        int rc=InitializeSecurityContextA(&t->cred,t->hasCtx?&t->ctx:0,host,
            0x811c,0,16,t->hasCtx?&di:0,0,&t->ctx,&dout,&got,&expiry);
        if(rc==0 || rc==CONTINUE_CTX)t->hasCtx=1;
        if(out.data){
            int ok=!out.size || sendall(t->s,out.data,out.size);
            FreeContextBuffer(out.data);
            if(!ok)return 0;
        }
        if(rc==INCOMPLETE){if(!fill(t))return 0;continue;}
        if(rc!=0 && rc!=CONTINUE_CTX)return 0;
        if(!keep(t,in[1].type==EXTRA_BUF?in[1].size:0))return 0;
        if(rc==0)return (got&16) && !QueryContextAttributesA(&t->ctx,4,&t->sizes);
    }
    return 0;
}
static int tls_write(Tunnel *t,byte *p,int n){
    byte b[32768]; Sizes z=t->sizes;
    if((u32)n>z.maximum || z.header>8192 || z.trailer>8192 || n>16384)return 0;
    bytes(b+z.header,p,n);
    SecBuf sb[4]={{z.header,HEADER_BUF,b},{n,DATA_BUF,b+z.header},
        {z.trailer,TRAILER_BUF,b+z.header+n},{0}};
    SecDesc d={0,4,sb};
    if(EncryptMessage(&t->ctx,0,&d,0))return 0;
    return sendall(t->s,b,sb[0].size+sb[1].size+sb[2].size);
}
static int tls_read(Tunnel *t,byte *dst,int cap){
    u64 start=now();
    for(int j=0;j<128 && now()-start<4500;j++){
        if(!t->used && !fill(t))return -1;
        SecBuf b[4]={{t->used,DATA_BUF,t->buf},{0},{0},{0}};
        SecDesc d={0,4,b};u32 qop=0;
        int rc=DecryptMessage(&t->ctx,&d,0,&qop);
        if(rc==INCOMPLETE){if(!fill(t))return -1;continue;}
        if(rc==EXPIRED_CTX)return 0;
        if(rc)return -1;
        int n=0;u32 extra=0;
        for(int i=0;i<4;i++){
            if(b[i].type==EXTRA_BUF) extra=b[i].size;
            if(b[i].type==DATA_BUF){
                if(b[i].size>(u32)(cap-n))return -1;
                bytes(dst+n,b[i].data,b[i].size);n+=b[i].size;
            }
        }
        if(!keep(t,extra))return -1;
        if(n)return n;
    }
    return -1;
}
