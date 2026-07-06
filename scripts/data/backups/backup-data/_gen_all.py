import pathlib, json

base = pathlib.Path(r"E:\Business woark\Ai business brain\scripts")

# ====== 1. health-monitor.ps1 ======
health = r'''# ============================================================
# AI 商业大脑 — 健康监控面板
# 功能：检测磁盘/内存/CPU/网络状态，异常时告警
# 日期：2026-06-28
# ============================================================

param([string]$ProjectRoot = $PSScriptRoot + '"'"'\..'"'"', [switch]$Quiet)

$ErrorActionPreference = '"'"'Continue'"'"'
$ColorInfo = '"'"'Cyan'"'"'
$ColorSuccess = '"'"'Green'"'"'
$ColorWarn = '"'"'Yellow'"'"'
$ColorError = '"'"'Red'"'"'

function Log-Info($msg) { if (-not $Quiet) { Write-Host "[MON] $msg" -ForegroundColor $ColorInfo } }
function Log-Success($msg) { if (-not $Quiet) { Write-Host "[OK]  $msg" -ForegroundColor $ColorSuccess } }
function Log-Warn($msg) { Write-Host "[WARN] $msg" -ForegroundColor $ColorWarn }
function Log-Error($msg) { Write-Host "[FAIL] $msg" -ForegroundColor $ColorError }

$configPath = Join-Path $ProjectRoot '"'"'config\auto-config.json'"'"'
if (Test-Path $configPath) { $config = Get-Content $configPath -Raw | ConvertFrom-Json } else { Log-Error '"'"'配置文件不存在'"'"'; exit 1 }

$mc = $config.monitoring
$logDir = Join-Path $ProjectRoot $config.project.logs_dir
$metricsFile = Join-Path $logDir $mc.metrics_file
Log-Info '"'"'健康监控面板启动'"'"'
Log-Info '"'"'=========================================='

$results = @{}
$errors = @()

Log-Info '"'"'检测磁盘使用情况...'"'"'
$disks = Get-CimInstance Win32_LogicalDisk -Filter '"'"'DriveType=3'"'"'
foreach ($disk in $disks) {
    $totalGB = [math]::Round($disk.Size / 1GB, 2)
    $freeGB = [math]::Round($disk.FreeSpace / 1GB, 2)
    $usedPct = [math]::Round(((($disk.Size - $disk.FreeSpace) / $disk.Size) * 100), 1)
    $st = '"'"'normal'"'"'
    if ($usedPct -ge $mc.disk_usage_threshold) { $st = '"'"'critical'"'"'; $errors += "磁盘 $($disk.DeviceID) 使用率 ${usedPct}% 超过阈值" }
    elseif ($usedPct -ge ($mc.disk_usage_threshold - 10)) { $st = '"'"'warning'"'"'; $errors += "磁盘 $($disk.DeviceID) 使用率 ${usedPct}% 接近阈值" }
    Log-Info "  $($disk.DeviceID): 总 ${totalGB}GB, 剩余 ${freeGB}GB, 使用 ${usedPct}%"
    $results[$disk.DeviceID] = @{ total=$totalGB; free=$freeGB; used_percent=$usedPct; status=$st }
}

Log-Info '"'"'检测内存使用情况...'"'"'
$os = Get-CimInstance Win32_OperatingSystem
$tMem = [math]::Round($os.TotalVisibleMemorySize / 1MB, 2)
$fMem = [math]::Round($os.FreePhysicalMemory / 1MB, 2)
$uMem = [math]::Round((($os.TotalVisibleMemorySize - $os.FreePhysicalMemory) / $os.TotalVisibleMemorySize) * 100, 1)
$mSt = '"'"'normal'"'"'
if ($uMem -ge $mc.memory_usage_threshold) { $mSt = '"'"'critical'"'"'; $errors += "内存使用率 ${uMem}% 超过阈值" }
elseif ($uMem -ge ($mc.memory_usage_threshold - 10)) { $mSt = '"'"'warning'"'"'; $errors += "内存使用率 ${uMem}% 接近阈值" }
Log-Info "  总内存: ${tMem}GB, 剩余 ${fMem}GB, 使用 ${uMem}%"
$results['"'"'Memory'"'"'] = @{ total=$tMem; free=$fMem; used_percent=$uMem; status=$mSt }

Log-Info '"'"'检测 CPU 负载...'"'"'
$cpuVal = (Get-Counter '"'"'\Processor(_Total)\% Processor Time'"'"' | Select-Object -ExpandProperty CounterSamples | Select-Object -ExpandProperty CookedValue)
$cpuLoad = [math]::Round($cpuVal, 1)
$cSt = '"'"'normal'"'"'
if ($cpuLoad -ge $mc.cpu_usage_threshold) { $cSt = '"'"'critical'"'"'; $errors += "CPU 使用率 ${cpuLoad}% 超过阈值" }
elseif ($cpuLoad -ge ($mc.cpu_usage_threshold - 15)) { $cSt = '"'"'warning'"'"'; $errors += "CPU 使用率 ${cpuLoad}% 接近阈值" }
Log-Info "  CPU 使用率: ${cpuLoad}%"
$results['"'"'CPU'"'"'] = @{ used_percent=$cpuLoad; status=$cSt }

Log-Info '"'"'检测网络连接...'"'"'
$targets = if ($mc.network_check_targets) { $mc.network_check_targets } else { @('"'"'223.5.5.5'"'"') }
$lRes = @{}
foreach ($tgt in $targets) {
    try {
        $pOk = Test-Connection -ComputerName $tgt -Count 2 -Quiet -ErrorAction Stop
        $pObj = Test-Connection -ComputerName $tgt -Count 1 -ErrorAction Stop
        $avgL = [math]::Round(($pObj | Measure-Object ResponseTime -Average).Average, 1)
        $lRes[$tgt] = @{ ping=$pOk; avg_latency_ms=$avgL }
        if ($avgL -gt $mc.network_latency_threshold_ms) { $errors += "网络延迟到 $tgt 为 ${avgL}ms"; Log-Warn "  $tgt: 延迟 ${avgL}ms (高)" }
        else { Log-Success "  $tgt: 延迟 ${avgL}ms (正常)" }
    } catch { $lRes[$tgt] = @{ ping=$false; avg_latency_ms=$null }; $errors += "无法连接到 $tgt"; Log-Error "  $tgt: 连接失败" }
}
$results['"'"'Network'"'"'] = $lRes

Log-Info '"'"'检查关键目录...'"'"'
$nDir = Join-Path $ProjectRoot $config.project.notes_dir
$sDir = Join-Path $ProjectRoot $config.project.scripts_dir
$aDir = Join-Path $ProjectRoot '"'"'.claude\agents'"'"'
foreach ($item in @(@('"'"'notes'"'"',$nDir),@('"'"'scripts'"'"',$sDir),@('"'"'agents'"'"',$aDir))) {
    if (Test-Path $item[1]) { $fc=(Get-ChildItem $item[1] -File -Recurse -ErrorAction SilentlyContinue).Count; Log-Info "  $($item[0]): 存在 ($fc 个文件)" }
    else { Log-Warn "  $($item[0]): 不存在"; $errors += "关键目录缺失: $($item[0])" }
}

$ts = Get-Date -Format '"'"'yyyy-MM-dd HH:mm:ss'"'"'
$md = @{ timestamp=$ts; status=if ($errors.Count -gt 0) { '"'"'warning'"'"' } else { '"'"'healthy'"'"' }; errors=$errors; results=$results }
if (-not (Test-Path $logDir)) { New-Item -ItemType Directory -Path $logDir -Force | Out-Null }
$md | ConvertTo-Json -Depth 5 | Out-File -FilePath $metricsFile -Encoding UTF8 -Force

Log-Info '"'"'=========================================='
if ($errors.Count -eq 0) { Log-Success '"'"'所有检查项正常'"'"' }
else { Log-Warn "发现 $($errors.Count) 个问题:"; foreach ($e in $errors) { Log-Error "  - $e" } }

$alertLog = Join-Path $logDir '"'"'alerts.log'"'"'
if ($errors.Count -gt 0) { foreach ($e in $errors) { "$ts [ALERT] $e" | Out-File -FilePath $alertLog -Append -Encoding UTF8 } }

Log-Success "指标数据已保存到: $metricsFile"
Log-Info '"'"'=========================================='
'''

(base / 'health-monitor.ps1').write_text(health, encoding='utf-8')
print('OK: health-monitor.ps1')
