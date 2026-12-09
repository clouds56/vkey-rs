#[path = "../src/convert/table.rs"]
mod table;
#[path = "../src/convert/changelog.rs"]
mod changelog;

use changelog::{Backend, Binding, Changelog, Version};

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

#[test]
fn enigo_numpad_platform_gates_come_from_the_selected_release() {
  let table = table::read(include_str!("../src/convert/convert.csv")).unwrap();
  let history = Changelog::read(include_str!("../src/convert/changelog.csv")).unwrap();
  let original = history.project(&table, [Binding(Backend::Enigo, Version::new(0, 3, 0))]).unwrap().0;
  let restored = table.lines.iter().zip(&original.lines).filter(|(latest, old)| {
    latest.cells[7].text.is_empty() && old.cells[7].text == "#[windows]"
  }).count();

  assert_eq!(restored, 15);
  assert!(history.project(&table, [Binding(Backend::Enigo, Version::new(0, 4, 0))]).is_none());
  assert!(history.project(&table, [Binding(Backend::Enigo, Version::new(0, 6, 1))]).is_none());
}

#[test]
fn first_newer_boundary_supplies_the_historical_value() {
  let table = table::read(include_str!("../src/convert/convert.csv")).unwrap();
  let row = table.lines.iter().position(|line| line.cells[6].text == "Enigo::Numpad0").unwrap();
  let history = Changelog::read(concat!(
    "backend,symbol,version,field,before\n",
    "enigo,Enigo::Numpad0,0.6.0,availability,windows\n",
    "enigo,Enigo::Numpad0,0.4.0,availability,none\n",
  )).unwrap();

  let removed = history.project(&table, [Binding(Backend::Enigo, Version::new(0, 3, 0))]).unwrap().0;
  assert_eq!(removed.lines[row].cells[6].text, "");
  assert_eq!(removed.lines[row].cells[4].text, table.lines[row].cells[4].text);
  let gated = history.project(&table, [Binding(Backend::Enigo, Version::new(0, 4, 0))]).unwrap().0;
  assert_eq!(gated.lines[row].cells[6].text, "Enigo::Numpad0");
  assert_eq!(gated.lines[row].cells[7].text, "#[windows]");
}

#[test]
fn hut_entry_is_available_since_its_upstream_release() {
  let mut fields = [""; table::COLUMN_COUNT + 2];
  fields[0] = "02_Modifiers::AccessibilityBinding";
  fields[1] = "GenericDesktop::SystemAccessibilityBinding";
  fields[2] = "0x100AA";
  let csv = format!("{},\n", fields.join(","));
  let table = table::read(&csv).unwrap();
  let history = Changelog::read(include_str!("../src/convert/changelog.csv")).unwrap();

  let old = history.project(&table, [Binding(Backend::Hut, Version::new(0, 3, 0))]).unwrap().0;
  assert_eq!(old.lines[0].cells[0].text, "");
  assert!(history.project(&table, [Binding(Backend::Hut, Version::new(0, 4, 0))]).is_none());
}

#[test]
fn winit_modifier_names_changed_in_the_first_031_beta() {
  let table = table::read(include_str!("../src/convert/convert.csv")).unwrap();
  let history = Changelog::read(include_str!("../src/convert/changelog.csv")).unwrap();
  let older = history.project(&table, [Binding(Backend::Winit, Version::new(0, 30, 13))]).unwrap().0;
  let mut changes = table.lines.iter().zip(&older.lines)
    .filter_map(|(current, earlier)| {
      let (current, earlier) = (current.cells[12].text, earlier.cells[12].text);
      (current != earlier).then_some((current, earlier))
    }).collect::<Vec<_>>();

  changes.dedup();
  assert_eq!(changes, [("MetaLeft", "SuperLeft"), ("MetaRight", "SuperRight"), ("Super", "Meta")]);
  for release in ["0.31.0-beta.1", "0.31.0-beta.4", "0.31.0"] {
    let binding = Binding(Backend::Winit, Version::parse(release).unwrap());
    assert!(history.project(&table, [binding]).is_none(), "{release}");
  }
}

#[test]
fn historical_spelling_preserves_secondary_priority() {
  let mut fields = [""; table::COLUMN_COUNT + 2];
  fields[0] = "02_Modifiers::MetaLeft";
  fields[13] = "MetaLeft*";
  let csv = format!("{},\n", fields.join(","));
  let table = table::read(&csv).unwrap();
  let history = Changelog::read(include_str!("../src/convert/changelog.csv")).unwrap();

  let earlier = history.project(&table, [Binding(Backend::Winit, Version::new(0, 30, 13))]).unwrap().0;
  let winit = earlier.lines[0].cells[12];
  assert_eq!(winit.text, "SuperLeft");
  assert!(winit.secondary());
}

#[test]
fn changelog_rejects_duplicate_boundaries() {
  let error = Changelog::read(concat!(
    "backend,symbol,version,field,before\n",
    "enigo,Enigo::Numpad0,0.4.0,availability,windows\n",
    "enigo,Enigo::Numpad0,0.4.0,availability,none\n",
  )).err().unwrap();
  assert!(error.contains("changelog.csv:3 duplicate change"), "{error}");
}
