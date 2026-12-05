# Livenest 検証用：items/windows/*.json に書いた「読み方・変え方・戻し方」を、そのまま実際に動かす。
#
#   -Mode read   読むだけ。何も変えない。
#   -Mode full   読む → 変える → 読む → 戻す → 読む。使い捨ての環境（GitHub Actions）でだけ使う。
#
# 失敗をごまかさない。読めなかった、狙った値にならなかった、元に戻らなかった、のどれかがあれば終了コード 1。
param(
    [Parameter(Mandatory = $true)][string]$ItemsDir,
    [ValidateSet('read', 'full')][string]$Mode = 'read',
    [string]$ResultPath
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'native.ps1')

# 変える確認のとき、いまの値がすでに配信向けの値と同じ項目は、いったんこの値にしてから確かめる。
# （同じ値を書くだけでは、変わったことが確かめられないため）
$AltValues = @{
    'win.power.plan-high-performance' = '381b4222-f694-41f0-9685-ff5bb260df2e'   # バランス
    'win.power.sleep-never-ac'        = 1800
    'win.power.display-never-off-ac'  = 600
    'win.power.disk-never-off-ac'     = 1200
    'win.power.usb-selective-suspend' = 1
    'win.power.fast-startup-off'      = 1
    'win.screen.screen-saver-off'     = $true
    'win.service.print-spooler-off'   = 'manual'
    'win.service.search-indexing-off' = 'manual'
    'win.service.telemetry-off'       = 'manual'
}

# サービスの開始の種類（定義の名前）と、sc.exe config の start= の名前
$ScStart = @{ 'automatic' = 'auto'; 'automatic-delayed' = 'delayed-auto'; 'manual' = 'demand'; 'disabled' = 'disabled' }

function Show([string]$Text) { Write-Host $Text }

# スクリーンセーバーの確認のための下ごしらえ。
# GitHub Actions の環境は、スクリーンセーバーが1つも選ばれておらず、始まるまでの時間も 0 秒。
# この状態では、有効にしても SPI_GETSCREENSAVEACTIVE は False のままで、変わったことを確かめられない。
# そこで、確認の間だけ、Windows に入っているスクリーンセーバーを選び、時間を 600 秒にする。
#   - 選ぶ：公式の説明にある HKCU\Control Panel\Desktop の SCRNSAVE.EXE
#   - 時間：SystemParametersInfo の SPI_SETSCREENSAVETIMEOUT
# 終わったら必ず元に戻す。
function Enter-ScreenSaverFixture {
    $state = @{ scrChanged = $false; timeoutChanged = $false; timeoutBefore = (Get-LnScreenSaveTimeout) }
    $scrBefore = Get-LnRegistryValue 'HKCU' 'Control Panel\Desktop' 'SCRNSAVE.EXE'
    Show "  (as found: SCRNSAVE.EXE=$scrBefore, time-out=$($state.timeoutBefore) seconds)"
    if ($scrBefore -eq 'absent') {
        $scr = Join-Path $env:SystemRoot 'System32\scrnsave.scr'
        if (-not (Test-Path -LiteralPath $scr)) { throw "no screen saver is selected and $scr does not exist; cannot exercise the change here" }
        Show "  (test setup: select $scr for the duration of the check)"
        Set-ItemProperty -LiteralPath 'HKCU:\Control Panel\Desktop' -Name 'SCRNSAVE.EXE' -Value $scr -Type String
        $state.scrChanged = $true
    }
    if ($state.timeoutBefore -eq 0) {
        Show '  (test setup: set the screen saver time-out to 600 seconds for the duration of the check)'
        Set-LnScreenSaveTimeout 600
        $state.timeoutChanged = $true
    }
    return $state
}

