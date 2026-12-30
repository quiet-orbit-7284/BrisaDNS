#[cfg_attr(windows, link(name="BCRYPT", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_BCryptGenRandom")]
    fn BCryptGenRandom(p0: *mut u8, p1: *mut u8, p2: u32, p3: u32) -> i32;
}

#[cfg_attr(windows, link(name="KERNEL32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_GetCurrentProcess")]
    fn GetCurrentProcess() -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_SetPriorityClass")]
    fn SetPriorityClass(p0: *mut u8, p1: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetComputerNameExW")]
    fn GetComputerNameExW(p0: i32, p1: *mut u16, p2: *mut u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_WideCharToMultiByte")]
    fn WideCharToMultiByte(p0: u32, p1: u32, p2: *mut u16, p3: i32, p4: *mut i8, p5: i32, p6: *mut i8, p7: *mut i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_MultiByteToWideChar")]
    fn MultiByteToWideChar(p0: u32, p1: u32, p2: *mut i8, p3: i32, p4: *mut u16, p5: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_FindResourceW")]
    fn FindResourceW(p0: *mut u8, p1: *mut u16, p2: *mut u16) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_LoadResource")]
    fn LoadResource(p0: *mut u8, p1: *mut u8) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_LockResource")]
    fn LockResource(p0: *mut u8) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_SizeofResource")]
    fn SizeofResource(p0: *mut u8, p1: *mut u8) -> u32;
    #[cfg_attr(not(windows),link_name="win_CreateFileW")]
    fn CreateFileW(p0: *mut u16, p1: u32, p2: u32, p3: *mut u8, p4: u32, p5: u32, p6: *mut u8) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_ReadFile")]
    fn ReadFile(p0: *mut u8, p1: *mut u8, p2: u32, p3: *mut u32, p4: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_WriteFile")]
    fn WriteFile(p0: *mut u8, p1: *mut u8, p2: u32, p3: *mut u32, p4: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetFileSizeEx")]
    fn GetFileSizeEx(p0: *mut u8, p1: *mut i64) -> i32;
    #[cfg_attr(not(windows),link_name="win_FlushFileBuffers")]
    fn FlushFileBuffers(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_CreateDirectoryW")]
    fn CreateDirectoryW(p0: *mut u16, p1: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_MoveFileExW")]
    fn MoveFileExW(p0: *mut u16, p1: *mut u16, p2: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_DeleteFileW")]
    fn DeleteFileW(p0: *mut u16) -> i32;
    #[cfg_attr(not(windows),link_name="win_RemoveDirectoryW")]
    fn RemoveDirectoryW(p0: *mut u16) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetFileAttributesW")]
    fn GetFileAttributesW(p0: *mut u16) -> u32;
    #[cfg_attr(not(windows),link_name="win_GetModuleHandleW")]
    fn GetModuleHandleW(p0: *mut u16) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_GetProcessHeap")]
    fn GetProcessHeap() -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_HeapAlloc")]
    fn HeapAlloc(p0: *mut u8, p1: u32, p2: u64) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_CreateThread")]
    fn CreateThread(p0: *mut u8, p1: u64, p2: *mut u8, p3: *mut u8, p4: u32, p5: *mut u32) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_OpenProcess")]
    fn OpenProcess(p0: u32, p1: i32, p2: u32) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_CreateEventW")]
    fn CreateEventW(p0: *mut u8, p1: i32, p2: i32, p3: *mut u16) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_OpenEventW")]
    fn OpenEventW(p0: u32, p1: i32, p2: *mut u16) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_CreateMutexW")]
    fn CreateMutexW(p0: *mut u8, p1: i32, p2: *mut u16) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_LocalFree")]
    fn LocalFree(p0: *mut u8) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_GlobalFree")]
    fn GlobalFree(p0: *mut u8) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_HeapFree")]
    fn HeapFree(p0: *mut u8, p1: u32, p2: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_CloseHandle")]
    fn CloseHandle(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_SetEvent")]
    fn SetEvent(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetExitCodeProcess")]
    fn GetExitCodeProcess(p0: *mut u8, p1: *mut u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_SetDefaultDllDirectories")]
    fn SetDefaultDllDirectories(p0: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetCurrentProcessId")]
    fn GetCurrentProcessId() -> u32;
    #[cfg_attr(not(windows),link_name="win_GetModuleFileNameW")]
    fn GetModuleFileNameW(p0: *mut u8, p1: *mut u16, p2: u32) -> u32;
    #[cfg_attr(not(windows),link_name="win_GetLastError")]
    fn GetLastError() -> u32;
    #[cfg_attr(not(windows),link_name="win_WaitForSingleObject")]
    fn WaitForSingleObject(p0: *mut u8, p1: u32) -> u32;
    #[cfg_attr(not(windows),link_name="win_WaitForMultipleObjects")]
    fn WaitForMultipleObjects(p0: u32, p1: *mut *mut u8, p2: i32, p3: u32) -> u32;
    #[cfg_attr(not(windows),link_name="win_GetTickCount")]
    fn GetTickCount() -> u32;
    #[cfg_attr(not(windows),link_name="win_GetCommandLineW")]
    fn GetCommandLineW() -> *mut u16;
    #[cfg_attr(not(windows),link_name="win_GetTickCount64")]
    fn GetTickCount64() -> u64;
    #[cfg_attr(not(windows),link_name="win_Sleep")]
    fn Sleep(p0: u32);
    #[cfg_attr(not(windows),link_name="win_GetLocalTime")]
    fn GetLocalTime(p0: *mut Time);
    #[cfg_attr(not(windows),link_name="win_ExitProcess")]
    fn ExitProcess(p0: u32);
    #[cfg_attr(not(windows),link_name="win_TryAcquireSRWLockExclusive")]
    fn TryAcquireSRWLockExclusive(p0: *mut u8) -> u8;
    #[cfg_attr(not(windows),link_name="win_AcquireSRWLockShared")]
    fn AcquireSRWLockShared(p0: *mut u8);
    #[cfg_attr(not(windows),link_name="win_ReleaseSRWLockShared")]
    fn ReleaseSRWLockShared(p0: *mut u8);
    #[cfg_attr(not(windows),link_name="win_AcquireSRWLockExclusive")]
    fn AcquireSRWLockExclusive(p0: *mut u8);
    #[cfg_attr(not(windows),link_name="win_ReleaseSRWLockExclusive")]
    fn ReleaseSRWLockExclusive(p0: *mut u8);
}

#[cfg_attr(windows, link(name="ADVAPI32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_OpenProcessToken")]
    fn OpenProcessToken(p0: *mut u8, p1: u32, p2: *mut *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetTokenInformation")]
    fn GetTokenInformation(p0: *mut u8, p1: i32, p2: *mut u8, p3: u32, p4: *mut u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_ConvertSidToStringSidW")]
    fn ConvertSidToStringSidW(p0: *mut u8, p1: *mut *mut u16) -> i32;
    #[cfg_attr(not(windows),link_name="win_RegCreateKeyExW")]
    fn RegCreateKeyExW(p0: *mut u8, p1: *mut u16, p2: u32, p3: *mut u16, p4: u32, p5: u32, p6: *mut u8, p7: *mut *mut u8, p8: *mut u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_RegGetValueW")]
    fn RegGetValueW(p0: *mut u8, p1: *mut u16, p2: *mut u16, p3: u32, p4: *mut u32, p5: *mut u8, p6: *mut u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_RegSetValueExW")]
    fn RegSetValueExW(p0: *mut u8, p1: *mut u16, p2: u32, p3: u32, p4: *mut u8, p5: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_RegDeleteValueW")]
    fn RegDeleteValueW(p0: *mut u8, p1: *mut u16) -> i32;
    #[cfg_attr(not(windows),link_name="win_RegCloseKey")]
    fn RegCloseKey(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_RegFlushKey")]
    fn RegFlushKey(p0: *mut u8) -> i32;
}

#[cfg_attr(windows, link(name="CRYPT32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_CryptProtectData")]
    fn CryptProtectData(p0: *mut Blob, p1: *mut u16, p2: *mut Blob, p3: *mut u8, p4: *mut u8, p5: u32, p6: *mut Blob) -> i32;
    #[cfg_attr(not(windows),link_name="win_CryptUnprotectData")]
    fn CryptUnprotectData(p0: *mut Blob, p1: *mut *mut u16, p2: *mut Blob, p3: *mut u8, p4: *mut u8, p5: u32, p6: *mut Blob) -> i32;
}

#[cfg_attr(windows, link(name="FWPUCLNT", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_FwpmFilterAdd0")]
    fn FwpmFilterAdd0(p0: *mut u8, p1: *mut u8, p2: *mut u8, p3: *mut u64) -> u32;
    #[cfg_attr(not(windows),link_name="win_FwpmEngineOpen0")]
    fn FwpmEngineOpen0(p0: *mut u16, p1: u32, p2: *mut u8, p3: *mut u8, p4: *mut *mut u8) -> u32;
    #[cfg_attr(not(windows),link_name="win_FwpmTransactionBegin0")]
    fn FwpmTransactionBegin0(p0: *mut u8, p1: u32) -> u32;
    #[cfg_attr(not(windows),link_name="win_FwpmSubLayerAdd0")]
    fn FwpmSubLayerAdd0(p0: *mut u8, p1: *mut u8, p2: *mut u8) -> u32;
    #[cfg_attr(not(windows),link_name="win_FwpmTransactionCommit0")]
    fn FwpmTransactionCommit0(p0: *mut u8) -> u32;
    #[cfg_attr(not(windows),link_name="win_FwpmTransactionAbort0")]
    fn FwpmTransactionAbort0(p0: *mut u8) -> u32;
    #[cfg_attr(not(windows),link_name="win_FwpmEngineClose0")]
    fn FwpmEngineClose0(p0: *mut u8) -> u32;
    #[cfg_attr(not(windows),link_name="win_FwpmGetAppIdFromFileName0")]
    fn FwpmGetAppIdFromFileName0(p0: *mut u16, p1: *mut *mut Blob) -> u32;
    #[cfg_attr(not(windows),link_name="win_FwpmFilterGetById0")]
    fn FwpmFilterGetById0(p0: *mut u8, p1: u64, p2: *mut *mut u8) -> u32;
    #[cfg_attr(not(windows),link_name="win_FwpmFreeMemory0")]
    fn FwpmFreeMemory0(p0: *mut *mut u8);
}

#[cfg_attr(windows, link(name="IPHLPAPI", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_GetBestInterfaceEx")]
    fn GetBestInterfaceEx(p0: *mut u8, p1: *mut u32) -> u32;
    #[cfg_attr(not(windows),link_name="win_ConvertInterfaceIndexToLuid")]
    fn ConvertInterfaceIndexToLuid(p0: u32, p1: *mut u64) -> u32;
    #[cfg_attr(not(windows),link_name="win_GetAdaptersAddresses")]
    fn GetAdaptersAddresses(p0: u32, p1: u32, p2: *mut u8, p3: *mut Adapter, p4: *mut u32) -> u32;
    #[cfg_attr(not(windows),link_name="win_ConvertInterfaceLuidToGuid")]
    fn ConvertInterfaceLuidToGuid(p0: *mut u64, p1: *mut Guid) -> u32;
    #[cfg_attr(not(windows),link_name="win_SetInterfaceDnsSettings")]
    fn SetInterfaceDnsSettings(p0: Guid, p1: *mut Settings) -> u32;
}

#[cfg_attr(windows, link(name="DNSAPI", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_DnsFlushResolverCache")]
    fn DnsFlushResolverCache() -> i32;
    #[cfg_attr(not(windows),link_name="win_DnsQuery_W")]
    fn DnsQuery_W(p0: *mut u16, p1: u16, p2: u32, p3: *mut u8, p4: *mut *mut u8, p5: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_DnsQueryEx")]
    fn DnsQueryEx(p0: *mut u8, p1: *mut u8, p2: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_DnsFree")]
    fn DnsFree(p0: *mut u8, p1: i32);
}

#[cfg_attr(windows, link(name="OLEAUT32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_SysAllocString")]
    fn SysAllocString(p0: *mut u16) -> *mut u16;
    #[cfg_attr(not(windows),link_name="win_SysFreeString")]
    fn SysFreeString(p0: *mut u16);
}

#[cfg_attr(windows, link(name="OLE32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_CoInitializeEx")]
    fn CoInitializeEx(p0: *mut u8, p1: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_CoCreateInstance")]
    fn CoCreateInstance(p0: *mut Guid, p1: *mut u8, p2: u32, p3: *mut Guid, p4: *mut *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_CoUninitialize")]
    fn CoUninitialize();
}

#[cfg_attr(windows, link(name="SHELL32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_SHGetFolderPathW")]
    fn SHGetFolderPathW(p0: *mut u8, p1: i32, p2: *mut u8, p3: u32, p4: *mut u16) -> i32;
    #[cfg_attr(not(windows),link_name="win_ShellExecuteExW")]
    fn ShellExecuteExW(p0: *mut Exec) -> i32;
    #[cfg_attr(not(windows),link_name="win_Shell_NotifyIconW")]
    fn Shell_NotifyIconW(p0: u32, p1: *mut Tray) -> i32;
    #[cfg_attr(not(windows),link_name="win_CommandLineToArgvW")]
    fn CommandLineToArgvW(p0: *mut u16, p1: *mut i32) -> *mut *mut u16;
}

#[cfg_attr(windows, link(name="COMCTL32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_SetWindowSubclass")]
    fn SetWindowSubclass(p0: *mut u8, p1: *mut u8, p2: u64, p3: u64) -> i32;
    #[cfg_attr(not(windows),link_name="win_RemoveWindowSubclass")]
    fn RemoveWindowSubclass(p0: *mut u8, p1: *mut u8, p2: u64) -> i32;
    #[cfg_attr(not(windows),link_name="win_DefSubclassProc")]
    fn DefSubclassProc(p0: *mut u8, p1: u32, p2: u64, p3: i64) -> i64;
    #[cfg_attr(not(windows),link_name="win_InitCommonControlsEx")]
    fn InitCommonControlsEx(p0: *mut u32) -> i32;
}

#[cfg_attr(windows, link(name="WINHTTP", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_WinHttpGetIEProxyConfigForCurrentUser")]
    fn WinHttpGetIEProxyConfigForCurrentUser(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_WinHttpGetDefaultProxyConfiguration")]
    fn WinHttpGetDefaultProxyConfiguration(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_WinHttpOpen")]
    fn WinHttpOpen(p0: *mut u16, p1: u32, p2: *mut u16, p3: *mut u16, p4: u32) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_WinHttpConnect")]
    fn WinHttpConnect(p0: *mut u8, p1: *mut u16, p2: u16, p3: u32) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_WinHttpOpenRequest")]
    fn WinHttpOpenRequest(p0: *mut u8, p1: *mut u16, p2: *mut u16, p3: *mut u16, p4: *mut u16, p5: *mut *mut u16, p6: u32) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_WinHttpSetTimeouts")]
    fn WinHttpSetTimeouts(p0: *mut u8, p1: i32, p2: i32, p3: i32, p4: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_WinHttpSetOption")]
    fn WinHttpSetOption(p0: *mut u8, p1: u32, p2: *mut u8, p3: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_WinHttpSendRequest")]
    fn WinHttpSendRequest(p0: *mut u8, p1: *mut u16, p2: u32, p3: *mut u8, p4: u32, p5: u32, p6: u64) -> i32;
    #[cfg_attr(not(windows),link_name="win_WinHttpReceiveResponse")]
    fn WinHttpReceiveResponse(p0: *mut u8, p1: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_WinHttpQueryHeaders")]
    fn WinHttpQueryHeaders(p0: *mut u8, p1: u32, p2: *mut u16, p3: *mut u8, p4: *mut u32, p5: *mut u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_WinHttpReadData")]
    fn WinHttpReadData(p0: *mut u8, p1: *mut u8, p2: u32, p3: *mut u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_WinHttpCloseHandle")]
    fn WinHttpCloseHandle(p0: *mut u8) -> i32;
}

#[cfg_attr(windows, link(name="COMDLG32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_GetOpenFileNameW")]
    fn GetOpenFileNameW(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetSaveFileNameW")]
    fn GetSaveFileNameW(p0: *mut u8) -> i32;
}

#[cfg_attr(windows, link(name="DWMAPI", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_DwmSetWindowAttribute")]
    fn DwmSetWindowAttribute(p0: *mut u8, p1: u32, p2: *mut u8, p3: u32) -> i32;
}

#[cfg_attr(windows, link(name="USER32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_TrackMouseEvent")]
    fn TrackMouseEvent(p0: *mut Tracking) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetFocus")]
    fn GetFocus() -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_SetCursor")]
    fn SetCursor(p0: *mut u8) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_IsWindowVisible")]
    fn IsWindowVisible(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetWindowRect")]
    fn GetWindowRect(p0: *mut u8, p1: *mut Rect) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetMonitorInfoW")]
    fn GetMonitorInfoW(p0: *mut u8, p1: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_SetWindowLongW")]
    fn SetWindowLongW(p0: *mut u8, p1: i32, p2: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_MoveWindow")]
    fn MoveWindow(p0: *mut u8, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_MonitorFromWindow")]
    fn MonitorFromWindow(p0: *mut u8, p1: u32) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_FindWindowW")]
    fn FindWindowW(p0: *mut u16, p1: *mut u16) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_wsprintfW")]
    fn wsprintfW(p0: *mut u16, p1: *mut u16, ...) -> i32;
    #[cfg_attr(not(windows),link_name="win_ShowWindow")]
    fn ShowWindow(p0: *mut u8, p1: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_UpdateWindow")]
    fn UpdateWindow(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_DestroyWindow")]
    fn DestroyWindow(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_PostMessageW")]
    fn PostMessageW(p0: *mut u8, p1: u32, p2: u64, p3: i64) -> i32;
    #[cfg_attr(not(windows),link_name="win_PeekMessageW")]
    fn PeekMessageW(p0: *mut Msg, p1: *mut u8, p2: u32, p3: u32, p4: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetMessageW")]
    fn GetMessageW(p0: *mut Msg, p1: *mut u8, p2: u32, p3: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_TranslateMessage")]
    fn TranslateMessage(p0: *mut Msg) -> i32;
    #[cfg_attr(not(windows),link_name="win_IsDialogMessageW")]
    fn IsDialogMessageW(p0: *mut u8, p1: *mut Msg) -> i32;
    #[cfg_attr(not(windows),link_name="win_EndPaint")]
    fn EndPaint(p0: *mut u8, p1: *mut Paint) -> i32;
    #[cfg_attr(not(windows),link_name="win_InvalidateRect")]
    fn InvalidateRect(p0: *mut u8, p1: *mut Rect, p2: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_DrawTextW")]
    fn DrawTextW(p0: *mut u8, p1: *mut u16, p2: i32, p3: *mut Rect, p4: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_FillRect")]
    fn FillRect(p0: *mut u8, p1: *mut Rect, p2: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_AdjustWindowRectEx")]
    fn AdjustWindowRectEx(p0: *mut Rect, p1: u32, p2: i32, p3: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetSystemMetrics")]
    fn GetSystemMetrics(p0: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetWindowTextW")]
    fn GetWindowTextW(p0: *mut u8, p1: *mut u16, p2: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_SetWindowTextW")]
    fn SetWindowTextW(p0: *mut u8, p1: *mut u16) -> i32;
    #[cfg_attr(not(windows),link_name="win_EnableWindow")]
    fn EnableWindow(p0: *mut u8, p1: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_IsWindowEnabled")]
    fn IsWindowEnabled(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_SetForegroundWindow")]
    fn SetForegroundWindow(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_MessageBoxW")]
    fn MessageBoxW(p0: *mut u8, p1: *mut u16, p2: *mut u16, p3: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_ReleaseDC")]
    fn ReleaseDC(p0: *mut u8, p1: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_SetProcessDPIAware")]
    fn SetProcessDPIAware() -> i32;
    #[cfg_attr(not(windows),link_name="win_DrawFocusRect")]
    fn DrawFocusRect(p0: *mut u8, p1: *mut Rect) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetClientRect")]
    fn GetClientRect(p0: *mut u8, p1: *mut Rect) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetWindowTextLengthW")]
    fn GetWindowTextLengthW(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_SetWindowPos")]
    fn SetWindowPos(p0: *mut u8, p1: *mut u8, p2: i32, p3: i32, p4: i32, p5: i32, p6: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_GetCursorPos")]
    fn GetCursorPos(p0: *mut Point) -> i32;
    #[cfg_attr(not(windows),link_name="win_AppendMenuW")]
    fn AppendMenuW(p0: *mut u8, p1: u32, p2: u64, p3: *mut u16) -> i32;
    #[cfg_attr(not(windows),link_name="win_TrackPopupMenu")]
    fn TrackPopupMenu(p0: *mut u8, p1: u32, p2: i32, p3: i32, p4: i32, p5: *mut u8, p6: *mut Rect) -> i32;
    #[cfg_attr(not(windows),link_name="win_DestroyMenu")]
    fn DestroyMenu(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_CreateWindowExW")]
    fn CreateWindowExW(p0: u32, p1: *mut u16, p2: *mut u16, p3: u32, p4: i32, p5: i32, p6: i32, p7: i32, p8: *mut u8, p9: *mut u8, p10: *mut u8, p11: *mut u8) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_LoadIconW")]
    fn LoadIconW(p0: *mut u8, p1: *mut u16) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_LoadCursorW")]
    fn LoadCursorW(p0: *mut u8, p1: *mut u16) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_SetFocus")]
    fn SetFocus(p0: *mut u8) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_BeginPaint")]
    fn BeginPaint(p0: *mut u8, p1: *mut Paint) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_GetDC")]
    fn GetDC(p0: *mut u8) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_CreatePopupMenu")]
    fn CreatePopupMenu() -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_RegisterClassW")]
    fn RegisterClassW(p0: *mut Class) -> u16;
    #[cfg_attr(not(windows),link_name="win_SendMessageW")]
    fn SendMessageW(p0: *mut u8, p1: u32, p2: u64, p3: i64) -> i64;
    #[cfg_attr(not(windows),link_name="win_DispatchMessageW")]
    fn DispatchMessageW(p0: *mut Msg) -> i64;
    #[cfg_attr(not(windows),link_name="win_DefWindowProcW")]
    fn DefWindowProcW(p0: *mut u8, p1: u32, p2: u64, p3: i64) -> i64;
    #[cfg_attr(not(windows),link_name="win_SetTimer")]
    fn SetTimer(p0: *mut u8, p1: u64, p2: u32, p3: *mut u8) -> u64;
    #[cfg_attr(not(windows),link_name="win_RegisterWindowMessageW")]
    fn RegisterWindowMessageW(p0: *mut u16) -> u32;
    #[cfg_attr(not(windows),link_name="win_PostQuitMessage")]
    fn PostQuitMessage(p0: i32);
}

#[cfg_attr(windows, link(name="GDI32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_StretchDIBits")]
    fn StretchDIBits(p0: *mut u8, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: *mut u8, p10: *mut u8, p11: u32, p12: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_SetViewportOrgEx")]
    fn SetViewportOrgEx(p0: *mut u8, p1: i32, p2: i32, p3: *mut Point) -> i32;
    #[cfg_attr(not(windows),link_name="win_SetStretchBltMode")]
    fn SetStretchBltMode(p0: *mut u8, p1: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_SetBrushOrgEx")]
    fn SetBrushOrgEx(p0: *mut u8, p1: i32, p2: i32, p3: *mut Point) -> i32;
    #[cfg_attr(not(windows),link_name="win_CreateFontW")]
    fn CreateFontW(p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: u32, p6: u32, p7: u32, p8: u32, p9: u32, p10: u32, p11: u32, p12: u32, p13: *mut u16) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_CreateSolidBrush")]
    fn CreateSolidBrush(p0: u32) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_SelectObject")]
    fn SelectObject(p0: *mut u8, p1: *mut u8) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_GetStockObject")]
    fn GetStockObject(p0: i32) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_CreateCompatibleDC")]
    fn CreateCompatibleDC(p0: *mut u8) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_CreateCompatibleBitmap")]
    fn CreateCompatibleBitmap(p0: *mut u8, p1: i32, p2: i32) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_CreatePen")]
    fn CreatePen(p0: i32, p1: i32, p2: u32) -> *mut u8;
    #[cfg_attr(not(windows),link_name="win_SetTextColor")]
    fn SetTextColor(p0: *mut u8, p1: u32) -> u32;
    #[cfg_attr(not(windows),link_name="win_SetBkColor")]
    fn SetBkColor(p0: *mut u8, p1: u32) -> u32;
    #[cfg_attr(not(windows),link_name="win_GetDeviceCaps")]
    fn GetDeviceCaps(p0: *mut u8, p1: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_SetBkMode")]
    fn SetBkMode(p0: *mut u8, p1: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_RoundRect")]
    fn RoundRect(p0: *mut u8, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_Ellipse")]
    fn Ellipse(p0: *mut u8, p1: i32, p2: i32, p3: i32, p4: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_DeleteObject")]
    fn DeleteObject(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_DeleteDC")]
    fn DeleteDC(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_BitBlt")]
    fn BitBlt(p0: *mut u8, p1: i32, p2: i32, p3: i32, p4: i32, p5: *mut u8, p6: i32, p7: i32, p8: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_MoveToEx")]
    fn MoveToEx(p0: *mut u8, p1: i32, p2: i32, p3: *mut Point) -> i32;
    #[cfg_attr(not(windows),link_name="win_LineTo")]
    fn LineTo(p0: *mut u8, p1: i32, p2: i32) -> i32;
}

#[cfg_attr(windows, link(name="WS2_32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_inet_pton")]
    fn inet_pton(p0: i32, p1: *mut i8, p2: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_socket")]
    fn socket(p0: i32, p1: i32, p2: i32) -> u64;
    #[cfg_attr(not(windows),link_name="win_accept")]
    fn accept(p0: u64, p1: *mut u8, p2: *mut i32) -> u64;
    #[cfg_attr(not(windows),link_name="win_setsockopt")]
    fn setsockopt(p0: u64, p1: i32, p2: i32, p3: *mut u8, p4: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_closesocket")]
    fn closesocket(p0: u64) -> i32;
    #[cfg_attr(not(windows),link_name="win_bind")]
    fn bind(p0: u64, p1: *mut u8, p2: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_listen")]
    fn listen(p0: u64, p1: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_connect")]
    fn connect(p0: u64, p1: *mut u8, p2: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_send")]
    fn send(p0: u64, p1: *mut u8, p2: i32, p3: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_recv")]
    fn recv(p0: u64, p1: *mut u8, p2: i32, p3: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_recvfrom")]
    fn recvfrom(p0: u64, p1: *mut u8, p2: i32, p3: i32, p4: *mut u8, p5: *mut i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_sendto")]
    fn sendto(p0: u64, p1: *mut u8, p2: i32, p3: i32, p4: *mut u8, p5: i32) -> i32;
    #[cfg_attr(not(windows),link_name="win_ioctlsocket")]
    fn ioctlsocket(p0: u64, p1: i32, p2: *mut u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_WSAGetLastError")]
    fn WSAGetLastError() -> i32;
    #[cfg_attr(not(windows),link_name="win_WSAStartup")]
    fn WSAStartup(p0: u16, p1: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_select")]
    fn select(p0: i32, p1: *mut Set, p2: *mut Set, p3: *mut Set, p4: *mut i32) -> i32;
}

#[cfg_attr(windows, link(name="SECUR32", kind="raw-dylib"))]
extern "C" {
    #[cfg_attr(not(windows),link_name="win_AcquireCredentialsHandleA")]
    fn AcquireCredentialsHandleA(p0: *mut i8, p1: *mut i8, p2: u32, p3: *mut u8, p4: *mut u8, p5: *mut u8, p6: *mut u8, p7: *mut SecHandle, p8: *mut u64) -> i32;
    #[cfg_attr(not(windows),link_name="win_InitializeSecurityContextA")]
    fn InitializeSecurityContextA(p0: *mut SecHandle, p1: *mut SecHandle, p2: *mut i8, p3: u32, p4: u32, p5: u32, p6: *mut SecDesc, p7: u32, p8: *mut SecHandle, p9: *mut SecDesc, p10: *mut u32, p11: *mut u64) -> i32;
    #[cfg_attr(not(windows),link_name="win_DeleteSecurityContext")]
    fn DeleteSecurityContext(p0: *mut SecHandle) -> i32;
    #[cfg_attr(not(windows),link_name="win_FreeCredentialsHandle")]
    fn FreeCredentialsHandle(p0: *mut SecHandle) -> i32;
    #[cfg_attr(not(windows),link_name="win_FreeContextBuffer")]
    fn FreeContextBuffer(p0: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_QueryContextAttributesA")]
    fn QueryContextAttributesA(p0: *mut SecHandle, p1: u32, p2: *mut u8) -> i32;
    #[cfg_attr(not(windows),link_name="win_EncryptMessage")]
    fn EncryptMessage(p0: *mut SecHandle, p1: u32, p2: *mut SecDesc, p3: u32) -> i32;
    #[cfg_attr(not(windows),link_name="win_DecryptMessage")]
    fn DecryptMessage(p0: *mut SecHandle, p1: *mut SecDesc, p2: u32, p3: *mut u32) -> i32;
}
