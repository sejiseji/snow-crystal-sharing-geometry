#!/usr/bin/env python3
import csv, json, statistics, sys, platform, subprocess
from collections import defaultdict
rows=list(csv.DictReader(open(sys.argv[1])))
parts=defaultdict(list)
for row in rows:parts[(row["kind"],row["case"],row["method"])].append(row)
out={}
for (kind,case,method),rs in parts.items():
    assert len(rs)==7
    out.setdefault(case,{})[method]={"kind":kind,"prep_median_ms":statistics.median(float(x["prep_ms"]) for x in rs),
      "hot_median_ms":statistics.median(float(x["hot_ms"]) for x in rs),"hot_min_ms":min(float(x["hot_ms"]) for x in rs),
      "hot_max_ms":max(float(x["hot_ms"]) for x in rs),"evaluations":int(rs[0]["evals"]),"cells":int(rs[0]["cells"]),
      "steps":int(rs[0]["steps"]),"end_mode":rs[0]["mode"],"state_payload_bytes":int(rs[0]["state_payload_bytes"]) if method!="acs" else None,
      "topology_payload_bytes":int(rs[0]["topology_payload_bytes"]) if method=="subgroup" else None}
    assert len(set((x["evals"],x["mode"],x["supplied"],x["released"]) for x in rs))==1
for case,v in out.items():
    if case=="all":continue
    d,s,a=v["direct"],v["subgroup"],v["acs"]
    v["subgroup_vs_direct_speedup"]=d["hot_median_ms"]/s["hot_median_ms"]
    v["subgroup_vs_acs_speedup"]=a["hot_median_ms"]/s["hot_median_ms"]
    per_step=(d["hot_median_ms"]-s["hot_median_ms"])/d["steps"]
    v["estimated_cold_break_even_steps_vs_direct"]=(max(0,out["all"]["subgroup"]["prep_median_ms"]+s["prep_median_ms"]-d["prep_median_ms"])/per_step if per_step>0 else None)
env={"system":platform.system(),"release":platform.release(),"arch":platform.machine(),"mac_version":platform.mac_ver()[0] or None}
try: env["rustc"]=subprocess.check_output(["rustc","--version"],text=True).strip()
except (FileNotFoundError,subprocess.CalledProcessError): env["rustc"]=None
if env["system"]=="Darwin":
    try: env["cpu"]=subprocess.check_output(["sysctl","-n","machdep.cpu.brand_string"],text=True).strip()
    except (FileNotFoundError,subprocess.CalledProcessError): pass
print(json.dumps({"environment":env,"scope":"same fixed grid and phase sequence; cold topology/prep separate; interleaved 7 runs; final state and gross flow match on each repeat", "results":out,"raw_rows":rows},indent=2))
