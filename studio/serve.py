"""Hyper/Tokio via Granian. Serve one local HTML page, never run submitted code."""
import html,json,re,os
from pathlib import Path

def page():
    profile=Path(os.environ['PL2PL_PROFILE']).read_text(encoding='utf-8').splitlines()
    if len(profile)!=48: raise ValueError('expected 12 selector records')
    data={'inputs':{},'targets':{}}
    for i in range(0,len(profile),4):
        kind,key,index,title=profile[i:i+4]
        if int(index)!=len(data[kind]) or not re.fullmatch('[a-z-]+',key):
            raise ValueError('invalid selector')
        data[kind][key]=html.unescape(title)
    template=Path(os.environ.get('PL2PL_HTML','dist/pl2pl-studio.html')).read_text(encoding='utf-8')
    for kind,items in data.items():
        if len(items)!=(7 if kind=='inputs' else 5):raise ValueError('missing selector')
        js=json.dumps(items).replace('<',r'\u003c')
        template,n=re.subn(r'const '+kind+r'=\{[^{}]*\};',lambda m:'const '+kind+'='+js+';',template)
        if n!=1:raise ValueError('incompatible Studio template')
    return template.encode()

body=page()
async def app(scope,receive,send):
    if scope['type']=='lifespan':
        while True:
            event=await receive()
            await send({'type':event['type']+'.complete'})
            if event['type']=='lifespan.shutdown':return
    if scope['type']!='http':return
    ok=scope['method']=='GET' and scope['path']=='/'
    await send({'type':'http.response.start','status':200 if ok else 404,'headers':[(b'content-type',b'text/html; charset=utf-8'),(b'x-content-type-options',b'nosniff'),(b'content-security-policy',b"default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'unsafe-inline'; frame-ancestors 'none'")]})
    await send({'type':'http.response.body','body':body if ok else b''})
