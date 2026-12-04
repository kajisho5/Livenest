# 権限の求め方と、記録の置き場所の検証（イシュー #3）。
# GitHub Actions の windows-latest（使い捨ての環境）で動かす。手元のPCでは動かさないこと。
# ふつうの利用者を1人作り、テスト用のレジストリと %ProgramData%\Livenest を作って、終わりに消す。
param(
  [Parameter(Mandatory = $true)][string]$BinDir
)
$ErrorActionPreference = 'Stop'

$Here       = Split-Path -Parent $MyInvocation.MyCommand.Path
$Plans      = Join-Path $Here 'plans'
$InstallDir = Join-Path $env:ProgramFiles 'LivenestVerify'
$App        = Join-Path $InstallDir 'proto-app.exe'
$Helper     = Join-Path $InstallDir 'proto-helper.exe'
$OutDir     = 'C:\lnverify-out'
$RecordDir  = Join-Path $env:ProgramData 'Livenest'
$Record     = Join-Path $RecordDir 'changes.jsonl'
$RegKey     = 'HKLM:\SOFTWARE\LivenestVerify'
$PolicyKey  = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System'
$StdUser    = 'lnverify'
$Failures   = New-Object System.Collections.Generic.List[string]
$script:StdRun   = 0
$script:Mechanism = $null

function Section([string]$t) { Write-Host ''; Write-Host "===== $t =====" }
function Check([string]$name, [bool]$cond) {
  if ($cond) { Write-Host "PASS  $name" } else { Write-Host "FAIL  $name"; $Failures.Add($name) }
}
function Show([string]$cmd) { Write-Host "> $cmd" }
function RegState { (& $App read-reg 2>&1 | Out-String).Trim() }
function RecordHash { if (Test-Path $Record) { (Get-FileHash $Record -Algorithm SHA256).Hash } else { 'absent' } }

# 管理者（このジョブ）として、アプリの役から権限つきの部分を呼ぶ。
function Launch-AsAdmin([string]$plan, [string]$hashFrom = $null) {
  $a = @('launch', '--helper', $Helper, '--plan', $plan)
  if ($hashFrom) { $a += @('--hash-from', $hashFrom) }
  Show "proto-app $($a -join ' ')"
  $out = (& $App @a 2>&1 | Out-String).Trim()
  $code = $LASTEXITCODE
  Write-Host $out
  return $code
}

