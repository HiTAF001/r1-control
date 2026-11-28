// Read-only test: loads the proxy hid.dll from its own folder, opens the 1D57 devices with 0 access,
// calls only GetAttributes. It sends NO feature report.
#include <windows.h>
#include <setupapi.h>
#include <stdio.h>
typedef struct { ULONG Size; USHORT VendorID, ProductID, VersionNumber; } ATTR;
typedef void (WINAPI *GG)(GUID*); typedef BOOLEAN (WINAPI *GA)(HANDLE, ATTR*);
int main(void) {
    HMODULE h = LoadLibraryW(L"hid.dll");
    char p[MAX_PATH]; GetModuleFileNameA(h, p, MAX_PATH); printf("loaded: %s\n", p);
    GG gg = (GG)GetProcAddress(h, "HidD_GetHidGuid"); GA ga = (GA)GetProcAddress(h, "HidD_GetAttributes");
    GUID g; gg(&g);
    Sleep(800); // wait for the patch thread to hook this exe's IAT
    HDEVINFO di = SetupDiGetClassDevsW(&g, NULL, NULL, DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
    SP_DEVICE_INTERFACE_DATA d = { sizeof d };
    for (DWORD i = 0; SetupDiEnumDeviceInterfaces(di, NULL, &g, i, &d); i++) {
        BYTE buf[1024]; SP_DEVICE_INTERFACE_DETAIL_DATA_W *dd = (void*)buf; dd->cbSize = sizeof *dd;
        if (!SetupDiGetDeviceInterfaceDetailW(di, &d, dd, sizeof buf, NULL, NULL)) continue;
        if (!wcsstr(dd->DevicePath, L"vid_1d57")) continue;
        HANDLE f = CreateFileW(dd->DevicePath, 0, 3, NULL, OPEN_EXISTING, 0, NULL);
        ATTR a = { sizeof a };
        if (f != INVALID_HANDLE_VALUE) { BOOLEAN ok = ga(f, &a); printf("%04x:%04x rev %04x ok=%d\n", a.VendorID, a.ProductID, a.VersionNumber, ok); CloseHandle(f); }
    }
    return 0;
}
