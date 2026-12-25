# Only run converter-generated numeric predicates from a trusted pl2pl report.
# No repository checkout, import or JS evaluation.
import json, re, sys, tempfile, subprocess, os
from pathlib import Path
history = json.loads(re.search(r'const historyRows=(.*),get=id',Path(sys.argv[1]).read_text(encoding='utf8')).group(1))
run = next(h for h in history if h['id']==sys.argv[2])
deps = Path(sys.argv[3]).resolve()
cp = (deps/'cp.txt').read_text().strip()
def invoke(*args, **kw):
    subprocess.run(args,check=True,timeout=90,**kw)
fixtures = {
 'page > 1 && !rows.length': [([1,0],False),([2,0],True),([2,1],False)],
 '!sameOriginOpener': [([1],False),([0],True)],
 'width > max': [([40,40],False),([41,40],True)],
 'bytes.length < 64 || bytes.length > FAVICON_MAX_BYTES': [([63,65536],True),([64,65536],False),([65536,65536],False),([65537,65536],True)],
 'text.length > COMMENT_MAX_LENGTH': [([5000,5000],False),([5001,5000],True)]
}
with tempfile.TemporaryDirectory() as td:
    os.chdir(td)
    import shutil
    shutil.copy(deps/'Cargo.toml','Cargo.toml')
    shutil.copy(deps/'Cargo.lock','Cargo.lock')
    Path('src').mkdir()
    Path('src/main.rs').write_text('use axum as _; use poem as _; fn main() {}')
    cache=Path.home()/'.cache'/'pl2pl-guard-target'
    invoke('cargo','build','--locked','--target-dir',str(cache),'-j','3','--quiet')
    report=[]
    for row in run['rows']:
        path,target,fragment=row[3],row[5],row[12]
        rule=next(r for r in fragment['rules'] if r['condition'] in fixtures)
        method=rule['method']
        assert re.fullmatch(r'guard_\d+',method)
        cases=fixtures[rule['condition']]
        code=fragment['code']
        if target in ('spring','spring-boot'):
            Path('Guards.java').write_text(code)
            checks=''.join('if(g.'+method+'(new long[]{'+','.join(map(str,v))+'})!='+str(b).lower()+')throw new AssertionError();' for v,b in cases)
            Path('Check.java').write_text('package migration; public class Check { public static void main(String[] args) {try(var ctx=new org.springframework.context.annotation.AnnotationConfigApplicationContext(Guards.class)){var g=ctx.getBean(Guards.class);'+checks+'}}}')
            invoke('javac','-proc:none','-cp',cp,'-d','.','Guards.java','Check.java')
            invoke('java','-cp','.:{}'.format(cp),'migration.Check')
        elif target=='fastapi':
            checks=''.join(f'assert app.state.guards.{method}({v}) is {b}\n' for v,b in cases)
            Path('check.py').write_text(code+checks)
            invoke('python3','check.py',env={**os.environ,'PYTHONPATH':str(deps/'pydeps'),'PYTHONOPTIMIZE':'0'})
        else:
            assert target in ('axum','poem')
            checks=''.join(f'assert_eq!(Guards.{method}(&{v}),{str(b).lower()});' for v,b in cases)
            Path('src/main.rs').write_text(code+'fn main(){'+checks+'}')
            invoke('cargo','run','--locked','--target-dir',str(cache),'-j','3','--quiet')
        report.append(dict(code=code,path=path,target=target,condition=rule['condition'],passed=len(cases)))
        print(path,target,len(cases),flush=True)
    assert len(report)==25 and len({(r['path'],r['target']) for r in report})==25
    Path(sys.argv[4]).write_text(json.dumps(dict(id=run['id'],scope='numeric predicates only',checks=report),indent=2))
    print(len(report),sum(r['passed'] for r in report))




