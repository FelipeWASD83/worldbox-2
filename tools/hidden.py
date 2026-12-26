"""Runs programs on a separate Windows desktop, never on the screen of who is using the computer.

The desktop exists only while the copies run. Nothing here changes the
firewall, the display or any other program. Sound is up to the program: pass its own mute option.

    python hidden.py 60 game.exe --test        (seconds, program, arguments; the exit code is the program's)
"""
import ctypes
import os
import subprocess
import time
from ctypes import wintypes
from pathlib import Path

user32 = ctypes.WinDLL("user32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
user32.CreateDesktopW.restype = wintypes.HANDLE
user32.CreateDesktopW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR, ctypes.c_void_p, wintypes.DWORD, wintypes.DWORD, ctypes.c_void_p]
user32.CloseDesktop.argtypes = [wintypes.HANDLE]
GENERIC_ALL = 0x10000000
NORMAL = 0x00000020
IDLE = 0x00000040       # only what nobody else wants of the processor
NAME = f"WorldBox2Tests{os.getpid()}"


class STARTUPINFO(ctypes.Structure):
    _fields_ = [("cb", wintypes.DWORD), ("reserved", wintypes.LPWSTR), ("desktop", wintypes.LPWSTR), ("title", wintypes.LPWSTR)] + \
        [(n, wintypes.DWORD) for n in ("x", "y", "cx", "cy", "xc", "yc", "fill", "flags")] + \
        [("show", wintypes.WORD), ("cb2", wintypes.WORD), ("r2", ctypes.c_void_p), ("i", wintypes.HANDLE), ("o", wintypes.HANDLE), ("e", wintypes.HANDLE)]


class PROCESS_INFORMATION(ctypes.Structure):
    _fields_ = [("process", wintypes.HANDLE), ("thread", wintypes.HANDLE), ("pid", wintypes.DWORD), ("tid", wintypes.DWORD)]


kernel32.CreateProcessW.argtypes = [wintypes.LPCWSTR, wintypes.LPWSTR, ctypes.c_void_p, ctypes.c_void_p, wintypes.BOOL, wintypes.DWORD,
                                    ctypes.c_void_p, wintypes.LPCWSTR, ctypes.POINTER(STARTUPINFO), ctypes.POINTER(PROCESS_INFORMATION)]
kernel32.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
kernel32.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
kernel32.TerminateProcess.argtypes = [wintypes.HANDLE, wintypes.UINT]
kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
kernel32.SetProcessInformation.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD]


class Copy:
    def __init__(self, info):
        self.handle, self.pid = info.process, info.pid
        kernel32.CloseHandle(info.thread)

    def running(self):
        return kernel32.WaitForSingleObject(self.handle, 0) == 0x102

    def code(self):
        value = wintypes.DWORD()
        kernel32.GetExitCodeProcess(self.handle, ctypes.byref(value))
        return value.value

    def kill(self):
        if self.running():
            kernel32.TerminateProcess(self.handle, 99)
            kernel32.WaitForSingleObject(self.handle, 5000)


class Desktop:
    """with Desktop() as d: d.start(exe, args); d.wait(60)"""

    def __enter__(self):
        self.handle = user32.CreateDesktopW(NAME, None, None, 0, GENERIC_ALL, None)
        if not self.handle:
            raise ctypes.WinError(ctypes.get_last_error())
        self.copies = []
        return self

    def __exit__(self, *_):
        for copy in self.copies:
            copy.kill()
            kernel32.CloseHandle(copy.handle)
        user32.CloseDesktop(self.handle)

    def start(self, exe, args=(), priority=NORMAL):
        info, startup = PROCESS_INFORMATION(), STARTUPINFO()
        startup.cb = ctypes.sizeof(startup)
        startup.desktop = NAME
        line = ctypes.create_unicode_buffer(subprocess.list2cmdline([str(exe), *map(str, args)]))
        if not kernel32.CreateProcessW(str(exe), line, None, None, False, priority, None, str(Path(exe).parent), ctypes.byref(startup), ctypes.byref(info)):
            raise ctypes.WinError(ctypes.get_last_error())
        # Windows slows down programs it cannot see; a match in real time needs its turn.
        kernel32.SetProcessInformation(info.process, 4, ctypes.byref((wintypes.DWORD * 3)(1, 1, 0)), 12)
        copy = Copy(info)
        self.copies.append(copy)
        return copy

    def wait(self, seconds, copies=None):
        """True when every copy closed by itself in time."""
        end = time.monotonic() + seconds
        copies = copies or self.copies
        while time.monotonic() < end:
            if not any(c.running() for c in copies):
                return True
            time.sleep(0.1)
        return False


if __name__ == "__main__":
    import sys

    with Desktop() as desktop:
        copy = desktop.start(Path(sys.argv[2]).resolve(), sys.argv[3:])
        if not desktop.wait(float(sys.argv[1])):
            sys.exit("Time is over; the program was closed.")
        sys.exit(copy.code())
