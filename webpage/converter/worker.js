onmessage=async({data:{entries,mode,command,wasm,routes,from,to,ext,profile}})=>{
  let file='',index=-1;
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
    function portable(a,b,text){
      const buf=fflate.strToU8(['sample',a,b,'txt',text].join('\n'));
      const ptr=api.reserve_source(buf.length);
      new Uint8Array(api.memory.buffer,ptr,buf.length).set(buf);
      const size=api.convert(100);
      const [outputs]=JSON.parse(decoder.decode(new Uint8Array(api.memory.buffer,api.result_ptr(),size)));
      return outputs[0]?.[1];
    }
    const titleTemplate=profile==='title'?portable('django',from,'<h1>{{ title|force_escape }}</h1>'):null;
    for(const [i,item] of entries.entries()){
      index=i;
      file=item.path;
      postMessage({progress:file});
      const source=decoder.decode(await item.file.arrayBuffer());
      if(source.includes('\0'))throw Error('バイナリ形式は対象外です。');
      const normalized=source.replaceAll('\r\n','\n').trim();
      if(profile==='title'&&normalized!==titleTemplate.trim())
        throw Error('変数付きの見出しは入力例と同じ書式を選んでください。');
      if(profile==='heading'&&['react','vue'].includes(from)&&normalized===portable('django',from,'<h1>{{ title|force_escape }}</h1>').trim())
        throw Error('変数付き見出しを選んでください。');
      if(profile==='memory'&&['mem-c','mem-cpp','mem-csharp','mem-fsharp','mem-php','mem-perl','mem-ruby','mem-cobol'].includes(from)){
        const canonical=portable(from,from,source);
        if(!canonical || canonical.trim()!==normalized)
          throw Error('生成したバインディングの範囲外です。元のコードを確認してください。');
      }
      const name=file.split('/').pop();
      const route=routes?.[name.split('.').pop().toLowerCase()];
      const prefix=(route?route.command+'/':'')+file.slice(0,-name.length);
      if(route)notes.push('['+route.command+']');
      const selected=route?.mode??mode;
      const buf=fflate.strToU8(selected===100?[name,from,to,ext,source].join('\n'):name+'\n'+source);
      const addr=api.reserve_source(buf.length);
      new Uint8Array(api.memory.buffer,addr,buf.length).set(buf);
      const n=api.convert(selected);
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
    index=-1;file='';
    add('PL2PL-REPORT.txt',notes.join('\n'));
    const bytes=fflate.zipSync(zip,{level:4});
    postMessage({bytes},[bytes.buffer]);
  }catch(e){postMessage({index,error:file+' — '+e.message})}
};
