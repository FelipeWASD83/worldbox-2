"""The real program in its real window, on a desktop nobody sees and mute: opens, makes a world by keyboard, runs it, closes,
finds what was written and opens again with that world.

    python tools/window_test.py [program]
"""
import ctypes
import json
import os
import subprocess
import sys
import tempfile
import time
from ctypes import wintypes
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DOWN, UP, CLOSE = 0x100, 0x101, 0x10
ENTER, TAB, SPACE, ARROW_RIGHT, ARROW_DOWN = 0x0D, 0x09, 0x20, 0x27, 0x28
user32 = ctypes.WinDLL("user32", use_last_error=True)
PROGRAMS = []


def window(pid):
    found = []
    kind = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    def look(h, _):
        p = wintypes.DWORD()
        user32.GetWindowThreadProcessId(h, ctypes.byref(p))
        title = ctypes.create_unicode_buffer(64)
        user32.GetWindowTextW(h, title, 64)
        if p.value == pid and user32.IsWindowVisible(h) and title.value == "WorldBox 2":
            found.append(h)
        return True
    user32.EnumWindows(kind(look), 0)
    return found[0] if found else None


def press(h, vk, times=1):
    scan = user32.MapVirtualKeyW(vk, 0) | (0x100 if vk in (ARROW_RIGHT, ARROW_DOWN) else 0)
    for _ in range(times):
        user32.PostMessageW(h, DOWN, vk, 1 | scan << 16)
        time.sleep(0.05)
        user32.PostMessageW(h, UP, vk, 1 | scan << 16 | 0xC0000000)
        time.sleep(0.09)


def inside(program, folder, out):
    """Runs on the hidden desktop."""
    env = {**os.environ, "WORLDBOX2_HOME": folder, "WORLDBOX2_MUTE": "1"}

    def opened():
        start = time.perf_counter()
        p = subprocess.Popen([program], env=env, stderr=open(Path(folder, "error.txt"), "ab"))
        PROGRAMS.append(p)
        while time.perf_counter() - start < 30:
            if h := window(p.pid):
                # A desktop nobody sees never gives the focus: the window is told that it has it.
                user32.PostMessageW(h, 0x86, 1, 0)
                user32.PostMessageW(h, 0x07, 0, 0)
                return p, h, round(time.perf_counter() - start, 2)
            time.sleep(0.02)
        raise SystemExit("no window")

    p, h, out["opens in"] = opened()
    time.sleep(5)
    box = wintypes.RECT()
    user32.GetClientRect(h, ctypes.byref(box))
    out["window"] = [box.right, box.bottom]
    press(h, ENTER)                 # Create world, the only big button of a first time
    time.sleep(1.0)
    press(h, ARROW_DOWN, 14)        # to the foot of the sheet
    press(h, ARROW_RIGHT, 2)
    press(h, ENTER)
    time.sleep(8)                   # it is made and starts to run
    out["alive"] = p.poll() is None
    second = subprocess.Popen([program], env=env)
    PROGRAMS.append(second)
    out["a second copy gives way"] = second.wait(10) == 0
    user32.PostMessageW(h, CLOSE, 0, 0)
    out["closed"] = p.wait(20)
    left = Path(folder, "continuar.wb2")
    out["world kept"] = left.stat().st_size if left.exists() else 0
    p, h, out["opens again in"] = opened()
    time.sleep(5)
    press(h, ENTER)                 # Continue
    time.sleep(6)
    out["alive again"] = p.poll() is None
    before = left.stat().st_mtime_ns if left.exists() else 0
    user32.PostMessageW(h, CLOSE, 0, 0)
    out["closed again"] = p.wait(20)
    out["world kept again"] = left.exists() and left.stat().st_mtime_ns > before


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    if len(sys.argv) > 3 and sys.argv[1] == "--inside":
        out = {}
        try:
            inside(sys.argv[2], sys.argv[3], out)
        except BaseException as error:
            out["error"] = repr(error)
        finally:
            for p in PROGRAMS:
                p.kill()
            Path(sys.argv[3], "out.json").write_text(json.dumps(out), encoding="utf-8")
        return
    from hidden import Desktop
    program = str(Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "target/release/worldbox2.exe").resolve())
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        Path(folder, "opcoes.json").write_text(json.dumps({"fullscreen": False}), encoding="utf-8")
        with Desktop() as d:
            d.start(sys.executable, [__file__, "--inside", program, folder])
            d.wait(100)
        told = Path(folder, "out.json")
        out = json.loads(told.read_text(encoding="utf-8")) if told.exists() else {"error": "nothing came back"}
        errors = Path(folder, "error.txt")
        errors = errors.read_text(encoding="utf-8", errors="replace") if errors.exists() else ""
    for k, v in out.items():
        print(f"{k}: {v}")
    print(errors)
    good = "error" not in out and out["world kept"] > 1000 and out["world kept again"] and out["closed"] == 0 and out["closed again"] == 0 and out["a second copy gives way"]
    print("ok" if good else "FAILED")
    sys.exit(not good)


if __name__ == "__main__":
    main()
