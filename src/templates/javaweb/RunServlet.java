package app;

import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import java.util.function.Supplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Connect 単純呼び出し: POST /cobol_to.Program/Run {"program":"名前"} -> {"output":...} */
@WebServlet("/cobol_to.Program/Run")
public class RunServlet extends HttpServlet {
    private static final int MAX_BODY = 64 * 1024;
    private static final Pattern REQUEST = Pattern.compile("^\\s*\\{\\s*\"program\"\\s*:\\s*\"([A-Za-z0-9_]*)\"\\s*\\}\\s*$");
    private static final ExecutorService RUN = Executors.newCachedThreadPool(r -> {
        Thread t = new Thread(r);
        t.setDaemon(true);
        return t;
    });

    @Override
    protected void service(HttpServletRequest request, HttpServletResponse response) throws IOException {
        if (!request.getMethod().equals("POST")) {
            send(response, 405, "{\"code\":\"unimplemented\"}");
            return;
        }
        byte[] in = request.getInputStream().readNBytes(MAX_BODY + 1);
        if (in.length > MAX_BODY) {
            send(response, 413, "{\"code\":\"resource_exhausted\"}");
            return;
        }
        Matcher m = REQUEST.matcher(new String(in, StandardCharsets.UTF_8));
        if (!m.matches()) {
            send(response, 400, "{\"code\":\"invalid_argument\"}");
            return;
        }
        Supplier<String> program = Programs.ALL.get(m.group(1));
        if (program == null) {
            send(response, 404, "{\"code\":\"not_found\"}");
            return;
        }
        // 30 秒で終わらなければ 504(そのスレッドは残る)
        try {
            send(response, 200, "{\"output\":" + json(RUN.submit(program::get).get(30, TimeUnit.SECONDS)) + "}");
        } catch (TimeoutException e) {
            send(response, 504, "{\"code\":\"deadline_exceeded\"}");
        } catch (ExecutionException e) {
            log("program failed", e.getCause());
            send(response, 500, "{\"code\":\"internal\"}");
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            send(response, 500, "{\"code\":\"internal\"}");
        }
    }

    private static void send(HttpServletResponse response, int code, String body) throws IOException {
        byte[] out = body.getBytes(StandardCharsets.UTF_8);
        response.setStatus(code);
        response.setContentType("application/json");
        response.setContentLength(out.length);
        response.getOutputStream().write(out);
    }

    static String json(String s) {
        StringBuilder b = new StringBuilder("\"");
        for (char c : s.toCharArray()) {
            switch (c) {
                case '"' -> b.append("\\\"");
                case '\\' -> b.append("\\\\");
                case '\n' -> b.append("\\n");
                case '\r' -> b.append("\\r");
                case '\t' -> b.append("\\t");
                default -> {
                    if (c < 0x20) {
                        b.append(String.format("\\%c%04x", 'u', (int) c));
                    } else {
                        b.append(c);
                    }
                }
            }
        }
        return b.append('"').toString();
    }
}
