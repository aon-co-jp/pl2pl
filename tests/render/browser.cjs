const {chromium}=require('playwright-core')
const fs=require('fs'), assert=require('node:assert/strict')
;(async()=>{
 const browser=await chromium.launch({channel:'msedge',headless:true})
 try{
  const page=await browser.newPage({javaScriptEnabled:false,viewport:{width:390,height:844}})
  await page.route('**/*', r=>r.abort())
  const names=fs.readdirSync('templates')
  assert.equal(names.length,30)
  for(const name of names){
   const html=fs.readFileSync('output/'+name,'utf8')
   await page.setContent('<!doctype html><meta charset="utf-8"><body>'+html)
   assert.equal(await page.locator('body *').count(),1,name+' '+html)
   assert.equal(await page.locator('h1').count(),1,name)
   assert(await page.locator('h1').isVisible(),name)
   assert.equal(await page.locator('h1').innerText(),fs.readFileSync('title','utf8'),name+' '+html)
   console.log(name,'OK')
  }
 } finally{await browser.close()}
})()
