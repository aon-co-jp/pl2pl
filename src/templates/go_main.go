// pl2pl が生成した Web 入口。POST /cobol_to.Program/Run {"program": "名前"}
package main

import (
	"context"
	"encoding/json"
	"errors"
	"io"
	"log"
	"net/http"
	"os/exec"
	"time"
)

const (
	maxBody   = 64 * 1024
	maxOutput = 1024 * 1024
	timeout   = 30 * time.Second
)

func reply(w http.ResponseWriter, status int, body map[string]any) {
	w.Header().Set("content-type", "application/json")
	w.WriteHeader(status)
	json.NewEncoder(w).Encode(body)
}

var errNotStarted = errors.New("the program could not be started")
var errCrashed = errors.New("the program crashed")

// call は元のプログラムを実行する。出力は maxOutput まで読み、残りは捨てる。
func call(ctx context.Context, path string) (string, error) {
	cmd := exec.CommandContext(ctx, path)
	pipe, err := cmd.StdoutPipe()
	if err != nil {
		return "", err
	}
	if err := cmd.Start(); err != nil {
		return "", errors.Join(errNotStarted, err)
	}
	out, err := io.ReadAll(io.LimitReader(pipe, maxOutput))
	io.Copy(io.Discard, pipe)
	if waitErr := cmd.Wait(); waitErr != nil {
		err = waitErr
	}
	// シグナルで落ちた(終了コードが -1)ときは成功にしない
	if cmd.ProcessState.ExitCode() == -1 {
		err = errors.Join(errCrashed, err)
	}
	// 起動用の sh が、呼ぶ先(php など)を実行できなかった
	if code := cmd.ProcessState.ExitCode(); (code == 126 || code == 127) && len(out) == 0 {
		err = errors.Join(errNotStarted, err)
	}
	return string(out), err
}

func run(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Program string `json:"program"`
	}
	err := errors.New("method")
	if r.Method == http.MethodPost {
		err = json.NewDecoder(http.MaxBytesReader(w, r.Body, maxBody)).Decode(&req)
	}
	var tooBig *http.MaxBytesError
	if errors.As(err, &tooBig) {
		reply(w, http.StatusRequestEntityTooLarge, map[string]any{"code": "resource_exhausted"})
		return
	}
	if err != nil {
		reply(w, http.StatusBadRequest, map[string]any{"code": "invalid_argument"})
		return
	}
	path, ok := programs[req.Program]
	if !ok {
		reply(w, http.StatusNotFound, map[string]any{"code": "not_found"})
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), timeout)
	defer cancel()
	out, err := call(ctx, path)
	if errors.Is(ctx.Err(), context.DeadlineExceeded) {
		reply(w, http.StatusGatewayTimeout, map[string]any{"code": "deadline_exceeded"})
		return
	}
	if errors.Is(err, errCrashed) {
		log.Printf("%s: %v", path, err)
		reply(w, http.StatusInternalServerError, map[string]any{"code": "internal"})
		return
	}
	if errors.Is(err, errNotStarted) {
		log.Printf("%s: %v (build.sh を先に実行してください)", path, err)
		reply(w, http.StatusInternalServerError, map[string]any{"code": "internal"})
		return
	}
	res := map[string]any{"output": out}
	if err != nil {
		res["error"] = err.Error()
	}
	// 0 以外の終了コードは、ほかの出力と同じ名前でも返す
	var exited *exec.ExitError
	if errors.As(err, &exited) {
		res["exit"] = exited.ExitCode()
	}
	reply(w, http.StatusOK, res)
}

func nosniff(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("x-content-type-options", "nosniff")
		next.ServeHTTP(w, r)
	})
}

func main() {
	http.HandleFunc("/cobol_to.Program/Run", run)
	http.Handle("/", http.FileServer(http.Dir("web")))
	srv := &http.Server{
		Addr:              "127.0.0.1:8080",
		Handler:           nosniff(http.DefaultServeMux),
		ReadHeaderTimeout: 10 * time.Second,
		ReadTimeout:       30 * time.Second,
		IdleTimeout:       60 * time.Second,
	}
	log.Fatal(srv.ListenAndServe())
}

// programs は build.sh が作る実行ファイルの登録表。
