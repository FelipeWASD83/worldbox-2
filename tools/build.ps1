# The program for other people: nothing of Visual C++ to install and no path of this computer inside.
#   powershell -ExecutionPolicy Bypass -File tools\build.ps1
# Then: python tools\package.py [zip]
$ErrorActionPreference = "Stop"
Push-Location (Split-Path -Parent $PSScriptRoot)
$before = $env:CARGO_ENCODED_RUSTFLAGS
$priority = (Get-Process -Id $PID).PriorityClass
try {
    (Get-Process -Id $PID).PriorityClass = "Idle"   # whoever is using the computer comes first
    $flags = @("-Ctarget-feature=+crt-static", "--remap-path-prefix=$HOME=home", "--remap-path-prefix=$PWD=worldbox-2")
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
    cargo build --release -j 2 -p worldbox2 --bin worldbox2
    if ($LASTEXITCODE -ne 0) { throw "did not compile" }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $before
    (Get-Process -Id $PID).PriorityClass = $priority
    Pop-Location
}
