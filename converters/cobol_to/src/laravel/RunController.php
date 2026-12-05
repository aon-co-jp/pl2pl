<?php

namespace App\Http\Controllers;

use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/** POST /cobol_to.Program/Run {"program":"名前"} -> {"output":...} */
final class RunController
{
    private const MAX_BODY = 65536;

    public function __invoke(Request $request): JsonResponse
    {
        $raw = (string) $request->getContent();
        if (strlen($raw) > self::MAX_BODY) {
            return $this->reply(413, ['code' => 'resource_exhausted']);
        }
        $data = json_decode($raw, true, 8);
        if (!is_array($data) || !is_string($data['program'] ?? null)) {
            return $this->reply(400, ['code' => 'invalid_argument']);
        }
        require_once app_path('Cobol/programs.php');
        $class = \Cobolto\PROGRAMS[$data['program']] ?? null;
        if ($class === null) {
            return $this->reply(404, ['code' => 'not_found']);
        }
        // COBOL のファイルはアプリのフォルダからの相対パス
        chdir(base_path());
        // 30 秒を超えると PHP が打ち切る(応答は 500)
        set_time_limit(30);
        try {
            return $this->reply(200, ['output' => $class::run()]);
        } catch (\Throwable $e) {
            report($e);
            return $this->reply(500, ['code' => 'internal']);
        }
    }

    private function reply(int $status, array $body): JsonResponse
    {
        return response()->json($body, $status, ['x-content-type-options' => 'nosniff'], JSON_UNESCAPED_UNICODE | JSON_INVALID_UTF8_SUBSTITUTE);
    }
}
