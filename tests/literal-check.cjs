// Run inside the prepared matrix directory, with the executable and fixture clone as arguments.
const fs=require('node:fs'),{execFileSync:exec}=require('node:child_process'),path=require('node:path');
const [exe,repo]=process.argv.slice(2);
process.env.PL2PL_AUTO_UPDATE='0';
const git=(...a)=>exec('git',['-C',repo,...a],{encoding:'utf8'});
const commit=git('rev-parse','HEAD').trim();
if(commit!=='a152253b102999bf31988fef077101022e2ad1a5')throw Error('unreviewed fixture revision');
const files={c:'c/C.c',cpp:'c/C++.cpp',cobol:'c/COBOL.cbl',fortran:'f/Fortran.f90',pascal:'p/Pascal.p',perl:'p/Perl.pl',php:'p/PHP.php'};
const batch={id:String(Date.now()),inputs:[],errors:[],checks:{}};
fs.mkdirSync('examples',{recursive:true});
let modules='',run='';
for(const [lang,file] of Object.entries(files)){
 const src=git('show',commit+':'+file);
 const expected=(lang==='fortran'?' ':'')+'Hello World'+(lang==='cobol'?'.':'')+(lang==='php'?'':'\n');
 batch.inputs.push({lang,path:file,commit,nameWithOwner:'leachim6/hello-world',stargazerCount:12078,src});
 fs.writeFileSync(lang+'.source',src);
 fs.writeFileSync(lang+'.expected',expected);
 for(const target of ['spring','spring-boot','fastapi','axum','poem']){
 const tag=lang+'_'+target.replace('-','_');
 const code=exec(exe,['portable',lang,target,lang+'.source'],{encoding:'utf8'});
 batch.checks[tag]={code,expected};
 if(target.startsWith('spring')){
 fs.mkdirSync(tag,{recursive:true});fs.writeFileSync(tag+'/Calculation.java',code);
 }else if(target==='fastapi')fs.writeFileSync(tag+'.py',code);
 else{
 modules+='mod '+tag+' {\n'+code+'}\n';
 run+=(target==='axum'?'let f = '+tag+'::state().0;':'let _route = '+tag+'::attach(poem::Route::new()); let f = '+tag+'::calculate;')+'\nstd::fs::write("'+tag+'.actual",f().concat()).unwrap();\n';
 }
 }
}
fs.writeFileSync('examples/literals.rs',modules+'fn main(){\n'+run+'}\n');
fs.writeFileSync('fixture-batch.json',JSON.stringify(batch));
exec('cargo',['run','--offline','--example','literals'],{stdio:'inherit'});
exec('wsl.exe',['-d','Ubuntu-24.04','--exec','bash','literal-check.sh'],{stdio:'inherit'});
for(const [tag,item] of Object.entries(batch.checks)){
 item.actual=fs.readFileSync(tag+'.actual','utf8');
 if(item.expected!==item.actual)throw Error(tag+' output mismatch');
}
fs.writeFileSync('checked.json',JSON.stringify(batch));
console.log(Object.keys(batch.checks).length,'outputs matched');