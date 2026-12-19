import json
import unittest
from update_review import assess


class UpdateReview(unittest.TestCase):
    def setUp(self):
        self.checks = dict.fromkeys("opt_in approved integrity license same_dependencies no_scripts tests rollback_ready unmodified_lock".split(), True)
        self.answer = dict(name="demo", version="1.2.4", sha256="a"*64, risk="low")

    def decide(self, candidate="1.2.4", review=None):
        return assess("demo", "1.2.3", candidate, "a"*64, self.checks, "fix layout",
                      review=review or (lambda *a, **k: json.dumps(self.answer)))

    def test_eligible(self):
        self.assertEqual(self.decide(), "eligible")

    def test_hard_gates_precede_review(self):
        for key in self.checks:
            self.checks[key] = False
            self.assertEqual(self.decide(review=lambda *a, **k: self.fail(key)), "hold")
            self.checks[key] = True
        for version in ("1.2.3", "1.2.2", "1.3.0", "2.0.0", "1.2.4-beta", "0.2.4"):
            self.assertEqual(self.decide(version, lambda *a, **k: self.fail(version)), "hold")

    def test_bad_review(self):
        def offline(*a, **k):
            raise TimeoutError()
        self.assertEqual(self.decide(review=offline), "hold")
        self.assertEqual(self.decide(review=lambda *a, **k: "invalid"), "hold")
        for key in self.answer:
            bad = dict(self.answer, **{key: "other"})
            self.assertEqual(self.decide(review=lambda *a, **k: json.dumps(bad)), "hold")


if __name__ == "__main__":
    unittest.main()
