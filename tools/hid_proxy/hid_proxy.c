// Logging proxy for hid.dll (32-bit). It goes next to AttackShark.exe in the COPY of the app.
// - It forwards every hid.dll export to the real one in the system folder.
// - It logs HidD_SetFeature / GetFeature / GetInputReport / SetOutputReport.
// - In the app modules' IATs it hooks CreateFile/WriteFile/ReadFile/DeviceIoControl/GetOverlappedResult
//   and logs only the traffic on HID device handles.
// Log: capture_log.txt in the same folder as this DLL.
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <tlhelp32.h>

#define NAMES(X) \
 X(0,HidD_FlushQueue) X(1,HidD_FreePreparsedData) X(2,HidD_GetAttributes) X(3,HidD_GetConfiguration) \
 X(4,HidD_GetFeature) X(5,HidD_GetHidGuid) X(6,HidD_GetIndexedString) X(7,HidD_GetInputReport) \
 X(8,HidD_GetManufacturerString) X(9,HidD_GetMsGenreDescriptor) X(10,HidD_GetNumInputBuffers) \
 X(11,HidD_GetPhysicalDescriptor) X(12,HidD_GetPreparsedData) X(13,HidD_GetProductString) \
 X(14,HidD_GetSerialNumberString) X(15,HidD_Hello) X(16,HidD_SetConfiguration) X(17,HidD_SetFeature) \
 X(18,HidD_SetNumInputBuffers) X(19,HidD_SetOutputReport) X(20,HidP_GetButtonArray) X(21,HidP_GetButtonCaps) \
 X(22,HidP_GetCaps) X(23,HidP_GetData) X(24,HidP_GetExtendedAttributes) X(25,HidP_GetLinkCollectionNodes) \
 X(26,HidP_GetScaledUsageValue) X(27,HidP_GetSpecificButtonCaps) X(28,HidP_GetSpecificValueCaps) \
 X(29,HidP_GetUsageValue) X(30,HidP_GetUsageValueArray) X(31,HidP_GetUsages) X(32,HidP_GetUsagesEx) \
 X(33,HidP_GetValueCaps) X(34,HidP_GetVersionInternal) X(35,HidP_InitializeReportForID) \
 X(36,HidP_MaxDataListLength) X(37,HidP_MaxUsageListLength) X(38,HidP_SetButtonArray) X(39,HidP_SetData) \
 X(40,HidP_SetScaledUsageValue) X(41,HidP_SetUsageValue) X(42,HidP_SetUsageValueArray) X(43,HidP_SetUsages) \
 X(44,HidP_TranslateUsagesToI8042ScanCodes) X(45,HidP_UnsetUsages) X(46,HidP_UsageListDifference)
#define NREAL 47

#define STR(i,n) #n,
static const char *g_names[NREAL] = { NAMES(STR) };
void *g_real[NREAL];

// Pass-through thunks: _t_<name>: jmp [g_real + i*4]
#define THUNK(i,n) __asm__(".text\n.globl _t_" #n "\n_t_" #n ":\n\tjmp *_g_real+" #i "*4\n");
NAMES(THUNK)

// ---------------------------------------------------------------- logging
static HANDLE g_log = INVALID_HANDLE_VALUE;
static CRITICAL_SECTION g_cs;
static WCHAR g_dir[MAX_PATH];
static HMODULE g_self;

static void lograw(const char *s, int n) {
    DWORD w; if (g_log != INVALID_HANDLE_VALUE) WriteFile(g_log, s, n, &w, NULL);
}
static int ap(char *b, int p, const char *s) { while (*s) b[p++] = *s++; return p; }
static int apu(char *b, int p, unsigned v, int w) {
    char t[12]; int n = 0; do { t[n++] = '0' + v % 10; v /= 10; } while (v || n < w);
    while (n) b[p++] = t[--n]; return p;
}
static int aph(char *b, int p, unsigned v, int digits) {
    static const char hx[] = "0123456789abcdef";
    for (int i = digits - 1; i >= 0; i--) b[p++] = hx[(v >> (i * 4)) & 15]; return p;
}

