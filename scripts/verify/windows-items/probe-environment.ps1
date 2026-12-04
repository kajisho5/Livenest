# Livenest 検証用：項目にする前の下調べ。
#   - USB のセレクティブ サスペンドが「隠されている」ときと「このPCに無い」ときの見分け方
#   - グループポリシーで決められた設定の見分け方
#   - 機材ごとの設定（音、ネットワーク、USB）が、この環境でどう見えるか
#   - 項目に入れなかった候補が、この環境でどう見えるか（参考）
# 変えたものは、その場で必ず元に戻す。使い捨ての環境（GitHub Actions）でだけ動かす。
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'native.ps1')

$script:ProbeFailed = $false

function Show([string]$Text) { Write-Host $Text }

function Section([string]$Title, [scriptblock]$Body) {
    Show ''
    Show "##### $Title #####"
    try { & $Body } catch {
        Show "  PROBE ERROR: $($_.Exception.Message)"
        $script:ProbeFailed = $true
    }
}

# 外のコマンドを動かして、出力と終了コードをそのまま出す。失敗しても止めない（結果を記録するのが目的）。
function Run([string]$Exe, [string[]]$Arguments, [int]$MaxLines = 60) {
    Show ("  > $Exe " + ($Arguments -join ' '))
    $ErrorActionPreference = 'Continue'
    $out = & $Exe @Arguments 2>&1 | Out-String
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    $lines = @($out -split "`r?`n" | Where-Object { $_.Trim() })
    $shown = 0
    foreach ($line in $lines) {
        if ($shown -ge $MaxLines) { Show "    ... ($($lines.Count - $shown) more lines)"; break }
        Show ("    " + $line.TrimEnd())
        $shown++
    }
    Show "    (exit code $code)"
    return $code
}

function Reg([string]$Hive, [string]$Key, [string]$Name) {
    $v = Get-LnRegistryValue $Hive $Key $Name
    Show "  $Hive\$Key : $Name -> $v"
}

$UsbSub = '2a737441-1930-4402-8d77-b2bebba308a3'
$UsbSetting = '48e6b7a6-50f5-4782-a5d4-53bb8f07e226'
$DiskSub = '0012ee47-9041-4b5d-9b77-535fba8b1442'
$DiskSetting = '6738e2c4-e8a5-4a42-b16a-e040e769756e'
$FakeSetting = '11111111-2222-3333-4444-555555555555'

Section 'A. machine' {
    $os = Get-CimInstance Win32_OperatingSystem
    $cs = Get-CimInstance Win32_ComputerSystem
    Show "  OS: $($os.Caption) $($os.Version) build $($os.BuildNumber) $env:PROCESSOR_ARCHITECTURE"
    Show "  Model: $($cs.Manufacturer) $($cs.Model)  PartOfDomain: $($cs.PartOfDomain)"
    $caps = Get-LnPowerCapabilities
    Show ("  GetPwrCapabilities: " + (($caps.GetEnumerator() | ForEach-Object { "$($_.Key)=$($_.Value)" }) -join ' '))
    [void](Run 'powercfg.exe' @('/list'))
    [void](Run 'powercfg.exe' @('/getactivescheme'))
    [void](Run 'powercfg.exe' @('/availablesleepstates'))
}

Section 'B. powercfg built-in help: is /attributes listed?' {
    $ErrorActionPreference = 'Continue'
    $help = @(& powercfg.exe '/?' 2>&1 | ForEach-Object { "$_" })
    $ErrorActionPreference = 'Stop'
    Show "  powercfg /? -> $($help.Count) lines"
    $hits = @($help | Where-Object { $_ -match '(?i)attrib' })
    Show "  lines that mention 'attrib': $($hits.Count)"
    foreach ($h in $hits) { Show "    $h" }
    $options = @($help | Where-Object { $_ -match '^\s+/[A-Za-z]' } | ForEach-Object { ($_.Trim() -split '\s+')[0] })
    Show "  options listed: $($options -join ' ')"
}

