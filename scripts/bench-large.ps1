# Compare one large file: Windows copy engine (CopyFileEx, what Explorer uses) vs FluxCopy.
param([int]$SizeGB = 8, [int]$Runs = 3)
$ErrorActionPreference = 'Stop'
$exe  = Join-Path $PSScriptRoot '..\target\release\fluxcopy.exe'
$root = Join-Path $PSScriptRoot '..\bench-data\large'
$src  = Join-Path $root 'src'
$file = Join-Path $src 'large.bin'
New-Item -ItemType Directory -Force $src | Out-Null

if (-not (Test-Path $file) -or (Get-Item $file).Length -ne [int64]$SizeGB * 1GB) {
    $buf = New-Object byte[] (64MB); (New-Object Random 7).NextBytes($buf)
    $fs = [IO.File]::Create($file)
    for ($i = 0; $i -lt $SizeGB * 16; $i++) { $buf[0] = [byte]$i; $fs.Write($buf, 0, $buf.Length) }
    $fs.Close()
}

function Clear-Out($d) { if (Test-Path $d) { Remove-Item -Recurse -Force $d } }
$cases = [ordered]@{
    'Windows copy (CopyFileEx)' = { param($o) New-Item -ItemType Directory $o | Out-Null; [IO.File]::Copy($file, (Join-Path $o 'large.bin')) }
    'FluxCopy (default)'        = { param($o) & $exe copy $file $o --fresh | Out-Null; if ($LASTEXITCODE) { throw 'fluxcopy failed' } }
    'FluxCopy --verify none'    = { param($o) & $exe copy $file $o --fresh --verify none | Out-Null; if ($LASTEXITCODE) { throw 'fluxcopy failed' } }
}
$res = @{}
for ($r = 1; $r -le $Runs; $r++) {
    foreach ($k in $cases.Keys) {
        $o = Join-Path $root 'out'; Clear-Out $o
        $t = Measure-Command { & $cases[$k] $o }
        $res[$k] += , $t.TotalSeconds
        "run $r  {0,-28} {1,7:N2} s" -f $k, $t.TotalSeconds
    }
}
Clear-Out (Join-Path $root 'out')
''
foreach ($k in $cases.Keys) {
    $s = $res[$k] | Sort-Object; $med = $s[[int][math]::Floor($s.Count / 2)]
    "{0,-28} median {1,7:N2} s  ({2:N0} MB/s)" -f $k, $med, ($SizeGB * 1024 / $med)
}
