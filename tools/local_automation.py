"""Zweck: Lokale, kontingentgesteuerte Einzelschritte mit sicherer Pause.
Hardware: Windows-PC. Autor: Codex für Johann Gerner.
"""
import argparse
import json
import math
import os
from pathlib import Path
import queue
import subprocess
import sys
import threading
import time

ROOT = Path(__file__).resolve().parent.parent
RUNTIME = ROOT / "automation" / "runtime"
THRESHOLD = 80
WINDOWS = (300, 10080)
RPC_TIMEOUT = 45
POLL_SECONDS = 30
STEP_SECONDS = 600
HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)


def emit(message):
    # pythonw besitzt keine Konsole; Status wird unabhängig davon in JSON gesichert.
    if sys.stdout is not None:
        print(message)


def atomic_json(path, value):
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(value, ensure_ascii=False, indent=2)+"\n", encoding="utf-8")
    os.replace(temporary, path)


class UsageClient:
    def __init__(self, executable):
        self.process = subprocess.Popen(
            [executable, "app-server", "--stdio"], cwd=ROOT, stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, encoding="utf-8",
            creationflags=HIDDEN)
        self.messages = queue.Queue()
        self.sequence = 0
        threading.Thread(target=self._read, daemon=True).start()
        try:
            self.call("initialize", {"clientInfo":{"name":"leica_local_automation", "version":"1.0"},
                                     "capabilities":{"experimentalApi":True}})
            self._send({"method":"initialized"})
        except Exception:
            self.close()
            raise

    def _read(self):
        for line in self.process.stdout:
            try:
                self.messages.put(json.loads(line))
            except json.JSONDecodeError:
                continue
        self.messages.put(None)

    def _send(self, message):
        self.process.stdin.write(json.dumps(message)+"\n")
        self.process.stdin.flush()

    def call(self, method, params):
        self.sequence += 1
        request_id = self.sequence
        self._send({"id":request_id, "method":method, "params":params})
        deadline = time.monotonic()+RPC_TIMEOUT
        while time.monotonic() < deadline:
            try:
                message = self.messages.get(timeout=max(0.01, deadline-time.monotonic()))
            except queue.Empty:
                break
            if message is None:
                raise RuntimeError("Kontingentdienst beendet")
            if message.get("id") == request_id:
                if "error" in message:
                    raise RuntimeError("Kontingentdienst meldet RPC-Fehler")
                return message["result"]
        raise RuntimeError("Zeitüberschreitung der Kontingentabfrage")

    def usage(self):
        return self.call("account/rateLimits/read", {"excludeResetCreditDetails":True,
                                                     "supportsLunaReserve":False})

    def close(self):
        if self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()


def evaluate(snapshot, holds, now):
    """Nur vollständige aktuelle Serverantworten; Rückfall auf alte Daten verboten."""
    holds = dict(holds)
    if not isinstance(snapshot, dict):
        return False, "Kontingentantwort fehlt", holds, []
    buckets = snapshot.get("rateLimitsByLimitId")
    if isinstance(buckets, dict) and "codex" in buckets:
        bucket = buckets["codex"]
    else:
        bucket = snapshot.get("rateLimits", {})
        if bucket.get("limitId") not in (None, "codex"):
            return False, "Codex-Kontingent nicht eindeutig", holds, []
    windows = {}
    for key in ("primary", "secondary"):
        window = bucket.get(key)
        if not isinstance(window, dict):
            return False, "Kontingentfenster fehlt", holds, []
        duration, used, reset = (window.get(k) for k in ("windowDurationMins", "usedPercent", "resetsAt"))
        if (type(duration) is not int or duration not in WINDOWS or duration in windows
                or type(used) not in (int, float) or not math.isfinite(used) or not 0 <= used <= 100
                or type(reset) is not int or reset <= now):
            return False, "Kontingentdaten fehlen, sind ungültig oder Reset nicht aktualisiert", holds, []
        windows[duration] = {"minutes":duration, "usedPercent":used, "resetsAt":reset}
    if set(windows) != set(WINDOWS):
        return False, "Fünf-Stunden- oder Wochenfenster fehlt", holds, []
    for duration, window in windows.items():
        if window["usedPercent"] >= THRESHOLD:
            holds[str(duration)] = max(holds.get(str(duration), 0), window["resetsAt"])
    if any(reset > now for reset in holds.values()):
        return False, "Pause bis zum regulären Reset; danach erneute Prüfung", holds, list(windows.values())
    if snapshot.get("ordinaryUsageAllowed") is not True:
        return False, "Reguläres Kontingent nicht bestätigt", holds, list(windows.values())
    if bucket.get("spendControlReached") is True or bucket.get("rateLimitReachedType"):
        return False, "Server meldet Kontingentsperre", holds, list(windows.values())
    return True, "Beide Kontingente unter 80 Prozent", {}, list(windows.values())