// --- handle -> device path table
typedef struct { HANDLE h; char tag[40]; } HEnt;
static HEnt g_h[256];
static void tag_from_path(const WCHAR *w, char *out) {
    // short tag from the path, e.g. "1d57:fa60 mi_02&col04"
    char low[600]; int n = 0;
    for (; w[n] && n < 599; n++) { WCHAR c = w[n]; low[n] = (char)(c >= 'A' && c <= 'Z' ? c + 32 : (c < 128 ? c : '?')); }
    low[n] = 0;
    int p = 0; const char *v = 0, *mi = 0, *col = 0;
    for (int i = 0; low[i]; i++) {
        if (!v && low[i]=='v'&&low[i+1]=='i'&&low[i+2]=='d'&&low[i+3]=='_') v = low + i + 4;
        if (!mi && low[i]=='m'&&low[i+1]=='i'&&low[i+2]=='_') mi = low + i;
        if (!col && low[i]=='c'&&low[i+1]=='o'&&low[i+2]=='l') col = low + i;
    }
    if (v) { for (int i = 0; i < 4 && v[i]; i++) out[p++] = v[i]; out[p++] = ':'; const char *q = v; while (*q && *q != 'p') q++;
             if (q[0]=='p'&&q[1]=='i'&&q[2]=='d'&&q[3]=='_') for (int i = 0; i < 4 && q[4+i]; i++) out[p++] = q[4+i]; }
    if (mi) { out[p++] = ' '; for (int i = 0; i < 5; i++) out[p++] = mi[i]; }
    if (col) { out[p++] = ' '; for (int i = 0; i < 5; i++) out[p++] = col[i]; }
    if (!p) p = ap(out, 0, "hid");
    out[p] = 0;
}
static const char *htag(HANDLE h) {
    for (int i = 0; i < 256; i++) if (g_h[i].h == h && h) return g_h[i].tag;
    return 0;
}
static void hset(HANDLE h, const WCHAR *path) {
    EnterCriticalSection(&g_cs);
    int slot = -1;
    for (int i = 0; i < 256; i++) if (g_h[i].h == h) { slot = i; break; }
    if (slot < 0) for (int i = 0; i < 256; i++) if (!g_h[i].h) { slot = i; break; }
    if (slot >= 0) { g_h[slot].h = h; tag_from_path(path, g_h[slot].tag); }
    LeaveCriticalSection(&g_cs);
}
static void hdel(HANDLE h) { for (int i = 0; i < 256; i++) if (g_h[i].h == h) g_h[i].h = 0; }

static void logline(const char *what, HANDLE h, const void *data, DWORD len, const char *extra) {
    static char b[8192];
    EnterCriticalSection(&g_cs);
    SYSTEMTIME st; GetLocalTime(&st);
    int p = 0;
    p = apu(b, p, st.wHour, 2); b[p++] = ':'; p = apu(b, p, st.wMinute, 2); b[p++] = ':';
    p = apu(b, p, st.wSecond, 2); b[p++] = '.'; p = apu(b, p, st.wMilliseconds, 3);
    b[p++] = ' '; p = ap(b, p, what);
    const char *t = htag(h); if (t) { p = ap(b, p, " ["); p = ap(b, p, t); b[p++] = ']'; }
    if (extra) { b[p++] = ' '; p = ap(b, p, extra); }
    if (data) {
        p = ap(b, p, " len="); p = apu(b, p, len, 1); p = ap(b, p, " :");
        const unsigned char *d = data; DWORD n = len > 1024 ? 1024 : len;
        for (DWORD i = 0; i < n; i++) { b[p++] = ' '; p = aph(b, p, d[i], 2); }
    }
    b[p++] = '\r'; b[p++] = '\n';
    lograw(b, p);
    LeaveCriticalSection(&g_cs);
}
static void lognote(const char *s) { logline(s, 0, 0, 0, 0); }

// ---------------------------------------------------------------- logged HID functions
typedef BOOLEAN (WINAPI *PFN_HB)(HANDLE, PVOID, ULONG);
#define REAL(i) ((PFN_HB)g_real[i])