Section 'C1. USB selective suspend: as found' {
    $attr = Get-LnPowerAttributes $UsbSub $UsbSetting
    Show "  PowerReadSettingAttributes(USB sub, selective suspend) -> $attr  (bit 1 = POWER_ATTRIBUTE_HIDE)"
    $x = Get-LnPowerAcIndex $UsbSub $UsbSetting
    Show "  PowerReadACValueIndex -> rc=$($x.rc) value=$($x.value)"
    Reg 'HKLM' "SYSTEM\CurrentControlSet\Control\Power\PowerSettings\$UsbSub\$UsbSetting" 'Attributes'
    [void](Run 'powercfg.exe' @('/query', 'SCHEME_CURRENT', $UsbSub))
    [void](Run 'powercfg.exe' @('/qh', 'SCHEME_CURRENT', $UsbSub))
}

Section 'C2. a setting that does not exist (made-up GUID)' {
    $attr = Get-LnPowerAttributes $UsbSub $FakeSetting
    Show "  PowerReadSettingAttributes(USB sub, made-up GUID) -> $attr"
    $x = Get-LnPowerAcIndex $UsbSub $FakeSetting
    Show "  PowerReadACValueIndex(made-up GUID) -> rc=$($x.rc) value=$($x.value)"
    [void](Run 'powercfg.exe' @('/query', 'SCHEME_CURRENT', $UsbSub, $FakeSetting))
}

Section 'C3. USB selective suspend: hide it, then read / change / revert while hidden' {
    $x0 = Get-LnPowerAcIndex $UsbSub $UsbSetting
    if ($x0.rc -ne 0) {
        Show "  the setting is not present on this machine (rc=$($x0.rc)); the hidden experiment cannot be run here"
        return
    }
    $attr0 = Get-LnPowerAttributes $UsbSub $UsbSetting
    $orig = [int64]$x0.value
    $other = 1
    if ($orig -eq 1) { $other = 0 }
    try {
        [void](Run 'powercfg.exe' @('/attributes', $UsbSub, $UsbSetting, '+ATTRIB_HIDE'))
        Show "  attributes after +ATTRIB_HIDE -> $(Get-LnPowerAttributes $UsbSub $UsbSetting)"
        Reg 'HKLM' "SYSTEM\CurrentControlSet\Control\Power\PowerSettings\$UsbSub\$UsbSetting" 'Attributes'
        Show '  powercfg /query while hidden (hidden settings are not listed):'
        [void](Run 'powercfg.exe' @('/query', 'SCHEME_CURRENT', $UsbSub))
        $x = Get-LnPowerAcIndex $UsbSub $UsbSetting
        Show "  READ while hidden -> rc=$($x.rc) value=$($x.value)"
        [void](Run 'powercfg.exe' @('/setacvalueindex', 'SCHEME_CURRENT', $UsbSub, $UsbSetting, "$other"))
        [void](Run 'powercfg.exe' @('/setactive', 'SCHEME_CURRENT'))
        $x = Get-LnPowerAcIndex $UsbSub $UsbSetting
        Show "  READ after change while hidden (wanted $other) -> rc=$($x.rc) value=$($x.value)"
        if ($x.rc -ne 0 -or [int64]$x.value -ne $other) { throw 'change while hidden did not take effect' }
        [void](Run 'powercfg.exe' @('/setacvalueindex', 'SCHEME_CURRENT', $UsbSub, $UsbSetting, "$orig"))
        [void](Run 'powercfg.exe' @('/setactive', 'SCHEME_CURRENT'))
        $x = Get-LnPowerAcIndex $UsbSub $UsbSetting
        Show "  READ after revert while hidden (wanted $orig) -> rc=$($x.rc) value=$($x.value)"
        if ($x.rc -ne 0 -or [int64]$x.value -ne $orig) { throw 'revert while hidden did not take effect' }
        [void](Run 'powercfg.exe' @('/attributes', $UsbSub, $UsbSetting, '-ATTRIB_HIDE'))
        Show "  attributes after -ATTRIB_HIDE -> $(Get-LnPowerAttributes $UsbSub $UsbSetting)"
        Show '  powercfg /query while shown:'
        [void](Run 'powercfg.exe' @('/query', 'SCHEME_CURRENT', $UsbSub))
    } finally {
        # 見つけたときの状態（隠されていたか、値）に戻す
        if (($attr0 -band 1) -eq 1) { [void](Run 'powercfg.exe' @('/attributes', $UsbSub, $UsbSetting, '+ATTRIB_HIDE')) }
        else { [void](Run 'powercfg.exe' @('/attributes', $UsbSub, $UsbSetting, '-ATTRIB_HIDE')) }
        [void](Run 'powercfg.exe' @('/setacvalueindex', 'SCHEME_CURRENT', $UsbSub, $UsbSetting, "$orig"))
        [void](Run 'powercfg.exe' @('/setactive', 'SCHEME_CURRENT'))
        $x = Get-LnPowerAcIndex $UsbSub $UsbSetting
        Show "  at the end: attributes=$(Get-LnPowerAttributes $UsbSub $UsbSetting) (was $attr0) value=$($x.value) (was $orig)"
    }
}

