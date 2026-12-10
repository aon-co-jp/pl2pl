using System;

class Program
{
    static int Square(int x)
    {
        return x * x;
    }

    static void Main()
    {
        int total = 0;
        for (int i = 1; i <= 5; i++)
        {
            total += Square(i);
        }
        int n = 3;
        while (n > 0)
        {
            Console.WriteLine("n=" + n);
            n--;
        }
        if (total > 50)
        {
            Console.WriteLine("big " + total);
        }
        else
        {
            Console.WriteLine("small " + total);
        }
        Console.WriteLine($"sq7={Square(7)}");
    }
}
