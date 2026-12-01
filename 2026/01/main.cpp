#include <bits/stdc++.h>
using namespace std;

int main() {
    ifstream f("input");
    int x;
    map<int, int> cnt;
    while (f >> x) cnt[x]++;
    vector<array<int, 2>> a;
    for (auto [k, v] : cnt) a.push_back({v, k});
    sort(a.rbegin(), a.rend());
    int n = a.size();
    cout << a[0][1] * a[1][1] * a[2][1] << "\n"
         << a[n - 1][1] * a[n - 2][1] * a[n - 3][1] << "\n";
}