function Exit-ScreenSaverFixture($State) {
    if (-not $State) { return }
    if ($State.timeoutChanged) { Set-LnScreenSaveTimeout $State.timeoutBefore }
    if ($State.scrChanged) { Remove-ItemProperty -LiteralPath 'HKCU:\Control Panel\Desktop' -Name 'SCRNSAVE.EXE' }
    if ($State.timeoutChanged -or $State.scrChanged) {
        Show "  (test setup removed: SCRNSAVE.EXE=$(Get-LnRegistryValue 'HKCU' 'Control Panel\Desktop' 'SCRNSAVE.EXE'), time-out=$(Get-LnScreenSaveTimeout) seconds)"
    }
}

function Invoke-Cli([string]$Exe, [string[]]$Arguments) {
    Show ("    > $Exe " + ($Arguments -join ' '))
    # Windows PowerShell 5.1 では、外のコマンドのエラー出力が例外になる。終了コードで判定するので、ここでは止めない。
    $ErrorActionPreference = 'Continue'
    $out = & $Exe @Arguments 2>&1 | Out-String
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    foreach ($line in ($out -split "`r?`n")) { if ($line.Trim()) { Show ("      " + $line.TrimEnd()) } }
    Show "      (exit code $code)"
    if ($code -ne 0) { throw "$Exe exited with code $code" }
}

# 読む。戻り値：@{ state = 'read' | 'not-applicable'; value = ...; detail = ... }
function Read-Item($Item) {
    $r = $Item.read
    switch ($r.kind) {
        'none' {
            # 手順だけの項目。値を読む方法がないので、読まない。「設定済み」とも出さない
            return @{ state = 'cannot-check'; value = $null; detail = 'steps-only item: there is no value to read' }
        }
        'display-scale' { return (Read-Each (Get-LnDisplayScales)) }
        'audio-endpoint-property' { return (Read-Each (Get-LnAudioEnhancements)) }
        'network-adapter-power' { return (Read-Each (Get-LnAdapterPowerSaving)) }
        'power-active-scheme' {
            return @{ state = 'read'; value = (Get-LnActiveScheme) }
        }
        'power-setting' {
            $x = Get-LnPowerAcIndex $r.subgroup $r.setting
            if ($x.rc -ne 0) {
                return @{ state = 'not-applicable'; value = $null; detail = "PowerReadACValueIndex returned error $($x.rc)" }
            }
            return @{ state = 'read'; value = [int64]$x.value }
        }
        'registry' {
            return @{ state = 'read'; value = (Get-LnRegistryValue $r.hive $r.key $r.name) }
        }
        'power-capability' {
            $caps = Get-LnPowerCapabilities
            return @{ state = 'read'; value = [bool]$caps[$r.field] }
        }
        'system-parameter' {
            if ($r.action -ne 'SPI_GETSCREENSAVEACTIVE') { throw "unsupported action $($r.action)" }
            return @{ state = 'read'; value = (Get-LnScreenSaveActive) }
        }
        'service' {
            # Livenest の読む口（QueryServiceConfigW）とは別の道（WMI の Win32_Service）で読み、答え合わせにする
            $svc = Get-CimInstance -ClassName Win32_Service -Filter "Name='$($r.name)'" -ErrorAction Stop
            if ($null -eq $svc) {
                return @{ state = 'not-applicable'; value = $null; detail = "the service $($r.name) is not on this machine" }
            }
            $value = switch ($svc.StartMode) {
                'Auto' { if ($svc.DelayedAutoStart) { 'automatic-delayed' } else { 'automatic' } }
                'Manual' { 'manual' }
                'Disabled' { 'disabled' }
                default { throw "unexpected StartMode $($svc.StartMode) for $($r.name)" }
            }
            return @{ state = 'read'; value = $value }
        }
        default { throw "unknown read kind: $($r.kind)" }
    }
}

# 機材ごとの項目の結果。機材が1つもなければ「当てはまらない」（「設定済み」とは出さない）
function Read-Each($Devices) {
    if (@($Devices).Count -eq 0) {
        return @{ state = 'not-applicable'; value = $null; detail = 'no device of this kind on this machine'; devices = @() }
    }
    return @{ state = 'read-each'; value = "$(@($Devices).Count) device(s)"; devices = @($Devices) }
}

