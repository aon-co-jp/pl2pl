//! `pl2pl ir` の出力側: Next.js・Nuxt・NestJS の骨組みと、jQuery の呼び出し用ファイル。
//! サーバーの各ルートは 501 と元の場所を返すだけで、本体は移植していない。待ち受けは 127.0.0.1。
use crate::ir::Endpoint;

#[derive(Debug, Clone, PartialEq)]
enum Seg {
    Fixed(String),
    Param(String),
    /// 複数の区切りに一致する引数
    Rest(String),
}

struct Route {
    verb: &'static str,
    segments: Vec<Seg>,
    place: String,
}

fn segment(s: &str) -> Option<Seg> {
    let word = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if let Some(inner) = s.strip_prefix('{').and_then(|r| r.strip_suffix('}')) {
        let inner = inner.trim_end_matches(['#', '?']);
        if let Some(name) = inner
            .strip_suffix("...")
            .map(|n| n.trim_end_matches('*'))
            .or_else(|| inner.strip_prefix("path:"))
            .or_else(|| inner.strip_suffix(":path"))
        {
            return word(name).then(|| Seg::Rest(name.to_string()));
        }
        let name = inner
            .rsplit(':')
            .find(|p| !["int", "str", "string", "float", "uuid"].contains(p))?;
        return word(name).then(|| Seg::Param(name.to_string()));
    }
    // ファイル名やコードになるので、安全な文字だけを通す
    let ok = !s.is_empty()
        && s != "."
        && s != ".."
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-.~".contains(c));
    ok.then(|| Seg::Fixed(s.to_string()))
}

