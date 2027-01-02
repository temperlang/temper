namespace Modules.Helpers;

public interface ITank : IVessel
{
    int Size { get; }

    int Level { get; set; }

    int Drain();
}
