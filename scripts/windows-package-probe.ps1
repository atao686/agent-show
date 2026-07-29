param(
    [string]$Executable = "$PSScriptRoot\..\src-tauri\target\release\agent-show.exe",
    [int]$SettleSeconds = 5,
    [int]$SampleSeconds = 3,
    [double]$MaxCpuPercent = 2.0,
    [double]$MaxWorkingSetMiB = 150.0
)

$ErrorActionPreference = "Stop"
$resolvedExecutable = (Resolve-Path -LiteralPath $Executable).Path
$probeRoot = Join-Path $env:TEMP ("agent-show-acceptance-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $probeRoot | Out-Null
$previousAppData = $env:APPDATA
$process = $null

function Get-ProcessTreeIds([int]$RootId) {
    $processRows = @(Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId)
    $ids = [System.Collections.Generic.HashSet[int]]::new()
    [void]$ids.Add($RootId)
    do {
        $added = $false
        foreach ($row in $processRows) {
            if ($ids.Contains([int]$row.ParentProcessId) -and $ids.Add([int]$row.ProcessId)) {
                $added = $true
            }
        }
    } while ($added)
    return @($ids)
}

function Get-ProcessSample([int[]]$Ids) {
    $samples = @{}
    foreach ($id in $Ids) {
        $item = Get-Process -Id $id -ErrorAction SilentlyContinue
        if ($null -ne $item) {
            $samples[$id] = @{
                Name = [string]$item.ProcessName
                CpuSeconds = [double]$item.CPU
                WorkingSet = [int64]$item.WorkingSet64
                PrivateBytes = [int64]$item.PrivateMemorySize64
            }
        }
    }
    return $samples
}

try {
    $env:APPDATA = $probeRoot
    $process = Start-Process -FilePath $resolvedExecutable -PassThru -WindowStyle Hidden
    $deadline = [DateTime]::UtcNow.AddSeconds(20)
    do {
        Start-Sleep -Milliseconds 250
        $process.Refresh()
    } while (-not $process.HasExited -and $process.MainWindowHandle -eq 0 -and [DateTime]::UtcNow -lt $deadline)

    if ($process.HasExited) {
        throw "packaged process exited early with code $($process.ExitCode)"
    }
    if ($process.MainWindowHandle -eq 0) {
        throw "main window did not become ready"
    }

    Start-Sleep -Seconds $SettleSeconds
    $idsBefore = Get-ProcessTreeIds $process.Id
    $before = Get-ProcessSample $idsBefore
    Start-Sleep -Seconds $SampleSeconds
    $idsAfter = Get-ProcessTreeIds $process.Id
    $after = Get-ProcessSample $idsAfter

    $cpuSeconds = 0.0
    foreach ($id in $after.Keys) {
        if ($before.ContainsKey($id)) {
            $cpuSeconds += [Math]::Max(0.0, $after[$id].CpuSeconds - $before[$id].CpuSeconds)
        }
    }
    $cpuPercent = 100.0 * $cpuSeconds / ($SampleSeconds * [Environment]::ProcessorCount)
    $workingSetBytes = 0L
    $privateBytes = 0L
    $processes = @()
    foreach ($sample in $after.Values) {
        $workingSetBytes += [int64]$sample["WorkingSet"]
        $privateBytes += [int64]$sample["PrivateBytes"]
        $processes += [ordered]@{
            name = $sample["Name"]
            workingSetMiB = [Math]::Round([double]$sample["WorkingSet"] / 1MB, 2)
            privateBytesMiB = [Math]::Round([double]$sample["PrivateBytes"] / 1MB, 2)
        }
    }
    if (-not $after.ContainsKey($process.Id)) {
        throw "host process was not present in the idle sample"
    }
    $hostWorkingSetMiB = [double]$after[$process.Id]["WorkingSet"] / 1MB
    $processTreeWorkingSetMiB = [double]$workingSetBytes / 1MB

    $connections = @(
        Get-NetTCPConnection -ErrorAction SilentlyContinue |
            Where-Object {
                $_.OwningProcess -in $idsAfter -and
                $_.State -in @("Established", "SynSent") -and
                $_.RemoteAddress -notin @("0.0.0.0", "::", "127.0.0.1", "::1")
            } |
            Select-Object OwningProcess, State, RemoteAddress, RemotePort
    )

    $closeRequested = $process.CloseMainWindow()
    $exitedAfterClose = $process.WaitForExit(10000)
    if (-not $exitedAfterClose) {
        Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
    }

    $result = [ordered]@{
        executable = $resolvedExecutable
        processCount = $after.Count
        idleCpuPercent = [Math]::Round($cpuPercent, 3)
        memoryBudgetMetric = "host-process-working-set"
        hostWorkingSetMiB = [Math]::Round($hostWorkingSetMiB, 2)
        processTreeWorkingSetMiB = [Math]::Round($processTreeWorkingSetMiB, 2)
        processTreePrivateBytesMiB = [Math]::Round([double]$privateBytes / 1MB, 2)
        processes = @($processes | Sort-Object -Property workingSetMiB -Descending)
        remoteTcpConnections = $connections.Count
        closeRequested = $closeRequested
        exitedAfterClose = $exitedAfterClose
        exitCode = if ($exitedAfterClose) { $process.ExitCode } else { $null }
        appDataProbeRoot = $probeRoot
        appDataProbeRetained = $false
    }
    $result | ConvertTo-Json -Depth 4

    if ($cpuPercent -gt $MaxCpuPercent) {
        throw "idle CPU $cpuPercent% exceeds $MaxCpuPercent%"
    }
    if ($hostWorkingSetMiB -gt $MaxWorkingSetMiB) {
        throw "host working set $hostWorkingSetMiB MiB exceeds $MaxWorkingSetMiB MiB"
    }
    if ($connections.Count -ne 0) {
        throw "packaged process tree owns remote TCP connections"
    }
    if (-not $closeRequested -or -not $exitedAfterClose -or $process.ExitCode -ne 0) {
        throw "packaged process did not exit cleanly after closing its main window"
    }
}
finally {
    $env:APPDATA = $previousAppData
    if ($null -ne $process -and -not $process.HasExited) {
        Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $probeRoot) {
        Remove-Item -LiteralPath $probeRoot -Recurse -Force
    }
}
