<?php

use Illuminate\Foundation\Application;
use Illuminate\Foundation\Configuration\Exceptions;
use Illuminate\Foundation\Configuration\Middleware;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;

return Application::configure(basePath: dirname(__DIR__))
    ->withRouting(using: function () {
        // web / api のまとまりに入れない(Cookie もセッションも使わない Connect の入口)
        require __DIR__ . '/../routes/connect.php';
    })
    ->withMiddleware(function (Middleware $middleware) {
    })
    ->withExceptions(function (Exceptions $exceptions) {
        $exceptions->render(function (HttpExceptionInterface $e) {
            $status = $e->getStatusCode();
            $code = match ($status) {
                404 => 'not_found',
                405 => 'unimplemented',
                413 => 'resource_exhausted',
                default => 'unknown',
            };
            return response()->json(['code' => $code], $status, ['x-content-type-options' => 'nosniff']);
        });
    })
    ->create();
