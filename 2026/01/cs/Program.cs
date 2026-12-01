int[] a = File.ReadAllLines("../input").Select(int.Parse).GroupBy(x => x).Select(gx => (gx.Count(), gx.First())).OrderBy(p => p).Select(p => p.Item2).ToArray();
Console.WriteLine(a[^1] * a[^2] * a[^3] + "\n" + a[0] * a[1] * a[2]);