Section 'D1. group policy: where a policy for a power setting shows up' {
    $polKey = "Software\Policies\Microsoft\Power\PowerSettings\$DiskSetting"
    $x0 = Get-LnPowerAcIndex $DiskSub $DiskSetting
    Show "  before: PowerSettingAccessCheck(AC, disk idle) -> $(Test-LnPowerPolicy 0 $DiskSetting)   PowerReadACValueIndex -> rc=$($x0.rc) value=$($x0.value)"
    Reg 'HKLM' $polKey 'ACSettingIndex'
    try {
        Show '  write a policy value by hand (the place the documented policy "Turn Off the hard disk (plugged in)" uses):'
        [void](Run 'reg.exe' @('add', "HKLM\$polKey", '/v', 'ACSettingIndex', '/t', 'REG_DWORD', '/d', '300', '/f'))
        Reg 'HKLM' $polKey 'ACSettingIndex'
        $x = Get-LnPowerAcIndex $DiskSub $DiskSetting
        Show "  with policy value: PowerSettingAccessCheck(AC, disk idle) -> $(Test-LnPowerPolicy 0 $DiskSetting)  (1260 = ERROR_ACCESS_DISABLED_BY_POLICY)"
        Show "  with policy value: PowerReadACValueIndex -> rc=$($x.rc) value=$($x.value)"
        Show '  try to change the setting while the policy value is there:'
        [void](Run 'powercfg.exe' @('/setacvalueindex', 'SCHEME_CURRENT', $DiskSub, $DiskSetting, '777'))
        [void](Run 'powercfg.exe' @('/setactive', 'SCHEME_CURRENT'))
        $x = Get-LnPowerAcIndex $DiskSub $DiskSetting
        Show "  after the attempt: PowerReadACValueIndex -> rc=$($x.rc) value=$($x.value)"
        [void](Run 'powercfg.exe' @('/query', 'SCHEME_CURRENT', $DiskSub, $DiskSetting))
    } finally {
        [void](Run 'reg.exe' @('delete', "HKLM\Software\Policies\Microsoft\Power\PowerSettings\$DiskSetting", '/f'))
        [void](Run 'powercfg.exe' @('/setacvalueindex', 'SCHEME_CURRENT', $DiskSub, $DiskSetting, "$($x0.value)"))
        [void](Run 'powercfg.exe' @('/setactive', 'SCHEME_CURRENT'))
        $x = Get-LnPowerAcIndex $DiskSub $DiskSetting
        Show "  after removing the policy value: PowerSettingAccessCheck -> $(Test-LnPowerPolicy 0 $DiskSetting)  PowerReadACValueIndex -> rc=$($x.rc) value=$($x.value) (was $($x0.value))"
    }
}

