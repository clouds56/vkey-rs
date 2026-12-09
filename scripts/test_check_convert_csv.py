from io import StringIO
from unittest import TestCase

from check_convert_csv import check_table


HEADER = ";key,xkeysym::Keysym,keysym_code,enigo::Key,\n"


class ConversionGroups(TestCase):
  def check(self, rows: str) -> str:
    return "\n".join(check_table(StringIO(HEADER + rows)))

  def test_inheritance_and_numeric_alias(self):
    self.assertEqual(self.check(
      "ModeChange,Keysym::script_switch,0xFF7E,Enigo::ScriptSwitch,\n"
      "ModeChange,Keysym::Mode_switch*,0xFF7E,Enigo::ModeChange,\n"
      "RightAlt,Keysym::Alt_R,0xFFEA,Enigo::RMenu,\n"
      "RightAlt,-,0xFFEA,Enigo::ROption,\n"
    ), "")

  def test_mixed_literals_reject_inheritance(self):
    errors = self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,Keysym::Menu,0xFF67,Enigo::LMenu,\n"
      "LeftAlt,-,,Enigo::Option,\n"
    )
    self.assertIn("line 4: LeftAlt xkeysym::Keysym requires one literal value to use '-'", errors)

  def test_placeholder_conflicts_with_a_literal(self):
    self.assertIn("todo!(Keysym) alongside a value", self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,todo!(Keysym),,Enigo::Option,\n"
    ))

  def test_duplicate_after_inheritance(self):
    self.assertIn("duplicate row for LeftAlt", self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,-,0xFFE9,Enigo::Alt,\n"
    ))

  def test_split_group(self):
    self.assertIn("rows for LeftAlt must be together", self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "RightAlt,Keysym::Alt_R,0xFFEA,Enigo::RMenu,\n"
      "LeftAlt,-,0xFFE9,Enigo::Option,\n"
    ))

  def test_star_without_primary(self):
    self.assertIn("Keysym::Alt_L* has no unstarred code", self.check(
      "LeftAlt,Keysym::Alt_L*,0xFFE9,Enigo::Alt,\n"
    ))

  def test_star_cannot_mark_inheritance(self):
    self.assertIn("invalid '*' marker in '-*'", self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,-*,0xFFE9,Enigo::Option,\n"
    ))

  def test_repeated_primary(self):
    self.assertIn("repeats a primary code", self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Option,\n"
    ))

  def test_conflicting_numbers_for_one_symbol(self):
    self.assertIn("0xffea, conflicts with 0xffe9", self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,Keysym::Alt_L*,0xFFEA,Enigo::Option,\n"
    ))

  def test_numeric_cells_cannot_inherit_or_rank(self):
    for code in ("-", "0xFFE9*"):
      with self.subTest(code=code):
        self.assertIn(f"explicit numeric value, got {code!r}", self.check(
          "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
          f"LeftAlt,-,{code},Enigo::Option,\n"
        ))

  def test_inherited_symbol_requires_its_number(self):
    self.assertIn("needs an explicit keysym_code", self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,-,,Enigo::Option,\n"
    ))
