// Run from the pl2pl checkout after cargo build --locked --bin pl2pl
const fs=require('node:fs'), path=require('node:path'), {spawnSync}=require('node:child_process');
const root=path.resolve(process.argv[2]), exe=process.env.PL2PL||'target/debug/pl2pl';
fs.mkdirSync(root,{recursive:true});
function run(...args){
 const r=spawnSync(exe,['github',...args],{encoding:'utf8',timeout:180000});
 if(r.error)throw r.error;
 return r.status===0;
}
for(const cat of ['web','android','ios','mobile']){
 const file=path.join(root,cat+'-small.json');
 if(!fs.existsSync(file)&&!run('search',cat,file,'size:<3000','license:mit'))throw Error(cat);
 let n=0;
 for(const [i,item] of JSON.parse(fs.readFileSync(file)).items.entries()){
 const dir=path.join(root,item.nameWithOwner.replace('/','__'));
 if(fs.existsSync(dir))continue;
 const disk=fs.statfsSync(root);
 if(disk.bavail*disk.bsize<20*1024**3)process.exit(2);
 const ok=run('get',file,String(i+1),root,'react');
 const report=path.join(dir,'react','report.json');
 const labels=fs.existsSync(report)?JSON.parse(fs.readFileSync(report)).items.length:0;
 const result={cat,name:item.nameWithOwner,stars:item.stargazerCount,ok,labels};
 console.log(result);
 fs.appendFileSync(path.join(root,'runs.ndjson'),JSON.stringify(result)+'\n');
 if(++n===4)break;
 }
}