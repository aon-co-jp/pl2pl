package app;

import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Types;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Logger;

/** 変換した COBOL の EXEC SQL を JDBC で実行する。戻り値は SQLCODE(0 成功、100 対象なし、負 失敗)。 */
public final class Db {
    private static final String SQL_NULL = String.valueOf((char) 0) + "NULL";
    private static final Logger LOG = Logger.getLogger(Db.class.getName());

    private Db() {}

    public static long call(String sql, String[] params, List<List<String>> rows) {
        String url = System.getenv("DB_URL");
        if (url == null) {
            LOG.warning("DB_URL is not set");
            return -1;
        }
        try (Connection c = DriverManager.getConnection(url, System.getenv("DB_USER"), System.getenv("DB_PASSWORD"));
                PreparedStatement p = c.prepareStatement(sql)) {
            for (int i = 0; i < params.length; i++) {
                if (SQL_NULL.equals(params[i])) {
                    p.setNull(i + 1, Types.NULL);
                } else {
                    __BIND__
                }
            }
            if (!p.execute()) {
                String head = sql.stripLeading().toUpperCase(java.util.Locale.ROOT);
                boolean changes = head.startsWith("UPDATE") || head.startsWith("DELETE");
                return changes && p.getUpdateCount() == 0 ? 100 : 0;
            }
            try (ResultSet r = p.getResultSet()) {
                int columns = r.getMetaData().getColumnCount();
                while (r.next()) {
                    List<String> row = new ArrayList<>();
                    for (int i = 1; i <= columns; i++) {
                        String v = r.getString(i);
                        row.add(v == null ? SQL_NULL : v);
                    }
                    rows.add(row);
                }
            }
            return 0;
        } catch (SQLException e) {
            LOG.warning("SQL failed: " + e.getMessage());
            return e.getErrorCode() == 0 ? -1 : -Math.abs(e.getErrorCode());
        }
    }
}
