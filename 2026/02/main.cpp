#include <bits/stdc++.h>
using namespace std;

int main() {
    ifstream f("input");
    string s;
    f >> s;
    auto solve = [](string s) {
        int pos = 0, result = 0;
        for (char c : s) {
            int i = string("roygbv").find(c);
            if (i <= pos) {
                result += 6 - (pos - i);
            } else {
                result += i - pos;
            }
            pos = i;
        }
        return result;
    };
    cout << solve(s) << "\n";
    sort(s.begin(), s.end(), [](char a, char b) {
        return string("rvbgyo").find(a) <
               string("rvbgyo").find(b);
    });
    cout << solve(s) << "\n";
}
