using System;
using System.Linq;
using System.Collections.Generic;

class Program
{
    static void Main()
    {
        double[] ds = { 2.5, 1.0, 4.25, 1.0 };
        double total = ds.Sum();
        Console.WriteLine("total=" + total + " max=" + ds.Max());
        List<double> big = ds.Where(d => d > 1.5).OrderBy(d => d).ToList();
        Console.WriteLine(string.Join(",", big));
        double[] nn = { 3.0, double.NaN, -1.0, 2.0, double.NaN };
        List<double> asc = nn.OrderBy(d => d).ToList();
        List<double> desc = nn.OrderByDescending(d => d).ToList();
        Console.WriteLine(string.Join(",", asc));
        Console.WriteLine(string.Join(",", desc));
        string[] names = { "bob", "alice", "carol", "bob" };
        List<string> sn = names.Distinct().OrderBy(n => n).ToList();
        Console.WriteLine(string.Join(" ", sn));
        int longc = names.Count(n => n.Length > 3);
        Console.WriteLine("long=" + longc);
        int[] xs = { 7, 2, 9, 4, 3, 8, 6 };
        foreach (var g in xs.GroupBy(x => x % 3))
        {
            Console.WriteLine("key=" + g.Key + " n=" + g.Count() + " sum=" + g.Sum() + " max=" + g.Max());
        }
        var groups = xs.GroupBy(x => x % 2);
        foreach (var g in groups)
        {
            int big2 = g.Where(v => v > 4).Count();
            List<int> dbl = g.Select(v => v * 10).ToList();
            Console.WriteLine("k=" + g.Key + " big=" + big2 + " " + string.Join(",", dbl));
        }
        List<int> q = (from x in xs where x > 3 orderby x descending select x * 2).ToList();
        Console.WriteLine(string.Join(",", q));
        int qn = (from x in xs where x % 2 == 0 select x).Count();
        Console.WriteLine("qn=" + qn);
    }
}
