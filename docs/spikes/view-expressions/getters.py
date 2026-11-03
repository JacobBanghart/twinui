import re,sys,os,json
root=sys.argv[1]
out=[]
for f in sorted(os.listdir(root)):
    if not f.endswith('.rs'): continue
    s=open(os.path.join(root,f)).read()
    # view region: after 'view' keyword at line start (approx)
    vm=re.search(r'\n\s*view(\([^)]*\))?\s*\{',s)
    for m in re.finditer(r'fn ([a-z_0-9]+)\(&self\)\s*->\s*([^{]+?)\s*\{',s):
        i=m.end(); depth=1
        while depth:
            c=s[i]; depth+= c=='{'; depth-= c=='}'; i+=1
        body=s[m.end():i-1].strip()
        line=s[:m.start()].count('\n')+1
        lines=s[m.start():i].count('\n')+1
        # used in view/components?
        name=m.group(1)
        out.append(dict(file=f,line=line,name=name,ty=m.group(2).strip(),body=' '.join(body.split()),lines=lines))
json.dump(out,open('/tmp/expr-spike/getters.json','w'),indent=1)
print(len(out))
for g in out: print(f"{g['file']}:{g['line']} [{g['lines']}] {g['name']} -> {g['ty']} = {g['body'][:150]}")
