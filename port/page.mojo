def convert(tag: String, text: String, target: Int) raises -> String:
    var element = "<" + tag + ">" + text + "</" + tag + ">"
    if target == 0:
        return element
    if target == 1:
        return "<template>" + element + "</template>"
    if target == 2:
        return "export default function Page() {\n  return " + element + ";\n}"
    if target == 3:
        return "pub fn page() -> String {\n    use rfarea::Component;\n    format!(\"<" + tag + ">{}</" + tag + ">\", rfarea::Text(\"" + text + "\").render())\n}"
    if target == 4:
        return "pub fn page() -> reaxt::react::VNode {\n    use reaxt::react::VNode;\n    VNode::element(\"" + tag + "\").child(VNode::text(\"" + text + "\")).build()\n}"
    raise Error("unsupported target")

def main() raises:
    print(convert("TAG", "@@", 0))
    print("---")
    print(convert("TAG", "@@", 1))
    print("---")
    print(convert("TAG", "@@", 2))
    print("---")
    print(convert("TAG", "@@", 3))
    print("---")
    print(convert("TAG", "@@", 4))
