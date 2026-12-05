package app;

import jakarta.servlet.ServletContextEvent;
import jakarta.servlet.ServletContextListener;
import jakarta.servlet.annotation.WebListener;

/** 起動時に JDBC ドライバーを読み込み、EXEC SQL を使うプログラムへ実行先を登録する。 */
@WebListener
public class DbSetup implements ServletContextListener {
    @Override
    public void contextInitialized(ServletContextEvent event) {
        try {
            Class.forName("__DRIVER__");
        } catch (ClassNotFoundException e) {
            event.getServletContext().log("JDBC driver not found", e);
        }
        // __REGISTER__
    }
}
