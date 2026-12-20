//! Java MVC fragments. No server or route is started.
const SERVLET: &str = r#"import jakarta.servlet.*;
import jakarta.servlet.http.*;
import java.io.IOException;

public class ResultServlet extends HttpServlet {
    @Override
    protected void doGet(HttpServletRequest req, HttpServletResponse res)
            throws ServletException, IOException {
        req.setAttribute("result", @@);
        req.getRequestDispatcher("/WEB-INF/result.jsp").forward(req, res);
    }
}"#;
const SPRING: &str = r#"import jakarta.servlet.http.*;
import org.springframework.web.servlet.ModelAndView;
import org.springframework.web.servlet.mvc.Controller;
import org.springframework.web.servlet.view.InternalResourceView;

public class ResultController implements Controller {
    @Override
    public ModelAndView handleRequest(HttpServletRequest req, HttpServletResponse res) {
        return new ModelAndView(new InternalResourceView("/WEB-INF/result.jsp"), "result", @@);
    }
}"#;
const STRUTS1: &str = r#"import javax.servlet.http.*;
import org.apache.struts.action.*;

public class ResultAction extends Action {
    @Override
    public ActionForward execute(ActionMapping mapping, ActionForm form,
                                 HttpServletRequest req, HttpServletResponse res) {
        req.setAttribute("result", @@);
        return new ActionForward("/WEB-INF/result.jsp");
    }
}"#;
const STRUTS2: &str = r#"public class ResultAction {
    public String execute() { return "success"; }
    public Object getResult() { return @@; }
}"#;

const CONTROLLER: &str = r#"package example.web;

import org.springframework.stereotype.Controller;
import org.springframework.ui.Model;
import org.springframework.web.bind.annotation.GetMapping;

@Controller
public class ResultController {
    @GetMapping("/result")
    public String show(Model model) {
        model.addAttribute("result", @@);
        return "result";
    }
}"#;

pub fn template(id: &str) -> Option<String> {
    Some(match id {
        "servlet" => SERVLET.to_owned(),
        "javax-servlet" => SERVLET.replace("jakarta.", "javax."),
        "spring" => SPRING.to_owned(),
        "spring-boot" => CONTROLLER.to_owned(),
        "terasoluna" => CONTROLLER.replace("return \"result\";", "return \"result/show\";"),
        "struts1" => STRUTS1.to_owned(),
        "struts2" => STRUTS2.to_owned(),
        _ => return None,
    })
}
pub fn extract<'a>(template: &str, s: &'a str) -> Option<&'a str> {
    let (head, tail) = template.split_once("@@")?;
    s.strip_prefix(head)?.strip_suffix(tail)
}

#[allow(dead_code)]
pub fn bundle(target: &str, stem: &str, ext: &str, result: String) -> Vec<(String, String)> {
    let single = |s| vec![(format!("{stem}.{ext}"), s)];
    let Some((group, id)) = target.split_once('-') else {
        return single(result);
    };
    let class = match id {
        "servlet" | "javax-servlet" => "ResultServlet",
        "spring" | "spring-boot" | "terasoluna" => "ResultController",
        "struts1" | "struts2" => "ResultAction",
        _ => return single(result),
    };
    if !matches!(group, "page" | "expr") {
        return single(result);
    }
    let view = if id == "struts2" {
        r#"<%@ taglib prefix="s" uri="/struts-tags" %><s:property value="result"/>"#
    } else {
        "${requestScope.result}"
    };
    let tag = if group == "page" {
        result
            .lines()
            .next()
            .and_then(|s| s.strip_prefix("// element: "))
            .unwrap_or("output")
    } else {
        "output"
    };
    let markup = format!("<{tag}>{view}</{tag}>");
    if matches!(id, "spring-boot" | "terasoluna") {
        let (path, body) = if id == "spring-boot" {
            (
                "src/main/resources/templates/result.html",
                format!(
                    r#"<!doctype html><html xmlns:th="http://www.thymeleaf.org"><head><meta charset="UTF-8"><title>Result</title></head><body><{tag} th:text="${{result}}">Result</{tag}></body></html>"#
                ),
            )
        } else {
            (
                "src/main/webapp/WEB-INF/views/result/show.jsp",
                format!("<%@ page contentType=\"text/html; charset=UTF-8\" %>\n{markup}\n"),
            )
        };
        return vec![
            (
                format!("{stem}/src/main/java/example/web/ResultController.java"),
                result,
            ),
            (format!("{stem}/{path}"), body),
        ];
    }
    let mut files = vec![
        (format!("{stem}/{class}.java"), result),
        (
            format!("{stem}/WEB-INF/result.jsp"),
            format!("<%@ page contentType=\"text/html; charset=UTF-8\" %>\n{markup}\n"),
        ),
    ];
    if id == "struts2" {
        files.push((format!("{stem}/struts-result.xml.fragment"),
            "<action name=\"result\" class=\"ResultAction\"><result name=\"success\">/WEB-INF/result.jsp</result></action>\n".into()));
    }
    files
}
