const f=require('fs');
const cats=f.readFileSync('installer/categories.txt','utf8').trim().split(/\r?\n/).map(s=>s.split('|'));
const s=f.readFileSync('studio/index.html','utf8').replace('/*CATEGORIES*/',JSON.stringify(cats)).replace('/*WASM*/',f.readFileSync('dist/pl2pl.wasm').toString('base64'));
new Function(s.split('<script>')[1].split('</script>')[0]);
f.writeFileSync('dist/pl2pl-studio.html',s);
f.writeFileSync('dist/studio.html',s.replace('<!--PWA-->','<link rel="manifest" href="./studio.webmanifest"><link rel="apple-touch-icon" href="./studio-icon.png">'));