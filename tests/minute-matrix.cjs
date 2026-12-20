const fs=require('node:fs'),{execFileSync}=require('node:child_process');
const end=Date.parse(process.argv[2]);
if(!Number.isFinite(end))throw Error('supply ISO end time');
process.env.PL2PL_AUTO_UPDATE='0';
const log='minute.ndjson';
function convert(a,b,file){
 return execFileSync('./minute-pl2pl.exe',['portable',a,b,file],{encoding:'utf8',timeout:4000,windowsHide:true,stdio:['ignore','pipe','pipe']}).replaceAll('\r','');
}
function tick(){
 const now=Date.now(), n=Math.floor(now/60000);
 if(now>=end)return;
 const disk=fs.statfsSync('.');
 if(disk.bavail*disk.bsize<20*1024**3)return;
 const record={at:new Date(now).toISOString(),passed:0,errors:[]};
 const seed='x = '+(n%971)+'\nx += '+(n%101)+'\nprint(x)\nx -= '+(n%1723)+'\nprint(x)\n';
 fs.writeFileSync('minute.py',seed);
 const targets=['spring','spring-boot','fastapi','axum','poem'];
 try{
 const baseline=targets.map(t=>convert('python',t,'minute.py'));
 for(const a of ['cobol','c','cpp','fortran','pascal','php','perl']){
 if(Date.now()>=end)break;
 let text=convert('python',a,'minute.py');
 if(a==='cobol')text=text.toLowerCase();
 if(['pascal','fortran'].includes(a))text=text.toUpperCase();
 fs.writeFileSync('minute.src','\ufeff'+text.replaceAll('\n','\r\n'));
 for(const [i,t] of targets.entries()){
 if(Date.now()>=end)break;
 if(convert(a,t,'minute.src')===baseline[i])record.passed++;
 else record.errors.push(a+'->'+t);
 }
 }
 }catch(e){record.errors.push(String(e).slice(0,300))}
 fs.appendFileSync(log,JSON.stringify(record)+'\n');
 const next=now+60000;
 if(next<end)setTimeout(tick,Math.max(100,next-Date.now()));
}
tick();