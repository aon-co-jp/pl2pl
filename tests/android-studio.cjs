const cp=require('child_process'),fs=require('fs');
const adb=(...args)=>cp.execFileSync(process.env.ADB_BIN,['-s','emulator-5580',...args],{encoding:'utf8',timeout:30000});
const sh=(...args)=>adb('shell',...args);
const wait=n=>Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,n);
function dump(){for(let i=0;i<4;i++){sh('uiautomator','dump','/sdcard/pl2pl-test.xml');let s=adb('exec-out','cat','/sdcard/pl2pl-test.xml');let w=s.match(/text="Wait"[^>]*bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/);if(w&&s.includes('System UI')){sh('input','tap',String((+w[1]+ +w[3])>>1),String((+w[2]+ +w[4])>>1));wait(1800);continue}if(s.includes('LOCAL')||i===3)return s;wait(2000)}return ''}
function tap(label){
 const xml=dump();const attr=xml.match(/<node [^>]*>/g).find(x=>x.includes('text="'+label+'"')||x.includes('content-desc="'+label+'"'));
 if(!attr){console.log([...xml.matchAll(/text="([^"]+)"/g)].map(m=>m[1]).join(' ').slice(0,450));throw Error('missing '+label)}
 const [a,b,c,d]=attr.match(/bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/).slice(1).map(Number);
 sh('input','tap',String((a+c)>>1),String((b+d)>>1));wait(500)
}
for(const [size,dpi] of [['1920x1200','240'],['1080x2250','420']]){
 sh('wm','size',size);wait(1000);sh('wm','density',dpi);wait(2500);sh('am','force-stop','jp.co.aon.pl2pl');
 sh('am','start','-W','-n','jp.co.aon.pl2pl/.Studio');wait(2200);
 tap('TEST');tap('TEST 開始');
 const xml=dump();if(!xml.includes('35 / 35 PASS'))throw Error(size+' FAILED');
 console.log(size,'35/35 PASS');
}