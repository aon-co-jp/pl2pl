# Trusted RMojo functions. The caller passes source as a Value.Str.
def parse_tag(source: String) raises -> String:
    for tag in ["h1","h2","h3","h4","h5","h6","p","span","div","main","section","strong","em","output","small","title","label","li","button"]:
        if source.startswith("<" + tag + ">") and source.endswith("</" + tag + ">"):
            return tag
    raise Error("expected one plain element")

def parse_text(source: String, tag: String) raises -> String:
    var text = source.removeprefix("<" + tag + ">").removesuffix("</" + tag + ">")
    if text == "" or text.strip() != text:
        raise Error("invalid text")
    return text

def unwrap_page(kind: String, source: String) raises -> String:
    if kind == "html" or kind == "svelte":
        return source
    if kind == "vue" and source.startswith("<template>") and source.endswith("</template>"):
        return source.removeprefix("<template>").removesuffix("</template>").strip()
    if kind == "react" and source.startswith("export default function Page() {\n  return ") and source.endswith(";\n}"):
        return source.removeprefix("export default function Page() {\n  return ").removesuffix(";\n}")
    raise Error("unsupported page input")