Section 'D1b. group policy: a real local policy (Registry.pol + gpupdate) for the same power setting' {
    # 手で書いた値ではなく、グループポリシーのしくみを通した値で確かめる。
    # ローカルのグループポリシーの置き場所（%SystemRoot%\System32\GroupPolicy）に、公式に形式が公開されている
    # Registry.pol を書き、gpupdate で当てる。終わったら、ファイルを元に戻してもう一度 gpupdate する。
    $gpRoot = Join-Path $env:SystemRoot 'System32\GroupPolicy'
    $machine = Join-Path $gpRoot 'Machine'
    $pol = Join-Path $machine 'Registry.pol'
    $ini = Join-Path $gpRoot 'gpt.ini'
    $polKey = "Software\Policies\Microsoft\Power\PowerSettings\$DiskSetting"
    $x0 = Get-LnPowerAcIndex $DiskSub $DiskSetting
    $hadPol = Test-Path -LiteralPath $pol
    $hadIni = Test-Path -LiteralPath $ini
    Show "  before: Registry.pol exists=$hadPol gpt.ini exists=$hadIni  PowerReadACValueIndex -> $($x0.value)"
    if ($hadPol) { Copy-Item -LiteralPath $pol -Destination "$pol.lnbak" -Force }
    if ($hadIni) { Copy-Item -LiteralPath $ini -Destination "$ini.lnbak" -Force; Show ("  gpt.ini before: " + ((Get-Content -LiteralPath $ini) -join ' | ')) }

    function Write-GptIni([int]$Version) {
        $text = "[General]`r`ngPCMachineExtensionNames=[{35378EAC-683F-11D2-A89A-00C04FBBCFA2}{D02B1F72-3407-48AE-BA88-E8213C6761F1}]`r`nVersion=$Version`r`n"
        [IO.File]::WriteAllText($ini, $text, [Text.Encoding]::ASCII)
    }
    $version = 1
    if ($hadIni) {
        $m = Select-String -LiteralPath $ini -Pattern '^Version=(\d+)' | Select-Object -First 1
        if ($m) { $version = [int]$m.Matches[0].Groups[1].Value + 1 }
    }
    try {
        New-Item -ItemType Directory -Path $machine -Force | Out-Null
        $u = [Text.Encoding]::Unicode
        $ms = New-Object IO.MemoryStream
        $bw = New-Object IO.BinaryWriter($ms)
        $bw.Write([uint32]0x67655250)   # "PReg"
        $bw.Write([uint32]1)
        $bw.Write($u.GetBytes('['))
        $bw.Write($u.GetBytes($polKey + "`0"))
        $bw.Write($u.GetBytes(';'))
        $bw.Write($u.GetBytes('ACSettingIndex' + "`0"))
        $bw.Write($u.GetBytes(';'))
        $bw.Write([uint32]4)            # REG_DWORD
        $bw.Write($u.GetBytes(';'))
        $bw.Write([uint32]4)            # size
        $bw.Write($u.GetBytes(';'))
        $bw.Write([uint32]300)
        $bw.Write($u.GetBytes(']'))
        $bw.Flush()
        [IO.File]::WriteAllBytes($pol, $ms.ToArray())
        Write-GptIni $version
        Show "  wrote $pol ($((Get-Item -LiteralPath $pol).Length) bytes) and gpt.ini Version=$version"
        [void](Run 'gpupdate.exe' @('/target:computer', '/force') 12)
        Reg 'HKLM' $polKey 'ACSettingIndex'
        $x = Get-LnPowerAcIndex $DiskSub $DiskSetting
        Show "  with the policy applied: PowerSettingAccessCheck(AC, disk idle) -> $(Test-LnPowerPolicy 0 $DiskSetting)  (1260 = ERROR_ACCESS_DISABLED_BY_POLICY)"
        Show "  with the policy applied: PowerReadACValueIndex -> rc=$($x.rc) value=$($x.value)"
        Show '  try to change the setting while the policy is applied:'
        [void](Run 'powercfg.exe' @('/setacvalueindex', 'SCHEME_CURRENT', $DiskSub, $DiskSetting, '777'))
        [void](Run 'powercfg.exe' @('/setactive', 'SCHEME_CURRENT'))
        $x = Get-LnPowerAcIndex $DiskSub $DiskSetting
        Show "  after the attempt: PowerReadACValueIndex -> rc=$($x.rc) value=$($x.value)"
        [void](Run 'powercfg.exe' @('/query', 'SCHEME_CURRENT', $DiskSub, $DiskSetting) 20)
        [void](Run 'gpresult.exe' @('/r', '/scope', 'computer') 30)
    } finally {
        if ($hadPol) { Move-Item -LiteralPath "$pol.lnbak" -Destination $pol -Force } else { Remove-Item -LiteralPath $pol -Force -ErrorAction SilentlyContinue }
        Write-GptIni ($version + 1)
        [void](Run 'gpupdate.exe' @('/target:computer', '/force') 12)
        Reg 'HKLM' $polKey 'ACSettingIndex'
        [void](Run 'powercfg.exe' @('/setacvalueindex', 'SCHEME_CURRENT', $DiskSub, $DiskSetting, "$($x0.value)"))
        [void](Run 'powercfg.exe' @('/setactive', 'SCHEME_CURRENT'))
        $x = Get-LnPowerAcIndex $DiskSub $DiskSetting
        Show "  after removing the policy: PowerSettingAccessCheck -> $(Test-LnPowerPolicy 0 $DiskSetting)  PowerReadACValueIndex -> rc=$($x.rc) value=$($x.value) (was $($x0.value))"
    }
}

