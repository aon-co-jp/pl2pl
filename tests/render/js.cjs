const fs=require('fs'),ts=require('typescript')
const title=fs.readFileSync('title','utf8'),data={title}
function compile(src){
 const js=ts.transpile(src,{module:ts.ModuleKind.CommonJS,jsx:ts.JsxEmit.React,target:ts.ScriptTarget.ES2022})
 const obj={}
 Function('require','exports','React',js)(require,obj,require('react'))
 return obj
}
async function run(){
 for(const [name,render] of Object.entries({
 pug:s=>require('pug').render(s,data),
 ejs:s=>require('ejs').render(s,data),
 eta:s=>new (require('eta').Eta)().renderString(s,data),
 handlebars:s=>require('handlebars').compile(s)(data),
 nunjucks:s=>require('nunjucks').renderString(s,data),
 react:s=>require('react-dom/server').renderToStaticMarkup(require('react').createElement(compile(s).Heading,data)),
 vue:s=>{
 const c=require('vue/compiler-sfc')
 const script=c.compileScript(c.parse(s).descriptor,{id:'test',inlineTemplate:true,templateOptions:{ssr:true}})
 return require('@vue/server-renderer').renderToString(require('vue').createSSRApp(compile(script.content).default,data))
 },
 svelte:async s=>{
 const js=require('svelte/compiler').compile(s,{generate:'server'}).js.code
 fs.writeFileSync('heading.mjs',js)
 return (await import('svelte/server')).render((await import('./heading.mjs')).default,{props:data}).body
 }
 })){
 try{fs.writeFileSync('output/'+name,await render(fs.readFileSync('templates/'+name,'utf8')))}
 catch(e){console.error(name,e.message);process.exitCode=1}
 }
}
run()
