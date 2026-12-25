"""pl2pl application-layer compiler. Only static labels, IDs and grammar data cross the boundary."""
import argparse, json, re, sys
from pathlib import Path

def emit_ui(src, out, target):
    # Compile the actual Studio source/target selectors into the two application languages.
    data = {}
    for key in ('inputs','targets'):
        body=re.search(r'const '+key+r'=\{([^{}]+)\};',src).group(1)
        fields=re.findall(r"'?([-a-z]+)'?:'([^'\n]+)'",body)
        if len(fields)!=(7 if key=='inputs' else 5):
            raise ValueError('unexpected menu schema')
        data[key]=fields
    windows=target=='rmojo'
    lines=['import rfarea','def main():'] if windows else [
        'from std.python import Python','def main() raises:',
        '    var rfarea = Python.import_module("rf_bridge")']
    for key,items in data.items():
        for i,(ident,label) in enumerate(items):
            literal=json.dumps(label,ensure_ascii=False)
            lines.extend(['    print("'+key+'")','    print("'+ident+'")',
                '    print(rfarea.grid_cell('+str(i)+', 0, '+str(len(items))+'))',
                '    print(rfarea.render_text('+literal+'))'])
    out.write_text('\n'.join(lines)+'\n',encoding='utf-8')

def main():
    p=argparse.ArgumentParser()
    p.add_argument('target',choices=['rmojo','mojo'])
    p.add_argument('input',type=Path)
    p.add_argument('output',type=Path)
    a=p.parse_args()
    if a.output.exists():p.error('choose an unused output path')
    src=a.input.read_text(encoding='utf-8')
    emit_ui(src,a.output,a.target)
if __name__=='__main__':main()
