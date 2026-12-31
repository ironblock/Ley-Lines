# A row of the glossary finds this test. Nothing runs it here.
from billing import run


def test_no_stage_starts_after_a_failed_stage():
    assert run(failing="reconcile").started == ["ingest", "reconcile"]
