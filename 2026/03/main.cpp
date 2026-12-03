#include <bits/stdc++.h>
using namespace std;

int main() {
    ifstream f("input");
    bitset<141 * 141> a;
    int n = 0;
    {
        string s;
        for (int i = 0; f >> s; i++) {
            if (i == 0) n = s.size();
            for (int j = 0; j < n; j++) {
                a[i * n + j] = s[j] == '#';
            }
        }
    }
    int p1 = 0, p2 = 0;
    for (int i = 0; i < n; i++) {
        for (int j = 0; j < n; j++) {
            if (!a[i * n + j]) continue;
            for (int d = 1; i + d < n && j + d < n; d++) {
                p1 += a[(i + d) * n + j] &&
                      a[i * n + j + d] &&
                      a[(i + d) * n + j + d];
            }
        }
    }
    cout << p1 << "\n";
    for (int i = 0; i < n; i++) {
        for (int j = 0; j < n; j++) {
            if (!a[i * n + j]) continue;
            for (int k = i; k < n; k++) {
                for (int l = j; l < n; l++) {
                    if ((k == i && l == j) ||
                        !a[k * n + l]) {
                        continue;
                    }
                    int di = k - i, dj = l - j;
                    int c = i + dj, d = j - di;
                    int e = k + dj, f = l - di;
                    if (c < n && e < n && d >= 0 &&
                        f >= 0) {
                        p2 += a[c * n + d] && a[e * n + f];
                    }
                }
            }
        }
    }
    cout << p2 - p1 << "\n";
}
