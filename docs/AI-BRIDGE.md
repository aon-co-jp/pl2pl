# AIライブラリの相互利用 / AI interoperability

2026-12-19 · 調査とローカル実証 / Research and local demonstration

## 推奨構成 / Recommendation

Python 3 の推論ワーカーをモデルごとに分離し、各言語の薄いクライアントで同じモデル名・入力・結果を扱う。単一PCでの試作はローカルプロセス、本番では初期化済みモデルを再利用する常駐ワーカーとする。利用者が送ったコード、モジュール名、パスを実行しない。学習・推論・文章生成を分け、互換性は入出力と前処理を含めて検証する。

Use isolated Python 3 workers with named models and typed inputs. Start with local processes. Keep models warm in production. Separate training, prediction and generation. Never import arbitrary user-supplied code. Test preprocessing and postprocessing as well as model output.

| 利用側 / Consumer | 推奨する接続 / Proposed integration |
| --- | --- |
| RFaRea, Reaxt, RPoRea UI | Persisted GraphQL operations via open-cosmo. No model credentials or Python runtime in the browser. |
| RFastAPI, Poem, RPoem, RPoRea server, Rust | Share a Rust client. Use generated ConnectRPC or gRPC to isolated workers, with deadlines, quotas and cancellation. Select one server per role. |
| Mojo | For a trusted local prototype, use [Python.import_module](https://docs.modular.com/mojo/manual/python/python-from-mojo/). Use the shared worker in deployed applications. |
| RMojo | Its python_host.rs launches an interpreter in trusted mode. Test a fixed Python entry point separately from native Mojo. |
| PHP, Perl, Ruby, Java, .NET, Go, Node.js | Generate clients from the same schema. Keep package versions separate from the versionless operation names. |
| aruaru-llm | Use Connect GenerateQwen for explanations. Keep classifier results, deterministic rules and advisory text separate. |
| Rnpm | Compare preapproved candidates and hold on uncertainty. See [design](https://github.com/aon-co-jp/Rnpm/blob/main/DESIGN.md). Future site https://easy-web.tokyo/rnpm. |

## 選択肢 / Tradeoffs

- Python 3 ワーカーは既存モデルの再利用に向く。個人は仮想環境を固定し、チームは配布イメージ、GPU割当、監視も管理する。 / Workers maximize reuse but add packaging and process supervision.
- [PyO3](https://github.com/PyO3/pyo3) は同一プロセス内の小さな処理に向く。Python ABI、ネイティブ依存、スレッド制約がアプリに及ぶ。 / Embedding reduces IPC costs but couples release and failure domains.
- [ONNX Runtime](https://onnxruntime.ai/docs/api/) では変換できた推論だけを最適化する。Rustバインディングはコミュニティ版。演算子、形状、精度、語彙、前処理を固定し、基準データで誤差と遅延を比較する。 / Adopt ONNX selectively after parity checks. Training and Python callbacks may still need Python.
- Python 2 はオフラインの隔離移行用に限定する。依存を固定し、信頼した成果物だけで基準出力を記録する。 / Keep legacy Python offline for migration only. Do not deserialize untrusted model files.

## 版ごとの根拠 / Evidence by release

| Library | Evidence and migration |
| --- | --- |
| [NuPIC legacy](https://github.com/numenta/nupic-legacy) | Python 2.7 target. Evaluate [htm.core](https://github.com/htm-community/htm.core) for Python 3 separately. No drop-in equivalence assumed. |
| [NumPy](https://numpy.org/doc/stable/release/1.16.0-notes.html) | 1.16 was the last line supporting Python 2.7. |
| [scikit-learn](https://scikit-learn.org/stable/install.html) | 0.20 was the last line supporting Python 2.7. Rebuild old estimators and compare predictions. |
| [TensorFlow](https://www.tensorflow.org/install/source) | Build matrix includes 2.7 for 2.1.0 and only Python 3 for 2.2.0. Check CUDA and compiler versions per release. |
| [PyTorch](https://github.com/pytorch/pytorch), [Transformers](https://github.com/huggingface/transformers/blob/main/setup.py) | Current development lines require Python 3. Resolve exact Python and accelerator wheels for each pinned release. |
| [six](https://pypi.org/project/six/) | Python 2/3 source compatibility helpers cannot make native Python 3 extensions load on Python 2. |

GitHub検索でNuPIC、Transformers、PyO3、ONNX Runtime、Modularの公開元を確認。Google検索は本人確認のため未確認。 / GitHub search confirmed the upstream projects. Google returned a human verification challenge.

pl2pl pyai は Python 2 → 3 の部分変換と移植案内。3 → 2 の汎用変換は未確認。整数除算、Unicode、イテレータ、非同期構文、モデル形式の差は要試験。[Python 3.13](https://docs.python.org/3/whatsnew/3.13.html) removed 2to3 and lib2to3. Version-specific imports require runtime tests even after source conversion.

## 実証 / Local proof

Run from the repository root with Python 3, Node.js and rustc. Use a new virtual environment.

```sh
python3 -m venv .venv-ai
export PL2PL_PYTHON="$PWD/.venv-ai/bin/python"
"$PL2PL_PYTHON" -m pip install scikit-learn==1.10.0
bash examples/ai-bridge/test.sh
(cd examples/ai-bridge && "$PL2PL_PYTHON" -m unittest -v)
```

Python: `predict("iris", [5.1, 3.5, 1.4, 0.2])`. Node.js: `await predict("iris", [5.1, 3.5, 1.4, 0.2])`. Rust: `predict("iris", [5.1, 3.5, 1.4, 0.2])?`. Set PL2PL_AI_DIR to the absolute examples/ai-bridge directory for the Rust client.

アヤメのがく片長・幅、花弁長・幅（cm）の順。各プロセスが同じデータと固定シードで決定木を学習する。Python内はキャッシュ、Rust・Node.jsは呼び出しごとにプロセスを起動する。分類精度の評価ではない。 / Verified setosa and virginica plus invalid inputs. This checks interoperability, not accuracy. The example retrains once per process.

Connect のローカル模擬応答でパス、機密項目の除外、障害時の保留を検証。Rnpmの更新判定試作は eligible または hold を返すだけで、更新・配備は行わない。 / Tests use a local Connect stub and synthetic review results. No live LLM, GPU, Python 2, production deployment or sister framework integration is claimed.
