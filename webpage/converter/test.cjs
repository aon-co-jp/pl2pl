// Run after building the wasm32 release artifact.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const from = file => fs.readFileSync(path.join(__dirname,file));
const wasm = new WebAssembly.Module(from('target/wasm32-unknown-unknown/release/pl2pl_browser.wasm'));
assert.deepEqual(WebAssembly.Module.imports(wasm),[]);
const examples = {
 c:'int main() {\n  int x = 42;\n  return 0;\n}',
 py:'print(42)',
 rs:'fn main() {\n    let x: i32 = 42;\n    println!("{}", x);\n}',
 bas:'10 PRINT 42',
 f90:'program sample\ninteger :: x\nx = 42\nprint *, x\nend program sample',
 cpp:'int main() {\n    int x = 42;\n    return 0;\n}',
 vba:'Sub Example()\nDim x As Integer\nx = 42\nDebug.Print x\nEnd Sub',
 go:'package main\nimport "fmt"\nfunc main() {\n    fmt.Println(42)\n}',
 cs:'class Program {\n    static void Main() {\n        System.Console.WriteLine(42);\n    }\n}',
 fs:'let x = 42\nprintfn "%d" x',
 js:'const x = 42;\nconsole.log(x);'
};
const cases = {
 c2rust:['c','rs'], py2rust:['py','rs'], c2py:['c','py'], rust2py:['rs','py'],
 basic2rust:['bas','rs'], f2c:['f90','c'], c2f:['c','f90'], c2cpp:['c','cpp'],
 cpp2c:['cpp','c'], rust2c:['rs','c'], rust2f:['rs','f90'], c2go:['c','go'],
 rust2go:['rs','go'], vba2py:['vba','py'], f2rust:['f90','rs'], go2rust:['go','rs'],
 cs2rust:['cs','rs'],fs2rust:['fs','rs'],vcpp2rust:['cpp','rs'],js2rust:['js','rs']
};
const allOptions = [...from('picker.html').toString().matchAll(/data-mode="(\d+)" data-command="([a-z0-9-]+)" data-ext="([^"]+)"/g)];
const options=allOptions.filter(m=>Number(m[1])<20);
assert.equal(new Set(allOptions.map(m=>m[1])).size,30);
assert.equal(new Set(options.map(m=>m[2])).size,20);
for(const [,id,cmd,extensions] of options){
 const api=new WebAssembly.Instance(wasm).exports;
 const [input,output]=cases[cmd];
 assert(extensions.split(' ').includes(input));
 const data=Buffer.from('sample.'+input+'\n'+examples[input]);
 const start=api.reserve_source(data.length);
 new Uint8Array(api.memory.buffer,start,data.length).set(data);
 const size=api.convert(Number(id));
 const [files,notes,runtime]=JSON.parse(Buffer.from(api.memory.buffer,api.result_ptr(),size).toString());
 assert.equal(files[0][0],'sample.'+output,cmd);
 assert(files[0][1].includes('42'),cmd+' lost sample value');
 assert.equal(Boolean(runtime),cmd==='vba2py');
 console.log(cmd,files[0][0],notes.length);
}
module.exports={examples,cases};

const api=new WebAssembly.Instance(wasm).exports;
const memorySample=from('../../tests/buffers.mojo').toString();
function run(cmd,src){
 const option=allOptions.find(m=>m[2]===cmd);
 const data=Buffer.from('sample.'+option[3]+'\n'+src);
 const ptr=api.reserve_source(data.length);
 new Uint8Array(api.memory.buffer,ptr,data.length).set(data);
 assert.equal(api.count_lines(),data.toString().split('\n').length);
 const size=api.convert(+option[1]);
 const [files,notes]=JSON.parse(Buffer.from(api.memory.buffer,api.result_ptr(),size).toString());
 assert(files.length,notes.join(' '));
 return files[0][1];
}
const memExamples={rmojo:memorySample};
for(const fmt of ['mem-fortran','mem-fortran-rust'])memExamples[fmt]=run('rmojo-to-'+fmt,memorySample);
memExamples['mem-rust']=run('mem-fortran-to-mem-rust',memExamples['mem-fortran']);
for(const [,id,cmd] of allOptions.filter(m=>+m[1]>=20)){
 const [a,b]=cmd.split('-to-');
 assert.equal(run(cmd,memExamples[a]),memExamples[b]);
 console.log(cmd,'OK');
}
assert(api.estimate_mib(1048576,1048576,1,50000)>api.estimate_mib(10,10,1,1));
module.exports.memExamples=memExamples;

