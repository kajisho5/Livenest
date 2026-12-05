# Windows で値を書く・権限つきの部分の検証（イシュー #10）。
# GitHub Actions の Windows（使い捨ての環境）で動かす。手元のPCでは動かさないこと。
# 自動で変える全項目を、変える → 確かめる → 戻すの順で回す。決まりに合わない計画が拒まれること、
# 権限の確認を断られたときに何も変わらないことも確かめる。
# ふつうの利用者を1人作り、終わりに消す。始める前の値に戻してから終わる。
param(
  [Parameter(Mandatory = $true)][string]$BinDir
)
$ErrorActionPreference = 'Stop'

$InstallDir = Join-Path $env:ProgramFiles 'LivenestVerifyWrite'
$Helper     = Join-Path $InstallDir 'livenest-helper.exe'
$Tool       = Join-Path $InstallDir 'try_write.exe'
$OutDir     = 'C:\lnwrite-out'
$RecordDir  = Join-Path $env:ProgramData 'Livenest'
$Record     = Join-Path $RecordDir 'changes.jsonl'
$UserRecord = Join-Path $OutDir 'user-changes.jsonl'
$PolicyKey  = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System'
$StdUser    = 'lnwrite'
$Failures   = New-Object System.Collections.Generic.List[string]
$script:StdRun = 0
$script:Mechanism = $null

$PLAN    = 'win.power.plan-high-performance'
$SLEEP   = 'win.power.sleep-never-ac'
$DISPLAY = 'win.power.display-never-off-ac'
$DISK    = 'win.power.disk-never-off-ac'
$USB     = 'win.power.usb-selective-suspend'
$FAST    = 'win.power.fast-startup-off'
$SAVER   = 'win.screen.screen-saver-off'
$SPOOLER = 'win.service.print-spooler-off'
$SEARCH  = 'win.service.search-indexing-off'
$DIAG    = 'win.service.telemetry-off'
# サービスの項目と、サービスの名前（定義の read.name）
$Services = @{ $SPOOLER = 'Spooler'; $SEARCH = 'WSearch'; $DIAG = 'DiagTrack' }
$ServiceNames = @{ 'automatic' = 'auto'; 'automatic-delayed' = 'delayed-auto'; 'manual' = 'demand'; 'disabled' = 'disabled' }
$Machine = @($PLAN, $SLEEP, $DISPLAY, $DISK, $USB, $FAST, $SPOOLER, $SEARCH, $DIAG)
$HIGH     = '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c'
$BALANCED = '381b4222-f694-41f0-9685-ff5bb260df2e'
# 電源の設定の場所（定義の read.subgroup・read.setting）と、配信向けでない値（準備に使う）
$PowerSettings = @{
  $SLEEP   = @{ Sub = '238c9fa8-0aad-41ed-83f4-97be242c8f20'; Set = '29f6c1db-86da-48c5-9fdb-f2b67b1f44da'; Other = 1800 }
  $DISPLAY = @{ Sub = '7516b95f-f776-4464-8c53-06167f40cc99'; Set = '3c0bc021-c8a8-4e07-a973-6b14cbcb2b7e'; Other = 600 }
  $DISK    = @{ Sub = '0012ee47-9041-4b5d-9b77-535fba8b1442'; Set = '6738e2c4-e8a5-4a42-b16a-e040e769756e'; Other = 1200 }
  $USB     = @{ Sub = '2a737441-1930-4402-8d77-b2bebba308a3'; Set = '48e6b7a6-50f5-4782-a5d4-53bb8f07e226'; Other = 1 }
}
$FastKey = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Power'

function Section([string]$t) { Write-Host ''; Write-Host "===== $t =====" }
function Check([string]$name, [bool]$cond) {
  if ($cond) { Write-Host "PASS  $name" } else { Write-Host "FAIL  $name"; $Failures.Add($name) }
}
function Show([string]$cmd) { Write-Host "> $cmd" }
function Tool { $out = (& $Tool @args 2>&1 | Out-String).Trim(); $script:ToolCode = $LASTEXITCODE; return $out }
function ReadAll([string[]]$ids) { Tool read @ids }
function ValueOf([string]$id) {
  $line = (Tool read $id)
  if ($line -match '= Value\((.*)\)$') { return $Matches[1] } else { return $line }
}
function RecordHash { if (Test-Path $Record) { (Get-FileHash $Record -Algorithm SHA256).Hash } else { 'absent' } }
function Launch([string]$plan, [string]$sha = $null) {
  $a = @('launch', $Helper, $plan); if ($sha) { $a += $sha }
  Show "try_write $($a -join ' ')"
  $out = Tool @a; $code = $script:ToolCode
  Write-Host $out
  return $code
}
function Plan([string[]]$a) { Show "try_write plan $($a -join ' ')"; Write-Host (Tool plan @a) }

