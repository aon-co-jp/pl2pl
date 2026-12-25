const {chromium}=require('playwright-core'),{pathToFileURL}=require('url');
(async()=>{
const b=await chromium.launch({executablePath:process.env.BROWSER_BIN});
try{
for(const [width,height] of [[390,844],[1024,768],[1366,850]]){
const p=await b.newPage({viewport:{width,height},locale:'ja-JP',acceptDownloads:true});
p.on('pageerror',e=>console.log(e.message));
await p.goto(process.argv[2]||pathToFileURL('dist/pl2pl-studio.html').href);
await p.locator('#run').click({timeout:8000});
if(!(await p.locator('#output').inputValue()).includes('values.add(x)'))throw Error('conversion');
await p.locator('#save').click();
await p.locator('#file').setInputFiles({name:'sample.php',mimeType:'text/plain',buffer:Buffer.from("<?php echo 'Tokyo';")});
await p.waitForFunction(()=>document.getElementById('src').value==='php');
await p.locator('#run').click();
if(!(await p.locator('#output').inputValue()).includes('Tokyo'))throw Error('import');
for(let i=0;i<4;i++){
await p.locator('nav button').nth(i).click();
if(await p.evaluate(()=>document.documentElement.scrollWidth>innerWidth))throw Error('overflow '+width+' tab '+i)
}
await p.locator('nav button').nth(2).click();await p.click('#test');
console.log(width,await p.innerText('#summary'));
if(await p.innerText('#summary')!=='35 / 35 PASS')throw Error('test');
await p.close()
}
}finally{await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1})