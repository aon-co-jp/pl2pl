from pathlib import Path
from django.template import Engine, Context
from jinja2 import Template as Jinja
from mako.template import Template as Mako
from tornado.template import Template as Tornado
from bottle import SimpleTemplate
from chameleon import PageTemplate
from yattag import Doc
from dominate.tags import h1
from genshi.template import MarkupTemplate
from liquid import Environment

title = Path('title').read_text()
doc, tag, text = Doc().tagtext()
def yattag(src):
    exec(src, {'tag':tag, 'text':text, 'title':title})
    return doc.getvalue()

for name, render in {
    'django': lambda s: Engine().from_string(s).render(Context(dict(title=title))),
    'jinja2': lambda s: Jinja(s).render(title=title),
    'mako': lambda s: Mako(s).render(title=title),
    'bottle': lambda s: SimpleTemplate(s).render(title=title),
    'tornado': lambda s: Tornado(s).generate(title=title).decode(),
    'chameleon': lambda s: PageTemplate(s)(title=title),
    'yattag': yattag,
    'dominate': lambda s: str(eval(s, {'h1':h1, 'title':title})),
    'genshi': lambda s: MarkupTemplate(s).generate(title=title).render('html'),
    'liquid': lambda s: Environment().from_string(s).render(title=title),
}.items():
    Path('output', name).write_text(render(Path('templates', name).read_text()))