BOOLEAN WINAPI my_SetFeature(HANDLE h, PVOID b, ULONG n) {
    BOOLEAN r = REAL(17)(h, b, n); logline(r ? "SET_FEATURE" : "SET_FEATURE(FAIL)", h, b, n, 0); return r;
}
BOOLEAN WINAPI my_GetFeature(HANDLE h, PVOID b, ULONG n) {
    unsigned char rid = n ? *(unsigned char*)b : 0;
    BOOLEAN r = REAL(4)(h, b, n);
    char ex[32]; int p = ap(ex, 0, "req_id="); p = aph(ex, p, rid, 2); ex[p] = 0;
    logline(r ? "GET_FEATURE" : "GET_FEATURE(FAIL)", h, b, n, ex); return r;
}
BOOLEAN WINAPI my_GetInputReport(HANDLE h, PVOID b, ULONG n) {
    BOOLEAN r = REAL(7)(h, b, n); logline(r ? "GET_INPUT" : "GET_INPUT(FAIL)", h, b, n, 0); return r;
}
BOOLEAN WINAPI my_SetOutputReport(HANDLE h, PVOID b, ULONG n) {
    BOOLEAN r = REAL(19)(h, b, n); logline(r ? "SET_OUTPUT" : "SET_OUTPUT(FAIL)", h, b, n, 0); return r;
}

// ---------------------------------------------------------------- kernel32 hooks (IAT)
typedef struct { LPOVERLAPPED ov; HANDLE h; void *buf; DWORD code; } Pend;
static Pend g_p[128];
static void padd(LPOVERLAPPED ov, HANDLE h, void *buf, DWORD code) {
    EnterCriticalSection(&g_cs);
    for (int i = 0; i < 128; i++) if (g_p[i].ov == ov || !g_p[i].ov) { g_p[i].ov = ov; g_p[i].h = h; g_p[i].buf = buf; g_p[i].code = code; break; }
    LeaveCriticalSection(&g_cs);
}
static int ptake(LPOVERLAPPED ov, Pend *out) {
    int f = 0; EnterCriticalSection(&g_cs);
    for (int i = 0; i < 128; i++) if (g_p[i].ov == ov) { *out = g_p[i]; g_p[i].ov = 0; f = 1; break; }
    LeaveCriticalSection(&g_cs); return f;
}
static int is_hid_path_w(const WCHAR *p) {
    if (!p) return 0;
    for (int i = 0; p[i] && p[i+3]; i++)
        if ((p[i]|32)=='h' && (p[i+1]|32)=='i' && (p[i+2]|32)=='d' && p[i+3]=='#') return 1;
    return 0;
}
static void ioctl_name(DWORD c, char *o) {
    const char *n = 0;
    switch (c) {
        case 0xB0191: n = "IOCTL_HID_SET_FEATURE"; break;
        case 0xB0192: n = "IOCTL_HID_GET_FEATURE"; break;
        case 0xB01A2: n = "IOCTL_HID_GET_INPUT_REPORT"; break;
        case 0xB0195: n = "IOCTL_HID_SET_OUTPUT_REPORT"; break;
    }
    int p = 0; if (n) p = ap(o, 0, n); else { p = ap(o, 0, "ioctl=0x"); p = aph(o, p, c, 8); } o[p] = 0;
}