# 値を書く。変えるときも戻すときも、同じ口を使う。
function Write-Item($Item, $Value) {
    $r = $Item.read
    switch ($Item.apply.kind) {
        'power-active-scheme' {
            Invoke-Cli 'powercfg.exe' @('/setactive', [string]$Value)
        }
        'power-setting' {
            Invoke-Cli 'powercfg.exe' @('/setacvalueindex', 'SCHEME_CURRENT', $r.subgroup, $r.setting, [string]$Value)
            Invoke-Cli 'powercfg.exe' @('/setactive', 'SCHEME_CURRENT')
        }
        'registry' {
            $path = "$($r.hive)\$($r.key)"
            if ($Value -is [string] -and $Value -eq 'absent') {
                Invoke-Cli 'reg.exe' @('delete', $path, '/v', $r.name, '/f')
            } else {
                Invoke-Cli 'reg.exe' @('add', $path, '/v', $r.name, '/t', $Item.apply.type, '/d', [string]$Value, '/f')
            }
        }
        'system-parameter' {
            Show "    > SystemParametersInfoW(SPI_SETSCREENSAVEACTIVE, $([bool]$Value), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)"
            Set-LnScreenSaveActive ([bool]$Value)
        }
        'service' {
            $start = $ScStart[[string]$Value]
            if ($null -eq $start) { throw "unknown service start type $Value" }
            Invoke-Cli 'sc.exe' @('config', $r.name, 'start=', $start)
        }
        default { throw "unknown apply kind: $($Item.apply.kind)" }
    }
}

function Same($A, $B) {
    if ($null -eq $A -or $null -eq $B) { return ($null -eq $A -and $null -eq $B) }
    return ([string]$A).ToLowerInvariant() -eq ([string]$B).ToLowerInvariant()
}

function Format-Read($R) {
    if ($R.state -eq 'not-applicable') { return "not applicable ($($R.detail))" }
    if ($R.state -eq 'cannot-check') { return "cannot check ($($R.detail))" }
    return "$($R.value)"
}

function Expect-Read($Item, $Expected, [string]$Label) {
    $now = Read-Item $Item
    Show "  $Label -> $(Format-Read $now)"
    if ($now.state -ne 'read' -or -not (Same $now.value $Expected)) {
        throw "$Label : expected '$Expected' but read '$(Format-Read $now)'"
    }
}

$osInfo = Get-CimInstance Win32_OperatingSystem
Show "OS: $($osInfo.Caption) $($osInfo.Version) (build $($osInfo.BuildNumber)), $env:PROCESSOR_ARCHITECTURE"
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$isAdmin = (New-Object Security.Principal.WindowsPrincipal $identity).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
Show "User: $($identity.Name)  administrator: $isAdmin"
Show "Mode: $Mode"
Show ''

