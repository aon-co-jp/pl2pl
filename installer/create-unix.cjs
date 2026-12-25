// Derive the POSIX converter directly from the checked Rust calculator templates.
const f=require('fs'), {execFileSync:exec}=require('child_process');
const seed="x = 97213\nx += 1729\nprint(x)\nx -= 536\nprint(x)\n";
const from=['cobol','c','cpp','fortran','pascal','php','perl','python'];
const to=['spring','spring-boot','fastapi','axum','poem','python'];
function convert(t){
 return exec(process.argv[2],['convert','python',t],{input:seed,encoding:'utf8'}).replaceAll('\r','')
}
let code='BEGIN {\n';
for(const t of new Set([...from,...to])){
 let lines=convert(t).trimEnd().split('\n');
 let start=lines.findIndex(x=>x.includes('97213'));
 if(start<0||lines[start+2]!==lines[start+4])throw Error(t);
 let p=[lines.slice(0,start).join('\n'),lines[start].replace('97213','#'),lines[start+1].replace('1729','#'),lines[start+2],lines[start+3].replace('536','#'),lines.slice(start+5).join('\n')];
 for(const [i,line] of p.entries()){
 code+='T["'+t+'",'+i+']='+JSON.stringify(line).replaceAll("'",'\\047')+'\n';
 }
}
code+='}\n';
const sh=f.readFileSync('installer/unix.sh','utf8').replace('@@GRAMMAR@@',()=>code);
for(const [os,shell] of [['hpux','/usr/bin/sh'],['solaris','/usr/xpg4/bin/sh'],['linux','/bin/sh']]){
 const path='dist/pl2pl-'+os+'.sh';
 f.writeFileSync(path,sh.replace('#!/bin/sh','#!'+shell),{mode:0o755});
 for(const a of from)for(const b of to){
 const result=exec('/bin/sh',[path,'convert',a,b],{input:convert(a),encoding:'utf8'});
 if(result!==convert(b))throw Error(os+' '+a+'->'+b)
 }
 console.log(path,'48 exact comparisons');
}