# Measures Chronox resource use: private working set and CPU of chronox.exe
# plus its child processes (WebView2), sampled over a period.
# Usage: .\scripts\measure.ps1 -Minutes 10
param(
    [double]$Minutes = 10,
    [int]$IntervalSeconds = 5,
    [string]$ProcessName = 'chronox'
)
$ErrorActionPreference = 'Stop'

function Get-Tree([int]$RootId) {
    $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId
    $ids = [System.Collections.Generic.HashSet[int]]::new()
    [void]$ids.Add($RootId)
    do {
        $added = $false
        foreach ($p in $all) {
            if ($ids.Contains([int]$p.ParentProcessId) -and $ids.Add([int]$p.ProcessId)) { $added = $true }
        }
    } while ($added)
    # Leading comma: keep the set intact even with a single process.
    return , $ids
}

function Get-Sample([int]$RootId) {
    $ids = Get-Tree $RootId
    $perf = Get-CimInstance Win32_PerfRawData_PerfProc_Process -Property IDProcess, WorkingSetPrivate |
        Where-Object { $ids.Contains([int]$_.IDProcess) }
    $cpu = 0.0
    foreach ($id in $ids) {
        $p = Get-Process -Id $id -ErrorAction SilentlyContinue
        if ($p) { $cpu += $p.TotalProcessorTime.TotalSeconds }
    }
    [pscustomobject]@{
        Time      = Get-Date
        Processes = $ids.Count
        PrivateMB = [math]::Round((($perf | Measure-Object WorkingSetPrivate -Sum).Sum) / 1MB, 1)
        CpuSec    = $cpu
    }
}

$root = Get-Process -Name $ProcessName -ErrorAction SilentlyContinue | Sort-Object StartTime | Select-Object -First 1
if (-not $root) { throw "Process '$ProcessName' is not running." }

$cores = [Environment]::ProcessorCount
$samples = @()
$end = (Get-Date).AddMinutes($Minutes)
Write-Host "Measuring $ProcessName (pid $($root.Id)) for $Minutes min, every $IntervalSeconds s..."
while ((Get-Date) -lt $end) {
    $s = Get-Sample $root.Id
    $samples += $s
    Write-Host ("{0:HH:mm:ss}  processes={1}  private={2} MB" -f $s.Time, $s.Processes, $s.PrivateMB)
    Start-Sleep -Seconds $IntervalSeconds
}

$first = $samples[0]; $last = $samples[-1]
$elapsed = ($last.Time - $first.Time).TotalSeconds
# CPU of processes alive at both ends; a process that started or ended in
# between makes this an approximation, reported as such.
$cpuPct = if ($elapsed -gt 0) { [math]::Round(100 * ($last.CpuSec - $first.CpuSec) / ($elapsed * $cores), 3) } else { 0 }
$mem = $samples | Measure-Object PrivateMB -Average -Maximum
Write-Host ''
Write-Host ("Private working set: avg {0:N1} MB, max {1:N1} MB" -f $mem.Average, $mem.Maximum)
Write-Host ("CPU (all cores):     avg {0} % over {1:N0} s" -f $cpuPct, $elapsed)
Write-Host ("Processes:           {0} at end" -f $last.Processes)
