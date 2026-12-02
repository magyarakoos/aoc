int Solve(List<char> s) =>
    s.Aggregate(
        (0, 0),
        (sp, c) =>
        {
            int i = "roygbv".IndexOf(c);
            (int sum, int pos) = sp;
            return i <= pos ? (sum + 6 - (pos - i), i) : (sum + i - pos, i);
        }
    ).Item1;

var f = File.ReadAllText("../input").Where(c => c != '\n').ToList();
Console.WriteLine(Solve(f));
f.Sort((a, b) => "rvbgyo".IndexOf(a).CompareTo("rvbgyo".IndexOf(b)));
Console.WriteLine(Solve(f));
