# DIGEST (2026-12-21) 再開メッセージ: これだけ読む。作業ごとに上書き(30行以内)
- pl2pl: clone, branch stars-loop-fix。F:\pl2pl は触らない。git pull しない。rm -rf 禁止、.tmp-* はコミットしない、鍵は読まない。チャットは日本語。
- 状態: rust2mojo 7/7 が rustc と一致(Mojo 1.2.0, WSL Ubuntu-24.04)。struct は src/mojo_struct.rs(整数/struct フィールドのみ)。cargo test pass=303 fail=1。
- 比較テストは出力を圧縮(MATCH/DIFF 件数だけ見る): scripts/mojo-diff.sh
- 次: ① src/util.rs を RMojo で実行 ② RMojo rmem/iOS/panic=abort ③ 12リポジトリ major bump ④ scripts/dev-loop.sh
- 期限 17:30。VPS upload は接続先(ホスト/ユーザー/鍵パス/先)待ちで未実施。
