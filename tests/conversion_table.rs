#[path = "../src/convert/table.rs"]
mod table;

fn row(key: &str, keysym: &str, code: &str, fallback: &str) -> String {
  let mut fields = [""; table::COLUMN_COUNT + 2];
  fields[0] = key;
  fields[9] = keysym;
  fields[10] = code;
  fields[table::COLUMN_COUNT + 1] = fallback;
  format!("{},\n", fields.join(","))
}

#[test]
fn inheritance_counts_starred_literals_as_the_same_value() {
  let right = "02_Modifiers::AltRight";
  let generic = "02_Modifiers::Alt";
  let csv = row(right, "-", "0xFFEA", generic)
    + &row(right, "Keysym::Alt_R*", "0xFFEA", "")
    + &row(right, "Keysym::Alt_R", "0xFFEA", "")
    + &row(generic, "", "", right);
  let table = table::read(&csv).unwrap();

  assert_eq!(table.lines[0].key, right);
  assert_eq!(table.lines[0].cells[8].text, "Keysym::Alt_R");
  assert!(table.lines[0].cells[8].secondary());
  assert_eq!(table.fallbacks[right], generic);
}

#[test]
fn inheritance_rejects_multiple_literals_in_a_column() {
  let left = "02_Modifiers::AltLeft";
  let csv = row(left, "-", "0xFFE9", "")
    + &row(left, "Keysym::Alt_L", "0xFFE9", "")
    + &row(left, "Keysym::Menu", "0xFF67", "");
  let error = table::read(&csv).err().unwrap();

  assert!(error.contains("AltLeft without one literal value"), "{error}");
}

#[test]
fn each_group_has_its_own_sort_order() {
  let csv = row("01_Mouse::MouseLeft", "", "", "") + &row("01_Modifiers::AltLeft", "", "", "");
  let error = table::read(&csv).err().unwrap();

  assert!(error.contains("assigns order 01 to both Mouse and Modifiers"), "{error}");
}

#[test]
fn numeric_cells_require_literals() {
  for code in ["-", "0xFFE9*", ""] {
    let csv = row("02_Modifiers::AltLeft", "Keysym::Alt_L", code, "");
    let error = table::read(&csv).err().unwrap();
    assert!(error.contains("needs an explicit") && error.contains("keysym_code"), "{error}");
  }
}

#[test]
fn the_conversion_table_is_sorted_by_qualified_key() {
  let table = table::read(include_str!("../src/convert/convert.csv")).unwrap();
  for pair in table.lines.windows(2) {
    assert!(pair[0].key <= pair[1].key, "{} sorts after {}", pair[0].key, pair[1].key);
  }
}
