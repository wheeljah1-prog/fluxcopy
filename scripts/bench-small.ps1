# Many small files: Windows built-in copy (CopyFileEx, one file after another, as File Explorer does)
# vs FluxCopy. Usage: .\scripts\bench-small.ps1 [-Files 20000] [-SizeKiB 64] [-Runs 3]
param(
    [int]$Files = 20000,
    [int]$SizeKiB = 64,
    [int]$Runs = 3,
    [string]$Root = (Join-Path $PSScriptRoot '..\bench-data\many')
)
$ErrorActionPreference = 'Stop'
$exe = Join-Path $PSScriptRoot '..\target\release\fluxcopy.exe'
if (-not (Test-Path $exe)) { throw "Build first: cargo build --release" }

$src = Join-Path $Root 'src'
if (-not (Test-Path $src)) {
    Write-Host "Creating $Files files of $SizeKiB KiB in 20 folders..."
    $buf = New-Object byte[] ($SizeKiB * 1KB)
    $rng = [System.Random]::new(7)
    for ($d = 0; $d -lt 20; $d++) { New-Item -ItemType Directory -Force (Join-Path $src "d$d") | Out-Null }
    for ($i = 0; $i -lt $Files; $i++) {
        $rng.NextBytes($buf)
        [IO.File]::WriteAllBytes((Join-Path $src ("d{0}\f{1}.bin" -f ($i % 20), $i)), $buf)
    }
}

function Copy-Windows([string]$From, [string]$To) {
    foreach ($f in [IO.Directory]::EnumerateFiles($From, '*', 'AllDirectories')) {
        $target = Join-Path $To $f.Substring($From.Length).TrimStart('\')
        $dir = [IO.Path]::GetDirectoryName($target)
        if (-not [IO.Directory]::Exists($dir)) { [void][IO.Directory]::CreateDirectory($dir) }
        [IO.File]::Copy($f, $target)
    }
}

$cases = [ordered]@{
    'Windows copy (CopyFileEx, sequential)' = { param($o) Copy-Windows $src $o }
    'FluxCopy (default)'                    = { param($o) & $exe copy $src $o --fresh | Out-Null }
    'FluxCopy --verify none'                = { param($o) & $exe copy $src $o --fresh --verify none | Out-Null }
}
$out = Join-Path $Root 'out'
$rows = foreach ($name in $cases.Keys) {
    $times = for ($r = 1; $r -le $Runs; $r++) {
        if (Test-Path $out) { Remove-Item -Recurse -Force $out }
        $t = (Measure-Command { & $cases[$name] $out }).TotalSeconds
        Write-Host ("{0} run {1}: {2:N2} s" -f $name, $r, $t)
        $t
    }
    $median = ($times | Sort-Object)[[math]::Floor($Runs / 2)]
    [pscustomobject]@{ Case = $name; MedianSeconds = [math]::Round($median, 2); FilesPerSecond = [math]::Round($Files / $median) }
}
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
$rows | Format-Table -AutoSize
