const fs=require('node:fs'),path=require('node:path'),{execFileSync}=require('node:child_process');
const [root,out]=process.argv.slice(2);
fs.mkdirSync(out,{recursive:true});
for(const file of fs.readdirSync(root).filter(s=>/^(web|android|ios|mobile)(-small)?\.json$/.test(s))){
 const catalog=JSON.parse(fs.readFileSync(path.join(root,file)));
 for(const row of catalog.items){
 const dir=path.join(root,row.nameWithOwner.replace('/','__'));
 for(const sub of ['preview','react','vue','flutter']){
 const report=path.join(dir,sub,'report.json');
 if(!fs.existsSync(report))continue;
 const {commit,items}=JSON.parse(fs.readFileSync(report));
 if(!/^[a-f0-9]{40}$/.test(commit))throw Error(commit);
 const sample={commit,count:items.length};
 // Only publish short UI examples from explicitly selected public samples.
 if(items.length&&['nelsonlaidev/nelsonlai.dev','yashitanamdeo/yashitanamdeo.github.io','clementwzk/OpenCalc','YangDai2003/Multi-Calculator-Android'].includes(row.nameWithOwner)){
 sample.labels=items.map(i=>i.text).filter(t=>t.length<=24).slice(0,8);
 sample.notice=execFileSync('git',['-C',path.join(dir,'source'),'show',commit+':LICENSE'],{encoding:'utf8'});
 }
 row.download=sample;
 break;
 }
 }
 fs.writeFileSync(path.join(out,file),JSON.stringify(catalog));
}