static HANDLE WINAPI h_CreateFileW(LPCWSTR f, DWORD a, DWORD s, LPSECURITY_ATTRIBUTES sa, DWORD d, DWORD fl, HANDLE t) {
    HANDLE h = CreateFileW(f, a, s, sa, d, fl, t);
    if (is_hid_path_w(f)) {
        if (h != INVALID_HANDLE_VALUE) { hset(h, f); }
        char ex[24]; int p = ap(ex, 0, "access=0x"); p = aph(ex, p, a, 8); ex[p] = 0;
        logline(h != INVALID_HANDLE_VALUE ? "OPEN" : "OPEN(FAIL)", h, 0, 0, ex);
    }
    return h;
}
static HANDLE WINAPI h_CreateFileA(LPCSTR f, DWORD a, DWORD s, LPSECURITY_ATTRIBUTES sa, DWORD d, DWORD fl, HANDLE t) {
    WCHAR w[600]; int n = 0;
    if (f) { for (; f[n] && n < 599; n++) w[n] = (unsigned char)f[n]; } w[n] = 0;
    HANDLE h = CreateFileA(f, a, s, sa, d, fl, t);
    if (is_hid_path_w(w)) {
        if (h != INVALID_HANDLE_VALUE) hset(h, w);
        char ex[24]; int p = ap(ex, 0, "access=0x"); p = aph(ex, p, a, 8); ex[p] = 0;
        logline(h != INVALID_HANDLE_VALUE ? "OPEN" : "OPEN(FAIL)", h, 0, 0, ex);
    }
    return h;
}
static BOOL WINAPI h_CloseHandle(HANDLE h) {
    if (htag(h)) { logline("CLOSE", h, 0, 0, 0); EnterCriticalSection(&g_cs); hdel(h); LeaveCriticalSection(&g_cs); }
    return CloseHandle(h);
}
static BOOL WINAPI h_WriteFile(HANDLE h, LPCVOID b, DWORD n, LPDWORD w, LPOVERLAPPED ov) {
    if (htag(h)) logline("WRITE", h, b, n, 0);
    return WriteFile(h, b, n, w, ov);
}
static BOOL WINAPI h_ReadFile(HANDLE h, LPVOID b, DWORD n, LPDWORD rd, LPOVERLAPPED ov) {
    BOOL r = ReadFile(h, b, n, rd, ov);
    if (htag(h)) {
        if (r && rd && !ov) logline("READ", h, b, *rd, 0);
        else if (ov) {
            if (r) { DWORD got = 0; if (rd) got = *rd; else GetOverlappedResult(h, ov, &got, FALSE); logline("READ", h, b, got, 0); }
            else if (GetLastError() == ERROR_IO_PENDING) padd(ov, h, b, 0);
        }
    }
    return r;
}
static BOOL WINAPI h_DeviceIoControl(HANDLE h, DWORD c, LPVOID in, DWORD inl, LPVOID out, DWORD outl, LPDWORD ret, LPOVERLAPPED ov) {
    BOOL r = DeviceIoControl(h, c, in, inl, out, outl, ret, ov);
    if (htag(h) && (c >> 16) == 0xB) {
        char nm[48]; ioctl_name(c, nm);
        DWORD le = GetLastError();
        if (in && inl) logline(nm, h, in, inl, "IN");
        if (r && out && ret) logline(nm, h, out, *ret, "OUT");
        else if (!r && le == ERROR_IO_PENDING && ov && out) padd(ov, h, out, c);
        SetLastError(le);
    }
    return r;
}
static BOOL WINAPI h_GetOverlappedResult(HANDLE h, LPOVERLAPPED ov, LPDWORD n, BOOL wait) {
    BOOL r = GetOverlappedResult(h, ov, n, wait);
    if (r) {
        Pend p;
        if (ptake(ov, &p)) {
            if (p.code) { char nm[48]; ioctl_name(p.code, nm); logline(nm, p.h, p.buf, n ? *n : 0, "OUT"); }
            else logline("READ", p.h, p.buf, n ? *n : 0, 0);
        }
    }
    return r;
}

typedef struct { const char *name; void *fn; } Hook;
static Hook g_hooks[] = {
    {"CreateFileW", h_CreateFileW}, {"CreateFileA", h_CreateFileA}, {"CloseHandle", h_CloseHandle},
    {"WriteFile", h_WriteFile}, {"ReadFile", h_ReadFile}, {"DeviceIoControl", h_DeviceIoControl},
    {"GetOverlappedResult", h_GetOverlappedResult},
};

