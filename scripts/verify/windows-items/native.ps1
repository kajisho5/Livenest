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

# ---- 機材ごとに読む口（設計書 5.1 の each） ----

if (-not ('LnDevices' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public static class LnDevices
{
    // ---- 画面：EnumDisplayMonitors + GetMonitorInfo + GetDpiForMonitor ----
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect { public int Left, Top, Right, Bottom; }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct MonitorInfoEx
    {
        public int Size;
        public Rect Monitor;
        public Rect Work;
        public uint Flags;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string Device;
    }

    delegate bool MonitorEnumProc(IntPtr monitor, IntPtr hdc, IntPtr rect, IntPtr data);

    [DllImport("user32.dll")]
    static extern bool EnumDisplayMonitors(IntPtr hdc, IntPtr clip, MonitorEnumProc callback, IntPtr data);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern bool GetMonitorInfoW(IntPtr monitor, ref MonitorInfoEx info);

    [DllImport("shcore.dll")]
    static extern int GetDpiForMonitor(IntPtr monitor, int dpiType, out uint dpiX, out uint dpiY);

    [DllImport("user32.dll")]
    static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

    // 戻り値の1行：「機材の名前|主画面か|実効 DPI|エラー番号」
    public static List<string> Displays()
    {
        List<string> lines = new List<string>();
        // -4 = DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2。画面ごとの値を受け取るために、この間だけ切り替える
        IntPtr old = SetThreadDpiAwarenessContext(new IntPtr(-4));
        try
        {
            EnumDisplayMonitors(IntPtr.Zero, IntPtr.Zero, delegate(IntPtr monitor, IntPtr hdc, IntPtr rect, IntPtr data)
            {
                MonitorInfoEx info = new MonitorInfoEx();
                info.Size = Marshal.SizeOf(typeof(MonitorInfoEx));
                GetMonitorInfoW(monitor, ref info);
                uint x, y;
                int hr = GetDpiForMonitor(monitor, 0, out x, out y);   // 0 = MDT_EFFECTIVE_DPI
                lines.Add(info.Device + "|" + ((info.Flags & 1) != 0) + "|" + x + "|" + hr);
                return true;
            }, IntPtr.Zero);
        }
        finally
        {
            if (old != IntPtr.Zero) SetThreadDpiAwarenessContext(old);
        }
        return lines;
    }

    // ---- 音の機材：IMMDeviceEnumerator + IPropertyStore ----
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
    interface IPropertyStore
    {
        [PreserveSig] int GetCount(out int count);
        [PreserveSig] int GetAt(int index, out PropertyKey key);
        [PreserveSig] int GetValue(ref PropertyKey key, out PropVariant value);
    }

    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDevice
    {
        [PreserveSig] int Activate(ref Guid iid, int clsCtx, IntPtr activationParams, out IntPtr iface);
        [PreserveSig] int OpenPropertyStore(int access, out IPropertyStore properties);
        [PreserveSig] int GetId([MarshalAs(UnmanagedType.LPWStr)] out string id);
        [PreserveSig] int GetState(out int state);
    }

    [ComImport, Guid("0BD7A1BE-7A1A-44DB-8397-CC5392387B5E"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDeviceCollection
    {
        [PreserveSig] int GetCount(out int count);
        [PreserveSig] int Item(int index, out IMMDevice device);
    }

    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDeviceEnumerator
    {
        [PreserveSig] int EnumAudioEndpoints(int dataFlow, int stateMask, out IMMDeviceCollection devices);
    }

    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")]
    class MMDeviceEnumerator { }

    [DllImport("ole32.dll")] static extern int PropVariantClear(ref PropVariant pv);

    static string Read(IPropertyStore store, string fmtid, uint pid)
    {
        PropertyKey key = new PropertyKey { fmtid = new Guid(fmtid), pid = pid };
        PropVariant pv;
        int hr = store.GetValue(ref key, out pv);
        if (hr != 0) return "error:0x" + hr.ToString("X8");
        string s;
        if (pv.vt == 0) s = "empty";
        else if (pv.vt == 31) s = Marshal.PtrToStringUni(pv.pointer);
        else if (pv.vt == 19) s = pv.ulVal.ToString();
        else s = "type:" + pv.vt;
        PropVariantClear(ref pv);
        return s;
    }

    // stateMask：1 = DEVICE_STATE_ACTIVE、0xF = すべて。dataFlow 2 = eAll。access 0 = STGM_READ
    // 戻り値の1行：「機材の id|名前|PKEY_AudioEndpoint_Disable_SysFx の値」
    public static List<string> AudioEndpoints(int stateMask)
    {
        List<string> lines = new List<string>();
        IMMDeviceEnumerator en = (IMMDeviceEnumerator)new MMDeviceEnumerator();
        IMMDeviceCollection col;
        int hr = en.EnumAudioEndpoints(2, stateMask, out col);
        if (hr != 0) throw new InvalidOperationException("EnumAudioEndpoints failed: 0x" + hr.ToString("X8"));
        int count;
        col.GetCount(out count);
        for (int i = 0; i < count; i++)
        {
            IMMDevice dev;
            col.Item(i, out dev);
            string id;
            dev.GetId(out id);
            IPropertyStore store;
            hr = dev.OpenPropertyStore(0, out store);
            if (hr != 0) { lines.Add(id + "||error:0x" + hr.ToString("X8")); continue; }
            lines.Add(id + "|" + Read(store, "a45c254e-df1c-4efd-8020-67d146a850e0", 14) + "|" + Read(store, "1da5d803-d492-4edd-8c23-e0c0ffee7f0e", 5));
        }
        return lines;
    }
}
'@
}

# 機材ごとの項目を読む。戻り値は機材の一覧：@{ key; label; state = 'read' | 'unreadable'; value; detail }
function Get-LnDisplayScales {
    $out = @()
    foreach ($line in [LnDevices]::Displays()) {
        $p = $line -split '\|'
        if ([int]$p[3] -ne 0) {
            $out += @{ key = $p[0]; label = $p[0]; state = 'unreadable'; value = $null; detail = "GetDpiForMonitor returned $($p[3])" }
        } else {
            # 96 DPI が 100%
            $out += @{ key = $p[0]; label = $p[0]; state = 'read'; value = [int][math]::Round([int]$p[2] * 100 / 96); detail = "effective DPI $($p[2]), primary=$($p[1])" }
        }
    }
    return , $out
}

function Get-LnAudioEnhancements {
    $out = @()
    foreach ($line in [LnDevices]::AudioEndpoints(1)) {
        $p = $line -split '\|'
        if ($p[2] -match '^\d+$') {
            $out += @{ key = $p[0]; label = $p[1]; state = 'read'; value = [int]$p[2]; detail = '' }
        } elseif ($p[2] -eq 'empty') {
            # 値が入っていない機材。推測で埋めない
            $out += @{ key = $p[0]; label = $p[1]; state = 'unreadable'; value = $null; detail = 'the property is empty for this device' }
        } else {
            $out += @{ key = $p[0]; label = $p[1]; state = 'unreadable'; value = $null; detail = $p[2] }
        }
    }
    return , $out
}

# MSFT_NetAdapterPowerManagementSettingData（Get-NetAdapterPowerManagement が読むもの）。0 = Unsupported、1 = Disabled、2 = Enabled
function Get-LnAdapterPowerSaving {
    $out = @()
    $rows = @(Get-CimInstance -Namespace 'root/StandardCimv2' -ClassName 'MSFT_NetAdapterPowerManagementSettingData' -ErrorAction Stop)
    foreach ($r in $rows) {
        $key = [string]$r.InstanceID
        $label = [string]$r.Name
        if ($r.InterfaceDescription) { $label = "$($r.Name) ($($r.InterfaceDescription))" }
        if ($null -eq $r.AllowComputerToTurnOffDevice) {
            $out += @{ key = $key; label = $label; state = 'unreadable'; value = $null; detail = 'AllowComputerToTurnOffDevice is empty for this adapter' }
        } else {
            $out += @{ key = $key; label = $label; state = 'read'; value = [int]$r.AllowComputerToTurnOffDevice; detail = '' }
        }
    }
    return , $out
}
