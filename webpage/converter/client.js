(()=>{
 const el=id=>document.getElementById(id);
 const route=el('route'),project=el('project'),btn=el('start-convert'),status=el('conversion-status'),download=el('download-zip');
 const extensions=[/\.c$/i,/\.py$/i,/\.c$/i,/\.rs$/i,/\.(bas|n88)$/i];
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
 function refresh(){
   clearResult();
   const mode=route.selectedIndex;
   const parent=!el('choose-project').hidden;
   entries=all.filter(({path})=>(!parent||project.value&&path.startsWith(project.value+'/'))&&extensions[mode].test(path));
   const bytes=entries.reduce((n,x)=>n+x.file.size,0);
   const large=bytes>10485760||entries.length>200||entries.some(x=>x.file.size>1048576);
   el('summary').textContent=large?'上限を超えました。対象を絞ってください。':
     entries.length?entries.length+' 件 · '+Math.ceil(bytes/1024)+' KiB · '+route.value:
     parent&&!project.value?'プロジェクトを選択してください。':all.length?'対象のファイルがありません。変換方法を確認してください。':'変換元を選択してください。';
   btn.disabled=!entries.length||large;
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
 function stop(msg){refresh();status.textContent=msg}
 el('cancel-convert').onclick=()=>stop('中止しました。');
 btn.onclick=async()=>{
   clearResult();
   const id=generation;
   el('picker-fields').disabled=btn.disabled=true;
   el('cancel-convert').hidden=false;
   status.textContent='変換器を準備中…';
   timer=setTimeout(()=>stop('処理が長いため停止しました。対象を絞ってください。'),120000);
   try{
     const wasm=Uint8Array.from(atob(el('converter-wasm').textContent),c=>c.charCodeAt(0)).buffer;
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
     worker.postMessage({entries,mode:route.selectedIndex,wasm},[wasm]);
   }catch(e){if(id===generation)stop(e.message)}
 };
})();
