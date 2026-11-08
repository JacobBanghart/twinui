# did.py before.jsonl after.jsonl: per metric, the change in median(twinui) − median(kmp) from
# one run to the other, with a bootstrap 95% CI (resampling each app's iterations in each run);
# and twinui's own median change.
import json, random, statistics, sys
def load(p):
    d = {}
    for l in open(p):
        r = json.loads(l); d.setdefault(r["metric"], {}).setdefault(r["app"], []).append(r["value"])
    return d
a, b = load(sys.argv[1]), load(sys.argv[2])
random.seed(1)
med = statistics.median
for m in ["startup_ttfd_ms", "startup_main_cpu_ms", "startup_ttid_ms"]:
    gap = lambda d: med(d[m]["twinui"]) - med(d[m]["kmp"])
    rs = lambda xs: [random.choice(xs) for _ in xs]
    boots = []
    for _ in range(4000):
        boots.append((med(rs(b[m]["twinui"])) - med(rs(b[m]["kmp"]))) - (med(rs(a[m]["twinui"])) - med(rs(a[m]["kmp"]))))
    boots.sort()
    own = med(b[m]["twinui"]) - med(a[m]["twinui"])
    print(f"{m:22} gap {gap(a):+6.1f} -> {gap(b):+6.1f}  change {gap(b)-gap(a):+6.1f} [{boots[100]:+.1f}, {boots[3899]:+.1f}]  twinui's own median {own:+.1f}")
