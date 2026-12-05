package app;

import java.util.Map;
import java.util.function.Supplier;

/** 変換した COBOL プログラムの登録表。 */
public final class Programs {
    public static final Map<String, Supplier<String>> ALL = Map.ofEntries(
__ENTRIES__
    );

    private Programs() {}
}
