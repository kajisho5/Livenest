# Livenest 検証用：管理者ではないユーザーとして動く側。standard-user.ps1 から呼ばれる。
#   1. 項目をすべて読む（verify-items.ps1 -Mode read）
#   2. 管理者の権限なしで変えられるかを、種類ごとに1つずつ試す。試したものは、その場で元に戻す。
param(
    [Parameter(Mandatory = $true)][string]$ItemsDir,
    [Parameter(Mandatory = $true)][string]$OutFile
)
$ErrorActionPreference = 'Continue'
& {
    . (Join-Path $PSScriptRoot 'native.ps1')
    Write-Host '--- 1. read every item as a standard user ---'
    & (Join-Path $PSScriptRoot 'verify-items.ps1') -ItemsDir $ItemsDir -Mode read
    Write-Host "(verify-items.ps1 exit code $LASTEXITCODE)"

    function Try-Cli([string]$Exe, [string[]]$Arguments) {
        Write-Host ("  > $Exe " + ($Arguments -join ' '))
        $out = & $Exe @Arguments 2>&1 | Out-String
        foreach ($line in ($out -split "`r?`n")) { if ($line.Trim()) { Write-Host ("    " + $line.TrimEnd()) } }
        Write-Host "    (exit code $LASTEXITCODE)"
    }

    Write-Host ''
    Write-Host '--- 2. can a standard user change each kind of setting? ---'
    $DiskSub = '0012ee47-9041-4b5d-9b77-535fba8b1442'
    $DiskSetting = '6738e2c4-e8a5-4a42-b16a-e040e769756e'

    Write-Host '[power setting in the active plan: disk idle timeout]'
    $x0 = Get-LnPowerAcIndex $DiskSub $DiskSetting
    Write-Host "  before -> rc=$($x0.rc) value=$($x0.value)"
    Try-Cli 'powercfg.exe' @('/setacvalueindex', 'SCHEME_CURRENT', $DiskSub, $DiskSetting, '1260')
    Try-Cli 'powercfg.exe' @('/setactive', 'SCHEME_CURRENT')
    $x = Get-LnPowerAcIndex $DiskSub $DiskSetting
    Write-Host "  after the attempt (wanted 1260) -> rc=$($x.rc) value=$($x.value)"
    Try-Cli 'powercfg.exe' @('/setacvalueindex', 'SCHEME_CURRENT', $DiskSub, $DiskSetting, "$($x0.value)")
    Try-Cli 'powercfg.exe' @('/setactive', 'SCHEME_CURRENT')
    $x = Get-LnPowerAcIndex $DiskSub $DiskSetting
    Write-Host "  at the end -> rc=$($x.rc) value=$($x.value) (was $($x0.value))"

    Write-Host '[active power plan]'
    $s0 = Get-LnActiveScheme
    $target = '381b4222-f694-41f0-9685-ff5bb260df2e'
    if ($s0 -eq $target) { $target = '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c' }
    Write-Host "  before -> $s0"
    Try-Cli 'powercfg.exe' @('/setactive', $target)
    Write-Host "  after the attempt (wanted $target) -> $(Get-LnActiveScheme)"
    Try-Cli 'powercfg.exe' @('/setactive', $s0)
    Write-Host "  at the end -> $(Get-LnActiveScheme) (was $s0)"

    Write-Host '[screen saver, for this user]'
    try {
        # このユーザーは作ったばかりで、スクリーンセーバーが始まるまでの時間が 0 秒。
        # 0 秒のままでは有効にならないので、確認の間だけ 600 秒にする（verify-items.ps1 の下ごしらえと同じ）。
        $t0 = Get-LnScreenSaveTimeout
        $a0 = Get-LnScreenSaveActive
        Write-Host "  before -> active=$a0 time-out=$t0 seconds"
        if ($t0 -eq 0) { Set-LnScreenSaveTimeout 600 }
        Set-LnScreenSaveActive $true
        Write-Host "  after turning on -> $(Get-LnScreenSaveActive)"
        Set-LnScreenSaveActive $false
        Write-Host "  after turning off -> $(Get-LnScreenSaveActive)"
        Set-LnScreenSaveActive $a0
        if ($t0 -eq 0) { Set-LnScreenSaveTimeout 0 }
        Write-Host "  at the end -> active=$(Get-LnScreenSaveActive) time-out=$(Get-LnScreenSaveTimeout) seconds (was active=$a0 time-out=$t0)"
    } catch { Write-Host "  FAILED: $($_.Exception.Message)" }

    Write-Host '[registry under HKLM: fast startup]'
    $key = 'HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power'
    Write-Host "  before -> $(Get-LnRegistryValue 'HKLM' 'SYSTEM\CurrentControlSet\Control\Session Manager\Power' 'LivenestVerifyProbe')"
    Try-Cli 'reg.exe' @('add', $key, '/v', 'LivenestVerifyProbe', '/t', 'REG_DWORD', '/d', '1', '/f')
    Write-Host "  after the attempt -> $(Get-LnRegistryValue 'HKLM' 'SYSTEM\CurrentControlSet\Control\Session Manager\Power' 'LivenestVerifyProbe')"

    Write-Host '[hibernation]'
    Write-Host "  before -> HiberFilePresent=$((Get-LnPowerCapabilities).HiberFilePresent)"
    Try-Cli 'powercfg.exe' @('/hibernate', 'off')
    Write-Host "  after the attempt -> HiberFilePresent=$((Get-LnPowerCapabilities).HiberFilePresent)"
} *>&1 | Out-File -LiteralPath $OutFile -Encoding utf8
