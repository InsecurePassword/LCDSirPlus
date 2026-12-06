using System;
using System.Diagnostics;
using System.IO;
using System.IO.Pipes;
using System.Runtime.InteropServices;
using System.Security.Principal;
using System.Text;
using System.Threading;
using Microsoft.Win32.SafeHandles;

internal static class Startup
{
    private const int TokenElevation = 20;
    private const uint QueryProcess = 0x1000;
    private const uint QueryToken = 8;
    private const uint Synchronize = 0x00100000;
    private const string PreviewWindowClass = "LCDSIRPLUS_PREVIEW";
    internal const PipeAccessRights ClientAccess = PipeAccessRights.ReadWrite | PipeAccessRights.Synchronize;

    internal static string PipeName()
    {
        using (var identity = WindowsIdentity.GetCurrent())
        using (var process = Process.GetCurrentProcess())
            return $"LCDSirPlus.Thermal.{identity.User.Value}.{process.SessionId}";
    }

    internal static int Run()
    {
        using (var identity = WindowsIdentity.GetCurrent())
        {
            if (!new WindowsPrincipal(identity).IsInRole(WindowsBuiltInRole.Administrator))
                return 4;

            var directory = Path.GetFullPath(Path.Combine(AppDomain.CurrentDomain.BaseDirectory, ".."));
            var exe = Path.Combine(directory, "LCDSirPlus.exe");
            try
            {
                NamedPipeServerStream pipe;
                try
                {
                    pipe = CreatePipe(identity.User);
                }
                catch (Exception error) when (error is IOException || error is UnauthorizedAccessException)
                {
                    // A broken broker should not keep the dashboard off the panel.
                    return LaunchDashboard(identity.User, exe, directory) ? 7 : 5;
                }
                using (pipe)
                {
                    new Thread(() => Serve(pipe)) { IsBackground = true }.Start();
                    if (!LaunchDashboard(identity.User, exe, directory))
                        return 5;
                    var dashboard = WaitForDashboard(identity.User, exe);
                    if (dashboard == IntPtr.Zero)
                        return 6;
                    try
                    {
                        return WaitForSingleObject(dashboard, uint.MaxValue) == 0
                            ? 0 : Marshal.GetHRForLastWin32Error();
                    }
                    finally
                    {
                        CloseHandle(dashboard);
                    }
                }
            }
            catch (COMException error)
            {
                return error.ErrorCode;
            }
        }
    }

    private static bool LaunchDashboard(SecurityIdentifier user, string exe, string directory)
    {
        const int desktopWindow = 8;
        const int needDispatch = 1;
        var shellWindows = new Guid("9BA05972-F6A8-11CF-A442-00A0C90A8F39");
        var dispatch = new Guid("00020400-0000-0000-C000-000000000046");
        const uint localServerWithoutActivateAsActivator = 4 | 0x8000;
        var deadline = Stopwatch.StartNew();
        while (deadline.Elapsed < TimeSpan.FromSeconds(20))
        {
            var window = GetShellWindow();
            if (window != IntPtr.Zero && GetWindowThreadProcessId(window, out var pid) != 0 &&
                IsNormalShell(user, pid))
            {
                CoCreateInstance(ref shellWindows, IntPtr.Zero, localServerWithoutActivateAsActivator,
                    ref dispatch, out var shell);
                dynamic windows = shell;
                object location = 0; // CSIDL_DESKTOP
                object root = null;
                int desktop;
                object view = windows.FindWindowSW(ref location, ref root, desktopWindow, out desktop, needDispatch);
                if (view != null && GetWindowThreadProcessId(new IntPtr(desktop), out var viewPid) != 0 &&
                    viewPid == pid && GetShellWindow() == window)
                {
                    // The request runs in Explorer, with its own token and user environment.
                    ((dynamic)view).Document.Application.ShellExecute(exe, "", directory, "open", 1);
                    return true;
                }
            }
            Thread.Sleep(250);
        }
        return false;
    }

    private static bool IsNormalShell(SecurityIdentifier user, uint pid)
    {
        var process = OpenProcess(QueryProcess, false, pid);
        if (process == IntPtr.Zero)
            return false;
        try
        {
            return IsNormalUserProcess(process, user);
        }
        finally
        {
            CloseHandle(process);
        }
    }

    private static bool IsNormalUserProcess(IntPtr process, SecurityIdentifier user)
    {
        if (!OpenProcessToken(process, QueryToken, out var token))
            return false;
        try
        {
            using (var identity = new WindowsIdentity(token))
                return user.Equals(identity.User)
                    && GetTokenElevation(token, TokenElevation, out var elevated, sizeof(int), out _)
                    && elevated == 0;
        }
        finally
        {
            CloseHandle(token);
        }
    }

