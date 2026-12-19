(()=>{
 const el=id=>document.getElementById(id);
 const route=el('route'),project=el('project'),btn=el('start-convert'),status=el('conversion-status'),download=el('download-zip');
 let all=[],entries=[],worker,timer,generation=0;
 function clearResult(){
   generation++;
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
 async function scan(list,total,id){
   const output=el('estimate');
   try{
     output.textContent='変換前のメモリ確認 / Checking memory…';
     scanner ||= WebAssembly.instantiate(wasmBytes()).then(r=>r.instance.exports);
     const api=await scanner;
     let lines=0,largest=0;
     for(const {file} of list){
       if(generation!==id)return;
       const chunk=new Uint8Array(await file.arrayBuffer());
       if(generation!==id)return;
       const addr=api.reserve_source(chunk.length);
       new Uint8Array(api.memory.buffer,addr,chunk.length).set(chunk);
       lines+=api.count_lines();
       largest=Math.max(largest,chunk.length);
     }
     required=api.estimate_mib(total,largest,list.length,lines);
     displayEstimate();
     btn.disabled=false;
   }catch(e){
     if(id===generation)output.textContent='事前確認に失敗しました。再選択してください。 / Preflight failed. Select files again.';
   }
 }

 function refresh(){
   clearResult();
   const formats=route.selectedOptions[0].dataset.ext.split(' ');
   el('formats').textContent='対象拡張子　'+formats.map(x=>'.'+x).join('、');
   const parent=!el('choose-project').hidden;
   entries=all.filter(({path})=>(!parent||project.value&&path.startsWith(project.value+'/'))&&formats.some(ext=>path.toLowerCase().endsWith('.'+ext)));
   const bytes=entries.reduce((n,x)=>n+x.file.size,0);
   const large=bytes>10485760||entries.length>200||entries.some(x=>x.file.size>1048576);
   el('summary').textContent=large?'上限を超えました。対象を絞ってください。':
     entries.length?entries.length+' 件 · '+Math.ceil(bytes/1024)+' KiB · '+route.value:
     parent&&!project.value?'プロジェクトを選択してください。':all.length?'対象のファイルがありません。変換方法を確認してください。':'変換元を選択してください。';
   btn.disabled=true;
   required=0;
   displayEstimate();
   if(entries.length&&!large)scan(entries,bytes,generation);
   if(large){
     required=Math.ceil(96+(16*bytes+24*entries.reduce((n,x)=>Math.max(n,x.file.size),0)+4096*entries.length)/1048576);
     displayEstimate();
     el('estimate').textContent+='\n上限超過のためファイル容量のみで推定 / Size-only estimate: browser limit exceeded.';
   }
   el('selection').replaceChildren(...entries.slice(0,200).map(x=>{
     const li=document.createElement('li');li.textContent=x.path;return li;
   }));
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
       if(data.error)return stop(data.error);
       if(data.progress){status.textContent='変換中　'+data.progress;return}
       stop(entries.length+' 件の変換が完了しました。');
       download.href=URL.createObjectURL(new Blob([data.bytes],{type:'application/zip'}));
       download.hidden=false;
     };
     const {mode,command}=route.selectedOptions[0].dataset;
     worker.postMessage({entries,mode:Number(mode),command,wasm},[wasm]);
   }catch(e){if(id===generation)stop(e.message)}
 };
 refresh();
})();