# 準備：配信向けの値になっている項目は変えることを確かめられないので、先に配信向けでない値にする（Livenest の外で行う）。
function Set-PowerValue([string]$id, [int]$value) {
  $s = $PowerSettings[$id]
  Show "powercfg /setacvalueindex SCHEME_CURRENT $($s.Sub) $($s.Set) $value"
  & powercfg.exe /setacvalueindex SCHEME_CURRENT $s.Sub $s.Set $value
  & powercfg.exe /setactive SCHEME_CURRENT
}
Add-Type -Namespace Lnw -Name Spi -MemberDefinition @'
[DllImport("user32.dll", SetLastError = true)]
public static extern bool SystemParametersInfo(uint action, uint param, System.IntPtr pv, uint flags);
[DllImport("user32.dll", SetLastError = true)]
public static extern bool SystemParametersInfo(uint action, uint param, ref int pv, uint flags);
'@
function Set-Saver([bool]$on) {
  Show "SystemParametersInfo(SPI_SETSCREENSAVEACTIVE, $([int]$on), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)"
  [void][Lnw.Spi]::SystemParametersInfo(0x11, [uint32]$on, [IntPtr]::Zero, 3)
}
function Get-SaverTimeout { $t = 0; [void][Lnw.Spi]::SystemParametersInfo(0x0E, 0, [ref]$t, 0); return $t }
function Set-SaverTimeout([int]$seconds) {
  Show "SystemParametersInfo(SPI_SETSCREENSAVETIMEOUT, $seconds, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)"
  [void][Lnw.Spi]::SystemParametersInfo(0x0F, [uint32]$seconds, [IntPtr]::Zero, 3)
}
# スクリーン セーバーが選ばれていない PC では、有効にしても SPI_GETSCREENSAVEACTIVE は False のままで、
# 変わったことを確かめられない（M0 の記録 docs/verification/windows-items.md）。確認の間だけ、
# Windows に入っているスクリーン セーバーを選び、時間を 600 秒にする。終わったら元に戻す。
$DesktopKey = 'HKCU:\Control Panel\Desktop'
$script:SaverFixture = $null
function Enter-SaverFixture {
  $state = @{ Scr = (Get-ItemProperty -Path $DesktopKey -Name 'SCRNSAVE.EXE' -ErrorAction SilentlyContinue).'SCRNSAVE.EXE'; Timeout = (Get-SaverTimeout) }
  Write-Host "(as found: SCRNSAVE.EXE=$(if ($state.Scr) { $state.Scr } else { 'absent' }), time-out=$($state.Timeout) seconds)"
  if (-not $state.Scr) {
    $scr = Join-Path $env:SystemRoot 'System32\scrnsave.scr'
    Show "(test setup) select $scr"
    Set-ItemProperty -Path $DesktopKey -Name 'SCRNSAVE.EXE' -Value $scr -Type String
  }
  if ($state.Timeout -eq 0) { Set-SaverTimeout 600 }
  $script:SaverFixture = $state
}
function Exit-SaverFixture {
  $state = $script:SaverFixture
  if (-not $state) { return }
  if ($state.Timeout -eq 0) { Set-SaverTimeout 0 }
  if (-not $state.Scr) { Remove-ItemProperty -Path $DesktopKey -Name 'SCRNSAVE.EXE' -ErrorAction Continue }
  $script:SaverFixture = $null
  Write-Host '(test setup removed)'
}

