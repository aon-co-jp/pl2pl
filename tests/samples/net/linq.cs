using System;
using System.Linq;
using System.Collections.Generic;

class Program
{
    static void Main()
    {
        int[] xs = { 5, 3, 8, 1, 9, 2 };
        int evens = xs.Where(x => x % 2 == 0).Sum();
        int big = xs.Count(x => x > 4);
        Console.WriteLine("evens=" + evens + " big=" + big);
        Console.WriteLine("max=" + xs.Max() + " min=" + xs.Min());
        int sq = xs.Select(x => x * x).Where(y => y > 10).Sum();
        Console.WriteLine("sq=" + sq);
        bool any = xs.Any(x => x > 8);
        bool all = xs.All(x => x > 0);
        Console.WriteLine($"any={any} all={all}");
        List<int> sorted = xs.OrderBy(x => x).ToList();
        foreach (int v in sorted)
        {
            Console.Write(v + " ");
        }
        Console.WriteLine();
        List<int> top = xs.OrderByDescending(x => x).Take(3).ToList();
        Console.WriteLine(string.Join(",", top));
        Console.WriteLine(xs.First(x => x > 6));
        int[] ys = { 7, 2, 7, 4, 2, 9, 4, 1 };
        List<int> uniq = ys.Distinct().ToList();
        Console.WriteLine(string.Join(" ", uniq));
        List<int> by = ys.OrderBy(y => y % 3).ThenByDescending(y => y).ToList();
        Console.WriteLine(string.Join(" ", by));
        int dsum = ys.Distinct().Where(y => y > 2).Sum();
        Console.WriteLine("dsum=" + dsum);
    }
}
