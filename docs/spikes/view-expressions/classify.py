import re,json,os,sys
root=sys.argv[1]
gs=json.load(open('/tmp/expr-spike/getters.json'))
views={}
comp=open(os.path.join(root,'components.rs')).read()
for f in set(g['file'] for g in gs):
    s=open(os.path.join(root,f)).read()
    # view blocks: from a line matching ^\s*view[ ({] to the end of the screen! macro; approximate: collect text after each 'view' keyword up to next 'screen!' or EOF
    parts=re.split(r'\n\s*view\s*[({]',s)
    views[f]=' '.join(p.split('screen!')[0] for p in parts[1:])
def tags(b):
    t=[]
    if re.search(r'\btrv?\(|crate::tr\(|translator\(',b): t.append('translate')
    if 'format!' in b: t.append('format')
    if re.search(r'is_some|is_none|unwrap_or|as_deref|and_then|\.map\(|Some\(|None|\bas_ref\(\)|is_some_and|filter\(\|',b): t.append('option')
    if re.search(r'is_empty\(\)|\.len\(\)',b): t.append('empty/len')
    if re.search(r'(^|[^=!<>])(==|!=|<=|>=|<|>)([^=]|$)',b.replace('->','')) and not re.search(r'\|\w+\|',b) or re.search(r' (==|<=|>=|!=) ',b): t.append('compare')
    if re.search(r'^!|&& !|\|\| !|^!self',b): t.append('negation')
    if re.search(r'&&|\|\|',b): t.append('bool-op')
    if re.search(r' [-+*/] |as f64',b): t.append('arith')
    if re.search(r'self\.[a-z_]+\(\)',b): t.append('model-method')
    if re.search(r'\bif\b|match ',b): t.append('branch')
    if re.search(r'(readout|emergency|[a-z]+_core|parse_other_label|twinui::platform|std::env|env!|SCHEMA)',b): t.append('app-fn')
    if re.search(r'\.iter\(\)',b): t.append('iterate')
    return t
rows=[]
for g in gs:
    used = re.search(r'\b'+g['name']+r'\b',views[g['file']]) is not None
    g['used']=used; g['tags']=tags(g['body'])
    rows.append(g)
json.dump(rows,open('/tmp/expr-spike/classified.json','w'),indent=1)
for g in rows:
    print(('V' if g['used'] else '-'), f"{g['file']}:{g['line']} {g['name']} [{g['lines']}] {','.join(g['tags'])} :: {g['body'][:110]}")
print(sum(g['used'] for g in rows), 'used by a view of', len(rows))
