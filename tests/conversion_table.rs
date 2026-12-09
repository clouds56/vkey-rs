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
  let csv = row("AltRight", "-", "Alt")
    + &row("AltRight", "Keysym::Alt_R*", "")
    + &row("AltRight", "Keysym::Alt_R", "")
    + &row("Alt", "", "AltRight");
  let table = table::read(&csv).unwrap();

  assert_eq!(table.lines[0].key, "AltRight");
  assert_eq!(table.lines[0].cells[8].text, "Keysym::Alt_R");
  assert!(table.lines[0].cells[8].secondary());
  assert_eq!(table.fallbacks["AltRight"], "Alt");
}

#[test]
fn inheritance_rejects_multiple_literals_in_a_column() {
  let csv = row("AltLeft", "-", "")
    + &row("AltLeft", "Keysym::Alt_L", "")
    + &row("AltLeft", "Keysym::Menu", "");
  let error = table::read(&csv).err().unwrap();

  assert!(error.contains("AltLeft without one literal value"), "{error}");
}
