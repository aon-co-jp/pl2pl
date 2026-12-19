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
const convertPortable=(a,b,src)=>{
 const data=Buffer.from(['sample',a,b,'txt',src].join('\n'));
 const ptr=api.reserve_source(data.length);
 new Uint8Array(api.memory.buffer,ptr,data.length).set(data);
 const size=api.convert(100);
 const [files,notes]=JSON.parse(Buffer.from(api.memory.buffer,api.result_ptr(),size).toString());
 assert(files.length,a+' → '+b+': '+notes.join(' '));
 return files[0][1];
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
 assert.equal(count,{memory:156,calc:1190,heading:42,title:870}[key]);
 console.log(key,count,'directed conversions passed');
}
