#!/usr/bin/env python3
"""All mistakes of a drawing at once, before the slow window test finds them one by one: python3 check_pins.py buzzy_filter
Reports pins on a wire or name of another node, pins that nothing reaches, and wires of two nodes that touch."""
import json, pathlib, sys
from page import PINS

k = sys.argv[1]
B = str(pathlib.Path(__file__).parents[2]) + "/"
parts={p['ref']:p for p in json.load(open(B+f'circuit_engine/circuits/{k}.json'))['parts']}; D=json.load(open(B+f'circuit_clap/drawings/{k}.json')); D=D if isinstance(D,list) else D.get('pages',D)
def on(p,a,b): return min(a[0],b[0])<=p[0]<=max(a[0],b[0]) and min(a[1],b[1])<=p[1]<=max(a[1],b[1])
for d in D:
    P=[]
    for r,pl in d['parts'].items():
        if pl.get('boxed') or parts[r]['kind']=='volts': continue
        for n,(x,y) in zip(parts[r]['nodes'],PINS.get(parts[r]['kind'],[(0,-20),(0,20)])):
            if pl.get('turn'): x,y=y,-x
            P.append((r,n,[pl['at'][0]+(-x if pl.get('flip') else x),pl['at'][1]+(-y if pl.get('up') else y)]))
    segs=[(w['node'],a,b) for w in d['wires'] for a,b in zip(w['path'],w['path'][1:])]
    for r,n,p in P:
        t=[w for w,a,b in segs if on(p,a,b)]+[f['node'] for f in d['flags'] if f['at']==p]+[m for q,m,z in P if q!=r and z==p]
        if not t: print(d['name'],r,n,p,'reached by nothing')
        for w in set(t)-{n}: print(d['name'],r,n,p,'sits on',w)
    for i,(n,a,b) in enumerate(segs):
        for m,c,e in segs[i+1:]:
            if n!=m and any(on(q,c,e) for q in(a,b)) or n!=m and any(on(q,a,b) for q in(c,e)): print(d['name'],'wires touch',n,m,a,b,c,e)
    # wires, pins and names of one node that do not all hang together (crossing wires need a corner or an end where they meet); names join
    for n in {s[0] for s in segs}:
        S=[(a,b) for m,a,b in segs if m==n]; pts=[(p,p) for _,m,p in P if m==n]; F=[(tuple(f['at']),tuple(f['at'])) for f in d['flags'] if f['node']==n]; T=[([a[0],a[1]],[b[0],b[1]]) for a,b in S+pts+F]
        group=list(range(len(T))); find=lambda i: i if group[i]==i else find(group[i])
        for i,(a,b) in enumerate(T):
            for j,(c,e) in enumerate(T[:i]):
                if any(on(q,c,e) for q in(a,b)) or any(on(q,a,b) for q in(c,e)): group[find(i)]=find(j)
        named={find(i) for i in range(len(S+pts),len(T))}; loose={find(i) for i in range(len(T))}-named
        boxes=any(pl.get('boxed') and n in parts[r]['nodes'] for r,pl in d['parts'].items())
        if len(loose)+bool(named)>1 and not boxes: print(d['name'],n,'is drawn in pieces that do not meet')
