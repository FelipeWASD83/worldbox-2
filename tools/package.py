"""Puts together what is installed: the program and the licenses.

    python tools/package.py          target/release/worldbox2.exe -> target/pacote/
    python tools/package.py zip      also target/WorldBox2-X.Y.Z-windows.zip, for a GitHub release

tools/install.ps1 copies it out of target, so cleaning the build never breaks the shortcut. The name of the .zip is not
`worldbox-2-X.Y.Z.zip` on purpose: that is what versions up to 2.1.1 (Electron) look for, and they could not open this one.
"""
import re
import shutil
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "target/pacote"


def main():
    exe = ROOT / "target/release/worldbox2.exe"
    if not exe.exists():
        sys.exit("tools/build.ps1 first")
    OUT.mkdir(exist_ok=True)
    shutil.copy2(exe, OUT / "WorldBox2.exe")
    shutil.copy2(ROOT / "LICENSE", OUT / "LICENSE.txt")
    shutil.copy2(ROOT / "assets/fonts/OFL-Galmuri.txt", OUT / "OFL-Galmuri.txt")
    print(OUT, f"{sum(f.stat().st_size for f in OUT.rglob('*') if f.is_file()) / 1e6:.1f} MB")
    if "zip" in sys.argv[1:]:
        version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.M)[1]
        path = ROOT / f"target/WorldBox2-{version}-windows.zip"
        with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
            for f in sorted(OUT.iterdir()):
                z.write(f, f.name)
        print(path)


if __name__ == "__main__":
    main()
