// Task Scheduler 2.0, per-user logon. No stored password, elevation or shell.
// COM vtables follow taskschd.h. VARIANT (x64) occupies 24 bytes.
typedef struct {void **v;} ScheduleObject;
typedef struct {u16 type,reserved[3];W *text;u64 unused;} ScheduleArg;
_Static_assert(sizeof(ScheduleArg)==24 && offsetof(ScheduleArg,text)==8,"VARIANT ABI");
typedef int (*TaskConnect)(ScheduleObject*,ScheduleArg,ScheduleArg,ScheduleArg,ScheduleArg);
typedef int (*TaskRoot)(ScheduleObject*,W*,ScheduleObject**);
typedef int (*TaskCreate)(ScheduleObject*,W*,W*,int,ScheduleArg,ScheduleArg,int,ScheduleArg,ScheduleObject**);
typedef int (*TaskDelete)(ScheduleObject*,W*,int);
typedef int (*TaskEnabled)(ScheduleObject*,short*);
typedef int (*TaskXML)(ScheduleObject*,W**);
enum {TASK_REMOVE,TASK_ADD,TASK_CHECK};
enum {TASK_UNKNOWN,TASK_VALID,TASK_ABSENT,TASK_OFF,TASK_CHANGED};
static void task_release(ScheduleObject *o){
    if(o)((U(*)(ScheduleObject*))o->v[2])(o);
}
static int append_piece(W *out,int cap,int *i,Str s){
    while(*s){
        if(*i>=cap-1)return 0;
        out[(*i)++]=*s++;
    }
    out[*i]=0;return 1;
}
static int task_xml(W *xml,int cap,Str sid,Str exe){
    int i=0;
    if(!exe[0] || exe[1]!=':' || exe[2]!='\\')return 0;
    #define APPEND(t) if(!append_piece(xml,cap,&i,t))return 0
    APPEND(L"<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">"
        L"<RegistrationInfo><Description>Brisa DNS - reconectar ao entrar no Windows</Description></RegistrationInfo>"
        L"<Triggers><LogonTrigger><Enabled>true</Enabled><UserId>");
    APPEND(sid);
    APPEND(L"</UserId></LogonTrigger></Triggers><Principals><Principal id=\"Brisa\"><UserId>");
    APPEND(sid);
    APPEND(L"</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel>"
        L"</Principal></Principals><Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>"
        L"<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"
        L"<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>"
        L"<ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>4</Priority></Settings>"
        L"<Actions Context=\"Brisa\"><Exec><Command>");
    for(;*exe;exe++){
        if(*exe<32 || *exe=='%' || *exe=='"' || *exe=='<' || *exe=='>')return 0;
        W ch[]={*exe,0};
        APPEND(*exe=='&'?L"&amp;":ch);
    }
    APPEND(L"</Command><Arguments>--login</Arguments></Exec></Actions></Task>");
    #undef APPEND
    return 1;
}
// Check the task Windows actually registered. The registry marker alone
// cannot tell us if a task was deleted, changed or disabled in Task Scheduler.
static int task_contains(Str xml,Str pattern){
    for(;*xml;xml++){
        Str p=pattern,q=xml;
        while(*p && *q && lower(*p)==lower(*q)){p++;q++;}
        if(!*p)return 1;
    }
    return 0;
}
static int task_matches(Str xml,Str path){
    W command[1700];int k=0;
    if(!append_piece(command,COUNT(command),&k,L"<Command>"))return 0;
    for(;*path;path++){
        W ch[]={*path,0};
        if(!append_piece(command,COUNT(command),&k,*path=='&'?L"&amp;":ch))return 0;
    }
    return append_piece(command,COUNT(command),&k,L"</Command>") &&
        task_contains(xml,command) && task_contains(xml,L"<Arguments>--login</Arguments>") &&
        task_contains(xml,L"<LogonTrigger") && !task_contains(xml,L"<Enabled>false</Enabled>");
}
static int registered_status(ScheduleObject *folder,W *name,Str path){
    ScheduleObject *t=0;
    int rc=((TaskRoot)folder->v[13])(folder,name,&t);
    if(rc<0 || !t){
        task_release(t);
        return (U)rc==0x80070002u || (U)rc==0x80070003u?TASK_ABSENT:TASK_UNKNOWN;
    }
    int status=TASK_UNKNOWN;short enabled=0;W *xml=0;
    if(((TaskEnabled)t->v[10])(t,&enabled)>=0){
        if(!enabled)status=TASK_OFF;
        else if(((TaskXML)t->v[20])(t,&xml)>=0 && xml)status=task_matches(xml,path)?TASK_VALID:TASK_CHANGED;
    }
    SysFreeString(xml);task_release(t);return status;
}
static int schedule_for_user(int operation,Str sid,Str path){
    int enable=operation==TASK_ADD;
    static const Guid cls={0x0f87369f,0xa4e5,0x4cfc,{0xbd,0x3e,0x73,0xe6,0x15,0x45,0x72,0xdd}};
    static const Guid iid={0x2faba4c7,0x4da9,0x4013,{0x96,0x97,0x20,0xcc,0x3f,0xd4,0x0f,0x85}};
    W xml[3072],taskname[240];int pos=0;
    if(!append_piece(taskname,COUNT(taskname),&pos,L"Brisa DNS - Login - ") ||
       !append_piece(taskname,COUNT(taskname),&pos,sid) ||
       (enable && !task_xml(xml,COUNT(xml),sid,path)))return 0;
    if(CoInitializeEx(0,2)<0)return 0;
    ScheduleObject *service=0,*folder=0,*task=0;
    W *name=SysAllocString(taskname),*root=SysAllocString(L"\\");
    W *doc=enable?SysAllocString(xml):0,*user=enable?SysAllocString(sid):0;
    ScheduleArg nil={0},account={.type=8,.text=user};int ok=0;
    if(name && root && (!enable || (doc && user)) &&
       CoCreateInstance(&cls,0,1,&iid,(void**)&service)>=0 && service &&
       ((TaskConnect)service->v[10])(service,nil,nil,nil,nil)>=0 &&
       ((TaskRoot)service->v[7])(service,root,&folder)>=0 && folder){
        if(operation==TASK_CHECK)ok=registered_status(folder,name,path);
        else if(enable){
            // TASK_CREATE only, never replace an existing task. TASK_LOGON_INTERACTIVE_TOKEN.
            ok=((TaskCreate)folder->v[16])(folder,name,doc,2,account,nil,3,nil,&task)==0;
        }else{
            U result=(U)((TaskDelete)folder->v[15])(folder,name,0);
            ok=!result || result==0x80070002u;
        }
    }
    task_release(task);task_release(folder);task_release(service);
    SysFreeString(doc);SysFreeString(name);SysFreeString(root);SysFreeString(user);
    CoUninitialize();return ok;
}
static int schedule_login(int operation){
    W path[256]={0};H token=0;U used=0;
    if(operation!=TASK_REMOVE){
        U n=GetModuleFileNameW(0,path,COUNT(path));if(!n || n>=COUNT(path))return 0;
    }
    if(!OpenProcessToken(GetCurrentProcess(),8,&token))return 0;
    struct {H sid;U attrs;byte data[160];} info={0};
    W *sid=0;
    int ok=GetTokenInformation(token,1,&info,sizeof info,&used) &&
        info.sid && ConvertSidToStringSidW(info.sid,&sid);
    CloseHandle(token);
    if(ok && sid){ok=schedule_for_user(operation,sid,path);LocalFree(sid);}
    else ok=0;
    return ok;
}
