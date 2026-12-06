using System;
using System.Collections.Generic;
using System.Text;
using System.Web.Script.Serialization;
using LibreHardwareMonitor.Hardware;
using LibreHardwareMonitor.PawnIo;

internal static class Program
{
    private static int Main(string[] args)
    {
        if (!Console.IsInputRedirected || !Console.IsOutputRedirected)
            return 1;

        Console.OutputEncoding = new UTF8Encoding(false);
        if (!PawnIo.IsInstalled)
        {
            Console.WriteLine("{\"Error\":\"missing-driver\"}");
            return 2;
        }

        var computer = new Computer
        {
            IsCpuEnabled = true,
            IsGpuEnabled = Array.IndexOf(args, "gpu") >= 0,
            IsMotherboardEnabled = Array.IndexOf(args, "board") >= 0
        };
        var serializer = new JavaScriptSerializer { MaxJsonLength = 65536 };
        try
        {
            using (var input = Console.OpenStandardInput())
            {
                if (input.ReadByte() != 1)
                    return 0;
                computer.Open();
                do
                {
                    var sensors = new List<object>();
                    foreach (var hardware in computer.Hardware)
                        Collect(hardware, sensors);
                    Console.WriteLine(serializer.Serialize(new { Children = sensors }));
                } while (input.ReadByte() == 1);
            }
        }
        catch (Exception)
        {
            Console.WriteLine("{\"Error\":\"sampling-failed\"}");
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