const profiles=require('./profiles.js')();
const convertPortable=(a,b,src,reject=false,allFiles=false)=>{
 const data=Buffer.from(['sample',a,b,'txt',src].join('\n'));
 const ptr=api.reserve_source(data.length);
 new Uint8Array(api.memory.buffer,ptr,data.length).set(data);
 const size=api.convert(100);
 const [files,notes]=JSON.parse(Buffer.from(api.memory.buffer,api.result_ptr(),size).toString());
 if(reject){assert.equal(files.length,0,src);assert(notes.length);return}
 assert(files.length,a+' → '+b+': '+notes.join(' '));
 return allFiles?files:files[0][1];
};
for(const [key,p] of Object.entries(profiles)){
 const ids=Object.keys(p.formats);
 const templates=Object.fromEntries(ids.map(id=>[id,convertPortable(p.seed,id,p.example)]));
 let count=0;
 for(const a of ids)for(const b of ids){
   if(a===b)continue;
   assert.equal(convertPortable(a,b,templates[a]),templates[b],a+' → '+b);
   count++;
 }
 assert.equal(count,{memory:156,calc:1190,heading:42,title:870,bridge:992,page:240}[key]);
 console.log(key,count,'directed conversions passed');
}

// Exercise both signs, zero and multiple prints in every calculator direction.
const languages=Object.keys(profiles.calc.formats);
const program='x = 3\nx -= 8\nprint(x)\nx += 5\nprint(x)\nx += 42\nprint(x)';
const samples=languages.map(id=>convertPortable('python',id,program));
for(const [i,a] of languages.entries()){
 for(const [j,b] of languages.entries()){
   if(a!==b)assert.equal(convertPortable(a,b,samples[i]),samples[j],a+' → '+b);
 }
 for(const statement of ['x += 0.5','x *= 3','x /= 2','x += 1/3','x /= 0','x += (1.5 + 2) * 3 / 4','x += 999999999']){
   convertPortable('python',a,'x = 2\n'+statement+'\nprint(x)',true);
 }
}
assert.equal(convertPortable('rust','python',samples[languages.indexOf('rust')]).trim(),program);
console.log('1190 signed add/subtract conversions and 245 rejection checks passed');

const formula=require('./formula.js');
const checks={
 '0.1+0.2':'3/10','(1.5 + 1/3) × 2^2':'22/3','-2^2':'-4','2**3**2':'512',
 '(-2)^-3':'-1/8','abs(-3/4) ÷ .5':'3/2','１＋２×３':'7','6/-8':'-3/4',
 '1/3+2/3':'1','0/7':'0','-999999999/999999998':'-999999999/999999998'
};
for(const [expr,expected] of Object.entries(checks)){
 const {source,result}=formula(expr);
 assert.equal(result,expected);
 for(const lang of languages){
   const code=convertPortable('python',lang,source);
   assert.equal(convertPortable(lang,'python',code).trim(),source.trim(),lang);
 }
}
for(const invalid of ['','1/0','0^-1','0^0','2^33','2^.5','1 2','(1','1)','1;alert(1)','1/1000000000','1'.repeat(513)])assert.throws(()=>formula(invalid));
console.log('11 formulas × 35 languages round-tripped, 12 invalid expressions rejected');