# ふつうの利用者として、1行のコマンドを動かす。出力と終了コードはファイルで受け取る。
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
    $p = Start-Process -FilePath $cmdExe -ArgumentList "/c `"$cmdFile`"" -Credential $script:Cred `
      -WorkingDirectory $OutDir -PassThru
    if (-not $p.WaitForExit($timeoutSec * 1000)) {
      $timedOut = $true
      & taskkill.exe /F /T /PID $p.Id 2>&1 | Out-Null
    }
  } elseif ($mechanism -eq 'scheduled-task') {
    $tn = "lnverify-$($script:StdRun)"
    $action = New-ScheduledTaskAction -Execute $cmdExe -Argument "/c `"$cmdFile`""
    Register-ScheduledTask -TaskName $tn -Action $action -User $StdUser -Password $script:StdPass -RunLevel Limited -Force | Out-Null
    Start-ScheduledTask -TaskName $tn
    $deadline = (Get-Date).AddSeconds($timeoutSec)
    while (-not (Test-Path "$base.code") -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 500 }
    if (-not (Test-Path "$base.code")) { $timedOut = $true; Stop-ScheduledTask -TaskName $tn }
    Unregister-ScheduledTask -TaskName $tn -Confirm:$false
  } else {
    throw "no way to run as the standard user"
  }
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

try {
  Section '0. Environment'
  Show 'OS'
  Write-Host ((Get-CimInstance Win32_OperatingSystem | ForEach-Object { "$($_.Caption) $($_.Version)" }))
  Show 'whoami /groups (Administrators and integrity level only)'
  & whoami.exe /groups | Select-String -Pattern 'BUILTIN\\Administrators|Mandatory Label' | ForEach-Object { Write-Host $_.Line.Trim() }
  Show 'UAC settings in the registry'
  $pol = Get-ItemProperty $PolicyKey
  foreach ($n in 'EnableLUA', 'ConsentPromptBehaviorAdmin', 'ConsentPromptBehaviorUser', 'PromptOnSecureDesktop') {
    Write-Host ("{0} = {1}" -f $n, $(if ($null -eq $pol.$n) { '(not set)' } else { $pol.$n }))
  }
  Show 'session'
  Write-Host "SessionId = $((Get-Process -Id $PID).SessionId), UserInteractive = $([Environment]::UserInteractive)"

  Section '1. Install the two programs where only administrators can write'
  New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
  Copy-Item (Join-Path $BinDir 'proto-app.exe'), (Join-Path $BinDir 'proto-helper.exe') $InstallDir -Force
  Show "icacls `"$InstallDir`""
  & icacls.exe $InstallDir | ForEach-Object { Write-Host $_ }
  Show 'proto-app whoami (this job)'
  $me = (& $App whoami 2>&1 | Out-String).Trim(); Write-Host $me
  Check 'this job is already elevated (so no UAC prompt can appear here)' ($me -match 'elevated = Ok\(\s*true')

  Section '2. Execution level embedded in each program'
  foreach ($exe in $App, $Helper) {
    $txt = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($exe))
    $m = [regex]::Match($txt, '<requestedExecutionLevel[^>]*>')
    Write-Host "$(Split-Path -Leaf $exe): $($m.Value)"
  }
  $helperTxt = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($Helper))
  $appTxt = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($App))
  Check 'helper manifest says requireAdministrator' ($helperTxt -match "<requestedExecutionLevel[^>]*level='requireAdministrator'")
  Check 'app manifest says asInvoker' ($appTxt -match "<requestedExecutionLevel[^>]*level='asInvoker'")

  Section '3. Create a standard (non-administrator) user'
  $script:StdPass = 'Lv!' + [guid]::NewGuid().ToString('N').Substring(0, 20) + 'aZ9'
  Write-Host "::add-mask::$($script:StdPass)"
  & net.exe user $StdUser $script:StdPass /add /y | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "could not create the user" }
  $script:Cred = New-Object System.Management.Automation.PSCredential("$env:COMPUTERNAME\$StdUser", (ConvertTo-SecureString $script:StdPass -AsPlainText -Force))
  Show "net localgroup Administrators (is $StdUser listed?)"
  $admins = (& net.exe localgroup Administrators | Out-String)
  Check "$StdUser is not in Administrators" (-not ($admins -match "(?m)^$StdUser\s*$"))
  New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
  & icacls.exe $OutDir /grant "${StdUser}:(OI)(CI)M" | Out-Null
  Copy-Item (Join-Path $Plans '*.json') $OutDir -Force

  foreach ($m in 'start-process', 'scheduled-task') {
    try {
      $probe = Invoke-Std 'whoami' 60 $m
      Write-Host "probe via ${m}: exit=$($probe.Code) out=$($probe.Out)"
      if ($probe.Code -eq 0 -and $probe.Out -match $StdUser) { $script:Mechanism = $m; break }
    } catch { Write-Host "probe via ${m} failed: $($_.Exception.Message)" }
  }
  Check 'a process can be started as the standard user' ($null -ne $script:Mechanism)
  if ($null -eq $script:Mechanism) { throw 'cannot continue without a standard-user process' }
  Write-Host "standard-user processes are started via: $($script:Mechanism)"
  $r = Run-Std "`"$App`" whoami"
  Check 'standard user process is not elevated' ($r.Out -match 'elevated = Ok\(\s*false')
  $r = Run-Std 'cmd /c "whoami /groups | findstr /C:"Mandatory Label" /C:"BUILTIN\Administrators""'
  Check 'standard user runs at medium integrity and has no Administrators group' ($r.Out -match 'Medium Mandatory Level' -and $r.Out -notmatch 'Administrators')

  Section '4. What a folder under ProgramData looks like when nothing special is done'
  $plain = Join-Path $env:ProgramData 'LivenestDefaultAcl'
  New-Item -ItemType Directory -Force -Path $plain | Out-Null
  Show "icacls `"$plain`""
  & icacls.exe $plain | ForEach-Object { Write-Host $_ }
  $r = Run-Std "cmd /c `"echo planted> `"$plain\planted.txt`"`""
  $planted = Test-Path (Join-Path $plain 'planted.txt')
  Write-Host "planted.txt exists = $planted"
  Check 'default access list lets a standard user create files there (so the default is not enough)' $planted
  Remove-Item -Recurse -Force $plain

  Section '5. A standard user creates the record folder first (squatting)'
  Check 'record folder does not exist yet' (-not (Test-Path $RecordDir))
  $r = Run-Std "cmd /c mkdir `"$RecordDir`""
  Check 'standard user could create %ProgramData%\Livenest' (Test-Path $RecordDir)
  Show "icacls `"$RecordDir`""
  & icacls.exe $RecordDir | ForEach-Object { Write-Host $_ }
  Write-Host "owner = $((Get-Acl $RecordDir).Owner)"
  $before = RegState
  $code = Launch-AsAdmin (Join-Path $Plans 'valid-apply.json')
  Check 'helper refuses a record folder it did not create safely (exit 16)' ($code -eq 16)
  Check 'nothing was changed' ((RegState) -eq $before)
  Check 'no record file was written' (-not (Test-Path $Record))
  Remove-Item -Recurse -Force $RecordDir

  Section '6. A valid plan'
  Show 'proto-app read-reg (before)'; Write-Host (RegState)
  $code = Launch-AsAdmin (Join-Path $Plans 'valid-apply.json')
  Check 'helper applied the plan (exit 0)' ($code -eq 0)
  Show 'proto-app read-reg (after)'; $after = RegState; Write-Host $after
  Check 'both values are what the plan asked for' ($after -match 'sample-a = Ok\(\s*Some\(\s*1' -and $after -match 'sample-b = Ok\(\s*Some\(\s*2')
  Show "icacls `"$RecordDir`""
  & icacls.exe $RecordDir | ForEach-Object { Write-Host $_ }
  Show "icacls `"$Record`""
  & icacls.exe $Record | ForEach-Object { Write-Host $_ }
  $sddl = (Get-Acl $RecordDir).GetSecurityDescriptorSddlForm('Owner,Access')
  Write-Host "SDDL (owner and access list) = $sddl"
  Check 'record folder: owner Administrators, inheritance off, Users read-only' ($sddl -eq 'O:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)' -or $sddl -eq 'O:BAD:PAI(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)')
  Show "type `"$Record`""
  Get-Content $Record | ForEach-Object { Write-Host $_ }

  Section '7. Plans the helper must refuse'
  $cases = @(
    @{ File = 'unknown-item.json';       Expect = 14; Name = 'an item that is not in the definitions' },
    @{ File = 'extra-field.json';        Expect = 13; Name = 'extra fields (a registry path and a command)' },
    @{ File = 'bad-value.json';          Expect = 15; Name = 'a value the definition does not allow' },
    @{ File = 'wrong-schema.json';       Expect = 13; Name = 'a different schema number' },
    @{ File = 'revert-unknown-run.json'; Expect = 17; Name = 'a revert with no matching record' }
  )
  foreach ($c in $cases) {
    $regBefore = RegState; $hashBefore = RecordHash
    Write-Host "--- $($c.Name)"
    $code = Launch-AsAdmin (Join-Path $Plans $c.File)
    Check "refused: $($c.Name) (exit $($c.Expect))" ($code -eq $c.Expect)
    Check "  settings unchanged" ((RegState) -eq $regBefore)
    Check "  record unchanged" ((RecordHash) -eq $hashBefore)
  }
  Write-Host '--- the plan file was swapped after its hash was taken'
  $regBefore = RegState; $hashBefore = RecordHash
  $code = Launch-AsAdmin (Join-Path $Plans 'std-apply.json') (Join-Path $Plans 'valid-apply.json')
  Check 'refused: plan file does not match the hash given at launch (exit 12)' ($code -eq 12)
  Check '  settings unchanged' ((RegState) -eq $regBefore)
  Check '  record unchanged' ((RecordHash) -eq $hashBefore)
  Write-Host '--- wrong arguments'
  Show 'proto-helper --plan x (run directly by this elevated job)'
  $p = Start-Process -FilePath $Helper -ArgumentList '--plan', 'x' -PassThru -Wait
  Write-Host "exit = $($p.ExitCode)"
  Check 'refused: bad arguments (exit 10)' ($p.ExitCode -eq 10)

  Section '8. What a standard user can and cannot do'
  $regBefore = RegState; $hashBefore = RecordHash
  $r = Run-Std "`"$App`" read-reg"
  Check 'standard user can read the settings' ($r.Code -eq 0 -and $r.Out -match 'sample-a = Ok\(\s*Some\(\s*1')
  $r = Run-Std "`"$App`" read-record"
  Check 'standard user can read the record' ($r.Code -eq 0 -and $r.Out -match '"run":"run-0001"')
  $r = Run-Std "`"$App`" try-write-reg"
  Check 'standard user cannot write the protected setting (access denied, error 5)' ($r.Code -eq 0 -and $r.Out -match 'DENIED \(error 5\)')
  $r = Run-Std "`"$App`" try-write-record"
  Check 'standard user cannot append, overwrite, create, rename or delete in the record folder' ($r.Code -eq 0 -and ($r.Out -split "`n").Count -eq 6 -and $r.Out -notmatch 'WROTE')
  Check '  settings unchanged' ((RegState) -eq $regBefore)
  Check '  record unchanged' ((RecordHash) -eq $hashBefore)

  Section '9. A standard user starts the helper the ordinary way'
  $r = Run-Std "`"$App`" spawn-direct --helper `"$Helper`""
  Check 'ordinary start is rejected with ERROR_ELEVATION_REQUIRED (740)' ($r.Code -eq 40 -and $r.Out -match 'os error Some\(\s*740')
  Check '  settings unchanged' ((RegState) -eq $regBefore)
  Check '  record unchanged' ((RecordHash) -eq $hashBefore)

  Section '10. A standard user asks for elevation and the system denies it'
  Write-Host 'No one can answer a prompt on this runner. To get a real denial, the documented policy'
  Write-Host '"Behavior of the elevation prompt for standard users = Automatically deny elevation requests"'
  Write-Host '(ConsentPromptBehaviorUser = 0) is set for this step only. This is a denial by policy, not a person pressing No.'
  $origUser = (Get-ItemProperty $PolicyKey).ConsentPromptBehaviorUser
  Set-ItemProperty -Path $PolicyKey -Name ConsentPromptBehaviorUser -Value 0 -Type DWord
  try {
    $r = Run-Std "`"$App`" launch --helper `"$Helper`" --plan `"$OutDir\std-apply.json`"" 120
  } finally {
    if ($null -eq $origUser) { Remove-ItemProperty -Path $PolicyKey -Name ConsentPromptBehaviorUser }
    else { Set-ItemProperty -Path $PolicyKey -Name ConsentPromptBehaviorUser -Value $origUser -Type DWord }
  }
  Check 'elevation was denied and the helper did not start (app exit 30)' ($r.Code -eq 30 -and -not $r.TimedOut)
  Check '  settings unchanged' ((RegState) -eq $regBefore)
  Check '  record unchanged' ((RecordHash) -eq $hashBefore)

  Section '11. Revert from the record'
  $code = Launch-AsAdmin (Join-Path $Plans 'revert.json')
  Check 'helper reverted (exit 0)' ($code -eq 0)
  Show 'proto-app read-reg'; $after = RegState; Write-Host $after
  Check 'both values are back to what they were before (absent)' ($after -match 'sample-a = Ok\(\s*None' -and $after -match 'sample-b = Ok\(\s*None')
  Show "type `"$Record`""
  Get-Content $Record | ForEach-Object { Write-Host $_ }
  Check 'record only grew (append-only): 8 lines' ((Get-Content $Record).Count -eq 8)
}
finally {
  Section 'Cleanup'
  & net.exe user $StdUser /delete 2>&1 | Out-Null
  foreach ($p in $RecordDir, $InstallDir, $OutDir, (Join-Path $env:ProgramData 'LivenestDefaultAcl')) {
    if (Test-Path $p) { Remove-Item -Recurse -Force $p -ErrorAction Continue }
  }
  if (Test-Path $RegKey) { Remove-Item -Recurse -Force $RegKey -ErrorAction Continue }
  Write-Host 'removed the test user, the test registry key and the test folders'
}

Section 'Result'
if ($Failures.Count -gt 0) {
  Write-Host "$($Failures.Count) check(s) FAILED:"
  $Failures | ForEach-Object { Write-Host "  - $_" }
  exit 1
}
Write-Host 'all checks passed'
exit 0
