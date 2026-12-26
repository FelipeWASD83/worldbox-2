# Publishes the current version as a GitHub release, which is where the game looks for updates.
# Publishing is the owner's decision, with the commit of the version already pushed.
#   powershell -ExecutionPolicy Bypass -File ferramentas\publicar-versao.ps1
$ErrorActionPreference = "Stop"
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $version = (Select-String -Path "Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
    $log = [IO.File]::ReadAllText((Join-Path $PWD "CHANGELOG.md"))
    $m = [regex]::Match($log, "(?ms)^## $([regex]::Escape($version)) .*?(?=^## |\z)")
    if (-not $m.Success) { throw "CHANGELOG.md says nothing about $version" }
    if (git status --porcelain) { throw "there is work without a commit" }
    git fetch origin --quiet
    if ((git rev-parse HEAD) -ne (git rev-parse '@{u}')) { throw "the last commit is not on GitHub yet (git push)" }
    & "tools\build.ps1"
    python tools\package.py zip
    if ($LASTEXITCODE -ne 0) { throw "no package" }
    python tools\window_test.py target\pacote\WorldBox2.exe
    if ($LASTEXITCODE -ne 0) { throw "the package does not open as it should" }
    $temp = Join-Path $env:TEMP "worldbox2-release-$version"
    New-Item -ItemType Directory -Force $temp | Out-Null
    $notes = Join-Path $temp "notes.md"
    [IO.File]::WriteAllText($notes, ($m.Value -split "`n", 2)[1].Trim())
    $installer = Join-Path $temp "instalar.ps1"
    Copy-Item "tools\install.ps1" $installer -Force
    gh release create "v$version" "target\WorldBox2-$version-windows.zip" $installer --title "v$version" --notes-file $notes --target (git rev-parse HEAD)
    $failed = $LASTEXITCODE -ne 0
    Remove-Item $temp -Recurse -Force
    if ($failed) { throw "gh could not create the release" }
} finally {
    Pop-Location
}