static int ieq(const char *a, const char *b) {
    for (; *a && *b; a++, b++) { char x = *a | 32, y = *b | 32; if (x != y) return 0; }
    return *a == *b;
}
static int patch_module(HMODULE m) {
    unsigned char *base = (unsigned char*)m; int cnt = 0;
    IMAGE_DOS_HEADER *dos = (void*)base; if (dos->e_magic != IMAGE_DOS_SIGNATURE) return 0;
    IMAGE_NT_HEADERS *nt = (void*)(base + dos->e_lfanew);
    IMAGE_DATA_DIRECTORY dd = nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT];
    if (!dd.VirtualAddress) return 0;
    for (IMAGE_IMPORT_DESCRIPTOR *d = (void*)(base + dd.VirtualAddress); d->Name; d++) {
        const char *dll = (const char*)(base + d->Name);
        if (!ieq(dll, "kernel32.dll")) continue;
        if (!d->OriginalFirstThunk) continue;
        IMAGE_THUNK_DATA *o = (void*)(base + d->OriginalFirstThunk), *f = (void*)(base + d->FirstThunk);
        for (; o->u1.AddressOfData; o++, f++) {
            if (IMAGE_SNAP_BY_ORDINAL(o->u1.Ordinal)) continue;
            const char *fn = (const char*)((IMAGE_IMPORT_BY_NAME*)(base + o->u1.AddressOfData))->Name;
            for (unsigned k = 0; k < sizeof g_hooks / sizeof *g_hooks; k++) {
                if (!ieq(fn, g_hooks[k].name)) continue;
                if ((void*)f->u1.Function == g_hooks[k].fn) break;
                DWORD old;
                if (VirtualProtect(&f->u1.Function, sizeof(void*), PAGE_READWRITE, &old)) {
                    f->u1.Function = (ULONG_PTR)g_hooks[k].fn;
                    VirtualProtect(&f->u1.Function, sizeof(void*), old, &old); cnt++;
                }
                break;
            }
        }
    }
    return cnt;
}
static int starts_with_dir(const WCHAR *p) {
    for (int i = 0; g_dir[i]; i++) {
        WCHAR a = p[i], b = g_dir[i];
        if (a >= 'A' && a <= 'Z') a += 32; if (b >= 'A' && b <= 'Z') b += 32;
        if (a != b) return 0;
    }
    return 1;
}
static DWORD WINAPI patch_thread(LPVOID x) {
    (void)x;
    HMODULE done[64]; int nd = 0;
    for (;;) {
        HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, GetCurrentProcessId());
        if (s != INVALID_HANDLE_VALUE) {
            MODULEENTRY32W me; me.dwSize = sizeof me;
            for (BOOL ok = Module32FirstW(s, &me); ok; ok = Module32NextW(s, &me)) {
                if (me.hModule == g_self || !starts_with_dir(me.szExePath)) continue;
                int seen = 0; for (int i = 0; i < nd; i++) if (done[i] == me.hModule) seen = 1;
                int c = patch_module(me.hModule);
                if (!seen && nd < 64) {
                    done[nd++] = me.hModule;
                    char line[300]; int p = ap(line, 0, "# hook ");
                    for (int i = 0; me.szModule[i] && p < 250; i++) line[p++] = (char)me.szModule[i];
                    p = ap(line, p, " patched="); p = apu(line, p, c, 1); line[p] = 0;
                    lognote(line);
                }
            }
            CloseHandle(s);
        }
        Sleep(300);
    }
    return 0;
}

BOOL WINAPI DllMain(HINSTANCE inst, DWORD why, LPVOID r) {
    (void)r;
    if (why == DLL_PROCESS_ATTACH) {
        g_self = inst;
        DisableThreadLibraryCalls(inst);
        InitializeCriticalSection(&g_cs);
        WCHAR sys[MAX_PATH]; UINT n = GetSystemDirectoryW(sys, MAX_PATH);   // in 32-bit: redirected to SysWOW64
        lstrcpyW(sys + n, L"\\hid.dll");
        HMODULE real = LoadLibraryW(sys);
        for (int i = 0; i < NREAL; i++) g_real[i] = real ? (void*)GetProcAddress(real, g_names[i]) : 0;
        GetModuleFileNameW(inst, g_dir, MAX_PATH);
        int k = lstrlenW(g_dir); while (k && g_dir[k-1] != '\\') k--; g_dir[k] = 0;
        WCHAR lp[MAX_PATH]; lstrcpyW(lp, g_dir); lstrcatW(lp, L"capture_log.txt");
        g_log = CreateFileW(lp, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
        lognote(real ? "# ==== proxy hid.dll loaded, real hid.dll found ====" : "# ==== proxy loaded, REAL hid.dll NOT FOUND ====");
        CreateThread(NULL, 0, patch_thread, NULL, 0, NULL);
    }
    return TRUE;
}
