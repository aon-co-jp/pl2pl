<?php

use App\Http\Controllers\RunController;
use Illuminate\Support\Facades\Route;

// Connect 単純呼び出し(REST なし)
Route::post('/cobol_to.Program/Run', RunController::class);
