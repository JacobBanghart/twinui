#!/usr/bin/env python3
"""Keys used in views (t("ns:key")) and Rust (tr("ns", "key")) against the catalog.
Usage: keys.py examples/nijii/src ../nijii-rust/i18n/locales"""
import re,glob,json,os,sys
src,loc=sys.argv[1],sys.argv[2]
def flat(d,p=''):
    for k,v in d.items():
        if isinstance(v,dict): yield from flat(v,p+k+'.')
        else: yield p+k
cat={}
for l in os.listdir(loc):
    cat[l]=set()
    for f in glob.glob(f'{loc}/{l}/*.json'):
        ns=os.path.basename(f)[:-5]; cat[l]|={ns+':'+k for k in flat(json.load(open(f)))}
base=lambda k: re.sub(r'_(one|other|zero)$','',k)
en={base(k) for k in cat['en']}
view=set();rust=set();dyn=[]
for f in glob.glob(src+'/*.rs'):
    t=open(f).read()
    # strip line comments
    t=re.sub(r'//[^\n]*','',t)
    view|=set(re.findall(r'(?<![\w.])t\("([^"]+)"\)',t))
    for ns,k in re.findall(r'\btrv?\("(\w+)",\s*"([^"]+)"',t): rust.add(ns+':'+k)
    dyn+=re.findall(r'\btrv?\(\s*"(\w+)",\s*&format!\("([^"]+)"',t)
print('view keys',len(view),'missing in en:',sorted(view-en))
print('rust literal keys',len(rust),'missing in en:',sorted(rust-en))
print('dynamic keys (format!)',len(dyn),dyn)
used=view|rust
print('catalog keys (en, plural-collapsed)',len(en),'used literally',len(used&en))
