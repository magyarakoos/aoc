#include <bits/stdc++.h>
using namespace std;

int main() {
    ifstream f("input");
    string s;
    vector<string> a;
    while (f >> s) { a.push_back(s); }
    auto match = [](const string& s,
                    const string& t) -> bool {
        for (int i = 0; i < s.size() && i < t.size(); i++) {
            if (s[i] != '?' && t[i] != '?' &&
                s[i] != t[i]) {
                return 0;
            }
        }
        return 1;
    };
    auto solve = [&](string s) -> int {
        int n = s.size();
        s += s;
        for (int p = 1; p <= n; p++) {
            string start = s.substr(0, p);
            bool ok = 1;
            for (int i = 0; i < n; i += p) {
                string cur = s.substr(i, min(p, n - i));
                if (!match(start, cur)) {
                    ok = 0;
                    break;
                }
                for (int i = 0; i < p && i < cur.size();
                     i++) {
                    if (start[i] == '?') start[i] = cur[i];
                }
            }
            if (ok) {
                cout << s.substr(0, n) << " " << p << "\n";
                return p;
            }
        }
        return 0;
    };
    int p1 = 0;
    string large;
    for (string s : a) {
        p1 += solve(s);
        large += s;
    }
    cout << p1 << "\n";
    cout << solve(large) << "\n";
}
