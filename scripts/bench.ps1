# Compare FluxCopy with robocopy and Copy-Item on the same data.
# Usage: .\scripts\bench.ps1 [-Root D:\fluxbench] [-SmallFiles 20000] [-BigFileMiB 4096]
param(
    [string]$Root = (Join-Path $PSScriptRoot '..\bench-data'),
    [int]$SmallFiles = 20000,
    [int]$BigFileMiB = 2048
)
$ErrorActionPreference = 'Stop'
$exe = Join-Path $PSScriptRoot '..\target\release\fluxcopy.exe'
if (-not (Test-Path $exe)) { throw "Build first: cargo build --release" }

$src = Join-Path $Root 'src'
function New-Data {
    if (Test-Path (Join-Path $src 'small')) { return }
    Write-Host "Creating $SmallFiles x 64 KiB files and one $BigFileMiB MiB file..."
    New-Item -ItemType Directory -Force (Join-Path $src 'small') | Out-Null
    $buf = New-Object byte[] 65536
    $rng = [System.Random]::new(42)
    for ($i = 0; $i -lt $SmallFiles; $i++) {
        $rng.NextBytes($buf)
        [IO.File]::WriteAllBytes((Join-Path $src "small\f$i.bin"), $buf)
    }
    $big = [IO.File]::Create((Join-Path $src 'big.bin'))
    $chunk = New-Object byte[] (4MB)
    for ($i = 0; $i -lt ($BigFileMiB / 4); $i++) { $rng.NextBytes($chunk); $big.Write($chunk, 0, $chunk.Length) }
    $big.Close()
}

function Measure-Copy([string]$Name, [scriptblock]$Run, [string]$Dest) {
    if (Test-Path $Dest) { Remove-Item -Recurse -Force $Dest }
    $t = Measure-Command { & $Run | Out-Null }
    [pscustomobject]@{ Tool = $Name; Seconds = [math]::Round($t.TotalSeconds, 2) }
}

New-Data
$results = foreach ($set in 'small', 'big.bin') {
    $from = Join-Path $src $set
    @(
        Measure-Copy "fluxcopy ($set)" { & $exe copy $from (Join-Path $Root 'out-flux') --fresh } (Join-Path $Root 'out-flux')
        Measure-Copy "fluxcopy --verify none ($set)" { & $exe copy $from (Join-Path $Root 'out-flux') --fresh --verify none } (Join-Path $Root 'out-flux')
        if ($set -eq 'small') {
            Measure-Copy "robocopy /MT:16 ($set)" { robocopy $from (Join-Path $Root 'out-robo\small') /E /MT:16 /NFL /NDL /NJH /NJS } (Join-Path $Root 'out-robo')
        } else {
            Measure-Copy "robocopy /J ($set)" { robocopy $src (Join-Path $Root 'out-robo') big.bin /J /NFL /NDL /NJH /NJS } (Join-Path $Root 'out-robo')
        }
        Measure-Copy "Copy-Item ($set)" { Copy-Item -Recurse $from (Join-Path $Root 'out-ps') } (Join-Path $Root 'out-ps')
    )
}
$results | Format-Table -AutoSize
Write-Host "Note: the first run of each tool may be slower (cold cache). Run twice and compare the second run."
