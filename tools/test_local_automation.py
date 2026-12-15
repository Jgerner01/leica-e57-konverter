"""Zweck: Kontingentgrenzen, Reset-Sperren und Probelauf ohne Modellaufrufe prüfen.
Hardware: Keine. Autor: Codex für Johann Gerner.
"""
import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import local_automation as automation

NOW = 1000000


def snapshot(short=20, week=30):
    return {"ordinaryUsageAllowed":True, "rateLimits":{"limitId":"codex",
            "primary":{"windowDurationMins":300,"usedPercent":short,"resetsAt":NOW+300},
            "secondary":{"windowDurationMins":10080,"usedPercent":week,"resetsAt":NOW+600}}}


class QuotaTests(unittest.TestCase):
    def test_both_below_threshold(self):
        self.assertTrue(automation.evaluate(snapshot(79,79), {}, NOW)[0])

    def test_either_at_or_above_threshold(self):
        for short, week in ((80,1),(1,80),(100,1),(1,100),(80,80)):
            self.assertFalse(automation.evaluate(snapshot(short,week), {}, NOW)[0])

    def test_regular_reset_required_even_if_percentage_drops(self):
        holds = automation.evaluate(snapshot(80,1), {}, NOW)[2]
        self.assertFalse(automation.evaluate(snapshot(1,1), holds, NOW+1)[0])
        refreshed = snapshot(1,1)
        refreshed["rateLimits"]["primary"]["resetsAt"] = NOW+900
        self.assertTrue(automation.evaluate(refreshed, holds, NOW+301)[0])

    def test_both_resets_required(self):
        holds = automation.evaluate(snapshot(80,80), {}, NOW)[2]
        refreshed = snapshot(1,1)
        refreshed["rateLimits"]["primary"]["resetsAt"] = NOW+900
        self.assertFalse(automation.evaluate(refreshed, holds, NOW+301)[0])

    def test_stale_reset_never_authorizes(self):
        self.assertFalse(automation.evaluate(snapshot(), {}, NOW+301)[0])

    def test_missing_unknown_and_bad_values_pause(self):
        for field in ("usedPercent","resetsAt","windowDurationMins"):
            for value in (None, "20", float("nan"), True, -1):
                data = snapshot()
                data["rateLimits"]["primary"][field] = value
                self.assertFalse(automation.evaluate(data, {}, NOW)[0])
        self.assertFalse(automation.evaluate(None, {}, NOW)[0])

    def test_backend_permission_required(self):
        for permission in (False, None):
            data = snapshot()
            data["ordinaryUsageAllowed"] = permission
            self.assertFalse(automation.evaluate(data, {}, NOW)[0])

    def test_server_block_and_wrong_bucket(self):
        for key,value in (("limitId","other"),("spendControlReached",True),
                          ("rateLimitReachedType","rate_limit_reached")):
            data = snapshot()
            data["rateLimits"][key] = value
            self.assertFalse(automation.evaluate(data, {}, NOW)[0])

    def test_named_bucket_preferred(self):
        data = snapshot(1,1)
        data["rateLimitsByLimitId"] = {"codex":copy.deepcopy(snapshot(80,1)["rateLimits"])}
        self.assertFalse(automation.evaluate(data, {}, NOW)[0])

    def test_dry_run_never_starts_worker(self):
        with tempfile.TemporaryDirectory() as directory:
            with patch.object(automation, "RUNTIME", Path(directory)), patch.object(automation, "UsageClient") as client, patch.object(automation.subprocess, "Popen") as launch, patch.object(automation.time, "time", return_value=NOW):
                client.return_value.usage.return_value = snapshot()
                automation.run("codex.exe", True)
                launch.assert_not_called()
                state = json.loads((Path(directory)/"dry-run.json").read_text(encoding="utf-8"))
                self.assertTrue(state["dry_run"])

    def test_unavailable_quota_never_starts_worker(self):
        with tempfile.TemporaryDirectory() as directory:
            with patch.object(automation, "RUNTIME", Path(directory)), patch.object(automation, "UsageClient") as client, patch.object(automation.subprocess, "Popen") as launch:
                client.return_value.usage.side_effect = RuntimeError("offline")
                automation.run("codex.exe", False)
                launch.assert_not_called()
                state = json.loads((Path(directory)/"state.json").read_text(encoding="utf-8"))
                self.assertEqual(state["status"], "paused")

    def test_running_worker_stops_at_threshold_and_saves_hold(self):
        with tempfile.TemporaryDirectory() as directory:
            with patch.object(automation, "RUNTIME", Path(directory)), patch.object(automation, "UsageClient") as client, patch.object(automation.subprocess, "Popen") as launch, patch.object(automation, "stop_worker") as stop, patch.object(automation.time, "time", return_value=NOW):
                client.return_value.usage.side_effect = [snapshot(79,1), snapshot(80,1)]
                worker = launch.return_value
                worker.poll.return_value = None
                worker.wait.side_effect = automation.subprocess.TimeoutExpired("worker", 30)
                automation.run("codex.exe", False)
                stop.assert_called_with(worker)
                state = json.loads((Path(directory)/"state.json").read_text(encoding="utf-8"))
                self.assertEqual(state["status"], "paused")
                self.assertTrue(state["interrupted"])
                self.assertEqual(state["reset_holds"]["300"], NOW+300)

    def test_crashed_worker_requires_review(self):
        with tempfile.TemporaryDirectory() as directory:
            state_path = Path(directory)/"state.json"
            state_path.write_text(json.dumps({"status":"running"}), encoding="utf-8")
            with patch.object(automation, "RUNTIME", Path(directory)), patch.object(automation, "UsageClient") as client:
                automation.run("codex.exe", False)
                client.assert_not_called()
                self.assertEqual(json.loads(state_path.read_text(encoding="utf-8"))["status"], "needs_review")


if __name__ == "__main__":
    unittest.main()
