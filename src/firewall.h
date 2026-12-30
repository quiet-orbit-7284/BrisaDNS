// WFP uses a dynamic sublayer. Only a soft, path-specific Edge exception
// may outrank our own known-DoH deny. Other sublayers can still deny it.
typedef struct {Str name,description;} WfpDisplay;
typedef struct {Guid key;WfpDisplay label;U flags,timeout,pid;void *sid;Str username;int kernel;} WfpSession;
typedef struct {Guid key;WfpDisplay label;U flags;Guid *provider;Blob data;u16 weight;} WfpLayer;
typedef struct {U type;union {U number;void *ptr;} value;} FValue;
typedef struct {Guid field;U op;FValue v;} FCondition;
typedef struct {
    Guid key;WfpDisplay label;U flags;Guid *provider;Blob data;Guid layer,sub;
    FValue weight;U count;FCondition *conditions;struct {U type;Guid key;} action;
    union {u64 context;Guid contextId;} ctx;Guid *reserved;u64 id;FValue effective;
} WfpFilter;
_Static_assert(sizeof(WfpSession)==72 && sizeof(WfpLayer)==72 && sizeof(FCondition)==40 &&
    sizeof(WfpFilter)==200 && offsetof(WfpFilter,action)==128,"WFP ABI");
static const Guid connectLayer[2]={
    {0xc38d57d1,0x05a7,0x4c33,{0x90,0x4f,0x7f,0xbc,0xee,0xe6,0x0e,0x82}},
    {0x4a72393b,0x319f,0x44bc,{0x84,0xc3,0xba,0x54,0xdc,0xb3,0xb6,0xb4}}
};
static const Guid ipProtocol={0x3971ef2b,0x623e,0x4f9a,{0x8c,0xb1,0x6e,0x79,0xb8,0x06,0xb9,0xa7}};
static const Guid remotePort={0xc35a604d,0xd22b,0x4e1a,{0x91,0xb4,0x68,0xf6,0x74,0xee,0x67,0x4b}};
static const Guid connectionFlags={0x632ce23b,0x5167,0x435c,{0x86,0xd7,0xe9,0x03,0x68,0x4a,0xa8,0x0c}};
static const Guid appId={0xd78e1e87,0x8644,0x4ea5,{0x94,0x37,0xd8,0x09,0xec,0xef,0xc9,0x71}};
static const Guid localInterface={0x4cd62a49,0x59c3,0x4969,{0xb7,0xf3,0xbd,0xa5,0xd3,0x28,0x90,0xa4}};
static const Guid remoteAddress={0xb235ae9a,0x1d64,0x49b8,{0xa4,0x4c,0x5f,0xf3,0xd9,0x09,0x50,0x45}};
static const Guid brisaLayer={0x0e5cf2a8,0x7a58,0x4925,{0x87,0x9b,0xf0,0x07,0x49,0x91,0x5a,0xc9}};
typedef struct {H engine;u64 ids[128];U n;} Shield;
static int add_block(Shield *s,int family,Str name,FCondition *parts,U n){
    WfpFilter f={.label={name,L"Brisa DNS | sessão temporária"},.layer=connectLayer[family],
        .sub=brisaLayer,.count=n,.conditions=parts,.action={.type=0x1001}};
    if(s->n>=COUNT(s->ids) || FwpmFilterAdd0(s->engine,&f,0,&s->ids[s->n]))return 0;
    s->n++;return 1;
}
static FCondition number_condition(Guid field,U op,U type,U value){
    return (FCondition){field,op,{type,{.number=value}}};
}
static FCondition pointer_condition(Guid field,U op,U type,void *value){
    return (FCondition){field,op,{type,{.ptr=value}}};
}
static int edgeEnabled,edgeFound;
static int edge_path(W out[320]){
    const int dirs[]={0x2a,0x26}; // CSIDL_PROGRAM_FILESX86 and PROGRAM_FILES
    const W tail[]=L"\\Microsoft\\Edge\\Application\\msedge.exe";
    for(int i=0;i<COUNT(dirs);i++){
        W base[260]={0};
        if(SHGetFolderPathW(0,dirs[i],0,0,base)!=0 || !base[0] || base[259])continue;
        int k=0;while(base[k]){out[k]=base[k];k++;}
        wcopy(out+k,320-k,tail);
        if(!(GetFileAttributesW(out)&0x410))return 1; // existing file, no reparse point
    }
    return 0;
}
static int doh_rule(Shield *s,int family,FCondition *d,Blob *edge,U mode,u64 luid){
    if(!add_block(s,family,L"Brisa DNS | DoH conhecido",d,3))return 0;
    if(!edge)return 1;
    int vpn=mode>=VPN_FULL;
    if(vpn && (family || !luid))return 0;
    FCondition match[5]={d[0],pointer_condition(appId,0,12,edge),d[2],
        number_condition(ipProtocol,0,1,6),pointer_condition(localInterface,0,4,&luid)};
    WfpFilter f={.label={L"Brisa DNS | Microsoft Edge",L"DNS próprio do Edge na porta 443"},
        .layer=connectLayer[family],.sub=brisaLayer,.weight={1,{.number=1}},
        .count=vpn?5:4,.conditions=match,.action={.type=0x1002}};
    for(int proto=0;proto<2;proto++){
        match[3].v.value.number=proto?17:6;
        if(s->n>=COUNT(s->ids) || FwpmFilterAdd0(s->engine,&f,0,&s->ids[s->n]))return 0;
        s->n++;
    }
    return 1;
}
static int install_blocks(Shield *s,U mode,u64 luid,Blob *app,Blob *edge){
    // FWP_MATCH_FLAGS_NONE_SET on FWP_CONDITION_FLAG_IS_LOOPBACK.
    FCondition external=number_condition(connectionFlags,8,3,1);
    for(int f=0;f<2;f++){
        for(int type=0;type<2;type++)for(int port=0;port<2;port++){
            FCondition c[4]={external,number_condition(ipProtocol,0,1,type?17:6),
                number_condition(remotePort,0,2,port?853:53),pointer_condition(appId,10,12,app)};
            // Only Brisa may originate non-loopback TCP 853 for the selected DoT server.
            if(!add_block(s,f,L"Brisa DNS | saída DNS",c,port && !type?4:3))return 0;
        }
        if(mode>=VPN_FULL){
            FCondition c[3]={external,pointer_condition(appId,0,12,app),pointer_condition(localInterface,10,4,&luid)};
            if(!luid || !add_block(s,f,mode==GAME_SINGLE?L"Brisa DNS | apenas na rede selecionada":L"Brisa DNS | apenas pelo túnel",c,3))return 0;
        }
    }
    // Also block direct HTTPS and QUIC to this limited set of public DNS
    // addresses for other executables. Does not attempt HTTPS inspection.
    static const U v4[]={
        0x01010101u, // 1.1.1.1
        0x01000001u, // 1.0.0.1
        0x01010102u, // 1.1.1.2
        0x01000002u, // 1.0.0.2
        0x01010103u, // 1.1.1.3
        0x01000003u, // 1.0.0.3
        0x5e8c0e0eu, // 94.140.14.14
        0x5e8c0f0fu, // 94.140.15.15
        0x5e8c0e0fu, // 94.140.14.15
        0x5e8c0f10u, // 94.140.15.16
        0x5e8c0e8cu, // 94.140.14.140
        0x5e8c0e8du, // 94.140.14.141
        0x09090909u, // 9.9.9.9
        0x95707070u, // 149.112.112.112
        0x08080808u, // 8.8.8.8
        0x08080404u, // 8.8.4.4
        0x4c4c020bu, // 76.76.2.11
        0x4c4c0a0bu, // 76.76.10.11
        0x4c4c0216u, // 76.76.2.22
        0x4c4c0a16u, // 76.76.10.22
        0x2d5a1c00u, // 45.90.28.0
        0x2d5a1e00u, // 45.90.30.0
    };
    static const byte v6[][16]={
        {38,6,71,0,71,0,0,0,0,0,0,0,0,0,17,17}, // 2606:4700:4700::1111
        {38,6,71,0,71,0,0,0,0,0,0,0,0,0,16,1}, // 2606:4700:4700::1001
        {32,1,72,96,72,96,0,0,0,0,0,0,0,0,136,136}, // 2001:4860:4860::8888
        {32,1,72,96,72,96,0,0,0,0,0,0,0,0,136,68}, // 2001:4860:4860::8844
        {38,32,0,254,0,0,0,0,0,0,0,0,0,0,0,254}, // 2620:fe::fe
        {38,32,0,254,0,0,0,0,0,0,0,0,0,0,0,9}, // 2620:fe::9
        {42,16,80,192,0,0,0,0,0,0,0,0,10,209,0,255}, // 2a10:50c0::ad1:ff
        {42,16,80,192,0,0,0,0,0,0,0,0,10,210,0,255}, // 2a10:50c0::ad2:ff
        {42,7,168,192,0,0,0,0,0,0,0,0,0,0,0,0}, // 2a07:a8c0::
        {42,7,168,193,0,0,0,0,0,0,0,0,0,0,0,0}, // 2a07:a8c1::
    };
    FCondition d[3]={number_condition(remotePort,0,2,443),pointer_condition(appId,10,12,app)};
    for(int i=0;i<COUNT(v4);i++){
        d[2]=number_condition(remoteAddress,0,3,v4[i]);
        if(!doh_rule(s,0,d,edge,mode,luid))return 0;
    }
    if(mode<VPN_FULL)for(int i=0;i<COUNT(v6);i++){
        d[2]=pointer_condition(remoteAddress,0,11,(void*)v6[i]);
        if(!doh_rule(s,1,d,edge,mode,luid))return 0;
    }
    if(mode>=VPN_FULL){
        // X-VPN does not guarantee IPv6 carriage. Keep local connections intact
        // but prevent public 2000::/3 destinations during this session.
        struct {byte address[16];byte bits;} global={{0x20},3};
        FCondition c[2]={external,pointer_condition(remoteAddress,0,0x101,&global)};
        if(!add_block(s,1,L"Brisa DNS | IPv6 público",c,2))return 0;
    }
    return 1;
}
static void shield_close(Shield *s){
    if(s->engine)FwpmEngineClose0(s->engine);
    zero(s,sizeof *s);
}
static int shield_start(Shield *s,U mode,u64 luid){
    if(!mode)return 1;
    if(mode>VPN_SPLIT && mode!=GAME_SINGLE)return 0;
    WfpSession session={.label={L"Brisa DNS",L"Proteção da sessão"},.flags=1,.timeout=4000};
    WfpLayer layer={.key=brisaLayer,.label={L"Brisa DNS",L"Bloqueios temporários"},.weight=0x7000};
    W path[1024];Blob *app=0;
    U n=GetModuleFileNameW(0,path,COUNT(path));
    if(!n || n>=COUNT(path) || FwpmGetAppIdFromFileName0(path,&app))return 0;
    Blob *edge=0;W browser[320];
    if(edgeEnabled && (!edge_path(browser) || FwpmGetAppIdFromFileName0(browser,&edge) || !edge || !edge->n || !edge->ptr)){
        if(edge)FwpmFreeMemory0((void**)&edge);
        FwpmFreeMemory0((void**)&app);return 0;
    }
    int ok=0;
    if(!FwpmEngineOpen0(0,10,0,&session,&s->engine) && !FwpmTransactionBegin0(s->engine,0)){
        ok=!FwpmSubLayerAdd0(s->engine,&layer,0) && install_blocks(s,mode,luid,app,edge)
           && !FwpmTransactionCommit0(s->engine);
        if(!ok)FwpmTransactionAbort0(s->engine);
    }
    FwpmFreeMemory0((void**)&app);
    if(edge)FwpmFreeMemory0((void**)&edge);
    if(!ok)shield_close(s);
    return ok;
}
static int shield_intact(Shield *s){
    for(U i=0;i<s->n;i++){
        void *item=0;
        if(FwpmFilterGetById0(s->engine,s->ids[i],&item) || !item)return 0;
        FwpmFreeMemory0(&item);
    }
    return 1;
}
