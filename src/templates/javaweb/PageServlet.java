package app;

import jakarta.servlet.ServletException;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import java.io.IOException;

/** トップページ: プログラム名の一覧を JSP へ渡す。 */
@WebServlet("")
public class PageServlet extends HttpServlet {
    @Override
    protected void doGet(HttpServletRequest request, HttpServletResponse response) throws ServletException, IOException {
        request.setAttribute("programs", Programs.ALL.keySet().stream().sorted().toList());
        request.getRequestDispatcher("/WEB-INF/views/index.jsp").forward(request, response);
    }
}