$results = @()
$failed = $false
$files = Get-ChildItem -LiteralPath $ItemsDir -Filter '*.json' | Sort-Object Name
foreach ($file in $files) {
    $item = Get-Content -LiteralPath $file.FullName -Raw -Encoding UTF8 | ConvertFrom-Json
    $res = [ordered]@{ id = $item.id; read = $null; before = $null; change = 'not-run'; error = $null }
    Show "=== $($item.id) ==="
    try {
        if (-not $isAdmin -and $item.needs.admin.read -eq $true) {
            # 定義に「読むのに管理者の権限が要る」と書いてある項目は、権限がないときは読まない。
            # （権限なしで読むと、一部の機材しか返らないことがあった。欠けた一覧を「読めた」と出さない）
            $res.read = 'needs-administrator'
            $res.change = 'not-run'
            Show '  READ -> unknown: this item needs administrator rights to read, and this user is not an administrator (not read)'
            $results += [pscustomobject]$res
            Show ''
            continue
        }
        $before = Read-Item $item
        $res.read = $before.state
        $res.before = $before.value
        Show "  READ -> $(Format-Read $before)"
        if ($before.state -eq 'read-each') {
            foreach ($d in $before.devices) {
                if ($d.state -eq 'read') { Show "    device: $($d.label) | key=$($d.key) | value=$($d.value) $($d.detail)" }
                else { Show "    device: $($d.label) | key=$($d.key) | could not read ($($d.detail))" }
            }
        }
        $policy = $item.read.policy
        if ($policy -and $policy.kind -eq 'power-setting-access-check') {
            if ($item.read.kind -eq 'power-setting') { $rc = Test-LnPowerPolicy 0 $item.read.setting }
            else { $rc = Test-LnPowerPolicy 19 $null }
            Show "  POLICY (PowerSettingAccessCheck) -> $rc  (0 = not overridden by a group policy)"
        }
        if ($policy -and $policy.registry) {
            $pv = Get-LnRegistryValue $policy.registry.hive $policy.registry.key $policy.registry.name
            Show "  POLICY ($($policy.registry.hive)\$($policy.registry.key) : $($policy.registry.name)) -> $pv"
        }

        if ($Mode -eq 'read') {
            $res.change = 'skipped (read mode)'
        } elseif ($item.apply.kind -eq 'manual') {
            $res.change = 'manual item (nothing to change)'
            Show '  manual item: nothing is changed'
        } elseif ($before.state -eq 'read-each') {
            throw "item $($item.id) has an automatic apply for each device; this script cannot exercise that yet"
        } elseif ($before.state -ne 'read') {
            $res.change = 'not exercised (not applicable on this machine)'
            Show '  not applicable here: change and revert are NOT exercised'
        } else {
            $want = $item.want.value
            $fixture = $null
            try {
                if ($item.id -eq 'win.screen.screen-saver-off') {
                    $fixture = Enter-ScreenSaverFixture
                    $before = Read-Item $item
                    $res.before = $before.value
                    Show "  READ (with the test setup) -> $(Format-Read $before)"
                }
                if (Same $before.value $want) {
                    $alt = $AltValues[$item.id]
                    if ($null -eq $alt) { throw "no alternate value for $($item.id)" }
                    Show "  (current value already equals the wanted value; first set the alternate value $alt)"
                    Write-Item $item $alt
                    Expect-Read $item $alt 'READ after alternate'
                }
                Show "  APPLY (wanted value: $want)"
                Write-Item $item $want
                Expect-Read $item $want 'READ after apply'
                Show "  REVERT (previous value: $($before.value))"
                Write-Item $item $before.value
                Expect-Read $item $before.value 'READ after revert'
                $res.change = 'changed and reverted'
            } catch {
                # 途中で失敗しても、元の値に戻す努力はする。戻せたかどうかも出す。
                $res.change = 'FAILED'
                $res.error = $_.Exception.Message
                Show "  FAILED: $($_.Exception.Message)"
                try {
                    $now = Read-Item $item
                    if (-not (Same $now.value $before.value)) {
                        Show "  trying to restore the previous value ($($before.value))"
                        Write-Item $item $before.value
                    }
                    $now = Read-Item $item
                    Show "  READ at the end -> $(Format-Read $now)"
                } catch {
                    Show "  could not restore: $($_.Exception.Message)"
                }
                $failed = $true
            } finally {
                Exit-ScreenSaverFixture $fixture
            }
        }
    } catch {
        $res.error = $_.Exception.Message
        $res.read = 'FAILED'
        Show "  READ FAILED: $($_.Exception.Message)"
        $failed = $true
    }
    $results += [pscustomobject]$res
    Show ''
}

Show '=== summary ==='
foreach ($r in $results) {
    Show ("{0,-36} read={1,-15} before={2,-38} change={3}" -f $r.id, $r.read, $r.before, $r.change)
}
if ($ResultPath) {
    $results | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $ResultPath -Encoding UTF8
}
if ($failed) {
    Show 'RESULT: at least one step failed'
    exit 1
}
Show 'RESULT: all steps that were run succeeded'
exit 0
