using System;
using System.Collections.Generic;
using System.IO;
using System.IO.Pipes;
using System.Security.Principal;
using System.Text;
using System.Web.Script.Serialization;
using LibreHardwareMonitor.Hardware;
using LibreHardwareMonitor.PawnIo;

internal static class Program
{
    [STAThread]
    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--sign-in")
            return Startup.Run();
        if (!Console.IsInputRedirected || !Console.IsOutputRedirected)
            return 1;

        using (var input = Console.OpenStandardInput())
        using (var output = new StreamWriter(Console.OpenStandardOutput(), new UTF8Encoding(false)))
        {
            var flags = (Array.IndexOf(args, "board") >= 0 ? 1 : 0)
                | (Array.IndexOf(args, "gpu") >= 0 ? 2 : 0);
            using (var broker = new NamedPipeClientStream(".", Startup.PipeName(), Startup.ClientAccess,
                PipeOptions.None, TokenImpersonationLevel.Identification, HandleInheritability.None))
            {
                try
                {
                    broker.Connect(200);
                }
                catch (Exception error) when (error is TimeoutException ||
                    error is IOException || error is UnauthorizedAccessException)
                {
                    return Sample(input, output, flags);
                }
                using (var responses = new StreamReader(broker, new UTF8Encoding(false)))
                {
                    broker.WriteByte((byte)flags);
                    while (input.ReadByte() == 1)
                    {
                        broker.WriteByte(1);
                        broker.Flush();
                        var line = new StringBuilder();
                        int next;
                        while ((next = responses.Read()) != '\n')
                        {
                            if (next < 0 || line.Length == 65535)
                                return 3;
                            if (next != '\r')
                                line.Append((char)next);
                        }
                        output.WriteLine(line.ToString());
                        output.Flush();
                    }
                }
            }
            return 0;
        }
    }

    internal static int Sample(Stream input, TextWriter output, int flags)
    {
        if (input.ReadByte() != 1)
            return 0;
        if (!PawnIo.IsInstalled)
        {
            output.WriteLine("{\"Error\":\"missing-driver\"}");
            output.Flush();
            return 2;
        }

        var computer = new Computer
        {
            IsCpuEnabled = true,
            IsGpuEnabled = (flags & 2) != 0,
            IsMotherboardEnabled = (flags & 1) != 0
        };
        var serializer = new JavaScriptSerializer { MaxJsonLength = 65536 };
        try
        {
            computer.Open();
            do
            {
                var sensors = new List<object>();
                foreach (var hardware in computer.Hardware)
                    Collect(hardware, sensors);
                output.WriteLine(serializer.Serialize(new { Children = sensors }));
                output.Flush();
            } while (input.ReadByte() == 1);
        }
        catch (Exception)
        {
            output.WriteLine("{\"Error\":\"sampling-failed\"}");
            output.Flush();
            return 3;
        }
        finally
        {
            computer.Close();
        }
        return 0;
    }

    private static void Collect(IHardware hardware, List<object> sensors)
    {
        hardware.Update();
        foreach (var sensor in hardware.Sensors)
        {
            if (!sensor.Value.HasValue)
                continue;
            var value = sensor.Value.Value;
            if (float.IsNaN(value) || float.IsInfinity(value))
                continue;
            switch (sensor.SensorType)
            {
                case SensorType.Temperature:
                case SensorType.Power:
                    // Failed register reads may look like zero, with a CPU offset applied.
                    if (value <= 0)
                        continue;
                    break;
                case SensorType.Control:
                case SensorType.Fan:
                    break;
                default:
                    continue;
            }
            sensors.Add(new
            {
                SensorId = sensor.Identifier.ToString(),
                Text = sensor.Name,
                Type = sensor.SensorType.ToString(),
                HardwareId = hardware.Identifier.ToString(),
                HardwareType = hardware.HardwareType.ToString(),
                RawValue = value
            });
        }
        foreach (var child in hardware.SubHardware)
            Collect(child, sensors);
    }
}
