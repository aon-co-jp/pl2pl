// node scripts/github-web.cjs ROOT [ISO-DEADLINE]  (one batch without deadline)
const fs=require('node:fs'), path=require('node:path'), {randomInt}=require('node:crypto')
const {execFileSync}=require('node:child_process')
const root=path.resolve(process.argv[2]), end=process.argv[3]?Date.parse(process.argv[3]):0
if(!Number.isFinite(end))throw Error('Invalid deadline')
const exe=path.resolve(process.env.PL2PL||'target/debug/pl2pl')
fs.mkdirSync(root,{recursive:true})
process.chdir(root)
const read=p=>JSON.parse(fs.readFileSync(p,'utf8'))
function call(cmd,...args){
 return execFileSync(cmd,args,{windowsHide:true,encoding:'utf8',timeout:60000,maxBuffer:16*1024**2,
 stdio:['ignore','pipe','pipe'],env:{...process.env,PL2PL_AUTO_UPDATE:'0',GIT_TERMINAL_PROMPT:'0'}})
}
const github=(...args)=>call(exe,'github',...args)
const reason=e=>String(e.stderr||e.message).trim().slice(0,300)
function test(batch){
 const d=fs.statfsSync('.')
 if(d.bavail*d.bsize<20*1024**3)throw Error('Low disk')
 const w=batch.web
 const topic=['web','blog','ecommerce','chat','booking'][randomInt(5)]
 w.topic=topic
 const file=path.resolve(topic+'-'+Math.floor(Date.now()/3600000)+'.json')
 if(!fs.existsSync(file))
  github('search',topic,file,'stars:>=100','size:10..25000','license:mit')
 const rows=read(file).items.filter(x=>x.stargazerCount>=100&&x.licenseInfo?.spdxId==='MIT'&&/^[\w-]+\/[\w.-]+$/.test(x.nameWithOwner))
 if(!rows.length)throw Error('No eligible repository')
 const row=rows[randomInt(rows.length)]
 Object.assign(w,{repo:row.nameWithOwner,stars:row.stargazerCount,rank:rows.indexOf(row)+1,license:row.licenseInfo.spdxId})
 const dir=batch.id, repo=dir+'/source'
 fs.mkdirSync(dir)
 call('git','clone','--depth=1','--no-checkout','--single-branch','https://github.com/'+w.repo+'.git',repo)
 const git=(...args)=>call('git','-C',repo,...args)
 w.commit=git('rev-parse','HEAD').trim()
 for(const [target,name] of Object.entries({react:'Screen.jsx',vue:'Screen.vue',flutter:'screen.dart'})){
  const dest=dir+'/'+target, result={target,labels:0,status:'未対応'}
  w.ui.push(result)
  try{
   github('convert',repo,target,dest)
   const report=read(dest+'/report.json'), body=fs.readFileSync(dest+'/'+name,'utf8')
   const data=body.match(/const labels.*?= (?:<String>)?(\[.*?\]);\r?\n/s)?.[1]
   const labels=report.items.map(x=>x.text)
   result.labels=labels.length
   if(!labels.length||report.commit!==w.commit||!data||JSON.stringify(JSON.parse(target==='flutter'?data.replace(/\\\$/g,'$'):data))!==JSON.stringify(labels))throw Error('Label mismatch')
   result.status='文言一致'
  }catch(e){batch.errors.push([target,reason(e)])}
 }
 const langs={js:'javascript',ts:'typescript',py:'python',php:'php',rb:'ruby',go:'go',java:'java',rs:'rust'}
 const files=git('ls-tree','-rlz','HEAD').split('\0').map(s=>s.match(/^100\d+ blob ([0-9a-f]+)\s+(\d+)\t(.+)\.(js|ts|py|php|rb|go|java|rs)$/))
 .filter(m=>m&&+m[2]>0&&+m[2]<64000&&!/(^|\/)(vendor|node_modules|dist|build|third_party)\/|\.min$|\.d$/.test(m[3]))
 w.files=files.length
 while(files.length&&batch.inputs.length<5){
  const [[,oid,,base,ext]]=files.splice(randomInt(files.length),1)
  const src=git('cat-file','blob',oid)
  if(!/[\0\ufffd]/.test(src))batch.inputs.push({...row,commit:w.commit,path:base+'.'+ext,lang:langs[ext],src})
 }
 if(!batch.inputs.length)batch.errors.push(['matrix','No eligible source files'])
}
function run(){
 if(end&&Date.now()>=end)return
 const batch={id:String(Date.now()),web:{repo:'',ui:[],files:0},inputs:[],errors:[]}
 try{test(batch)}catch(e){batch.errors.push(['download/search',reason(e)])}
 const file=batch.id+'.json'
 fs.writeFileSync(file,JSON.stringify(batch))
 try{
  const summary=JSON.parse(github('matrix',file))
  fs.appendFileSync('runs.ndjson',JSON.stringify({id:batch.id,...batch.web,summary})+'\n')
  console.log(batch.id,batch.web.repo,summary)
 }catch(e){console.error(batch.id,reason(e));process.exitCode=1}
 const next=Number(batch.id)+60000
 if(next<end && Date.now()<end)setTimeout(run,Math.max(0,next-Date.now()))
}
run()


