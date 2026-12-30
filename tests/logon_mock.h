// Exercise the app's x64 COM calls with the actual Microsoft calling convention.
static int marker,scheduled,denyCreate=1,denyDelete,denyMarker,priorityChanges,adapterCalls,createdThreads;
static int comDepth;
static int taskOff,badCommand,oldPath,taskReads,denyRead,routeCalls,bindCalls;
static U timerInterval;
static S sid=u"S-1-5-21-123456-789-1004";
static S taskName=u"Brisa DNS - Login - S-1-5-21-123456-789-1004";
ABI H win_GetCurrentProcess(void){return (H)-1;}
ABI int win_SetPriorityClass(H h,U cls){
    assert(h==(H)-1 && cls==(priorityChanges?0x20:0x80) && priorityChanges<2);
    priorityChanges++;return 1;
}
ABI Q win_SetTimer(H h,Q id,U ms,H cb){
    assert(h && id==1 && (ms==50 || ms==200) && !cb);timerInterval=ms;return id;
}
ABI int win_OpenProcessToken(H h,U access,H *out){
    assert(h==(H)-1 && access==8);*out=(H)123;return 1;
}
ABI int win_GetTokenInformation(H token,int kind,H out,U cap,U *n){
    assert(token==(H)123 && kind==1 && cap>72);*(H*)out=(H)777;*n=64;return 1;
}
ABI int win_ConvertSidToStringSidW(H h,W **out){
    assert(h==(H)777);*out=(W*)sid;return 1;
}
ABI W *win_SysAllocString(S s){assert(s);return (W*)s;}
ABI void win_SysFreeString(W *s){(void)s;}
ABI int win_CoInitializeEx(H h,U flags){assert(!h && flags==((test==44 || test==45 || test==46 || boot_ui())?6u:2u));comDepth++;return 0;}
ABI void win_CoUninitialize(void){assert(comDepth==1);comDepth--;}
typedef struct {H *v;} MockCom;
typedef struct {uint16_t vt,res[3];S value;Q more;} MockArg;
static ABI U task_release(MockCom *o){assert(o);return 0;}
static ABI int connect_user(MockCom *o,MockArg a,MockArg b,MockArg c,MockArg d){
    assert(o && !a.vt && !b.vt && !c.vt && !d.vt);return 0;
}
static ABI int create_user_task(MockCom *o,S name,S xml,int flags,MockArg user,MockArg password,int mode,MockArg sd,MockCom **task){
    assert(o && eq(name,taskName) && flags==2 && user.vt==8 && eq(user.value,sid) && !password.vt && mode==3 && !sd.vt);
    assert(has(xml,u"<LogonTrigger>") && !has(xml,u"<Delay>") && has(xml,u"<RunLevel>LeastPrivilege</RunLevel>"));
    assert(has(xml,u"<LogonType>InteractiveToken</LogonType>") && has(xml,u"<Priority>4</Priority>") && has(xml,u"<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
    assert(has(xml,u"<Command>C:\\Test folder\\BrisaDNS.exe</Command><Arguments>--login</Arguments>"));
    assert(has(xml,sid) && !has(xml,u"http://dns.") && !has(xml,u"https://") && !scheduled && run);
    if(denyCreate)return -1;
    static H table[3]={[2]=task_release};static MockCom t={table};
    taskOff=badCommand=0;scheduled=1;*task=&t;return 0;
}
static ABI int remove_user_task(MockCom *o,S name,int flags){
    assert(o && eq(name,taskName) && !flags);
    if(denyDelete)return -1;
    if(!scheduled)return (int)0x80070002;
    scheduled=0;return 0;
}
static ABI int task_active(MockCom *o,int16_t *enabled){
    assert(o);*enabled=taskOff?0:-1;return 0;
}
static ABI int task_doc(MockCom *o,W **doc){
    assert(o);*doc=(W*)(badCommand?u"<LogonTrigger/><Command>C:\\Other.exe</Command><Arguments>--login</Arguments>":
        u"<Task><LogonTrigger></LogonTrigger><Command>c:\\Test folder\\BRISADNS.exe</Command><Arguments>--login</Arguments></Task>");
    return 0;
}
static ABI int get_user_task(MockCom *o,S name,MockCom **out){
    assert(o && eq(name,taskName));taskReads++;
    if(denyRead)return -1;
    if(!scheduled)return (int)0x80070002;
    static H table[21]={[2]=task_release,[10]=task_active,[20]=task_doc};
    static MockCom t={table};*out=&t;return 0;
}
static ABI int task_root(MockCom *o,S path,MockCom **out){
    assert(o && eq(path,u"\\"));
    static H table[17]={[2]=task_release,[13]=get_user_task,[15]=remove_user_task,[16]=create_user_task};
    static MockCom folder={table};*out=&folder;return 0;
}
ABI int win_CoCreateInstance(const Guid *cls,H p,U flags,const Guid *iid,H *out){
    assert((U)cls->a==0x0f87369f && !p && flags==1 && (U)iid->a==0x2faba4c7);
    static H table[11]={[2]=task_release,[7]=task_root,[10]=connect_user};
    static MockCom service={table};*out=&service;return 0;
}
