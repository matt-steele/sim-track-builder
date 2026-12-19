"""The one line naming a failed build's failing checks."""

from stb_plus.panel.report_summary import SHOWN_PER_GROUP, failure_summary


def test_each_group_with_problems_is_named_and_the_report_is_pointed_at():
    report = {
        "conform": {"problems": ["road lifts 0.4 m at 120 m"]},
        "problems": ["a mesh is missing"],
        "export": {"problems": ["no kn5 for the road"]},
    }
    line = failure_summary(report, "t.report.json")
    assert "road fit: road lifts 0.4 m at 120 m" in line
    assert "checks: a mesh is missing" in line
    assert "package: no kn5 for the road" in line
    assert line.endswith("full report: t.report.json")


def test_long_groups_are_cut_and_counted():
    problems = [f"p{i}" for i in range(SHOWN_PER_GROUP + 2)]
    line = failure_summary({"problems": problems}, "r.json")
    assert "p0, p1, p2 (+2 more)" in line
    assert "p3" not in line


def test_a_report_with_no_named_problem_says_so():
    assert "no check named a problem" in failure_summary({}, "r.json")
