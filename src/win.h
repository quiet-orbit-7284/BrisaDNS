// Minimal Windows x64 ABI. SDK names are retained for direct reference.
#include <stddef.h>
#include <stdint.h>
typedef void *H;
typedef unsigned int U;
typedef unsigned long long Q;
typedef long long I;
typedef unsigned short W;
typedef const W *Str;
typedef U (*Task)(void *);
typedef I (*Proc)(H,U,Q,I);
typedef struct {int l,t,r,b;} Rect;
typedef struct {int x,y;} Point;
typedef struct {H win;U msg;Q wp;I lp;U time;Point pt;U priv;} Msg;
typedef struct {H dc;int erase;Rect area;int restore,update;char rsv[32];} Paint;
typedef struct {U style;Proc proc;int a,b;H inst,icon,cursor,back;Str menu,name;} Class;
typedef struct {U type,id,item,action,state;H win,dc;Rect r;Q data;} Draw;
typedef struct {U cb,flags;H win;Str verb,file,args,dir;int show;H inst,ids;Str cls;H key;U hotkey;H icon,proc;} Exec;
typedef struct {U cb;H win;U id,flags,msg;H icon;W tip[128];U state,mask;W info[256];U timeout;W title[64];U flags2;char guid[16];H balloon;} Tray;
typedef struct {U n;byte *ptr;} Blob;
typedef struct {u16 year,month,weekday,day,hour,min,sec,ms;} Time;
typedef struct {U d;u16 s,t;byte e[8];} Guid;
typedef struct {U ver;u64 flags;W *domain,*names,*list;U opt[4];W *profile;} Settings;
typedef struct Adapter {
    U size,idx;struct Adapter *next;char *name;void *unicast,*a,*m,*dns;W *suffix,*desc,*label;
    byte mac[8];U maclen,flags,mtu,type,status,idx6,zones[16];void *prefix;
    Q tx,rx;void *wins,*gateway;U metric,metric6;Q luid;
} Adapter;
_Static_assert(sizeof(W)==sizeof(L'X') && sizeof(void*)==8,"Windows x64");
_Static_assert(sizeof(Class)==72 && sizeof(Paint)==72 && sizeof(Msg)==48 && sizeof(Draw)==64,"USER32");
_Static_assert(sizeof(Tray)==976 && sizeof(Exec)==112,"SHELL32");
_Static_assert(offsetof(Adapter,luid)==224 && sizeof(Settings)==64,"IPHLPAPI");
// dll BCRYPT
extern int BCryptGenRandom(H,byte*,U,U);
// dll KERNEL32
extern H GetCurrentProcess(void);
extern int SetPriorityClass(H,U);
extern int GetComputerNameExW(int,W*,U*);
extern int WideCharToMultiByte(U,U,Str,int,char*,int,const char*,int*);
extern int MultiByteToWideChar(U,U,const char*,int,W*,int);
extern H FindResourceW(H,Str,Str),LoadResource(H,H),LockResource(H);
extern U SizeofResource(H,H);
extern H CreateFileW(Str,U,U,void*,U,U,H);
extern int ReadFile(H,void*,U,U*,void*),WriteFile(H,const void*,U,U*,void*),GetFileSizeEx(H,I*),FlushFileBuffers(H),
    CreateDirectoryW(Str,void*),MoveFileExW(Str,Str,U),DeleteFileW(Str),RemoveDirectoryW(Str);
extern U GetFileAttributesW(Str);
extern H GetModuleHandleW(Str),GetProcessHeap(void),HeapAlloc(H,U,Q),CreateThread(void*,Q,Task,void*,U,U*),
    OpenProcess(U,int,U),CreateEventW(void*,int,int,Str),OpenEventW(U,int,Str),CreateMutexW(void*,int,Str),
    LocalFree(H),GlobalFree(H);
extern int HeapFree(H,U,H),CloseHandle(H),SetEvent(H),GetExitCodeProcess(H,U*),SetDefaultDllDirectories(U);
extern U GetCurrentProcessId(void),GetModuleFileNameW(H,W*,U),GetLastError(void),WaitForSingleObject(H,U),
    WaitForMultipleObjects(U,const H*,int,U),GetTickCount(void);
extern W *GetCommandLineW(void);
extern u64 GetTickCount64(void);
extern void Sleep(U),GetLocalTime(Time*),ExitProcess(U) __attribute__((noreturn));
extern byte TryAcquireSRWLockExclusive(void*);
extern void AcquireSRWLockShared(void*),ReleaseSRWLockShared(void*);
extern void AcquireSRWLockExclusive(void*),ReleaseSRWLockExclusive(void*);
// dll ADVAPI32
extern int OpenProcessToken(H,U,H*),GetTokenInformation(H,int,void*,U,U*),ConvertSidToStringSidW(H,W**);
extern int RegCreateKeyExW(H,Str,U,W*,U,U,void*,H*,U*),RegGetValueW(H,Str,Str,U,U*,void*,U*),
    RegSetValueExW(H,Str,U,U,const void*,U),RegDeleteValueW(H,Str),RegCloseKey(H),RegFlushKey(H);
