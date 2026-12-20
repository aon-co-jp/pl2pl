const fs=require('node:fs'),{execFileSync}=require('node:child_process'),{randomInt}=require('node:crypto');
const langs={cobol:['COBOL','cob cbl cobol'],c:['C','c'],cpp:['C++','cpp cc cxx'],fortran:['Fortran','f f90 f95 for'],pascal:['Pascal','pas pp'],php:['PHP','php'],perl:['Perl','pl pm']};
const end=Date.parse(process.argv[2]);
if(!Number.isFinite(end))throw Error('ISO deadline required');
const call=(cmd,args,timeout=12000)=>execFileSync(cmd,args,{timeout,encoding:'utf8',windowsHide:true,maxBuffer:8e6,stdio:['ignore','pipe','pipe'],env:{...process.env,GIT_TERMINAL_PROMPT:'0',PL2PL_AUTO_UPDATE:'0'}});
function disk(){const d=fs.statfsSync('.');if(d.bavail*d.bsize<20*1024**3)throw Error('low disk')}
function select(lang){
 disk();
 const [label,extensions]=langs[lang],file=lang+'.json';
 if(!fs.existsSync(file)){
 const q='language:'+label+(lang==='php'?' topic:website':'')+' size:10..1500 is:public archived:false fork:false stars:>1 sort:stars-desc';
 const query='query($q:String!){search(query:$q,type:REPOSITORY,first:30){nodes{... on Repository{nameWithOwner stargazerCount licenseInfo{spdxId}}}}}';
 const rows=JSON.parse(call('gh',['api','graphql','--hostname','github.com','-f','query='+query,'-f','q='+q])).data.search.nodes;
 if(!rows.length)throw Error('no candidates');
 fs.writeFileSync(file,JSON.stringify(rows.sort((a,b)=>b.stargazerCount-a.stargazerCount)));
 }
 const rows=JSON.parse(fs.readFileSync(file)),rank=randomInt(rows.length),row=rows[rank],name=row.nameWithOwner;
 if(!/^[a-zA-Z0-9-]+\/[a-zA-Z0-9_.-]+$/.test(name))throw Error('repository');
 const repo='repos/'+name.replace('/','__');
 if(!fs.existsSync(repo))call('git',['clone','--depth=1','--no-checkout','https://github.com/'+name+'.git',repo],20000);
 const git=(...args)=>call('git',['-C',repo,...args]);
 const commit=git('rev-parse','HEAD').trim();
 const files=git('ls-tree','-rlz','HEAD').split('\0').map(s=>s.match(/^100\d+ blob ([0-9a-f]+)\s+(\d+)\t(.+)$/)).filter(m=>m&&+m[2]>0&&+m[2]<64000&&extensions.split(' ').includes(m[3].split('.').pop().toLowerCase()));
 if(!files.length)throw Error(name+' no matching file');
 const [,oid,,path]=files[randomInt(files.length)];
 const src=git('cat-file','blob',oid);
 if(src.includes('\0')||src.includes('\ufffd'))throw Error(name+' binary or unsupported encoding');
 return {lang,rank:rank+1,...row,commit,path,oid,src};
}
function log(data){fs.appendFileSync('real.ndjson',JSON.stringify(data)+'\n')}
function run(){
 const now=Date.now();if(now>=end)return;
 const batch={id:String(now),inputs:[],errors:[],catalog:{}};
 try{
 disk();
 for(const lang of Object.keys(langs)){
 if(Date.now()>=end)break;
 try{batch.inputs.push(select(lang))}catch(e){batch.errors.push([lang,String(e).slice(0,260)])}
 if(fs.existsSync(lang+'.json'))batch.catalog[lang]=JSON.parse(fs.readFileSync(lang+'.json'));
 }
 fs.writeFileSync('batch.json',JSON.stringify(batch));
 const result=call('./real-pl2pl.exe',['github','matrix','batch.json'],30000);
 log({id:batch.id,summary:JSON.parse(result),errors:batch.errors});
 }catch(e){log({id:batch.id,error:String(e).slice(0,300),details:String(e.stderr||'').slice(0,300)})}
 if(process.argv[3]!=='once'&&Date.now()<end)setTimeout(run,Math.max(1000,now+60000-Date.now()));
}
fs.mkdirSync('repos',{recursive:true});run();