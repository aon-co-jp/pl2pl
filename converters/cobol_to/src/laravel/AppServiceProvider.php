<?php

namespace App\Providers;

use Illuminate\Support\Facades\DB;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        // DB_CONNECTION を設定すると EXEC SQL は Laravel の接続を使う(未設定なら SQLite のメモリ)
        if (getenv('DB_CONNECTION') || env('DB_CONNECTION')) {
            \Cobolto\Registry::$pdo = static fn (): \PDO => DB::connection()->getPdo();
        }
    }
}
