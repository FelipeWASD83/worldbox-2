# Installs WorldBox 2 for the current user, without admin: %LOCALAPPDATA%\WorldBox 2 and shortcuts.
#   From the folder of the project (after tools\build.ps1 and tools\package.py):
#       powershell -ExecutionPolicy Bypass -File tools\install.ps1
#   From anywhere, with the newest release:
#       & ([scriptblock]::Create((irm https://github.com/FelipeWASD83/worldbox-2/releases/latest/download/instalar.ps1)))
#   To remove:  powershell -ExecutionPolicy Bypass -File tools\install.ps1 -Remove
# The saved worlds live in %APPDATA%\worldbox-2\mundos and are never touched here.
param([switch]$Remove)
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$root = Join-Path $env:LOCALAPPDATA "WorldBox 2"
$menu = Join-Path ([Environment]::GetFolderPath("Programs")) "WorldBox 2.lnk"
$desk = Join-Path ([Environment]::GetFolderPath("Desktop")) "WorldBox 2.lnk"
$parts = "WorldBox2.exe", "LICENSE.txt", "OFL-Galmuri.txt"
# What versions up to 2.1.1 (Electron) left in the same folder. No world was ever saved in there.
$electron = "app", "anterior", "electron", "inicio", "nova", "nova-baixando", "recusada", "estado.json", "icone.ico"

$open = Get-Process -Name "WorldBox2", "electron" -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path.StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase) }
if ($open) { throw "O WorldBox 2 esta aberto. Feche e rode de novo." }

if ($Remove) {
    foreach ($p in $parts + $electron) {
        $there = Join-Path $root $p
        if (Test-Path -LiteralPath $there) { Remove-Item -LiteralPath $there -Recurse -Force }
    }
    if ((Test-Path $root) -and -not (Get-ChildItem $root -Force)) { Remove-Item $root }
    foreach ($l in $menu, $desk) { if (Test-Path -LiteralPath $l) { Remove-Item -LiteralPath $l -Force } }
    Write-Host "Removido. Os mundos salvos continuam em %APPDATA%\worldbox-2\mundos."
    return
}

$from = if ($PSScriptRoot) { Join-Path (Split-Path -Parent $PSScriptRoot) "target\pacote" } else { "" }
$temp = ""
if (-not $from -or -not (Test-Path (Join-Path $from "WorldBox2.exe"))) {
    if ($from -and (Test-Path (Join-Path (Split-Path -Parent $PSScriptRoot) "Cargo.toml"))) { throw "Rode antes tools\build.ps1 e python tools\package.py." }
    $release = Invoke-RestMethod -UseBasicParsing "https://api.github.com/repos/FelipeWASD83/worldbox-2/releases/latest" -Headers @{ "User-Agent" = "WorldBox2" }
    $asset = $release.assets | Where-Object { $_.name -like "WorldBox2-*-windows.zip" } | Select-Object -First 1
    if (-not $asset) { throw "A versao mais nova nao tem o pacote para Windows." }
    $temp = Join-Path $env:TEMP ("worldbox2-" + [guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory $temp | Out-Null
    $zip = Join-Path $temp "pacote.zip"
    Invoke-WebRequest -UseBasicParsing $asset.browser_download_url -OutFile $zip
    $sum = "sha256:" + (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLower()
    if ($asset.digest -ne $sum) { Remove-Item $temp -Recurse -Force; throw "O pacote baixado nao confere com o do GitHub. Nada foi instalado." }
    $from = Join-Path $temp "pacote"
    Expand-Archive $zip $from
}
New-Item -ItemType Directory -Force $root | Out-Null
foreach ($p in $parts) { Copy-Item -LiteralPath (Join-Path $from $p) (Join-Path $root $p) -Force }
if ($temp) { Remove-Item $temp -Recurse -Force }
foreach ($p in $electron) {
    $there = Join-Path $root $p
    if (Test-Path -LiteralPath $there) { Remove-Item -LiteralPath $there -Recurse -Force }
}
$exe = Join-Path $root "WorldBox2.exe"
$shell = New-Object -ComObject WScript.Shell
foreach ($l in $menu, $desk) {
    $s = $shell.CreateShortcut($l)
    $s.TargetPath = $exe
    $s.Arguments = ""
    $s.WorkingDirectory = $root
    $s.IconLocation = "$exe,0"
    $s.Description = "WorldBox 2"
    $s.Save()
}
Write-Host "WorldBox 2 instalado em $root"