// dll CRYPT32
extern int CryptProtectData(Blob*,Str,Blob*,void*,void*,U,Blob*),CryptUnprotectData(Blob*,W**,Blob*,void*,void*,U,Blob*);
// dll FWPUCLNT
extern U FwpmFilterAdd0(H,const void*,void*,u64*),FwpmEngineOpen0(Str,U,void*,const void*,H*),
    FwpmTransactionBegin0(H,U),FwpmSubLayerAdd0(H,const void*,void*),FwpmTransactionCommit0(H),
    FwpmTransactionAbort0(H),FwpmEngineClose0(H),FwpmGetAppIdFromFileName0(Str,Blob**),FwpmFilterGetById0(H,u64,void**);
extern void FwpmFreeMemory0(void**);
// dll IPHLPAPI
extern U GetBestInterfaceEx(const void*,U*),ConvertInterfaceIndexToLuid(U,u64*);
extern U GetAdaptersAddresses(U,U,void*,Adapter*,U*),ConvertInterfaceLuidToGuid(const Q*,Guid*),SetInterfaceDnsSettings(Guid,const Settings*);
// dll DNSAPI
extern int DnsFlushResolverCache(void),DnsQuery_W(Str,u16,U,void*,void**,void*);
extern int DnsQueryEx(void*,void*,void*);
extern void DnsFree(void*,int);
// dll OLEAUT32
extern W *SysAllocString(Str);
extern void SysFreeString(W*);
// dll OLE32
extern int CoInitializeEx(H,U),CoCreateInstance(const Guid*,H,U,const Guid*,void**);
extern void CoUninitialize(void);
// dll SHELL32
extern int SHGetFolderPathW(H,int,H,U,W*);
extern int ShellExecuteExW(Exec*),Shell_NotifyIconW(U,Tray*);
extern W **CommandLineToArgvW(Str,int*);
typedef I (*SubProc)(H,U,Q,I,Q,Q);
typedef struct {U size,flags;H win;U time;} Tracking;
// dll COMCTL32
extern int SetWindowSubclass(H,SubProc,Q,Q),RemoveWindowSubclass(H,SubProc,Q);
extern I DefSubclassProc(H,U,Q,I);
extern int InitCommonControlsEx(const U*);
// dll WINHTTP
extern int WinHttpGetIEProxyConfigForCurrentUser(void*),WinHttpGetDefaultProxyConfiguration(void*);
extern H WinHttpOpen(Str,U,Str,Str,U),WinHttpConnect(H,Str,u16,U),WinHttpOpenRequest(H,Str,Str,Str,Str,Str*,U);
extern int WinHttpSetTimeouts(H,int,int,int,int),WinHttpSetOption(H,U,void*,U),WinHttpSendRequest(H,Str,U,void*,U,U,Q),
    WinHttpReceiveResponse(H,void*),WinHttpQueryHeaders(H,U,Str,void*,U*,U*),WinHttpReadData(H,void*,U,U*),WinHttpCloseHandle(H);
// dll COMDLG32
extern int GetOpenFileNameW(void*),GetSaveFileNameW(void*);
// dll DWMAPI
extern int DwmSetWindowAttribute(H,U,const void*,U);
// dll USER32
extern int TrackMouseEvent(Tracking*);
extern H GetFocus(void),SetCursor(H);
extern int IsWindowVisible(H),GetWindowRect(H,Rect*),GetMonitorInfoW(H,void*),SetWindowLongW(H,int,int),MoveWindow(H,int,int,int,int,int);
extern H MonitorFromWindow(H,U),FindWindowW(Str,Str);
extern int wsprintfW(W*,Str,...),ShowWindow(H,int),UpdateWindow(H),DestroyWindow(H),PostMessageW(H,U,Q,I),
    PeekMessageW(Msg*,H,U,U,U),GetMessageW(Msg*,H,U,U),TranslateMessage(Msg*),IsDialogMessageW(H,Msg*),
    EndPaint(H,Paint*),InvalidateRect(H,const Rect*,int),DrawTextW(H,Str,int,Rect*,U),FillRect(H,const Rect*,H),
    AdjustWindowRectEx(Rect*,U,int,U),GetSystemMetrics(int),GetWindowTextW(H,W*,int),SetWindowTextW(H,Str),
    EnableWindow(H,int),IsWindowEnabled(H),SetForegroundWindow(H),MessageBoxW(H,Str,Str,U),ReleaseDC(H,H),
    SetProcessDPIAware(void),DrawFocusRect(H,const Rect*),GetClientRect(H,Rect*),GetWindowTextLengthW(H),
    SetWindowPos(H,H,int,int,int,int,U),GetCursorPos(Point*),AppendMenuW(H,U,Q,Str),TrackPopupMenu(H,U,int,int,int,H,Rect*),DestroyMenu(H);
