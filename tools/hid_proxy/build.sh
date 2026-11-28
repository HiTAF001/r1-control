#!/bin/sh
# 32-bit proxy hid.dll build (zig cc, mingw target)
ZIG="${ZIG:-zig}"   # path to zig (pip install ziglang, or a system zig)
cd "$(dirname "$0")"
"$ZIG" cc -target x86-windows-gnu -shared -O2 -Wall -Wno-misleading-indentation -o hid.dll hid_proxy.c hid.def -lkernel32
