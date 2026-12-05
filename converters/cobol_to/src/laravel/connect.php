<?php

use App\Http\Controllers\RunController;
use Illuminate\Support\Facades\Route;

// Connect 単純呼び出し(REST なし)
Route::post('/cobol_to.Program/Run', RunController::class);

// 画面(web/ に組み立てたファイル)。無ければ 404
$page = static function (string $name) {
    $types = ['html' => 'text/html; charset=utf-8', 'js' => 'text/javascript; charset=utf-8', 'css' => 'text/css; charset=utf-8', 'svg' => 'image/svg+xml'];
    $file = base_path('web/' . $name);
    abort_unless(is_file($file), 404);
    return response()->file($file, ['content-type' => $types[pathinfo($name, PATHINFO_EXTENSION)], 'x-content-type-options' => 'nosniff']);
};
Route::get('/', static fn () => $page('index.html'));
Route::get('/assets/{name}', static fn (string $name) => $page('assets/' . $name))
    ->where('name', '[A-Za-z0-9_][A-Za-z0-9_.-]*\.(js|css|svg)');