extern H CreateWindowExW(U,Str,Str,U,int,int,int,int,H,H,H,void*),LoadIconW(H,Str),LoadCursorW(H,Str),SetFocus(H),
    BeginPaint(H,Paint*),GetDC(H),CreatePopupMenu(void);
extern u16 RegisterClassW(const Class*);
extern I SendMessageW(H,U,Q,I),DispatchMessageW(Msg*),DefWindowProcW(H,U,Q,I);
extern Q SetTimer(H,Q,U,void*);
extern U RegisterWindowMessageW(Str);
extern void PostQuitMessage(int);
// dll GDI32
extern int StretchDIBits(H,int,int,int,int,int,int,int,int,const void*,const void*,U,U),
    SetViewportOrgEx(H,int,int,Point*),SetStretchBltMode(H,int),SetBrushOrgEx(H,int,int,Point*);
extern H CreateFontW(int,int,int,int,int,U,U,U,U,U,U,U,U,Str),CreateSolidBrush(U),SelectObject(H,H),GetStockObject(int),
    CreateCompatibleDC(H),CreateCompatibleBitmap(H,int,int),CreatePen(int,int,U);
extern U SetTextColor(H,U),SetBkColor(H,U);
extern int GetDeviceCaps(H,int),SetBkMode(H,int),RoundRect(H,int,int,int,int,int,int),Ellipse(H,int,int,int,int),
    DeleteObject(H),DeleteDC(H),BitBlt(H,int,int,int,int,H,int,int,U),MoveToEx(H,int,int,Point*),LineTo(H,int,int);
// end dll
// Common controls, x64 layouts. List data stays in application memory.
typedef struct {H from;Q id;int code;} Notice;
typedef struct {U mask;int item,sub;U state,maskstate;W *text;int cap,image;I data;int indent,group;U columns;U *idx;int *formats;int groupIndex;} LVItem;
typedef struct {Notice header;LVItem item;} DisplayInfo;
typedef struct {U mask;int fmt,width;W *text;int cap,sub,image,order,min,defaultWidth,ideal;} LVColumn;
_Static_assert(offsetof(DisplayInfo,item)==24 && offsetof(LVItem,text)==24 && sizeof(LVColumn)==56,"list view ABI");

#define HKCU ((H)(I)(int)0x80000001)
#define HKLM ((H)(I)(int)0x80000002)
#define APPKEY L"Software\\BrisaDNS"
#define WINID(n) ((Str)(Q)(n))
#define WAIT_FOREVER 0xffffffffu
#define LOGIN_TASK L"TarefaLogin1"
static int weq(Str a,Str b){while(*a && *a==*b){a++;b++;}return *a==*b;}
// GUIDs and the drive/folder spelling returned by Windows may differ in case.
static int same_path(Str a,Str b){
    while(*a && (*a==*b || (*a<128 && *b<128 && (*a|32)==(*b|32) &&
           (*a|32)>='a' && (*a|32)<='z'))){a++;b++;}
    return *a==*b;
}
static int to_ascii_text(char *dest,int cap,Str s){
    int j=0;
    while(*s){if(j>=cap-1 || *s>127)return 0;dest[j++]=(char)*s++;}
    dest[j]=0;return 1;
}
static void wide(W *dest,int cap,const char *s){
    int j=0;while(*s && j<cap-1)dest[j++]=(byte)*s++;
    dest[j]=0;
}
static void wcopy(W *dest,int cap,Str s){
    int j=0;while(*s && j<cap-1)dest[j++]=*s++;
    dest[j]=0;
}
static H thread(Task fn,void *v){return CreateThread(0,0,fn,v,0,0);}
static int putval(H root,Str key,const void *p,U size,int flush){
    H h=0;
    if(RegCreateKeyExW(root,APPKEY,0,0,0,0x2001f,0,&h,0))return 0;
    int ok=!(p?RegSetValueExW(h,key,0,3,p,size):RegDeleteValueW(h,key));
    if(flush && ok) ok=!RegFlushKey(h);
    RegCloseKey(h);return ok;
}
