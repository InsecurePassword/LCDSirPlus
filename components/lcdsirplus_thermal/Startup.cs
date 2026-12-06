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
    private const uint LaunchTokenAccess = 0x000b; // assign primary, duplicate, query
    private const uint LogonWithProfile = 1;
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

            var primary = WaitForDesktopToken(identity.User);
            if (primary == IntPtr.Zero)
                return 5;
            try
            {
                var directory = Path.GetFullPath(Path.Combine(AppDomain.CurrentDomain.BaseDirectory, ".."));
                var exe = Path.Combine(directory, "LCDSirPlus.exe");
                var startup = new StartupInfo
                {
                    Size = Marshal.SizeOf(typeof(StartupInfo)),
                    Desktop = @"winsta0\default"
                };
                if (!CreateProcessWithTokenW(primary, LogonWithProfile, exe, null, 0, IntPtr.Zero,
                    directory, ref startup, out var child))
                    return Marshal.GetHRForLastWin32Error();

                CloseHandle(child.Thread);
                try
                {
                    using (var pipe = CreatePipe(identity.User))
                    {
                        new Thread(() => Serve(pipe)) { IsBackground = true }.Start();
                        return WaitForSingleObject(child.Process, uint.MaxValue) == 0 ? 0 : 7;
                    }
                }
                catch (Exception error) when (error is IOException || error is UnauthorizedAccessException)
                {
                    return 7; // The dashboard was launched and can still use its normal sources.
                }
                finally
                {
                    CloseHandle(child.Process);
                }
            }
            finally
            {
                CloseHandle(primary);
            }
        }
    }

    private static IntPtr WaitForDesktopToken(SecurityIdentifier user)
    {
        var timer = Stopwatch.StartNew();
        do
        {
            var window = GetShellWindow();
            if (window != IntPtr.Zero && GetWindowThreadProcessId(window, out var pid) != 0)
            {
                var token = DesktopToken(user, window, pid);
                if (token != IntPtr.Zero)
                    return token;
            }
            Thread.Sleep(250);
        } while (timer.Elapsed < TimeSpan.FromSeconds(20));
        return IntPtr.Zero;
    }

    private static IntPtr DesktopToken(SecurityIdentifier user, IntPtr window, uint pid)
    {
        var process = OpenProcess(QueryProcess, false, pid);
        if (process == IntPtr.Zero)
            return IntPtr.Zero;
        try
        {
            if (!OpenProcessToken(process, LaunchTokenAccess, out var token))
                return IntPtr.Zero;
            var verified = false;
            try
            {
                using (var desktop = new WindowsIdentity(token))
                {
                    verified = user.Equals(desktop.User)
                        && GetTokenElevation(token, TokenElevation, out var elevated, sizeof(int), out _)
                        && elevated == 0
                        && GetShellWindow() == window
                        && GetWindowThreadProcessId(window, out var confirmedPid) != 0 && confirmedPid == pid;
                }
                return verified ? token : IntPtr.Zero;
            }
            finally
            {
                if (!verified)
                    CloseHandle(token);
            }
        }
        finally
        {
            CloseHandle(process);
        }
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
        while (true)
        {
            try
            {
                pipe.WaitForConnection();
                var flags = pipe.ReadByte();
                if (flags >= 0 && flags <= 3)
                {
                    using (var writer = new StreamWriter(pipe, new UTF8Encoding(false), 4096, true))
                        Program.Sample(pipe, writer, flags);
                }
            }
            catch (IOException)
            {
                // Dropping demand closes the client while a sample may still be in flight.
            }
            catch (ObjectDisposedException)
            {
                return;
            }
            finally
            {
                if (pipe.IsConnected)
                    pipe.Disconnect();
            }
        }
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct StartupInfo
    {
        internal int Size;
        internal string Reserved, Desktop, Title;
        internal uint X, Y, XSize, YSize, XChars, YChars, Fill, Flags;
        internal ushort Show, ReservedBytes;
        internal IntPtr ReservedPointer, Stdin, Stdout, Stderr;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct ProcessInfo
    {
        internal IntPtr Process, Thread;
        internal uint ProcessId, ThreadId;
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
    private static extern IntPtr LocalFree(IntPtr memory);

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

    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool CreateProcessWithTokenW(IntPtr token, uint logon, string application,
        StringBuilder command, uint flags, IntPtr environment, string directory, ref StartupInfo startup,
        out ProcessInfo process);

    [DllImport("kernel32.dll")]
    private static extern bool CloseHandle(IntPtr handle);

    [DllImport("kernel32.dll")]
    private static extern uint WaitForSingleObject(IntPtr handle, uint milliseconds);
}
