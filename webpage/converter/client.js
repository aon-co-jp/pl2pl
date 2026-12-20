(()=>{
 const el=id=>document.getElementById(id);
 const route=el('route'),project=el('project'),btn=el('start-convert'),status=el('conversion-status'),download=el('download-zip');
 let all=[],entries=[],worker,timer,generation=0;
 function clearResult(){
   generation++;
   el('exclude-file').hidden=true;
   clearTimeout(timer);
   if(worker)worker.terminate();
   worker=null;
   if(download.hasAttribute('href'))URL.revokeObjectURL(download.href);
   download.removeAttribute('href');
   download.hidden=true;
   status.textContent='';
   el('picker-fields').disabled=false;
   el('cancel-convert').hidden=true;
 }
 let required=0,warning='',scanner;
 function wasmBytes(){
   return Uint8Array.from(atob(el('converter-wasm').textContent),c=>c.charCodeAt(0)).buffer;
 }
 function displayEstimate(){
   const output=el('estimate');
   warning='';
   if(!required){output.textContent='';return}
   const field=el('available');
   const free=field.value===''?null:Number(field.value);
   const device=Number(navigator.deviceMemory||0)*1024;
   const lines=['open-cpu · 推定必要メモリ / Estimated RAM: '+required+' MiB'];
   if(free!==null && Number.isFinite(free)&&free>=0){
     lines.push('入力した空き容量 / Available (entered): '+free+' MiB');
     if(required>=free*0.8){
       const shortage=Math.ceil(Math.max(0,required-free));
       warning='警告：メモリ不足のおそれがあります。推定不足分 '+shortage+' MiB。対象を分けてください。\nWARNING: Low memory risk. Estimated shortfall: '+shortage+' MiB. Split the input.';
     }
   }else{
     lines.push('ブラウザーから空き容量は取得できません。 / Available RAM is unknown.');
     if(device){
       lines.push('端末総容量の概算 / Approximate device RAM: '+device+' MiB');
       if(required>=device/2)warning='警告：推定必要量が端末総容量の半分以上です。\nWARNING: Estimated use is at least half of approximate device memory.';
     }else if(required>=256){
       warning='警告：空きメモリを確認してください。\nWARNING: Check available RAM before continuing.';
     }
   }
   if(warning)lines.push(warning);
   output.style.borderInlineStart=warning?'5px solid #cc6800':'';
   output.style.whiteSpace='pre-line';
   output.textContent=lines.join('\n');
 }
 el('available').oninput=displayEstimate;
 function failed(item,msg){
   status.textContent=msg;
   const button=el('exclude-file');
   if(!item||entries.length<2)return;
   button.hidden=false;
   button.onclick=()=>{
     item.excluded=true;
     refresh();
     status.textContent=item.path+' を外しました。対象を確認して再度変換してください。';
   };
 }
 async function scan(list,total,id){
   const output=el('estimate');
   let current;
   try{
     output.textContent='変換前のメモリ確認 / Checking memory…';
     scanner ||= WebAssembly.instantiate(wasmBytes()).then(r=>r.instance.exports);
     const api=await scanner;
     let lines=0,largest=0;
     for(const item of list){
       current=item;
       const {file}=item;
       if(generation!==id)return;
       const chunk=new Uint8Array(await file.arrayBuffer());
       if(generation!==id)return;
       current=null;
       const addr=api.reserve_source(chunk.length);
       new Uint8Array(api.memory.buffer,addr,chunk.length).set(chunk);
       lines+=api.count_lines();
       largest=Math.max(largest,chunk.length);
     }
     required=api.estimate_mib(total,largest,list.length,lines);
     displayEstimate();
     btn.disabled=false;
   }catch(e){
     if(id===generation&&current)failed(current,current.path+' を読み込めません。');
     if(id===generation)output.textContent='事前確認に失敗しました。再選択してください。 / Preflight failed. Select files again.';
   }
 }

 const profiles=portableProfiles();
 const kind=el('kind'),from=el('from'),to=el('to');
 const displayNames={c:'C',cpp:'C++',csharp:'C#',fsharp:'F#',vba:'VBA',javascript:'JavaScript',typescript:'TypeScript',php:'PHP',cobol:'COBOL',rmojo:'RMojo',html:'HTML',rfarea:'RFaRea',rpoem:'RPoem',rporea:'RPoRea','mem-fortran':'Fortran 配列','mem-fortran-rust':'Fortran + Rust ABI','mem-rust':'Rust スライス'};
 function label(id){
   const k=id.replace(/^(mem|expr|page)-/,'');
   const webNames={jsp:'JSP',servlet:'Jakarta Servlet','javax-servlet':'Javax Servlet',spring:'Spring MVC','spring-boot':'Spring Boot + Thymeleaf',terasoluna:'TERASOLUNA Server Framework for Java',struts1:'Struts 1',struts2:'Struts 2',expr:'数式のみ',html5:'HTML5',css3:'CSS3',rjavascript:'RJavaScript（互換ソース）',rtypescript:'RTypeScript',rhtml:'RHTML',rcss:'RCSS',rbootstrap:'RBootStrap',rfastapi:'RFastAPI',reaxt:'Reaxt'};
   if(webNames[k])return webNames[k];
   return displayNames[id]||displayNames[k]||k[0].toUpperCase()+k.slice(1);
 }
 for(const [key,p] of Object.entries(profiles).sort((a,b)=>a[1].label.localeCompare(b[1].label)))kind.add(new Option(p.label,key));
 for(const link of document.querySelectorAll('#mouse-help a')){
   link.onclick=()=>{
     const panel=el(link.hash.slice(1));
     if(panel.tagName==='DETAILS')panel.open=true;
   };
 }
 const expression=el('expression'),language=el('math-lang'),save=el('math-save');
 for(const key of Object.keys(profiles.calc.formats))language.add(new Option(label(key),key));
 language.add(new Option('Fortran (.f90)','fortran'));
 const advancedLang=el('advanced-lang');
 for(const option of language.options)advancedLang.add(new Option(option.text,option.value));
 advancedLang.value='fortran';
 language.value='rust';

 function resetMath(){

   if(save.hasAttribute('href'))URL.revokeObjectURL(save.href);
   save.removeAttribute('href');
   save.hidden=true;
   el('math-result').textContent=el('math-code').textContent='';
 }
 expression.oninput=language.onchange=resetMath;
 el('evaluate').onclick=()=>{
   resetMath();

   try{
     const {result}=formulaProgram(expression.value);
     const target=language.value,ext=target==='fortran'?'f90':profiles.calc.formats[target].split(',')[0];
     const code=numericProgram(target,'formula',expression.value);
     el('math-result').textContent='結果　'+result;
     el('math-code').textContent=code;
     save.download='result.'+ext;
     save.href=URL.createObjectURL(new Blob([code],{type:'text/plain'}));
     save.hidden=false;
   }catch(e){el('math-result').textContent=e.message}
 };
 const operation=el('operation'),first=el('operand-a'),second=el('operand-b'),answer=el('advanced-result');
 let previous='',bounds='0,1',vector='4,5,6';
 const advancedSave=el('advanced-save');
 function clearAdvanced(){
   if(advancedSave.hasAttribute('href'))URL.revokeObjectURL(advancedSave.href);
   advancedSave.removeAttribute('href');
   advancedSave.hidden=true;
   answer.textContent=el('advanced-note').textContent='';
 }
 first.oninput=second.oninput=clearAdvanced;
 operation.onchange=()=>{
   if(previous==='integral')bounds=second.value;
   if(previous==='vector')vector=second.value;
   const mode=operation.value;
   const single=mode==='diff'||mode==='primitive';
   previous=single?'single':mode==='integral'?'integral':'vector';
   el('first-label').textContent=previous==='vector'?'ベクトル A':'係数（定数項から昇順。1,2,3 は 1 + 2x + 3x²。抜けた次数には 0 を入力）';
   el('second-row').hidden=single;
   el('second-label').textContent=mode==='integral'?'下限,上限':'ベクトル B';
   second.value=mode==='integral'?bounds:vector;
   clearAdvanced();
 };
 operation.onchange();
 advancedLang.onchange=el('advanced-run').onclick=()=>{
   clearAdvanced();
   const args=[operation.value,first.value,second.value];
   try{answer.textContent=advancedMath(...args)}
   catch(e){answer.textContent=e.message;return}
   try{
     const target=advancedLang.value;
     const code=numericProgram(target,...args);
     advancedSave.download='calculation.'+(target==='fortran'?'f90':profiles.calc.formats[target].split(',')[0]);
     advancedSave.textContent=label(target)+' コードを保存';
     advancedSave.href=URL.createObjectURL(new Blob([code],{type:'text/plain'}));
     advancedSave.hidden=false;
   }catch(e){el('advanced-note').textContent=e.message}
 };
 const general=Array.from(route.options).filter(o=>Number(o.dataset.mode)<20);
 const mixes={
   rust:[0,1,4,14,15,16,17,18,19],
   python:[2,3,13],go:[11,12],c:[5,8,9],fortran:[6,10]
 };
 function targets(){
   const old=to.value;
   const keys=kind.value==='batch'?Object.keys(mixes):Object.keys(profiles[kind.value].formats).filter(k=>k!==from.value);
   to.replaceChildren(...keys.map(k=>new Option(label(k),k)));
   if(keys.includes(old))to.value=old;
 }
 kind.onchange=()=>{
   const p=profiles[kind.value];
   route.hidden=kind.value!=='general';
   el('pair').hidden=!route.hidden;
   el('source-group').hidden=!p;
   el('profile-hint').textContent=p?p.help:kind.value==='batch'?'拡張子から変換元を判定します。同名の出力が衝突しないよう変換元別にフォルダーを分けます。.bas は Rust 向けでは BASIC、Python 向けでは VBA として扱います。':'対応する構文をファイル単位で変換します。';
   if(p)from.replaceChildren(...Object.keys(p.formats).map(k=>new Option(label(k),k)));
   if(route.hidden)targets();
   refresh();
 };
 from.onchange=()=>{targets();refresh()};
 to.onchange=()=>refresh();
 function plan(){
   if(profiles[kind.value]){
     const {formats}=profiles[kind.value];
     return {mode:100,from:from.value,to:to.value,ext:formats[to.value].split(',')[0],
       formats:formats[from.value].split(','),command:from.value+'-to-'+to.value,
       title:label(from.value)+' → '+label(to.value),profile:kind.value};
   }
   if(kind.value==='batch'){
     const routes={};
     for(const id of mixes[to.value]){
       const d=general.find(o=>Number(o.dataset.mode)===id).dataset;
       for(const ext of d.ext.split(' '))routes[ext]={mode:id,command:d.command};
     }
     return {routes,formats:Object.keys(routes),command:'batch-to-'+to.value,title:'一括 → '+label(to.value)};
   }
   const d=route.selectedOptions[0].dataset;
   return {mode:Number(d.mode),command:d.command,formats:d.ext.split(' '),title:route.value};
 }
 function sampleCode(api,seed,key,ext,example){
   const buf=new TextEncoder().encode(['sample',seed,key,ext,example].join('\n'));
   const addr=api.reserve_source(buf.length);
   new Uint8Array(api.memory.buffer,addr,buf.length).set(buf);
   const size=api.convert(100);
   const [files,notes]=JSON.parse(new TextDecoder().decode(new Uint8Array(api.memory.buffer,api.result_ptr(),size)));
   if(!files.length)throw Error(notes.join(' '));
   return files[0][1];
 }
 el('try-example').onclick=async()=>{
   const p=profiles[kind.value],key=from.value,rev=generation;
   try{
     scanner ||= WebAssembly.instantiate(wasmBytes()).then(r=>r.instance.exports);
     const api=await scanner;
     if(rev!==generation)return;
     const ext=p.formats[key].split(',')[0];
     const source=sampleCode(api,p.seed,key,ext,p.example);
     select([new File([source],'sample.'+ext)],false);
     el('example-text').textContent=source;
     el('example-view').hidden=false;
     el('example-view').open=true;
   }catch(e){status.textContent='入力例を生成できませんでした。'}
 };

 let candidates=[],page=0;
 const pageSize=50;
 function renderFiles(){
   const start=page*pageSize;
   el('previous-files').disabled=!page;
   el('next-files').disabled=start+pageSize>=candidates.length;
   el('file-page').textContent=candidates.length?(start+1)+'–'+Math.min(start+pageSize,candidates.length)+' / '+candidates.length:'0';
   const list=el('selection');
   list.replaceChildren(...candidates.slice(start,start+pageSize).map(item=>{
     const li=document.createElement('li'),label=document.createElement('label'),box=document.createElement('input');
     box.type='checkbox';
     box.checked=!item.excluded;
     box.onchange=()=>{item.excluded=!box.checked;refresh(true)};
     label.append(box,' '+item.path+' · '+Math.ceil(item.file.size/1024)+' KiB');
     li.append(label);
     return li;
   }));
   list.scrollTop=0;
 }
 el('previous-files').onclick=()=>{if(page){page--;renderFiles()}};
 el('next-files').onclick=()=>{if((page+1)*pageSize<candidates.length){page++;renderFiles()}};
 for(const id of ['all-files','no-files'])el(id).onclick=()=>{
   for(const item of candidates)item.excluded=id==='no-files';
   refresh();
 };
 function refresh(keepList){
   el('example-view').hidden=true;
   el('example-view').open=false;
   clearResult();
   const {formats,title}=plan();
   el('formats').textContent='対象拡張子　'+formats.map(x=>'.'+x).join('、');
   const parent=!el('choose-project').hidden;
   candidates=all.filter(({path})=>(!parent||project.value&&path.startsWith(project.value+'/'))&&formats.some(ext=>path.toLowerCase().endsWith('.'+ext)));
   entries=candidates.filter(x=>!x.excluded);
   if(keepList!==true){page=0;renderFiles()}
   const bytes=entries.reduce((n,x)=>n+x.file.size,0);
   const large=bytes>10485760||entries.length>200||entries.some(x=>x.file.size>1048576);
   el('summary').textContent=large?'上限を超えました。対象を絞ってください。':
     entries.length?entries.length+' / '+candidates.length+' 件 · '+Math.ceil(bytes/1024)+' KiB · '+title:
     candidates.length?'対象にチェックを入れてください。':parent&&!project.value?'プロジェクトを選択してください。':all.length?'対象のファイルがありません。変換方法を確認してください。':'変換元を選択してください。';
   btn.disabled=true;
   required=0;
   displayEstimate();
   if(entries.length&&!large)scan(entries,bytes,generation);
   if(large){
     required=Math.ceil(96+(16*bytes+24*entries.reduce((n,x)=>Math.max(n,x.file.size),0)+4096*entries.length)/1048576);
     displayEstimate();
     el('estimate').textContent+='\n上限超過のためファイル容量のみで推定 / Size-only estimate: browser limit exceeded.';
   }

 }
 function select(files,parent){
   all=[];const folders=new Set();
   for(const file of files){
     const parts=(file.webkitRelativePath||file.name).split('/');
     if(file.webkitRelativePath)parts.shift();
     if(parts.some(p=>!p||p==='.'||p==='..'||/[\\:\x00-\x1f]/.test(p))||
       parts.slice(0,-1).some(p=>['.git','.svn','node_modules','target','.venv','__pycache__'].includes(p)))continue;
     if(parent&&parts.length<2)continue;
     if(parent)folders.add(parts[0]);
     all.push({file,path:parts.join('/')});
   }
   el('choose-project').hidden=!parent;
   project.replaceChildren(new Option('選んでください',''),...Array.from(folders).sort().map(x=>new Option(x,x)));
   for(const key of ['folder','parent','files'])el('input-'+key).value='';
   refresh();
   if(parent&&!folders.size)el('summary').textContent='直下にファイルを含むフォルダーがありません。';
 }
 for(const key of ['folder','parent','files']){
   const input=el('input-'+key);
   el('pick-'+key).onclick=()=>input.click();
   input.onchange=()=>select(Array.from(input.files),key==='parent');
 }
 project.onchange=route.onchange=refresh;
 el('reset-choice').onclick=()=>select([],false);
 function stop(msg){clearResult();btn.disabled=false;status.textContent=msg}
 el('cancel-convert').onclick=()=>stop('中止しました。');
 btn.onclick=async()=>{
   if(warning&&!confirm(el("estimate").textContent+"\n続行しますか？ / Continue?"))return;
   clearResult();
   const id=generation;
   el('picker-fields').disabled=btn.disabled=true;
   el('cancel-convert').hidden=false;
   status.textContent='変換器を準備中…';
   timer=setTimeout(()=>stop('処理が長いため停止しました。対象を絞ってください。'),120000);
   try{
     const wasm=wasmBytes();
     if(id!==generation)return;
     const script=el('converter-worker').textContent;
     const url=URL.createObjectURL(new Blob([script],{type:'text/javascript'}));
     worker=new Worker(url);
     URL.revokeObjectURL(url);
     worker.onerror=()=>stop('変換に失敗しました。入力を確認してください。');
     worker.onmessage=({data})=>{
       if(id!==generation)return;
       if(data.error){stop(data.error);failed(entries[data.index],data.error);return}
       if(data.progress){status.textContent='変換中　'+data.progress;return}
       stop(entries.length+' 件の変換が完了しました。');
       download.href=URL.createObjectURL(new Blob([data.bytes],{type:'application/zip'}));
       download.hidden=false;
     };
     worker.postMessage({entries,...plan(),wasm},[wasm]);
   }catch(e){if(id===generation)stop(e.message)}
 };
 refresh();
})();
