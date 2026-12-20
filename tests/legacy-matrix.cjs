const fs=require('node:fs'),{execFileSync}=require('node:child_process'),path=require('node:path');
const exe=path.resolve(process.argv[2]);
process.env.PL2PL_AUTO_UPDATE='0';
function convert(a,b,p){return execFileSync(exe,['portable',a,b,p],{encoding:'utf8'}).replaceAll('\r','')}
const langs=['cobol','c','cpp','fortran','pascal','php','perl'];
const ext=['cob','c','cpp','f90','pas','php','pl'];
fs.writeFileSync('seed.py','x = 5\nx += 37\nprint(x)\nx -= 50\nprint(x)\n');
let modules='',tests='';
for(const [i,a] of langs.entries()){
 const src='seed.'+ext[i];
 fs.writeFileSync(src,convert('python',a,'seed.py'));
 for(const t of ['spring','spring-boot','fastapi','axum','poem']){
 const code=convert(a,t,src);
 if(t.startsWith('spring')){
 const dir=a+'-'+t;
 fs.mkdirSync(dir,{recursive:true});
 fs.writeFileSync(dir+'/Calculation.java',code);
 }else if(t==='fastapi')fs.writeFileSync('fast_'+a+'.py',code);
 else{
 const name=t+'_'+a;
 modules+='mod '+name+' {\n'+code+'}\n';
 tests+=(t==='axum'?'let calc = '+name+'::state().0;':'let _endpoint = '+name+'::attach(poem::Route::new()); let calc = '+name+'::calculate;')+'\nassert_eq!(calc(),vec![42,-8]); println!("'+a+' '+t+' OK");\n';
 }
 }
}
fs.writeFileSync('src/main.rs',modules+'fn main(){\n'+tests+'}\n');