# ふつうの利用者として、1行のコマンドを動かす（M0 の検証と同じ方法）。
function Invoke-Std([string]$commandLine, [int]$timeoutSec = 90, [string]$mechanism = $script:Mechanism) {
  $script:StdRun++
  $base = Join-Path $OutDir ('std-{0:d2}' -f $script:StdRun)
  $cmdFile = "$base.cmd"
  Set-Content -Path $cmdFile -Encoding ascii -Value @(
    '@echo off',
    ">`"$base.out`" 2>`"$base.err`" $commandLine",
    ">`"$base.code`" echo %errorlevel%"
  )
  $cmdExe = Join-Path $env:SystemRoot 'System32\cmd.exe'
  $timedOut = $false
  if ($mechanism -eq 'start-process') {
    $p = Start-Process -FilePath $cmdExe -ArgumentList "/c `"$cmdFile`"" -Credential $script:Cred -WorkingDirectory $OutDir -PassThru
    if (-not $p.WaitForExit($timeoutSec * 1000)) { $timedOut = $true; & taskkill.exe /F /T /PID $p.Id 2>&1 | Out-Null }
  } elseif ($mechanism -eq 'scheduled-task') {
    $tn = "lnwrite-$($script:StdRun)"
    $action = New-ScheduledTaskAction -Execute $cmdExe -Argument "/c `"$cmdFile`""
    Register-ScheduledTask -TaskName $tn -Action $action -User $StdUser -Password $script:StdPass -RunLevel Limited -Force | Out-Null
    Start-ScheduledTask -TaskName $tn
    $deadline = (Get-Date).AddSeconds($timeoutSec)
    while (-not (Test-Path "$base.code") -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 500 }
    if (-not (Test-Path "$base.code")) { $timedOut = $true; Stop-ScheduledTask -TaskName $tn }
    Unregister-ScheduledTask -TaskName $tn -Confirm:$false
  } else { throw 'no way to run as the standard user' }
  $out = ''
  if (Test-Path "$base.out") { $out += (Get-Content "$base.out" -Raw) }
  if (Test-Path "$base.err") { $out += (Get-Content "$base.err" -Raw) }
  $code = if (Test-Path "$base.code") { [int]((Get-Content "$base.code" -Raw).Trim()) } else { $null }
  return [pscustomobject]@{ Code = $code; Out = "$out".Trim(); TimedOut = $timedOut }
}
function Run-Std([string]$commandLine, [int]$timeoutSec = 90) {
  Show "(as $StdUser) $commandLine"
  $r = Invoke-Std $commandLine $timeoutSec
  if ($r.Out) { Write-Host $r.Out }
  if ($r.TimedOut) { Write-Host "(timed out after $timeoutSec s and was stopped)" }
  Write-Host "exit = $($r.Code)"
  return $r
}

$Original = @{}
try {
  Section '0. Environment'
  Write-Host ((Get-CimInstance Win32_OperatingSystem | ForEach-Object { "$($_.Caption) $($_.Version) $($_.OSArchitecture)" }))
  $pol = Get-ItemProperty $PolicyKey
  foreach ($n in 'EnableLUA', 'ConsentPromptBehaviorAdmin', 'ConsentPromptBehaviorUser') {
    Write-Host ("{0} = {1}" -f $n, $(if ($null -eq $pol.$n) { '(not set)' } else { $pol.$n }))
  }
  Check 'the record folder does not exist yet' (-not (Test-Path $RecordDir))

  Section '1. Install the helper where only administrators can write'
  New-Item -ItemType Directory -Force -Path $InstallDir, $OutDir | Out-Null
  Copy-Item (Join-Path $BinDir 'livenest-helper.exe'), (Join-Path $BinDir 'examples\try_write.exe') $InstallDir -Force
  $txt = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($Helper))
  $m = [regex]::Match($txt, '<requestedExecutionLevel[^>]*>')
  Write-Host "livenest-helper.exe: $($m.Value)"
  Check 'the helper manifest says requireAdministrator' ($m.Value -match "level='requireAdministrator'")

  Section '2. Values before anything is done'
  Show "try_write read $($Machine -join ' ') $SAVER"
  Write-Host (ReadAll ($Machine + $SAVER))
  foreach ($id in $Machine + $SAVER) { $Original[$id] = ValueOf $id }

  Section '3. Create a standard (non-administrator) user'
  $script:StdPass = 'Lw!' + [guid]::NewGuid().ToString('N').Substring(0, 20) + 'aZ9'
  Write-Host "::add-mask::$($script:StdPass)"
  & net.exe user $StdUser $script:StdPass /add /y | Out-Null
  if ($LASTEXITCODE -ne 0) { throw 'could not create the user' }
  $script:Cred = New-Object System.Management.Automation.PSCredential("$env:COMPUTERNAME\$StdUser", (ConvertTo-SecureString $script:StdPass -AsPlainText -Force))
  & icacls.exe $OutDir /grant "${StdUser}:(OI)(CI)M" | Out-Null
  foreach ($m in 'start-process', 'scheduled-task') {
    try {
      $probe = Invoke-Std 'whoami' 60 $m
      if ($probe.Code -eq 0 -and $probe.Out -match $StdUser) { $script:Mechanism = $m; break }
    } catch { Write-Host "probe via ${m} failed: $($_.Exception.Message)" }
  }
  Check 'a process can be started as the standard user' ($null -ne $script:Mechanism)

  Section '4. A standard user created the record folder first'
  $before = ReadAll $Machine
  $r = Run-Std "cmd /c mkdir `"$RecordDir`""
  Write-Host "owner = $((Get-Acl $RecordDir).Owner)"
  Plan @("$OutDir\squat.json", 'ci-squat', 'change', $SLEEP)
  $code = Launch "$OutDir\squat.json"
  Check 'the helper does not use a record folder it did not create safely (exit 16)' ($code -eq 16)
  Check '  nothing was changed' ((ReadAll $Machine) -eq $before)
  Check '  no record was written' (-not (Test-Path $Record))
  Remove-Item -Recurse -Force $RecordDir

  Section '5. Power plan: change, check, put back'
  if ($Original[$PLAN] -match $HIGH) {
    Write-Host 'The High performance plan is already active. To see a change, make Balanced active first (outside Livenest):'
    Show "powercfg /setactive $BALANCED"; & powercfg.exe /setactive $BALANCED
  }
  $planBefore = ValueOf $PLAN
  Write-Host "$PLAN = $planBefore"
  Plan @("$OutDir\plan-change.json", 'ci-plan-change', 'change', $PLAN)
  $code = Launch "$OutDir\plan-change.json"
  $after = ValueOf $PLAN; Write-Host "$PLAN = $after"
  Check 'changed: the High performance plan is active (exit 0)' ($code -eq 0 -and $after -match $HIGH)
  Plan @("$OutDir\plan-revert.json", 'ci-plan-revert', 'revert', 'ci-plan-change', $PLAN)
  $code = Launch "$OutDir\plan-revert.json"
  $back = ValueOf $PLAN; Write-Host "$PLAN = $back"
  Check 'put back: the plan that was active before (exit 0)' ($code -eq 0 -and $back -eq $planBefore)

  Section '6. Power settings and fast startup: change, check, put back'
  foreach ($id in $PowerSettings.Keys) {
    if ((ValueOf $id) -eq 'Number(0)') {
      Write-Host "$id is already 0. To see a change, set it to $($PowerSettings[$id].Other) first (outside Livenest):"
      Set-PowerValue $id $PowerSettings[$id].Other
    }
  }
  if ((ValueOf $FAST) -eq 'Number(0)') {
    Write-Host "$FAST is already 0. To see a change, set it to 1 first (outside Livenest):"
    Show "Set-ItemProperty '$FastKey' HiberbootEnabled 1"; Set-ItemProperty -Path $FastKey -Name HiberbootEnabled -Value 1 -Type DWord
  }
  $five = @($SLEEP, $DISPLAY, $DISK, $USB, $FAST)
  $before = ReadAll $five; Write-Host $before
  Plan (@("$OutDir\five-change.json", 'ci-five-change', 'change') + $five)
  $code = Launch "$OutDir\five-change.json"
  $after = ReadAll $five; Write-Host $after
  Check 'changed: all five are 0 (exit 0)' ($code -eq 0 -and (($five | Where-Object { (ValueOf $_) -ne 'Number(0)' }).Count -eq 0))
  Plan (@("$OutDir\five-revert.json", 'ci-five-revert', 'revert', 'ci-five-change') + $five)
  $code = Launch "$OutDir\five-revert.json"
  $back = ReadAll $five; Write-Host $back
  Check 'put back: all five are what they were before (exit 0)' ($code -eq 0 -and $back -eq $before)

  Section '6b. Services: change the start type, check, put back'
  # サービスがこのPCにないときは「当てはまらない」で、変えるものがない。あるものだけで回す
  $svc = @($Services.Keys | Where-Object { (ValueOf $_) -match '^String' })
  Write-Host "services on this PC: $($svc -join ' ')"
  Check 'the Print Spooler service is read' ($svc -contains $SPOOLER)
  foreach ($id in $svc) {
    if ((ValueOf $id) -eq 'String("disabled")') {
      Write-Host "$id is already disabled. To see a change, set it to manual first (outside Livenest):"
      Show "sc.exe config $($Services[$id]) start= demand"; & sc.exe config $Services[$id] start= demand | Out-Null
    }
  }
  $before = ReadAll $svc; Write-Host $before
  Plan (@("$OutDir\svc-change.json", 'ci-svc-change', 'change') + $svc)
  $code = Launch "$OutDir\svc-change.json"
  $after = ReadAll $svc; Write-Host $after
  Check 'changed: the services are disabled (exit 0)' ($code -eq 0 -and (($svc | Where-Object { (ValueOf $_) -ne 'String("disabled")' }).Count -eq 0))
  foreach ($id in $svc) { Show "sc.exe qc $($Services[$id])"; & sc.exe qc $Services[$id] | Select-String 'START_TYPE' | ForEach-Object { Write-Host $_ } }
  Plan (@("$OutDir\svc-revert.json", 'ci-svc-revert', 'revert', 'ci-svc-change') + $svc)
  $code = Launch "$OutDir\svc-revert.json"
  $back = ReadAll $svc; Write-Host $back
  Check 'put back: the start types are what they were before (exit 0)' ($code -eq 0 -and $back -eq $before)

  Section '7. Screen saver (each user): changed without administrator rights'
  Enter-SaverFixture
  if ((ValueOf $SAVER) -eq 'Bool(false)') {
    Write-Host "$SAVER is already off. To see a change, turn it on first (outside Livenest):"
    Set-Saver $true
  }
  $before = ValueOf $SAVER; Write-Host "$SAVER = $before"
  Show "try_write user-change $UserRecord ci-saver-change $SAVER"
  $out = Tool user-change $UserRecord ci-saver-change $SAVER; $code = $script:ToolCode; Write-Host $out
  $after = ValueOf $SAVER; Write-Host "$SAVER = $after"
  Check 'changed: the screen saver is off' ($code -eq 0 -and $after -eq 'Bool(false)')
  Show "try_write user-revert $UserRecord ci-saver-revert ci-saver-change"
  $out = Tool user-revert $UserRecord ci-saver-revert ci-saver-change; $code = $script:ToolCode; Write-Host $out
  $back = ValueOf $SAVER; Write-Host "$SAVER = $back"
  Check 'put back: the screen saver is as before' ($code -eq 0 -and $back -eq $before)
  Show "type `"$UserRecord`""
  if (Test-Path $UserRecord) { Get-Content $UserRecord | ForEach-Object { Write-Host $_ } } else { Write-Host '(no record)' }

  Section '8. Plans the helper must refuse'
  $cases = @(
    @{ Name = 'an item that is not in the definitions'; Expect = 14
       Json = "{`"action`":`"change`",`"schema`":1,`"session`":`"ci-bad-1`",`"items`":[{`"item`":`"$SLEEP`",`"value`":0},{`"item`":`"win.startup.anything`",`"value`":1}]}" },
    @{ Name = 'a registry path and a command in the plan'; Expect = 13
       Json = "{`"action`":`"change`",`"schema`":1,`"session`":`"ci-bad-2`",`"items`":[{`"item`":`"$FAST`",`"value`":0,`"key`":`"HKLM\\SOFTWARE\\X`",`"command`":`"reg add`"}]}" },
    @{ Name = 'a value the definition does not allow'; Expect = 15
       Json = "{`"action`":`"change`",`"schema`":1,`"session`":`"ci-bad-3`",`"items`":[{`"item`":`"$SLEEP`",`"value`":7}]}" },
    @{ Name = 'an item that belongs to each user'; Expect = 18
       Json = "{`"action`":`"change`",`"schema`":1,`"session`":`"ci-bad-4`",`"items`":[{`"item`":`"$SAVER`",`"value`":false}]}" },
    @{ Name = 'an item that is changed by hand'; Expect = 18
       Json = "{`"action`":`"change`",`"schema`":1,`"session`":`"ci-bad-5`",`"items`":[{`"item`":`"win.startup.automatic-sign-in`",`"value`":`"1`"}]}" },
    @{ Name = 'a value to put back, written in the plan'; Expect = 13
       Json = "{`"action`":`"revert`",`"schema`":1,`"session`":`"ci-bad-6`",`"reverts`":`"ci-five-change`",`"items`":[{`"item`":`"$SLEEP`",`"value`":1}]}" },
    @{ Name = 'a different schema number'; Expect = 13
       Json = "{`"action`":`"change`",`"schema`":2,`"session`":`"ci-bad-7`",`"items`":[{`"item`":`"$SLEEP`",`"value`":0}]}" },
    @{ Name = 'a revert of a session that is not in the record'; Expect = 17
       Json = "{`"action`":`"revert`",`"schema`":1,`"session`":`"ci-bad-8`",`"reverts`":`"ci-nothing`",`"items`":[{`"item`":`"$SLEEP`"}]}" }
  )
  $i = 0
  foreach ($c in $cases) {
    $i++
    $file = "$OutDir\bad-$i.json"
    Write-Host "--- $($c.Name)"
    Write-Host (Tool raw $file $c.Json)
    $valuesBefore = ReadAll $Machine; $hashBefore = RecordHash
    $code = Launch $file
    Check "refused: $($c.Name) (exit $($c.Expect))" ($code -eq $c.Expect)
    Check '  settings unchanged' ((ReadAll $Machine) -eq $valuesBefore)
    Check '  record unchanged' ((RecordHash) -eq $hashBefore)
  }
  Write-Host '--- the plan file was swapped after its SHA-256 was taken'
  Plan @("$OutDir\swap-a.json", 'ci-swap', 'change', $SLEEP)
  $shaA = (Get-FileHash "$OutDir\swap-a.json" -Algorithm SHA256).Hash.ToLower()
  Plan @("$OutDir\swap-a.json", 'ci-swap', 'change', $DISPLAY)
  $valuesBefore = ReadAll $Machine; $hashBefore = RecordHash
  $code = Launch "$OutDir\swap-a.json" $shaA
  Check 'refused: the plan does not match its SHA-256 (exit 12)' ($code -eq 12)
  Check '  settings unchanged' ((ReadAll $Machine) -eq $valuesBefore)
  Check '  record unchanged' ((RecordHash) -eq $hashBefore)
  Write-Host '--- wrong arguments'
  Show 'livenest-helper --plan x (run directly by this elevated job)'
  $p = Start-Process -FilePath $Helper -ArgumentList '--plan', 'x' -PassThru -Wait -WindowStyle Hidden
  Check "refused: bad arguments (exit 10, got $($p.ExitCode))" ($p.ExitCode -eq 10)

  Section '9. Someone changed the value by hand before it is put back'
  if ((ValueOf $SLEEP) -eq 'Number(0)') { Set-PowerValue $SLEEP 1800 }
  $sleepBefore = ValueOf $SLEEP
  Plan @("$OutDir\c-change.json", 'ci-conflict-change', 'change', $SLEEP)
  $code = Launch "$OutDir\c-change.json"
  Check 'changed (exit 0)' ($code -eq 0 -and (ValueOf $SLEEP) -eq 'Number(0)')
  Write-Host 'Change it by hand to 3600 (outside Livenest):'
  Set-PowerValue $SLEEP 3600
  Plan @("$OutDir\c-revert-1.json", 'ci-conflict-revert-1', 'revert', 'ci-conflict-change', $SLEEP)
  $code = Launch "$OutDir\c-revert-1.json"
  Check 'not put back without the user confirming (exit 20), still 3600' ($code -eq 20 -and (ValueOf $SLEEP) -eq 'Number(3600)')
  Plan @("$OutDir\c-revert-2.json", 'ci-conflict-revert-2', 'revert', 'ci-conflict-change', "$SLEEP=60")
  $code = Launch "$OutDir\c-revert-2.json"
  Check 'not put back when the value is not the one the user saw (exit 20), still 3600' ($code -eq 20 -and (ValueOf $SLEEP) -eq 'Number(3600)')
  Plan @("$OutDir\c-revert-3.json", 'ci-conflict-revert-3', 'revert', 'ci-conflict-change', "$SLEEP=3600")
  $code = Launch "$OutDir\c-revert-3.json"
  Check 'put back after the user confirmed the value they saw (exit 0)' ($code -eq 0 -and (ValueOf $SLEEP) -eq $sleepBefore)

  Section '10. A standard user asks for elevation and the system denies it'
  Write-Host 'No one can answer a prompt on this runner. The documented policy "Automatically deny elevation requests"'
  Write-Host '(ConsentPromptBehaviorUser = 0) is set for this step only. This is a denial by policy, not a person pressing No.'
  Plan @("$OutDir\denied.json", 'ci-denied', 'change', $SLEEP, $DISPLAY)
  $valuesBefore = ReadAll $Machine; $hashBefore = RecordHash
  $origUser = (Get-ItemProperty $PolicyKey).ConsentPromptBehaviorUser
  Set-ItemProperty -Path $PolicyKey -Name ConsentPromptBehaviorUser -Value 0 -Type DWord
  try {
    $r = Run-Std "`"$Tool`" launch `"$Helper`" `"$OutDir\denied.json`"" 150
  } finally {
    if ($null -eq $origUser) { Remove-ItemProperty -Path $PolicyKey -Name ConsentPromptBehaviorUser }
    else { Set-ItemProperty -Path $PolicyKey -Name ConsentPromptBehaviorUser -Value $origUser -Type DWord }
  }
  Check 'elevation was denied and the helper did not start (exit 30)' ($r.Code -eq 30 -and -not $r.TimedOut)
  Check '  settings unchanged' ((ReadAll $Machine) -eq $valuesBefore)
  Check '  record unchanged' ((RecordHash) -eq $hashBefore)

  Section '11. The record'
  $sddl = (Get-Acl $RecordDir).GetSecurityDescriptorSddlForm('Owner,Access')
  Write-Host "SDDL = $sddl"
  Check 'record folder: owner Administrators, inheritance off, Users read only' ($sddl -in @('O:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)', 'O:BAD:PAI(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)'))
  Show "type `"$Record`""
  Get-Content $Record | ForEach-Object { Write-Host $_ }
}
finally {
  Section 'Cleanup: back to the values from step 2'
  try {
    if ($Original[$PLAN] -match '"([0-9a-f-]{36})"') { & powercfg.exe /setactive $Matches[1] }
    foreach ($id in $PowerSettings.Keys) { if ($Original[$id] -match 'Number\((\d+)\)') { Set-PowerValue $id ([int]$Matches[1]) } }
    if ($Original[$FAST] -match 'Number\((\d+)\)') { Set-ItemProperty -Path $FastKey -Name HiberbootEnabled -Value ([int]$Matches[1]) -Type DWord }
    foreach ($id in $Services.Keys) {
      if ($Original[$id] -match 'String\("([a-z-]+)"\)') {
        $start = $ServiceNames[$Matches[1]]
        Show "sc.exe config $($Services[$id]) start= $start"; & sc.exe config $Services[$id] start= $start | Out-Null
      }
    }
    if ($Original[$SAVER] -match 'Bool\((true|false)\)') { Set-Saver ($Matches[1] -eq 'true') }
    Exit-SaverFixture
    Write-Host (ReadAll ($Machine + $SAVER))
    $now = @{}; foreach ($id in $Machine + $SAVER) { $now[$id] = ValueOf $id }
    Check 'every value is what it was in step 2' ((@($Machine + $SAVER) | Where-Object { $now[$_] -ne $Original[$_] }).Count -eq 0)
  } catch { Write-Host "restoring failed: $($_.Exception.Message)"; $Failures.Add('restore') }
  & net.exe user $StdUser /delete 2>&1 | Out-Null
  foreach ($p in $RecordDir, $InstallDir, $OutDir) { if (Test-Path $p) { Remove-Item -Recurse -Force $p -ErrorAction Continue } }
  Write-Host 'removed the test user and the test folders'
}

Section 'Result'
if ($Failures.Count -gt 0) {
  Write-Host "$($Failures.Count) check(s) FAILED:"
  $Failures | ForEach-Object { Write-Host "  - $_" }
  exit 1
}
Write-Host 'all checks passed'
exit 0
