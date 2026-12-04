# Livenest 検証用：管理者ではないユーザーを一時的に作り、そのユーザーとして standard-user-inner.ps1 を動かす。
# 目的：「見るだけなら管理者の権限は要らない」ことと、どの変更に管理者の権限が要るかを、実際に確かめる。
# 使い捨ての環境（GitHub Actions）でだけ動かす。作ったユーザーは最後に消す。
param(
    [Parameter(Mandatory = $true)][string]$ItemsDir
)
$ErrorActionPreference = 'Stop'

$userName = 'lnverify'
$work = Join-Path $env:SystemDrive 'lnverify-work'
$outFile = Join-Path $work 'standard-user-output.txt'

# パスワードはその場で作り、どこにも出さない
# （net user は 14 文字を超えるパスワードで確認を求めて止まるので、14 文字にする）
$bytes = New-Object byte[] 8
[Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
$plain = 'Ln!' + [Convert]::ToBase64String($bytes).Substring(0, 11)
$secure = ConvertTo-SecureString $plain -AsPlainText -Force

New-Item -ItemType Directory -Path $work -Force | Out-Null
Copy-Item -Path (Join-Path $PSScriptRoot '*.ps1') -Destination $work -Force
Copy-Item -Path $ItemsDir -Destination (Join-Path $work 'items') -Recurse -Force
& icacls.exe $work /grant '*S-1-5-32-545:(OI)(CI)M' /T | Out-Null   # S-1-5-32-545 = Users

$status = 'not-run'
try {
    # net.exe は Windows に最初から入っている。作ったユーザーは Users に入り、Administrators には入らない
    & net.exe user $userName $plain /add | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "net user /add failed with exit code $LASTEXITCODE" }
    Write-Host "created local user '$userName' (member of Users; not an administrator)"
    $cred = New-Object System.Management.Automation.PSCredential("$env:COMPUTERNAME\$userName", $secure)
    $pwsh = (Get-Process -Id $PID).Path
    $arguments = @('-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $work 'standard-user-inner.ps1'), '-ItemsDir', (Join-Path $work 'items'), '-OutFile', $outFile)
    Write-Host "starting $pwsh as $userName"
    $p = Start-Process -FilePath $pwsh -ArgumentList $arguments -Credential $cred -WorkingDirectory $work -LoadUserProfile -Wait -PassThru
    Write-Host "process exit code: $($p.ExitCode)"
    $status = 'ran'
} catch {
    Write-Host "COULD NOT RUN AS A STANDARD USER: $($_.Exception.Message)"
    $status = 'failed'
} finally {
    if (Test-Path -LiteralPath $outFile) {
        Write-Host '----- output written by the standard user -----'
        Get-Content -LiteralPath $outFile -Encoding UTF8 | ForEach-Object { Write-Host $_ }
        Write-Host '----- end -----'
        # 管理者ではないユーザーでの読みが失敗していたら、この確認も失敗にする
        if (-not (Select-String -LiteralPath $outFile -Pattern 'verify-items.ps1 exit code 0' -SimpleMatch -Quiet)) {
            Write-Host 'the read as a standard user did not finish with exit code 0'
            $status = 'failed'
        }
    } else {
        Write-Host 'no output file was written by the standard user'
        if ($status -eq 'ran') { $status = 'failed' }
    }
    & net.exe user $userName /delete | Out-Null
    Write-Host "removed local user '$userName' (net user /delete exit code $LASTEXITCODE)"
}
if ($status -ne 'ran') { exit 1 }
exit 0
