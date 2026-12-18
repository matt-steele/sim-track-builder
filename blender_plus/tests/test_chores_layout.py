"""Chores: the layout table printed from category docstrings."""

from stb_plus.chores.layout import category_summary, layout_table


def test_summary_is_the_first_paragraph_on_one_line(tmp_path):
    init = tmp_path / "__init__.py"
    init.write_text('"""First line\ncontinues here.\n\nSecond paragraph."""\n')
    assert category_summary(init) == "First line continues here."
    init.write_text("X = 1\n")
    assert category_summary(init) == ""


def test_the_table_has_a_row_per_category_in_order(tmp_path):
    for name in ("b", "a"):
        folder = tmp_path / "src/stb_plus" / name
        folder.mkdir(parents=True)
        (folder / "__init__.py").write_text(f'"""Category {name}."""\n')
    (tmp_path / "src/stb_plus/loose").mkdir()
    assert layout_table(tmp_path)[2:] == [
        "| `src/stb_plus/a/` | Category a. |",
        "| `src/stb_plus/b/` | Category b. |",
    ]
