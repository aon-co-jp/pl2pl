const fs=require('fs'),cp=require('child_process')
fs.mkdirSync('templates',{recursive:true})
fs.mkdirSync('output') // require a fresh result directory
fs.writeFileSync('templates/ejs','<h1><%= title %></h1>')
fs.writeFileSync('title','東京 <b> & "test"')
for(const name of 'django jinja2 mako bottle tornado blade twig rails erb mojolicious go-html-template thymeleaf razor askama heex pug ejs eta handlebars nunjucks react vue svelte chameleon yattag dominate genshi liquid haml slim'.split(' ')){
 const code=cp.execFileSync(process.argv[2],['ejs',name,'templates/ejs'],{encoding:'utf8'}).trim()
 fs.writeFileSync('templates/'+name,code)
}
