# Livenest 検証用：Windows に最初から入っている公式の口（powrprof.dll、user32.dll）を呼ぶための定義。
# 外のツールは使わない。verify-items.ps1 と probe-environment.ps1 から読み込む。

if (-not ('LnNative' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class LnNative
{
    [DllImport("powrprof.dll")]
    public static extern uint PowerGetActiveScheme(IntPtr userRootPowerKey, out IntPtr activePolicyGuid);

    [DllImport("powrprof.dll")]
    public static extern uint PowerReadACValueIndex(IntPtr rootPowerKey, ref Guid schemeGuid, ref Guid subGroup, ref Guid setting, out uint acValueIndex);

    [DllImport("powrprof.dll")]
    public static extern uint PowerReadSettingAttributes(ref Guid subGroup, ref Guid setting);

    [DllImport("powrprof.dll")]
    public static extern uint PowerSettingAccessCheck(uint accessFlags, ref Guid powerGuid);

    [DllImport("powrprof.dll", EntryPoint = "PowerSettingAccessCheck")]
    public static extern uint PowerSettingAccessCheckNoGuid(uint accessFlags, IntPtr powerGuid);

    [DllImport("powrprof.dll")]
    [return: MarshalAs(UnmanagedType.U1)]
    public static extern bool GetPwrCapabilities([Out] byte[] systemPowerCapabilities);

    [DllImport("kernel32.dll")]
    public static extern IntPtr LocalFree(IntPtr mem);

    [DllImport("user32.dll", SetLastError = true, EntryPoint = "SystemParametersInfoW")]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static extern bool SystemParametersInfoGet(uint action, uint param, ref int value, uint winIni);

    [DllImport("user32.dll", SetLastError = true, EntryPoint = "SystemParametersInfoW")]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static extern bool SystemParametersInfoSet(uint action, uint param, IntPtr unused, uint winIni);

    public static Guid ActiveScheme()
    {
        IntPtr p;
        uint rc = PowerGetActiveScheme(IntPtr.Zero, out p);
        if (rc != 0) throw new InvalidOperationException("PowerGetActiveScheme failed: " + rc);
        try { return (Guid)Marshal.PtrToStructure(p, typeof(Guid)); }
        finally { LocalFree(p); }
    }
}
'@
}

function Get-LnActiveScheme {
    return [LnNative]::ActiveScheme().ToString()
}

# 戻り値：@{ rc = <Win32 のエラー番号。0 は成功>; value = <値> }
function Get-LnPowerAcIndex([string]$Subgroup, [string]$Setting) {
    $scheme = [LnNative]::ActiveScheme()
    $sub = [Guid]$Subgroup
    $set = [Guid]$Setting
    [uint32]$value = 0
    $rc = [LnNative]::PowerReadACValueIndex([IntPtr]::Zero, [ref]$scheme, [ref]$sub, [ref]$set, [ref]$value)
    return @{ rc = $rc; value = $value }
}

function Get-LnPowerAttributes([string]$Subgroup, [string]$Setting) {
    $sub = [Guid]$Subgroup
    $set = [Guid]$Setting
    return [LnNative]::PowerReadSettingAttributes([ref]$sub, [ref]$set)
}

# AccessFlags：0 = ACCESS_AC_POWER_SETTING_INDEX、19 = ACCESS_ACTIVE_SCHEME
function Test-LnPowerPolicy([uint32]$AccessFlags, [string]$Guid) {
    if ($Guid) {
        $g = [Guid]$Guid
        return [LnNative]::PowerSettingAccessCheck($AccessFlags, [ref]$g)
    }
    return [LnNative]::PowerSettingAccessCheckNoGuid($AccessFlags, [IntPtr]::Zero)
}

# SYSTEM_POWER_CAPABILITIES の先頭は 1 バイトの BOOLEAN が並ぶ。
# 並び順は公式の説明（winnt.h の SYSTEM_POWER_CAPABILITIES）のとおり。
function Get-LnPowerCapabilities {
    $buf = New-Object byte[] 256
    if (-not [LnNative]::GetPwrCapabilities($buf)) { throw 'GetPwrCapabilities failed' }
    return [ordered]@{
        SystemS1         = [bool]$buf[3]
        SystemS2         = [bool]$buf[4]
        SystemS3         = [bool]$buf[5]
        SystemS4         = [bool]$buf[6]
        SystemS5         = [bool]$buf[7]
        HiberFilePresent = [bool]$buf[8]
        FastSystemS4     = [bool]$buf[17]
        Hiberboot        = [bool]$buf[18]
        AoAc             = [bool]$buf[20]
    }
}

function Get-LnScreenSaveActive {
    $v = 0
    if (-not [LnNative]::SystemParametersInfoGet(0x0010, 0, [ref]$v, 0)) {
        throw ('SystemParametersInfo(SPI_GETSCREENSAVEACTIVE) failed: ' + [Runtime.InteropServices.Marshal]::GetLastWin32Error())
    }
    return ($v -ne 0)
}

function Set-LnScreenSaveActive([bool]$Active) {
    $p = 0
    if ($Active) { $p = 1 }
    # 3 = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE
    if (-not [LnNative]::SystemParametersInfoSet(0x0011, $p, [IntPtr]::Zero, 3)) {
        throw ('SystemParametersInfo(SPI_SETSCREENSAVEACTIVE) failed: ' + [Runtime.InteropServices.Marshal]::GetLastWin32Error())
    }
}

# スクリーンセーバーが始まるまでの時間（秒）。SPI_GETSCREENSAVETIMEOUT = 0x000E、SPI_SETSCREENSAVETIMEOUT = 0x000F
function Get-LnScreenSaveTimeout {
    $v = 0
    if (-not [LnNative]::SystemParametersInfoGet(0x000E, 0, [ref]$v, 0)) {
        throw ('SystemParametersInfo(SPI_GETSCREENSAVETIMEOUT) failed: ' + [Runtime.InteropServices.Marshal]::GetLastWin32Error())
    }
    return $v
}

function Set-LnScreenSaveTimeout([int]$Seconds) {
    if (-not [LnNative]::SystemParametersInfoSet(0x000F, [uint32]$Seconds, [IntPtr]::Zero, 3)) {
        throw ('SystemParametersInfo(SPI_SETSCREENSAVETIMEOUT) failed: ' + [Runtime.InteropServices.Marshal]::GetLastWin32Error())
    }
}

# レジストリの値を読む。値がなければ 'absent'、キーがなければ 'absent' を返す（推測で埋めない）。
function Get-LnRegistryValue([string]$Hive, [string]$Key, [string]$Name) {
    $path = "${Hive}:\$Key"
    if (-not (Test-Path -LiteralPath $path)) { return 'absent' }
    $k = Get-Item -LiteralPath $path
    if ($k.GetValueNames() -notcontains $Name) { return 'absent' }
    return $k.GetValue($Name)
}