Section 'D2. group policy: the four policy trees, gpresult, join state' {
    foreach ($root in @('HKLM:\Software\Policies', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Policies', 'HKCU:\Software\Policies', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Policies')) {
        if (Test-Path -LiteralPath $root) {
            $names = @(Get-ChildItem -LiteralPath $root -ErrorAction SilentlyContinue | ForEach-Object { $_.PSChildName })
            Show "  $root -> $($names.Count) subkeys: $($names -join ', ')"
        } else {
            Show "  $root -> (key not present)"
        }
    }
    [void](Run 'gpresult.exe' @('/r', '/scope', 'computer') 40)
    [void](Run 'dsregcmd.exe' @('/status') 25)
}

Section 'E. audio endpoints (per-device settings)' {
    foreach ($svc in @('Audiosrv', 'AudioEndpointBuilder')) {
        $s = Get-Service -Name $svc -ErrorAction SilentlyContinue
        if ($s) { Show "  service $svc -> $($s.Status), start type $($s.StartType)" } else { Show "  service $svc -> not present" }
    }
    foreach ($flow in @('Render', 'Capture')) {
        $path = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\$flow"
        if (Test-Path -LiteralPath $path) {
            $devs = @(Get-ChildItem -LiteralPath $path -ErrorAction SilentlyContinue)
            Show "  registry $path -> $($devs.Count) endpoint keys"
        } else {
            Show "  registry $path -> (key not present)"
        }
    }
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace LnAudio
{
    [StructLayout(LayoutKind.Sequential)]
    public struct PropertyKey { public Guid fmtid; public uint pid; }

    [StructLayout(LayoutKind.Explicit, Size = 24)]
    public struct PropVariant
    {
        [FieldOffset(0)] public ushort vt;
        [FieldOffset(8)] public uint ulVal;
        [FieldOffset(8)] public IntPtr pointer;
    }

    [ComImport, Guid("886d8eeb-8cf2-4446-8d02-cdba1dbdcf99"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    public interface IPropertyStore
    {
        [PreserveSig] int GetCount(out int count);
        [PreserveSig] int GetAt(int index, out PropertyKey key);
        [PreserveSig] int GetValue(ref PropertyKey key, out PropVariant value);
    }

    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    public interface IMMDevice
    {
        [PreserveSig] int Activate(ref Guid iid, int clsCtx, IntPtr activationParams, out IntPtr iface);
        [PreserveSig] int OpenPropertyStore(int access, out IPropertyStore properties);
        [PreserveSig] int GetId([MarshalAs(UnmanagedType.LPWStr)] out string id);
        [PreserveSig] int GetState(out int state);
    }

    [ComImport, Guid("0BD7A1BE-7A1A-44DB-8397-CC5392387B5E"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    public interface IMMDeviceCollection
    {
        [PreserveSig] int GetCount(out int count);
        [PreserveSig] int Item(int index, out IMMDevice device);
    }

    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    public interface IMMDeviceEnumerator
    {
        [PreserveSig] int EnumAudioEndpoints(int dataFlow, int stateMask, out IMMDeviceCollection devices);
    }

    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")]
    public class MMDeviceEnumerator { }

    public static class Probe
    {
        [DllImport("ole32.dll")] static extern int PropVariantClear(ref PropVariant pv);

        static string Read(IPropertyStore store, string fmtid, uint pid)
        {
            PropertyKey key = new PropertyKey { fmtid = new Guid(fmtid), pid = pid };
            PropVariant pv;
            int hr = store.GetValue(ref key, out pv);
            if (hr != 0) return "hr=0x" + hr.ToString("X8");
            string s;
            if (pv.vt == 0) s = "(empty)";
            else if (pv.vt == 31) s = Marshal.PtrToStringUni(pv.pointer);
            else if (pv.vt == 19 || pv.vt == 11) s = "vt=" + pv.vt + " value=" + pv.ulVal;
            else s = "vt=" + pv.vt;
            PropVariantClear(ref pv);
            return s;
        }

        // dataFlow 2 = eAll, stateMask 0xF = DEVICE_STATEMASK_ALL, access 0 = STGM_READ
        public static List<string> List()
        {
            List<string> lines = new List<string>();
            IMMDeviceEnumerator en = (IMMDeviceEnumerator)new MMDeviceEnumerator();
            IMMDeviceCollection col;
            int hr = en.EnumAudioEndpoints(2, 0xF, out col);
            if (hr != 0) { lines.Add("EnumAudioEndpoints failed hr=0x" + hr.ToString("X8")); return lines; }
            int count;
            col.GetCount(out count);
            lines.Add("IMMDeviceEnumerator::EnumAudioEndpoints(eAll, all states) -> " + count + " endpoints");
            for (int i = 0; i < count; i++)
            {
                IMMDevice dev;
                col.Item(i, out dev);
                string id; int state;
                dev.GetId(out id);
                dev.GetState(out state);
                IPropertyStore store;
                hr = dev.OpenPropertyStore(0, out store);
                if (hr != 0) { lines.Add("  [" + i + "] " + id + " state=" + state + " OpenPropertyStore hr=0x" + hr.ToString("X8")); continue; }
                lines.Add("  [" + i + "] id=" + id + " state=" + state);
                lines.Add("      PKEY_Device_FriendlyName = " + Read(store, "a45c254e-df1c-4efd-8020-67d146a850e0", 14));
                lines.Add("      PKEY_AudioEndpoint_Disable_SysFx {1da5d803-d492-4edd-8c23-e0c0ffee7f0e},5 = " + Read(store, "1da5d803-d492-4edd-8c23-e0c0ffee7f0e", 5));
                lines.Add("      (not documented) {b3f8fa53-0004-438e-9003-51a46e139bfc},3 = " + Read(store, "b3f8fa53-0004-438e-9003-51a46e139bfc", 3));
                lines.Add("      (not documented) {b3f8fa53-0004-438e-9003-51a46e139bfc},4 = " + Read(store, "b3f8fa53-0004-438e-9003-51a46e139bfc", 4));
            }
            return lines;
        }
    }
}
'@
    foreach ($line in [LnAudio.Probe]::List()) { Show "  $line" }
    Reg 'HKCU' 'Software\Microsoft\Multimedia\Audio' 'UserDuckingPreference'
}

Section 'E2. screen saver: what SPI_GETSCREENSAVEACTIVE reflects' {
    Show "  SPI_GETSCREENSAVEACTIVE -> $(Get-LnScreenSaveActive)"
    Show "  SPI_GETSCREENSAVETIMEOUT -> $(Get-LnScreenSaveTimeout) seconds"
    Reg 'HKCU' 'Control Panel\Desktop' 'ScreenSaveActive'
    Reg 'HKCU' 'Control Panel\Desktop' 'SCRNSAVE.EXE'
    Reg 'HKCU' 'Control Panel\Desktop' 'ScreenSaveTimeOut'
    Show "  $env:SystemRoot\System32\scrnsave.scr exists -> $(Test-Path -LiteralPath (Join-Path $env:SystemRoot 'System32\scrnsave.scr'))"
}

Section 'F. network adapters (per-device settings)' {
    Get-NetAdapter | ForEach-Object { Show "  adapter: $($_.Name) | $($_.InterfaceDescription) | $($_.Status)" }
    $pm = @(Get-NetAdapterPowerManagement)
    Show "  Get-NetAdapterPowerManagement -> $($pm.Count) objects"
    foreach ($p in $pm) {
        Show "    $($p.Name): AllowComputerToTurnOffDevice=$($p.AllowComputerToTurnOffDevice) SelectiveSuspend=$($p.SelectiveSuspend) DeviceSleepOnDisconnect=$($p.DeviceSleepOnDisconnect) WakeOnMagicPacket=$($p.WakeOnMagicPacket)"
    }
}

Section 'G. USB hubs (per-device settings)' {
    $usb = @(Get-PnpDevice -Class USB -ErrorAction SilentlyContinue)
    Show "  Get-PnpDevice -Class USB -> $($usb.Count) devices"
    $usb | Select-Object -First 12 | ForEach-Object { Show "    $($_.Status) | $($_.FriendlyName) | $($_.InstanceId)" }
}

Section 'H. time' {
    $s = Get-Service -Name W32Time
    Show "  service W32Time -> $($s.Status), start type $($s.StartType)"
    Reg 'HKLM' 'SYSTEM\CurrentControlSet\Services\W32Time\Parameters' 'Type'
    [void](Run 'w32tm.exe' @('/query', '/status'))
}

Section 'I. candidates that were left out: what this machine shows (for reference only)' {
    Reg 'HKCU' 'Control Panel\Desktop' 'LogPixels'
    Reg 'HKCU' 'Control Panel\Desktop' 'Win8DpiScaling'
    Reg 'HKCU' 'Control Panel\Desktop' 'ScreenSaveActive'
    Reg 'HKCU' 'AppEvents\Schemes' ''
    Reg 'HKLM' 'SOFTWARE\Microsoft\Windows\CurrentVersion\Authentication\LogonUI\BootAnimation' 'DisableStartupSound'
    Reg 'HKLM' 'SOFTWARE\Microsoft\WindowsUpdate\UX\Settings' 'ActiveHoursStart'
    Reg 'HKLM' 'SOFTWARE\Microsoft\WindowsUpdate\UX\Settings' 'ActiveHoursEnd'
    Reg 'HKLM' 'Software\Policies\Microsoft\Windows\WindowsUpdate' 'SetActiveHours'
    Reg 'HKLM' 'Software\Policies\Microsoft\Windows\CloudContent' 'DisableSoftLanding'
    foreach ($run in @('HKLM:\Software\Microsoft\Windows\CurrentVersion\Run', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run')) {
        if (Test-Path -LiteralPath $run) {
            $names = @((Get-Item -LiteralPath $run).GetValueNames())
            Show "  $run -> $($names.Count) entries: $($names -join ', ')"
        } else { Show "  $run -> (key not present)" }
    }
}

Show ''
if ($script:ProbeFailed) {
    Show 'PROBE RESULT: at least one probe raised an error (see PROBE ERROR above)'
    exit 1
}
Show 'PROBE RESULT: all probes ran'
exit 0
