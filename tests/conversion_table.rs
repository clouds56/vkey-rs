#[path = "../src/convert/table.rs"]
mod table;

fn row(key: &str, keysym: &str, fallback: &str) -> String {
  let mut fields = [""; table::COLUMN_COUNT + 2];
  fields[0] = key;
  fields[9] = keysym;
  fields[table::COLUMN_COUNT + 1] = fallback;
  format!("{},\n", fields.join(","))
}

#[test]
fn inheritance_counts_starred_literals_as_the_same_value() {
  let right = "02_Modifiers::AltRight";
  let generic = "02_Modifiers::Alt";
  let csv = row(right, "-", generic)
    + &row(right, "Keysym::Alt_R*", "")
    + &row(right, "Keysym::Alt_R", "")
    + &row(generic, "", right);
  let table = table::read(&csv).unwrap();

  assert_eq!(table.lines[0].key, right);
  assert_eq!(table.lines[0].cells[8].text, "Keysym::Alt_R");
  assert!(table.lines[0].cells[8].secondary());
  assert_eq!(table.fallbacks[right], generic);
}

#[test]
fn inheritance_rejects_multiple_literals_in_a_column() {
  let left = "02_Modifiers::AltLeft";
  let csv = row(left, "-", "")
    + &row(left, "Keysym::Alt_L", "")
    + &row(left, "Keysym::Menu", "");
  let error = table::read(&csv).err().unwrap();

  assert!(error.contains("AltLeft without one literal value"), "{error}");
}

#[test]
fn each_group_has_its_own_sort_order() {
  let csv = row("01_Mouse::MouseLeft", "", "") + &row("01_Modifiers::AltLeft", "", "");
  let error = table::read(&csv).err().unwrap();

  assert!(error.contains("assigns order 01 to both Mouse and Modifiers"), "{error}");
}

#[test]
fn the_conversion_table_is_sorted_by_qualified_key() {
  let table = table::read(include_str!("../src/convert/convert.csv")).unwrap();
  for pair in table.lines.windows(2) {
    assert!(pair[0].key <= pair[1].key, "{} sorts after {}", pair[0].key, pair[1].key);
  }
}
