#!/usr/bin/env python3
"""Getters (`fn x(&self) -> T`) whose body translates. Usage: getters.py examples/nijii/src"""
import re,sys,glob,os
src=sys.argv[1]
rows=[]
for f in sorted(glob.glob(src+'/*.rs')):
    text=open(f).read()
    lines=text.split('\n')
    i=0
    while i<len(lines):
        m=re.match(r'\s*(?:pub(?:\(crate\))?\s+)?fn (\w+)\(&self\)\s*->\s*([^{]+?)\s*\{(.*)$',lines[i])
        if m:
            name,ret,rest=m.groups()
            depth=rest.count('{')-rest.count('}')+1
            body=[rest]; j=i
            while depth>0:
                j+=1; body.append(lines[j]); depth+=lines[j].count('{')-lines[j].count('}')
            b='\n'.join(body)
            uses=len(re.findall(r'\btrv?\(|translator\(',b))
            if uses:
                n=j-i+1
                rows.append((os.path.basename(f),i+1,name,ret.strip(),n,uses,b))
            i=j+1
        else: i+=1
for r in rows:
    f,l,name,ret,n,uses,b=r
    flat=' '.join(x.strip() for x in b.split('\n'))[:150]
    print(f"{f}:{l}\t{name}\t{ret}\t{n} lines\t{uses}\t{flat}")
print(len(rows),'getters with translation;',sum(r[4] for r in rows),'lines')