const {advancedMath}=formula;
for(const [mode,a,b,expected] of [
 ['diff','1,2,3','','6*x+2'],['diff','7','','0'],['diff','0,0,-1/2','','-x'],
 ['primitive','1,2,3','','x^3+x^2+x + C'],['primitive','0','','C'],
 ['integral','1,2,3','0,1','3'],['integral','0,0,1','1,0','-1/3'],
 ['integral','0,1','-1/2,0.5','0'],['add','1,2,3','4,5,6','[5, 7, 9]'],
 ['subtract','1/2,2','.25,3','[1/4, -1]'],['dot','1,2,3','4,5,6','32'],
 ['cross','1,2,3','4,5,6','[-3, 6, -3]'],['cross','1,0,0','1,0,0','[0, 0, 0]']
])assert.equal(advancedMath(mode,a,b),expected);
for(const args of [['cross','1,2','2,3'],['dot','1','2,3'],['integral','1','0'],['diff','1,,2'],['diff','1/0'],['diff','1,'.repeat(16)+'1']])assert.throws(()=>advancedMath(...args));
console.log('19 polynomial and vector checks passed');

const calculationCases=require('./fortran-test.cjs');
const vm=require('node:vm');
for(const [mode,a,b,want] of calculationCases){
 const values=[];
 vm.runInNewContext(formula.numericProgram('javascript',mode,a,b),{console:{log:x=>values.push(x)}},{timeout:1000});
 assert.equal(values.length,want.length);
 want.forEach((v,i)=>assert(Math.abs(values[i]-v)<1e-12));
 const native=[...languages,'fortran'].filter(lang=>formula.numericProgram(lang,mode,a,b));
 assert.equal(native.length,36);
}
console.log('36 emitters, 14 JavaScript calculations passed');

module.exports.convertPortable=convertPortable;
for(const expr of ['1/0','1;alert(1)','2**3','x + 1','()','1 // 2','1<!--2','1--3'])convertPortable('expr','expr-html5',expr,true);
convertPortable('expr-python','expr-java','print(1)\nprint(2)',true);

for(const prefix of ['page','expr']){
  const seed=prefix==='page'?'page-html':'expr';
  const src=prefix==='page'?'<p>Tokyo 2026</p>':'(1.5 + 1/3) * 2';
  for(const id of ['servlet','javax-servlet','spring','struts1','struts2']){
    const target=prefix+'-'+id;
    const files=convertPortable(seed,target,src,false,true);
    assert.match(files[0][0],/^sample\/Result(Servlet|Controller|Action)\.java$/);
    assert.equal(files[1][0],'sample/WEB-INF/result.jsp');
    assert(files[1][1].includes(prefix==='page'?'<p>':'<output>'));
    assert.equal(files.length,id==='struts2'?3:2);
    for(const rust of ['rfarea','rporea','reaxt']){
      const view=convertPortable(target,prefix+'-'+rust,files[0][1]);
      assert.equal(convertPortable(prefix+'-'+rust,target,view),files[0][1]);
    }
  }
}
for(const input of ['<h1>A</h1><h1>B</h1>','<p onclick="bad()">X</p>','<h1>$'+'{name}</h1>']){
  convertPortable('page-jsp','page-rfarea',input,true);
}
console.log('Java MVC bundles and Rust view round trips passed');
module.exports.javaBundle=(a,b,s)=>convertPortable(a,b,s,false,true);

for(const mode of ['expr','page']){
 for(const id of ['spring-boot','terasoluna']){
   const prefix=mode+'-';
   const files=module.exports.javaBundle(mode==='expr'?'expr':'page-html',prefix+id,mode==='expr'?'(1.5 + 1/3) * 2':'<h1>Tokyo 2026</h1>');
   assert.equal(files.length,2);
   assert.equal(files[0][0],'sample/src/main/java/example/web/ResultController.java');
   assert.equal(files[1][0],id==='spring-boot'?'sample/src/main/resources/templates/result.html':'sample/src/main/webapp/WEB-INF/views/result/show.jsp');
   assert(files[1][1].includes(id==='spring-boot'?'th:text="$'+'{result}"':'$'+'{requestScope.result}'));
   for(const k of ['rfarea','rporea']){
     const view=convertPortable(prefix+id,prefix+k,files[0][1]);
     assert.equal(convertPortable(prefix+k,prefix+id,view),files[0][1]);
   }
 }
}
console.log('Spring Boot and TERASOLUNA bundles passed');
