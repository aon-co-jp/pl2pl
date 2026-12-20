// No dependencies, builds or scripts from sampled repositories are run.
// Build pl2pl_browser.wasm first. See docs/GITHUB-SAMPLES.md.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const assert=require('node:assert/strict');
const root=path.resolve(process.argv[2]||'.github-samples');
const repos=require('./github-samples.json');
const {convertPortable:convert}=require('../webpage/converter/test.cjs');
const profiles=require('../webpage/converter/profiles.js')();
const languages=Object.keys(profiles.bridge.formats);
const views=Object.keys(profiles.heading.formats);
const summary=[];
const failed=[];
const results=[];
const extMap={jsp:'jsp',py:'python',java:'java',js:'javascript',ts:'typescript',mojo:'mojo',css:'css3',html:'html5',vue:'vue',svelte:'svelte',jsx:'react',tsx:'react',php:'php'};
for(const {repo,oid,stars,pattern,flags} of repos){
 const cwd=path.join(root,repo.replace('/','_'));
 const git=(args,input)=>cp.execFileSync('git',args,{cwd,input,maxBuffer:128*1024*1024,env:{...process.env,GIT_TERMINAL_PROMPT:'0',GIT_NO_LAZY_FETCH:'1'}});
 if(!fs.existsSync(cwd)){
   fs.mkdirSync(cwd,{recursive:true});
   git(['init','-q']);
   git(['remote','add','origin','https://github.com/'+repo+'.git']);
 }
 assert.equal(git(['remote','get-url','origin']).toString().trim(),'https://github.com/'+repo+'.git');
 if(process.argv.includes('--fetch'))git(['fetch','--no-tags','--depth=1','--filter=blob:none','origin',oid]);
 const filter=new RegExp(pattern,flags);
 const list=git(['ls-tree','-r',oid]).toString().split('\n').filter(x=>x.startsWith('100')).map(x=>x.split('\t'))
   .filter(([,p])=>filter.test(p)&&/^[\w./-]+$/.test(p)&&!p.includes('..')&&!/\.min\.|compiled|vendor|bundle|node_modules|generated/.test(p));
 const selected=list.length>360?Array.from({length:360},(_,i)=>list[Math.floor(i*list.length/360)]):list;
 assert(selected.length,repo);
 const ids=selected.map(([a])=>a.split(' ')[2]);
 if(process.argv.includes('--fetch')){
   for(let i=0;i<ids.length;i+=160)git(['-c','fetch.negotiationAlgorithm=noop','fetch','-q','--no-tags','--no-write-fetch-head','origin',...ids.slice(i,i+160)]);
 }
 const bytes=git(['cat-file','--batch'],ids.join('\n')+'\n');
 let offset=0;
 const stats={repo,stars,oid,files:selected.length,wholeTested:0,wholePassed:0,wholePages:0,headings:0,expressions:0,unsupported:0,skipped:0};
 function exercise(kind,s,file,line){
   const source=kind==='heading'?'html':'expr';
   let canonical;
   try{canonical=convert(source,source,s)}catch(e){
     if(e.code!=='ERR_ASSERTION')throw e;
     stats.unsupported++;
     return;
   }
   for(const target of kind==='heading'?views:languages){
     if(target===source)continue;
     const emitted=convert(source,target,s);
     try{assert.equal(convert(target,source,emitted),canonical)}
     catch(e){failed.push({repo,file,line,target});throw e}
   }
   stats[kind==='heading'?'headings':'expressions']++;
   results.push({repo,file,line,kind,commit:oid});
 }
 for(const [index,[,file]] of selected.entries()){
   const end=bytes.indexOf(10,offset);
   const [oid,kind,len]=bytes.toString('ascii',offset,end).split(' ');
   assert.equal(oid,ids[index]);assert.equal(kind,'blob',file);
   const blob=bytes.subarray(end+1,end+1+Number(len));
   offset=end+2+Number(len);
   if(blob.length>1048576||blob.includes(0)){stats.skipped++;continue}
   let text;
   try{text=new TextDecoder('utf-8',{fatal:true}).decode(blob)}catch{stats.skipped++;continue}
   const ext=file.split('.').pop();
   const mode=extMap[ext];
   if(mode){
     stats.wholeTested++;
     let converted;
     try{converted=convert('expr-'+mode,'expr',text)}catch(e){if(e.code!=='ERR_ASSERTION')throw e}
     if(converted){
       const back=convert('expr','expr-'+mode,converted);
       assert.equal(convert('expr-'+mode,'expr',back),converted);
       stats.wholePassed++;
     }else{
       const page={js:"react",jsx:"react",tsx:"react",svelte:"svelte",vue:"vue",html:"html",jsp:"jsp",php:"php"}[ext];
       if(page){
         let html;
         try{html=convert("page-"+page,"page-html",text)}catch(e){if(e.code!=="ERR_ASSERTION")throw e}
         if(html){
           for(const key of Object.keys(profiles.page.formats)){
             const body=convert("page-"+page,key,text);
             assert.equal(convert(key,"page-html",body),html);
           }
           stats.wholePassed++;stats.wholePages++;
           results.push({repo,file,kind:"component",commit:oid});
         }
       }
     }
   }
   // Candidate fragments, including examples inside comments/strings.
   for(const [i,line] of text.split(/\r?\n/).entries()){
     if(line.length>4096)continue;
     for(const h of line.matchAll(/<h1>[^<>]{1,180}<\/h1>/g))exercise('heading',h[0],file,i+1);
     const expression=line.match(/(?:^|\s)(?:return\s+|=\s*|:\s*)([()0-9. \t+*/-]+?)\s*;?\s*(?:(?:\/\/|#).*)?$/)?.[1];
     if(expression&&/\d/.test(expression)&&/[0-9)]\s*[-+*/]/.test(expression))exercise('expression',expression,file,i+1);
   }
 }
 summary.push(stats);
 console.log(JSON.stringify(stats));
}
fs.writeFileSync(path.join(root,'summary.json'),JSON.stringify({summary,results,failed},null,2));
assert.equal(failed.length,0);
