from io import StringIO
from unittest import TestCase

from check_convert_csv import SOURCE_CODES, check_table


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

  def test_mixed_literals_reject_missing_values(self):
    errors = self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,Keysym::Menu,0xFF67,Enigo::LMenu,\n"
      "LeftAlt,,,Enigo::Option,\n"
    )
    self.assertIn("line 4: LeftAlt xkeysym::Keysym has multiple values in the group", errors)

  def test_each_key_column_rejects_a_blank_even_without_a_literal(self):
    for column in SOURCE_CODES:
      with self.subTest(column=column):
        source = StringIO(f";key,{column},\nExample, ,\n")
        self.assertEqual(check_table(source), [
          f"line 2: Example {column} is empty. Use an explicit marker such as todo!() or na!()."
        ])

  def test_markers_and_optional_columns(self):
    errors = check_table(StringIO(
      ";key,xkeysym::Keysym,keysym_code,winit::KeyCode,enigo::Key,#[cfg(enigo::Key)],fallback,\n"
      "Example,todo!(Keysym),,na!(Winit),none!(Enigo),,,\n"
    ))
    self.assertEqual(errors, [])

  def test_placeholder_conflicts_with_a_literal(self):
    self.assertIn("todo!(Keysym) alongside a value", self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,todo!(Keysym),,Enigo::Option,\n"
    ))

  def test_duplicate_after_inheritance(self):
    self.assertIn("duplicate row for LeftAlt", self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,-,65513,-,\n"
    ))

  def test_split_group(self):
    self.assertIn("rows for LeftAlt must be together", self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "RightAlt,Keysym::Alt_R,0xFFEA,Enigo::RMenu,\n"
      "LeftAlt,-,0xFFE9,Enigo::Option,\n"
    ))

  def test_fallback_must_name_another_group_once(self):
    errors = check_table(StringIO(
      ";key,enigo::Key,fallback,\n"
      "AltLeft,Enigo::Alt,Alt,\n"
      "AltLeft,Enigo::Option,Missing,\n"
      "Alt,Enigo::LMenu,Alt,\n"
    ))
    self.assertEqual(errors, [
      "line 3: AltLeft has invalid fallback 'Missing'",
      "line 3: AltLeft already has a fallback on line 2",
      "line 4: Alt has invalid fallback 'Alt'",
    ])

  def test_reciprocal_fallbacks_are_valid(self):
    self.assertEqual(check_table(StringIO(
      ";key,enigo::Key,fallback,\n"
      "Alt,Enigo::Alt,AltLeft,\n"
      "AltLeft,Enigo::LMenu,Alt,\n"
    )), [])

  def test_star_without_primary(self):
    self.assertIn("Keysym::Alt_L* has no unstarred code", self.check(
      "LeftAlt,Keysym::Alt_L*,0xFFE9,Enigo::Alt,\n"
    ))

  def test_each_group_needs_its_own_primary_key(self):
    table = (
      ";key,winput::Vk,vkcode,enigo::Key,fallback,\n"
      "Shift,Vk::Shift{mark},0x10,Enigo::Shift{mark},ShiftLeft,\n"
      "ShiftLeft,Vk::Shift,0x10,Enigo::Shift,Shift,\n"
    )
    self.assertEqual(check_table(StringIO(table.format(mark="*"))), [
      "line 2: Shift has only starred keys. Give the group an unstarred key."
    ])
    self.assertEqual(check_table(StringIO(table.format(mark=""))), [])

  def test_star_can_mark_a_shared_code_on_a_distinct_key(self):
    self.assertEqual(check_table(StringIO(
      ";key,winput::Vk,vkcode,winit::KeyCode,\n"
      "Enter,Vk::Enter,0x0D,Enter,\n"
      "NumpadEnter,Vk::Enter*,0x0D,NumpadEnter,\n"
    )), [])

  def test_group_with_a_shared_starred_literal_uses_inheritance(self):
    rows = (
      "Alt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,Keysym::Alt_L*,0xFFE9,Enigo::LMenu,\n"
      "LeftAlt,{},0xFFE9,Enigo::Option,\n"
    )
    self.assertIn("must use '-' for the value on line 3", self.check(rows.format("Keysym::Alt_L*")))
    self.assertEqual(self.check(rows.format("-")), "")

  def test_group_with_a_shared_literal_rejects_blanks_and_repeats(self):
    for value in ("", "Keysym::Alt_L", "Keysym::Alt_L*"):
      with self.subTest(value=value):
        self.assertIn("must use '-' for the value on line 2", self.check(
          "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
          f"LeftAlt,{value},0xFFE9,Enigo::Option,\n"
        ))

  def test_star_cannot_mark_inheritance(self):
    self.assertIn("invalid '*' marker in '-*'", self.check(
      "LeftAlt,Keysym::Alt_L,0xFFE9,Enigo::Alt,\n"
      "LeftAlt,-*,0xFFE9,Enigo::Option,\n"
    ))

  def test_repeated_primary(self):
    self.assertIn("repeats a primary code", self.check(
      "ModeChange,Keysym::script_switch,0xFF7E,Enigo::ScriptSwitch,\n"
      "ModeChange,Keysym::Mode_switch,0xFF7E,Enigo::ModeChange,\n"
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

  def test_shared_scan_code_must_be_explicit(self):
    errors = check_table(StringIO(
      ";key,make1code,enigo::Key,\n"
      "LeftAlt,0x38,Enigo::Alt,\n"
      "LeftAlt,,Enigo::Option,\n"
    ))
    self.assertEqual(errors, ["line 3: LeftAlt needs an explicit make1code"])
