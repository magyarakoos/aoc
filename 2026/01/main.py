import collections
f = [int(l) for l in open("input").read().split()]
cnt = collections.defaultdict(int)
for x in f:
    cnt[x] += 1
a = sorted([(c, x) for (x, c) in cnt.items()])
print(a[-1][1] * a[-2][1] * a[-3][1], a[0][1] * a[1][1] * a[2][1])
