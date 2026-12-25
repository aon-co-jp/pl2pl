"""Check locally generated pl2pl modules against independent fixture values."""
import json, os, re, shutil, subprocess, sys, tempfile, time
from pathlib import Path
root, deps = map(lambda s: Path(s).resolve(), sys.argv[1:3])
bindings = sys.argv[3:] == ['bindings']
batch=json.loads((root/('bindings-input.json' if bindings else 'modules-ready.json')).read_text())
history=json.loads(re.search(r'const historyRows=(.*),get=id',(root/'results.html').read_text()).group(1))
run=next(h for h in history if h['id']==batch['id'])
assert run['web']['commit']==('5be6355ace5094d25084aed30ef96f22063a7506' if bindings else 'c65309c9d6eead436e8213973f5349695a7f6adc')
colors=[('Black','#000000'),('Brown','#6F3E18'),('Yellow','#D4BE8D'),('Gray','#838383'),('White','#F3F3F3'),('Blue','#0F73AD')]
expected=''.join(f'{i}|{n}|{c}\n' for i,(n,c) in enumerate(colors,1))
cp=(deps/'cp.txt').read_text().strip()
def run_cmd(*args,**kw):
    return subprocess.run(args,stdout=subprocess.PIPE,check=True,text=True,timeout=120,**kw).stdout
batch['file_checks']={}
with tempfile.TemporaryDirectory() as wd:
    os.chdir(wd)
    for f in ['Cargo.toml','Cargo.lock']:
        shutil.copy(deps/f,f)
    Path('src').mkdir()
    for row in run['rows']:
        if not row[6]: continue
        path,target,code=row[3],row[5],row[13]
        wrap=path=='src/utils/markup.ts'
        if bindings: assert path=='redux-demo/client/redux/constant/index.js'
        else: assert wrap or path=='src/utils/data/products-colors.ts'
        reference='<x>&\n\n' if wrap else expected
        if bindings:
            reference=''.join(k+'='+k.lower()+'\n' for k in ['ADD_TO_DO','ADD_TO_DO_CUSTOM','ADD_TO_DO_PROMISE','ADD_TO_DO_THUNK'])
        if target in ['spring','spring-boot']:
            Path('WebModule.java').write_text(code)
            body='for(String s:new String[]{"<x>&",""})System.out.println(m.apply(s).get("__html"));' if wrap else 'for(var r:m.entries) System.out.println(r.get("id")+"|"+r.get("label")+"|"+r.get("color"));'
            if bindings: body='new java.util.TreeMap<>(m.bindings).forEach((k,v)->System.out.println(k+"="+v));'
            ctx='new org.springframework.context.annotation.AnnotationConfigApplicationContext(WebModule.class)'
            setup=''
            if target=='spring-boot':
                setup='var app=new org.springframework.boot.SpringApplication(WebModule.class);app.setWebApplicationType(org.springframework.boot.WebApplicationType.NONE);app.setBannerMode(org.springframework.boot.Banner.Mode.OFF);app.setLogStartupInfo(false);'
                ctx='app.run()'
            Path('Check.java').write_text('package migration; public class Check { public static void main(String[] args){'+setup+'try(var ctx='+ctx+'){ var m=ctx.getBean(WebModule.class);'+body+'}}}')
            run_cmd('javac','-proc:none','-cp',cp,'-d','.','WebModule.java','Check.java')
            actual=run_cmd('java','-cp','.:'+cp,'migration.Check')
        elif target=='fastapi':
            body='for s in ["<x>&",""]: print(app.state.apply(s)["__html"])' if wrap else 'for r in app.state.entries: print(r["id"],r["label"],r["color"],sep="|")'
            if bindings: body='for k,v in sorted(app.state.bindings.items()): print(k+"="+v)'
            Path('check.py').write_text(code+body)
            actual=run_cmd('python3','check.py',env={**os.environ,'PYTHONPATH':str(deps/'pydeps')})
        else:
            assert target in ['axum','poem']
            init='let m=state().0;' if target=='axum' else 'let _route=attach(poem::Route::new());let m=WebModule;'
            body='for s in ["<x>&",""] {println!("{}",m.apply(s)["__html"]);}' if wrap else 'for r in m.entries(){println!("{}|{}|{}",r["id"],r["label"],r["color"]);}'
            if bindings: body='for (k,v) in m.bindings(){println!("{}={}",k,v);}'
            Path('src/main.rs').write_text(code+'fn main(){'+init+body+'}')
            actual=run_cmd('cargo','run','--locked','--quiet','--target-dir',str(Path.home()/'.cache/pl2pl-guard-target'))
        if actual!=reference: raise ValueError((target,path,reference,actual))
        batch['file_checks'].setdefault(path,{})[target]=dict(code=code,expected=reference,actual=actual)
        print(path,target,'OK',flush=True)
assert sum(map(len,batch['file_checks'].values()))==(5 if bindings else 10)
batch['id']=str(int(time.time()*1000))
(root/('bindings-verified.json' if bindings else 'module-verified.json')).write_text(json.dumps(batch))

