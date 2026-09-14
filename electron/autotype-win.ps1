param(
  [Parameter(Mandatory = $true)]
  [string]$PayloadPath
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path -LiteralPath $PayloadPath)) {
  exit 2
}

$raw = [IO.File]::ReadAllText($PayloadPath, [Text.UTF8Encoding]::new($false))
try {
  $size = (Get-Item -LiteralPath $PayloadPath).Length
  [IO.File]::WriteAllBytes($PayloadPath, [byte[]]::new($size))
  Remove-Item -LiteralPath $PayloadPath -Force -ErrorAction SilentlyContinue
} catch {
}

if ([string]::IsNullOrWhiteSpace($raw)) {
  exit 2
}

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Threading;

public static class PassworderAutotype {
  private const uint INPUT_KEYBOARD = 1;
  private const uint KEYEVENTF_KEYUP = 0x0002;
  private const uint KEYEVENTF_UNICODE = 0x0004;
  private const ushort VK_TAB = 0x09;
  private const ushort VK_RETURN = 0x0D;
  private const ushort VK_SHIFT = 0x10;
  private const ushort VK_CONTROL = 0x11;
  private const ushort VK_MENU = 0x12;
  private const ushort VK_LWIN = 0x5B;
  private const ushort VK_RWIN = 0x5C;

  [StructLayout(LayoutKind.Sequential)]
  private struct KEYBDINPUT {
    public ushort wVk;
    public ushort wScan;
    public uint dwFlags;
    public uint time;
    public IntPtr dwExtraInfo;
  }

  [StructLayout(LayoutKind.Sequential)]
  private struct MOUSEINPUT {
    public int dx;
    public int dy;
    public uint mouseData;
    public uint dwFlags;
    public uint time;
    public IntPtr dwExtraInfo;
  }

  [StructLayout(LayoutKind.Explicit)]
  private struct InputUnion {
    [FieldOffset(0)] public MOUSEINPUT mi;
    [FieldOffset(0)] public KEYBDINPUT ki;
  }

  [StructLayout(LayoutKind.Sequential)]
  private struct INPUT {
    public uint type;
    public InputUnion U;
  }

  [DllImport("user32.dll", SetLastError = true)]
  private static extern uint SendInput(uint nInputs, INPUT[] pInputs, int cbSize);

  [DllImport("user32.dll")]
  private static extern short GetAsyncKeyState(int vKey);

  public static void WaitForModifiersReleased(int timeoutMs) {
    var started = Environment.TickCount;
    while (Environment.TickCount - started < timeoutMs) {
      if (!IsDown(VK_SHIFT) && !IsDown(VK_CONTROL) && !IsDown(VK_MENU) && !IsDown(VK_LWIN) && !IsDown(VK_RWIN)) {
        return;
      }
      Thread.Sleep(25);
    }

    SendVk(VK_CONTROL, true);
    SendVk(VK_MENU, true);
    SendVk(VK_SHIFT, true);
    SendVk(VK_LWIN, true);
    SendVk(VK_RWIN, true);
  }

  public static void TypeText(string text) {
    if (string.IsNullOrEmpty(text)) {
      return;
    }

    foreach (var ch in text) {
      SendUnicode(ch, false);
      SendUnicode(ch, true);
    }
  }

  public static void Key(string name) {
    ushort vk;
    switch ((name ?? "").ToUpperInvariant()) {
      case "TAB":
        vk = VK_TAB;
        break;
      case "ENTER":
        vk = VK_RETURN;
        break;
      default:
        return;
    }

    SendVk(vk, false);
    SendVk(vk, true);
  }

  private static bool IsDown(int vk) {
    return (GetAsyncKeyState(vk) & 0x8000) != 0;
  }

  private static void SendUnicode(char ch, bool keyUp) {
    var input = new INPUT();
    input.type = INPUT_KEYBOARD;
    input.U.ki.wVk = 0;
    input.U.ki.wScan = ch;
    input.U.ki.dwFlags = KEYEVENTF_UNICODE | (keyUp ? KEYEVENTF_KEYUP : 0u);
    Dispatch(input);
  }

  private static void SendVk(ushort vk, bool keyUp) {
    var input = new INPUT();
    input.type = INPUT_KEYBOARD;
    input.U.ki.wVk = vk;
    input.U.ki.dwFlags = keyUp ? KEYEVENTF_KEYUP : 0u;
    Dispatch(input);
  }

  private static void Dispatch(INPUT input) {
    var sent = SendInput(1, new[] { input }, Marshal.SizeOf(typeof(INPUT)));
    if (sent != 1) {
      throw new InvalidOperationException("SendInputFailed");
    }
  }
}
"@

$payload = $raw | ConvertFrom-Json
[PassworderAutotype]::WaitForModifiersReleased(3000)
foreach ($step in @($payload.steps)) {
  if ($step.type -eq "text") {
    [PassworderAutotype]::TypeText([string]$step.value)
    continue
  }

  if ($step.type -eq "key") {
    [PassworderAutotype]::Key([string]$step.value)
  }
}
