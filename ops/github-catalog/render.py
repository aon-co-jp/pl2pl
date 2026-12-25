from pathlib import Path
import datetime,json,sys
rows=json.loads(Path(sys.argv[1]).read_text())
assert rows and all(a['stars']>=b['stars'] for a,b in zip(rows,rows[1:]))
page=Path(__file__).with_name("page.html").read_text()
page=page.replace("BUILD_DATE",datetime.datetime.now(datetime.timezone.utc).date().isoformat()).replace("CATALOG_DATA",json.dumps(rows,ensure_ascii=True).replace("<",r"\u003c"))
Path(sys.argv[2]).write_text(page)
print(len(set(r['repo'] for r in rows)), 'unique',len(set(r['repo'] for r in rows if r.get('download'))),'downloads')