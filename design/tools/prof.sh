#!/bin/sh
# Self time by function for one bench run: prof.sh [rounds]. Needs node (run in the container).
cd /tmp && node --cpu-prof --cpu-prof-name=p.cpuprofile "$(dirname "$0")/bench.mjs" "${1:-20}" >/dev/null && node -e '
const p=JSON.parse(require("fs").readFileSync("p.cpuprofile"));const self={};const dt=p.timeDeltas;const idx={};p.nodes.forEach(n=>idx[n.id]=n);
p.samples.forEach((id,i)=>{const n=idx[id].callFrame;const k=n.functionName+":"+n.url.split("/").pop()+":"+n.lineNumber;self[k]=(self[k]||0)+dt[i]});
const tot=Object.values(self).reduce((a,b)=>a+b,0);Object.entries(self).sort((a,b)=>b[1]-a[1]).slice(0,20).forEach(([k,v])=>console.log((v/tot*100).toFixed(1)+"%",k))'