    private static IntPtr WaitForDashboard(SecurityIdentifier user, string exe)
    {
        // The preview window exists even when hidden; it identifies the running GUI, not a CLI invocation.
        var timer = Stopwatch.StartNew();
        var path = new StringBuilder(32768);
        do
        {
            var window = FindWindowW(PreviewWindowClass, null);
            if (window != IntPtr.Zero && GetWindowThreadProcessId(window, out var pid) != 0)
            {
                var process = OpenProcess(QueryProcess | Synchronize, false, pid);
                if (process != IntPtr.Zero)
                {
                    var length = path.Capacity;
                    if (QueryFullProcessImageNameW(process, 0, path, ref length) &&
                        string.Equals(path.ToString(), exe, StringComparison.OrdinalIgnoreCase) &&
                        IsNormalUserProcess(process, user) &&
                        GetWindowThreadProcessId(window, out var confirmedPid) != 0 && confirmedPid == pid)
                        return process;
                    CloseHandle(process);
                }
            }
            Thread.Sleep(250);
        } while (timer.Elapsed < TimeSpan.FromSeconds(20));
        return IntPtr.Zero;
    }

    private static NamedPipeServerStream CreatePipe(SecurityIdentifier user)
    {
        // The managed ACL API discards mandatory labels; preserve the medium label in the native descriptor.
        var sddl = $"O:BAD:P(D;;GA;;;NU)(A;;GA;;;BA)(A;;0x{(int)ClientAccess:X};;;{user.Value})S:(ML;;NW;;;ME)";
        if (!ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl, 1, out var descriptor, IntPtr.Zero))
            throw new IOException("Could not construct the thermal pipe security descriptor");
        try
        {
            var security = new SecurityAttributes
            {
                Size = Marshal.SizeOf(typeof(SecurityAttributes)),
                Descriptor = descriptor
            };
            const uint duplexFirstInstance = 3 | 0x00080000;
            const uint rejectRemoteClients = 8;
            var pipe = CreateNamedPipeW(@"\\.\pipe\" + PipeName(), duplexFirstInstance,
                rejectRemoteClients, 1, 4096, 4096, 0, ref security);
            if (pipe.IsInvalid)
            {
                pipe.Dispose();
                throw new IOException("Could not open the thermal pipe");
            }
            try
            {
                return new NamedPipeServerStream(PipeDirection.InOut, false, false, pipe);
            }
            catch
            {
                pipe.Dispose();
                throw;
            }
        }
        finally
        {
            LocalFree(descriptor);
        }
    }

    private static void Serve(NamedPipeServerStream pipe)
    {
        try
        {
            while (true)
            {
                try
                {
                    pipe.WaitForConnection();
                }
                catch (IOException error) when (error.HResult == unchecked((int)0x800700e8))
                {
                    // A client can close before WaitForConnection records the connection.
                    if (!DisconnectNamedPipe(pipe.SafePipeHandle))
                        throw;
                    continue;
                }
                try
                {
                    var flags = pipe.ReadByte();
                    if (flags >= 0 && flags <= 3)
                    {
                        using (var writer = new StreamWriter(pipe, new UTF8Encoding(false), 4096, true))
                            Program.Sample(pipe, writer, flags);
                    }
                }
                catch (IOException) when (!pipe.IsConnected)
                {
                    // The client can cancel demand while a sample is in flight.
                }
                finally
                {
                    // A peer close clears IsConnected, but the server must still disconnect to rearm.
                    pipe.Disconnect();
                }
            }
        }
        catch (ObjectDisposedException)
        {
            // Dashboard exit closes the server.
        }
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct SecurityAttributes
    {
        internal int Size;
        internal IntPtr Descriptor;
        internal int InheritHandle;
    }

    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool ConvertStringSecurityDescriptorToSecurityDescriptorW(string sddl,
        uint revision, out IntPtr descriptor, IntPtr size);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern SafePipeHandle CreateNamedPipeW(string name, uint openMode, uint pipeMode,
        uint instances, uint outBuffer, uint inBuffer, uint timeout, ref SecurityAttributes attributes);

    [DllImport("kernel32.dll")]
    private static extern bool DisconnectNamedPipe(SafePipeHandle pipe);

    [DllImport("kernel32.dll")]
    private static extern IntPtr LocalFree(IntPtr memory);

    [DllImport("ole32.dll", PreserveSig = false)]
    private static extern void CoCreateInstance(ref Guid clsid, IntPtr outer, uint context, ref Guid iid,
        [MarshalAs(UnmanagedType.IDispatch)] out object instance);

    [DllImport("advapi32.dll", EntryPoint = "GetTokenInformation", SetLastError = true)]
    private static extern bool GetTokenElevation(IntPtr token, int type, out int result, int size, out int needed);

    [DllImport("advapi32.dll", SetLastError = true)]
    private static extern bool OpenProcessToken(IntPtr process, uint access, out IntPtr token);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);

    [DllImport("user32.dll")]
    private static extern IntPtr GetShellWindow();

    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr window, out uint pid);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr FindWindowW(string className, string windowName);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool QueryFullProcessImageNameW(IntPtr process, uint flags, StringBuilder path, ref int length);

    [DllImport("kernel32.dll")]
    private static extern bool CloseHandle(IntPtr handle);

    [DllImport("kernel32.dll")]
    private static extern uint WaitForSingleObject(IntPtr handle, uint milliseconds);
}