/// 対象のルート。同じ形のパスは引数の名前を最初のものにそろえ、同じメソッドは1回だけ出す。
fn routes(eps: &[Endpoint], warn: &mut Vec<String>) -> Vec<Route> {
    let mut shapes: Vec<(Vec<Seg>, Vec<&'static str>)> = Vec::new();
    for e in eps {
        let Some(verb) = ["get", "post", "put", "patch", "delete"]
            .into_iter()
            .find(|v| *v == e.verb)
        else {
            continue;
        };
        let path = &e.path;
        let segments: Option<Vec<Seg>> = path
            .split('/')
            .filter(|s| !s.is_empty())
            .map(segment)
            .collect();
        let segments =
            segments.filter(|s| s.iter().rev().skip(1).all(|x| !matches!(x, Seg::Rest(_))));
        let Some(segments) = segments else {
            warn.push(format!(
                "{}:{}: パス `{}` は出力できない形なので飛ばしました",
                e.source,
                e.line,
                e.path.replace(['\r', '\n'], " ")
            ));
            continue;
        };
        let same = |a: &Seg, b: &Seg| match (a, b) {
            (Seg::Fixed(x), Seg::Fixed(y)) => x == y,
            (Seg::Param(_), Seg::Param(_)) | (Seg::Rest(_), Seg::Rest(_)) => true,
            _ => false,
        };
        // 同じ位置の引数名は、先に出たパスに合わせる(Next.js は名前が違うと起動できない)
        let mut segments = segments;
        for (other, _) in &shapes {
            for i in 0..segments.len().min(other.len()) {
                if !same(&segments[i], &other[i]) {
                    break;
                }
                segments[i] = other[i].clone();
            }
        }
        match shapes.iter_mut().find(|(s, _)| *s == segments) {
            Some((_, verbs)) if verbs.contains(&verb) => continue,
            Some((_, verbs)) => verbs.push(verb),
            None => shapes.push((segments.clone(), vec![verb])),
        }
    }
    let mut out = Vec::new();
    for (segments, verbs) in shapes {
        for verb in verbs {
            let e = eps.iter().find(|e| {
                e.verb == verb && {
                    let p: Vec<_> = e
                        .path
                        .split('/')
                        .filter(|s| !s.is_empty())
                        .map(segment)
                        .collect();
                    p.len() == segments.len()
                        && p.iter().zip(&segments).all(|(a, b)| {
                            matches!((a, b), (Some(Seg::Fixed(x)), Seg::Fixed(y)) if x == y)
                                || matches!(
                                    (a, b),
                                    (Some(Seg::Param(_)), Seg::Param(_))
                                        | (Some(Seg::Rest(_)), Seg::Rest(_))
                                )
                        })
                }
            });
            let place = e
                .map_or(String::new(), |e| format!("{}:{}", e.source, e.line))
                .chars()
                .filter(|c| !c.is_control())
                .collect();
            out.push(Route {
                verb,
                segments: segments.clone(),
                place,
            });
        }
    }
    // 固定のパスを、引数つきより先にする
    out.sort_by_key(|r| {
        (
            r.segments.iter().any(|s| matches!(s, Seg::Rest(_))),
            r.segments
                .iter()
                .filter(|s| !matches!(s, Seg::Fixed(_)))
                .count(),
        )
    });
    out
}

/// JavaScript と JSON の `"..."`。
fn literal(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() || c == '\u{2028}' || c == '\u{2029}' => {
                out.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn folder(segments: &[Seg]) -> String {
    segments
        .iter()
        .map(|s| match s {
            Seg::Fixed(x) => x.clone(),
            Seg::Param(x) => format!("[{x}]"),
            Seg::Rest(x) => format!("[...{x}]"),
        })
        .collect::<Vec<_>>()
        .join("/")
}

pub fn nextjs(eps: &[Endpoint], warn: &mut Vec<String>) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = Vec::new();
    for r in routes(eps, warn) {
        let dir = folder(&r.segments);
        let name = if dir.is_empty() {
            "app/route.ts".to_string()
        } else {
            format!("app/{dir}/route.ts")
        };
        let body = format!(
            "\nexport function {}() {{\n  return todo({});\n}}\n",
            r.verb.to_uppercase(),
            literal(&r.place)
        );
        match files.iter_mut().find(|f| f.0 == name) {
            Some(f) => f.1.push_str(&body),
            None => files.push((name, format!("// pl2pl ir の骨組み(Next.js)。本体を移植してください。/ Skeleton; port the bodies.\nexport const dynamic = \"force-dynamic\";\n\nfunction todo(place: string) {{\n  return Response.json({{ todo: place }}, {{ status: 501, headers: {{ \"x-content-type-options\": \"nosniff\" }} }});\n}}\n{body}"))),
        }
    }
    files.push((
        "package.json".into(),
        r#"{
  "name": "skeleton",
  "private": true,
  "scripts": { "build": "next build", "start": "next start -H 127.0.0.1 -p 8080" },
  "dependencies": { "next": "^15", "react": "^19", "react-dom": "^19" },
  "devDependencies": { "typescript": "^5", "@types/node": "^22", "@types/react": "^19" }
}
"#
        .into(),
    ));
    files
}

pub fn nuxt(eps: &[Endpoint], warn: &mut Vec<String>) -> Vec<(String, String)> {
    let mut files = Vec::new();
    for r in routes(eps, warn) {
        let mut dir = folder(&r.segments);
        // `/` と、末尾が `index` のパスは index という名前のファイルになる
        if dir.is_empty() {
            dir = "index".into();
        } else if r.segments.last() == Some(&Seg::Fixed("index".into())) {
            dir.push_str("/index");
        }
        let body = format!("// pl2pl ir の骨組み(Nuxt)。本体を移植してください。/ Skeleton; port the body.\nexport default defineEventHandler((event) => {{\n  setResponseStatus(event, 501);\n  setResponseHeader(event, \"x-content-type-options\", \"nosniff\");\n  return {{ todo: {} }};\n}});\n", literal(&r.place));
        files.push((format!("server/routes/{dir}.{}.ts", r.verb), body));
    }
    files.push(("nuxt.config.ts".into(), "export default defineNuxtConfig({ compatibilityDate: \"2026-01-01\", devtools: { enabled: false } });\n".into()));
    files.push(("package.json".into(), r#"{
  "name": "skeleton",
  "private": true,
  "type": "module",
  "scripts": { "build": "nuxt build", "start": "HOST=127.0.0.1 PORT=8080 node .output/server/index.mjs" },
  "dependencies": { "nuxt": "^4" }
}
"#.into()));
    files
}

pub fn nestjs(eps: &[Endpoint], warn: &mut Vec<String>) -> Vec<(String, String)> {
    let (mut methods, mut used) = (String::new(), std::collections::BTreeSet::new());
    for (i, r) in routes(eps, warn).iter().enumerate() {
        let path = r
            .segments
            .iter()
            .map(|s| match s {
                Seg::Fixed(x) => x.clone(),
                Seg::Param(x) => format!(":{x}"),
                Seg::Rest(x) => format!("*{x}"),
            })
            .collect::<Vec<_>>()
            .join("/");
        let decorator = format!("{}{}", r.verb[..1].to_uppercase(), &r.verb[1..]);
        used.insert(decorator.clone());
        methods.push_str(&format!("\n  @{decorator}({})\n  @HttpCode(501)\n  @Header(\"x-content-type-options\", \"nosniff\")\n  route{i}() {{\n    return {{ todo: {} }};\n  }}\n", literal(&format!("/{path}")), literal(&r.place)));
    }
    let mut imports = vec![
        "Controller".to_string(),
        "Header".into(),
        "HttpCode".into(),
        "Module".into(),
    ];
    imports.extend(used);
    if methods.is_empty() {
        imports.truncate(2);
        imports = vec!["Controller".into(), "Module".into()];
    }
    let app = format!("// pl2pl ir の骨組み(NestJS)。本体を移植してください。/ Skeleton; port the bodies.\nimport {{ {} }} from \"@nestjs/common\";\n\n@Controller()\nclass AppController {{{methods}}}\n\n@Module({{ controllers: [AppController] }})\nexport class AppModule {{}}\n", imports.join(", "));
    let main = "import \"reflect-metadata\";\nimport { NestFactory } from \"@nestjs/core\";\nimport { NestExpressApplication } from \"@nestjs/platform-express\";\nimport { AppModule } from \"./app.module\";\n\nasync function main() {\n  const app = await NestFactory.create<NestExpressApplication>(AppModule);\n  app.useBodyParser(\"json\", { limit: \"64kb\" });\n  await app.listen(8080, \"127.0.0.1\");\n}\nmain();\n";
    vec![
        ("src/app.module.ts".into(), app),
        ("src/main.ts".into(), main.into()),
        ("tsconfig.json".into(), r#"{
  "compilerOptions": { "target": "es2022", "module": "commonjs", "outDir": "dist", "experimentalDecorators": true, "emitDecoratorMetadata": true, "strict": true, "skipLibCheck": true },
  "include": ["src"]
}
"#.into()),
        ("package.json".into(), r#"{
  "name": "skeleton",
  "private": true,
  "scripts": { "build": "tsc", "start": "node dist/main.js" },
  "dependencies": { "@nestjs/common": "^11", "@nestjs/core": "^11", "@nestjs/platform-express": "^11", "reflect-metadata": "^0.2", "rxjs": "^7" },
  "devDependencies": { "typescript": "^5", "@types/node": "^22" }
}
"#.into()),
    ]
}

/// jQuery でルートを呼ぶ関数の一覧。`const api = createApi(jQuery)` のように使う。
pub fn jquery(eps: &[Endpoint], warn: &mut Vec<String>) -> Vec<(String, String)> {
    let (mut body, mut used) = (String::new(), Vec::new());
    for r in routes(eps, warn) {
        let words: Vec<String> = r
            .segments
            .iter()
            .map(|s| match s {
                Seg::Fixed(x) => x.clone(),
                Seg::Param(x) | Seg::Rest(x) => format!("by_{x}"),
            })
            .collect();
        let name = crate::ir::unique_name(&format!("{}_{}", r.verb, words.join("_")), &mut used);
        let params: Vec<String> = r
            .segments
            .iter()
            .filter_map(|s| match s {
                Seg::Param(x) | Seg::Rest(x) => Some(format!("p_{x}")),
                _ => None,
            })
            .collect();
        let mut url = vec![];
        for s in &r.segments {
            url.push(match s {
                Seg::Fixed(x) => literal(&format!("/{x}")),
                Seg::Param(x) => format!("\"/\" + encodeURIComponent(p_{x})"),
                Seg::Rest(x) => format!(
                    "\"/\" + String(p_{x}).split(\"/\").map(encodeURIComponent).join(\"/\")"
                ),
            });
        }
        let url = if url.is_empty() {
            "\"/\"".to_string()
        } else {
            url.join(" + ")
        };
        let mut args = params.clone();
        args.push("data".into());
        // GET と DELETE の data は問い合わせ文字列、それ以外は JSON の本文
        let send = if r.verb == "get" || r.verb == "delete" {
            "data: data"
        } else {
            "contentType: \"application/json\", data: JSON.stringify(data || {})"
        };
        body.push_str(&format!("    // {}\n    {name}: ({}) => $.ajax({{ url: base + {url}, method: \"{}\", dataType: \"json\", {send} }}),\n", r.place.replace(['\u{2028}', '\u{2029}'], " "), args.join(", "), r.verb.to_uppercase()));
    }
    let js = format!("// pl2pl ir: jQuery でルートを呼ぶ関数 / functions calling the routes with jQuery.\n\"use strict\";\nfunction createApi($, base = \"\") {{\n  return {{\n{body}  }};\n}}\nif (typeof module !== \"undefined\") module.exports = {{ createApi }};\n");
    vec![("client.js".into(), js)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::ep;

    fn eps() -> Vec<Endpoint> {
        vec![
            ep("get", "/p/{id}", "a", "a.rb", 1),
            ep("post", "/p/{n}", "b", "a.rb", 2),
            ep("get", "/p/new", "c", "a.rb", 3),
            ep("get", "/", "d", "a.rb", 4),
            ep("get", "/../x", "e", "a.rb", 5),
            ep("get", "/f/{path:rest}", "f", "a.py", 6),
        ]
    }

    #[test]
    fn file_based_frameworks_use_one_name_per_position_and_skip_unsafe_paths() {
        let mut w = Vec::new();
        let next = nextjs(&eps(), &mut w);
        let route = &next
            .iter()
            .find(|f| f.0 == "app/p/[id]/route.ts")
            .unwrap()
            .1;
        assert!(
            route.contains("export function GET()")
                && route.contains("export function POST()")
                && route.contains("a.rb:2")
        );
        assert!(
            next.iter().any(|f| f.0 == "app/f/[...rest]/route.ts")
                && next
                    .iter()
                    .all(|f| !f.0.contains("..") || f.0.contains("[..."))
        );
        assert_eq!(w.len(), 1, "{w:?}");
        let n = nuxt(&eps(), &mut Vec::new());
        assert!(
            n.iter().any(|f| f.0 == "server/routes/index.get.ts")
                && n.iter().any(|f| f.0 == "server/routes/p/[id].post.ts")
        );
    }

    #[test]
    fn nest_and_jquery() {
        let nest = &nestjs(&eps(), &mut Vec::new())[0].1;
        assert!(
            nest.contains("@Get(\"/p/:id\")")
                && nest.contains("@Post(\"/p/:id\")")
                && nest.contains("@Get(\"/f/*rest\")"),
            "{nest}"
        );
        assert!(nest.find("@Get(\"/p/new\")").unwrap() < nest.find("@Get(\"/p/:id\")").unwrap());
        let js = &jquery(&eps(), &mut Vec::new())[0].1;
        assert!(js.contains("get_p_by_id: (p_id, data) => $.ajax({ url: base + \"/p\" + \"/\" + encodeURIComponent(p_id), method: \"GET\""), "{js}");
    }
}
