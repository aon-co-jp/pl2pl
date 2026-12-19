onmessage=async({data:{entries,mode,command,wasm}})=>{
  let file='';
  try {
    const {instance}=await WebAssembly.instantiate(wasm);
    const api=instance.exports, zip=Object.create(null), seen=new Set();
    const decoder=new TextDecoder('utf-8',{fatal:true});
    const notes=['pl2pl / '+command];
    const runtimes=new Set();
    let total=0;
    function add(key,value){
      const lower=key.normalize('NFC').toLowerCase();
      if(key.split('/').some(part=>!part||part==='.'||part==='..'||part==='__proto__'||/[\\:\x00-\x1f]/.test(part))||seen.has(lower))
        throw Error('出力ファイル名が不正または重複しています。');
      seen.add(lower);
      const bytes=fflate.strToU8(value);
      total+=bytes.length;
      if(total>50*1024*1024)throw Error('結果が 50 MiB を超えました。');
      zip[key]=bytes;
    }
    for(const item of entries){
      file=item.path;
      postMessage({progress:file});
      const source=decoder.decode(await item.file.arrayBuffer());
      if(source.includes('\0'))throw Error('バイナリ形式は対象外です。');
      const name=file.split('/').pop(), prefix=file.slice(0,-name.length);
      const buf=fflate.strToU8(name+'\n'+source);
      const addr=api.reserve_source(buf.length);
      new Uint8Array(api.memory.buffer,addr,buf.length).set(buf);
      const n=api.convert(mode);
      const [results,report,runtime]=JSON.parse(decoder.decode(new Uint8Array(api.memory.buffer,api.result_ptr(),n)));
      if(!results.length)throw Error(report.join(' ')||'変換できる内容がありません。');
      notes.push('',file);
      for(const [target,text] of results){
        add(prefix+target,text);
        notes.push('→ '+prefix+target);
      }
      if(runtime&&!runtimes.has(prefix)){
        add(prefix+'vbart.py',runtime);
        runtimes.add(prefix);
      }
      notes.push(...report);
    }
    add('PL2PL-REPORT.txt',notes.join('\n'));
    const bytes=fflate.zipSync(zip,{level:4});
    postMessage({bytes},[bytes.buffer]);
  }catch(e){postMessage({error:file+' — '+e.message})}
};
