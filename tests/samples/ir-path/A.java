// pl2pl ir --format go: Spring wildcards (scripts/matrix-ir.sh)
@RestController
public class A {
    @GetMapping("/spring/**")
    public String all() { return "all"; }

    @GetMapping("/one/*/info")
    public String one() { return "one"; }

    @GetMapping("/cap/{*path}")
    public String cap() { return "cap"; }
}