def check(client, state, path):
    try:
        allowed, reason, holds, windows = evaluate(client.usage(), state.get("reset_holds", {}), time.time())
    except Exception as error:
        allowed, reason, holds, windows = False, f"Kontingentabfrage fehlgeschlagen ({type(error).__name__})", state.get("reset_holds", {}), []
    status = ("running" if state.get("status") == "running" else "ready") if allowed else "paused"
    state.update(status=status, reason=reason,
                 checked_at=time.time(), reset_holds=holds, windows=windows)
    atomic_json(path, state)
    return allowed


def stop_worker(process):
    # Nur der von uns gestartete Prozessbaum wird beendet; Dateien bleiben erhalten.
    if process.poll() is None:
        subprocess.run(["taskkill", "/PID", str(process.pid), "/T", "/F"],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, creationflags=HIDDEN, check=True)
        process.wait(timeout=15)


def run(executable, dry_run):
    RUNTIME.mkdir(parents=True, exist_ok=True)
    path = RUNTIME / ("dry-run.json" if dry_run else "state.json")
    source = RUNTIME / "state.json" if dry_run and (RUNTIME / "state.json").exists() else path
    state = json.loads(source.read_text(encoding="utf-8")) if source.exists() else {"steps_finished":0, "reset_holds":{}}
    if state.get("status") in ("needs_review", "complete"):
        emit("Automatik wartet auf Prüfung oder ist abgeschlossen.")
        return
    if state.get("status") == "running":
        state.update(status="needs_review", reason="Vorheriger Lauf unerwartet unterbrochen; Änderungen prüfen")
        atomic_json(path, state)
        return
    client = None
    try:
        client = UsageClient(executable)
        allowed = check(client, state, path)
        if dry_run or not allowed:
            state["dry_run"] = dry_run
            atomic_json(path, state)
            emit(json.dumps({"dry_run":dry_run, "would_start":allowed, "reason":state["reason"],
                              "windows":state["windows"]}, ensure_ascii=False))
            return
        stamp = time.strftime("%Y%m%d-%H%M%S", time.gmtime())
        output = RUNTIME / f"step-{stamp}.jsonl"
        final = RUNTIME / f"step-{stamp}-result.txt"
        prompt = (ROOT / "automation" / "worker-prompt.txt").read_text(encoding="utf-8")
        state.update(status="running", started_at=time.time(), log=str(output), result=str(final))
        atomic_json(path, state)
        with output.open("w", encoding="utf-8") as log:
            process = subprocess.Popen([executable, "-a", "never", "exec", "--sandbox", "workspace-write",
                                        "--cd", str(ROOT), "--json", "--output-schema",
                                        str(ROOT / "automation" / "result-schema.json"),
                                        "--output-last-message", str(final), "-"],
                                       stdin=subprocess.PIPE, stdout=log, stderr=log, text=True,
                                       encoding="utf-8", cwd=ROOT, creationflags=HIDDEN)
            try:
                process.stdin.write(prompt)
                process.stdin.close()
                deadline = time.monotonic()+STEP_SECONDS
                while process.poll() is None:
                    try:
                        process.wait(timeout=POLL_SECONDS)
                    except subprocess.TimeoutExpired:
                        if not check(client, state, path):
                            stop_worker(process)
                            state["interrupted"] = True
                            break
                        if time.monotonic() >= deadline:
                            stop_worker(process)
                            state.update(status="needs_review", reason="Arbeitsschritt überschreitet zehn Minuten")
                            break
                        state["status"] = "running"
                else:
                    if process.returncode == 0:
                        result = json.loads(final.read_text(encoding="utf-8"))
                        status = {"continue":"waiting", "blocked":"needs_review", "complete":"complete"}.get(result.get("status"), "needs_review")
                        state.update(status=status, reason=result.get("summary", "Ergebnis prüfen"),
                                     next_step=result.get("next_step", ""),
                                     steps_finished=state["steps_finished"]+1, interrupted=False)
                    else:
                        state.update(status="needs_review", reason="Arbeitsschritt fehlgeschlagen; Protokoll prüfen")
            finally:
                stop_worker(process)
                atomic_json(path, state)
    except Exception as error:
        state.update(status="needs_review" if state.get("status") == "running" else "paused",
                     reason=f"Automatikfehler ({type(error).__name__}); kein neuer Arbeitsschritt")
        atomic_json(path, state)
        emit(state["reason"])
    finally:
        if client:
            client.close()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--codex", required=True)
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    # Prozessübergreifende Dateisperre; wird auch nach Absturz vom Betriebssystem freigegeben.
    import msvcrt
    RUNTIME.mkdir(parents=True, exist_ok=True)
    with (RUNTIME / "runner.lock").open("a+b") as lock:
        lock.seek(0)
        if not lock.read(1):
            lock.write(b"0")
            lock.flush()
        lock.seek(0)
        try:
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        except OSError:
            return
        try:
            run(args.codex, args.dry_run)
        finally:
            lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_UNLCK, 1)


if __name__ == "__main__":
    main()
