"""The end of an update with the real program, on a desktop nobody sees and mute: the old version watches the new one, leaves
when it opens, and comes back by itself when it breaks.

    python tools/update_test.py [program]
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from window_test import CLOSE, ROOT, user32, window

EXE, OLD = "WorldBox2.exe", "WorldBox2.old.exe"


def running(folder):
    """Ids of the programs of this test that are open."""
    ask = f"Get-Process WorldBox2* -ErrorAction SilentlyContinue | Where-Object {{ $_.Path -like '{folder}\\*' }} | ForEach-Object Id"
    out = subprocess.run(["powershell", "-NoProfile", "-Command", ask], capture_output=True, text=True).stdout
    return [int(x) for x in out.split()]


def inside(program, folder, out):
    folder = Path(folder).resolve()
    env = {**os.environ, "WORLDBOX2_HOME": str(folder / "data"), "WORLDBOX2_MUTE": "1"}
    (folder / "data").mkdir()
    (folder / "data/opcoes.json").write_text('{"fullscreen": false}', encoding="utf-8")

    def update_to(new):
        shutil.copy2(program, folder / OLD)
        shutil.copy2(new, folder / EXE)
        (folder / "data/update-ok").unlink(missing_ok=True)
        child = subprocess.Popen([folder / EXE, "--after-update"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        return child, subprocess.Popen([folder / OLD, "--watch-update", str(child.pid)], env=env)

    child, watcher = update_to(program)
    out["the watcher leaves when the new one opens"] = watcher.wait(40) == 0
    out["the new one stays open"] = child.poll() is None
    user32.PostMessageW(window(child.pid), CLOSE, 0, 0)
    out["and closes well"] = child.wait(20) == 0

    child, watcher = update_to(Path(os.environ["WINDIR"], "System32/where.exe"))    # a program that dies at once
    out["the watcher finishes"] = watcher.wait(40) == 0
    out["the old program is back"] = (folder / EXE).read_bytes() == Path(program).read_bytes()
    pid = None
    for _ in range(60):
        pid = next((p for p in running(folder) if window(p)), None)
        if pid:
            break
        time.sleep(0.3)
    out["and it opened"] = pid is not None
    if pid:
        time.sleep(2)
        out["what was left is clean"] = not (folder / OLD).exists() and not (folder / "WorldBox2.failed.exe").exists()
        user32.PostMessageW(window(pid), CLOSE, 0, 0)
        time.sleep(3)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    if len(sys.argv) > 3 and sys.argv[1] == "--inside":
        out = {}
        try:
            inside(sys.argv[2], sys.argv[3], out)
        except BaseException as error:
            out["error"] = repr(error)
        finally:
            for p in running(Path(sys.argv[3]).resolve()):
                subprocess.run(["taskkill", "/F", "/PID", str(p)], capture_output=True)
            Path(sys.argv[3], "out.json").write_text(json.dumps(out), encoding="utf-8")
        return
    from hidden import Desktop
    program = str(Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "target/release/worldbox2.exe").resolve())
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        with Desktop() as d:
            d.start(sys.executable, [__file__, "--inside", program, folder])
            d.wait(150)
        told = Path(folder, "out.json")
        out = json.loads(told.read_text(encoding="utf-8")) if told.exists() else {"error": "nothing came back"}
    for k, v in out.items():
        print(f"{k}: {v}")
    good = len(out) == 7 and all(v is True for v in out.values())
    print("ok" if good else "FAILED")
    sys.exit(not good)


if __name__ == "__main__":
    main()
